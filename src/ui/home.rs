//! Home & Solo hub screens — faithful implementation of Stitch "Home Hub" design.

use egui::{Align2, Color32, CornerRadius, FontId, Layout, Pos2, RichText, Sense, Stroke, Ui, Vec2};

use crate::app::{ImportOutput, Screen, SetupKind, SongfullApp};
use crate::i18n::{tr, tracks_word};
use crate::model::Source;
use crate::ui::{
    accent_button, alpha, card, centered, grid_metrics, mode_card, mode_card_strip, pill, secondary_button,
    section_header, subtle, title, ACCENT, ACCENT2, BORDER, CARD, DIM, GOOD, PANEL, TEXT, WARN,
};
use crate::util::{fmt_hms, msk_today, seconds_to_msk_midnight};

pub fn show_home(app: &mut SongfullApp, ui: &mut Ui) {
    centered(ui, 1040.0, |ui| {
        // Onboarding banner only when library is empty
        if app.lib.tracks.is_empty() {
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(tr("Connect your music library to start!", "Подключи свою медиатеку, чтобы начать!")).size(18.0).strong().color(WARN));
                        subtle(
                            ui,
                            tr(
                                "Sync Yandex Music, Spotify, Deezer, scan a local folder, or load a 1-click Demo Pack.",
                                "Синхронизируй Яндекс Музыку, Spotify, Deezer, папку на ПК или загрузи демо-пак в 1 клик.",
                            ),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        if accent_button(ui, tr("⚡ Load Demo Pack", "⚡ Загрузить демо-пак"), GOOD).clicked() {
                            load_demo_pack(app);
                        }
                        if secondary_button(ui, tr("🎵 Library", "🎵 Медиатека")).clicked() {
                            app.screen = Screen::Library;
                        }
                    });
                });
                if app.import_job.is_some() {
                    ui.add_space(8.0);
                    let st = app.import_status.lock().map(|s| s.clone()).unwrap_or_default();
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(st);
                    });
                }
            });
            ui.add_space(16.0);
        }

        // Stitch Daily Challenge Hero Card (with ambient violet radial glow + 5 mystery slots + stacked right CTAs)
        let today = msk_today();
        let today_key = today.to_string();
        let played_today = app.profile.daily.get(&today_key).cloned();
        let streak = app.profile.streak(today);
        let countdown = fmt_hms(seconds_to_msk_midnight());

        let frame_resp = egui::Frame::default()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .corner_radius(CornerRadius::same(18))
            .inner_margin(egui::Margin::same(26))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                // Soft radial violet ambient glow on right side (painted behind content)
                let hr = ui.max_rect().expand(26.0);
                let glow_p = ui.painter().with_clip_rect(hr);
                glow_p.circle_filled(Pos2::new(hr.right() - 160.0, hr.top() + 80.0), 210.0, alpha(ACCENT, 20));
                glow_p.circle_filled(Pos2::new(hr.right() - 160.0, hr.top() + 80.0), 120.0, alpha(ACCENT, 22));

                ui.horizontal(|ui| {
                    // Left column: pills, big title, description, 5 mystery slots
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            pill(ui, &format!("⏱ {} {countdown} MSK", tr("Next in", "До нового:")), DIM);
                            if streak > 0 {
                                pill(ui, &format!("🔥 {streak} {}", tr("Day Streak", "дн. подряд")), ACCENT2);
                            }
                        });
                        ui.add_space(12.0);
                        ui.label(RichText::new(tr("Daily Challenge", "Ежедневная игра")).size(32.0).strong().color(TEXT));
                        ui.add_space(4.0);
                        subtle(
                            ui,
                            tr(
                                "Five curated tracks from your library. Identify each song from its shortest snippet.",
                                "Пять треков дня из твоей медиатеки. Угадай каждый по самым первым секундам.",
                            ),
                        );
                        ui.add_space(16.0);

                        // 5 tactile mystery track slots (? ? ? ? ?)
                        ui.horizontal(|ui| {
                            for i in 0..5 {
                                let (rect, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
                                let p = ui.painter();
                                let state = played_today.as_ref().and_then(|r| r.rows.get(i).copied());
                                let (fill, stroke, sym, col) = match state {
                                    Some(Some(_)) => (alpha(GOOD, 30), Stroke::new(1.2_f32, GOOD), "✓", GOOD),
                                    Some(None) => (alpha(ACCENT2, 26), Stroke::new(1.2_f32, ACCENT2), "✕", ACCENT2),
                                    None => (PANEL, Stroke::new(1.0_f32, BORDER), "?", DIM),
                                };
                                p.rect_filled(rect, CornerRadius::same(10), fill);
                                p.rect_stroke(rect, CornerRadius::same(10), stroke, egui::StrokeKind::Inside);
                                p.text(rect.center(), Align2::CENTER_CENTER, sym, FontId::proportional(17.0), col);
                            }
                            if let Some(res) = &played_today {
                                ui.add_space(10.0);
                                ui.label(RichText::new(format!("{} {}", res.score, tr("pts", "очк."))).size(16.0).strong().color(GOOD));
                            }
                        });
                    });

                    // Right column: Play Daily CTA stacked over Archive
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.vertical(|ui| {
                            ui.add_space(28.0);
                            let btn_lbl = if played_today.is_some() {
                                tr("▶  Replay Daily", "▶  Переиграть")
                            } else {
                                tr("▶  Play Daily", "▶  Играть дейлик")
                            };
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(btn_lbl).strong().size(14.5).color(Color32::from_rgb(11, 13, 20)))
                                        .fill(ACCENT)
                                        .corner_radius(CornerRadius::same(11))
                                        .min_size(Vec2::new(164.0, 44.0)),
                                )
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                app.start_daily(today, false);
                            }
                            ui.add_space(8.0);
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(tr("🕒  Archive", "🕒  Архив")).size(13.5).color(TEXT))
                                        .fill(PANEL)
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .corner_radius(CornerRadius::same(10))
                                        .min_size(Vec2::new(164.0, 36.0)),
                                )
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                app.screen = Screen::Setup(SetupKind::DailyArchive);
                            }
                        });
                    });
                });
            });
        let _ = frame_resp;

        ui.add_space(26.0);
        show_mode_grid(app, ui);

        // Recent playlists
        if !app.lib.playlists.is_empty() {
            ui.add_space(24.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("Your Playlists", "Твои плейлисты")).size(18.0).strong());
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if secondary_button(ui, tr("All playlists →", "Все плейлисты →")).clicked() {
                        app.screen = Screen::Setup(SetupKind::Playlist);
                    }
                });
            });
            ui.add_space(8.0);
            let playlists: Vec<_> = app.lib.playlists.iter().take(6).cloned().collect();
            let gap = 14.0;
            let (cols, item_w) = grid_metrics(ui.available_width(), 280.0, 3, gap);
            egui::Grid::new("home_playlists").spacing(Vec2::splat(gap)).show(ui, |ui| {
                for (i, p) in playlists.iter().enumerate() {
                    let count = app.lib.playlist_indices(p).len();
                    let resp = mode_card_strip(
                        ui,
                        "🎧",
                        &p.name,
                        &format!("{} · {}", tracks_word(count), p.source.label()),
                        p.source.color(),
                        Vec2::new(item_w, 86.0),
                    );
                    if resp.clicked() {
                        app.setup_ui.selected_playlist = Some(p.id.clone());
                        app.screen = Screen::Setup(SetupKind::Playlist);
                    }
                    if (i + 1) % cols == 0 {
                        ui.end_row();
                    }
                }
            });
        }
    });
}

