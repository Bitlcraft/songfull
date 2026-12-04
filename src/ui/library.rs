//! Music Library UI: import from Yandex Music, Spotify, Deezer, Local folders,
//! Text/CSV; browse & search tracks; edit custom emoji riddles; enrich metadata.

use egui::{RichText, Ui};

use crate::app::{ImportOutput, SongfullApp};
use crate::i18n::{tr, tracks_word};
use crate::model::Source;
use crate::providers::{deezer, local, spotify, textimport, yandex};
use crate::ui::{accent_button, card, centered, cover, pill, subtle, title, ACCENT, BAD, DIM, WARN};

#[derive(Default, PartialEq, Eq, Clone, Copy)]
pub enum LibTab {
    #[default]
    Connect,
    Tracks,
    Playlists,
}

#[derive(Default)]
pub struct LibraryUi {
    pub tab: LibTab,
    pub yandex_link: String,
    pub deezer_link: String,
    pub paste_text: String,
    pub paste_name: String,
    pub search: String,
    pub editing_emoji: Option<(usize, String)>,
}

pub fn show(app: &mut SongfullApp, ui: &mut Ui) {
    centered(ui, 980.0, |ui| {
        ui.horizontal(|ui| {
            title(ui, tr("🎶 Your Music Library", "🎶 Твоя Медиатека"));
            pill(ui, &tracks_word(app.lib.tracks.len()), ACCENT);
            pill(ui, &format!("{} {}", app.lib.artists().len(), tr("artists", "артистов")), DIM);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let enriching = app.enrich_job.is_some();
                if ui
                    .add_enabled(!enriching && !app.lib.tracks.is_empty(), egui::Button::new(tr("✨ Enrich covers/years", "✨ Обогатить обложки/годы")))
                    .on_hover_text(tr("Fetches missing covers, years & genres via Deezer/iTunes", "Догружает обложки, годы и жанры через Deezer/iTunes"))
                    .clicked()
                {
                    start_enrich(app);
                }
                if ui.button(tr("⚡ Demo Pack", "⚡ Демо-пак")).clicked() {
                    crate::ui::home::load_demo_pack(app);
                }
            });
        });

        // Active background job banner
        if app.import_job.is_some() || app.enrich_job.is_some() {
            ui.add_space(6.0);
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    if app.import_job.is_some() {
                        let st = app.import_status.lock().map(|s| s.clone()).unwrap_or_default();
                        ui.label(RichText::new(st).strong());
                    } else {
                        ui.label(RichText::new(tr("Enriching track metadata in background…", "Обогащение метаданных в фоне…")).strong());
                    }
                });
            });
        }

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            for (t, lbl) in [
                (LibTab::Connect, tr("🔌 Connect & Import", "🔌 Подключить и импорт")),
                (LibTab::Tracks, tr("🎵 Tracks", "🎵 Треки")),
                (LibTab::Playlists, tr("📁 Playlists", "📁 Плейлисты")),
            ] {
                if ui.selectable_label(app.lib_ui.tab == t, RichText::new(lbl).size(15.5).strong()).clicked() {
                    app.lib_ui.tab = t;
                }
            }
        });
        ui.add_space(10.0);

        match app.lib_ui.tab {
            LibTab::Connect => show_connect(app, ui),
            LibTab::Tracks => show_tracks(app, ui),
            LibTab::Playlists => show_playlists(app, ui),
        }
    });
}

