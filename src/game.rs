//! Core "guess the track" engine shared by Daily / Playlist / Marathon /
//! Random / Blitz / Survival.

use poll_promise::Promise;
use rand::seq::SliceRandom;
use rand::Rng;
use std::collections::HashMap;
use std::time::Instant;

use crate::audio::Clip;
use crate::i18n::tr;
use crate::model::{Enrich, Library, Track};
use crate::util::normalize;

pub const STAGES: [f32; 6] = [1.0, 2.0, 4.0, 7.0, 11.0, 16.0];
pub const STAGES_HARD: [f32; 6] = [0.5, 1.0, 2.0, 3.0, 5.0, 8.0];
pub const POINTS: [i32; 6] = [100, 80, 60, 40, 25, 10];
pub const MAX_CLIP: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Format {
    Classic,
    Lite,
    Reverse,
    Emoji,
    Cover,
}

impl Format {
    pub const ALL: [Format; 5] = [Format::Classic, Format::Lite, Format::Reverse, Format::Emoji, Format::Cover];
    pub fn name(self) -> &'static str {
        match self {
            Format::Classic => tr("Classic", "Классика"),
            Format::Lite => tr("Lite", "Лайт"),
            Format::Reverse => tr("Reverse", "Реверс"),
            Format::Emoji => tr("Emoji", "Эмодзи"),
            Format::Cover => tr("Covers", "Картинки"),
        }
    }
    pub fn desc(self) -> &'static str {
        match self {
            Format::Classic => tr("Type the title, pick from search", "Ввод названия через поиск"),
            Format::Lite => tr("Choose 1 of 4 answers", "Выбор из 4 вариантов"),
            Format::Reverse => tr("The fragment plays backwards", "Фрагмент играет задом наперёд"),
            Format::Emoji => tr("Track encrypted in emoji, no sound", "Трек зашифрован эмодзи, без звука"),
            Format::Cover => tr("Listen and pick the album cover", "Слушай и выбери обложку"),
        }
    }
    pub fn eligible(self, t: &Track) -> bool {
        match self {
            Format::Emoji => true,
            Format::Cover => t.cover.is_some(),
            _ => true,
        }
    }
    pub fn has_options(self) -> bool {
        matches!(self, Format::Lite | Format::Cover)
    }
}

// ---------------------------------------------------------------- clip loading

pub struct ClipSlot {
    promise: Option<Promise<Result<(Clip, Option<Enrich>), String>>>,
    pub track: usize,
    pub clip: Option<Clip>,
    pub err: Option<String>,
}

/// Background clip loader keyed by arbitrary strings.
#[derive(Default)]
pub struct ClipLoader {
    slots: HashMap<String, ClipSlot>,
}

impl ClipLoader {
    pub fn request(&mut self, key: &str, idx: usize, t: &Track, token: &str, start: Option<f32>, secs: f32) {
        if self.slots.contains_key(key) {
            return;
        }
        let t = t.clone();
        let token = token.to_string();
        let p = Promise::spawn_thread("clip", move || {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                crate::resolver::load_clip(&t, &token, start, secs)
            })) {
                Ok(res) => res,
                Err(_) => {
                    crate::storage::log_error("clip", &format!("decoder panic on '{}'", t.display()));
                    Err("audio decoder panic (logged to crash.log)".into())
                }
            }
        });
        self.slots.insert(key.to_string(), ClipSlot { promise: Some(p), track: idx, clip: None, err: None });
    }

    /// Moves finished loads into slots, applies found metadata to the library.
    pub fn poll(&mut self, lib: &mut Library) {
        for slot in self.slots.values_mut() {
            let Some(p) = &slot.promise else { continue };
            if p.ready().is_none() {
                continue;
            }
            let p = slot.promise.take().unwrap();
            match p.block_and_take() {
                Ok((clip, enrich)) => {
                    if let Some(e) = enrich {
                        lib.apply_enrich(slot.track, &e);
                    }
                    slot.clip = Some(clip);
                }
                Err(e) => {
                    if e.contains("no audio source") && !e.contains("network") {
                        if let Some(t) = lib.tracks.get_mut(slot.track) {
                            t.unplayable = true;
                            lib.dirty = true;
                        }
                    }
                    slot.err = Some(e);
                }
            }
        }
    }

    pub fn get(&self, key: &str) -> Option<&ClipSlot> {
        self.slots.get(key)
    }

    pub fn loading(&self, key: &str) -> bool {
        self.slots.get(key).map(|s| s.promise.is_some()).unwrap_or(false)
    }

    pub fn clip(&self, key: &str) -> Option<&Clip> {
        self.slots.get(key).and_then(|s| s.clip.as_ref())
    }

    pub fn err(&self, key: &str) -> Option<&str> {
        self.slots.get(key).and_then(|s| s.err.as_deref())
    }
}

