//! Setup / picker screens for Playlists, Marathon, Random, Daily Archive,
//! Blitz, Survival, Top-32, and Party Hotseat.

use egui::{Layout, RichText, Ui, Vec2};

use crate::app::{Screen, SetupKind, SongfullApp};
use crate::game::{Format, Kind};
use crate::i18n::{tr, tracks_word};
use crate::party::PartySession;
use crate::storage::StartPos;
use crate::ui::icons::Icon;
use crate::ui::{
    accent_button, alpha, back_button, bold_text, card, centered, custom_button, filter_chip, grid_metrics,
    icon_button, pill, search_input, secondary_button, segmented_control, slim_slider, subtle, title, ACCENT, ACCENT2,
    BAD, CARD, DIM, GOOD, TEXT, WARN,
};
use crate::util::msk_today;

pub struct SetupUi {
    pub format: Format,
    pub count: usize,
    pub selected_playlist: Option<String>,
    pub selected_genre: Option<String>,
    pub artist_filter: String,
    pub party_players: Vec<String>,
    pub party_rounds: usize,
    /// Optional playlist filter for Blitz / Survival / Party (None = global library).
    pub source_playlist: Option<String>,
}

impl Default for SetupUi {
    fn default() -> Self {
        Self {
            format: Format::Classic,
            count: 10,
            selected_playlist: None,
            selected_genre: None,
            artist_filter: String::new(),
            party_players: vec!["Player 1".into(), "Player 2".into()],
            party_rounds: 10,
            source_playlist: None,
        }
    }
}

fn format_picker(ui: &mut Ui, id: &str, fmt: &mut Format, allowed: &[Format]) {
    let items: Vec<(Format, &str)> = allowed.iter().map(|&f| (f, f.name())).collect();
    segmented_control(ui, id, fmt, &items);
    ui.add_space(4.0);
    subtle(ui, fmt.desc());
}

fn playlist_source_picker(app: &mut SongfullApp, ui: &mut Ui) {
    if app.lib.playlists.is_empty() {
        return;
    }
    ui.add_space(8.0);
    ui.label(bold_text(tr("Track source", "Источник треков"), 14.0, TEXT));
    ui.horizontal_wrapped(|ui| {
        if filter_chip(ui, app.setup_ui.source_playlist.is_none(), tr("Entire Library", "Вся медиатека"), ACCENT) {
            app.setup_ui.source_playlist = None;
        }
        for p in &app.lib.playlists {
            let sel = app.setup_ui.source_playlist.as_deref() == Some(p.id.as_str());
            if filter_chip(ui, sel, &p.name, p.source.color()) {
                app.setup_ui.source_playlist = Some(p.id.clone());
            }
        }
    });
}

fn resolve_source_pool(app: &SongfullApp) -> Vec<usize> {
    if let Some(pid) = &app.setup_ui.source_playlist {
        if let Some(p) = app.lib.playlists.iter().find(|p| p.id == *pid) {
            return app.lib.playlist_indices(p);
        }
    }
    app.lib.playable()
}

pub fn show(app: &mut SongfullApp, ui: &mut Ui, kind: SetupKind) {
    centered(ui, 860.0, |ui| {
        if back_button(ui) {
            app.screen = match kind {
                SetupKind::DailyArchive => Screen::Home,
                SetupKind::Party => Screen::Online,
                _ => Screen::Solo,
            };
            return;
        }
        ui.add_space(6.0);

        match kind {
            SetupKind::Playlist => show_playlist(app, ui),
            SetupKind::Marathon => show_marathon(app, ui),
            SetupKind::Random => show_random(app, ui),
            SetupKind::DailyArchive => show_daily_archive(app, ui),
            SetupKind::Blitz => show_endless(app, ui, true),
            SetupKind::Survival => show_endless(app, ui, false),
            SetupKind::Top32 => show_top32(app, ui),
            SetupKind::Party => show_party(app, ui),
        }
    });
}