fn show_connect(app: &mut SongfullApp, ui: &mut Ui) {
    let busy = app.import_job.is_some();

    // 1. Yandex Music
    card(ui, |ui| {
        ui.horizontal(|ui| {
            pill(ui, "YANDEX MUSIC", Source::Yandex.color());
            ui.label(RichText::new(tr("Full MP3 intros + Likes + Playlists + Links", "Полные MP3-интро + Мне нравится + Плейлисты + Ссылки")).strong());
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(tr("OAuth Token:", "OAuth-токен:"));
            ui.add(egui::TextEdit::singleline(&mut app.settings.yandex_token).password(true).desired_width(360.0));
            if ui.button(tr("🔑 Get token", "🔑 Получить токен")).clicked() {
                let _ = open::that(yandex::TOKEN_URL);
            }
            if ui.add_enabled(!busy && !app.settings.yandex_token.trim().is_empty(), egui::Button::new(tr("⬇ Sync My Library", "⬇ Синхронизировать"))).clicked() {
                let tok = yandex::clean_token(&app.settings.yandex_token);
                app.settings.yandex_token = tok.clone();
                app.save_all();
                app.spawn_import("Yandex Music…", move |st| {
                    let cb = |s: String| {
                        if let Ok(mut g) = st.lock() {
                            *g = s;
                        }
                    };
                    let mut lists = vec![];
                    let liked = yandex::liked(&tok, &cb)?;
                    lists.push(("Yandex ❤".into(), Source::Yandex, liked));
                    if let Ok(pls) = yandex::playlists(&tok, &cb) {
                        for (n, t) in pls {
                            lists.push((n, Source::Yandex, t));
                        }
                    }
                    Ok(ImportOutput { lists, spotify_refresh: None })
                });
            }
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(tr("Or paste link:", "Или ссылка:"));
            ui.add(
                egui::TextEdit::singleline(&mut app.lib_ui.yandex_link)
                    .desired_width(420.0)
                    .hint_text("https://music.yandex.ru/users/.../playlists/... / album / artist"),
            );
            if ui.add_enabled(!busy && !app.lib_ui.yandex_link.trim().is_empty(), egui::Button::new(tr("Import Link", "Импорт"))).clicked() {
                let link = app.lib_ui.yandex_link.trim().to_string();
                let tok = yandex::clean_token(&app.settings.yandex_token);
                app.spawn_import("Yandex link…", move |st| {
                    let cb = |s: String| {
                        if let Ok(mut g) = st.lock() {
                            *g = s;
                        }
                    };
                    let res = yandex::import_link(&link, &tok, &cb)?;
                    Ok(ImportOutput {
                        lists: res.into_iter().map(|(n, t)| (n, Source::Yandex, t)).collect(),
                        spotify_refresh: None,
                    })
                });
            }
        });
    });

    ui.add_space(10.0);

    // 2. Spotify
    card(ui, |ui| {
        ui.horizontal(|ui| {
            pill(ui, "SPOTIFY", Source::Spotify.color());
            ui.label(RichText::new(tr("OAuth PKCE — Liked Songs, Top Tracks & Playlists", "OAuth PKCE — Любимые, Топ и Плейлисты")).strong());
        });
        subtle(
            ui,
            &format!(
                "{} {}",
                tr("Create an app at developer.spotify.com with Redirect URI:", "Создай приложение на developer.spotify.com с Redirect URI:"),
                spotify::REDIRECT
            ),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Client ID:");
            ui.add(egui::TextEdit::singleline(&mut app.settings.spotify_client_id).desired_width(300.0));
            let has_id = !app.settings.spotify_client_id.trim().is_empty();
            if ui.add_enabled(!busy && has_id, egui::Button::new(tr("🎧 Login & Sync Spotify", "🎧 Войти и синхронизировать"))).clicked() {
                let cid = app.settings.spotify_client_id.trim().to_string();
                let ref_tok = app.settings.spotify_refresh.clone();
                app.save_all();
                app.spawn_import("Spotify…", move |st| {
                    let cb = |s: String| {
                        if let Ok(mut g) = st.lock() {
                            *g = s;
                        }
                    };
                    let tok = if !ref_tok.is_empty() {
                        spotify::refresh(&cid, &ref_tok).or_else(|_| spotify::login(&cid, &cb))?
                    } else {
                        spotify::login(&cid, &cb)?
                    };
                    let mut lists = vec![];
                    if let Ok(l) = spotify::liked(&tok, &cb) {
                        lists.push(("Spotify ❤".into(), Source::Spotify, l));
                    }
                    if let Ok(t) = spotify::top(&tok, &cb) {
                        lists.push(("Spotify Top".into(), Source::Spotify, t));
                    }
                    if let Ok(pls) = spotify::playlists(&tok, &cb) {
                        for (n, t) in pls {
                            lists.push((n, Source::Spotify, t));
                        }
                    }
                    Ok(ImportOutput { lists, spotify_refresh: Some(tok.refresh) })
                });
            }
        });
    });

    ui.add_space(10.0);

    // 3. Deezer + Local Folder side by side
    ui.columns(2, |cols| {
        card(&mut cols[0], |ui| {
            ui.horizontal(|ui| {
                pill(ui, "DEEZER", Source::Deezer.color());
                ui.label(RichText::new(tr("No auth needed!", "Без авторизации!")).strong());
            });
            subtle(ui, tr("Paste a playlist/album/artist URL or your Deezer User ID.", "Вставь ссылку на плейлист/альбом/артиста или свой User ID."));
            ui.add_space(6.0);
            ui.add(egui::TextEdit::singleline(&mut app.lib_ui.deezer_link).desired_width(ui.available_width()).hint_text("https://www.deezer.com/playlist/... or User ID"));
            ui.add_space(6.0);
            if ui.add_enabled(!busy && !app.lib_ui.deezer_link.trim().is_empty(), egui::Button::new(tr("⬇ Import Deezer", "⬇ Импорт Deezer"))).clicked() {
                let link = app.lib_ui.deezer_link.trim().to_string();
                app.spawn_import("Deezer…", move |st| {
                    let cb = |s: String| {
                        if let Ok(mut g) = st.lock() {
                            *g = s;
                        }
                    };
                    let res = deezer::import_link(&link, &cb)?;
                    Ok(ImportOutput {
                        lists: res.into_iter().map(|(n, t)| (n, Source::Deezer, t)).collect(),
                        spotify_refresh: None,
                    })
                });
            }
        });

        card(&mut cols[1], |ui| {
            ui.horizontal(|ui| {
                pill(ui, "LOCAL FILES", Source::Local.color());
                ui.label(RichText::new("MP3 / FLAC / OGG / WAV / M4A").strong());
            });
            subtle(ui, tr("Scan any folder on your PC — plays real intros offline!", "Просканируй папку с музыкой — играет реальные интро офлайн!"));
            ui.add_space(16.0);
            if accent_button(ui, tr("📂 Choose Music Folder", "📂 Выбрать папку с музыкой"), Source::Local.color()).clicked() && !busy {
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    let name = dir.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Local".into());
                    app.spawn_import("Scanning folder…", move |st| {
                        let cb = |s: String| {
                            if let Ok(mut g) = st.lock() {
                                *g = s;
                            }
                        };
                        let tracks = local::scan(&dir, &cb);
                        Ok(ImportOutput { lists: vec![(name, Source::Local, tracks)], spotify_refresh: None })
                    });
                }
            }
        });
    });

    ui.add_space(10.0);

    // 4. Text / CSV import (Apple Music, YouTube Music, VK, Exportify, etc.)
    card(ui, |ui| {
        ui.horizontal(|ui| {
            pill(ui, "CSV / TXT", Source::Import.color());
            ui.label(RichText::new(tr("Universal Import (Apple Music, YouTube Music, VK, Exportify)", "Универсальный импорт (Apple Music, YouTube Music, VK, CSV)")).strong());
        });
        subtle(ui, tr("Paste 'Artist - Title' lines or load a CSV file.", "Вставь строки «Артист - Название» или загрузи CSV-файл."));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(tr("Playlist name:", "Название плейлиста:"));
            ui.add(egui::TextEdit::singleline(&mut app.lib_ui.paste_name).desired_width(220.0).hint_text("My Mix"));
            if ui.button(tr("📄 Load CSV/TXT file", "📄 Загрузить файл")).clicked() {
                if let Some(path) = rfd::FileDialog::new().add_filter("CSV/TXT", &["csv", "txt"]).pick_file() {
                    if let Ok(txt) = std::fs::read_to_string(&path) {
                        app.lib_ui.paste_text = txt;
                        if app.lib_ui.paste_name.is_empty() {
                            app.lib_ui.paste_name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                        }
                    }
                }
            }
        });
        ui.add_space(4.0);
        ui.add(
            egui::TextEdit::multiline(&mut app.lib_ui.paste_text)
                .desired_rows(4)
                .desired_width(ui.available_width())
                .hint_text("Daft Punk - Instant Crush\nКино - Группа крови"),
        );
        ui.add_space(6.0);
        if ui.button(tr("➕ Import Tracks", "➕ Импортировать треки")).clicked() && !app.lib_ui.paste_text.trim().is_empty() {
            let tracks = textimport::parse(&app.lib_ui.paste_text);
            let (ids, st) = app.lib.merge(tracks);
            let pname = if app.lib_ui.paste_name.trim().is_empty() {
                "Imported".into()
            } else {
                app.lib_ui.paste_name.trim().to_string()
            };
            if !ids.is_empty() {
                app.lib.add_playlist(pname, Source::Import, ids);
            }
            app.save_all();
            app.lib_ui.paste_text.clear();
            app.toast(format!("+{} {}", st.added, tr("tracks imported!", "треков импортировано!")), true);
        }
    });
}