pub fn show_solo(app: &mut SongfullApp, ui: &mut Ui) {
    centered(ui, 1040.0, |ui| {
        title(ui, tr("Solo Modes", "Одиночные режимы"));
        subtle(
            ui,
            tr(
                "All songless.ru classics plus original modes built for your personal library.",
                "Вся классика songless.ru плюс оригинальные режимы для твоей личной медиатеки.",
            ),
        );
        ui.add_space(18.0);
        show_mode_grid(app, ui);
    });
}

fn show_mode_grid(app: &mut SongfullApp, ui: &mut Ui) {
    let gap = 16.0;
    let (cols, w) = grid_metrics(ui.available_width(), 280.0, 3, gap);

    section_header(ui, tr("Quiz Modes", "Режимы квиза"), tr("6 MODES AVAILABLE", "6 РЕЖИМОВ"));
    ui.add_space(10.0);

    let classics = [
        ("🎵", tr("Playlists", "Плейлисты"), tr("Classic, Lite, Reverse, Emoji & Covers on any playlist.", "Классика, Лайт, Реверс, Эмодзи и Картинки."), ACCENT, 0),
        ("∞", tr("Marathon", "Марафон"), tr("Up to 20 tracks of one favorite artist.", "До 20 треков одного любимого исполнителя."), GOOD, 1),
        ("🔀", tr("Random 5", "Случайный"), tr("Quick five-round sprint across genres or all library.", "Быстрый спринт из 5 случайных треков."), ACCENT, 2),
        ("🏆", tr("Top-32", "Топ-32"), tr("Knockout bracket to crown your #1 favorite track.", "Турнирная сетка на вылет среди твоих треков."), ACCENT2, 3),
        ("⇅", tr("Higher / Lower", "Больше / Меньше"), tr("Compare fan counts of artists from your library.", "У кого из твоих артистов больше фанатов?"), GOOD, 4),
        ("🐾", tr("Busya", "Буся"), tr("Think of an artist in your library — Busya guesses!", "Загадай артиста из базы — Буся угадает!"), ACCENT2, 5),
    ];

    egui::Grid::new("classics_grid").spacing(Vec2::splat(gap)).show(ui, |ui| {
        for (i, (icon, name, desc, col, id)) in classics.into_iter().enumerate() {
            if mode_card(ui, icon, name, desc, col, Vec2::new(w, 128.0)).clicked() {
                match id {
                    0 => app.screen = Screen::Setup(SetupKind::Playlist),
                    1 => app.screen = Screen::Setup(SetupKind::Marathon),
                    2 => app.screen = Screen::Setup(SetupKind::Random),
                    3 => app.screen = Screen::Setup(SetupKind::Top32),
                    4 => app.start_higher_lower(),
                    _ => app.start_busya(),
                }
            }
            if (i + 1) % cols == 0 {
                ui.end_row();
            }
        }
    });

    ui.add_space(24.0);
    section_header(ui, tr("Original Modes", "Оригинальные режимы"), tr("EXPERIMENTAL & PARTY", "ЭКСКЛЮЗИВ И ПАТИ"));
    ui.add_space(10.0);

    let originals = [
        ("⚡", tr("Blitz 60s", "Блиц 60 сек"), tr("Rapid-fire 60-second sprint. Every millisecond counts.", "60-секундный спринт на скорость и точность."), ACCENT, 0),
        ("♡", tr("Survival", "Выживание"), tr("Three lives. Endless run until the final note.", "Три сердца. Бесконечный забег до последней ошибки."), ACCENT2, 1),
        ("📅", tr("Timeline Year", "Хронология"), tr("Pinpoint the exact release year on the decade scale.", "Угадай точный год выхода на шкале десятилетий."), GOOD, 2),
        ("👥", tr("Party Hotseat", "Вечеринка (1 ПК)"), tr("Pass-and-play local multiplayer for 2 to 8 players.", "Локальная игра для 2–8 игроков на одной клавиатуре."), ACCENT, 3),
        ("⚔", tr("1v1 Duel", "Дуэль 1v1"), tr("Head-to-head real-time TCP match with Elo rating.", "Онлайн-матч 1 на 1 по IP с рейтингом Эло."), ACCENT2, 4),
        ("🎶", tr("My Library", "Медиатека"), tr("Yandex Music, Spotify, Deezer & local music files.", "Яндекс Музыка, Spotify, Deezer и файлы на ПК."), Color32::from_rgb(90, 170, 255), 5),
    ];

    egui::Grid::new("original_grid").spacing(Vec2::splat(gap)).show(ui, |ui| {
        for (i, (icon, name, desc, col, id)) in originals.into_iter().enumerate() {
            if mode_card_strip(ui, icon, name, desc, col, Vec2::new(w, 102.0)).clicked() {
                match id {
                    0 => app.screen = Screen::Setup(SetupKind::Blitz),
                    1 => app.screen = Screen::Setup(SetupKind::Survival),
                    2 => app.start_timeline(),
                    3 => app.screen = Screen::Setup(SetupKind::Party),
                    4 => app.screen = Screen::Online,
                    _ => app.screen = Screen::Library,
                }
            }
            if (i + 1) % cols == 0 {
                ui.end_row();
            }
        }
    });
}

/// Fetches a demo pack: tries Deezer Global Top → Deezer Chart → curated iTunes Global & RU Hits fallback!
pub fn load_demo_pack(app: &mut SongfullApp) {
    app.spawn_import("Loading Demo Pack…", |status| {
        let cb = |s: String| {
            if let Ok(mut g) = status.lock() {
                *g = s;
            }
        };
        if let Ok((name, tracks)) = crate::providers::deezer::playlist("3155776842", &cb) {
            if !tracks.is_empty() {
                return Ok(ImportOutput {
                    lists: vec![(format!("Demo: {name}"), Source::Deezer, tracks)],
                    spotify_refresh: None,
                });
            }
        }
        if let Ok((name, tracks)) = crate::providers::deezer::chart_tracks(&cb) {
            if !tracks.is_empty() {
                return Ok(ImportOutput {
                    lists: vec![(format!("Demo: {name}"), Source::Deezer, tracks)],
                    spotify_refresh: None,
                });
            }
        }
        // Guaranteed fallback via iTunes Search API
        let (name, tracks) = crate::providers::itunes::demo_pack(&cb)?;
        Ok(ImportOutput {
            lists: vec![(name, Source::Import, tracks)],
            spotify_refresh: None,
        })
    });
}
