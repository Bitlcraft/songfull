//! Persistence (JSON files in the user data dir), settings and player profile.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::i18n::Lang;

pub fn data_dir() -> PathBuf {
    let dir = directories::ProjectDirs::from("com", "Bitlcraft", "Songfull")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("songfull_data"));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn cache_dir(sub: &str) -> PathBuf {
    let d = data_dir().join("cache").join(sub);
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn load<T: DeserializeOwned + Default>(name: &str) -> T {
    let p = data_dir().join(name);
    std::fs::read_to_string(&p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save<T: Serialize>(name: &str, v: &T) {
    let p = data_dir().join(name);
    let tmp = p.with_extension("tmp");
    if let Ok(s) = serde_json::to_string(v) {
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(&tmp, &p);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum StartPos {
    /// From the very beginning (true intro for full tracks).
    #[default]
    Intro,
    /// A random fragment from the middle of the track.
    Random,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    pub nickname: String,
    pub volume: f32,
    pub hard: bool,
    pub autoplay: bool,
    pub start: StartPos,
    pub spotify_client_id: String,
    pub spotify_refresh: String,
    pub yandex_token: String,
    pub deezer_user: String,
    pub duel_port: u16,
    pub duel_addr: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::Ru,
            nickname: String::new(),
            volume: 0.8,
            hard: false,
            autoplay: true,
            start: StartPos::Intro,
            spotify_client_id: String::new(),
            spotify_refresh: String::new(),
            yandex_token: String::new(),
            deezer_user: String::new(),
            duel_port: 7878,
            duel_addr: "127.0.0.1:7878".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DailyResult {
    pub score: i32,
    /// Per track: Some(stage) if guessed at that stage, None if failed.
    pub rows: Vec<Option<u8>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub xp: u64,
    pub notes: u64,
    pub games: u32,
    pub rounds: u32,
    pub guessed: u32,
    pub daily: BTreeMap<String, DailyResult>,
    /// Track ids picked for a given day (so the daily doesn't change while you play).
    pub daily_tracks: BTreeMap<String, Vec<String>>,
    pub best: BTreeMap<String, i64>,
    pub elo: i32,
    pub duel_wins: u32,
    pub duel_losses: u32,
    pub top32: Vec<(String, String)>,
    pub busya_right: u32,
    pub busya_wrong: u32,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            xp: 0,
            notes: 0,
            games: 0,
            rounds: 0,
            guessed: 0,
            daily: BTreeMap::new(),
            daily_tracks: BTreeMap::new(),
            best: BTreeMap::new(),
            elo: 1000,
            duel_wins: 0,
            duel_losses: 0,
            top32: vec![],
            busya_right: 0,
            busya_wrong: 0,
        }
    }
}

impl Profile {
    /// (level, xp into level, xp needed for next level)
    pub fn level(&self) -> (u32, u64, u64) {
        let mut lvl = 1u32;
        let mut need = 100u64;
        let mut xp = self.xp;
        while xp >= need {
            xp -= need;
            lvl += 1;
            need = 100 + (lvl as u64 - 1) * 50;
        }
        (lvl, xp, need)
    }

    pub fn streak(&self, today: chrono::NaiveDate) -> u32 {
        let mut d = today;
        if !self.daily.contains_key(&d.to_string()) {
            d = d.pred_opt().unwrap();
        }
        let mut n = 0;
        while self.daily.contains_key(&d.to_string()) {
            n += 1;
            d = d.pred_opt().unwrap();
        }
        n
    }

    /// Records a finished game. Returns XP gained.
    pub fn record(&mut self, mode: &str, score: i64, guessed: u32, rounds: u32) -> u64 {
        self.games += 1;
        self.rounds += rounds;
        self.guessed += guessed;
        let xp = 10 + guessed as u64 * 15 + (score.max(0) as u64) / 20;
        self.xp += xp;
        self.notes += guessed as u64 * 2 + 1;
        let b = self.best.entry(mode.to_string()).or_insert(i64::MIN);
        if score > *b {
            *b = score;
        }
        xp
    }

    pub fn best_of(&self, mode: &str) -> Option<i64> {
        self.best.get(mode).copied().filter(|v| *v != i64::MIN)
    }
}
