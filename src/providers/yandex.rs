//! Yandex Music (unofficial mobile API, OAuth token pasted by the user).

use serde_json::Value;

use crate::model::{Source, Track};
use crate::util::{agent, enc, err_str};

const API: &str = "https://api.music.yandex.net";
/// Public client id of the official Yandex Music app — used to obtain a token.
pub const TOKEN_URL: &str =
    "https://oauth.yandex.ru/authorize?response_type=token&client_id=23cabbbdc6cd418abb4b39c32c41195d";

fn get(path: &str, token: &str) -> Result<Value, String> {
    let mut req = agent()
        .get(&format!("{API}{path}"))
        .set("X-Yandex-Music-Client", "YandexMusicAndroid/24023621")
        .set("Accept-Language", "ru");
    if !token.is_empty() {
        req = req.set("Authorization", &format!("OAuth {token}"));
    }
    let v: Value = req.call().map_err(err_str)?.into_json().map_err(|e| e.to_string())?;
    if let Some(e) = v.get("error") {
        return Err(format!("Yandex: {}", e.to_string()));
    }
    Ok(v["result"].clone())
}

/// Accepts the raw token or the whole redirect URL containing `access_token=`.
pub fn clean_token(s: &str) -> String {
    let s = s.trim();
    if let Some(i) = s.find("access_token=") {
        return s[i + 13..].split('&').next().unwrap_or("").to_string();
    }
    s.to_string()
}

pub fn uid(token: &str) -> Result<(u64, String), String> {
    let r = get("/account/status", token)?;
    let uid = r["account"]["uid"].as_u64().ok_or("Yandex: invalid token (no uid)")?;
    let login = r["account"]["login"].as_str().unwrap_or("").to_string();
    Ok((uid, login))
}

pub fn track_from(t: &Value) -> Option<Track> {
    let id = match &t["id"] {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return None,
    };
    if t["available"].as_bool() == Some(false) && t["title"].is_null() {
        return None;
    }
    let title = t["title"].as_str()?.to_string();
    let title = match t["version"].as_str() {
        Some(v) if !v.is_empty() => format!("{title} ({v})"),
        _ => title,
    };
    let artists: Vec<String> = t["artists"]
        .as_array()
        .map(|a| a.iter().filter_map(|x| x["name"].as_str().map(String::from)).collect())
        .unwrap_or_default();
    let album = &t["albums"][0];
    Some(Track {
        id: format!("yandex:{id}"),
        title,
        artists: if artists.is_empty() { vec!["?".into()] } else { artists },
        album: album["title"].as_str().map(String::from),
        year: album["year"].as_u64().map(|y| y as u16),
        genre: album["genre"].as_str().map(String::from),
        duration_ms: t["durationMs"].as_u64().map(|d| d as u32),
        cover: t["coverUri"]
            .as_str()
            .or(album["coverUri"].as_str())
            .map(|c| format!("https://{}", c.replace("%%", "400x400"))),
        source: Source::Yandex,
        yandex_id: Some(id),
        ..Default::default()
    })
}

/// Full track objects for ids (batched). Works with or without token for public tracks.
fn tracks_by_ids(ids: &[String], token: &str, status: &dyn Fn(String)) -> Result<Vec<Track>, String> {
    let mut out = vec![];
    for chunk in ids.chunks(200) {
        let mut req = agent()
            .post(&format!("{API}/tracks"))
            .set("X-Yandex-Music-Client", "YandexMusicAndroid/24023621");
        if !token.is_empty() {
            req = req.set("Authorization", &format!("OAuth {token}"));
        }
        let resp: Value = req
            .send_form(&[("track-ids", &chunk.join(",")), ("with-positions", "false")])
            .map_err(err_str)?
            .into_json()
            .map_err(|e| e.to_string())?;
        if let Some(a) = resp["result"].as_array() {
            out.extend(a.iter().filter_map(track_from));
        }
        status(format!("Yandex: {}/{}", out.len(), ids.len()));
    }
    Ok(out)
}