fn show_playlist(app: &mut SongfullApp, ui: &mut Ui) {
    title(ui, tr("Playlists", "Плейлисты"));
    subtle(ui, tr("Pick a playlist (or your entire library) and a format.", "Выбери плейлист (или всю медиатеку) и формат."));
    ui.add_space(10.0);

    card(ui, |ui| {
        ui.label(bold_text(tr("Format", "Формат"), 14.0, TEXT));
        format_picker(ui, "pl_fmt", &mut app.setup_ui.format, &Format::ALL);
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(bold_text(format!("{}: {}", tr("Tracks per game", "Треков в игре"), app.setup_ui.count), 13.5, TEXT));
            ui.add_space(10.0);
            let mut c = app.setup_ui.count as f32;
            if slim_slider(ui, &mut c, 5.0, 50.0, 220.0) {
                app.setup_ui.count = c.round() as usize;
            }
        });
    });

    ui.add_space(10.0);

    let all_pool = app.lib.playable();
    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(bold_text(tr("Entire Library", "Вся медиатека"), 16.0, TEXT));
            pill(ui, &tracks_word(all_pool.len()), ACCENT);
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if custom_button(ui, tr("Play", "Играть"), Some(Icon::Play), ACCENT, true, 108.0, 36.0).clicked() {
                    let fmt = app.setup_ui.format;
                    let cnt = app.setup_ui.count;
                    app.start_guess(
                        Kind::Playlist,
                        tr("Entire Library", "Вся медиатека").into(),
                        "playlist",
                        fmt,
                        all_pool.clone(),
                        cnt,
                        all_pool.clone(),
                    );
                }
            });
        });
    });

    ui.add_space(8.0);
    let playlists = app.lib.playlists.clone();
    for p in playlists {
        let pool = app.lib.playlist_indices(&p);
        let highlighted = app.setup_ui.selected_playlist.as_deref() == Some(p.id.as_str());
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(&p.name)
                            .size(15.5)
                            .strong()
                            .color(if highlighted { ACCENT2 } else { egui::Color32::WHITE }),
                    )
                    .truncate(),
                );
                pill(ui, p.source.label(), p.source.color());
                pill(ui, &tracks_word(pool.len()), DIM);
                if !p.in_global {
                    pill(ui, tr("Guest", "Гостевой"), WARN);
                }
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if secondary_button(ui, tr("▶ Play", "▶ Играть")).clicked() {
                        let fmt = app.setup_ui.format;
                        let cnt = app.setup_ui.count;
                        // Scope autocomplete suggestions to THIS playlist so tracks from other users are easy to find!
                        app.start_guess(Kind::Playlist, p.name.clone(), "playlist", fmt, pool.clone(), cnt, pool);
                    }
                });
            });
        });
        ui.add_space(6.0);
    }
}

fn show_marathon(app: &mut SongfullApp, ui: &mut Ui) {
    title(ui, tr("Artist Marathon", "Марафон по артисту"));
    subtle(ui, tr("Guess up to 20 tracks of one artist from your library.", "Угадай до 20 треков одного исполнителя из твоей базы."));
    ui.add_space(10.0);

    card(ui, |ui| {
        ui.label(bold_text(tr("Format", "Формат"), 14.0, TEXT));
        format_picker(ui, "mar_fmt", &mut app.setup_ui.format, &[Format::Classic, Format::Lite, Format::Reverse]);
        ui.add_space(10.0);
        search_input(ui, "mar_art", &mut app.setup_ui.artist_filter, tr("Search artist…", "Поиск артиста…"), ui.available_width());
    });

    ui.add_space(10.0);
    let q = app.setup_ui.artist_filter.to_lowercase();
    let artists: Vec<_> = app
        .lib
        .artists()
        .into_iter()
        .filter(|(name, idxs)| idxs.len() >= 3 && (q.is_empty() || name.to_lowercase().contains(&q)))
        .collect();

    if artists.is_empty() {
        subtle(ui, tr("No artists with 3+ tracks found.", "Не найдено артистов с 3+ треками."));
        return;
    }

    for (name, idxs) in artists.into_iter().take(40) {
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::Label::new(RichText::new(&name).size(15.5).strong()).truncate());
                pill(ui, &tracks_word(idxs.len()), ACCENT2);
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if secondary_button(ui, tr("▶ Marathon", "▶ Марафон")).clicked() {
                        let fmt = app.setup_ui.format;
                        let sugg = idxs.clone();
                        app.start_guess(
                            Kind::Marathon,
                            format!("{} — {name}", tr("Marathon", "Марафон")),
                            "marathon",
                            fmt,
                            idxs,
                            20,
                            sugg,
                        );
                    }
                });
            });
        });
        ui.add_space(6.0);
    }
}

