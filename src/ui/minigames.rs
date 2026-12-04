//! UI for Higher / Lower, Top-32 Tournament, Busya, and Timeline (custom full-width ruler).

use egui::{Align2, Color32, CornerRadius, FontId, Key, Layout, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};

use crate::app::{Screen, SongfullApp};
use crate::i18n::tr;
use crate::minigames::BusyaAnswer;
use crate::ui::{
    accent_button, alpha, back_button, card, card_min_h, centered, cover, equalizer_bars, pill, play_button,
    secondary_button, subtle, title, ACCENT, ACCENT2, BAD, BORDER, DIM, GOOD, PANEL, WARN,
};

// ================================================================ Higher / Lower

pub fn show_higher_lower(app: &mut SongfullApp, ui: &mut Ui) {
    let mut go_back = false;
    let mut restart = false;

    centered(ui, 860.0, |ui| {
        ui.horizontal(|ui| {
            if back_button(ui) {
                go_back = true;
            }
            title(ui, tr("📊 Higher / Lower", "📊 Больше / Меньше"));
            if let Some(hl) = &app.hl {
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    pill(ui, &format!("🔥 {}: {}", tr("Streak", "Серия"), hl.streak), WARN);
                    if let Some(b) = app.profile.best_of("higher_lower") {
                        pill(ui, &format!("🏆 {b}"), DIM);
                    }
                });
            }
        });
        subtle(ui, tr("Which artist from your library has more Deezer fans?", "У какого артиста из твоей библиотеки больше фанатов (Deezer)?"));
        ui.add_space(12.0);

        let Some(hl) = &mut app.hl else { return };
        if let Some(err) = &hl.error {
            card(ui, |ui| {
                ui.label(RichText::new(err).color(WARN));
                ui.add_space(8.0);
                if accent_button(ui, tr("Back", "Назад"), ACCENT).clicked() {
                    go_back = true;
                }
            });
            return;
        }

        let (Some(left), Some(right)) = (&hl.left, &hl.right) else {
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr("Fetching artist stats…", "Загрузка статистики артистов…"));
                });
            });
            return;
        };

        let left_name = left.name.clone();
        let left_pic = left.picture.clone();
        let left_fans = left.fans;
        let right_name = right.name.clone();
        let right_pic = right.picture.clone();
        let right_fans = right.fans;
        let revealed = hl.revealed;
        let finished = hl.finished;
        let streak = hl.best_this_run;

        let mut choice: Option<bool> = None;
        let mut do_next = false;

        ui.columns(2, |cols| {
            card_min_h(&mut cols[0], 340.0, |ui| {
                ui.vertical_centered(|ui| {
                    cover(ui, &mut app.images, left_pic.as_deref(), 164.0, &left_name);
                    ui.add_space(12.0);
                    ui.label(RichText::new(&left_name).size(21.0).strong());
                    ui.add_space(10.0);
                    ui.label(RichText::new(fmt_num(left_fans)).size(32.0).strong().color(ACCENT));
                    subtle(ui, tr("Deezer fans", "фанатов в Deezer"));
                });
            });

            card_min_h(&mut cols[1], 340.0, |ui| {
                ui.vertical_centered(|ui| {
                    cover(ui, &mut app.images, right_pic.as_deref(), 164.0, &right_name);
                    ui.add_space(12.0);
                    ui.label(RichText::new(&right_name).size(21.0).strong());
                    ui.add_space(8.0);
                    if let Some(ok) = revealed {
                        ui.label(
                            RichText::new(fmt_num(right_fans))
                                .size(32.0)
                                .strong()
                                .color(if ok { GOOD } else { BAD }),
                        );
                        subtle(ui, if ok { tr("✓ Correct!", "✓ Верно!") } else { tr("✕ Wrong!", "✕ Ошибка!") });
                    } else {
                        ui.label(RichText::new("???").size(28.0).strong().color(DIM));
                        ui.add_space(8.0);
                        if accent_button(ui, tr("⬆ Higher", "⬆ Больше"), GOOD).clicked() {
                            choice = Some(true);
                        }
                        ui.add_space(6.0);
                        if accent_button(ui, tr("⬇ Lower", "⬇ Меньше"), ACCENT2).clicked() {
                            choice = Some(false);
                        }
                    }
                });
            });
        });

        ui.add_space(14.0);
        if let Some(ok) = revealed {
            ui.vertical_centered(|ui| {
                if ok && !finished {
                    if accent_button(ui, tr("Next artist →", "Следующий артист →"), ACCENT).clicked()
                        || ui.input(|i| i.key_pressed(Key::Enter))
                    {
                        do_next = true;
                    }
                } else {
                    ui.label(RichText::new(format!("🔥 {} {streak}", tr("Final streak:", "Итоговая серия:"))).size(22.0).strong());
                    ui.add_space(8.0);
                    if accent_button(ui, tr("🔄 Play Again", "🔄 Сыграть ещё"), ACCENT).clicked() {
                        restart = true;
                    }
                }
            });
        }

        if let Some(hl) = &mut app.hl {
            if let Some(c) = choice {
                hl.choose(c);
            }
            if do_next {
                hl.next();
            }
        }
    });

    if restart {
        app.start_higher_lower();
    } else if go_back {
        app.hl = None;
        app.screen = Screen::Solo;
    }
}

