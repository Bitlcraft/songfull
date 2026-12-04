//! Local music folder scanner (tags via lofty).

use lofty::prelude::*;
use std::path::{Path, PathBuf};

use crate::model::{Source, Track};

const EXTS: &[&str] = &["mp3", "flac", "ogg", "wav", "m4a", "aac", "mp4", "aiff", "aif"];

fn walk(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 12 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out, depth + 1);
        } else if p
            .extension()
            .and_then(|x| x.to_str())
            .map(|x| EXTS.contains(&x.to_ascii_lowercase().as_str()))
            .unwrap_or(false)
        {
            out.push(p);
        }
    }
}

pub fn scan(dir: &Path, status: &dyn Fn(String)) -> Vec<Track> {
    let mut files = vec![];
    walk(dir, &mut files, 0);
    let total = files.len();
    let mut out = Vec::with_capacity(total);
    for (n, p) in files.into_iter().enumerate() {
        if n % 25 == 0 {
            status(format!("{}/{}", n, total));
        }
        if let Some(t) = read_track(&p) {
            out.push(t);
        }
    }
    out
}

pub fn read_track(p: &Path) -> Option<Track> {
    let stem = p.file_stem()?.to_string_lossy().to_string();
    let (mut title, mut artist) = match stem.split_once(" - ") {
        Some((a, t)) => (t.trim().to_string(), a.trim().to_string()),
        None => (stem.clone(), String::new()),
    };
    let (mut album, mut year, mut genre, mut cover, mut dur) = (None, None, None, None, None);
    if let Ok(tf) = lofty::read_from_path(p) {
        dur = Some(tf.properties().duration().as_millis() as u32);
        if let Some(tag) = tf.primary_tag().or(tf.first_tag()) {
            if let Some(t) = tag.title() {
                if !t.trim().is_empty() {
                    title = t.trim().to_string();
                }
            }
            if let Some(a) = tag.artist() {
                if !a.trim().is_empty() {
                    artist = a.trim().to_string();
                }
            }
            album = tag.album().map(|s| s.to_string()).filter(|s| !s.is_empty());
            year = tag.year().map(|y| y as u16).filter(|y| *y > 1900);
            genre = tag.genre().map(|s| s.to_string()).filter(|s| !s.is_empty());
            if !tag.pictures().is_empty() {
                cover = Some(format!("embedded:{}", p.display()));
            }
        }
    }
    if artist.is_empty() {
        artist = p
            .parent()
            .and_then(|d| d.file_name())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "?".into());
    }
    let artists = artist
        .split([';', '/'])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    Some(Track {
        id: format!("file:{}", p.display()),
        title,
        artists,
        album,
        year,
        genre,
        duration_ms: dur,
        cover,
        source: Source::Local,
        local_path: Some(p.to_path_buf()),
        ..Default::default()
    })
}

pub fn embedded_cover(p: &Path) -> Option<Vec<u8>> {
    let tf = lofty::read_from_path(p).ok()?;
    let tag = tf.primary_tag().or(tf.first_tag())?;
    tag.pictures().first().map(|pic| pic.data().to_vec())
}
