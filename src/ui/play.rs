//! Core GuessSession gameplay screen: Classic, Lite, Reverse, Emoji, Covers,
//! Daily, Marathon, Random, Blitz, and Survival.

use egui::{Color32, CornerRadius, Key, RichText, Ui, Vec2};
use std::time::Instant;

use crate::app::{Screen, SongfullApp};
use crate::game::{Format, Guess, Kind};
use crate::i18n::tr;
use crate::ui::{
    accent_button, attempts_list, back_button, card, centered, cover, pill, play_button, stage_bar, subtle, title, ACCENT,
    ACCENT2, BAD, CARD_HI, DIM, GOOD, WARN,
};

pub fn show(app: &mut SongfullApp, ui: &mut Ui) {
    let Some(finished) = app.session.as_ref().map(|s| s.finished) else {
        app.screen = Screen::Home;
        return;
    };
    if finished {
        show_summary(app, ui);
        return;
    }

    let mut go_back = false;
    let mut play_req: Option<(String, f32, bool)> = None;
    let mut stop_req = false;
    let mut do_skip = false;
    let mut do_give_up = false;
    let mut do_next = false;
    let mut do_guess: Option<Guess> = None;

    centered(ui, 720.0, |ui| {
        // Header bar
        ui.horizontal(|ui| {
            if back_button(ui) {
                go_back = true;
            }
            let s = app.session.as_ref().unwrap();
            ui.label(RichText::new(&s.title).size(19.0).strong());
            pill(ui, s.format.name(), ACCENT);
            if s.format == Format::Reverse {
                pill(ui, "⏪ REV", ACCENT2);
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                pill(ui, &format!("{} {}", s.score, tr("pts", "очк.")), GOOD);
                if let Some(lives) = s.lives {
                    let hearts = format!("{}{}", "❤".repeat(lives as usize), "🖤".repeat((3 - lives) as usize));
                    pill(ui, &hearts, BAD);
                }
                if let Some(d) = s.deadline {
                    let rem = d.saturating_duration_since(Instant::now()).as_secs();
                    pill(ui, &format!("⏱ {rem}s"), if rem <= 10 { BAD } else { WARN });
                } else if !s.is_endless() {
                    pill(ui, &format!("{}/{}", s.cur + 1, s.rounds.len()), DIM);
                } else {
                    pill(ui, &format!("#{}", s.cur + 1), DIM);
                }
            });
        });

        ui.add_space(10.0);

        // Blitz flash feedback
        if let Some((ok, txt, at)) = &app.session.as_ref().unwrap().last_flash {
            if at.elapsed().as_secs_f32() < 2.2 {
                let col = if *ok { GOOD } else { BAD };
                ui.label(RichText::new(format!("{} {txt}", if *ok { "✓" } else { "✗" })).color(col).strong());
            }
        }

        // Round card
        let (clip_key, stage, stages, format, outcome, track_idx, emoji, options, disabled, needs_audio, is_blitz, is_loading, err_msg, has_clip) = {
            let s = app.session.as_ref().unwrap();
            let r = s.round();
            let ck = r.clip_key();
            (
                ck.clone(),
                r.stage,
                s.stages,
                s.format,
                r.outcome,
                r.track,
                r.emoji.clone(),
                r.options.clone(),
                r.disabled.clone(),
                s.needs_audio(r),
                s.kind == Kind::Blitz,
                s.loader.loading(&ck),
                s.loader.err(&ck).map(String::from),
                s.loader.clip(&ck).is_some(),
            )
        };

        // Autoplay once clip is ready
        if app.settings.autoplay && needs_audio && has_clip && outcome.is_none() {
            let tag = format!("{clip_key}:{stage}");
            if app.autoplay_key.as_deref() != Some(tag.as_str()) {
                app.autoplay_key = Some(tag);
                play_req = Some((clip_key.clone(), stages[stage.min(5)], format == Format::Reverse));
            }
        }

        // Spacebar plays/stops when not typing in Classic input
        if !ui.ctx().wants_keyboard_input() && ui.input(|i| i.key_pressed(Key::Space)) && needs_audio && has_clip {
            if app.player.is_playing_tag(&clip_key) {
                stop_req = true;
            } else {
                play_req = Some((clip_key.clone(), stages[stage.min(5)], format == Format::Reverse));
            }
        }

        card(ui, |ui| {
            // Emoji display
            if format == Format::Emoji {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(&emoji).size(48.0));
                    ui.add_space(6.0);
                    if stage >= 2 {
                        let t = &app.lib.tracks[track_idx];
                        let hint = format!(
                            "{}: {} {}",
                            tr("Hint", "Подсказка"),
                            if stage >= 3 { t.main_artist() } else { "" },
                            t.year.map(|y| format!("({y})")).unwrap_or_default()
                        );
                        subtle(ui, &hint);
                    }
                    if stage >= 4 {
                        subtle(ui, tr("Audio hint unlocked!", "Аудиоподсказка открыта!"));
                    }
                });
                ui.add_space(10.0);
            }

            // Audio player
            if needs_audio {
                let playing = app.player.is_playing_tag(&clip_key);
                let prog = if playing { app.player.progress().map(|(e, _)| e) } else { None };
                let unlocked = if outcome.is_some() { 5 } else { stage };

                ui.vertical_centered(|ui| {
                    let secs = stages[unlocked.min(5)];
                    if play_button(ui, playing, is_loading, 68.0) {
                        if playing {
                            stop_req = true;
                        } else if has_clip {
                            play_req = Some((clip_key.clone(), secs, format == Format::Reverse && outcome.is_none()));
                        }
                    }
                    ui.add_space(8.0);
                    stage_bar(ui, &stages, unlocked, prog, 620.0_f32.min(ui.available_width()));
                    ui.add_space(4.0);
                    if let Some(err) = &err_msg {
                        ui.label(RichText::new(format!("⚠ {err}")).color(BAD).size(12.5));
                    } else if is_loading {
                        subtle(ui, tr("Loading audio fragment…", "Загрузка фрагмента…"));
                    } else {
                        subtle(
                            ui,
                            &format!(
                                "{:.1}s / {:.0}s  ·  {}",
                                stages[unlocked.min(5)],
                                stages[5],
                                tr("Space to replay", "Пробел — повторить")
                            ),
                        );
                    }
                });
            }

            // Outcome reveal card
            if let Some(ok) = outcome {
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);
                let t = &app.lib.tracks[track_idx];
                ui.horizontal(|ui| {
                    cover(ui, &mut app.images, t.cover.as_deref(), 88.0, &t.id);
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        let pts = app.session.as_ref().unwrap().round().points;
                        if ok {
                            ui.label(RichText::new(format!("✓ {} (+{pts})", tr("Correct!", "Верно!"))).size(20.0).strong().color(GOOD));
                        } else {
                            ui.label(RichText::new(format!("✗ {}", tr("Missed", "Не угадано"))).size(20.0).strong().color(BAD));
                        }
                        ui.label(RichText::new(&t.title).size(18.0).strong());
                        ui.label(RichText::new(t.artist()).color(DIM));
                        let meta: Vec<String> = [
                            t.album.clone(),
                            t.year.map(|y| y.to_string()),
                            t.genre.clone(),
                        ]
                        .into_iter()
                        .flatten()
                        .collect();
                        if !meta.is_empty() {
                            subtle(ui, &meta.join(" · "));
                        }
                    });
                });
                ui.add_space(12.0);
                ui.vertical_centered(|ui| {
                    if accent_button(ui, tr("Next track →", "Следующий трек →"), ACCENT).clicked()
                        || ui.input(|i| i.key_pressed(Key::Enter))
                    {
                        do_next = true;
                    }
                });
                return;
            }

            ui.add_space(14.0);

            // Answer input according to format
            match format {
                Format::Lite => {
                    egui::Grid::new("lite_opts").num_columns(2).spacing(Vec2::splat(10.0)).show(ui, |ui| {
                        let bw = (ui.available_width() - 10.0) / 2.0;
                        for (i, &opt) in options.iter().enumerate() {
                            let is_dis = disabled.contains(&opt);
                            let t = &app.lib.tracks[opt];
                            let lbl = format!("{}\n{}", t.title, t.artist());
                            let btn = ui.add_enabled(
                                !is_dis,
                                egui::Button::new(RichText::new(lbl).size(14.0).color(if is_dis { DIM } else { Color32::WHITE }))
                                    .fill(if is_dis { BAD.linear_multiply(0.18) } else { CARD_HI })
                                    .corner_radius(CornerRadius::same(12))
                                    .min_size(Vec2::new(bw, 56.0)),
                            );
                            if btn.clicked() {
                                do_guess = Some(Guess::Track(opt));
                            }
                            if i % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                }
                Format::Cover => {
                    ui.vertical_centered(|ui| {
                        subtle(ui, tr("Pick the matching album cover:", "Выбери подходящую обложку:"));
                    });
                    ui.add_space(6.0);
                    egui::Grid::new("cover_opts").num_columns(2).spacing(Vec2::splat(14.0)).show(ui, |ui| {
                        for (i, &opt) in options.iter().enumerate() {
                            let is_dis = disabled.contains(&opt);
                            let t = &app.lib.tracks[opt];
                            ui.vertical(|ui| {
                                let resp = cover(ui, &mut app.images, t.cover.as_deref(), 160.0, &t.id);
                                if is_dis {
                                    ui.painter().rect_filled(resp.rect, CornerRadius::same(12), BAD.linear_multiply(0.45));
                                } else if resp.hovered() {
                                    ui.painter().rect_stroke(
                                        resp.rect,
                                        CornerRadius::same(12),
                                        egui::Stroke::new(3.0_f32, ACCENT),
                                        egui::StrokeKind::Inside,
                                    );
                                }
                                if !is_dis && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    do_guess = Some(Guess::Track(opt));
                                }
                            });
                            if i % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                }
                Format::Classic | Format::Reverse | Format::Emoji => {
                    let s = app.session.as_mut().unwrap();
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut s.input)
                                .desired_width(ui.available_width() - 120.0)
                                .hint_text(tr("Type song title or artist…", "Введи название трека или артиста…")),
                        );
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !s.input.trim().is_empty() {
                            do_guess = Some(Guess::Text(s.input.clone()));
                        }
                        if accent_button(ui, tr("Submit", "Ответить"), ACCENT).clicked() && !s.input.trim().is_empty() {
                            do_guess = Some(Guess::Text(s.input.clone()));
                        }
                    });

                    // Live autocomplete suggestions from the player's library
                    let suggs = s.suggestions(&app.lib, 6);
                    if !suggs.is_empty() {
                        ui.add_space(6.0);
                        egui::Frame::default()
                            .fill(Color32::from_rgb(16, 20, 30))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(egui::Margin::same(6))
                            .show(ui, |ui| {
                                for idx in suggs {
                                    let t = &app.lib.tracks[idx];
                                    if ui
                                        .add(
                                            egui::Button::new(RichText::new(t.display()).size(14.0))
                                                .fill(Color32::TRANSPARENT)
                                                .min_size(Vec2::new(ui.available_width(), 28.0)),
                                        )
                                        .clicked()
                                    {
                                        do_guess = Some(Guess::Track(idx));
                                    }
                                }
                            });
                    }
                }
            }

            // Skip / Give up buttons
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if !is_blitz {
                    let next_s = if stage < 5 {
                        format!(
                            "⏭ {} (+{:.1}s)",
                            tr("Skip", "Пропустить"),
                            stages[(stage + 1).min(5)] - stages[stage]
                        )
                    } else {
                        format!("⏭ {}", tr("Skip", "Пропустить"))
                    };
                    if ui.button(next_s).clicked() {
                        do_skip = true;
                    }
                }
                if ui.button(tr("🏳 Give up", "🏳 Сдаться")).clicked() {
                    do_give_up = true;
                }
            });
        });

        // Attempts list (for non-blitz)
        if !is_blitz {
            ui.add_space(12.0);
            let s = app.session.as_ref().unwrap();
            attempts_list(ui, &s.round().attempts, 720.0_f32.min(ui.available_width()));
        }
    });

    // Apply actions outside borrows
    if stop_req {
        app.player.stop();
    }
    if let Some((ck, secs, rev)) = play_req {
        if let Some(clip) = app.session.as_ref().and_then(|s| s.loader.clip(&ck)).cloned() {
            if let Some(s) = &mut app.session {
                s.start_timer_if_needed();
            }
            app.player.play(&clip, secs, rev, ck);
        }
    }
    if let Some(g) = do_guess {
        if let Some(s) = &mut app.session {
            s.guess(&app.lib, g);
            if s.round().outcome.is_some() && s.kind != Kind::Blitz {
                app.player.stop();
            }
        }
    }
    if do_skip {
        if let Some(s) = &mut app.session {
            s.skip(&app.lib);
        }
    }
    if do_give_up {
        if let Some(s) = &mut app.session {
            s.give_up(&app.lib);
            app.player.stop();
        }
    }
    if do_next {
        app.player.stop();
        app.autoplay_key = None;
        if let Some(s) = &mut app.session {
            s.next(&app.lib);
        }
    }
    if go_back {
        app.player.stop();
        app.session = None;
        app.screen = Screen::Home;
    }
}