fn fmt_num(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

// ================================================================ Top-32 Tournament

pub fn show_top32(app: &mut SongfullApp, ui: &mut Ui) {
    let mut go_back = false;
    let mut play_req: Option<String> = None;
    let mut stop_req = false;
    let mut pick: Option<usize> = None;

    centered(ui, 880.0, |ui| {
        ui.horizontal(|ui| {
            if back_button(ui) {
                go_back = true;
            }
            if let Some(t32) = &app.top32 {
                title(ui, &format!("🏆 {}", t32.title));
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    pill(ui, &t32.stage_name(), WARN);
                    if t32.champion.is_none() {
                        pill(ui, &format!("{}/{}", t32.pair_idx + 1, t32.round_tracks.len() / 2), DIM);
                    }
                });
            }
        });
        ui.add_space(12.0);

        let Some(t32) = &app.top32 else { return };

        if let Some(champ) = t32.champion {
            let t = &app.lib.tracks[champ];
            let key = format!("t32:{champ}");
            let has_clip = t32.loader.clip(&key).is_some();
            let playing = app.player.is_playing_tag(&key);
            card(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(tr("🏆 CHAMPION TRACK!", "🏆 ТРЕК-ЧЕМПИОН!")).size(26.0).strong().color(WARN));
                    ui.add_space(12.0);
                    cover(ui, &mut app.images, t.cover.as_deref(), 200.0, &t.id);
                    ui.add_space(10.0);
                    ui.label(RichText::new(&t.title).size(24.0).strong());
                    ui.label(RichText::new(t.artist()).size(16.0).color(DIM));
                    ui.add_space(10.0);
                    if has_clip {
                        if play_button(ui, playing, false, 56.0) {
                            if playing {
                                stop_req = true;
                            } else {
                                play_req = Some(key);
                            }
                        }
                        equalizer_bars(ui, playing, 220.0, 22.0);
                    }
                    ui.add_space(14.0);
                    if accent_button(ui, tr("🏠 Done", "🏠 Готово"), ACCENT).clicked() {
                        go_back = true;
                    }
                });
            });
            return;
        }

        if let Some((a, b)) = t32.current_pair() {
            ui.columns(2, |cols| {
                for (ci, idx) in [a, b].into_iter().enumerate() {
                    let t = &app.lib.tracks[idx];
                    let key = format!("t32:{idx}");
                    let loading = t32.loader.loading(&key);
                    let has_clip = t32.loader.clip(&key).is_some();
                    let playing = app.player.is_playing_tag(&key);
                    card_min_h(&mut cols[ci], 390.0, |ui| {
                        ui.vertical_centered(|ui| {
                            cover(ui, &mut app.images, t.cover.as_deref(), 176.0, &t.id);
                            ui.add_space(10.0);
                            ui.add(egui::Label::new(RichText::new(&t.title).size(18.0).strong()).truncate());
                            ui.add(egui::Label::new(RichText::new(t.artist()).color(DIM)).truncate());
                            ui.add_space(10.0);
                            if play_button(ui, playing, loading, 54.0) {
                                if playing {
                                    stop_req = true;
                                } else if has_clip {
                                    play_req = Some(key);
                                }
                            }
                            equalizer_bars(ui, playing, 180.0, 20.0);
                            ui.add_space(12.0);
                            if accent_button(ui, tr("Choose this track ✓", "Выбрать этот трек ✓"), if ci == 0 { ACCENT } else { ACCENT2 }).clicked() {
                                pick = Some(idx);
                            }
                        });
                    });
                }
            });
        }
    });

    if stop_req {
        app.player.stop();
    }
    if let Some(key) = play_req {
        if let Some(clip) = app.top32.as_ref().and_then(|t| t.loader.clip(&key)).cloned() {
            app.player.play(&clip, 15.0, false, key);
        }
    }
    if let Some(w) = pick {
        app.player.stop();
        if let Some(t32) = &mut app.top32 {
            t32.pick(w);
        }
    }
    if go_back {
        app.player.stop();
        app.top32 = None;
        app.screen = Screen::Solo;
    }
}

