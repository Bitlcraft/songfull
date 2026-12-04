//! Player Profile, stats, Elo rank, Top-32 hall of fame, and Settings.

use egui::{RichText, Ui};

use crate::app::SongfullApp;
use crate::i18n::{set_lang, tr, Lang};
use crate::net::rank_name;
use crate::storage::{self, StartPos};
use crate::ui::{card, centered, pill, stat, subtle, title, ACCENT, ACCENT2, GOOD, WARN};
use crate::util::msk_today;

pub fn show(app: &mut SongfullApp, ui: &mut Ui) {
    centered(ui, 860.0, |ui| {
        let (lvl, xp_cur, xp_need) = app.profile.level();
        let (rank, rcol) = rank_name(app.profile.elo);
        let streak = app.profile.streak(msk_today());

        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        title(ui, &app.nickname());
                        pill(ui, &format!("Level {lvl}"), ACCENT);
                        pill(ui, &format!("{rank} · {} Elo", app.profile.elo), rcol);
                    });
                    ui.add_space(6.0);
                    let frac = xp_cur as f32 / xp_need.max(1) as f32;
                    ui.add(egui::ProgressBar::new(frac).text(format!("{xp_cur} / {xp_need} XP")));
                });
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                stat(ui, &format!("{} ♫", app.profile.notes), tr("Notes (Sogly)", "Соглы"), WARN);
                ui.add_space(28.0);
                stat(ui, &format!("🔥 {streak}"), tr("Daily Streak", "Стрик дейлика"), ACCENT2);
                ui.add_space(28.0);
                let acc = if app.profile.rounds > 0 {
                    format!("{}%", app.profile.guessed * 100 / app.profile.rounds)
                } else {
                    "—".into()
                };
                stat(ui, &acc, tr("Accuracy", "Точность"), GOOD);
                ui.add_space(28.0);
                stat(ui, &app.profile.games.to_string(), tr("Games Played", "Игр сыграно"), ACCENT);
                ui.add_space(28.0);
                stat(ui, &format!("{}/{}", app.profile.duel_wins, app.profile.duel_losses), tr("Duels W/L", "Дуэли П/П"), rcol);
            });
        });

        ui.add_space(14.0);

        // Settings
        card(ui, |ui| {
            ui.label(RichText::new(tr("⚙ Settings", "⚙ Настройки")).size(20.0).strong());
            ui.add_space(8.0);

            let mut changed = false;
            ui.horizontal(|ui| {
                ui.label(tr("Nickname:", "Никнейм:"));
                changed |= ui.text_edit_singleline(&mut app.settings.nickname).changed();
            });

            ui.horizontal(|ui| {
                ui.label(tr("Language:", "Язык:"));
                if ui.selectable_label(app.settings.lang == Lang::Ru, "Русский").clicked() {
                    app.settings.lang = Lang::Ru;
                    set_lang(Lang::Ru);
                    changed = true;
                }
                if ui.selectable_label(app.settings.lang == Lang::En, "English").clicked() {
                    app.settings.lang = Lang::En;
                    set_lang(Lang::En);
                    changed = true;
                }
            });

            changed |= ui
                .checkbox(&mut app.settings.hard, tr("Hard mode (shorter clips: 0.5s → 8s)", "Хард-режим (короче фрагменты: 0.5с → 8с)"))
                .changed();
            changed |= ui
                .checkbox(&mut app.settings.autoplay, tr("Autoplay each round", "Автовоспроизведение каждого раунда"))
                .changed();

            ui.horizontal(|ui| {
                ui.label(tr("Fragment start:", "Начало фрагмента:"));
                if ui.selectable_label(app.settings.start == StartPos::Intro, tr("Intro (0:00)", "Интро (0:00)")).clicked() {
                    app.settings.start = StartPos::Intro;
                    changed = true;
                }
                if ui.selectable_label(app.settings.start == StartPos::Random, tr("Random middle", "Случайный момент")).clicked() {
                    app.settings.start = StartPos::Random;
                    changed = true;
                }
            });

            if changed {
                storage::save("settings.json", &app.settings);
            }
        });

        // Hall of fame (Top-32 winners + Records)
        if !app.profile.best.is_empty() || !app.profile.top32.is_empty() {
            ui.add_space(14.0);
            ui.columns(2, |cols| {
                card(&mut cols[0], |ui| {
                    ui.label(RichText::new(tr("🏅 Personal Bests", "🏅 Личные рекорды")).size(18.0).strong());
                    ui.add_space(6.0);
                    for (k, v) in &app.profile.best {
                        if *v == i64::MIN {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            subtle(ui, k);
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(v.to_string()).strong().color(GOOD));
                            });
                        });
                    }
                });

                card(&mut cols[1], |ui| {
                    ui.label(RichText::new(tr("🏆 Top-32 Champions", "🏆 Чемпионы Топ-32")).size(18.0).strong());
                    ui.add_space(6.0);
                    if app.profile.top32.is_empty() {
                        subtle(ui, tr("No tournament winners yet.", "Победителей пока нет."));
                    } else {
                        for (date, track) in app.profile.top32.iter().rev().take(8) {
                            ui.label(format!("{date} · {track}"));
                        }
                    }
                });
            });
        }
    });
}
