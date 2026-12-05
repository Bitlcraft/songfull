//! Online & Party hub + Pure-Rust TCP 1v1 Duel UI.

use egui::{Key, Layout, RichText, Ui, Vec2};

use crate::app::{Screen, SetupKind, SongfullApp};
use crate::game::{Format, STAGES};
use crate::i18n::tr;
use crate::net::{rank_name, DuelPhase, DuelSession};
use crate::ui::{
    accent_button, back_button, bold_text, card, card_min_h, centered, equalizer_bars, lite_choice_card, pill,
    play_button, secondary_button, segmented_control, slim_slider, stage_bar, subtle, title, ACCENT, ACCENT2, BAD,
    DIM, GOOD, TEXT, WARN,
};

const OPT_KEYS: [Key; 4] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4];

pub struct DuelUi {
    pub format: Format,
    pub rounds: usize,
    pub playlist_id: Option<String>,
}

impl Default for DuelUi {
    fn default() -> Self {
        Self { format: Format::Lite, rounds: 7, playlist_id: None }
    }
}

pub fn show_online_hub(app: &mut SongfullApp, ui: &mut Ui) {
    centered(ui, 900.0, |ui| {
        let (rank, rcol) = rank_name(app.profile.elo);
        ui.horizontal(|ui| {
            title(ui, tr("⚔ Online Duels & Party", "⚔ Онлайн-дуэли и Вечеринка"));
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                pill(ui, &format!("{rank} · {} Elo", app.profile.elo), rcol);
                pill(ui, &format!("W {} / L {}", app.profile.duel_wins, app.profile.duel_losses), DIM);
            });
        });
        subtle(
            ui,
            tr(
                "Challenge a friend over LAN / Radmin / Tailscale / direct IP — the host streams audio clips from their library!",
                "Сразись с другом по LAN / Radmin / Tailscale / IP — хост стримит фрагменты треков из своей медиатеки!",
            ),
        );
        ui.add_space(14.0);

        ui.columns(2, |cols| {
            // Host card
            card_min_h(&mut cols[0], 265.0, |ui| {
                ui.label(bold_text(tr("Host 1v1 Duel", "Создать дуэль 1v1"), 19.0, TEXT));
                subtle(ui, tr("Uses tracks from your library or chosen playlist.", "Использует треки из твоей базы или плейлиста."));
                ui.add_space(10.0);
                segmented_control(
                    ui,
                    "duel_fmt",
                    &mut app.duel_ui.format,
                    &[
                        (Format::Lite, Format::Lite.name()),
                        (Format::Classic, Format::Classic.name()),
                        (Format::Reverse, Format::Reverse.name()),
                    ],
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(bold_text(format!("{}: {}", tr("Rounds", "Раундов"), app.duel_ui.rounds), 13.5, TEXT));
                    ui.add_space(8.0);
                    let mut r = app.duel_ui.rounds as f32;
                    if slim_slider(ui, &mut r, 3.0, 15.0, 150.0) {
                        app.duel_ui.rounds = r.round() as usize;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(tr("Port:", "Порт:"));
                    ui.add(egui::DragValue::new(&mut app.settings.duel_port).range(1024..=65535));
                });
                if !app.lib.playlists.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(tr("Source:", "Источник:"));
                        let cur_name = app
                            .duel_ui
                            .playlist_id
                            .as_deref()
                            .and_then(|id| app.lib.playlists.iter().find(|p| p.id == id))
                            .map(|p| p.name.as_str())
                            .unwrap_or_else(|| tr("Entire Library", "Вся медиатека"));
                        egui::ComboBox::from_id_salt("duel_src").selected_text(cur_name).show_ui(ui, |ui| {
                            if ui.selectable_label(app.duel_ui.playlist_id.is_none(), tr("Entire Library", "Вся медиатека")).clicked() {
                                app.duel_ui.playlist_id = None;
                            }
                            for p in &app.lib.playlists {
                                let sel = app.duel_ui.playlist_id.as_deref() == Some(p.id.as_str());
                                if ui.selectable_label(sel, &p.name).clicked() {
                                    app.duel_ui.playlist_id = Some(p.id.clone());
                                }
                            }
                        });
                    });
                }
                ui.add_space(10.0);
                if accent_button(ui, tr("⚔ Create Room", "⚔ Создать комнату"), ACCENT).clicked() {
                    let pool = app
                        .duel_ui
                        .playlist_id
                        .as_deref()
                        .and_then(|id| app.lib.playlists.iter().find(|p| p.id == id))
                        .map(|p| app.lib.playlist_indices(p))
                        .unwrap_or_else(|| app.lib.playable());
                    if pool.len() < 4 {
                        app.toast(tr("Need at least 4 tracks in selection", "Нужно минимум 4 трека в подборке"), false);
                    } else {
                        let d = DuelSession::host(
                            app.nickname(),
                            app.profile.elo,
                            app.settings.duel_port,
                            app.duel_ui.format,
                            app.duel_ui.rounds,
                            pool,
                        );
                        app.duel = Some(d);
                        app.screen = Screen::Duel;
                    }
                }
            });

            // Join card
            card_min_h(&mut cols[1], 265.0, |ui| {
                ui.label(bold_text(tr("Join Duel", "Войти в дуэль"), 19.0, TEXT));
                subtle(ui, tr("Enter host's IP:Port (no local library needed!).", "Введи IP:Порт хоста (своя библиотека не нужна!)."));
                ui.add_space(12.0);
                ui.label(bold_text("IP:Port", 13.0, DIM));
                ui.add(egui::TextEdit::singleline(&mut app.settings.duel_addr).desired_width(ui.available_width()).margin(egui::Margin::symmetric(10, 7)));
                ui.add_space(16.0);
                if accent_button(ui, tr("Connect", "Подключиться"), GOOD).clicked() {
                    let addr = app.settings.duel_addr.trim().to_string();
                    let d = DuelSession::join(app.nickname(), app.profile.elo, addr);
                    app.duel = Some(d);
                    app.screen = Screen::Duel;
                }
            });
        });

        ui.add_space(16.0);
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(tr("🎉 Local Party Hotseat (2–8 Players)", "🎉 Вечеринка на одном ПК (2–8 игроков)")).size(18.0).strong());
                    subtle(ui, tr("Play together in the same room using keyboard buzzers 1..8.", "Играйте компанией за одним экраном с кнопками 1..8."));
                });
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if accent_button(ui, tr("Setup Party →", "Настроить →"), ACCENT2).clicked() {
                        app.screen = Screen::Setup(SetupKind::Party);
                    }
                });
            });
        });
    });
}