// ================================================================ Busya (Guess the Artist)

pub fn show_busya(app: &mut SongfullApp, ui: &mut Ui) {
    let mut go_back = false;
    let mut restart = false;

    centered(ui, 720.0, |ui| {
        ui.horizontal(|ui| {
            if back_button(ui) {
                go_back = true;
            }
            title(ui, tr("🔮 Busya — Think of an Artist", "🔮 Буся — Загадай артиста"));
        });
        subtle(
            ui,
            tr(
                "Pick any artist from your music library in your head. Answer Busya's questions!",
                "Загадай любого артиста из своей медиатеки. Отвечай на вопросы Буси!",
            ),
        );
        ui.add_space(12.0);

        let mut busya_confirm: Option<bool> = None;
        let Some(b) = &mut app.busya else { return };

        card(ui, |ui| {
            if let Some(ok) = b.result {
                ui.vertical_centered(|ui| {
                    if ok {
                        ui.label(RichText::new(tr("🎉 Busya guessed it!", "🎉 Буся угадала!")).size(26.0).strong().color(GOOD));
                    } else {
                        ui.label(RichText::new(tr("😅 You stumped Busya!", "😅 Ты переиграл Бусю!")).size(26.0).strong().color(WARN));
                    }
                    ui.add_space(14.0);
                    if accent_button(ui, tr("🔄 Play Again", "🔄 Ещё раз"), ACCENT).clicked() {
                        restart = true;
                    }
                });
            } else if let Some(guess) = b.guess.clone() {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("🔮").size(48.0));
                    ui.label(RichText::new(tr("I think your artist is…", "Думаю, ты загадал…")).color(DIM));
                    ui.add_space(6.0);
                    ui.label(RichText::new(&guess).size(30.0).strong().color(ACCENT2));
                    ui.add_space(16.0);
                });
                ui.columns(3, |cols| {
                    cols[0].vertical_centered(|ui| {
                        if accent_button(ui, tr("✓ Yes!", "✓ Да!"), GOOD).clicked() {
                            b.confirm(true);
                            busya_confirm = Some(true);
                        }
                    });
                    cols[1].vertical_centered(|ui| {
                        if accent_button(ui, tr("✗ Keep trying", "✗ Ещё попытка"), WARN).clicked() {
                            b.keep_trying();
                        }
                    });
                    cols[2].vertical_centered(|ui| {
                        if secondary_button(ui, tr("Busya missed", "Буся ошиблась")).clicked() {
                            b.confirm(false);
                            busya_confirm = Some(false);
                        }
                    });
                });
            } else if let Some(q) = b.current_question().map(String::from) {
                ui.vertical_centered(|ui| {
                    pill(ui, &format!("{} #{}", tr("Question", "Вопрос"), b.step + 1), ACCENT);
                    ui.add_space(10.0);
                    ui.label(RichText::new(&q).size(21.0).strong());
                    ui.add_space(18.0);
                });
                ui.columns(3, |cols| {
                    cols[0].vertical_centered(|ui| {
                        if accent_button(ui, tr("✓ Yes", "✓ Да"), GOOD).clicked() {
                            b.answer(BusyaAnswer::Yes);
                        }
                    });
                    cols[1].vertical_centered(|ui| {
                        if accent_button(ui, tr("✗ No", "✗ Нет"), BAD).clicked() {
                            b.answer(BusyaAnswer::No);
                        }
                    });
                    cols[2].vertical_centered(|ui| {
                        if secondary_button(ui, tr("🤷 Don't know", "🤷 Не знаю")).clicked() {
                            b.answer(BusyaAnswer::DontKnow);
                        }
                    });
                });
            } else {
                // No candidates left
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(tr("😅 Busya ran out of artists!", "😅 У Буси закончились варианты!")).size(22.0).strong().color(WARN));
                    ui.add_space(12.0);
                    if accent_button(ui, tr("🔄 Play Again", "🔄 Ещё раз"), ACCENT).clicked() {
                        restart = true;
                    }
                });
            }
        });

        if !b.history.is_empty() {
            ui.add_space(10.0);
            card(ui, |ui| {
                ui.label(RichText::new(tr("History", "История вопросов")).strong().color(DIM));
                ui.add_space(4.0);
                for (q, a) in &b.history {
                    ui.horizontal(|ui| {
                        ui.add(egui::Label::new(RichText::new(q).size(13.0).color(DIM)).truncate());
                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(a).strong());
                        });
                    });
                }
            });
        }

        if let Some(ok) = busya_confirm {
            if ok {
                app.profile.busya_right += 1;
                app.profile.record("busya", 50, 1, 1);
            } else {
                app.profile.busya_wrong += 1;
            }
            app.save_all();
        }
    });

    if restart {
        app.start_busya();
    } else if go_back {
        app.busya = None;
        app.screen = Screen::Solo;
    }
}

