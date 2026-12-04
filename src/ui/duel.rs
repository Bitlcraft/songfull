//! Online & Party hub + Pure-Rust TCP 1v1 Duel UI.

use egui::{Color32, Key, RichText, Ui, Vec2};

use crate::app::{Screen, SetupKind, SongfullApp};
use crate::game::{Format, STAGES};
use crate::i18n::tr;
use crate::net::{rank_name, DuelPhase, DuelSession};
use crate::ui::{accent_button, back_button, card, centered, pill, play_button, stage_bar, subtle, title, ACCENT, ACCENT2, BAD, CARD_HI, DIM, GOOD, WARN};

pub struct DuelUi {
    pub format: Format,
    pub rounds: usize,
}

impl Default for DuelUi {
    fn default() -> Self {
        Self { format: Format::Lite, rounds: 7 }
    }
}

pub fn show_online_hub(app: &mut SongfullApp, ui: &mut Ui) {
    centered(ui, 880.0, |ui| {
        let (rank, rcol) = rank_name(app.profile.elo);
        ui.horizontal(|ui| {
            title(ui, tr("⚔ Online Duels & Party", "⚔ Онлайн-дуэли и Вечеринка"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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
            card(&mut cols[0], |ui| {
                ui.label(RichText::new(tr("🏠 Host 1v1 Duel", "🏠 Создать дуэль 1v1")).size(20.0).strong());
                subtle(ui, tr("Uses tracks from your library.", "Использует треки из твоей медиатеки."));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(tr("Format:", "Формат:"));
                    for f in [Format::Lite, Format::Classic, Format::Reverse] {
                        if ui.selectable_label(app.duel_ui.format == f, f.name()).clicked() {
                            app.duel_ui.format = f;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(tr("Rounds:", "Раундов:"));
                    ui.add(egui::Slider::new(&mut app.duel_ui.rounds, 3..=15));
                });
                ui.horizontal(|ui| {
                    ui.label(tr("Port:", "Порт:"));
                    ui.add(egui::DragValue::new(&mut app.settings.duel_port).range(1024..=65535));
                });
                ui.add_space(10.0);
                if accent_button(ui, tr("⚔ Create Room", "⚔ Создать комнату"), ACCENT).clicked() {
                    let pool = app.lib.playable();
                    if pool.len() < 4 {
                        app.toast(tr("Need at least 4 tracks in library", "Нужно минимум 4 трека в медиатеке"), false);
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
            card(&mut cols[1], |ui| {
                ui.label(RichText::new(tr("🔗 Join Duel", "🔗 Войти в дуэль")).size(20.0).strong());
                subtle(ui, tr("Enter host's IP:Port (no local library needed!).", "Введи IP:Порт хоста (своя библиотека не нужна!)."));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label("IP:Port:");
                    ui.text_edit_singleline(&mut app.settings.duel_addr);
                });
                ui.add_space(34.0);
                if accent_button(ui, tr("🔌 Connect", "🔌 Подключиться"), GOOD).clicked() {
                    let addr = app.settings.duel_addr.trim().to_string();
                    let d = DuelSession::join(app.nickname(), app.profile.elo, addr);
                    app.duel = Some(d);
                    app.screen = Screen::Duel;
                }
            });
        });

        ui.add_space(16.0);
        // Party Hotseat shortcut
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(tr("🎉 Local Party Hotseat (2–8 Players)", "🎉 Вечеринка на одном ПК (2–8 игроков)")).size(19.0).strong());
                    subtle(ui, tr("Play together in the same room using keyboard buzzers 1..8.", "Играйте компанией за одним экраном с кнопками 1..8."));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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

        // Score header
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} ({}) : {}", d.my_name, d.my_elo, d.my_score)).size(18.0).strong().color(ACCENT));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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
                        if ui.button(tr("📋 Copy address", "📋 Скопировать адрес")).clicked() {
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

                card(ui, |ui| {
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
                        ui.add_space(8.0);
                        stage_bar(ui, &STAGES, stage, prog, 620.0_f32.min(ui.available_width()));
                    });

                    ui.add_space(12.0);
                    if let Some((ok, pts)) = my_done {
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(if ok {
                                    format!("✓ {} (+{pts})", tr("You guessed it!", "Ты угадал!"))
                                } else {
                                    format!("✗ {}", tr("You missed", "Не угадано"))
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
                        egui::Grid::new("duel_opts").num_columns(2).spacing(Vec2::splat(10.0)).show(ui, |ui| {
                            let bw = (ui.available_width() - 10.0) / 2.0;
                            for (i, opt) in options.iter().enumerate() {
                                let dis = disabled.contains(&i);
                                if ui
                                    .add_enabled(
                                        !dis,
                                        egui::Button::new(RichText::new(opt).size(14.0).color(if dis { DIM } else { Color32::WHITE }))
                                            .fill(if dis { BAD.linear_multiply(0.18) } else { CARD_HI })
                                            .min_size(Vec2::new(bw, 54.0)),
                                    )
                                    .clicked()
                                {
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
                        ui.horizontal(|ui| {
                            let resp = ui.add(
                                egui::TextEdit::singleline(&mut d.input)
                                    .desired_width(ui.available_width() - 120.0)
                                    .hint_text(tr("Type song title…", "Введи название трека…")),
                            );
                            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                sub = true;
                            }
                            if accent_button(ui, tr("Submit", "Ответить"), ACCENT).clicked() {
                                sub = true;
                            }
                        });
                        if sub {
                            d.submit_text();
                        }
                    }

                    if my_done.is_none() {
                        ui.add_space(10.0);
                        if ui.button(tr("⏭ Skip (+seconds)", "⏭ Пропустить (+сек)")).clicked() {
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
                                ui.label(format!("{}: {} (+{pts})", d.my_name, if ok { "✓" } else { "✗" }));
                            }
                            if let Some((ok, pts)) = r.opp_done {
                                ui.label(format!("{}: {} (+{pts})", d.opp_name, if ok { "✓" } else { "✗" }));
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
