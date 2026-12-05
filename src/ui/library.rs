//! Music Library UI: import from Yandex Music, Spotify, Deezer, Local folders,
//! Text/CSV; browse & search tracks; edit custom emoji riddles; manage Guest/Global playlists.

use egui::{Layout, RichText, Ui};

use crate::app::{ImportOutput, SongfullApp};
use crate::i18n::{tr, tracks_word};
use crate::model::Source;
use crate::providers::{deezer, local, soundcloud, spotify, textimport, yandex};
use crate::ui::{
    accent_button, bold_text, card, card_min_h, centered, cover, pill, secondary_button, subtle, title, ACCENT, BAD,
    BORDER, DIM, TEXT, WARN,
};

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
    pub soundcloud_link: String,
    pub deezer_link: String,
    pub paste_text: String,
    pub paste_name: String,
    pub search: String,
    pub editing_emoji: Option<(usize, String)>,
    pub confirm_clear: bool,
}

pub fn show(app: &mut SongfullApp, ui: &mut Ui) {
    centered(ui, 1000.0, |ui| {
        ui.horizontal(|ui| {
            title(ui, tr("🎶 Your Music Library", "🎶 Твоя Медиатека"));
            pill(ui, &tracks_word(app.lib.tracks.len()), ACCENT);
            pill(ui, &format!("{} {}", app.lib.artists().len(), tr("artists", "артистов")), DIM);

            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                let enriching = app.enrich_job.is_some();
                if ui
                    .add_enabled(
                        !enriching && !app.lib.tracks.is_empty(),
                        egui::Button::new(tr("✨ Enrich metadata", "✨ Обогатить")),
                    )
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
                if ui.selectable_label(app.lib_ui.tab == t, RichText::new(lbl).size(15.0).strong()).clicked() {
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

    // 1. Yandex Music (overflow-free right_to_left button-first rows)
    card(ui, |ui| {
        ui.horizontal(|ui| {
            pill(ui, "YANDEX MUSIC", Source::Yandex.color());
            ui.label(RichText::new(tr("Full MP3 intros · Likes · Own & Saved Playlists · Share Links", "Полные MP3-интро · Мне нравится · Свои и чужие плейлисты · Ссылки")).strong());
        });
        ui.add_space(8.0);
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add_enabled(!busy && !app.settings.yandex_token.trim().is_empty(), egui::Button::new(tr("⬇ Sync", "⬇ Синхр.")))
                .clicked()
            {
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
            if ui.button(tr("🔑 Token", "🔑 Токен")).clicked() {
                let _ = open::that(yandex::TOKEN_URL);
            }
            ui.add(
                egui::TextEdit::singleline(&mut app.settings.yandex_token)
                    .password(true)
                    .desired_width(ui.available_width())
                    .hint_text(tr("Paste Yandex OAuth token or redirect URL…", "Вставь OAuth-токен Яндекса или ссылку после входа…")),
            );
        });
        ui.add_space(6.0);
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add_enabled(!busy && !app.lib_ui.yandex_link.trim().is_empty(), egui::Button::new(tr("Import Link", "Импорт ссылки")))
                .clicked()
            {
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
            ui.add(
                egui::TextEdit::singleline(&mut app.lib_ui.yandex_link)
                    .desired_width(ui.available_width())
                    .hint_text("https://music.yandex.ru/playlists/lk.... | users/.../playlists/... | album/... | artist/..."),
            );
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
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            let has_id = !app.settings.spotify_client_id.trim().is_empty();
            if ui
                .add_enabled(!busy && has_id, egui::Button::new(tr("🎧 Login & Sync", "🎧 Войти и синхр.")))
                .clicked()
            {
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
            ui.add(
                egui::TextEdit::singleline(&mut app.settings.spotify_client_id)
                    .desired_width(ui.available_width())
                    .hint_text("Spotify Client ID…"),
            );
        });
    });

    ui.add_space(10.0);

    // 3. SoundCloud (zero auth, full progressive MP3 intros!)
    card(ui, |ui| {
        ui.horizontal(|ui| {
            pill(ui, "SOUNDCLOUD", Source::SoundCloud.color());
            ui.label(bold_text(tr("No auth needed — Playlists, User Likes, Tracks & Full MP3 Intros", "Без авторизации — Плейлисты, Лайки профиля, Треки и полные MP3-интро"), 14.5, TEXT));
        });
        subtle(
            ui,
            tr(
                "Paste any soundcloud.com playlist, user profile (imports likes + tracks), track URL, or on.soundcloud.com link.",
                "Вставь ссылку на плейлист, профиль (импортирует лайки + треки), трек или короткую ссылку on.soundcloud.com.",
            ),
        );
        ui.add_space(6.0);
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add_enabled(!busy && !app.lib_ui.soundcloud_link.trim().is_empty(), egui::Button::new(tr("Import SoundCloud", "Импорт SoundCloud")))
                .clicked()
            {
                let link = app.lib_ui.soundcloud_link.trim().to_string();
                app.spawn_import("SoundCloud…", move |st| {
                    let cb = |s: String| {
                        if let Ok(mut g) = st.lock() {
                            *g = s;
                        }
                    };
                    let res = soundcloud::import_link(&link, &cb)?;
                    Ok(ImportOutput {
                        lists: res.into_iter().map(|(n, t)| (n, Source::SoundCloud, t)).collect(),
                        spotify_refresh: None,
                    })
                });
            }
            ui.add(
                egui::TextEdit::singleline(&mut app.lib_ui.soundcloud_link)
                    .desired_width(ui.available_width())
                    .hint_text("https://soundcloud.com/user/sets/...  or  https://soundcloud.com/username/likes"),
            );
        });
    });

    ui.add_space(10.0);

    // 4. Deezer + Local Folder (equal height cards!)
    ui.columns(2, |cols| {
        card_min_h(&mut cols[0], 145.0, |ui| {
            ui.horizontal(|ui| {
                pill(ui, "DEEZER", Source::Deezer.color());
                ui.label(RichText::new(tr("No auth needed!", "Без авторизации!")).strong());
            });
            subtle(ui, tr("Paste a playlist/album/artist URL or User ID.", "Вставь ссылку на плейлист/альбом/артиста или User ID."));
            ui.add_space(8.0);
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled(!busy && !app.lib_ui.deezer_link.trim().is_empty(), egui::Button::new(tr("⬇ Import", "⬇ Импорт")))
                    .clicked()
                {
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
                ui.add(
                    egui::TextEdit::singleline(&mut app.lib_ui.deezer_link)
                        .desired_width(ui.available_width())
                        .hint_text("deezer.com/playlist/... or ID"),
                );
            });
        });

        card_min_h(&mut cols[1], 145.0, |ui| {
            ui.horizontal(|ui| {
                pill(ui, "LOCAL FILES", Source::Local.color());
                ui.label(RichText::new("MP3 / FLAC / OGG / WAV / M4A").strong());
            });
            subtle(ui, tr("Scan any folder on your PC — plays real intros offline!", "Просканируй папку с музыкой — играет реальные интро офлайн!"));
            ui.add_space(10.0);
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

    // 4. Text / CSV import
    card(ui, |ui| {
        ui.horizontal(|ui| {
            pill(ui, "CSV / TXT", Source::Import.color());
            ui.label(RichText::new(tr("Universal Import (Apple Music, YouTube Music, VK, Exportify)", "Универсальный импорт (Apple Music, YouTube Music, VK, CSV)")).strong());
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(tr("Playlist name:", "Название:"));
            ui.add(egui::TextEdit::singleline(&mut app.lib_ui.paste_name).desired_width(220.0).hint_text("My Mix"));
            if secondary_button(ui, tr("📄 Load CSV/TXT file", "📄 Загрузить файл")).clicked() {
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
                .desired_rows(3)
                .desired_width(ui.available_width())
                .hint_text("Daft Punk - Instant Crush\nКино - Группа крови"),
        );
        ui.add_space(6.0);
        if accent_button(ui, tr("➕ Import Tracks", "➕ Импортировать треки"), ACCENT).clicked() && !app.lib_ui.paste_text.trim().is_empty() {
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
    let unplayable_cnt = app.lib.tracks.iter().filter(|t| t.unplayable).count();
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.lib_ui.search)
                .desired_width(340.0)
                .hint_text(tr("Search your library…", "Поиск по медиатеке…")),
        );
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            if !app.lib.tracks.is_empty() {
                if app.lib_ui.confirm_clear {
                    if ui.button(RichText::new(tr("Confirm Clear?", "Точно очистить?")).color(BAD).strong()).clicked() {
                        app.lib = Default::default();
                        app.lib.dirty = true;
                        app.lib_ui.confirm_clear = false;
                        app.save_all();
                    }
                    if ui.button(tr("Cancel", "Отмена")).clicked() {
                        app.lib_ui.confirm_clear = false;
                    }
                } else if ui.button(RichText::new(tr("🗑 Clear Library", "🗑 Очистить")).color(BAD)).clicked() {
                    app.lib_ui.confirm_clear = true;
                }
            }
            if unplayable_cnt > 0
                && ui
                    .button(format!("🔄 {} ({unplayable_cnt})", tr("Retry NO AUDIO", "Сбросить NO AUDIO")))
                    .clicked()
            {
                let n = app.lib.reset_unplayable();
                app.save_all();
                app.toast(format!("{} {n}", tr("Reset audio flags for", "Сброшены флаги аудио для")), true);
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

    card(ui, |ui| {
        for (row_i, idx) in indices.into_iter().enumerate() {
            if row_i > 0 {
                let r = ui.available_rect_before_wrap();
                ui.painter().line_segment(
                    [egui::Pos2::new(r.left(), r.top()), egui::Pos2::new(r.right(), r.top())],
                    egui::Stroke::new(1.0_f32, BORDER),
                );
                ui.add_space(4.0);
            }
            let t = app.lib.tracks[idx].clone();
            ui.horizontal(|ui| {
                cover(ui, &mut app.images, t.cover.as_deref(), 40.0, &t.id);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.add(egui::Label::new(RichText::new(&t.title).strong()).truncate());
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
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "{}{}",
                                t.artist(),
                                t.genre.as_ref().map(|g| format!(" · {g}")).unwrap_or_default()
                            ))
                            .size(12.5)
                            .color(DIM),
                        )
                        .truncate(),
                    );
                });

                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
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
                    ui.horizontal(|ui| {
                        ui.label("Emoji:");
                        ui.text_edit_singleline(buf);
                        if ui.button("✓").clicked() {
                            save_emoji = Some((idx, buf.clone()));
                        }
                    });
                }
            }
            ui.add_space(4.0);
        }
    });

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
    subtle(
        ui,
        tr(
            "Tip: Uncheck «Global» on playlists from other users so their tracks don't appear in your Daily / Blitz / Survival runs.",
            "Совет: сними галочку «В общей базе» у чужих плейлистов — тогда их треки не попадут в твой Дейлик, Блиц и Выживание.",
        ),
    );
    ui.add_space(8.0);

    let mut del = None;
    let mut dirty = false;
    for i in 0..app.lib.playlists.len() {
        let cnt = app.lib.playlist_indices(&app.lib.playlists[i]).len();
        let p = &mut app.lib.playlists[i];
        card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::Label::new(RichText::new(&p.name).size(15.5).strong()).truncate());
                pill(ui, p.source.label(), p.source.color());
                pill(ui, &tracks_word(cnt), DIM);
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("🗑").clicked() {
                        del = Some(i);
                    }
                    if ui
                        .checkbox(&mut p.in_global, tr("In global pool", "В общей базе"))
                        .changed()
                    {
                        dirty = true;
                    }
                    if !p.in_global {
                        pill(ui, tr("Guest only", "Только отдельно"), WARN);
                    }
                });
            });
        });
        ui.add_space(6.0);
    }
    if let Some(i) = del {
        app.lib.playlists.remove(i);
        dirty = true;
    }
    if dirty {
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
