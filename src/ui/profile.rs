//! Player Profile, stats, Elo rank, Top-32 hall of fame, and Settings — Stitch high-craft UI.

use egui::{Align2, Layout, Stroke, Ui, Vec2};

use crate::app::SongfullApp;
use crate::i18n::{set_lang, tr, Lang};
use crate::net::rank_name;
use crate::storage::{self, StartPos};
use crate::ui::{
    alpha, bold_text, card, card_min_h, centered, font_bold, pill, segmented_control, stat, subtle, title,
    toggle_switch, xp_bar, ACCENT, ACCENT2, GOOD, TEXT, WARN,
};
use crate::util::msk_today;

fn mode_label(key: &str) -> &str {
    match key {
        "daily" => tr("Daily Challenge", "Ежедневная игра"),
        "playlist" => tr("Playlists", "Плейлисты"),
        "marathon" => tr("Artist Marathon", "Марафон"),
        "random" => tr("Random 5", "Случайный режим"),
        "blitz" => tr("Blitz 60s", "Блиц 60 сек"),
        "survival" => tr("Survival", "Выживание"),
        "higher_lower" => tr("Higher / Lower", "Больше / Меньше"),
        "top32" => tr("Top-32 Tournament", "Турнир Топ-32"),
        "busya" => tr("Busya", "Буся"),
        "timeline" => tr("Timeline (Year)", "Хронология"),
        "duel" => tr("1v1 Duel", "Дуэль 1v1"),
        other => other,
    }
}

pub fn show(app: &mut SongfullApp, ui: &mut Ui) {
    centered(ui, 920.0, |ui| {
        let (lvl, xp_cur, xp_need) = app.profile.level();
        let (rank, rcol) = rank_name(app.profile.elo);
        let streak = app.profile.streak(msk_today());
        let nick = app.nickname();

        card(ui, |ui| {
            ui.horizontal(|ui| {
                // Monogram Avatar badge
                let (av, _) = ui.allocate_exact_size(Vec2::splat(48.0), egui::Sense::hover());
                let initial = nick.chars().next().unwrap_or('P').to_uppercase().to_string();
                ui.painter().circle_filled(av.center(), 24.0, alpha(ACCENT, 44));
                ui.painter().circle_stroke(av.center(), 24.0, Stroke::new(1.5_f32, ACCENT));
                ui.painter().text(av.center(), Align2::CENTER_CENTER, initial, font_bold(20.0), ACCENT);

                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        title(ui, &nick);
                        pill(ui, &format!("Level {lvl}"), ACCENT);
                        pill(ui, &format!("{rank} · {} Elo", app.profile.elo), rcol);
                    });
                });
            });
            ui.add_space(12.0);
            let frac = xp_cur as f32 / xp_need.max(1) as f32;
            xp_bar(ui, frac, &format!("{xp_cur} / {xp_need} XP"));
            ui.add_space(16.0);

            let acc = if app.profile.rounds > 0 {
                format!("{}%", app.profile.guessed * 100 / app.profile.rounds)
            } else {
                "—".into()
            };
            ui.columns(5, |cols| {
                stat(&mut cols[0], &format!("{}", app.profile.notes), tr("Notes", "Соглы"), WARN);
                stat(&mut cols[1], &format!("{streak}"), tr("Daily Streak", "Стрик"), ACCENT2);
                stat(&mut cols[2], &acc, tr("Accuracy", "Точность"), GOOD);
                stat(&mut cols[3], &app.profile.games.to_string(), tr("Games", "Игр"), ACCENT);
                stat(&mut cols[4], &format!("{}/{}", app.profile.duel_wins, app.profile.duel_losses), tr("Duels W/L", "Дуэли"), rcol);
            });
        });

        ui.add_space(14.0);

        // Settings card with sleek segmented controls & pill toggle switches
        card(ui, |ui| {
            ui.label(bold_text(tr("Settings", "Настройки"), 19.0, TEXT));
            ui.add_space(10.0);

            let mut changed = false;
            ui.horizontal(|ui| {
                ui.label(bold_text(tr("Nickname", "Никнейм"), 14.0, TEXT));
                ui.add_space(12.0);
                changed |= ui
                    .add(egui::TextEdit::singleline(&mut app.settings.nickname).desired_width(240.0).margin(egui::Margin::symmetric(10, 7)))
                    .changed();
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(bold_text(tr("Language", "Язык"), 14.0, TEXT));
                ui.add_space(12.0);
                if segmented_control(ui, "prof_lang", &mut app.settings.lang, &[(Lang::Ru, "Русский"), (Lang::En, "English")]) {
                    set_lang(app.settings.lang);
                    changed = true;
                }
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(bold_text(tr("Fragment start", "Начало фрагмента"), 14.0, TEXT));
                ui.add_space(12.0);
                if segmented_control(
                    ui,
                    "prof_start",
                    &mut app.settings.start,
                    &[
                        (StartPos::Intro, tr("Intro (0:00)", "Интро (0:00)")),
                        (StartPos::Random, tr("Random middle", "Случайный момент")),
                    ],
                ) {
                    changed = true;
                }
            });

            ui.add_space(10.0);
            changed |= toggle_switch(
                ui,
                &mut app.settings.hard,
                tr("Hard mode (shorter clips: 0.5s → 8s)", "Хард-режим (короче фрагменты: 0.5с → 8с)"),
            );
            ui.add_space(4.0);
            changed |= toggle_switch(
                ui,
                &mut app.settings.autoplay,
                tr("Autoplay each round", "Автовоспроизведение каждого раунда"),
            );

            if changed {
                storage::save("settings.json", &app.settings);
            }

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(8.0);
            let dpath = storage::data_dir();
            ui.horizontal(|ui| {
                subtle(ui, &format!("{}: {}", tr("Data & crash.log folder", "Папка данных и crash.log"), dpath.display()));
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::ui::secondary_button(ui, tr("Open Folder", "Открыть папку")).clicked() {
                        let _ = open::that(&dpath);
                    }
                });
            });
        });

        if !app.profile.best.is_empty() || !app.profile.top32.is_empty() {
            ui.add_space(14.0);
            ui.columns(2, |cols| {
                card_min_h(&mut cols[0], 190.0, |ui| {
                    ui.label(bold_text(tr("Personal Bests", "Личные рекорды"), 17.5, TEXT));
                    ui.add_space(8.0);
                    for (k, v) in &app.profile.best {
                        if *v == i64::MIN {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            subtle(ui, mode_label(k));
                            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(bold_text(v.to_string(), 14.0, GOOD));
                            });
                        });
                    }
                });

                card_min_h(&mut cols[1], 190.0, |ui| {
                    ui.label(bold_text(tr("Top-32 Champions", "Чемпионы Топ-32"), 17.5, TEXT));
                    ui.add_space(8.0);
                    if app.profile.top32.is_empty() {
                        subtle(ui, tr("No tournament winners yet.", "Победителей пока нет."));
                    } else {
                        for (date, track) in app.profile.top32.iter().rev().take(8) {
                            ui.add(egui::Label::new(format!("{date} · {track}")).truncate());
                        }
                    }
                });
            });
        }
    });
}