// ================================================================ Timeline (Custom Full-Width Ruler!)

const TL_MIN: i32 = 1950;
const TL_MAX: i32 = 2026;

/// Custom full-width interactive timeline ruler with decade ticks, draggable pin,
/// and post-submit actual-year comparison bar.
fn timeline_ruler(ui: &mut Ui, guess: &mut i32, actual: Option<i32>) {
    let w = ui.available_width();
    let h = 76.0;
    let sense = if actual.is_some() { Sense::hover() } else { Sense::click_and_drag() };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), sense);
    let pad = 18.0;
    let left = rect.left() + pad;
    let right = rect.right() - pad;
    let span = (right - left).max(1.0);

    let x_for = |y: i32| -> f32 { left + ((y - TL_MIN) as f32 / (TL_MAX - TL_MIN) as f32).clamp(0.0, 1.0) * span };

    if actual.is_none() && (resp.clicked() || resp.dragged()) {
        if let Some(pos) = resp.interact_pointer_pos() {
            let frac = ((pos.x - left) / span).clamp(0.0, 1.0);
            *guess = (TL_MIN as f32 + frac * (TL_MAX - TL_MIN) as f32).round() as i32;
        }
    }

    let p = ui.painter();
    let track = Rect::from_min_max(Pos2::new(left, rect.top() + 22.0), Pos2::new(right, rect.top() + 36.0));

    // Base recessed track
    p.rect_filled(track, CornerRadius::same(7), PANEL);
    p.rect_stroke(track, CornerRadius::same(7), Stroke::new(1.0_f32, BORDER), egui::StrokeKind::Inside);

    // Ticks & decade labels
    for y in TL_MIN..=TL_MAX {
        let x = x_for(y);
        if y % 10 == 0 {
            p.line_segment([Pos2::new(x, track.bottom() + 2.0), Pos2::new(x, track.bottom() + 14.0)], Stroke::new(1.5_f32, DIM));
            p.text(Pos2::new(x, track.bottom() + 17.0), Align2::CENTER_TOP, format!("{y}"), FontId::proportional(11.5), DIM);
        } else if y % 5 == 0 {
            p.line_segment([Pos2::new(x, track.bottom() + 2.0), Pos2::new(x, track.bottom() + 9.0)], Stroke::new(1.0_f32, alpha(DIM, 130)));
        } else {
            p.line_segment([Pos2::new(x, track.bottom() + 2.0), Pos2::new(x, track.bottom() + 5.0)], Stroke::new(1.0_f32, alpha(DIM, 55)));
        }
    }

    let gx = x_for(*guess);

    if let Some(act) = actual {
        let ax = x_for(act);
        let diff = (*guess - act).abs();
        let dcol = if diff == 0 { GOOD } else if diff <= 3 { WARN } else { BAD };
        // Highlighted delta span between guess and actual
        let lo = gx.min(ax);
        let hi = gx.max(ax).max(lo + 4.0);
        p.rect_filled(Rect::from_min_max(Pos2::new(lo, track.top()), Pos2::new(hi, track.bottom())), CornerRadius::same(5), alpha(dcol, 120));

        // Actual year pin (GOOD)
        p.line_segment([Pos2::new(ax, rect.top() + 4.0), Pos2::new(ax, track.bottom() + 2.0)], Stroke::new(2.5_f32, GOOD));
        p.circle_filled(Pos2::new(ax, track.center().y), 9.0, GOOD);
        p.circle_filled(Pos2::new(ax, track.center().y), 4.0, Color32::WHITE);
        p.text(Pos2::new(ax, rect.top() + 2.0), Align2::CENTER_TOP, format!("✓ {act}"), FontId::proportional(12.0), GOOD);
    } else {
        // Active fill up to guess pin
        p.rect_filled(Rect::from_min_max(track.min, Pos2::new(gx.max(left + 6.0), track.bottom())), CornerRadius::same(7), alpha(ACCENT, 135));
    }

    // Guess pin
    p.circle_filled(Pos2::new(gx, track.center().y), 14.0, alpha(ACCENT, 55));
    p.circle_filled(Pos2::new(gx, track.center().y), 10.0, ACCENT);
    p.circle_filled(Pos2::new(gx, track.center().y), 4.0, Color32::WHITE);

    if actual.is_none() {
        resp.on_hover_cursor(egui::CursorIcon::Grab);
    }
}

