//! Deezer public API (no auth): preview lookup, artist fans, user favourites,
//! public playlists/albums.

use serde_json::Value;

use crate::model::{Enrich, Source, Track};
use crate::util::{enc, get_json, similarity};

const API: &str = "https://api.deezer.com";

pub struct DzHit {
    pub preview: String,
    pub enrich: Enrich,
}

fn hit_from(v: &Value) -> Option<DzHit> {
    let preview = v["preview"].as_str().filter(|s| !s.is_empty())?.to_string();
    Some(DzHit {
        preview,
        enrich: Enrich {
            cover: v["album"]["cover_big"].as_str().or(v["album"]["cover_medium"].as_str()).map(String::from),
            album: v["album"]["title"].as_str().map(String::from),
            year: v["release_date"].as_str().and_then(|d| d.get(..4)).and_then(|y| y.parse().ok()),
            deezer_id: v["id"].as_u64(),
            duration_ms: v["duration"].as_u64().map(|d| d as u32 * 1000),
            genre: None,
        },
    })
}

pub fn track_by_id(id: u64) -> Option<DzHit> {
    get_json(&format!("{API}/track/{id}")).ok().as_ref().and_then(hit_from)
}

pub fn track_by_isrc(isrc: &str) -> Option<DzHit> {
    let v = get_json(&format!("{API}/track/isrc:{}", enc(isrc))).ok()?;
    if v.get("error").is_some() {
        return None;
    }
    hit_from(&v)
}

/// Best matching track for artist+title.
pub fn search(artist: &str, title: &str) -> Option<DzHit> {
    let q = format!("artist:\"{}\" track:\"{}\"", artist, crate::util::normalize(title));
    let mut v = get_json(&format!("{API}/search?q={}&limit=10", enc(&q))).ok()?;
    if v["data"].as_array().map(|a| a.is_empty()).unwrap_or(true) {
        v = get_json(&format!("{API}/search?q={}&limit=10", enc(&format!("{artist} {title}")))).ok()?;
    }
    let mut best: Option<(f32, &Value)> = None;
    for item in v["data"].as_array()? {
        let s = similarity(item["title"].as_str().unwrap_or(""), title) * 0.6
            + similarity(item["artist"]["name"].as_str().unwrap_or(""), artist) * 0.4;
        if best.map(|b| s > b.0).unwrap_or(true) {
            best = Some((s, item));
        }
    }
    let (score, item) = best?;
    if score < 0.55 {
        return None;
    }
    hit_from(item)
}

pub struct ArtistInfo {
    pub fans: u64,
    pub picture: Option<String>,
    pub name: String,
}

pub fn artist_info(name: &str) -> Option<ArtistInfo> {
    let v = get_json(&format!("{API}/search/artist?q={}&limit=5", enc(name))).ok()?;
    let arr = v["data"].as_array()?;
    let item = arr
        .iter()
        .find(|a| crate::util::normalize(a["name"].as_str().unwrap_or("")) == crate::util::normalize(name))
        .or(arr.first())?;
    Some(ArtistInfo {
        fans: item["nb_fan"].as_u64().unwrap_or(0),
        picture: item["picture_big"].as_str().or(item["picture_medium"].as_str()).map(String::from),
        name: item["name"].as_str().unwrap_or(name).to_string(),
    })
}

fn track_from(v: &Value) -> Option<Track> {
    let id = v["id"].as_u64()?;
    let title = v["title"].as_str()?.to_string();
    let artist = v["artist"]["name"].as_str().unwrap_or("?").to_string();
    Some(Track {
        id: format!("deezer:{id}"),
        title,
        artists: vec![artist],
        album: v["album"]["title"].as_str().map(String::from),
        cover: v["album"]["cover_big"].as_str().or(v["album"]["cover_medium"].as_str()).map(String::from),
        duration_ms: v["duration"].as_u64().map(|d| d as u32 * 1000),
        source: Source::Deezer,
        deezer_id: Some(id),
        isrc: v["isrc"].as_str().map(String::from),
        preview_url: v["preview"].as_str().filter(|s| !s.is_empty()).map(String::from),
        ..Default::default()
    })
}

/// Follows Deezer pagination ("next").
fn paged(mut url: String, status: &dyn Fn(String), limit: usize) -> Result<Vec<Value>, String> {
    let mut out = vec![];
    loop {
        let v = get_json(&url)?;
        if let Some(e) = v.get("error") {
            return Err(format!("Deezer: {}", e["message"].as_str().unwrap_or("error")));
        }
        if let Some(a) = v["data"].as_array() {
            out.extend(a.iter().cloned());
        }
        status(format!("Deezer: {}", out.len()));
        match v["next"].as_str() {
            Some(n) if out.len() < limit => url = n.to_string(),
            _ => break,
        }
    }
    Ok(out)
}

