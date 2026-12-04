//! Home & Solo hub screens — styled after songless.ru dark UI.

use egui::{Color32, RichText, Ui, Vec2};

use crate::app::{ImportOutput, Screen, SetupKind, SongfullApp};
use crate::i18n::{tr, tracks_word};
use crate::model::Source;
use crate::ui::{accent_button, card, centered, mode_card, pill, subtle, title, ACCENT, ACCENT2, DIM, GOOD, WARN};
use crate::util::{fmt_hms, msk_today, seconds_to_msk_midnight};

pub fn show_home(app: &mut SongfullApp, ui: &mut Ui) {
    centered(ui, 980.0, |ui| {
        // Hero banner
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    title(ui, tr("Songfull — Guess YOUR Music", "Сонгфулл — Угадай СВОЮ музыку"));
                    ui.add_space(4.0);
                    subtle(
                        ui,
                        tr(
                            "Every songless.ru mode + original modes, powered by your Yandex Music, Spotify, Deezer, or local library.",
                            "Все режимы songless.ru + свои режимы, работающие на твоей медиатеке Яндекс Музыки, Spotify, Deezer или локальных файлах.",
                        ),
                    );
                });
            });
        });

        ui.add_space(14.0);

        // Onboarding if library is empty
        if app.lib.tracks.is_empty() {
            card(ui, |ui| {
                ui.label(RichText::new(tr("Your library is empty!", "Твоя медиатека пока пуста!")).size(20.0).strong().color(WARN));
                ui.add_space(6.0);
                subtle(
                    ui,
                    tr(
                        "Connect Yandex Music, Spotify, Deezer, scan a local folder, or load a quick demo pack to try all modes right away.",
                        "Подключи Яндекс Музыку, Spotify, Deezer, просканируй папку на ПК или загрузи демо-пак, чтобы сразу попробовать все режимы.",
                    ),
                );
                ui.add_space(12.0);
                ui.horizontal_wrapped(|ui| {
                    if accent_button(ui, tr("🎵 Open Library & Import", "🎵 Открыть Медиатеку"), ACCENT).clicked() {
                        app.screen = Screen::Library;
                    }
                    if accent_button(ui, tr("⚡ Load Demo Pack (Deezer Top)", "⚡ Загрузить демо-пак (Deezer)"), GOOD).clicked() {
                        load_demo_pack(app);
                    }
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
            ui.add_space(14.0);
        }

        // Daily Challenge hero card
        let today = msk_today();
        let today_key = today.to_string();
        let played_today = app.profile.daily.get(&today_key).cloned();
        let streak = app.profile.streak(today);
        let countdown = fmt_hms(seconds_to_msk_midnight());

        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(tr("📅 Daily Challenge", "📅 Ежедневная игра")).size(22.0).strong());
                        pill(ui, &format!("⏱ {countdown}"), ACCENT);
                        if streak > 0 {
                            pill(ui, &format!("🔥 {streak}"), WARN);
                        }
                    });
                    ui.add_space(4.0);
                    subtle(
                        ui,
                        tr(
                            "5 tracks from your library every day at 00:00 MSK. Build your streak!",
                            "5 треков из твоей медиатеки каждый день в 00:00 МСК. Копи стрик!",
                        ),
                    );
                    if let Some(res) = &played_today {
                        ui.add_space(6.0);
                        let squares: String = res
                            .rows
                            .iter()
                            .map(|r| if r.is_some() { "🟩" } else { "🟥" })
                            .collect();
                        ui.label(
                            RichText::new(format!(
                                "{} {} · {} {}",
                                tr("Today:", "Сегодня:"),
                                squares,
                                res.score,
                                tr("pts", "очк.")
                            ))
                            .strong()
                            .color(GOOD),
                        );
                    }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr("Archive", "Архив")).clicked() {
                        app.screen = Screen::Setup(SetupKind::DailyArchive);
                    }
                    let btn_lbl = if played_today.is_some() {
                        tr("Replay Today", "Переиграть")
                    } else {
                        tr("▶ Play Daily", "▶ Играть дейлик")
                    };
                    if accent_button(ui, btn_lbl, ACCENT).clicked() {
                        app.start_daily(today, false);
                    }
                });
            });
        });

        ui.add_space(16.0);
        ui.label(RichText::new(tr("Quick Play Modes", "Быстрый выбор режима")).size(18.0).strong());
        ui.add_space(8.0);
        show_mode_grid(app, ui);

        // Recent playlists
        if !app.lib.playlists.is_empty() {
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr("Your Playlists", "Твои плейлисты")).size(18.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr("All playlists →", "Все плейлисты →")).clicked() {
                        app.screen = Screen::Setup(SetupKind::Playlist);
                    }
                });
            });
            ui.add_space(8.0);
            let playlists: Vec<_> = app.lib.playlists.iter().take(6).cloned().collect();
            egui::Grid::new("home_playlists").spacing(Vec2::splat(10.0)).show(ui, |ui| {
                for (i, p) in playlists.iter().enumerate() {
                    let count = app.lib.playlist_indices(p).len();
                    let resp = mode_card(
                        ui,
                        "🎧",
                        &p.name,
                        &format!("{} · {}", tracks_word(count), p.source.label()),
                        p.source.color(),
                        Vec2::new(316.0, 86.0),
                    );
                    if resp.clicked() {
                        app.setup_ui.selected_playlist = Some(p.id.clone());
                        app.screen = Screen::Setup(SetupKind::Playlist);
                    }
                    if i % 3 == 2 {
                        ui.end_row();
                    }
                }
            });
        }
    });
}

