//! Top-level application state, background tasks, and navigation.

use poll_promise::Promise;
use rand::seq::SliceRandom;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::audio::Player;
use crate::game::{Format, GuessSession, Kind, RestartInfo};
use crate::i18n::{set_lang, tr};
use crate::images::Images;
use crate::minigames::{Busya, HigherLower, Timeline, Top32};
use crate::model::{Library, Source, Track};
use crate::net::DuelSession;
use crate::party::PartySession;
use crate::storage::{self, DailyResult, Profile, Settings, StartPos};
use crate::ui;
use crate::util::{msk_today, seeded_rng};

#[derive(Clone, PartialEq, Eq)]
pub enum Screen {
    Home,
    Solo,
    Online,
    Library,
    Profile,
    Setup(SetupKind),
    Play,
    HigherLower,
    Top32,
    Busya,
    Timeline,
    Party,
    Duel,
}

#[derive(Clone, PartialEq, Eq)]
pub enum SetupKind {
    Playlist,
    Marathon,
    Random,
    DailyArchive,
    Blitz,
    Survival,
    Top32,
    Party,
}

pub struct ImportOutput {
    pub lists: Vec<(String, Source, Vec<Track>)>,
    pub spotify_refresh: Option<String>,
}

pub struct SongfullApp {
    pub screen: Screen,
    pub lib: Library,
    pub settings: Settings,
    pub profile: Profile,
    pub player: Player,
    pub images: Images,

    // Active game sessions
    pub session: Option<GuessSession>,
    pub hl: Option<HigherLower>,
    pub top32: Option<Top32>,
    pub busya: Option<Busya>,
    pub timeline: Option<Timeline>,
    pub party: Option<PartySession>,
    pub duel: Option<DuelSession>,

    // Background import / enrich jobs
    pub import_job: Option<Promise<Result<ImportOutput, String>>>,
    pub import_status: Arc<Mutex<String>>,
    pub enrich_job: Option<Promise<Vec<(usize, crate::model::Enrich)>>>,
    pub toast: Option<(String, bool, Instant)>,

    // UI transient state
    pub lib_ui: ui::library::LibraryUi,
    pub setup_ui: ui::setup::SetupUi,
    pub duel_ui: ui::duel::DuelUi,
    pub autoplay_key: Option<String>,
    last_save: Instant,
}