pub fn user_favourites(user: &str, status: &dyn Fn(String)) -> Result<Vec<Track>, String> {
    let items = paged(format!("{API}/user/{}/tracks?limit=100", enc(user)), status, 5000)?;
    Ok(items.iter().filter_map(track_from).collect())
}

pub fn user_playlists(user: &str, status: &dyn Fn(String)) -> Result<Vec<(String, Vec<Track>)>, String> {
    let lists = paged(format!("{API}/user/{}/playlists?limit=100", enc(user)), status, 500)?;
    let mut out = vec![];
    for l in lists {
        let (Some(id), Some(name)) = (l["id"].as_u64(), l["title"].as_str()) else { continue };
        if l["is_loved_track"].as_bool() == Some(true) {
            continue;
        }
        if let Ok((_, tracks)) = playlist(&id.to_string(), status) {
            out.push((name.to_string(), tracks));
        }
    }
    Ok(out)
}

pub fn chart_tracks(status: &dyn Fn(String)) -> Result<(String, Vec<Track>), String> {
    status("Deezer Chart…".into());
    let v = get_json(&format!("{API}/chart/0/tracks?limit=100"))?;
    let tracks: Vec<Track> = v["data"]
        .as_array()
        .map(|a| a.iter().filter_map(track_from).collect())
        .unwrap_or_default();
    if tracks.is_empty() {
        return Err("Deezer chart returned 0 tracks".into());
    }
    Ok(("Deezer Top Chart".into(), tracks))
}

pub fn playlist(id: &str, status: &dyn Fn(String)) -> Result<(String, Vec<Track>), String> {
    let meta = get_json(&format!("{API}/playlist/{id}"))?;
    if let Some(e) = meta.get("error") {
        return Err(format!("Deezer: {}", e["message"].as_str().unwrap_or("error")));
    }
    let name = meta["title"].as_str().unwrap_or("Deezer playlist").to_string();
    let items = paged(format!("{API}/playlist/{id}/tracks?limit=100"), status, 5000)?;
    Ok((name, items.iter().filter_map(track_from).collect()))
}

pub fn album(id: &str) -> Result<(String, Vec<Track>), String> {
    let meta = get_json(&format!("{API}/album/{id}"))?;
    let name = meta["title"].as_str().unwrap_or("Deezer album").to_string();
    let cover = meta["cover_big"].as_str().map(String::from);
    let year = meta["release_date"].as_str().and_then(|d| d.get(..4)).and_then(|y| y.parse().ok());
    let genre = meta["genres"]["data"][0]["name"].as_str().map(String::from);
    let tracks = meta["tracks"]["data"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|t| {
                    let mut tr = track_from(t)?;
                    tr.album = Some(name.clone());
                    tr.cover = tr.cover.or(cover.clone());
                    tr.year = year;
                    tr.genre = genre.clone();
                    Some(tr)
                })
                .collect()
        })
        .unwrap_or_default();
    Ok((name, tracks))
}

pub fn artist_top(id: &str) -> Result<(String, Vec<Track>), String> {
    let meta = get_json(&format!("{API}/artist/{id}"))?;
    let name = meta["name"].as_str().unwrap_or("Deezer artist").to_string();
    let v = get_json(&format!("{API}/artist/{id}/top?limit=50"))?;
    let tracks: Vec<Track> = v["data"].as_array().map(|a| a.iter().filter_map(track_from).collect()).unwrap_or_default();
    Ok((name, tracks))
}

/// Imports from any deezer.com link or a bare user id.
pub fn import_link(link: &str, status: &dyn Fn(String)) -> Result<Vec<(String, Vec<Track>)>, String> {
    let mut link = link.trim().to_string();
    if link.contains("deezer.page.link") || link.contains("link.deezer.com") {
        if let Ok(r) = crate::util::agent().get(&link).call() {
            link = r.get_url().to_string();
        }
    }
    let seg = |kind: &str| -> Option<String> {
        let i = link.find(&format!("/{kind}/"))?;
        let rest = &link[i + kind.len() + 2..];
        Some(rest.chars().take_while(|c| c.is_ascii_digit()).collect())
    };
    if let Some(id) = seg("playlist") {
        return Ok(vec![playlist(&id, status)?]);
    }
    if let Some(id) = seg("album") {
        return Ok(vec![album(&id)?]);
    }
    if let Some(id) = seg("artist") {
        return Ok(vec![artist_top(&id)?]);
    }
    let user = seg("profile").or(seg("user")).unwrap_or_else(|| link.clone());
    if !user.chars().all(|c| c.is_ascii_digit()) || user.is_empty() {
        return Err("Unrecognised Deezer link / user id".into());
    }
    let mut out = vec![(format!("Deezer ❤ {user}"), user_favourites(&user, status)?)];
    out.extend(user_playlists(&user, status)?);
    Ok(out)
}