fn show_tracks(app: &mut SongfullApp, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.lib_ui.search)
                .desired_width(360.0)
                .hint_text(tr("Search your library…", "Поиск по медиатеке…")),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if !app.lib.tracks.is_empty() && ui.button(RichText::new(tr("🗑 Clear Library", "🗑 Очистить")).color(BAD)).clicked() {
                app.lib = Default::default();
                app.lib.dirty = true;
                app.save_all();
            }
        });
    });
    ui.add_space(8.0);

    let q = crate::util::normalize(&app.lib_ui.search);
    let indices: Vec<usize> = (0..app.lib.tracks.len())
        .filter(|&i| q.is_empty() || app.lib.search.get(i).map(|s| s.contains(&q)).unwrap_or(false))
        .take(150)
        .collect();

    if indices.is_empty() {
        subtle(ui, tr("No matching tracks.", "Треков не найдено."));
        return;
    }

    let mut remove_idx = None;
    let mut save_emoji: Option<(usize, String)> = None;

    for idx in indices {
        let t = app.lib.tracks[idx].clone();
        card(ui, |ui| {
            ui.horizontal(|ui| {
                cover(ui, &mut app.images, t.cover.as_deref(), 42.0, &t.id);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&t.title).strong());
                        pill(ui, t.source.label(), t.source.color());
                        if let Some(y) = t.year {
                            pill(ui, &y.to_string(), DIM);
                        }
                        if let Some(e) = crate::emoji::riddle(&t) {
                            pill(ui, &e, WARN);
                        }
                        if t.unplayable {
                            pill(ui, "NO AUDIO", BAD);
                        }
                    });
                    subtle(ui, &format!("{}{}", t.artist(), t.genre.as_ref().map(|g| format!(" · {g}")).unwrap_or_default()));
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("🗑").clicked() {
                        remove_idx = Some(idx);
                    }
                    if ui.small_button("😀").on_hover_text(tr("Edit emoji riddle", "Задать эмодзи-загадку")).clicked() {
                        app.lib_ui.editing_emoji = Some((idx, t.emoji.clone().unwrap_or_default()));
                    }
                });
            });

            if let Some((eidx, buf)) = &mut app.lib_ui.editing_emoji {
                if *eidx == idx {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label("Emoji:");
                        ui.text_edit_singleline(buf);
                        if ui.button("✓").clicked() {
                            save_emoji = Some((idx, buf.clone()));
                        }
                    });
                }
            }
        });
        ui.add_space(4.0);
    }

    if let Some((idx, val)) = save_emoji {
        app.lib.tracks[idx].emoji = if val.trim().is_empty() { None } else { Some(val.trim().to_string()) };
        app.lib.dirty = true;
        app.lib_ui.editing_emoji = None;
        app.save_all();
    }
    if let Some(idx) = remove_idx {
        app.lib.remove_track(idx);
        app.save_all();
    }
}