pub fn show_timeline(app: &mut SongfullApp, ui: &mut Ui) {
    let mut go_back = false;
    let mut restart = false;
    let mut play_req: Option<String> = None;
    let mut stop_req = false;

    centered(ui, 800.0, |ui| {
        ui.horizontal(|ui| {
            if back_button(ui) {
                go_back = true;
            }
            title(ui, tr("⏳ Timeline — Guess the Year", "⏳ Хронология — Угадай год"));
            if let Some(tl) = &app.timeline {
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    pill(ui, &format!("{} {}", tl.score, tr("pts", "очк.")), GOOD);
                    pill(ui, &format!("{}/{}", tl.cur + 1, tl.rounds.len()), DIM);
                });
            }
        });
        ui.add_space(12.0);

        let Some(tl) = &mut app.timeline else { return };

        if tl.finished {
            card(ui, |ui| {
                ui.vertical_centered(|ui| {
                    title(ui, tr("⏳ Timeline Complete!", "⏳ Хронология завершена!"));
                    ui.label(RichText::new(format!("{} {}", tl.score, tr("points", "очков"))).size(34.0).strong().color(GOOD));
                    ui.add_space(12.0);
                });
                for r in &tl.rounds {
                    let t = &app.lib.tracks[r.track];
                    ui.horizontal(|ui| {
                        ui.add(egui::Label::new(RichText::new(t.display()).strong()).truncate());
                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} ({}: {})  +{}",
                                    r.actual_year,
                                    tr("your", "твой"),
                                    r.guess_year,
                                    r.points
                                ))
                                .color(if r.points >= 70 { GOOD } else { DIM }),
                            );
                        });
                    });
                }
                ui.add_space(16.0);
                ui.vertical_centered(|ui| {
                    if accent_button(ui, tr("🔄 Play Again", "🔄 Сыграть ещё"), ACCENT).clicked() {
                        restart = true;
                    }
                });
            });
            return;
        }

        let track_idx = tl.rounds[tl.cur].track;
        let key = format!("tl:{track_idx}");
        let loading = tl.loader.loading(&key);
        let has_clip = tl.loader.clip(&key).is_some();
        let err_msg = tl.loader.err(&key).map(String::from);
        let playing = app.player.is_playing_tag(&key);
        let t = &app.lib.tracks[track_idx];
        let mut do_submit = false;
        let mut do_next = false;

        // Keyboard shortcuts: Space play/stop, Left/Right ±1 (Shift ±5), Enter submit/next
        if !ui.ctx().wants_keyboard_input() {
            if ui.input(|i| i.key_pressed(Key::Space)) && has_clip {
                if playing {
                    stop_req = true;
                } else {
                    play_req = Some(key.clone());
                }
            }
            let r = &mut tl.rounds[tl.cur];
            if !r.submitted {
                let step = if ui.input(|i| i.modifiers.shift) { 5 } else { 1 };
                if ui.input(|i| i.key_pressed(Key::ArrowLeft)) {
                    r.guess_year = (r.guess_year - step).max(TL_MIN);
                }
                if ui.input(|i| i.key_pressed(Key::ArrowRight)) {
                    r.guess_year = (r.guess_year + step).min(TL_MAX);
                }
                if ui.input(|i| i.key_pressed(Key::Enter)) {
                    do_submit = true;
                }
            } else if ui.input(|i| i.key_pressed(Key::Enter)) {
                stop_req = true;
                do_next = true;
            }
        }

        card(ui, |ui| {
            let r = &mut tl.rounds[tl.cur];
            ui.vertical_centered(|ui| {
                if r.submitted {
                    cover(ui, &mut app.images, t.cover.as_deref(), 124.0, &t.id);
                    ui.add_space(6.0);
                    ui.label(RichText::new(t.display()).size(18.0).strong());
                } else {
                    subtle(ui, tr("Listen and drag the timeline (or use ←/→ arrow keys):", "Послушай трек и выбери год на шкале (или стрелками ←/→):"));
                }
                ui.add_space(10.0);
                if play_button(ui, playing, loading, 64.0) {
                    if playing {
                        stop_req = true;
                    } else if has_clip {
                        play_req = Some(key.clone());
                    }
                }
                equalizer_bars(ui, playing, 260.0, 24.0);
                if let Some(e) = &err_msg {
                    ui.label(RichText::new(format!("⚠ {e}")).color(BAD).size(12.5));
                }
            });

            ui.add_space(14.0);

            // Big year readout + fine-tune stepper buttons
            if !r.submitted {
                ui.columns(5, |cols| {
                    cols[0].vertical_centered(|ui| {
                        if secondary_button(ui, "« -5").clicked() {
                            r.guess_year = (r.guess_year - 5).max(TL_MIN);
                        }
                    });
                    cols[1].vertical_centered(|ui| {
                        if secondary_button(ui, "‹ -1").clicked() {
                            r.guess_year = (r.guess_year - 1).max(TL_MIN);
                        }
                    });
                    cols[2].vertical_centered(|ui| {
                        ui.label(RichText::new(format!("{}", r.guess_year)).size(42.0).strong().color(ACCENT));
                    });
                    cols[3].vertical_centered(|ui| {
                        if secondary_button(ui, "+1 ›").clicked() {
                            r.guess_year = (r.guess_year + 1).min(TL_MAX);
                        }
                    });
                    cols[4].vertical_centered(|ui| {
                        if secondary_button(ui, "+5 »").clicked() {
                            r.guess_year = (r.guess_year + 5).min(TL_MAX);
                        }
                    });
                });
            }

            ui.add_space(6.0);
            timeline_ruler(ui, &mut r.guess_year, if r.submitted { Some(r.actual_year as i32) } else { None });
            ui.add_space(14.0);

            ui.vertical_centered(|ui| {
                if !r.submitted {
                    if accent_button(ui, tr("Lock in Year ✓", "Подтвердить год ✓"), GOOD).clicked() {
                        do_submit = true;
                    }
                } else {
                    let diff = (r.guess_year - r.actual_year as i32).abs();
                    let col = if r.points >= 70 { GOOD } else if r.points >= 20 { WARN } else { BAD };
                    ui.label(
                        RichText::new(format!(
                            "{}: {}   ·   {}: {} (Δ{diff})   →   +{} {}",
                            tr("Released", "Вышел"),
                            r.actual_year,
                            tr("your guess", "твой ответ"),
                            r.guess_year,
                            r.points,
                            tr("pts", "очк.")
                        ))
                        .size(18.0)
                        .strong()
                        .color(col),
                    );
                    ui.add_space(12.0);
                    if accent_button(ui, tr("Next track →", "Следующий трек →"), ACCENT).clicked() {
                        stop_req = true;
                        do_next = true;
                    }
                }
            });
        });

        if do_submit {
            tl.submit();
        }
        if do_next {
            tl.next();
        }
    });

    if stop_req {
        app.player.stop();
    }
    if let Some(key) = play_req {
        if let Some(clip) = app.timeline.as_ref().and_then(|t| t.loader.clip(&key)).cloned() {
            app.player.play(&clip, 15.0, false, key);
        }
    }
    if restart {
        app.start_timeline();
    } else if go_back {
        app.player.stop();
        app.timeline = None;
        app.screen = Screen::Solo;
    }
}