// ---------------------------------------------------------------- rounds

#[derive(Clone, Debug)]
pub enum Attempt {
    Skip,
    Wrong(String),
    Correct(String),
}

pub struct Round {
    pub track: usize,
    pub options: Vec<usize>,
    pub disabled: Vec<usize>,
    pub stage: usize,
    pub attempts: Vec<Attempt>,
    pub outcome: Option<bool>,
    pub points: i32,
    pub emoji: String,
    pub start_frac: Option<f32>,
    pub started: Instant,
    /// Optional 4-choice lifeline unlocked mid-round (awards half points).
    pub lifeline_options: Vec<usize>,
    pub used_lifeline: bool,
    pub artist_hint_hit: bool,
}

impl Round {
    pub fn clip_key(&self) -> String {
        format!("{}:{:?}", self.track, self.start_frac.map(|f| (f * 1000.0) as i32))
    }
}

/// Picks `n` distractors for `track` from `pool` (different songs; for covers, different art).
pub fn distractors(lib: &Library, track: usize, pool: &[usize], n: usize, need_cover: bool, rng: &mut impl Rng) -> Vec<usize> {
    let key = lib.tracks[track].key();
    let cover = lib.tracks[track].cover.clone();
    let ok = |i: &usize| {
        let t = &lib.tracks[*i];
        *i != track && t.key() != key && (!need_cover || (t.cover.is_some() && t.cover != cover))
    };
    let mut cands: Vec<usize> = pool.iter().copied().filter(|i| ok(i)).collect();
    if cands.len() < n {
        cands = (0..lib.tracks.len()).filter(|i| ok(i)).collect();
    }
    cands.shuffle(rng);
    let mut out: Vec<usize> = vec![];
    for c in cands {
        let k = lib.tracks[c].key();
        let c_cov = &lib.tracks[c].cover;
        if out.iter().all(|o| lib.tracks[*o].key() != k && (!need_cover || &lib.tracks[*o].cover != c_cov)) {
            out.push(c);
        }
        if out.len() == n {
            break;
        }
    }
    out
}

pub fn make_round(lib: &Library, track: usize, format: Format, pool: &[usize], random_start: bool, rng: &mut impl Rng) -> Round {
    let mut options = vec![];
    if format.has_options() {
        options = distractors(lib, track, pool, 3, format == Format::Cover, rng);
        options.push(track);
        options.shuffle(rng);
    }
    Round {
        track,
        options,
        disabled: vec![],
        stage: 0,
        attempts: vec![],
        outcome: None,
        points: 0,
        emoji: if format == Format::Emoji {
            crate::emoji::riddle_or_fallback(&lib.tracks[track])
        } else {
            String::new()
        },
        start_frac: if random_start { Some(rng.gen_range(0.15..0.75)) } else { None },
        started: Instant::now(),
        lifeline_options: vec![],
        used_lifeline: false,
        artist_hint_hit: false,
    }
}

/// Is a free-text answer correct? Supports typos (Levenshtein), Artist+Title or
/// Title+Artist order, and Cyrillic ↔ Latin transliteration.
pub fn text_matches(t: &Track, text: &str) -> bool {
    let n = normalize(text);
    if n.is_empty() {
        return false;
    }
    let title = normalize(&t.title);
    let artist_full = normalize(&t.artist());
    let artist_main = normalize(t.main_artist());
    let targets = [
        title.clone(),
        format!("{artist_full} {title}"),
        format!("{artist_main} {title}"),
        format!("{title} {artist_full}"),
        format!("{title} {artist_main}"),
    ];
    let n_tr = crate::util::translit_ru(&n);
    for tgt in &targets {
        if tgt.is_empty() {
            continue;
        }
        if n == *tgt || n_tr == crate::util::translit_ru(tgt) {
            return true;
        }
        if tgt.chars().count() >= 4 && crate::util::levenshtein_sim(&n, tgt) >= 0.82 {
            return true;
        }
        if tgt.chars().count() >= 4 && crate::util::levenshtein_sim(&n_tr, &crate::util::translit_ru(tgt)) >= 0.84 {
            return true;
        }
    }
    false
}