pub fn liked(token: &str, status: &dyn Fn(String)) -> Result<Vec<Track>, String> {
    let (uid, _) = uid(token)?;
    let r = get(&format!("/users/{uid}/likes/tracks"), token)?;
    let ids: Vec<String> = r["library"]["tracks"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|t| {
                    let id = match &t["id"] {
                        Value::String(s) => s.clone(),
                        Value::Number(n) => n.to_string(),
                        _ => return None,
                    };
                    Some(match t["albumId"].as_str().map(String::from).or(t["albumId"].as_u64().map(|x| x.to_string())) {
                        Some(a) => format!("{id}:{a}"),
                        None => id,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    status(format!("Yandex: {} liked", ids.len()));
    tracks_by_ids(&ids, token, status)
}

fn playlist_tracks(owner: &str, kind: &str, token: &str, status: &dyn Fn(String)) -> Result<(String, Vec<Track>), String> {
    let r = get(&format!("/users/{}/playlists/{}", enc(owner), kind), token)?;
    parse_playlist_result(&r, token, status)
}

fn parse_playlist_result(r: &Value, token: &str, status: &dyn Fn(String)) -> Result<(String, Vec<Track>), String> {
    let name = r["title"].as_str().unwrap_or("Yandex playlist").to_string();
    let items = r["tracks"].as_array().cloned().unwrap_or_default();
    let mut tracks: Vec<Track> = items.iter().filter_map(|i| track_from(&i["track"])).collect();
    if tracks.is_empty() && !items.is_empty() {
        let ids: Vec<String> = items
            .iter()
            .filter_map(|i| i["id"].as_u64().map(|x| x.to_string()).or(i["id"].as_str().map(String::from)))
            .collect();
        tracks = tracks_by_ids(&ids, token, status)?;
    }
    status(format!("Yandex: «{name}» {}", tracks.len()));
    Ok((name, tracks))
}

pub fn playlists(token: &str, status: &dyn Fn(String)) -> Result<Vec<(String, Vec<Track>)>, String> {
    let (uid, _) = uid(token)?;
    let mut out = vec![];
    // User's own playlists
    if let Ok(list) = get(&format!("/users/{uid}/playlists/list"), token) {
        for p in list.as_array().cloned().unwrap_or_default() {
            let Some(kind) = p["kind"].as_u64() else { continue };
            if let Ok(pl) = playlist_tracks(&uid.to_string(), &kind.to_string(), token, status) {
                out.push(pl);
            }
        }
    }
    // Liked playlists from other users
    if let Ok(liked_pls) = get(&format!("/users/{uid}/likes/playlists"), token) {
        for item in liked_pls.as_array().cloned().unwrap_or_default() {
            let p = &item["playlist"];
            let owner = p["owner"]["uid"].as_u64().map(|x| x.to_string()).or(p["uid"].as_u64().map(|x| x.to_string()));
            let kind = p["kind"].as_u64().map(|x| x.to_string());
            if let (Some(o), Some(k)) = (owner, kind) {
                if let Ok(pl) = playlist_tracks(&o, &k, token, status) {
                    out.push(pl);
                }
            }
        }
    }
    Ok(out)
}

/// music.yandex.ru links: users/<u>/playlists/<k>, playlists/<uuid>, album/<id>, artist/<id>, album/<a>/track/<t>.
pub fn import_link(link: &str, token: &str, status: &dyn Fn(String)) -> Result<Vec<(String, Vec<Track>)>, String> {
    let parts: Vec<&str> = link.split(['/', '?', '#']).filter(|s| !s.is_empty()).collect();
    let after = |key: &str| parts.iter().position(|p| *p == key).and_then(|i| parts.get(i + 1)).map(|s| s.to_string());
    if let (Some(user), Some(kind)) = (after("users"), after("playlists")) {
        return Ok(vec![playlist_tracks(&user, &kind, token, status)?]);
    }
    if let Some(uuid) = after("playlists") {
        let r = get(&format!("/playlist/{}", enc(&uuid)), token)?;
        return Ok(vec![parse_playlist_result(&r, token, status)?]);
    }
    if let Some(track) = after("track") {
        let ids = vec![track];
        let t = tracks_by_ids(&ids, token, status)?;
        return Ok(vec![("Yandex".into(), t)]);
    }
    if let Some(album) = after("album") {
        let r = get(&format!("/albums/{album}/with-tracks"), token)?;
        let name = r["title"].as_str().unwrap_or("Yandex album").to_string();
        let mut tracks = vec![];
        for vol in r["volumes"].as_array().cloned().unwrap_or_default() {
            for t in vol.as_array().cloned().unwrap_or_default() {
                tracks.extend(track_from(&t));
            }
        }
        return Ok(vec![(name, tracks)]);
    }
    if let Some(artist) = after("artist") {
        let meta = get(&format!("/artists/{artist}/brief-info"), token)?;
        let name = meta["artist"]["name"].as_str().unwrap_or("Yandex artist").to_string();
        let r = get(&format!("/artists/{artist}/tracks?page=0&page-size=100"), token)?;
        let tracks = r["tracks"].as_array().map(|a| a.iter().filter_map(track_from).collect()).unwrap_or_default();
        return Ok(vec![(name, tracks)]);
    }
    Err("Unrecognised Yandex Music link".into())
}

/// Downloads the full MP3 (real intro!) using the classic download-info flow.
pub fn download(track_id: &str, token: &str) -> Result<Vec<u8>, String> {
    let id = track_id.split(':').next().unwrap_or(track_id);
    let infos = get(&format!("/tracks/{id}/download-info"), token)?;
    let arr = infos.as_array().ok_or("no download info")?;
    let pick = arr
        .iter()
        .filter(|i| i["codec"].as_str() == Some("mp3"))
        .min_by_key(|i| i["bitrateInKbps"].as_u64().unwrap_or(999))
        .or(arr.first())
        .ok_or("no download info")?;
    let url = pick["downloadInfoUrl"].as_str().ok_or("no downloadInfoUrl")?;
    let xml = agent()
        .get(url)
        .set("Authorization", &format!("OAuth {token}"))
        .call()
        .map_err(err_str)?
        .into_string()
        .map_err(|e| e.to_string())?;
    let tag = |name: &str| -> Option<String> {
        let a = xml.find(&format!("<{name}>"))? + name.len() + 2;
        let b = xml[a..].find(&format!("</{name}>"))? + a;
        Some(xml[a..b].to_string())
    };
    let (host, path, ts, s) = (
        tag("host").ok_or("bad xml")?,
        tag("path").ok_or("bad xml")?,
        tag("ts").ok_or("bad xml")?,
        tag("s").ok_or("bad xml")?,
    );
    let sign = format!("{:x}", md5::compute(format!("XGRlBW9FXlekgbPrRHuSiA{}{}", &path[1..], s)));
    crate::util::get_bytes(&format!("https://{host}/get-mp3/{sign}/{ts}{path}"))
}
