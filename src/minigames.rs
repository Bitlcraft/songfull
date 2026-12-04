//! Extra solo modes:
//! - Higher / Lower (monthly listeners / Deezer fans from your library)
//! - Top-32 Tournament (knockout bracket of your tracks)
//! - Busya (Akinator-style artist guesser over your library)
//! - Timeline (original mode: guess the release year from audio)

use poll_promise::Promise;
use rand::seq::SliceRandom;
use std::collections::HashMap;

use crate::game::{ClipLoader, MAX_CLIP};
use crate::i18n::{is_en, tr};
use crate::model::Library;
use crate::providers::deezer::{self, ArtistInfo};
use crate::util::is_cyrillic;

// ================================================================ Higher / Lower

pub struct HigherLower {
    pool: Vec<String>,
    pub left: Option<ArtistInfo>,
    pub right: Option<ArtistInfo>,
    loading_left: Option<Promise<Option<ArtistInfo>>>,
    loading_right: Option<Promise<Option<ArtistInfo>>>,
    pub streak: u32,
    pub best_this_run: u32,
    pub revealed: Option<bool>, // Some(true) = correct, Some(false) = wrong
    pub finished: bool,
    pub recorded: Option<u64>,
    pub error: Option<String>,
    cache: HashMap<String, ArtistInfo>,
}

impl HigherLower {
    pub fn new(lib: &Library) -> Self {
        let mut artists: Vec<String> = lib.artists().into_iter().map(|(a, _)| a).collect();
        let mut rng = rand::thread_rng();
        artists.shuffle(&mut rng);
        let mut hl = Self {
            pool: artists,
            left: None,
            right: None,
            loading_left: None,
            loading_right: None,
            streak: 0,
            best_this_run: 0,
            revealed: None,
            finished: false,
            recorded: None,
            error: None,
            cache: HashMap::new(),
        };
        hl.fetch_left();
        hl.fetch_right();
        hl
    }

    fn pop_artist(&mut self) -> Option<String> {
        self.pool.pop()
    }

    fn fetch_left(&mut self) {
        if let Some(name) = self.pop_artist() {
            self.loading_left = Some(Promise::spawn_thread("hl-l", move || deezer::artist_info(&name)));
        } else {
            self.error = Some(tr("Not enough artists found on Deezer", "Недостаточно артистов найдено в Deezer").into());
        }
    }

    fn fetch_right(&mut self) {
        if let Some(name) = self.pop_artist() {
            self.loading_right = Some(Promise::spawn_thread("hl-r", move || deezer::artist_info(&name)));
        } else if self.streak > 0 {
            self.finished = true;
        } else {
            self.error = Some(tr("No more artists in your library!", "В библиотеке закончились артисты!").into());
            self.finished = true;
        }
    }

    pub fn tick(&mut self) {
        if let Some(p) = &self.loading_left {
            if p.ready().is_some() {
                let res = self.loading_left.take().unwrap().block_and_take();
                let right_name = self.right.as_ref().map(|r| r.name.as_str()).unwrap_or("");
                match res {
                    Some(info) if info.fans > 0 && info.name != right_name => {
                        self.cache.insert(info.name.clone(), ArtistInfo { fans: info.fans, picture: info.picture.clone(), name: info.name.clone() });
                        self.left = Some(info);
                    }
                    _ => self.fetch_left(),
                }
            }
        }
        if let Some(p) = &self.loading_right {
            if p.ready().is_some() {
                let res = self.loading_right.take().unwrap().block_and_take();
                let left_name = self.left.as_ref().map(|l| l.name.as_str()).unwrap_or("");
                match res {
                    Some(info) if info.fans > 0 && info.name != left_name => {
                        self.right = Some(info);
                    }
                    _ => self.fetch_right(),
                }
            }
        }
    }

