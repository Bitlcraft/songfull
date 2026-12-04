//! Player Profile, stats, Elo rank, Top-32 hall of fame, and Settings.

use egui::{Layout, RichText, Ui};

use crate::app::SongfullApp;
use crate::i18n::{set_lang, tr, Lang};
use crate::net::rank_name;
use crate::storage::{self, StartPos};
use crate::ui::{card, card_min_h, centered, pill, stat, subtle, title, ACCENT, ACCENT2, GOOD, WARN};
use crate::util::msk_today;

pub fn show(app: &mut SongfullApp, ui: &mut Ui) {
    centered(ui, 900.0, |ui| {
        let (lvl, xp_cur, xp_need) = app.profile.level();
        let (rank, rcol) = rank_name(app.profile.elo);
        let streak = app.profile.streak(msk_today());

        card(ui, |ui| {
            ui.horizontal(|ui| {
                title(ui, &app.nickname());
                pill(ui, &format!("Level {lvl}"), ACCENT);
                pill(ui, &format!("{rank} · {} Elo", app.profile.elo), rcol);
            });
            ui.add_space(8.0);
            let frac = xp_cur as f32 / xp_need.max(1) as f32;
            ui.add(egui::ProgressBar::new(frac).desired_width(ui.available_width()).text(format!("{xp_cur} / {xp_need} XP")));
            ui.add_space(14.0);

            let acc = if app.profile.rounds > 0 {
                format!("{}%", app.profile.guessed * 100 / app.profile.rounds)
            } else {
                "—".into()
            };
            ui.columns(5, |cols| {
                stat(&mut cols[0], &format!("{} ♫", app.profile.notes), tr("Notes", "Соглы"), WARN);
                stat(&mut cols[1], &format!("🔥 {streak}"), tr("Daily Streak", "Стрик"), ACCENT2);
                stat(&mut cols[2], &acc, tr("Accuracy", "Точность"), GOOD);
                stat(&mut cols[3], &app.profile.games.to_string(), tr("Games", "Игр"), ACCENT);
                stat(&mut cols[4], &format!("{}/{}", app.profile.duel_wins, app.profile.duel_losses), tr("Duels W/L", "Дуэли"), rcol);
            });
        });

        ui.add_space(14.0);

        // Settings
        card(ui, |ui| {
            ui.label(RichText::new(tr("⚙ Settings", "⚙ Настройки")).size(19.0).strong());
            ui.add_space(8.0);

            let mut changed = false;
            ui.horizontal(|ui| {
                ui.label(tr("Nickname:", "Никнейм:"));
                changed |= ui.text_edit_singleline(&mut app.settings.nickname).changed();
            });

            ui.horizontal(|ui| {
                ui.label(tr("Language:", "Язык:"));
                if ui.selectable_label(app.settings.lang == Lang::Ru, "🇷🇺 Русский").clicked() {
                    app.settings.lang = Lang::Ru;
                    set_lang(Lang::Ru);
                    changed = true;
                }
                if ui.selectable_label(app.settings.lang == Lang::En, "🇬🇧 English").clicked() {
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

        if !app.profile.best.is_empty() || !app.profile.top32.is_empty() {
            ui.add_space(14.0);
            ui.columns(2, |cols| {
                card_min_h(&mut cols[0], 180.0, |ui| {
                    ui.label(RichText::new(tr("🏅 Personal Bests", "🏅 Личные рекорды")).size(17.5).strong());
                    ui.add_space(6.0);
                    for (k, v) in &app.profile.best {
                        if *v == i64::MIN {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            subtle(ui, k);
                            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(v.to_string()).strong().color(GOOD));
                            });
                        });
                    }
                });

                card_min_h(&mut cols[1], 180.0, |ui| {
                    ui.label(RichText::new(tr("🏆 Top-32 Champions", "🏆 Чемпионы Топ-32")).size(17.5).strong());
                    ui.add_space(6.0);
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
