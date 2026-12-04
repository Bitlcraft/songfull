//! Hotseat Party Mode (original mode): 2–8 players on one PC.
//! Players listen to a track together, hit their buzzer key (1..8) or click their
//! button, and score points (or lose a small penalty on wrong answer).

use rand::seq::SliceRandom;
use rand::Rng;

use crate::game::{distractors, ClipLoader, Format, MAX_CLIP, STAGES};
use crate::model::Library;

#[derive(Clone, Debug)]
pub struct PartyPlayer {
    pub name: String,
    pub score: i32,
    pub color: egui::Color32,
}

pub const PLAYER_COLORS: [egui::Color32; 8] = [
    egui::Color32::from_rgb(124, 92, 255),
    egui::Color32::from_rgb(255, 77, 141),
    egui::Color32::from_rgb(46, 204, 113),
    egui::Color32::from_rgb(255, 184, 0),
    egui::Color32::from_rgb(52, 172, 224),
    egui::Color32::from_rgb(255, 121, 63),
    egui::Color32::from_rgb(197, 108, 240),
    egui::Color32::from_rgb(51, 217, 178),
];

pub struct PartyRound {
    pub track: usize,
    pub options: Vec<usize>,
    pub stage: usize,
    pub buzzed_by: Option<usize>,
    pub locked_out: Vec<usize>,
    pub winner: Option<usize>,
    pub revealed: bool,
    pub start_frac: Option<f32>,
}

pub struct PartySession {
    pub players: Vec<PartyPlayer>,
    pub format: Format, // Classic (buzz + verbal/host judge) or Lite (buzz + pick 1 of 4)
    pub rounds: Vec<PartyRound>,
    pub cur: usize,
    pub finished: bool,
    pub loader: ClipLoader,
}

impl PartySession {
    pub fn new(lib: &Library, names: Vec<String>, pool: Vec<usize>, count: usize, format: Format, random_start: bool) -> Self {
        let mut rng = rand::thread_rng();
        let mut tracks = pool.clone();
        tracks.shuffle(&mut rng);
        tracks.truncate(count.min(tracks.len()));

        let players = names
            .into_iter()
            .enumerate()
            .map(|(i, name)| PartyPlayer {
                name,
                score: 0,
                color: PLAYER_COLORS[i % PLAYER_COLORS.len()],
            })
            .collect();

        let rounds = tracks
            .into_iter()
            .map(|track| {
                let mut options = vec![];
                if format == Format::Lite {
                    options = distractors(lib, track, &pool, 3, false, &mut rng);
                    options.push(track);
                    options.shuffle(&mut rng);
                }
                PartyRound {
                    track,
                    options,
                    stage: 1,
                    buzzed_by: None,
                    locked_out: vec![],
                    winner: None,
                    revealed: false,
                    start_frac: if random_start { Some(rng.gen_range(0.15..0.7)) } else { None },
                }
            })
            .collect();

        Self { players, format, rounds, cur: 0, finished: false, loader: ClipLoader::default() }
    }

    pub fn round(&self) -> &PartyRound {
        &self.rounds[self.cur]
    }

    pub fn clip_key(&self, idx: usize) -> String {
        let r = &self.rounds[idx];
        format!("party:{}:{:?}", r.track, r.start_frac.map(|f| (f * 1000.0) as i32))
    }

    pub fn tick(&mut self, lib: &mut Library, token: &str) {
        self.loader.poll(lib);
        for i in self.cur..(self.cur + 2).min(self.rounds.len()) {
            let key = self.clip_key(i);
            let r = &self.rounds[i];
            self.loader.request(&key, r.track, &lib.tracks[r.track], token, r.start_frac, MAX_CLIP);
        }
    }

    pub fn buzz(&mut self, player: usize) {
        let r = &mut self.rounds[self.cur];
        if r.revealed || r.buzzed_by.is_some() || r.locked_out.contains(&player) {
            return;
        }
        r.buzzed_by = Some(player);
    }

    pub fn judge(&mut self, correct: bool) {
        let r = &mut self.rounds[self.cur];
        let Some(p) = r.buzzed_by.take() else { return };
        if correct {
            let pts = [120, 100, 80, 60, 40, 25][r.stage.min(5)];
            self.players[p].score += pts;
            r.winner = Some(p);
            r.revealed = true;
        } else {
            self.players[p].score = (self.players[p].score - 20).max(0);
            r.locked_out.push(p);
            if r.locked_out.len() >= self.players.len() {
                r.revealed = true;
            }
        }
    }

    pub fn more_time(&mut self) {
        let r = &mut self.rounds[self.cur];
        if !r.revealed && r.stage + 1 < STAGES.len() {
            r.stage += 1;
            r.locked_out.clear();
        }
    }

    pub fn reveal(&mut self) {
        self.rounds[self.cur].revealed = true;
    }

    pub fn next(&mut self) {
        if self.cur + 1 < self.rounds.len() {
            self.cur += 1;
        } else {
            self.finished = true;
        }
    }
}