impl SongfullApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        ui::setup_style(&cc.egui_ctx);

        let settings: Settings = storage::load("settings.json");
        set_lang(settings.lang);
        let mut lib: Library = storage::load("library.json");
        lib.rebuild();
        let profile: Profile = storage::load("profile.json");
        let player = Player::new(settings.volume);

        Self {
            screen: Screen::Home,
            lib,
            settings,
            profile,
            player,
            images: Images::default(),
            session: None,
            hl: None,
            top32: None,
            busya: None,
            timeline: None,
            party: None,
            duel: None,
            import_job: None,
            import_status: Arc::new(Mutex::new(String::new())),
            enrich_job: None,
            toast: None,
            lib_ui: ui::library::LibraryUi::default(),
            setup_ui: ui::setup::SetupUi::default(),
            duel_ui: ui::duel::DuelUi::default(),
            autoplay_key: None,
            last_save: Instant::now(),
        }
    }

    pub fn toast(&mut self, msg: impl Into<String>, ok: bool) {
        self.toast = Some((msg.into(), ok, Instant::now()));
    }

    pub fn save_all(&mut self) {
        storage::save("settings.json", &self.settings);
        storage::save("profile.json", &self.profile);
        if self.lib.dirty {
            storage::save("library.json", &self.lib);
            self.lib.dirty = false;
        }
        self.last_save = Instant::now();
    }

    pub fn nickname(&self) -> String {
        if self.settings.nickname.trim().is_empty() {
            "Player".into()
        } else {
            self.settings.nickname.trim().to_string()
        }
    }

    /// Picks 5 deterministic tracks for a given date from the player's library.
    pub fn daily_tracks_for(&mut self, date: chrono::NaiveDate) -> Vec<usize> {
        let key = date.to_string();
        if let Some(ids) = self.profile.daily_tracks.get(&key) {
            let resolved: Vec<usize> = ids
                .iter()
                .filter_map(|id| self.lib.by_id.get(id).copied())
                .filter(|&i| !self.lib.tracks[i].unplayable)
                .collect();
            if resolved.len() >= 3 {
                return resolved;
            }
        }
        let mut pool = self.lib.playable();
        if pool.is_empty() {
            return vec![];
        }
        let seed = crate::util::hash_str(&format!("daily:{key}:{}", self.lib.fingerprint()));
        let mut rng = seeded_rng(seed);
        pool.shuffle(&mut rng);
        pool.truncate(5);
        let ids: Vec<String> = pool.iter().map(|&i| self.lib.tracks[i].id.clone()).collect();
        self.profile.daily_tracks.insert(key, ids);
        storage::save("profile.json", &self.profile);
        pool
    }

    pub fn start_daily(&mut self, date: chrono::NaiveDate, archive: bool) {
        let tracks = self.daily_tracks_for(date);
        if tracks.is_empty() {
            self.toast(tr("Add tracks to your library first!", "Сначала добавь треки в медиатеку!"), false);
            self.screen = Screen::Library;
            return;
        }
        let pool = self.lib.playable();
        let title = if archive {
            format!("{} ({date})", tr("Daily Archive", "Архив дейлика"))
        } else {
            format!("{} — {date}", tr("Daily Challenge", "Ежедневная игра"))
        };
        let s = GuessSession::new(
            &self.lib,
            Kind::Daily { date: date.to_string(), archive },
            title,
            "daily",
            Format::Classic,
            tracks,
            pool.clone(),
            pool,
            self.settings.hard,
            self.settings.start == StartPos::Random,
        );
        self.player.stop();
        self.autoplay_key = None;
        self.session = Some(s);
        self.screen = Screen::Play;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn start_guess(
        &mut self,
        kind: Kind,
        title: String,
        mode_key: &str,
        format: Format,
        pool: Vec<usize>,
        count: usize,
        sugg: Vec<usize>,
    ) {
        let eligible: Vec<usize> = pool
            .into_iter()
            .filter(|&i| !self.lib.tracks[i].unplayable && format.eligible(&self.lib.tracks[i]))
            .collect();
        if eligible.is_empty() {
            self.toast(
                match format {
                    Format::Emoji => tr("No tracks match emoji riddles yet — edit emoji in Library!", "Нет треков для эмодзи-загадок — добавь эмодзи в Медиатеке!"),
                    Format::Cover => tr("No tracks with album covers yet — run Enrich in Library!", "Нет треков с обложками — нажми «Обогатить» в Медиатеке!"),
                    _ => tr("Not enough playable tracks in this selection", "Недостаточно треков в этой подборке"),
                },
                false,
            );
            return;
        }
        let mut tracks = eligible.clone();
        let mut rng = rand::thread_rng();
        if format == Format::Emoji {
            // Prioritize tracks with genuine title-word emoji riddles before fallback tracks
            let (mut strong, mut rest): (Vec<usize>, Vec<usize>) = tracks
                .into_iter()
                .partition(|&i| crate::emoji::riddle(&self.lib.tracks[i]).is_some());
            strong.shuffle(&mut rng);
            rest.shuffle(&mut rng);
            strong.extend(rest);
            tracks = strong;
        } else {
            tracks.shuffle(&mut rng);
        }
        if !matches!(kind, Kind::Blitz | Kind::Survival) {
            tracks.truncate(count.min(tracks.len()));
        }
        let restart = RestartInfo {
            kind: kind.clone(),
            title: title.clone(),
            mode_key: mode_key.to_string(),
            format,
            tracks_pool: eligible.clone(),
            count,
            sugg: sugg.clone(),
        };
        let mut s = GuessSession::new(
            &self.lib,
            kind,
            title,
            mode_key,
            format,
            tracks,
            eligible,
            sugg,
            self.settings.hard,
            self.settings.start == StartPos::Random,
        );
        s.restart = Some(restart);
        self.player.stop();
        self.autoplay_key = None;
        self.session = Some(s);
        self.screen = Screen::Play;
    }

    pub fn start_higher_lower(&mut self) {
        if self.lib.artists().len() < 2 {
            self.toast(tr("Need at least 2 artists in your library", "Нужно минимум 2 артиста в медиатеке"), false);
            return;
        }
        self.player.stop();
        self.hl = Some(HigherLower::new(&self.lib));
        self.screen = Screen::HigherLower;
    }

    pub fn start_top32(&mut self, title: String, tracks: Vec<usize>) {
        if tracks.len() < 4 {
            self.toast(tr("Need at least 4 tracks for a tournament", "Нужно минимум 4 трека для турнира"), false);
            return;
        }
        self.player.stop();
        self.top32 = Some(Top32::new(title, tracks));
        self.screen = Screen::Top32;
    }

    pub fn start_busya(&mut self) {
        if self.lib.artists().len() < 4 {
            self.toast(tr("Need at least 4 artists in your library for Busya", "Нужно минимум 4 артиста для Буси"), false);
            return;
        }
        self.player.stop();
        self.busya = Some(Busya::new(&self.lib));
        self.screen = Screen::Busya;
    }

    pub fn start_timeline(&mut self) {
        match Timeline::new(&self.lib, 8) {
            Some(tl) => {
                self.player.stop();
                self.timeline = Some(tl);
                self.screen = Screen::Timeline;
            }
            None => {
                self.toast(
                    tr("Need at least 3 tracks with release year (try Enrich in Library!)", "Нужно минимум 3 трека с годом выхода (нажми «Обогатить» в Медиатеке!)"),
                    false,
                );
            }
        }
    }

    pub fn spawn_import(&mut self, label: &str, f: impl FnOnce(Arc<Mutex<String>>) -> Result<ImportOutput, String> + Send + 'static) {
        if self.import_job.is_some() {
            return;
        }
        if let Ok(mut s) = self.import_status.lock() {
            *s = label.to_string();
        }
        let st = self.import_status.clone();
        self.import_job = Some(Promise::spawn_thread("import", move || {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || f(st))) {
                Ok(res) => res,
                Err(_) => {
                    crate::storage::log_error("import", "background import panicked");
                    Err("Import error (see crash.log)".into())
                }
            }
        }));
    }

    fn poll_jobs(&mut self) {
        if let Some(p) = &self.import_job {
            if p.ready().is_some() {
                let res = self.import_job.take().unwrap().block_and_take();
                match res {
                    Ok(out) => {
                        if let Some(ref_tok) = out.spotify_refresh {
                            self.settings.spotify_refresh = ref_tok;
                        }
                        let (mut added, mut dups) = (0usize, 0usize);
                        for (name, src, tracks) in out.lists {
                            let (ids, st) = self.lib.merge(tracks);
                            added += st.added;
                            dups += st.duplicates;
                            if !name.is_empty() && !ids.is_empty() {
                                self.lib.add_playlist(name, src, ids);
                            }
                        }
                        self.save_all();
                        self.toast(
                            format!("+{} {} ({} {})", added, tr("tracks", "треков"), dups, tr("updated", "обновлено")),
                            true,
                        );
                    }
                    Err(e) => self.toast(e, false),
                }
            }
        }

        if let Some(p) = &self.enrich_job {
            if p.ready().is_some() {
                let items = self.enrich_job.take().unwrap().block_and_take();
                let n = items.len();
                for (idx, e) in items {
                    self.lib.apply_enrich(idx, &e);
                }
                self.save_all();
                self.toast(format!("{} {n}", tr("Enriched metadata for", "Обновлены метаданные для")), true);
            }
        }
    }

    fn poll_active_games(&mut self) {
        let tok = self.settings.yandex_token.clone();
        if let Some(s) = &mut self.session {
            let was_finished = s.finished;
            s.tick(&mut self.lib, &tok);
            if !was_finished && s.finished {
                self.player.stop();
                self.autoplay_key = None;
            }
            if s.finished && s.recorded.is_none() {
                let already_daily = match &s.kind {
                    Kind::Daily { date, .. } => self.profile.daily.contains_key(date),
                    _ => false,
                };
                let xp = if already_daily {
                    0
                } else {
                    self.profile.record(&s.mode_key, s.score as i64, s.guessed(), s.played_rounds().count() as u32)
                };
                if let Kind::Daily { date, .. } = &s.kind {
                    let rows: Vec<Option<u8>> = s
                        .rounds
                        .iter()
                        .map(|r| if r.outcome == Some(true) { Some(r.stage as u8) } else { None })
                        .collect();
                    self.profile.daily.entry(date.clone()).or_insert(DailyResult { score: s.score, rows });
                }
                s.recorded = Some(xp);
                self.save_all();
            }
        }
        if let Some(hl) = &mut self.hl {
            hl.tick();
            if hl.finished && hl.recorded.is_none() {
                let xp = self.profile.record("higher_lower", hl.best_this_run as i64, hl.best_this_run, hl.best_this_run + 1);
                hl.recorded = Some(xp);
                self.save_all();
            }
        }
        if let Some(t32) = &mut self.top32 {
            t32.tick(&mut self.lib, &tok);
            if let Some(champ) = t32.champion {
                if t32.recorded.is_none() {
                    let xp = self.profile.record("top32", 100, 1, 1);
                    let t = &self.lib.tracks[champ];
                    self.profile.top32.push((msk_today().to_string(), t.display()));
                    t32.recorded = Some(xp);
                    self.save_all();
                }
            }
        }
        if let Some(tl) = &mut self.timeline {
            tl.tick(&mut self.lib, &tok);
            if tl.finished && tl.recorded.is_none() {
                let ok = tl.rounds.iter().filter(|r| r.points >= 40).count() as u32;
                let xp = self.profile.record("timeline", tl.score as i64, ok, tl.rounds.len() as u32);
                tl.recorded = Some(xp);
                self.save_all();
            }
        }
        if let Some(p) = &mut self.party {
            p.tick(&mut self.lib, &tok);
        }
        if let Some(d) = &mut self.duel {
            let was_playing = matches!(d.phase, crate::net::DuelPhase::Playing);
            d.tick(&self.lib, &tok);
            if was_playing && !matches!(d.phase, crate::net::DuelPhase::Playing) {
                self.player.stop();
            }
            if matches!(d.phase, crate::net::DuelPhase::Finished) && !d.recorded {
                let score = if d.my_score > d.opp_score {
                    1.0
                } else if d.my_score < d.opp_score {
                    0.0
                } else {
                    0.5
                };
                let delta = crate::net::elo_change(d.my_elo, d.opp_elo, score);
                self.profile.elo = (self.profile.elo + delta).max(100);
                if d.my_score > d.opp_score {
                    self.profile.duel_wins += 1;
                } else if d.my_score < d.opp_score {
                    self.profile.duel_losses += 1;
                }
                self.profile.record("duel", d.my_score as i64, if d.my_score >= d.opp_score { 1 } else { 0 }, d.total_rounds as u32);
                d.elo_delta = Some(delta);
                d.recorded = true;
                self.save_all();
            }
        }
    }
}