    pub fn choose(&mut self, higher: bool) {
        if self.revealed.is_some() || self.finished {
            return;
        }
        let (Some(l), Some(r)) = (&self.left, &self.right) else { return };
        let ok = if higher { r.fans >= l.fans } else { r.fans <= l.fans };
        self.revealed = Some(ok);
        if ok {
            self.streak += 1;
            self.best_this_run = self.best_this_run.max(self.streak);
        } else {
            self.finished = true;
        }
    }

    pub fn next(&mut self) {
        if self.finished {
            return;
        }
        self.left = self.right.take();
        self.revealed = None;
        self.fetch_right();
    }
}

// ================================================================ Top-32 Tournament

pub struct Top32 {
    pub title: String,
    pub round_tracks: Vec<usize>,
    pub next_round: Vec<usize>,
    pub pair_idx: usize,
    pub champion: Option<usize>,
    pub loader: ClipLoader,
    pub recorded: Option<u64>,
}

impl Top32 {
    pub fn new(title: String, mut tracks: Vec<usize>) -> Self {
        let mut rng = rand::thread_rng();
        tracks.shuffle(&mut rng);
        // Nearest power of 2 <= len, capped at 32 (min 4)
        let size = if tracks.len() >= 32 {
            32
        } else if tracks.len() >= 16 {
            16
        } else if tracks.len() >= 8 {
            8
        } else {
            4.min(tracks.len() - (tracks.len() % 2))
        };
        tracks.truncate(size);
        Self {
            title,
            round_tracks: tracks,
            next_round: vec![],
            pair_idx: 0,
            champion: None,
            loader: ClipLoader::default(),
            recorded: None,
        }
    }

    pub fn current_pair(&self) -> Option<(usize, usize)> {
        if self.champion.is_some() {
            return None;
        }
        let a = *self.round_tracks.get(self.pair_idx * 2)?;
        let b = *self.round_tracks.get(self.pair_idx * 2 + 1)?;
        Some((a, b))
    }

    pub fn stage_name(&self) -> String {
        match self.round_tracks.len() {
            2 => tr("Final", "Финал").into(),
            4 => tr("Semifinals", "Полуфинал").into(),
            8 => tr("Quarterfinals", "1/4 финала").into(),
            16 => tr("Round of 16", "1/8 финала").into(),
            32 => tr("Round of 32", "1/16 финала").into(),
            n => format!("1/{}", n / 2),
        }
    }

    pub fn tick(&mut self, lib: &mut Library, token: &str) {
        self.loader.poll(lib);
        if let Some((a, b)) = self.current_pair() {
            for idx in [a, b] {
                let key = format!("t32:{idx}");
                self.loader.request(&key, idx, &lib.tracks[idx], token, Some(0.25), MAX_CLIP);
            }
        }
    }

    pub fn pick(&mut self, winner: usize) {
        if self.champion.is_some() {
            return;
        }
        self.next_round.push(winner);
        self.pair_idx += 1;
        if self.pair_idx * 2 >= self.round_tracks.len() {
            if self.next_round.len() == 1 {
                self.champion = Some(self.next_round[0]);
            } else {
                self.round_tracks = std::mem::take(&mut self.next_round);
                self.pair_idx = 0;
            }
        }
    }
}

// ================================================================ Busya (Guess the Artist)

#[derive(Clone)]
struct ArtistFacts {
    name: String,
    tracks: usize,
    cyrillic: bool,
    multi_word: bool,
    has_digits: bool,
    avg_year: Option<u16>,
    genres: Vec<String>,
    first_char: char,
    sources: Vec<crate::model::Source>,
}

#[derive(Clone)]
pub struct Question {
    pub text_en: String,
    pub text_ru: String,
    pred: QPred,
}

#[derive(Clone)]
enum QPred {
    Cyrillic,
    MultiWord,
    HasDigits,
    TracksAtLeast(usize),
    YearAfter(u16),
    Genre(String),
    FirstCharBefore(char),
}

