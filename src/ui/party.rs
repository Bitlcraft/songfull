//! Hotseat Party Mode UI (2–8 players on one keyboard with buzzers 1..8).

use egui::{Color32, CornerRadius, Key, Layout, RichText, Ui, Vec2};

use crate::app::{Screen, SongfullApp};
use crate::game::{Format, STAGES};
use crate::i18n::tr;
use crate::ui::{
    accent_button, alpha, back_button, card, centered, cover, equalizer_bars, grid_metrics, lite_choice_card, pill,
    play_button, secondary_button, stage_bar, subtle, title, ACCENT, BAD, DIM, GOOD,
};

const BUZZ_KEYS: [Key; 8] = [
    Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8,
];

pub fn show(app: &mut SongfullApp, ui: &mut Ui) {
    let mut go_back = false;
    let mut play_req: Option<(String, f32)> = None;
    let mut stop_req = false;

    centered(ui, 860.0, |ui| {
        ui.horizontal(|ui| {
            if back_button(ui) {
                go_back = true;
            }
            title(ui, tr("🎉 Party Hotseat", "🎉 Вечеринка (1 ПК)"));
            if let Some(p) = &app.party {
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    pill(ui, &format!("{}/{}", p.cur + 1, p.rounds.len()), ACCENT);
                });
            }
        });
        ui.add_space(10.0);

        let Some(p) = &mut app.party else { return };

        // Scoreboard strip
        ui.horizontal_wrapped(|ui| {
            for (i, pl) in p.players.iter().enumerate() {
                egui::Frame::default()
                    .fill(alpha(pl.color, 34))
                    .stroke(egui::Stroke::new(1.0_f32, alpha(pl.color, 90)))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.label(RichText::new(format!("[{}] {} · {}", i + 1, pl.name, pl.score)).strong().color(pl.color));
                    });
            }
        });
        ui.add_space(12.0);

        if p.finished {
            let mut sorted = p.players.clone();
            sorted.sort_by(|a, b| b.score.cmp(&a.score));
            card(ui, |ui| {
                ui.vertical_centered(|ui| {
                    title(ui, tr("🏆 Party Results!", "🏆 Итоги вечеринки!"));
                    ui.add_space(10.0);
                    for (i, pl) in sorted.iter().enumerate() {
                        ui.label(
                            RichText::new(format!("{}. {} — {} {}", i + 1, pl.name, pl.score, tr("pts", "очк.")))
                                .size(if i == 0 { 24.0 } else { 18.0 })
                                .strong()
                                .color(pl.color),
                        );
                    }
                    ui.add_space(14.0);
                    if accent_button(ui, tr("🏠 Back to Hub", "🏠 В меню"), ACCENT).clicked() {
                        go_back = true;
                    }
                });
            });
            return;
        }

        let key = p.clip_key(p.cur);
        let loading = p.loader.loading(&key);
        let has_clip = p.loader.clip(&key).is_some();
        let err_msg = p.loader.err(&key).map(String::from);
        let playing = app.player.is_playing_tag(&key);
        let prog = if playing { app.player.progress().map(|(e, _)| e) } else { None };
        let stage = p.round().stage;
        let track_idx = p.round().track;
        let revealed = p.round().revealed;
        let buzzed = p.round().buzzed_by;
        let locked = p.round().locked_out.clone();
        let options = p.round().options.clone();
        let fmt = p.format;

        // Spacebar play/pause
        if !ui.ctx().wants_keyboard_input() && ui.input(|i| i.key_pressed(Key::Space)) && has_clip {
            if playing {
                stop_req = true;
            } else {
                play_req = Some((key.clone(), STAGES[if revealed { 5 } else { stage.min(5) }]));
            }
        }

        // Keyboard buzzers 1..8
        if buzzed.is_none() && !revealed {
            for i in 0..p.players.len().min(8) {
                if ui.input(|inp| inp.key_pressed(BUZZ_KEYS[i])) {
                    p.buzz(i);
                    stop_req = true;
                }
            }
        }

        card(ui, |ui| {
            let bar_w = ui.available_width();
            ui.vertical_centered(|ui| {
                let secs = STAGES[if revealed { 5 } else { stage.min(5) }];
                if play_button(ui, playing, loading, 64.0) {
                    if playing {
                        stop_req = true;
                    } else if has_clip {
                        play_req = Some((key.clone(), secs));
                    }
                }
                equalizer_bars(ui, playing, 240.0, 24.0);
                if let Some(e) = &err_msg {
                    ui.label(RichText::new(format!("⚠ {e}")).color(BAD).size(12.5));
                }
            });
            ui.add_space(6.0);
            stage_bar(ui, &STAGES, if revealed { 5 } else { stage }, prog, bar_w);

            ui.add_space(12.0);

            if revealed {
                let t = &app.lib.tracks[track_idx];
                ui.horizontal(|ui| {
                    cover(ui, &mut app.images, t.cover.as_deref(), 88.0, &t.id);
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        if let Some(w) = p.round().winner {
                            ui.label(
                                RichText::new(format!("🏆 {} {}", p.players[w].name, tr("wins the round!", "забирает раунд!")))
                                    .size(20.0)
                                    .strong()
                                    .color(p.players[w].color),
                            );
                        } else {
                            ui.label(RichText::new(tr("Nobody guessed it", "Никто не угадал")).size(18.0).color(DIM));
                        }
                        ui.label(RichText::new(t.display()).size(18.0).strong());
                    });
                });
                ui.add_space(12.0);
                ui.vertical_centered(|ui| {
                    if accent_button(ui, tr("Next round →", "Следующий раунд →"), ACCENT).clicked() {
                        stop_req = true;
                        p.next();
                    }
                });
            } else if let Some(bp) = buzzed {
                let pl = p.players[bp].clone();
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(format!("🔔 {} {}!", pl.name, tr("buzzed in", "отвечает")))
                            .size(24.0)
                            .strong()
                            .color(pl.color),
                    );
                });
                ui.add_space(10.0);

                if fmt == Format::Lite {
                    let gap = 10.0;
                    let bw = ((ui.available_width() - gap) / 2.0).max(120.0);
                    egui::Grid::new("party_opts").num_columns(2).spacing(Vec2::splat(gap)).show(ui, |ui| {
                        for (i, &opt) in options.iter().enumerate() {
                            let t = &app.lib.tracks[opt];
                            if lite_choice_card(ui, &t.title, &t.artist(), bw, i + 1, false) {
                                p.judge(opt == track_idx);
                                stop_req = true;
                            }
                            if i % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                } else {
                    ui.vertical_centered(|ui| {
                        subtle(ui, tr("Player says the song aloud — judge their answer:", "Игрок называет трек вслух — оцените ответ:"));
                    });
                    ui.add_space(10.0);
                    ui.columns(2, |cols| {
                        cols[0].vertical_centered(|ui| {
                            if accent_button(ui, tr("✓ Correct!", "✓ Верно!"), GOOD).clicked() {
                                p.judge(true);
                                stop_req = true;
                            }
                        });
                        cols[1].vertical_centered(|ui| {
                            if accent_button(ui, tr("✕ Wrong (-20)", "✕ Ошибка (-20)"), BAD).clicked() {
                                p.judge(false);
                            }
                        });
                    });
                }
            } else {
                ui.vertical_centered(|ui| {
                    subtle(ui, tr("Press your key (1..8) or click your name to buzz in!", "Нажми свою цифру (1..8) или кликни по имени, чтобы ответить!"));
                });
                ui.add_space(10.0);
                let gap = 10.0;
                let (cols, bw) = grid_metrics(ui.available_width(), 160.0, 4, gap);
                egui::Grid::new("party_buzzers").spacing(Vec2::splat(gap)).show(ui, |ui| {
                    for i in 0..p.players.len() {
                        let is_locked = locked.contains(&i);
                        let col = p.players[i].color;
                        if ui
                            .add_enabled(
                                !is_locked,
                                egui::Button::new(RichText::new(format!("[{}] {}", i + 1, p.players[i].name)).strong().color(Color32::WHITE))
                                    .fill(if is_locked { alpha(DIM, 40) } else { col })
                                    .corner_radius(CornerRadius::same(11))
                                    .min_size(Vec2::new(bw, 44.0)),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            p.buzz(i);
                            stop_req = true;
                        }
                        if (i + 1) % cols == 0 {
                            ui.end_row();
                        }
                    }
                });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if stage + 1 < STAGES.len() && secondary_button(ui, tr("+ More seconds", "+ Больше секунд")).clicked() {
                        p.more_time();
                    }
                    if secondary_button(ui, tr("Reveal answer", "Показать ответ")).clicked() {
                        p.reveal();
                        stop_req = true;
                    }
                });
            }
        });
    });

    if stop_req {
        app.player.stop();
    }
    if let Some((key, secs)) = play_req {
        if let Some(clip) = app.party.as_ref().and_then(|p| p.loader.clip(&key)).cloned() {
            app.player.play(&clip, secs, false, key);
        }
    }
    if go_back {
        app.player.stop();
        app.party = None;
        app.screen = Screen::Online;
    }
}
