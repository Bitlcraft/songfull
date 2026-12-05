//! Finds playable audio for a track: local file → disk cache → Yandex full
//! track → Spotify preview → Deezer preview (by ISRC / search) → iTunes preview.

use crate::audio::{decode_clip, AudioSrc, Clip};
use crate::model::{Enrich, Track};
use crate::providers::{deezer, itunes, soundcloud, yandex};
use crate::storage::cache_dir;
use crate::util::{get_bytes, hash_str};

pub struct Resolved {
    pub src: AudioSrc,
    pub enrich: Option<Enrich>,
    /// True when it's the full song (so "intro" really is the intro).
    pub full: bool,
}

fn cache_path(t: &Track) -> std::path::PathBuf {
    cache_dir("audio").join(format!("{:016x}.bin", hash_str(&t.id)))
}

pub fn resolve(t: &Track, yandex_token: &str) -> Result<Resolved, String> {
    if let Some(p) = &t.local_path {
        if p.exists() {
            return Ok(Resolved { src: AudioSrc::File(p.clone()), enrich: None, full: true });
        }
    }
    let cp = cache_path(t);
    if let Ok(b) = std::fs::read(&cp) {
        if b.len() > 10_000 {
            // A 30s 128kbps preview is ~480 KB; full MP3s are > 900 KB.
            let is_full = (t.yandex_id.is_some() || t.soundcloud_id.is_some()) && b.len() > 900_000;
            return Ok(Resolved { src: AudioSrc::Bytes(b), enrich: None, full: is_full });
        }
    }
    let store = |b: Vec<u8>| -> Vec<u8> {
        let _ = std::fs::write(&cp, &b);
        b
    };
    let mut errors = vec![];
    if let (Some(yid), false) = (&t.yandex_id, yandex_token.is_empty()) {
        match yandex::download(yid, yandex_token) {
            Ok(b) if b.len() > 10_000 => return Ok(Resolved { src: AudioSrc::Bytes(store(b)), enrich: None, full: true }),
            Ok(_) => errors.push("yandex: empty".to_string()),
            Err(e) => errors.push(e),
        }
    }
    if let Some(sc_id) = t.soundcloud_id {
        match soundcloud::download(sc_id, t.soundcloud_stream.as_deref()) {
            Ok(b) if b.len() > 10_000 => return Ok(Resolved { src: AudioSrc::Bytes(store(b)), enrich: None, full: true }),
            Ok(_) => errors.push("soundcloud: empty".into()),
            Err(e) => errors.push(e),
        }
    }
    if let Some(u) = &t.preview_url {
        if let Ok(b) = get_bytes(u) {
            if b.len() > 10_000 {
                return Ok(Resolved { src: AudioSrc::Bytes(store(b)), enrich: None, full: false });
            }
        }
    }
    let dz = t
        .deezer_id
        .and_then(deezer::track_by_id)
        .or_else(|| t.isrc.as_deref().and_then(deezer::track_by_isrc))
        .or_else(|| deezer::search(t.main_artist(), &t.title));
    if let Some(hit) = dz {
        match get_bytes(&hit.preview) {
            Ok(b) if b.len() > 10_000 => {
                return Ok(Resolved { src: AudioSrc::Bytes(store(b)), enrich: Some(hit.enrich), full: false })
            }
            Ok(_) => errors.push("deezer: empty".into()),
            Err(e) => errors.push(e),
        }
    }
    if let Some(hit) = itunes::search(t.main_artist(), &t.title) {
        if let Some(u) = &hit.preview {
            match get_bytes(u) {
                Ok(b) if b.len() > 10_000 => {
                    return Ok(Resolved { src: AudioSrc::Bytes(store(b)), enrich: Some(hit.enrich), full: false })
                }
                Ok(_) => {}
                Err(e) => errors.push(e),
            }
        }
    }
    errors.push("no audio source found".into());
    Err(errors.join("; "))
}

/// Resolve + decode. `start_frac`: None = intro, Some(f) = position fraction.
pub fn load_clip(t: &Track, yandex_token: &str, start_frac: Option<f32>, max_secs: f32) -> Result<(Clip, Option<Enrich>), String> {
    let r = resolve(t, yandex_token)?;
    let enrich = r.enrich;
    let known = if r.full { t.duration_ms } else { None };
    match decode_clip(r.src, start_frac, max_secs, known) {
        Ok(c) => Ok((c, enrich)),
        Err(e) => {
            // corrupted / expired cache → drop it and try once more from the network
            let cp = cache_path(t);
            if cp.exists() {
                let _ = std::fs::remove_file(&cp);
                let r = resolve(t, yandex_token)?;
                let c = decode_clip(r.src, start_frac, max_secs, None).or_else(|_| {
                    let r = resolve(t, yandex_token)?;
                    decode_clip(r.src, None, max_secs, None)
                })?;
                return Ok((c, r.enrich.or(enrich)));
            }
            if start_frac.is_some() {
                let r = resolve(t, yandex_token)?;
                return Ok((decode_clip(r.src, None, max_secs, None)?, enrich));
            }
            Err(e)
        }
    }
}

/// Fetch metadata (cover, year, genre) for a track without downloading audio.
pub fn enrich(t: &Track) -> Option<Enrich> {
    let mut e = Enrich::default();
    if t.cover.is_none() || t.year.is_none() || t.deezer_id.is_none() {
        let hit = t
            .isrc
            .as_deref()
            .and_then(deezer::track_by_isrc)
            .or_else(|| deezer::search(t.main_artist(), &t.title));
        if let Some(h) = hit {
            e = h.enrich;
        }
    }
    if t.genre.is_none() || (t.year.is_none() && e.year.is_none()) || (t.cover.is_none() && e.cover.is_none()) {
        if let Some(h) = itunes::search(t.main_artist(), &t.title) {
            e.genre = e.genre.or(h.enrich.genre);
            e.year = e.year.or(h.enrich.year);
            e.cover = e.cover.or(h.enrich.cover);
            e.album = e.album.or(h.enrich.album);
        }
    }
    if e.cover.is_none() && e.year.is_none() && e.genre.is_none() && e.deezer_id.is_none() {
        None
    } else {
        Some(e)
    }
}