impl QPred {
    fn eval(&self, a: &ArtistFacts) -> Option<bool> {
        match self {
            QPred::Cyrillic => Some(a.cyrillic),
            QPred::MultiWord => Some(a.multi_word),
            QPred::HasDigits => Some(a.has_digits),
            QPred::TracksAtLeast(n) => Some(a.tracks >= *n),
            QPred::YearAfter(y) => a.avg_year.map(|ay| ay >= *y),
            QPred::Genre(g) => {
                if a.genres.is_empty() {
                    None
                } else {
                    Some(a.genres.iter().any(|x| x.eq_ignore_ascii_case(g)))
                }
            }
            QPred::FirstCharBefore(c) => {
                let ch = if a.first_char == 'ё' { 'е' } else { a.first_char };
                let target_cyr = ('\u{0400}'..='\u{04FF}').contains(c);
                let artist_cyr = ('\u{0400}'..='\u{04FF}').contains(&ch);
                let artist_lat = ch.is_ascii_alphabetic();
                if target_cyr {
                    if artist_cyr { Some(ch <= *c) } else { None }
                } else if artist_lat {
                    Some(ch <= *c)
                } else {
                    None
                }
            }
        }
    }
}

pub enum BusyaAnswer {
    Yes,
    No,
    DontKnow,
}

pub struct Busya {
    candidates: Vec<(ArtistFacts, f32)>, // (artist, weight)
    asked: Vec<usize>,
    questions: Vec<Question>,
    pub current_q: Option<usize>,
    pub step: usize,
    pub guess: Option<String>,
    pub result: Option<bool>, // Some(true) = Busya guessed right
    pub history: Vec<(String, String)>,
}

impl Busya {
    pub fn new(lib: &Library) -> Self {
        let mut facts = vec![];
        for (name, idxs) in lib.artists() {
            let years: Vec<u16> = idxs.iter().filter_map(|&i| lib.tracks[i].year).collect();
            let avg_year = if years.is_empty() {
                None
            } else {
                Some((years.iter().map(|&y| y as u32).sum::<u32>() / years.len() as u32) as u16)
            };
            let mut genres: Vec<String> = idxs.iter().filter_map(|&i| lib.tracks[i].genre.clone()).collect();
            genres.sort();
            genres.dedup();
            let sources: Vec<_> = idxs.iter().map(|&i| lib.tracks[i].source).collect();
            let first_char = name.chars().next().unwrap_or('a').to_lowercase().next().unwrap_or('a');
            facts.push(ArtistFacts {
                cyrillic: is_cyrillic(&name),
                multi_word: name.contains(' '),
                has_digits: name.chars().any(|c| c.is_ascii_digit()),
                tracks: idxs.len(),
                avg_year,
                genres,
                first_char,
                sources,
                name,
            });
        }

        let mut questions = vec![
            Question {
                text_en: "Is the artist's name written in Cyrillic?".into(),
                text_ru: "Имя артиста написано на кириллице?".into(),
                pred: QPred::Cyrillic,
            },
            Question {
                text_en: "Does the artist's name consist of two or more words?".into(),
                text_ru: "Имя артиста состоит из двух или более слов?".into(),
                pred: QPred::MultiWord,
            },
            Question {
                text_en: "Are there any digits in the artist's name?".into(),
                text_ru: "Есть ли цифры в имени артиста?".into(),
                pred: QPred::HasDigits,
            },
            Question {
                text_en: "Do you have 3 or more tracks by this artist in your library?".into(),
                text_ru: "В твоей библиотеке 3 или больше треков этого артиста?".into(),
                pred: QPred::TracksAtLeast(3),
            },
            Question {
                text_en: "Do you have 8 or more tracks by this artist in your library?".into(),
                text_ru: "В твоей библиотеке 8 или больше треков этого артиста?".into(),
                pred: QPred::TracksAtLeast(8),
            },
            Question {
                text_en: "Are most of their tracks in your library from 2020 or newer?".into(),
                text_ru: "Большинство треков этого артиста в твоей библиотеке вышли в 2020 году или позже?".into(),
                pred: QPred::YearAfter(2020),
            },
            Question {
                text_en: "Are most of their tracks from 2015 or newer?".into(),
                text_ru: "Большинство треков этого артиста вышли в 2015 году или позже?".into(),
                pred: QPred::YearAfter(2015),
            },
            Question {
                text_en: "Are most of their tracks from 2005 or newer?".into(),
                text_ru: "Большинство треков этого артиста вышли в 2005 году или позже?".into(),
                pred: QPred::YearAfter(2005),
            },
        ];

        // Add top genres from library
        for (g, count) in lib.genres().into_iter().take(8) {
            if count >= 2 {
                questions.push(Question {
                    text_en: format!("Is their genre «{g}»?"),
                    text_ru: format!("Жанр этого артиста — «{g}»?"),
                    pred: QPred::Genre(g),
                });
            }
        }

        // Alphabetical split questions (Latin & Cyrillic)
        for (c, label_en, label_ru) in [
            ('m', "A–M (or Latin before M)", "A–M (первая половина латинского алфавита)"),
            ('f', "A–F", "A–F"),
            ('s', "A–S", "A–S"),
            ('н', "А–Н (first half of Cyrillic alphabet)", "А–Н (первая половина кириллицы)"),
            ('ж', "А–Ж", "А–Ж"),
            ('т', "А–Т", "А–Т"),
        ] {
            questions.push(Question {
                text_en: format!("Does their name start with a letter in {label_en}?"),
                text_ru: format!("Имя начинается на букву из диапазона {label_ru}?"),
                pred: QPred::FirstCharBefore(c),
            });
        }

        let candidates: Vec<(ArtistFacts, f32)> = facts.into_iter().map(|f| (f, 1.0)).collect();
        let mut b = Self {
            candidates,
            asked: vec![],
            questions,
            current_q: None,
            step: 0,
            guess: None,
            result: None,
            history: vec![],
        };
        b.pick_next();
        b
    }

