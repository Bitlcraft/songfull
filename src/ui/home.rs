//! Home & Solo hub screens — responsive midnight-studio layout.

use egui::{Color32, Layout, RichText, Ui, Vec2};

use crate::app::{ImportOutput, Screen, SetupKind, SongfullApp};
use crate::i18n::{tr, tracks_word};
use crate::model::Source;
use crate::ui::{
    accent_button, card, centered, grid_metrics, mode_card, pill, secondary_button, section_label, subtle, title,
    ACCENT, ACCENT2, GOOD, WARN,
};
use crate::util::{fmt_hms, msk_today, seconds_to_msk_midnight};

pub fn show_home(app: &mut SongfullApp, ui: &mut Ui) {
    centered(ui, 1020.0, |ui| {
        // Hero banner
        card(ui, |ui| {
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

        ui.add_space(14.0);

        // Onboarding if library is empty
        if app.lib.tracks.is_empty() {
            card(ui, |ui| {
                ui.label(RichText::new(tr("Your library is empty!", "Твоя медиатека пока пуста!")).size(19.0).strong().color(WARN));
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
                ui.label(RichText::new(tr("📅 Daily Challenge", "📅 Ежедневная игра")).size(21.0).strong());
                pill(ui, &format!("⏱ {countdown}"), ACCENT);
                if streak > 0 {
                    pill(ui, &format!("🔥 {streak}"), WARN);
                }
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn_lbl = if played_today.is_some() {
                        tr("Replay Today", "Переиграть")
                    } else {
                        tr("▶ Play Daily", "▶ Играть дейлик")
                    };
                    if accent_button(ui, btn_lbl, ACCENT).clicked() {
                        app.start_daily(today, false);
                    }
                    if secondary_button(ui, tr("Archive", "Архив")).clicked() {
                        app.screen = Screen::Setup(SetupKind::DailyArchive);
                    }
                });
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
                let squares: String = res.rows.iter().map(|r| if r.is_some() { "🟩" } else { "🟥" }).collect();
                ui.label(
                    RichText::new(format!("{} {} · {} {}", tr("Today:", "Сегодня:"), squares, res.score, tr("pts", "очк.")))
                        .strong()
                        .color(GOOD),
                );
            }
        });

        ui.add_space(18.0);
        show_mode_grid(app, ui);

        // Recent playlists (responsive grid)
        if !app.lib.playlists.is_empty() {
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                section_label(ui, tr("YOUR PLAYLISTS", "ТВОИ ПЛЕЙЛИСТЫ"));
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr("All playlists →", "Все плейлисты →")).clicked() {
                        app.screen = Screen::Setup(SetupKind::Playlist);
                    }
                });
            });
            ui.add_space(6.0);
            let playlists: Vec<_> = app.lib.playlists.iter().take(6).cloned().collect();
            let gap = 12.0;
            let (cols, item_w) = grid_metrics(ui.available_width(), 270.0, 3, gap);
            egui::Grid::new("home_playlists").spacing(Vec2::splat(gap)).show(ui, |ui| {
                for (i, p) in playlists.iter().enumerate() {
                    let count = app.lib.playlist_indices(p).len();
                    let resp = mode_card(
                        ui,
                        "🎧",
                        &p.name,
                        &format!("{} · {}", tracks_word(count), p.source.label()),
                        p.source.color(),
                        Vec2::new(item_w, 84.0),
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
    centered(ui, 1020.0, |ui| {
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
    let gap = 12.0;
    let (cols, w) = grid_metrics(ui.available_width(), 270.0, 3, gap);
    let h = 96.0;

    section_label(ui, tr("SONGLESS CLASSICS", "КЛАССИКА СОНГЛЕСС"));
    ui.add_space(6.0);

    let classics = [
        ("🎵", tr("Playlists", "Плейлисты"), tr("Classic, Lite, Reverse, Emoji & Covers", "Классика, Лайт, Реверс, Эмодзи, Картинки"), ACCENT, 0),
        ("🏃", tr("Marathon", "Марафон"), tr("Up to 20 tracks of one favorite artist", "До 20 треков любимого исполнителя"), ACCENT2, 1),
        ("🎲", tr("Random 5", "Случайный"), tr("5 random tracks by genre or all library", "5 случайных треков по жанру или всей базе"), Color32::from_rgb(52, 172, 224), 2),
        ("🏆", tr("Top-32", "Топ-32"), tr("Knockout bracket for your #1 track", "Турнирная сетка на вылет среди треков"), WARN, 3),
        ("📊", tr("Higher / Lower", "Больше / Меньше"), tr("Which artist has more Deezer fans?", "У какого артиста больше фанатов?"), GOOD, 4),
        ("🔮", tr("Busya", "Буся (Артист)"), tr("Think of an artist — Busya guesses!", "Загадай артиста из базы — Буся угадает!"), Color32::from_rgb(197, 108, 240), 5),
    ];

    egui::Grid::new("classics_grid").spacing(Vec2::splat(gap)).show(ui, |ui| {
        for (i, (icon, name, desc, col, id)) in classics.into_iter().enumerate() {
            if mode_card(ui, icon, name, desc, col, Vec2::new(w, h)).clicked() {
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

    ui.add_space(16.0);
    section_label(ui, tr("ORIGINAL SONGFULL MODES", "ОРИГИНАЛЬНЫЕ РЕЖИМЫ SONGFULL"));
    ui.add_space(6.0);

    let originals = [
        ("⚡", tr("Blitz 60s", "Блиц 60 сек"), tr("Guess max tracks in 60 seconds!", "Угадай максимум треков за 60 секунд!"), Color32::from_rgb(255, 121, 63), 0),
        ("❤", tr("Survival", "Выживание"), tr("Endless run with 3 hearts", "Бесконечный забег с 3 жизнями"), Color32::from_rgb(244, 75, 92), 1),
        ("⏳", tr("Timeline (Year)", "Хронология (Год)"), tr("Pin the release year on the ruler", "Услышь трек и угадай год выхода"), Color32::from_rgb(51, 217, 178), 2),
        ("🎉", tr("Party Hotseat", "Вечеринка (1 ПК)"), tr("2–8 players on one keyboard (1..8)", "2–8 игроков за одним ПК (1..8)"), ACCENT2, 3),
        ("⚔", tr("Online 1v1 Duel", "Онлайн Дуэль 1v1"), tr("Host or join a live TCP duel (Elo)", "Создай или войди в дуэль по IP (Эло)"), ACCENT, 4),
        ("🎶", tr("My Library", "Моя Медиатека"), tr("Sync Yandex, Spotify, Deezer & files", "Синхронизация сервисов и файлов"), Color32::from_rgb(90, 170, 255), 5),
    ];

    egui::Grid::new("original_grid").spacing(Vec2::splat(gap)).show(ui, |ui| {
        for (i, (icon, name, desc, col, id)) in originals.into_iter().enumerate() {
            if mode_card(ui, icon, name, desc, col, Vec2::new(w, h)).clicked() {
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

/// Fetches a curated Deezer Global Top playlist so users can try every mode immediately.
pub fn load_demo_pack(app: &mut SongfullApp) {
    app.spawn_import("Loading Deezer Demo Pack…", |status| {
        let cb = |s: String| {
            if let Ok(mut g) = status.lock() {
                *g = s;
            }
        };
        let (name, tracks) = crate::providers::deezer::playlist("3155776842", &cb)?;
        Ok(ImportOutput {
            lists: vec![(format!("Demo: {name}"), Source::Deezer, tracks)],
            spotify_refresh: None,
        })
    });
}