fn show_random(app: &mut SongfullApp, ui: &mut Ui) {
    title(ui, tr("Random 5", "Случайный режим"));
    subtle(ui, tr("5 random tracks from a genre or your entire library.", "5 случайных треков по жанру или из всей библиотеки."));
    ui.add_space(10.0);

    card(ui, |ui| {
        ui.label(bold_text(tr("Format", "Формат"), 14.0, TEXT));
        format_picker(ui, "rnd_fmt", &mut app.setup_ui.format, &Format::ALL);
        ui.add_space(10.0);
        ui.label(bold_text(tr("Genre", "Жанр"), 14.0, TEXT));
        ui.horizontal_wrapped(|ui| {
            if filter_chip(ui, app.setup_ui.selected_genre.is_none(), tr("All genres", "Все жанры"), ACCENT) {
                app.setup_ui.selected_genre = None;
            }
            for (g, cnt) in app.lib.genres().into_iter().take(24) {
                let sel = app.setup_ui.selected_genre.as_deref() == Some(g.as_str());
                if filter_chip(ui, sel, &format!("{g} ({cnt})"), ACCENT) {
                    app.setup_ui.selected_genre = Some(g);
                }
            }
        });
        ui.add_space(14.0);
        if custom_button(ui, tr("Start Random 5", "Старт (5 треков)"), Some(Icon::Shuffle), ACCENT, true, 160.0, 40.0).clicked() {
            let pool: Vec<usize> = match &app.setup_ui.selected_genre {
                Some(g) => app
                    .lib
                    .playable()
                    .into_iter()
                    .filter(|&i| app.lib.tracks[i].genre.as_deref() == Some(g.as_str()))
                    .collect(),
                None => app.lib.playable(),
            };
            let title = match &app.setup_ui.selected_genre {
                Some(g) => format!("{} — {g}", tr("Random", "Случайный")),
                None => tr("Random 5", "Случайный").into(),
            };
            let fmt = app.setup_ui.format;
            let sugg = pool.clone();
            app.start_guess(Kind::Random, title, "random", fmt, pool, 5, sugg);
        }
    });
}

fn show_daily_archive(app: &mut SongfullApp, ui: &mut Ui) {
    title(ui, tr("Daily Archive (Last 30 Days)", "Архив дейликов (30 дней)"));
    subtle(ui, tr("Play any missed day from the last month.", "Сыграй любой пропущенный день за последний месяц."));
    ui.add_space(10.0);

    let today = msk_today();
    let gap = 8.0;
    let (cols, item_w) = grid_metrics(ui.available_width(), 120.0, 6, gap);
    egui::Grid::new("archive_grid").spacing(Vec2::splat(gap)).show(ui, |ui| {
        for d in 0..30 {
            let date = today - chrono::Duration::days(d);
            let key = date.to_string();
            let done = app.profile.daily.get(&key);
            let lbl = match done {
                Some(r) => format!("{}\n✓ {} pts", date.format("%d.%m"), r.score),
                None => format!("{}\n?", date.format("%d.%m")),
            };
            let fill = if done.is_some() { alpha(GOOD, 45) } else { CARD };
            if ui
                .add(
                    egui::Button::new(RichText::new(lbl).size(13.5))
                        .fill(fill)
                        .min_size(Vec2::new(item_w, 58.0)),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                app.start_daily(date, d > 0);
            }
            if (d as usize + 1) % cols == 0 {
                ui.end_row();
            }
        }
    });
}

fn show_endless(app: &mut SongfullApp, ui: &mut Ui, blitz: bool) {
    if blitz {
        title(ui, tr("Blitz 60s", "Блиц 60 секунд"));
        subtle(ui, tr("One try per track, 60 seconds on the clock. Speed gives bonus points!", "Одна попытка на трек, 60 секунд на таймере. Скорость даёт бонус!"));
    } else {
        title(ui, tr("Survival (3 Lives)", "Выживание (3 жизни)"));
        subtle(ui, tr("Endless tracks from your library until you lose all 3 hearts.", "Бесконечные треки из твоей медиатеки, пока не закончатся 3 сердца."));
    }
    ui.add_space(10.0);

    card(ui, |ui| {
        ui.label(bold_text(tr("Format", "Формат"), 14.0, TEXT));
        let allowed: &[Format] = if blitz {
            &[Format::Lite, Format::Classic, Format::Cover]
        } else {
            &Format::ALL
        };
        if !allowed.contains(&app.setup_ui.format) {
            app.setup_ui.format = allowed[0];
        }
        format_picker(ui, if blitz { "bl_fmt" } else { "sv_fmt" }, &mut app.setup_ui.format, allowed);
        playlist_source_picker(app, ui);

        ui.add_space(14.0);
        if custom_button(ui, tr("Start", "Начать"), Some(Icon::Play), if blitz { WARN } else { ACCENT2 }, true, 140.0, 40.0).clicked() {
            let pool = resolve_source_pool(app);
            let fmt = app.setup_ui.format;
            if blitz {
                app.start_guess(Kind::Blitz, tr("Blitz 60s", "Блиц 60 сек").into(), "blitz", fmt, pool.clone(), 999, pool);
            } else {
                app.start_guess(Kind::Survival, tr("Survival", "Выживание").into(), "survival", fmt, pool.clone(), 999, pool);
            }
        }
    });
}

