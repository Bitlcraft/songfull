//! Core GuessSession gameplay screen — faithful Stitch "Gameplay Screen" implementation
//! with horizontal Play + Waveform + 6-segment bar, upgraded Emoji Riddle Showcase well
//! (progressive blanks + hint chips), 2×2 interactive Covers, and 6 horizontal attempt slots.

use egui::{CornerRadius, Key, Layout, RichText, Stroke, Ui, Vec2};
use std::time::Instant;

use crate::app::{Screen, SongfullApp};
use crate::game::{Format, Guess, Kind};
use crate::i18n::tr;
use crate::ui::icons::Icon;
use crate::ui::{
    accent_button, alpha, attempts_strip, back_button, bold_text, card, centered, cover, cover_choice_card,
    custom_button, danger_button, emoji_riddle_strip, equalizer_bars, lite_choice_card, pill, play_button,
    search_input, shadow_popover, stage_bar, subtle, title, ACCENT, ACCENT2, BAD, BG, BORDER, CARD_HI, DIM, GOOD,
    PANEL, TEXT, WARN,
};

const OPT_KEYS: [Key; 4] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4];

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
    let mut do_lifeline = false;
    let mut do_guess: Option<Guess> = None;

    centered(ui, 780.0, |ui| {
        // Stitch Gameplay Header Row
        ui.horizontal(|ui| {
            if back_button(ui) {
                go_back = true;
            }
            let s = app.session.as_ref().unwrap();
            ui.label(bold_text(&s.title, 17.5, TEXT));
            pill(ui, s.format.name(), ACCENT);
            if s.format == Format::Reverse {
                pill(ui, "REV", ACCENT2);
            }

            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                pill(ui, &format!("{}: {}", tr("Score", "Очки"), s.score), ACCENT);
                if let Some(lives) = s.lives {
                    egui::Frame::default()
                        .fill(alpha(BAD, 24))
                        .stroke(Stroke::new(1.0_f32, alpha(BAD, 75)))
                        .corner_radius(CornerRadius::same(20))
                        .inner_margin(egui::Margin::symmetric(8, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for i in 0..3u8 {
                                    crate::ui::icons::inline(ui, Icon::Heart, 13.0, if i < lives { BAD } else { alpha(DIM, 65) });
                                }
                            });
                        });
                }
                if let Some(d) = s.deadline {
                    let rem = d.saturating_duration_since(Instant::now()).as_secs();
                    pill(ui, &format!("{rem}s"), if rem <= 10 { BAD } else { WARN });
                } else if !s.is_endless() {
                    pill(ui, &format!("{} {}/{}", tr("Round", "Раунд"), s.cur + 1, s.rounds.len()), DIM);
                } else {
                    pill(ui, &format!("#{}", s.cur + 1), DIM);
                }
            });
        });

        ui.add_space(12.0);

        // Blitz flash feedback
        if let Some((ok, txt, at)) = &app.session.as_ref().unwrap().last_flash {
            if at.elapsed().as_secs_f32() < 2.2 {
                let col = if *ok { GOOD } else { BAD };
                egui::Frame::default()
                    .fill(alpha(col, 24))
                    .stroke(Stroke::new(1.0_f32, alpha(col, 90)))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(14, 6))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(RichText::new(format!("{}  {txt}", if *ok { "✓" } else { "✕" })).color(col).strong());
                    });
                ui.add_space(8.0);
            }
        }

        // Snapshot round state
        let (
            clip_key,
            stage,
            stages,
            format,
            outcome,
            track_idx,
            emoji,
            options,
            lifeline_options,
            used_lifeline,
            artist_hint_hit,
            disabled,
            needs_audio,
            is_blitz,
            is_loading,
            err_msg,
            has_clip,
        ) = {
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
                r.lifeline_options.clone(),
                r.used_lifeline,
                r.artist_hint_hit,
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

        // Spacebar plays/stops when not typing
        if !ui.ctx().wants_keyboard_input() && ui.input(|i| i.key_pressed(Key::Space)) && needs_audio && has_clip {
            if app.player.is_playing_tag(&clip_key) {
                stop_req = true;
            } else {
                play_req = Some((clip_key.clone(), stages[stage.min(5)], format == Format::Reverse));
            }
        }

        // Number hotkeys 1..4 for Lite / Cover / Lifeline
        let active_opts: &[usize] = if format.has_options() {
            &options
        } else if used_lifeline {
            &lifeline_options
        } else {
            &[]
        };
        if outcome.is_none() && !active_opts.is_empty() && !ui.ctx().wants_keyboard_input() {
            for (i, &opt) in active_opts.iter().take(4).enumerate() {
                if !disabled.contains(&opt) && ui.input(|inp| inp.key_pressed(OPT_KEYS[i])) {
                    do_guess = Some(Guess::Track(opt));
                }
            }
        }

        card(ui, |ui| {
            let inner_w = ui.available_width();

            // 1. Stitch Horizontal Audio Player Header + 6-Segment Bar
            if needs_audio {
                let playing = app.player.is_playing_tag(&clip_key);
                let prog = if playing { app.player.progress().map(|(e, _)| e) } else { None };
                let unlocked = if outcome.is_some() { 5 } else { stage };
                let secs = stages[unlocked.min(5)];

                ui.horizontal(|ui| {
                    if play_button(ui, playing, is_loading, 50.0) {
                        if playing {
                            stop_req = true;
                        } else if has_clip {
                            play_req = Some((clip_key.clone(), secs, format == Format::Reverse && outcome.is_none()));
                        }
                    }
                    ui.add_space(10.0);
                    equalizer_bars(ui, playing, (inner_w - 200.0).clamp(120.0, 360.0), 32.0);
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        let cur_t = prog.unwrap_or(secs);
                        ui.label(
                            RichText::new(format!("0:{:02} / 0:{:02}", cur_t.round() as u32, stages[5].round() as u32))
                                .monospace()
                                .size(13.0)
                                .color(DIM),
                        );
                    });
                });

                ui.add_space(8.0);
                stage_bar(ui, &stages, unlocked, prog, inner_w);

                if let Some(err) = &err_msg {
                    ui.label(RichText::new(format!("⚠ {err}")).color(BAD).size(12.5));
                } else if is_loading {
                    subtle(ui, tr("Loading audio fragment…", "Загрузка фрагмента…"));
                }
                ui.add_space(12.0);
            }

            // 2. Stitch Emoji Riddle Showcase Well (Full-color Twemoji PNG tiles + progressive blanks!)
            if format == Format::Emoji {
                let t = &app.lib.tracks[track_idx];
                egui::Frame::default()
                    .fill(PANEL)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(egui::Margin::symmetric(20, 22))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.vertical_centered(|ui| {
                            emoji_riddle_strip(ui, &mut app.images, &emoji, 50.0, true);
                            ui.add_space(12.0);

                            if stage >= 1 && outcome.is_none() {
                                let mask = crate::emoji::letter_mask(&t.title, stage >= 2);
                                if !mask.is_empty() {
                                    ui.label(RichText::new(mask).monospace().size(18.0).color(TEXT));
                                    ui.add_space(10.0);
                                }
                            } else if outcome.is_none() {
                                subtle(ui, tr("Guess the song from emoji! Skip to reveal letter mask & hints.", "Угадай трек по эмодзи! Пропуск откроет маску букв и подсказки."));
                                ui.add_space(6.0);
                            }

                            ui.horizontal_wrapped(|ui| {
                                if let Some(y) = t.year {
                                    if stage >= 2 {
                                        pill(ui, &format!("{y}"), DIM);
                                    } else {
                                        let dec = (y / 10) * 10;
                                        pill(ui, &format!("{dec}s"), DIM);
                                    }
                                }
                                if let Some(g) = &t.genre {
                                    pill(ui, g, DIM);
                                }
                                if stage >= 3 {
                                    pill(ui, t.main_artist(), ACCENT);
                                }
                                if stage >= 4 {
                                    pill(ui, tr("Audio Hint Unlocked", "Аудиоподсказка открыта"), GOOD);
                                }
                            });
                        });
                    });
                ui.add_space(14.0);
            }

            // 3. Outcome reveal panel
            if let Some(ok) = outcome {
                ui.separator();
                ui.add_space(12.0);
                let t = &app.lib.tracks[track_idx];
                ui.horizontal(|ui| {
                    cover(ui, &mut app.images, t.cover.as_deref(), 92.0, &t.id);
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        let pts = app.session.as_ref().unwrap().round().points;
                        if ok {
                            ui.label(bold_text(format!("✓ {} (+{pts})", tr("Correct!", "Верно!")), 20.0, GOOD));
                        } else {
                            ui.label(bold_text(format!("✕ {}", tr("Missed", "Не угадано")), 20.0, BAD));
                        }
                        ui.label(bold_text(&t.title, 18.0, TEXT));
                        ui.label(RichText::new(t.artist()).color(DIM));
                        let meta: Vec<String> = [t.album.clone(), t.year.map(|y| y.to_string()), t.genre.clone()]
                            .into_iter()
                            .flatten()
                            .collect();
                        if !meta.is_empty() {
                            subtle(ui, &meta.join(" · "));
                        }
                    });
                });
                ui.add_space(14.0);
                ui.vertical_centered(|ui| {
                    if accent_button(ui, tr("Next track →", "Следующий трек →"), ACCENT).clicked()
                        || ui.input(|i| i.key_pressed(Key::Enter))
                    {
                        do_next = true;
                    }
                });
                return;
            }

            // 4. Answer input according to format (or active lifeline)
            if format == Format::Cover {
                ui.vertical_centered(|ui| {
                    subtle(ui, tr("Pick the matching album cover (or press 1–4):", "Выбери подходящую обложку (или нажми 1–4):"));
                });
                ui.add_space(10.0);
                let tile = ((ui.available_width() - 24.0) / 2.0).clamp(130.0, 200.0);
                let grid_w = tile * 2.0 + 16.0;
                centered(ui, grid_w, |ui| {
                    egui::Grid::new("cover_opts").num_columns(2).spacing(Vec2::splat(16.0)).show(ui, |ui| {
                        for (i, &opt) in options.iter().enumerate() {
                            let is_dis = disabled.contains(&opt);
                            let t = &app.lib.tracks[opt];
                            if cover_choice_card(ui, &mut app.images, t.cover.as_deref(), &t.id, tile, i + 1, is_dis) {
                                do_guess = Some(Guess::Track(opt));
                            }
                            if i % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                });
            } else if format == Format::Lite || used_lifeline {
                if used_lifeline {
                    ui.vertical_centered(|ui| {
                        pill(ui, tr("⚡ 4 Choices Lifeline (×0.5 pts)", "⚡ Подсказка 4 варианта (×0.5 очк.)"), WARN);
                    });
                    ui.add_space(8.0);
                }
                let opts = if format == Format::Lite { &options } else { &lifeline_options };
                let gap = 10.0;
                let bw = ((ui.available_width() - gap) / 2.0).max(120.0);
                egui::Grid::new("lite_opts").num_columns(2).spacing(Vec2::splat(gap)).show(ui, |ui| {
                    for (i, &opt) in opts.iter().enumerate() {
                        let is_dis = disabled.contains(&opt);
                        let t = &app.lib.tracks[opt];
                        if lite_choice_card(ui, &t.title, &t.artist(), bw, i + 1, is_dis) {
                            do_guess = Some(Guess::Track(opt));
                        }
                        if i % 2 == 1 {
                            ui.end_row();
                        }
                    }
                });
            } else {
                if artist_hint_hit {
                    pill(ui, tr("Right artist! Now guess the song title", "Артист верный! Теперь угадай название трека"), WARN);
                    ui.add_space(6.0);
                }

                let s = app.session.as_mut().unwrap();
                let mut enter_pressed = false;
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if accent_button(ui, tr("Submit", "Ответить"), ACCENT).clicked() && !s.input.trim().is_empty() {
                        do_guess = Some(Guess::Text(s.input.clone()));
                    }
                    let resp = search_input(
                        ui,
                        "play_guess",
                        &mut s.input,
                        tr("Type song title or artist…", "Введи название трека или артиста…"),
                        ui.available_width(),
                    );
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !s.input.trim().is_empty() {
                        enter_pressed = true;
                    }
                });

                let suggs = s.suggestions(&app.lib, 6);
                if enter_pressed {
                    do_guess = Some(Guess::Text(s.input.clone()));
                }

                // Stitch Autocomplete: split clip rects (64% left title, 36% right artist — ZERO overlap!)
                if !suggs.is_empty() {
                    ui.add_space(6.0);
                    egui::Frame::default()
                        .fill(BG)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(egui::Margin::same(6))
                        .shadow(shadow_popover())
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            for (ri, idx) in suggs.into_iter().enumerate() {
                                if ri > 0 {
                                    let r = ui.available_rect_before_wrap();
                                    ui.painter().line_segment(
                                        [egui::Pos2::new(r.left() + 6.0, r.top()), egui::Pos2::new(r.right() - 6.0, r.top())],
                                        Stroke::new(1.0_f32, BORDER),
                                    );
                                }
                                let t = &app.lib.tracks[idx];
                                let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), egui::Sense::click());
                                if resp.hovered() {
                                    ui.painter().rect_filled(rect, CornerRadius::same(8), CARD_HI);
                                }
                                let split_x = rect.left() + rect.width() * 0.64;
                                let left_clip = egui::Rect::from_min_max(rect.min + Vec2::new(8.0, 2.0), egui::Pos2::new(split_x - 6.0, rect.max.y - 2.0));
                                let right_clip = egui::Rect::from_min_max(egui::Pos2::new(split_x + 6.0, rect.min.y + 2.0), rect.max - Vec2::new(8.0, 2.0));
                                ui.painter().with_clip_rect(left_clip).text(
                                    egui::Pos2::new(left_clip.left() + 2.0, rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    &t.title,
                                    egui::FontId::proportional(13.5),
                                    TEXT,
                                );
                                ui.painter().with_clip_rect(right_clip).text(
                                    egui::Pos2::new(right_clip.right() - 2.0, rect.center().y),
                                    egui::Align2::RIGHT_CENTER,
                                    t.artist(),
                                    egui::FontId::proportional(12.5),
                                    DIM,
                                );
                                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    do_guess = Some(Guess::Track(idx));
                                }
                            }
                        });
                }
            }

            // 5. Stitch Action Footer with crisp vector icons
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                if !is_blitz {
                    let next_s = if format == Format::Emoji {
                        tr("Skip (Next Hint)", "Пропустить (Подсказка)").to_string()
                    } else if stage < 5 {
                        format!(
                            "{} (+{:.0}s)",
                            tr("Skip", "Пропустить"),
                            stages[(stage + 1).min(5)] - stages[stage]
                        )
                    } else {
                        tr("Skip", "Пропустить").to_string()
                    };
                    if custom_button(ui, &next_s, Some(Icon::Skip), CARD_HI, false, 0.0, 36.0).clicked() {
                        do_skip = true;
                    }
                }
                if !format.has_options() && !used_lifeline && !is_blitz {
                    if custom_button(ui, tr("4 Choices (×0.5)", "4 варианта (×0.5)"), Some(Icon::Bolt), CARD_HI, false, 0.0, 36.0).clicked() {
                        do_lifeline = true;
                    }
                }
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if danger_button(ui, tr("Give Up", "Сдаться")).clicked() {
                        do_give_up = true;
                    }
                });
            });

            // 6. Stitch 6 Horizontal Compact Attempt Slots at the bottom of the card!
            if !is_blitz {
                ui.add_space(14.0);
                let s = app.session.as_ref().unwrap();
                attempts_strip(ui, &s.round().attempts, stage, ui.available_width());
            }
        });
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
    if do_lifeline {
        if let Some(s) = &mut app.session {
            s.activate_lifeline(&app.lib);
        }
    }
    if let Some(g) = do_guess {
        if let Some(s) = &mut app.session {
            let is_blitz = s.kind == Kind::Blitz;
            s.guess(&app.lib, g);
            if is_blitz || s.round().outcome.is_some() {
                app.player.stop();
                app.autoplay_key = None;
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
            let is_blitz = s.kind == Kind::Blitz;
            s.give_up(&app.lib);
            app.player.stop();
            if is_blitz {
                app.autoplay_key = None;
            }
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

    centered(ui, 700.0, |ui| {
        let s = app.session.as_ref().unwrap();
        card(ui, |ui| {
            ui.vertical_centered(|ui| {
                title(ui, &s.title);
                ui.add_space(6.0);
                ui.label(bold_text(format!("{} {}", s.score, tr("points", "очков")), 36.0, GOOD));
                let total = s.played_rounds().count();
                subtle(ui, &format!("{} {}/{}", tr("Guessed:", "Угадано:"), s.guessed(), total));
                if let Some(xp) = s.recorded {
                    if xp > 0 {
                        ui.add_space(6.0);
                        pill(ui, &format!("+{xp} XP"), ACCENT);
                    }
                }
            });

            ui.add_space(14.0);
            ui.separator();
            ui.add_space(10.0);

            for (i, r) in s.played_rounds().enumerate() {
                let t = &app.lib.tracks[r.track];
                ui.horizontal(|ui| {
                    let ok = r.outcome == Some(true);
                    let (sq, _) = ui.allocate_exact_size(Vec2::splat(14.0), egui::Sense::hover());
                    ui.painter().rect_filled(sq, CornerRadius::same(4), if ok { GOOD } else { BAD });
                    ui.label(bold_text(format!("{}.", i + 1), 13.5, DIM));
                    ui.add(egui::Label::new(bold_text(t.display(), 14.0, TEXT)).truncate());
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(bold_text(format!("+{}", r.points), 13.5, if ok { GOOD } else { DIM }));
                    });
                });
            }

            ui.add_space(18.0);
            ui.horizontal(|ui| {
                if custom_button(ui, tr("Copy Result", "Скопировать"), Some(Icon::Copy), ACCENT, true, 130.0, 38.0).clicked() {
                    copy_text = Some(s.share_text());
                }
                if let Some(ri) = &s.restart {
                    if custom_button(ui, tr("Play Again", "Сыграть ещё"), Some(Icon::Refresh), GOOD, true, 130.0, 38.0).clicked() {
                        replay = Some(ri.clone());
                    }
                }
                if custom_button(ui, tr("Home", "На главную"), Some(Icon::Home), CARD_HI, false, 110.0, 38.0).clicked() {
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