fn show_playlists(app: &mut SongfullApp, ui: &mut Ui) {
    if app.lib.playlists.is_empty() {
        subtle(ui, tr("No playlists yet. Import from Yandex, Spotify, Deezer, or a local folder!", "Плейлистов пока нет."));
        return;
    }
    let mut del = None;
    for (i, p) in app.lib.playlists.iter().enumerate() {
        let cnt = app.lib.playlist_indices(p).len();
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&p.name).size(16.0).strong());
                pill(ui, p.source.label(), p.source.color());
                pill(ui, &tracks_word(cnt), DIM);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("🗑").clicked() {
                        del = Some(i);
                    }
                });
            });
        });
        ui.add_space(6.0);
    }
    if let Some(i) = del {
        app.lib.playlists.remove(i);
        app.lib.dirty = true;
        app.save_all();
    }
}

fn start_enrich(app: &mut SongfullApp) {
    let targets: Vec<(usize, crate::model::Track)> = app
        .lib
        .tracks
        .iter()
        .enumerate()
        .filter(|(_, t)| t.cover.is_none() || t.year.is_none() || t.genre.is_none())
        .take(60)
        .map(|(i, t)| (i, t.clone()))
        .collect();
    if targets.is_empty() {
        app.toast(tr("All tracks already have metadata!", "У всех треков уже есть метаданные!"), true);
        return;
    }
    app.enrich_job = Some(poll_promise::Promise::spawn_thread("enrich", move || {
        let mut out = vec![];
        for (i, t) in targets {
            if let Some(e) = crate::resolver::enrich(&t) {
                out.push((i, e));
            }
        }
        out
    }));
}