pub fn show_duel(app: &mut SongfullApp, ui: &mut Ui) {
    let mut leave = false;
    let mut play_req: Option<(f32, bool)> = None;
    let mut stop_req = false;
    let mut start_match = false;
    let mut next_round = false;

    centered(ui, 760.0, |ui| {
        ui.horizontal(|ui| {
            if back_button(ui) {
                leave = true;
            }
            title(ui, tr("⚔ 1v1 Duel", "⚔ Дуэль 1v1"));
        });
        ui.add_space(8.0);

        let Some(d) = &mut app.duel else {
            leave = true;
            return;
        };

        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} ({}) : {}", d.my_name, d.my_elo, d.my_score)).size(18.0).strong().color(ACCENT));
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    let opp = if d.opp_name.is_empty() { "..." } else { &d.opp_name };
                    ui.label(RichText::new(format!("{} : {} ({})", d.opp_score, opp, d.opp_elo)).size(18.0).strong().color(ACCENT2));
                });
            });
        });

        ui.add_space(12.0);

        match &d.phase {
            DuelPhase::WaitingForGuest { listen_addr } => {
                let addr = listen_addr.clone();
                card(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.spinner();
                        ui.add_space(8.0);
                        ui.label(RichText::new(tr("Waiting for opponent…", "Ожидание соперника…")).size(19.0).strong());
                        ui.label(RichText::new(&addr).size(24.0).strong().color(GOOD));
                        ui.add_space(8.0);
                        if secondary_button(ui, tr("📋 Copy address", "📋 Скопировать адрес")).clicked() {
                            ui.ctx().copy_text(addr);
                        }
                    });
                });
            }
            DuelPhase::Connecting => {
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(tr("Connecting to host…", "Подключение к хосту…"));
                    });
                });
            }
            DuelPhase::Lobby => {
                card(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new(tr("Opponent connected!", "Соперник подключился!")).size(20.0).strong().color(GOOD));
                        ui.add_space(10.0);
                        if d.is_host {
                            if accent_button(ui, tr("▶ Start Duel!", "▶ Начать дуэль!"), ACCENT).clicked() {
                                start_match = true;
                            }
                        } else {
                            subtle(ui, tr("Waiting for host to start…", "Ждём, пока хост начнёт игру…"));
                        }
                    });
                });
            }
            DuelPhase::LoadingRound => {
                card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(tr("Preparing & streaming audio round…", "Подготовка и передача аудиораунда…"));
                    });
                });
            }
            DuelPhase::Playing => {
                let fmt = d.format;
                let total_rounds = d.total_rounds;
                let Some((r_index, stage, my_done, opp_done, options, disabled)) = d.current.as_ref().map(|r| {
                    (r.index, r.stage, r.my_done, r.opp_done, r.options.clone(), r.disabled.clone())
                }) else {
                    return;
                };
                let playing = app.player.is_playing_tag("duel");
                let prog = if playing { app.player.progress().map(|(e, _)| e) } else { None };

                // Hotkeys 1..4 for Lite
                if fmt == Format::Lite && my_done.is_none() && !ui.ctx().wants_keyboard_input() {
                    for i in 0..options.len().min(4) {
                        if !disabled.contains(&i) && ui.input(|inp| inp.key_pressed(OPT_KEYS[i])) {
                            d.submit_option(i);
                        }
                    }
                }

                card(ui, |ui| {
                    let bar_w = ui.available_width();
                    ui.vertical_centered(|ui| {
                        pill(ui, &format!("Round {}/{}", r_index + 1, total_rounds), ACCENT);
                        ui.add_space(8.0);
                        if play_button(ui, playing, false, 64.0) {
                            if playing {
                                stop_req = true;
                            } else {
                                play_req = Some((STAGES[stage.min(5)], fmt == Format::Reverse));
                            }
                        }
                        equalizer_bars(ui, playing, 240.0, 24.0);
                    });
                    ui.add_space(6.0);
                    stage_bar(ui, &STAGES, stage, prog, bar_w);

                    ui.add_space(12.0);
                    if let Some((ok, pts)) = my_done {
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(if ok {
                                    format!("✓ {} (+{pts})", tr("You guessed it!", "Ты угадал!"))
                                } else {
                                    format!("✕ {}", tr("You missed", "Не угадано"))
                                })
                                .size(19.0)
                                .strong()
                                .color(if ok { GOOD } else { BAD }),
                            );
                            if opp_done.is_none() {
                                subtle(ui, tr("Waiting for opponent…", "Ждём ответ соперника…"));
                            }
                        });
                    } else if fmt == Format::Lite {
                        let mut pick = None;
                        let gap = 10.0;
                        let bw = ((ui.available_width() - gap) / 2.0).max(120.0);
                        egui::Grid::new("duel_opts").num_columns(2).spacing(Vec2::splat(gap)).show(ui, |ui| {
                            for (i, opt) in options.iter().enumerate() {
                                let dis = disabled.contains(&i);
                                let (art, tit) = opt.split_once(" — ").unwrap_or(("", opt.as_str()));
                                if lite_choice_card(ui, tit, art, bw, i + 1, dis) {
                                    pick = Some(i);
                                }
                                if i % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });
                        if let Some(i) = pick {
                            d.submit_option(i);
                        }
                    } else {
                        let mut sub = false;
                        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                            if accent_button(ui, tr("Submit", "Ответить"), ACCENT).clicked() {
                                sub = true;
                            }
                            let resp = ui.add(
                                egui::TextEdit::singleline(&mut d.input)
                                    .desired_width(ui.available_width())
                                    .margin(egui::Margin::symmetric(12, 9))
                                    .hint_text(tr("Type song title…", "Введи название трека…")),
                            );
                            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                sub = true;
                            }
                        });
                        if sub {
                            d.submit_text();
                        }
                    }

                    if my_done.is_none() {
                        ui.add_space(10.0);
                        if secondary_button(ui, tr("⏭ Skip (+seconds)", "⏭ Пропустить (+сек)")).clicked() {
                            d.skip();
                        }
                    }
                });
            }
            DuelPhase::RoundEnd => {
                if let Some(r) = &d.current {
                    card(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new(format!("{} — {}", r.answer_artist, r.answer_title)).size(22.0).strong());
                            ui.add_space(8.0);
                            if let Some((ok, pts)) = r.my_done {
                                ui.label(format!("{}: {} (+{pts})", d.my_name, if ok { "✓" } else { "✕" }));
                            }
                            if let Some((ok, pts)) = r.opp_done {
                                ui.label(format!("{}: {} (+{pts})", d.opp_name, if ok { "✓" } else { "✕" }));
                            }
                            ui.add_space(12.0);
                            if d.is_host {
                                if accent_button(ui, tr("Next round →", "Следующий раунд →"), ACCENT).clicked() {
                                    next_round = true;
                                }
                            } else {
                                subtle(ui, tr("Waiting for host…", "Ждём хоста…"));
                            }
                        });
                    });
                }
            }
            DuelPhase::Finished => {
                card(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        let res = if d.my_score > d.opp_score {
                            (tr("🏆 VICTORY!", "🏆 ПОБЕДА!"), GOOD)
                        } else if d.my_score < d.opp_score {
                            (tr("💔 DEFEAT", "💔 ПОРАЖЕНИЕ"), BAD)
                        } else {
                            (tr("🤝 DRAW", "🤝 НИЧЬЯ"), WARN)
                        };
                        ui.label(RichText::new(res.0).size(30.0).strong().color(res.1));
                        ui.label(RichText::new(format!("{} : {}", d.my_score, d.opp_score)).size(24.0).strong());
                        if let Some(delta) = d.elo_delta {
                            let sign = if delta >= 0 { "+" } else { "" };
                            pill(ui, &format!("Elo {sign}{delta}"), if delta >= 0 { GOOD } else { BAD });
                        }
                        ui.add_space(14.0);
                        if accent_button(ui, tr("Back to Online", "Назад в Онлайн"), ACCENT).clicked() {
                            leave = true;
                        }
                    });
                });
            }
            DuelPhase::Error(e) => {
                card(ui, |ui| {
                    ui.label(RichText::new(format!("⚠ {e}")).color(BAD));
                    ui.add_space(8.0);
                    if accent_button(ui, tr("Back", "Назад"), ACCENT).clicked() {
                        leave = true;
                    }
                });
            }
        }
    });

    if stop_req {
        app.player.stop();
    }
    if let Some((secs, rev)) = play_req {
        if let Some(clip) = app.duel.as_ref().and_then(|d| d.current.as_ref()).map(|r| r.clip.clone()) {
            app.player.play(&clip, secs, rev, "duel");
        }
    }
    if start_match {
        let tok = app.settings.yandex_token.clone();
        if let Some(d) = &mut app.duel {
            d.host_start(&app.lib, &tok);
        }
    }
    if next_round {
        app.player.stop();
        let tok = app.settings.yandex_token.clone();
        if let Some(d) = &mut app.duel {
            d.host_next(&app.lib, &tok);
        }
    }
    if leave {
        app.player.stop();
        app.duel = None;
        app.screen = Screen::Online;
    }
}
