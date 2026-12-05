//! SoundCloud public API v2 (zero auth!):
//! - Auto-discovers `client_id` from soundcloud.com JS bundles (cached on disk)
//! - Imports playlists/sets, user tracks, user likes, single tracks, and on.soundcloud.com links
//! - Downloads progressive MP3 streams for full tracks (real intros!)

use serde_json::Value;
use std::sync::Mutex;

use crate::model::{Source, Track};
use crate::storage::cache_dir;
use crate::util::{agent, enc, err_str, get_bytes};

const API: &str = "https://api-v2.soundcloud.com";

static CLIENT_ID: Mutex<Option<String>> = Mutex::new(None);

fn cid_cache_path() -> std::path::PathBuf {
    cache_dir("meta").join("sc_cid.txt")
}

fn fetch_fresh_client_id() -> Result<String, String> {
    let html = agent()
        .get("https://soundcloud.com")
        .call()
        .map_err(err_str)?
        .into_string()
        .map_err(|e| e.to_string())?;

    // Extract https://a-v2.sndcdn.com/assets/...js URLs
    let mut urls = vec![];
    let needle = "https://a-v2.sndcdn.com/assets/";
    let mut pos = 0;
    while let Some(i) = html[pos..].find(needle) {
        let start = pos + i;
        if let Some(end) = html[start..].find('"') {
            let u = &html[start..start + end];
            if u.ends_with(".js") {
                urls.push(u.to_string());
            }
            pos = start + end;
        } else {
            break;
        }
    }

    for u in urls.into_iter().rev().take(7) {
        let Ok(resp) = agent().get(&u).call() else { continue };
        let Ok(js) = resp.into_string() else { continue };
        if let Some(i) = js.find("client_id:\"") {
            let rest = &js[i + 11..];
            if let Some(end) = rest.find('"') {
                let cid = &rest[..end];
                if cid.len() == 32 && cid.chars().all(|c| c.is_ascii_alphanumeric()) {
                    let _ = std::fs::write(cid_cache_path(), cid);
                    return Ok(cid.to_string());
                }
            }
        }
    }
    Err("SoundCloud: could not discover client_id".into())
}

pub fn client_id(force_refresh: bool) -> Result<String, String> {
    if !force_refresh {
        if let Ok(g) = CLIENT_ID.lock() {
            if let Some(c) = g.clone() {
                return Ok(c);
            }
        }
        if let Ok(cached) = std::fs::read_to_string(cid_cache_path()) {
            let c = cached.trim().to_string();
            if c.len() == 32 {
                if let Ok(mut g) = CLIENT_ID.lock() {
                    *g = Some(c.clone());
                }
                return Ok(c);
            }
        }
    }
    let fresh = fetch_fresh_client_id()?;
    if let Ok(mut g) = CLIENT_ID.lock() {
        *g = Some(fresh.clone());
    }
    Ok(fresh)
}

fn api_get(url: &str) -> Result<Value, String> {
    let sep = if url.contains('?') { '&' } else { '?' };
    for attempt in 0..2 {
        let cid = client_id(attempt == 1)?;
        let full = format!("{url}{sep}client_id={cid}");
        match agent().get(&full).call() {
            Ok(resp) => return resp.into_json().map_err(|e| e.to_string()),
            Err(ureq::Error::Status(401 | 403, _)) if attempt == 0 => continue,
            Err(e) => return Err(err_str(e)),
        }
    }
    Err("SoundCloud auth failed".into())
}

/// Find the best MPEG audio transcoding: prefer progressive MP3, fall back to HLS MP3.
fn best_stream_url(t: &Value) -> Option<(String, bool)> {
    let trans = t["media"]["transcodings"].as_array()?;
    // 1. Progressive MP3
    if let Some(u) = trans
        .iter()
        .find(|x| {
            x["format"]["protocol"].as_str() == Some("progressive")
                && x["format"]["mime_type"].as_str().unwrap_or("").contains("mpeg")
        })
        .and_then(|x| x["url"].as_str())
    {
        return Some((u.to_string(), false));
    }
    // 2. Any progressive
    if let Some(u) = trans
        .iter()
        .find(|x| x["format"]["protocol"].as_str() == Some("progressive"))
        .and_then(|x| x["url"].as_str())
    {
        return Some((u.to_string(), false));
    }
    // 3. HLS MP3 (audio/mpeg or audio/mpegurl — NOT mp4a/AAC fragments)
    if let Some(u) = trans
        .iter()
        .find(|x| {
            x["format"]["protocol"].as_str() == Some("hls")
                && x["format"]["mime_type"].as_str().unwrap_or("").contains("mpeg")
        })
        .and_then(|x| x["url"].as_str())
    {
        return Some((u.to_string(), true));
    }
    None
}