    pub fn current_question(&self) -> Option<&str> {
        let q = &self.questions[self.current_q?];
        Some(if is_en() { &q.text_en } else { &q.text_ru })
    }

    pub fn top_candidates(&self, n: usize) -> Vec<(&str, f32)> {
        let mut v: Vec<(&str, f32)> = self.candidates.iter().map(|(a, w)| (a.name.as_str(), *w)).collect();
        v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let sum: f32 = v.iter().map(|(_, w)| *w).sum::<f32>().max(0.0001);
        v.into_iter().take(n).map(|(n, w)| (n, w / sum)).collect()
    }

    fn pick_next(&mut self) {
        let top = self.top_candidates(2);
        let confident = match top.as_slice() {
            [(_, p1)] => *p1 > 0.5,
            [(_, p1), (_, p2)] => *p1 > 0.72 || (*p1 > 0.45 && *p1 > *p2 * 2.5),
            _ => false,
        };
        if confident || self.step >= 12 || self.candidates.len() <= 1 {
            self.guess = top.first().map(|(n, _)| (*n).to_string());
            self.current_q = None;
            return;
        }

        // Choose question with best balanced split over weighted candidates
        let total_w: f32 = self.candidates.iter().map(|(_, w)| *w).sum::<f32>().max(0.0001);
        let mut best: Option<(usize, f32)> = None;
        for (qi, q) in self.questions.iter().enumerate() {
            if self.asked.contains(&qi) {
                continue;
            }
            let (mut yes_w, mut no_w) = (0.0f32, 0.0f32);
            for (a, w) in &self.candidates {
                match q.pred.eval(a) {
                    Some(true) => yes_w += *w,
                    Some(false) => no_w += *w,
                    None => {}
                }
            }
            let covered = (yes_w + no_w) / total_w;
            if yes_w < 0.01 || no_w < 0.01 || covered < 0.25 {
                continue;
            }
            let balance = 1.0 - ((yes_w - no_w).abs() / (yes_w + no_w));
            let score = balance * covered;
            if best.map(|b| score > b.1).unwrap_or(true) {
                best = Some((qi, score));
            }
        }
        if let Some((qi, _)) = best {
            self.current_q = Some(qi);
        } else {
            self.guess = top.first().map(|(n, _)| (*n).to_string());
            self.current_q = None;
        }
    }