impl eframe::App for SongfullApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_jobs();
        self.poll_active_games();

        if self.player.progress().is_some()
            || self.import_job.is_some()
            || self.enrich_job.is_some()
            || matches!(self.screen, Screen::Play | Screen::Duel | Screen::HigherLower | Screen::Top32 | Screen::Timeline | Screen::Party)
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }

        if self.last_save.elapsed().as_secs() > 20 && self.lib.dirty {
            self.save_all();
        }

        // Bulletproof Clamped 3-Zone Stitch Navbar (zero collisions, true centered animated tabs!)
        let nav_resp = egui::TopBottomPanel::top("nav")
            .frame(egui::Frame::default().fill(ui::BG).inner_margin(egui::Margin::symmetric(24, 10)))
            .show(ctx, |ui| {
                let active_tab = match &self.screen {
                    Screen::Home => Screen::Home,
                    Screen::Solo
                    | Screen::Play
                    | Screen::HigherLower
                    | Screen::Top32
                    | Screen::Busya
                    | Screen::Timeline => Screen::Solo,
                    Screen::Setup(SetupKind::Party) | Screen::Online | Screen::Party | Screen::Duel => Screen::Online,
                    Screen::Setup(_) => Screen::Solo,
                    Screen::Library => Screen::Library,
                    Screen::Profile => Screen::Profile,
                };

                let bar_h = 40.0;
                let (bar_rect, _) = ui.allocate_exact_size(egui::Vec2::new(ui.available_width(), bar_h), egui::Sense::hover());

                // 1) Left zone: vector logo badge + SONGFULL
                let left_end = ui
                    .scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(bar_rect)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                        |ui| {
                            let (brect, bresp) = ui.allocate_exact_size(egui::Vec2::splat(30.0), egui::Sense::click());
                            let bp = ui.painter();
                            bp.rect_filled(brect, egui::CornerRadius::same(8), ui::alpha(ui::ACCENT, 36));
                            bp.rect_stroke(brect, egui::CornerRadius::same(8), egui::Stroke::new(1.0_f32, ui::alpha(ui::ACCENT, 110)), egui::StrokeKind::Inside);
                            ui::icons::draw(bp, brect.center(), 15.0, ui::icons::Icon::Music, ui::ACCENT);
                            let wresp = ui
                                .add(
                                    egui::Button::new(ui::bold_text("SONGFULL", 16.5, ui::TEXT))
                                        .fill(egui::Color32::TRANSPARENT)
                                        .stroke(egui::Stroke::NONE),
                                )
                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                            if bresp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() || wresp.clicked() {
                                self.player.stop();
                                self.screen = Screen::Home;
                            }
                            ui.min_rect().right()
                        },
                    )
                    .inner;

                // 2) Right zone: Lv.X pill, RU/EN pill, clickable mute + slim_slider volume
                let right_start = ui
                    .scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(bar_rect)
                            .layout(egui::Layout::right_to_left(egui::Align::Center)),
                        |ui| {
                            let (lvl, _, _) = self.profile.level();
                            egui::Frame::default()
                                .fill(ui::alpha(ui::ACCENT, 26))
                                .stroke(egui::Stroke::new(1.0_f32, ui::alpha(ui::ACCENT, 90)))
                                .corner_radius(egui::CornerRadius::same(18))
                                .inner_margin(egui::Margin::symmetric(11, 5))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (dr, _) = ui.allocate_exact_size(egui::Vec2::splat(8.0), egui::Sense::hover());
                                        ui.painter().circle_filled(dr.center(), 3.5, ui::GOOD);
                                        ui.label(ui::bold_text(format!("Lv.{lvl}"), 12.0, ui::TEXT));
                                    });
                                });

                            let lang_lbl = if self.settings.lang == crate::i18n::Lang::Ru { "RU" } else { "EN" };
                            if ui::secondary_button(ui, lang_lbl).clicked() {
                                self.settings.lang = if self.settings.lang == crate::i18n::Lang::Ru {
                                    crate::i18n::Lang::En
                                } else {
                                    crate::i18n::Lang::Ru
                                };
                                set_lang(self.settings.lang);
                                storage::save("settings.json", &self.settings);
                            }

                            let mut vol = self.settings.volume;
                            egui::Frame::default()
                                .fill(ui::CARD)
                                .stroke(egui::Stroke::new(1.0_f32, ui::BORDER))
                                .corner_radius(egui::CornerRadius::same(16))
                                .inner_margin(egui::Margin::symmetric(10, 4))
                                .show(ui, |ui| {
                                    if ui::slim_slider(ui, &mut vol, 0.0, 1.0, 62.0) {
                                        self.settings.volume = vol;
                                        self.player.set_volume(vol);
                                    }
                                    let ic = if vol <= 0.01 { ui::icons::Icon::SpeakerMute } else { ui::icons::Icon::Speaker };
                                    if ui::icon_button(ui, ic, ui::TEXT, 22.0).clicked() {
                                        let nv = if vol <= 0.01 { 0.8 } else { 0.0 };
                                        self.settings.volume = nv;
                                        self.player.set_volume(nv);
                                    }
                                });
                            ui.min_rect().left()
                        },
                    )
                    .inner;

                // 3) Center zone: mathematically centered, clamped inside safe lane [left_end+16, right_start-16]
                let lane_left = left_end + 16.0;
                let lane_right = (right_start - 16.0).max(lane_left);
                let lane_w = lane_right - lane_left;

                let tabs = [
                    (Screen::Home, tr("Home", "Главная").to_string()),
                    (Screen::Solo, tr("Solo", "Соло").to_string()),
                    (Screen::Online, tr("Online", "Онлайн").to_string()),
                    (Screen::Library, format!("{} {}", tr("Library", "База"), self.lib.tracks.len())),
                    (Screen::Profile, tr("Profile", "Профиль").to_string()),
                ];

                let measure = |px: f32| -> (Vec<f32>, f32) {
                    let ws: Vec<f32> = tabs
                        .iter()
                        .map(|(_, lbl)| ui.painter().layout_no_wrap(lbl.clone(), ui::font_bold(13.5), ui::TEXT).size().x + px * 2.0)
                        .collect();
                    let total = ws.iter().sum::<f32>() + 4.0 * (ws.len().saturating_sub(1) as f32);
                    (ws, total)
                };
                let (mut widths, mut total_w) = measure(12.0);
                if total_w > lane_w {
                    (widths, total_w) = measure(7.0);
                }

                let ideal_x = bar_rect.center().x - total_w * 0.5;
                let start_x = ideal_x.clamp(lane_left, (lane_right - total_w).max(lane_left));
                let lane_clip = egui::Rect::from_min_max(egui::Pos2::new(lane_left, bar_rect.top()), egui::Pos2::new(lane_right, bar_rect.bottom()));

                ui.scope_builder(egui::UiBuilder::new().max_rect(lane_clip), |ui| {
                    ui.set_clip_rect(lane_clip);
                    let mut x = start_x;
                    for ((sc, lbl), w) in tabs.into_iter().zip(widths) {
                        let active = active_tab == sc;
                        let rect = egui::Rect::from_min_size(egui::Pos2::new(x, bar_rect.center().y - 16.0), egui::Vec2::new(w, 32.0));
                        let resp = ui.interact(rect, ui.make_persistent_id(("nav_tab", &lbl)), egui::Sense::click());
                        let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered() && !active, 0.12);
                        let p = ui.painter();

                        if h > 0.01 {
                            p.rect_filled(rect, egui::CornerRadius::same(8), ui::alpha(ui::CARD_HI, (h * 190.0) as u8));
                        }
                        let col = if active { ui::TEXT } else { ui::lerp_color(ui::DIM, ui::TEXT, h) };
                        let font = if active { ui::font_bold(13.5) } else { egui::FontId::proportional(13.5) };
                        p.text(rect.center(), egui::Align2::CENTER_CENTER, &lbl, font, col);

                        let u = ui.ctx().animate_bool_with_time(resp.id.with("act"), active, 0.16);
                        if u > 0.01 {
                            let half = (w * 0.5 - 8.0).max(6.0) * u;
                            let y = bar_rect.bottom() - 1.0;
                            p.line_segment(
                                [egui::Pos2::new(rect.center().x - half, y), egui::Pos2::new(rect.center().x + half, y)],
                                egui::Stroke::new(2.0_f32, ui::ACCENT),
                            );
                        }
                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            self.player.stop();
                            self.screen = sc;
                        }
                        x += w + 4.0;
                    }
                });
            });
        // Hairline bottom separator on navbar
        let nr = nav_resp.response.rect;
        ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("nav_line"))).line_segment(
            [egui::Pos2::new(nr.left(), nr.bottom()), egui::Pos2::new(nr.right(), nr.bottom())],
            egui::Stroke::new(1.0_f32, ui::BORDER),
        );

        // Floating Toast notification (zero layout shift!)
        if let Some((msg, ok, at)) = self.toast.clone() {
            if at.elapsed().as_secs_f32() < 4.5 {
                let col = if ok { ui::GOOD } else { ui::BAD };
                egui::Area::new(egui::Id::new("toast_overlay"))
                    .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -22.0))
                    .order(egui::Order::Foreground)
                    .show(ctx, |ui| {
                        egui::Frame::default()
                            .fill(ui::PANEL)
                            .stroke(egui::Stroke::new(1.5_f32, ui::alpha(col, 180)))
                            .corner_radius(egui::CornerRadius::same(14))
                            .inner_margin(egui::Margin::symmetric(18, 10))
                            .shadow(egui::Shadow {
                                offset: [0, 6],
                                blur: 18,
                                spread: 0,
                                color: egui::Color32::from_black_alpha(140),
                            })
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(ui::bold_text(if ok { "✓" } else { "!" }, 14.0, col));
                                    ui.label(ui::bold_text(&msg, 13.5, ui::TEXT));
                                    if ui::icon_button(ui, ui::icons::Icon::Close, ui::TEXT, 22.0).clicked() {
                                        self.toast = None;
                                    }
                                });
                            });
                    });
            } else {
                self.toast = None;
            }
        }

        // Main screen: ScrollArea flush to right window edge (padding inside!)
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(ui::BG).inner_margin(egui::Margin::ZERO))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    egui::Frame::default()
                        .fill(egui::Color32::TRANSPARENT)
                        .inner_margin(egui::Margin::symmetric(24, 20))
                        .show(ui, |ui| match self.screen.clone() {
                            Screen::Home => ui::home::show_home(self, ui),
                            Screen::Solo => ui::home::show_solo(self, ui),
                            Screen::Online => ui::duel::show_online_hub(self, ui),
                            Screen::Library => ui::library::show(self, ui),
                            Screen::Profile => ui::profile::show(self, ui),
                            Screen::Setup(k) => ui::setup::show(self, ui, k),
                            Screen::Play => ui::play::show(self, ui),
                            Screen::HigherLower => ui::minigames::show_higher_lower(self, ui),
                            Screen::Top32 => ui::minigames::show_top32(self, ui),
                            Screen::Busya => ui::minigames::show_busya(self, ui),
                            Screen::Timeline => ui::minigames::show_timeline(self, ui),
                            Screen::Party => ui::party::show(self, ui),
                            Screen::Duel => ui::duel::show_duel(self, ui),
                        });
                });
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_all();
    }
}