fn track_from(t: &Value) -> Option<Track> {
    let id = t["id"].as_u64()?;
    let raw_title = t["title"].as_str()?.trim();
    if raw_title.is_empty() {
        return None;
    }
    let uploader = t["user"]["username"].as_str().unwrap_or("?").trim().to_string();
    // Many SoundCloud uploads are titled "Artist - Song Name"
    let (artists, title) = if let Some((a, s)) = raw_title.split_once(" - ") {
        let a = a.trim();
        let s = s.trim();
        if !a.is_empty() && !s.is_empty() {
            (vec![a.to_string()], s.to_string())
        } else {
            (vec![uploader], raw_title.to_string())
        }
    } else {
        (vec![uploader], raw_title.to_string())
    };
    let cover = t["artwork_url"]
        .as_str()
        .or_else(|| t["user"]["avatar_url"].as_str())
        .map(|u| u.replace("-large", "-t500x500"));
    let year = t["release_date"]
        .as_str()
        .or_else(|| t["created_at"].as_str())
        .and_then(|d| d.get(..4))
        .and_then(|y| y.parse().ok());
    let genre = t["genre"].as_str().filter(|s| !s.trim().is_empty()).map(String::from);

    Some(Track {
        id: format!("sc:{id}"),
        title,
        artists,
        year,
        genre,
        duration_ms: t["duration"].as_u64().map(|d| d as u32),
        cover,
        source: Source::SoundCloud,
        soundcloud_id: Some(id),
        soundcloud_stream: best_stream_url(t).map(|(u, hls)| if hls { format!("hls:{u}") } else { u }),
        ..Default::default()
    })
}

fn fetch_tracks_by_ids(ids: &[u64], status: &dyn Fn(String)) -> Result<Vec<Track>, String> {
    let mut out = vec![];
    for chunk in ids.chunks(50) {
        let list: String = chunk.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(",");
        let v = api_get(&format!("{API}/tracks?ids={list}"))?;
        if let Some(a) = v.as_array() {
            out.extend(a.iter().filter_map(track_from));
        }
        status(format!("SoundCloud: {}/{}", out.len(), ids.len()));
    }
    Ok(out)
}

fn user_likes(uid: u64, status: &dyn Fn(String)) -> Result<Vec<Track>, String> {
    let mut url = format!("{API}/users/{uid}/track_likes?limit=200");
    let mut out = vec![];
    for _ in 0..10 {
        let v = api_get(&url)?;
        for item in v["collection"].as_array().cloned().unwrap_or_default() {
            out.extend(track_from(&item["track"]));
        }
        status(format!("SoundCloud ❤: {}", out.len()));
        match v["next_href"].as_str() {
            Some(next) if out.len() < 1500 => url = next.to_string(),
            _ => break,
        }
    }
    Ok(out)
}

fn user_tracks(uid: u64, status: &dyn Fn(String)) -> Result<Vec<Track>, String> {
    let v = api_get(&format!("{API}/users/{uid}/tracks?limit=100"))?;
    let out: Vec<Track> = v["collection"]
        .as_array()
        .map(|a| a.iter().filter_map(track_from).collect())
        .unwrap_or_default();
    status(format!("SoundCloud tracks: {}", out.len()));
    Ok(out)
}