fn show_summary(app: &mut SongfullApp, ui: &mut Ui) {
    let mut go_home = false;
    let mut replay = None;
    let mut copy_text = None;

    centered(ui, 680.0, |ui| {
        let s = app.session.as_ref().unwrap();
        card(ui, |ui| {
            ui.vertical_centered(|ui| {
                title(ui, &format!("🎉 {}", s.title));
                ui.add_space(8.0);
                ui.label(RichText::new(format!("{} {}", s.score, tr("points", "очков"))).size(34.0).strong().color(GOOD));
                let total = s.played_rounds().count();
                subtle(ui, &format!("{} {}/{}", tr("Guessed:", "Угадано:"), s.guessed(), total));
                if let Some(xp) = s.recorded {
                    ui.add_space(4.0);
                    pill(ui, &format!("+{xp} XP"), ACCENT);
                }
            });

            ui.add_space(14.0);
            ui.separator();
            ui.add_space(10.0);

            for (i, r) in s.played_rounds().enumerate() {
                let t = &app.lib.tracks[r.track];
                ui.horizontal(|ui| {
                    let ok = r.outcome == Some(true);
                    ui.label(RichText::new(format!("{}. {}", i + 1, if ok { "🟩" } else { "🟥" })).size(16.0));
                    ui.label(RichText::new(t.display()).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("+{}", r.points)).color(if ok { GOOD } else { DIM }));
                    });
                });
            }

            ui.add_space(16.0);
            ui.horizontal(|ui| {
                if accent_button(ui, tr("📋 Copy Result", "📋 Скопировать результат"), ACCENT).clicked() {
                    copy_text = Some(s.share_text());
                }
                if let Some(ri) = &s.restart {
                    if accent_button(ui, tr("🔄 Play Again", "🔄 Сыграть ещё"), GOOD).clicked() {
                        replay = Some(ri.clone());
                    }
                }
                if ui.button(tr("🏠 Home", "🏠 На главную")).clicked() {
                    go_home = true;
                }
            });
        });
    });

    if let Some(txt) = copy_text {
        ui.ctx().copy_text(txt);
        app.toast(tr("Result copied to clipboard!", "Результат скопирован!"), true);
    }
    if let Some(ri) = replay {
        app.start_guess(ri.kind, ri.title, &ri.mode_key, ri.format, ri.tracks_pool, ri.count, ri.sugg);
    } else if go_home {
        app.player.stop();
        app.session = None;
        app.screen = Screen::Home;
    }
}