/// True if the user guessed the right artist (for helpful partial feedback).
pub fn artist_matches(t: &Track, text: &str) -> bool {
    let n = normalize(text);
    if n.chars().count() < 2 {
        return false;
    }
    t.artists.iter().any(|a| {
        let an = normalize(a);
        !an.is_empty() && (n == an || n.contains(&an) || crate::util::levenshtein_sim(&n, &an) >= 0.85)
    })
}

// ---------------------------------------------------------------- sessions

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Daily { date: String, archive: bool },
    Playlist,
    Marathon,
    Random,
    Blitz,
    Survival,
}

pub enum Guess {
    Track(usize),
    Text(String),
}

pub struct GuessSession {
    pub kind: Kind,
    pub title: String,
    pub mode_key: String,
    pub format: Format,
    pub stages: [f32; 6],
    pub rounds: Vec<Round>,
    pub cur: usize,
    pub score: i32,
    pub lives: Option<u8>,
    pub deadline: Option<Instant>,
    pub blitz_secs: u64,
    /// Distractor pool / endless queue source.
    pub pool: Vec<usize>,
    queue: Vec<usize>,
    /// Tracks offered by the search box.
    pub sugg: Vec<usize>,
    pub input: String,
    pub finished: bool,
    pub recorded: Option<u64>,
    pub loader: ClipLoader,
    pub random_start: bool,
    rng: rand::rngs::StdRng,
    pub last_flash: Option<(bool, String, Instant)>,
    pub restart: Option<RestartInfo>,
}

/// Enough info to start the same mode again.
#[derive(Clone)]
pub struct RestartInfo {
    pub kind: Kind,
    pub title: String,
    pub mode_key: String,
    pub format: Format,
    pub tracks_pool: Vec<usize>,
    pub count: usize,
    pub sugg: Vec<usize>,
}