fn show_top32(app: &mut SongfullApp, ui: &mut Ui) {
    title(ui, tr("🏆 Top-32 Tournament", "🏆 Турнир Топ-32"));
    subtle(ui, tr("Choose a bracket source — listen to pairs and crown your #1 favorite track!", "Выбери источник сетки — слушай пары и выбери главный трек!"));
    ui.add_space(10.0);

    let all = app.lib.playable();
    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(tr("🎵 Random 32 from Entire Library", "🎵 Случайные 32 из всей библиотеки")).strong());
            pill(ui, &tracks_word(all.len()), WARN);
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if accent_button(ui, tr("🏆 Start Bracket", "🏆 Запустить сетку"), WARN).clicked() {
                    app.start_top32(tr("Library Top-32", "Топ-32 медиатеки").into(), all.clone());
                }
            });
        });
    });

    ui.add_space(8.0);
    for p in app.lib.playlists.clone() {
        let pool = app.lib.playlist_indices(&p);
        if pool.len() < 4 {
            continue;
        }
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::Label::new(RichText::new(&p.name).strong()).truncate());
                pill(ui, &tracks_word(pool.len()), DIM);
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if secondary_button(ui, tr("🏆 Start", "🏆 Старт")).clicked() {
                        app.start_top32(format!("Top-32: {}", p.name), pool);
                    }
                });
            });
        });
        ui.add_space(6.0);
    }
}

fn show_party(app: &mut SongfullApp, ui: &mut Ui) {
    title(ui, tr("Party Hotseat (2–8 Players)", "Вечеринка на одном ПК (2–8 игроков)"));
    subtle(
        ui,
        tr(
            "Listen together! Press your number key (1..8) to buzz in first and answer.",
            "Слушайте вместе! Нажми свою цифру (1..8), чтобы перехватить ход и ответить.",
        ),
    );
    ui.add_space(10.0);

    card(ui, |ui| {
        ui.label(bold_text(tr("Format", "Формат"), 14.0, TEXT));
        if !matches!(app.setup_ui.format, Format::Lite | Format::Classic) {
            app.setup_ui.format = Format::Lite;
        }
        format_picker(ui, "pty_fmt", &mut app.setup_ui.format, &[Format::Lite, Format::Classic]);
        playlist_source_picker(app, ui);

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(bold_text(format!("{}: {}", tr("Rounds", "Раундов"), app.setup_ui.party_rounds), 13.5, TEXT));
            ui.add_space(10.0);
            let mut r = app.setup_ui.party_rounds as f32;
            if slim_slider(ui, &mut r, 5.0, 30.0, 220.0) {
                app.setup_ui.party_rounds = r.round() as usize;
            }
        });
        ui.add_space(10.0);
        ui.label(bold_text(tr("Players (Buzzer keys 1..8)", "Игроки (клавиши 1..8)"), 14.0, TEXT));

        let mut remove_idx = None;
        let can_remove = app.setup_ui.party_players.len() > 2;
        for (i, name) in app.setup_ui.party_players.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                pill(ui, &format!("[{}]", i + 1), crate::party::PLAYER_COLORS[i % 8]);
                ui.add(egui::TextEdit::singleline(name).margin(egui::Margin::symmetric(10, 6)));
                if can_remove && icon_button(ui, Icon::Close, BAD, 24.0).clicked() {
                    remove_idx = Some(i);
                }
            });
        }
        if let Some(i) = remove_idx {
            app.setup_ui.party_players.remove(i);
        }
        if app.setup_ui.party_players.len() < 8 && secondary_button(ui, tr("+ Add player", "+ Добавить игрока")).clicked() {
            let n = app.setup_ui.party_players.len() + 1;
            app.setup_ui.party_players.push(format!("Player {n}"));
        }

        ui.add_space(14.0);
        if accent_button(ui, tr("🎉 Start Party!", "🎉 Начать вечеринку!"), ACCENT2).clicked() {
            let pool = resolve_source_pool(app);
            if pool.len() < 4 {
                app.toast(tr("Need at least 4 tracks in this selection", "Нужно минимум 4 трека в этой подборке"), false);
            } else {
                let names = app.setup_ui.party_players.clone();
                let cnt = app.setup_ui.party_rounds;
                let fmt = app.setup_ui.format;
                let rand_s = app.settings.start == StartPos::Random;
                app.player.stop();
                app.party = Some(PartySession::new(&app.lib, names, pool, cnt, fmt, rand_s));
                app.screen = Screen::Party;
            }
        }
    });
}
