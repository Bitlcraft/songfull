//! Library data model: tracks and playlists coming from every source.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use crate::util::{normalize, track_key};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Source {
    #[default]
    Import,
    Local,
    Spotify,
    Yandex,
    Deezer,
    SoundCloud,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::Import => "TXT",
            Source::Local => "FILE",
            Source::Spotify => "SPOTIFY",
            Source::Yandex => "YANDEX",
            Source::Deezer => "DEEZER",
            Source::SoundCloud => "SOUNDCLOUD",
        }
    }
    pub fn color(self) -> egui::Color32 {
        match self {
            Source::Import => egui::Color32::from_rgb(140, 148, 173),
            Source::Local => egui::Color32::from_rgb(90, 170, 255),
            Source::Spotify => egui::Color32::from_rgb(30, 215, 96),
            Source::Yandex => egui::Color32::from_rgb(255, 204, 0),
            Source::Deezer => egui::Color32::from_rgb(162, 56, 255),
            Source::SoundCloud => egui::Color32::from_rgb(255, 85, 0),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Track {
    /// Stable id: "<source>:<id>" or "file:<path>".
    pub id: String,
    pub title: String,
    pub artists: Vec<String>,
    pub album: Option<String>,
    pub year: Option<u16>,
    pub genre: Option<String>,
    pub duration_ms: Option<u32>,
    /// http(s) URL, or "embedded:<path>" for local tags.
    pub cover: Option<String>,
    pub source: Source,
    pub isrc: Option<String>,
    pub local_path: Option<PathBuf>,
    pub preview_url: Option<String>,
    pub yandex_id: Option<String>,
    pub deezer_id: Option<u64>,
    pub soundcloud_id: Option<u64>,
    pub soundcloud_stream: Option<String>,
    /// User-written emoji riddle (overrides the automatic one).
    pub emoji: Option<String>,
    /// Audio could not be found anywhere — skipped by game modes.
    pub unplayable: bool,
}

impl Track {
    pub fn artist(&self) -> String {
        self.artists.join(", ")
    }
    pub fn main_artist(&self) -> &str {
        self.artists.first().map(|s| s.as_str()).unwrap_or("?")
    }
    pub fn display(&self) -> String {
        format!("{} — {}", self.artist(), self.title)
    }
    pub fn key(&self) -> String {
        track_key(self.main_artist(), &self.title)
    }
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub source: Source,
    pub track_ids: Vec<String>,
    /// Include this playlist's tracks in global modes (Daily, Blitz, Survival, Random).
    #[serde(default = "default_true")]
    pub in_global: bool,
}

impl Default for Playlist {
    fn default() -> Self {
        Self { id: String::new(), name: String::new(), source: Source::Import, track_ids: vec![], in_global: true }
    }
}

/// Metadata found online for a track (cover/year/genre).
#[derive(Clone, Debug, Default)]
pub struct Enrich {
    pub cover: Option<String>,
    pub year: Option<u16>,
    pub genre: Option<String>,
    pub album: Option<String>,
    pub deezer_id: Option<u64>,
    pub duration_ms: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Library {
    pub tracks: Vec<Track>,
    pub playlists: Vec<Playlist>,
    #[serde(skip)]
    pub search: Vec<String>,
    #[serde(skip)]
    pub by_id: HashMap<String, usize>,
    #[serde(skip)]
    pub by_key: HashMap<String, usize>,
    #[serde(skip)]
    pub dirty: bool,
}

pub struct MergeStats {
    pub added: usize,
    pub duplicates: usize,
}

impl Library {
    pub fn rebuild(&mut self) {
        self.search = self
            .tracks
            .iter()
            .map(|t| normalize(&format!("{} {} {}", t.artist(), t.title, t.album.clone().unwrap_or_default())))
            .collect();
        self.by_id = self.tracks.iter().enumerate().map(|(i, t)| (t.id.clone(), i)).collect();
        self.by_key = self.tracks.iter().enumerate().map(|(i, t)| (t.key(), i)).collect();
    }

    /// Adds tracks, skipping duplicates (same artist+title). Duplicates get
    /// missing metadata filled from the new copy. Returns ids in input order.
    pub fn merge(&mut self, tracks: Vec<Track>) -> (Vec<String>, MergeStats) {
        let mut ids = Vec::with_capacity(tracks.len());
        let mut stats = MergeStats { added: 0, duplicates: 0 };
        for t in tracks {
            if t.title.trim().is_empty() {
                continue;
            }
            let key = t.key();
            if let Some(&i) = self.by_id.get(&t.id).or_else(|| self.by_key.get(&key)) {
                let e = &mut self.tracks[i];
                macro_rules! fill {
                    ($f:ident) => {
                        if e.$f.is_none() && t.$f.is_some() {
                            e.$f = t.$f.clone();
                        }
                    };
                }
                fill!(album);
                fill!(year);
                fill!(genre);
                fill!(cover);
                fill!(isrc);
                fill!(local_path);
                fill!(preview_url);
                fill!(yandex_id);
                fill!(deezer_id);
                fill!(soundcloud_id);
                fill!(soundcloud_stream);
                fill!(duration_ms);
                if t.local_path.is_some() || t.yandex_id.is_some() || t.soundcloud_id.is_some() {
                    e.unplayable = false;
                }
                ids.push(e.id.clone());
                stats.duplicates += 1;
            } else {
                let i = self.tracks.len();
                self.by_id.insert(t.id.clone(), i);
                self.by_key.insert(key, i);
                ids.push(t.id.clone());
                self.tracks.push(t);
                stats.added += 1;
            }
        }
        self.rebuild();
        self.dirty = true;
        (ids, stats)
    }

    pub fn add_playlist(&mut self, name: String, source: Source, ids: Vec<String>) {
        // Avoid overwriting another user's playlist that happens to share the same name
        let base_id = format!("{:?}:{}", source, crate::util::hash_str(&name));
        if let Some(p) = self.playlists.iter_mut().find(|p| p.id == base_id) {
            if p.track_ids == ids {
                return;
            }
            // If mostly the same playlist (re-sync), update in place; otherwise give unique id
            let overlap = ids.iter().filter(|id| p.track_ids.contains(id)).count();
            if overlap * 2 >= ids.len().min(p.track_ids.len()).max(1) {
                p.track_ids = ids;
                self.dirty = true;
                return;
            }
        }
        let mut id = base_id;
        let mut final_name = name;
        let mut n = 2;
        while self.playlists.iter().any(|p| p.id == id) {
            final_name = format!("{} ({n})", final_name.trim_end_matches(&format!(" ({})", n - 1)));
            id = format!("{:?}:{}", source, crate::util::hash_str(&final_name));
            n += 1;
        }
        self.playlists.push(Playlist { id, name: final_name, source, track_ids: ids, in_global: true });
        self.dirty = true;
    }

    pub fn reset_unplayable(&mut self) -> usize {
        let mut n = 0;
        for t in &mut self.tracks {
            if t.unplayable {
                t.unplayable = false;
                n += 1;
            }
        }
        if n > 0 {
            self.dirty = true;
        }
        n
    }

    pub fn remove_track(&mut self, idx: usize) {
        let id = self.tracks[idx].id.clone();
        self.tracks.remove(idx);
        for p in &mut self.playlists {
            p.track_ids.retain(|t| *t != id);
        }
        self.rebuild();
        self.dirty = true;
    }

    pub fn apply_enrich(&mut self, idx: usize, e: &Enrich) {
        if let Some(t) = self.tracks.get_mut(idx) {
            if t.cover.is_none() {
                t.cover = e.cover.clone();
            }
            if t.year.is_none() {
                t.year = e.year;
            }
            if t.genre.is_none() {
                t.genre = e.genre.clone();
            }
            if t.album.is_none() {
                t.album = e.album.clone();
            }
            if t.deezer_id.is_none() {
                t.deezer_id = e.deezer_id;
            }
            if t.duration_ms.is_none() {
                t.duration_ms = e.duration_ms;
            }
            self.dirty = true;
        }
    }

    pub fn playable(&self) -> Vec<usize> {
        let excluded_only: std::collections::HashSet<&str> = {
            let mut ex = std::collections::HashSet::new();
            let mut inc = std::collections::HashSet::new();
            for p in &self.playlists {
                for id in &p.track_ids {
                    if p.in_global {
                        inc.insert(id.as_str());
                    } else {
                        ex.insert(id.as_str());
                    }
                }
            }
            ex.into_iter().filter(|id| !inc.contains(id)).collect()
        };
        (0..self.tracks.len())
            .filter(|&i| !self.tracks[i].unplayable && !excluded_only.contains(self.tracks[i].id.as_str()))
            .collect()
    }

    pub fn all_playable(&self) -> Vec<usize> {
        (0..self.tracks.len()).filter(|&i| !self.tracks[i].unplayable).collect()
    }

    pub fn playlist_indices(&self, p: &Playlist) -> Vec<usize> {
        p.track_ids
            .iter()
            .filter_map(|id| self.by_id.get(id).copied())
            .filter(|&i| !self.tracks[i].unplayable)
            .collect()
    }

    /// Artists with their playable track indices, sorted by track count.
    pub fn artists(&self) -> Vec<(String, Vec<usize>)> {
        let mut map: BTreeMap<String, (String, Vec<usize>)> = BTreeMap::new();
        for (i, t) in self.tracks.iter().enumerate() {
            if t.unplayable {
                continue;
            }
            for a in &t.artists {
                let e = map.entry(normalize(a)).or_insert_with(|| (a.clone(), vec![]));
                e.1.push(i);
            }
        }
        let mut v: Vec<(String, Vec<usize>)> = map.into_values().collect();
        v.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
        v
    }

    pub fn genres(&self) -> Vec<(String, usize)> {
        let mut map: BTreeMap<String, usize> = BTreeMap::new();
        for t in &self.tracks {
            if let Some(g) = &t.genre {
                if !t.unplayable && !g.is_empty() {
                    *map.entry(g.clone()).or_default() += 1;
                }
            }
        }
        let mut v: Vec<_> = map.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v
    }

    /// Fingerprint used to seed the daily pick.
    pub fn fingerprint(&self) -> u64 {
        let mut ids: Vec<&str> = self.tracks.iter().map(|t| t.id.as_str()).collect();
        ids.sort();
        crate::util::hash_str(&ids.join("\n"))
    }
}
