//! Home & Solo hub screens — pixel-faithful Stitch "Home Hub" with real Bold typography & vector icons.

use egui::{Align2, Color32, CornerRadius, Layout, RichText, Sense, Stroke, Ui, Vec2};

use crate::app::{ImportOutput, Screen, SetupKind, SongfullApp};
use crate::i18n::{tr, tracks_word};
use crate::model::Source;
use crate::ui::icons::Icon;
use crate::ui::{
    accent_button, alpha, bold_text, card, centered, custom_button, font_bold, grid_metrics, mode_card,
    mode_card_strip, secondary_button, section_header, subtle, title, ACCENT, ACCENT2, BORDER, CARD, DIM, GOOD, PANEL,
    TEXT, WARN,
};
use crate::util::{fmt_hms, msk_today, seconds_to_msk_midnight};

pub fn show_home(app: &mut SongfullApp, ui: &mut Ui) {
    centered(ui, 1040.0, |ui| {
        // Onboarding banner when library is empty
        if app.lib.tracks.is_empty() {
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(bold_text(tr("Connect your music library to start", "Подключи свою медиатеку, чтобы начать"), 18.0, WARN));
                        subtle(
                            ui,
                            tr(
                                "Yandex Music, Spotify, SoundCloud, Deezer, local folder, or 1-click Demo Pack.",
                                "Яндекс Музыка, Spotify, SoundCloud, Deezer, папка на ПК или демо-пак в 1 клик.",
                            ),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        if accent_button(ui, tr("Load Demo Pack", "Загрузить демо-пак"), GOOD).clicked() {
                            load_demo_pack(app);
                        }
                        if secondary_button(ui, tr("Open Library", "Медиатека")).clicked() {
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

        // Stitch Daily Challenge Hero Card (flexible height, zero clipping, crisp violet top accent)
        let today = msk_today();
        let today_key = today.to_string();
        let played_today = app.profile.daily.get(&today_key).cloned();
        let streak = app.profile.streak(today);
        let countdown = fmt_hms(seconds_to_msk_midnight());

        egui::Frame::default()
            .fill(CARD)
            .stroke(Stroke::new(1.0_f32, alpha(ACCENT, 85)))
            .corner_radius(CornerRadius::same(18))
            .inner_margin(egui::Margin::same(28))
            .show(ui, |ui| {
                let total_w = ui.available_width();
                ui.set_min_width(total_w);
                let right_w = 180.0;
                let left_w = (total_w - right_w - 28.0).max(260.0);

                ui.horizontal_top(|ui| {
                    // Left column (auto height — never clips wrapped Russian text!)
                    ui.vertical(|ui| {
                        ui.set_width(left_w);
                        ui.horizontal_wrapped(|ui| {
                            egui::Frame::default()
                                .fill(PANEL)
                                .stroke(Stroke::new(1.0_f32, BORDER))
                                .corner_radius(CornerRadius::same(20))
                                .inner_margin(egui::Margin::symmetric(10, 4))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        crate::ui::icons::inline(ui, Icon::Clock, 12.0, DIM);
                                        ui.label(RichText::new(format!("{} {countdown} MSK", tr("Next in", "Новый через"))).size(11.5).color(DIM));
                                    });
                                });
                            if streak > 0 {
                                egui::Frame::default()
                                    .fill(alpha(ACCENT2, 26))
                                    .stroke(Stroke::new(1.0_f32, alpha(ACCENT2, 85)))
                                    .corner_radius(CornerRadius::same(20))
                                    .inner_margin(egui::Margin::symmetric(10, 4))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            crate::ui::icons::inline(ui, Icon::Flame, 12.0, ACCENT2);
                                            ui.label(bold_text(format!("{streak} {}", tr("Day Streak", "дн. стрик")), 11.5, ACCENT2));
                                        });
                                    });
                            }
                        });

                        ui.add_space(14.0);
                        ui.label(bold_text(tr("Daily Challenge", "Ежедневная игра"), 32.0, TEXT));
                        ui.add_space(4.0);
                        subtle(
                            ui,
                            tr(
                                "Five curated tracks from your library. Identify each song from its shortest audio snippet.",
                                "Пять треков дня из твоей медиатеки. Угадай каждый по самым первым секундам.",
                            ),
                        );
                        ui.add_space(18.0);

                        // 5 mystery track slots (? ? ? ? ?)
                        ui.horizontal(|ui| {
                            for i in 0..5 {
                                let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                                let p = ui.painter();
                                let state = played_today.as_ref().and_then(|r| r.rows.get(i).copied());
                                let (fill, stroke, sym, col) = match state {
                                    Some(Some(_)) => (alpha(GOOD, 30), Stroke::new(1.2_f32, GOOD), "✓", GOOD),
                                    Some(None) => (alpha(ACCENT2, 26), Stroke::new(1.2_f32, ACCENT2), "✕", ACCENT2),
                                    None => (PANEL, Stroke::new(1.0_f32, BORDER), "?", DIM),
                                };
                                p.rect_filled(rect, CornerRadius::same(10), fill);
                                p.rect_stroke(rect, CornerRadius::same(10), stroke, egui::StrokeKind::Inside);
                                p.text(rect.center(), Align2::CENTER_CENTER, sym, font_bold(16.0), col);
                            }
                            if let Some(res) = &played_today {
                                ui.add_space(10.0);
                                ui.label(bold_text(format!("{} {}", res.score, tr("pts", "очк.")), 16.0, GOOD));
                            }
                        });
                    });

                    ui.add_space(28.0);

                    // Right column: Play Daily CTA stacked above Archive
                    ui.vertical(|ui| {
                        ui.set_width(right_w);
                        ui.add_space(36.0);
                        let btn_lbl = if played_today.is_some() {
                            tr("Replay Daily", "Переиграть")
                        } else {
                            tr("Play Daily", "Играть дейлик")
                        };
                        if custom_button(ui, btn_lbl, Some(Icon::Play), ACCENT, true, right_w, 46.0).clicked() {
                            app.start_daily(today, false);
                        }
                        ui.add_space(10.0);
                        if custom_button(ui, tr("Archive", "Архив"), Some(Icon::Clock), PANEL, false, right_w, 38.0).clicked() {
                            app.screen = Screen::Setup(SetupKind::DailyArchive);
                        }
                    });
                });
            });

        ui.add_space(28.0);
        show_mode_grid(app, ui);

        // Recent playlists
        if !app.lib.playlists.is_empty() {
            ui.add_space(26.0);
            ui.horizontal(|ui| {
                ui.label(bold_text(tr("Your Playlists", "Твои плейлисты"), 19.0, TEXT));
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if secondary_button(ui, tr("All playlists →", "Все плейлисты →")).clicked() {
                        app.screen = Screen::Setup(SetupKind::Playlist);
                    }
                });
            });
            ui.add_space(10.0);
            let playlists: Vec<_> = app.lib.playlists.iter().take(6).cloned().collect();
            let gap = 16.0;
            let (cols, item_w) = grid_metrics(ui.available_width(), 280.0, 3, gap);
            egui::Grid::new("home_playlists").spacing(Vec2::splat(gap)).show(ui, |ui| {
                for (i, p) in playlists.iter().enumerate() {
                    let count = app.lib.playlist_indices(p).len();
                    let resp = mode_card_strip(
                        ui,
                        Icon::Playlist,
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
        (Icon::Playlist, tr("Playlists", "Плейлисты"), tr("Classic, Lite, Reverse, Emoji & Covers on any playlist.", "Классика, Лайт, Реверс, Эмодзи и Картинки."), ACCENT, 0),
        (Icon::Infinity, tr("Marathon", "Марафон"), tr("Up to 20 tracks of one favorite artist.", "До 20 треков одного любимого исполнителя."), GOOD, 1),
        (Icon::Shuffle, tr("Random 5", "Случайный"), tr("Quick five-round sprint across genres or all library.", "Быстрый спринт из 5 случайных треков."), ACCENT, 2),
        (Icon::Trophy, tr("Top-32", "Топ-32"), tr("Knockout bracket to crown your #1 favorite track.", "Турнирная сетка на вылет среди твоих треков."), ACCENT2, 3),
        (Icon::UpDown, tr("Higher / Lower", "Больше / Меньше"), tr("Compare fan counts of artists from your library.", "У кого из твоих артистов больше фанатов?"), GOOD, 4),
        (Icon::Sparkle, tr("Busya", "Буся"), tr("Think of an artist in your library — Busya guesses!", "Загадай артиста из базы — Буся угадает!"), ACCENT2, 5),
    ];

    egui::Grid::new("classics_grid").spacing(Vec2::splat(gap)).show(ui, |ui| {
        for (i, (icon, name, desc, col, id)) in classics.into_iter().enumerate() {
            if mode_card(ui, icon, name, desc, col, Vec2::new(w, 130.0)).clicked() {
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

    ui.add_space(26.0);
    section_header(ui, tr("Original Modes", "Оригинальные режимы"), tr("EXPERIMENTAL & PARTY", "ЭКСКЛЮЗИВ И ПАТИ"));
    ui.add_space(10.0);

    let originals = [
        (Icon::Bolt, tr("Blitz 60s", "Блиц 60 сек"), tr("Rapid-fire 60-second sprint. Every millisecond counts.", "60-секундный спринт на скорость и точность."), ACCENT, 0),
        (Icon::Heart, tr("Survival", "Выживание"), tr("Three lives. Endless run until the final note.", "Три сердца. Бесконечный забег до последней ошибки."), ACCENT2, 1),
        (Icon::Calendar, tr("Timeline Year", "Хронология"), tr("Pinpoint the exact release year on the decade scale.", "Угадай точный год выхода на шкале десятилетий."), GOOD, 2),
        (Icon::Users, tr("Party Hotseat", "Вечеринка (1 ПК)"), tr("Pass-and-play local multiplayer for 2 to 8 players.", "Локальная игра для 2–8 игроков на одной клавиатуре."), ACCENT, 3),
        (Icon::Swords, tr("1v1 Duel", "Дуэль 1v1"), tr("Head-to-head real-time TCP match with Elo rating.", "Онлайн-матч 1 на 1 по IP с рейтингом Эло."), ACCENT2, 4),
        (Icon::Library, tr("My Library", "Медиатека"), tr("Yandex, Spotify, SoundCloud, Deezer & local files.", "Яндекс, Spotify, SoundCloud, Deezer и файлы."), Color32::from_rgb(90, 170, 255), 5),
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
        let (name, tracks) = crate::providers::itunes::demo_pack(&cb)?;
        Ok(ImportOutput {
            lists: vec![(name, Source::Import, tracks)],
            spotify_refresh: None,
        })
    });
}