pub fn show_solo(app: &mut SongfullApp, ui: &mut Ui) {
    centered(ui, 980.0, |ui| {
        title(ui, tr("Solo Modes", "Одиночные режимы"));
        subtle(
            ui,
            tr(
                "All songless.ru classics plus original modes built for personal libraries.",
                "Вся классика songless.ru плюс оригинальные режимы для твоей личной медиатеки.",
            ),
        );
        ui.add_space(14.0);
        show_mode_grid(app, ui);
    });
}

fn show_mode_grid(app: &mut SongfullApp, ui: &mut Ui) {
    let w = 316.0;
    let h = 100.0;

    ui.label(RichText::new(tr("Songless Classics", "Классика Сонглесс")).size(14.0).color(DIM).strong());
    ui.add_space(4.0);
    egui::Grid::new("classics_grid").spacing(Vec2::splat(12.0)).show(ui, |ui| {
        if mode_card(
            ui,
            "🎵",
            tr("Playlists", "Плейлисты"),
            tr("Classic, Lite, Reverse, Emoji & Covers on any playlist", "Классика, Лайт, Реверс, Эмодзи и Картинки"),
            ACCENT,
            Vec2::new(w, h),
        )
        .clicked()
        {
            app.screen = Screen::Setup(SetupKind::Playlist);
        }

        if mode_card(
            ui,
            "🏃",
            tr("Marathon", "Марафон"),
            tr("Guess up to 20 tracks of one favorite artist", "Угадай до 20 треков любимого исполнителя"),
            ACCENT2,
            Vec2::new(w, h),
        )
        .clicked()
        {
            app.screen = Screen::Setup(SetupKind::Marathon);
        }

        if mode_card(
            ui,
            "🎲",
            tr("Random", "Случайный"),
            tr("5 random tracks by genre, source, or all library", "5 случайных треков по жанру или всей базе"),
            Color32::from_rgb(52, 172, 224),
            Vec2::new(w, h),
        )
        .clicked()
        {
            app.screen = Screen::Setup(SetupKind::Random);
        }
        ui.end_row();

        if mode_card(
            ui,
            "🏆",
            tr("Top-32", "Топ-32"),
            tr("Knockout bracket to crown your #1 favorite track", "Турнирная сетка на вылет среди твоих треков"),
            WARN,
            Vec2::new(w, h),
        )
        .clicked()
        {
            app.screen = Screen::Setup(SetupKind::Top32);
        }

        if mode_card(
            ui,
            "📊",
            tr("Higher / Lower", "Больше / Меньше"),
            tr("Which artist from your library has more fans?", "У кого из твоих артистов больше фанатов?"),
            GOOD,
            Vec2::new(w, h),
        )
        .clicked()
        {
            app.start_higher_lower();
        }

        if mode_card(
            ui,
            "🔮",
            tr("Busya", "Загадай артиста (Буся)"),
            tr("Think of an artist from your library — Busya guesses!", "Загадай артиста из базы — Буся угадает!"),
            Color32::from_rgb(197, 108, 240),
            Vec2::new(w, h),
        )
        .clicked()
        {
            app.start_busya();
        }
        ui.end_row();
    });

    ui.add_space(16.0);
    ui.label(RichText::new(tr("Original Songfull Modes", "Оригинальные режимы Songfull")).size(14.0).color(DIM).strong());
    ui.add_space(4.0);
    egui::Grid::new("original_grid").spacing(Vec2::splat(12.0)).show(ui, |ui| {
        if mode_card(
            ui,
            "⚡",
            tr("Blitz 60s", "Блиц 60 сек"),
            tr("Guess as many tracks as you can in 60 seconds!", "Угадай максимум треков за 60 секунд!"),
            Color32::from_rgb(255, 121, 63),
            Vec2::new(w, h),
        )
        .clicked()
        {
            app.screen = Screen::Setup(SetupKind::Blitz);
        }

        if mode_card(
            ui,
            "❤",
            tr("Survival", "Выживание"),
            tr("Endless run with 3 lives — how far can you go?", "Бесконечный забег с 3 жизнями!"),
            Color32::from_rgb(235, 77, 75),
            Vec2::new(w, h),
        )
        .clicked()
        {
            app.screen = Screen::Setup(SetupKind::Survival);
        }

        if mode_card(
            ui,
            "⏳",
            tr("Timeline (Year)", "Хронология (Год)"),
            tr("Hear a track and pin its release year on the slider", "Услышь трек и угадай год выхода"),
            Color32::from_rgb(51, 217, 178),
            Vec2::new(w, h),
        )
        .clicked()
        {
            app.start_timeline();
        }
        ui.end_row();

        if mode_card(
            ui,
            "🎉",
            tr("Party Hotseat", "Вечеринка (1 ПК)"),
            tr("2–8 players on one keyboard with buzzers (1..8)", "2–8 игроков за одним ПК с кнопками (1..8)"),
            Color32::from_rgb(255, 77, 141),
            Vec2::new(w, h),
        )
        .clicked()
        {
            app.screen = Screen::Setup(SetupKind::Party);
        }

        if mode_card(
            ui,
            "⚔",
            tr("Online 1v1 Duel", "Онлайн Дуэль 1v1"),
            tr("Host or join a live TCP duel with Elo rating", "Создай или войди в дуэль по IP с рейтингом Эло"),
            ACCENT,
            Vec2::new(w, h),
        )
        .clicked()
        {
            app.screen = Screen::Online;
        }

        if mode_card(
            ui,
            "🎶",
            tr("My Library", "Моя Медиатека"),
            tr("Sync Yandex, Spotify, Deezer, or local music files", "Синхронизация Яндекс, Spotify, Deezer и файлов"),
            Color32::from_rgb(90, 170, 255),
            Vec2::new(w, h),
        )
        .clicked()
        {
            app.screen = Screen::Library;
        }
        ui.end_row();
    });
}

/// Fetches a curated Deezer Global Top playlist so users can try every mode immediately.
pub fn load_demo_pack(app: &mut SongfullApp) {
    app.spawn_import("Loading Deezer Demo Pack…", |status| {
        let cb = |s: String| {
            if let Ok(mut g) = status.lock() {
                *g = s;
            }
        };
        // Deezer Global Top 100 playlist id: 3155776842
        let (name, tracks) = crate::providers::deezer::playlist("3155776842", &cb)?;
        Ok(ImportOutput {
            lists: vec![(format!("Demo: {name}"), Source::Deezer, tracks)],
            spotify_refresh: None,
        })
    });
}