impl GuessSession {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        lib: &Library,
        kind: Kind,
        title: String,
        mode_key: &str,
        format: Format,
        tracks: Vec<usize>,
        pool: Vec<usize>,
        sugg: Vec<usize>,
        hard: bool,
        random_start: bool,
    ) -> Self {
        let mut rng = crate::util::seeded_rng(rand::random());
        let endless = matches!(kind, Kind::Blitz | Kind::Survival);
        let mut s = Self {
            lives: if kind == Kind::Survival { Some(3) } else { None },
            blitz_secs: 60,
            deadline: None,
            kind,
            title,
            mode_key: mode_key.to_string(),
            format,
            stages: if hard { STAGES_HARD } else { STAGES },
            rounds: vec![],
            cur: 0,
            score: 0,
            pool,
            queue: vec![],
            sugg,
            input: String::new(),
            finished: false,
            recorded: None,
            loader: ClipLoader::default(),
            random_start,
            rng: crate::util::seeded_rng(0),
            last_flash: None,
            restart: None,
        };
        if endless {
            s.queue = tracks;
            s.queue.shuffle(&mut rng);
            s.rng = rng;
            s.push_endless(lib);
            s.push_endless(lib);
        } else {
            for t in tracks {
                let r = make_round(lib, t, format, &s.pool, random_start, &mut rng);
                s.rounds.push(r);
            }
            s.rng = rng;
        }
        if s.kind == Kind::Blitz {
            for r in &mut s.rounds {
                r.stage = 5;
            }
        }
        s
    }

    fn push_endless(&mut self, lib: &Library) {
        if self.queue.is_empty() {
            self.queue = self.pool.clone();
            self.queue.shuffle(&mut self.rng);
        }
        if let Some(t) = self.queue.pop() {
            let mut r = make_round(lib, t, self.format, &self.pool, self.random_start, &mut self.rng);
            if self.kind == Kind::Blitz {
                r.stage = 5;
            }
            self.rounds.push(r);
        }
    }

    pub fn round(&self) -> &Round {
        &self.rounds[self.cur]
    }

    pub fn is_endless(&self) -> bool {
        matches!(self.kind, Kind::Blitz | Kind::Survival)
    }

    pub fn needs_audio(&self, r: &Round) -> bool {
        self.format != Format::Emoji || r.stage >= 4
    }

    /// Keep clips loading for the current and next rounds; handle the blitz timer.
    pub fn tick(&mut self, lib: &mut Library, token: &str) {
        self.loader.poll(lib);
        if let Some(d) = self.deadline {
            if Instant::now() >= d && !self.finished {
                self.finished = true;
            }
        }
        if self.finished {
            return;
        }
        for i in self.cur..(self.cur + 3).min(self.rounds.len()) {
            let r = &self.rounds[i];
            let key = r.clip_key();
            let secs = if self.format == Format::Emoji { 4.0 } else { self.stages[5] };
            self.loader.request(&key, r.track, &lib.tracks[r.track], token, r.start_frac, secs.max(MAX_CLIP));
        }
        // auto-skip tracks whose audio can't be found (avoid looping if no replacement exists)
        let r = &self.rounds[self.cur];
        if r.outcome.is_none() && self.needs_audio(r) && r.attempts.is_empty() && self.loader.err(&r.clip_key()).is_some() {
            let t = r.track;
            if self.is_endless() || self.rounds.len() > 1 {
                if !self.replace_current(lib, t) {
                    // No replacement track left in pool — mark round failed cleanly
                    self.rounds[self.cur].outcome = Some(false);
                }
            }
        }
    }

    /// Swap a broken track for another one from the pool. Returns true if replaced.
    fn replace_current(&mut self, lib: &Library, broken: usize) -> bool {
        let used: Vec<usize> = self.rounds.iter().map(|r| r.track).collect();
        let cands: Vec<usize> = self
            .pool
            .iter()
            .copied()
            .filter(|i| *i != broken && !used.contains(i) && !lib.tracks[*i].unplayable && self.format.eligible(&lib.tracks[*i]))
            .collect();
        if let Some(&t) = cands.choose(&mut self.rng) {
            let mut r = make_round(lib, t, self.format, &self.pool, self.random_start, &mut self.rng);
            if self.kind == Kind::Blitz {
                r.stage = 5;
            }
            self.rounds[self.cur] = r;
            true
        } else {
            false
        }
    }

    /// Unlocks 4 multiple-choice options for the current round (half points).
    pub fn activate_lifeline(&mut self, lib: &Library) {
        let r = &self.rounds[self.cur];
        if r.outcome.is_some() || r.used_lifeline || self.format.has_options() {
            return;
        }
        let track = r.track;
        let mut opts = distractors(lib, track, &self.pool, 3, false, &mut self.rng);
        opts.push(track);
        opts.shuffle(&mut self.rng);
        let r = &mut self.rounds[self.cur];
        r.lifeline_options = opts;
        r.used_lifeline = true;
    }

    pub fn start_timer_if_needed(&mut self) {
        if self.kind == Kind::Blitz && self.deadline.is_none() {
            self.deadline = Some(Instant::now() + std::time::Duration::from_secs(self.blitz_secs));
        }
    }

    pub fn guess(&mut self, lib: &Library, g: Guess) {
        if self.finished || self.rounds[self.cur].outcome.is_some() {
            return;
        }
        self.start_timer_if_needed();
        let (track, stage) = (self.rounds[self.cur].track, self.rounds[self.cur].stage);
        let t = &lib.tracks[track];
        let (correct, label) = match &g {
            Guess::Track(i) => (*i == track || lib.tracks[*i].key() == t.key(), lib.tracks[*i].display()),
            Guess::Text(s) => (text_matches(t, s), s.clone()),
        };
        self.input.clear();
        let r = &mut self.rounds[self.cur];
        if correct {
            r.attempts.push(Attempt::Correct(label));
            r.outcome = Some(true);
            let base = if self.kind == Kind::Blitz {
                let el = r.started.elapsed().as_secs_f32();
                (100.0 - el * 5.0).max(30.0) as i32
            } else {
                POINTS[stage.min(5)]
            };
            r.points = if r.used_lifeline { (base / 2).max(10) } else { base };
            self.score += r.points;
        } else {
            if let Guess::Text(s) = &g {
                if artist_matches(t, s) {
                    r.artist_hint_hit = true;
                }
            }
            r.attempts.push(Attempt::Wrong(label));
            if let Guess::Track(i) = g {
                r.disabled.push(i);
            }
            self.advance_stage();
        }
        self.after_answer(lib);
    }

    pub fn skip(&mut self, lib: &Library) {
        if self.finished || self.rounds[self.cur].outcome.is_some() {
            return;
        }
        self.start_timer_if_needed();
        self.rounds[self.cur].attempts.push(Attempt::Skip);
        self.advance_stage();
        self.after_answer(lib);
    }

    pub fn give_up(&mut self, lib: &Library) {
        if self.rounds[self.cur].outcome.is_none() {
            let r = &mut self.rounds[self.cur];
            r.outcome = Some(false);
            self.on_fail();
            self.after_answer(lib);
        }
    }

    fn advance_stage(&mut self) {
        let blitz = self.kind == Kind::Blitz;
        let r = &mut self.rounds[self.cur];
        if blitz || r.stage >= 5 {
            r.outcome = Some(false);
            self.on_fail();
        } else {
            r.stage += 1;
        }
    }

    fn on_fail(&mut self) {
        if let Some(l) = &mut self.lives {
            *l = l.saturating_sub(1);
        }
    }

    fn after_answer(&mut self, lib: &Library) {
        let r = &self.rounds[self.cur];
        if let Some(ok) = r.outcome {
            if self.kind == Kind::Blitz {
                self.last_flash = Some((ok, lib.tracks[r.track].display(), Instant::now()));
                self.next(lib);
            }
        }
    }

    pub fn next(&mut self, lib: &Library) {
        if self.lives == Some(0) {
            self.finished = true;
            return;
        }
        if self.is_endless() && self.cur + 2 >= self.rounds.len() {
            self.push_endless(lib);
        }
        if self.cur + 1 < self.rounds.len() {
            self.cur += 1;
            self.rounds[self.cur].started = Instant::now();
            self.input.clear();
        } else {
            self.finished = true;
        }
    }

    pub fn played_rounds(&self) -> impl Iterator<Item = &Round> {
        self.rounds.iter().filter(|r| r.outcome.is_some())
    }

    pub fn guessed(&self) -> u32 {
        self.played_rounds().filter(|r| r.outcome == Some(true)).count() as u32
    }

    /// Wordle-like share text.
    pub fn share_text(&self) -> String {
        let mut s = format!("Songfull 🎵 {} — {} {}\n", self.title, self.score, tr("pts", "очк."));
        if self.kind == Kind::Blitz {
            s += &format!("⚡ {}/{}\n", self.guessed(), self.played_rounds().count());
            return s;
        }
        for r in self.played_rounds() {
            for i in 0..6 {
                s += match r.attempts.get(i) {
                    Some(Attempt::Skip) => "⬛",
                    Some(Attempt::Wrong(_)) => "🟥",
                    Some(Attempt::Correct(_)) => "🟩",
                    None if r.outcome == Some(false) && i == r.attempts.len() => "❌",
                    None => "⬜",
                };
            }
            s.push('\n');
        }
        s += "https://github.com/Bitlcraft/songfull";
        s
    }

    /// Suggestions for the search box (works from 1+ char, or shows playlist tracks).
    pub fn suggestions(&self, lib: &Library, limit: usize) -> Vec<usize> {
        let q = normalize(&self.input);
        if q.is_empty() {
            return vec![];
        }
        let words: Vec<&str> = q.split(' ').collect();
        let mut seen = std::collections::HashSet::new();
        let mut out = vec![];
        for &i in &self.sugg {
            if let Some(s) = lib.search.get(i) {
                if words.iter().all(|w| s.contains(w)) && seen.insert(lib.tracks[i].key()) {
                    out.push(i);
                    if out.len() >= limit {
                        break;
                    }
                }
            }
        }
        out
    }
}