    pub fn answer(&mut self, ans: BusyaAnswer) {
        let Some(qi) = self.current_q else { return };
        let q = self.questions[qi].clone();
        let q_text = if is_en() { q.text_en.clone() } else { q.text_ru.clone() };
        let a_text = match ans {
            BusyaAnswer::Yes => tr("Yes", "Да"),
            BusyaAnswer::No => tr("No", "Нет"),
            BusyaAnswer::DontKnow => tr("Don't know", "Не знаю"),
        };
        self.history.push((q_text, a_text.into()));
        self.asked.push(qi);
        self.step += 1;

        match ans {
            BusyaAnswer::Yes | BusyaAnswer::No => {
                let want = matches!(ans, BusyaAnswer::Yes);
                for (a, w) in &mut self.candidates {
                    match q.pred.eval(a) {
                        Some(v) if v == want => *w *= 2.2,
                        Some(_) => *w *= 0.12,
                        None => *w *= 0.75,
                    }
                }
            }
            BusyaAnswer::DontKnow => {}
        }
        self.pick_next();
    }

    pub fn confirm(&mut self, correct: bool) {
        self.result = Some(correct);
    }

    /// If Busya missed, drop the wrong guess and keep asking / guess the runner-up.
    pub fn keep_trying(&mut self) {
        if let Some(g) = self.guess.take() {
            self.candidates.retain(|(a, _)| a.name != g);
        }
        self.result = None;
        self.pick_next();
    }
}

// ================================================================ Timeline (Original Mode: Guess the Year)

pub struct TimelineRound {
    pub track: usize,
    pub actual_year: u16,
    pub guess_year: i32,
    pub submitted: bool,
    pub points: i32,
}

pub struct Timeline {
    pub rounds: Vec<TimelineRound>,
    pub cur: usize,
    pub score: i32,
    pub finished: bool,
    pub recorded: Option<u64>,
    pub loader: ClipLoader,
}

impl Timeline {
    pub fn new(lib: &Library, count: usize) -> Option<Self> {
        let mut cands: Vec<usize> = lib
            .playable()
            .into_iter()
            .filter(|&i| lib.tracks[i].year.map(|y| (1950..=2026).contains(&y)).unwrap_or(false))
            .collect();
        if cands.len() < 3 {
            return None;
        }
        let mut rng = rand::thread_rng();
        cands.shuffle(&mut rng);
        cands.truncate(count.min(cands.len()));
        let rounds = cands
            .into_iter()
            .map(|track| TimelineRound {
                track,
                actual_year: lib.tracks[track].year.unwrap(),
                guess_year: 2018,
                submitted: false,
                points: 0,
            })
            .collect();
        Some(Self {
            rounds,
            cur: 0,
            score: 0,
            finished: false,
            recorded: None,
            loader: ClipLoader::default(),
        })
    }

    pub fn tick(&mut self, lib: &mut Library, token: &str) {
        self.loader.poll(lib);
        for i in self.cur..(self.cur + 2).min(self.rounds.len()) {
            let t = self.rounds[i].track;
            let key = format!("tl:{t}");
            self.loader.request(&key, t, &lib.tracks[t], token, Some(0.25), MAX_CLIP);
        }
    }

    pub fn submit(&mut self) {
        let r = &mut self.rounds[self.cur];
        if r.submitted {
            return;
        }
        r.submitted = true;
        let diff = (r.guess_year - r.actual_year as i32).abs();
        r.points = match diff {
            0 => 100,
            1 => 85,
            2 => 70,
            3 => 55,
            4..=5 => 40,
            6..=8 => 20,
            9..=12 => 10,
            _ => 0,
        };
        self.score += r.points;
    }

    pub fn next(&mut self) {
        if self.cur + 1 < self.rounds.len() {
            self.cur += 1;
        } else {
            self.finished = true;
        }
    }
}