/// Imports any SoundCloud URL: playlist/set, user profile (likes + uploads), single track, or on.soundcloud.com short link.
pub fn import_link(link: &str, status: &dyn Fn(String)) -> Result<Vec<(String, Vec<Track>)>, String> {
    let mut link = link.trim().to_string();
    if !link.starts_with("http") {
        link = format!("https://soundcloud.com/{}", link.trim_start_matches('/'));
    }
    if link.contains("on.soundcloud.com") {
        status("SoundCloud: resolving short link…".into());
        if let Ok(r) = agent().get(&link).call() {
            link = r.get_url().to_string();
        }
    }
    // Strip trailing /likes to resolve the user object cleanly
    let wants_likes = link.trim_end_matches('/').ends_with("/likes");
    let resolve_url = if wants_likes {
        link.trim_end_matches('/').trim_end_matches("/likes").to_string()
    } else {
        link.clone()
    };

    status("SoundCloud: resolving…".into());
    let v = api_get(&format!("{API}/resolve?url={}", enc(&resolve_url)))?;
    let kind = v["kind"].as_str().unwrap_or("");

    match kind {
        "track" => {
            let t = track_from(&v).ok_or("SoundCloud: unreadable track")?;
            Ok(vec![(format!("SC: {}", t.main_artist()), vec![t])])
        }
        "playlist" => {
            let name = v["title"].as_str().unwrap_or("SoundCloud Playlist").to_string();
            let items = v["tracks"].as_array().cloned().unwrap_or_default();
            let mut full_tracks = vec![];
            let mut stub_ids = vec![];
            for item in &items {
                if item["title"].is_string() {
                    full_tracks.extend(track_from(item));
                } else if let Some(id) = item["id"].as_u64() {
                    stub_ids.push(id);
                }
            }
            if !stub_ids.is_empty() {
                full_tracks.extend(fetch_tracks_by_ids(&stub_ids, status)?);
            }
            Ok(vec![(name, full_tracks)])
        }
        "user" => {
            let uid = v["id"].as_u64().ok_or("SoundCloud: missing user id")?;
            let uname = v["username"].as_str().unwrap_or("SoundCloud User").to_string();
            let mut out = vec![];
            if let Ok(likes) = user_likes(uid, status) {
                if !likes.is_empty() {
                    out.push((format!("SC ❤ {uname}"), likes));
                }
            }
            if !wants_likes {
                if let Ok(trks) = user_tracks(uid, status) {
                    if !trks.is_empty() {
                        out.push((format!("SC: {uname}"), trks));
                    }
                }
            }
            if out.is_empty() {
                return Err("SoundCloud: user has no public likes or tracks".into());
            }
            Ok(out)
        }
        _ => Err(format!("SoundCloud: unsupported link type ({kind})")),
    }
}

/// Downloads a progressive MP3 or concatenates the first ~30s of HLS MP3 segments.
pub fn download(track_id: u64, stream_url: Option<&str>) -> Result<Vec<u8>, String> {
    let (trans_url, is_hls) = match stream_url {
        Some(u) if !u.is_empty() => {
            if let Some(rest) = u.strip_prefix("hls:") {
                (rest.to_string(), true)
            } else {
                (u.to_string(), u.contains("/hls"))
            }
        }
        _ => {
            let v = api_get(&format!("{API}/tracks/{track_id}"))?;
            best_stream_url(&v).ok_or("SoundCloud: no MP3 stream available")?
        }
    };
    let meta = api_get(&trans_url)?;
    let url = meta["url"].as_str().ok_or("SoundCloud: missing stream url")?;
    if !is_hls {
        let bytes = get_bytes(url)?;
        if bytes.starts_with(b"#EXTM3U") {
            return download_hls_m3u8(&String::from_utf8_lossy(&bytes));
        }
        return Ok(bytes);
    }
    let m3u8 = agent()
        .get(url)
        .call()
        .map_err(err_str)?
        .into_string()
        .map_err(|e| e.to_string())?;
    download_hls_m3u8(&m3u8)
}

fn download_hls_m3u8(m3u8: &str) -> Result<Vec<u8>, String> {
    let segs: Vec<&str> = m3u8
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#') && l.starts_with("http"))
        .take(6) // ~30 seconds of MP3 audio
        .collect();
    if segs.is_empty() {
        return Err("SoundCloud: empty HLS playlist".into());
    }
    let mut combined = Vec::with_capacity(512 * 1024);
    for seg in segs {
        if let Ok(b) = get_bytes(seg) {
            combined.extend_from_slice(&b);
        }
        if combined.len() > 1_200_000 {
            break;
        }
    }
    if combined.len() < 10_000 {
        return Err("SoundCloud: HLS segments empty".into());
    }
    Ok(combined)
}
