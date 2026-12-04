//! Pure-Rust TCP Online 1v1 Duel (LAN / direct IP / Radmin / Tailscale).
//! Host selects tracks from their library, streams compact PCM fragments to the
//! guest so BOTH players hear the exact same audio even with different libraries!

use base64::Engine;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver, Sender};

use crate::audio::Clip;
use crate::game::{distractors, text_matches, Format, MAX_CLIP, POINTS};
use crate::model::Library;
use crate::util::local_ip;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Msg {
    Hello { name: String, elo: i32 },
    Start { format: Format, total_rounds: usize },
    Round {
        index: usize,
        rate: u32,
        pcm_b64: String,
        options: Vec<String>,
        correct_idx: usize,
        answer_title: String,
        answer_artist: String,
    },
    Answer { index: usize, stage: usize, correct: bool, points: i32 },
    NextRound,
    Bye,
}

fn send_msg(stream: &mut TcpStream, msg: &Msg) -> Result<(), String> {
    let line = serde_json::to_string(msg).map_err(|e| e.to_string())?;
    writeln!(stream, "{line}").map_err(|e| e.to_string())?;
    stream.flush().map_err(|e| e.to_string())
}

fn spawn_io(stream: TcpStream) -> (Sender<Msg>, Receiver<Result<Msg, String>>) {
    let (tx_out, rx_out) = mpsc::channel::<Msg>();
    let (tx_in, rx_in) = mpsc::channel::<Result<Msg, String>>();
    let mut writer = stream.try_clone().expect("clone tcp");
    std::thread::spawn(move || {
        while let Ok(m) = rx_out.recv() {
            if send_msg(&mut writer, &m).is_err() {
                break;
            }
        }
    });
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => {
                    let _ = tx_in.send(Err("Opponent disconnected".into()));
                    break;
                }
                Ok(_) => {
                    if let Ok(m) = serde_json::from_str::<Msg>(line.trim()) {
                        let _ = tx_in.send(Ok(m));
                    }
                }
                Err(e) => {
                    let _ = tx_in.send(Err(e.to_string()));
                    break;
                }
            }
        }
    });
    (tx_out, rx_in)
}

pub enum DuelPhase {
    WaitingForGuest { listen_addr: String },
    Connecting,
    Lobby,
    LoadingRound,
    Playing,
    RoundEnd,
    Finished,
    Error(String),
}

pub struct DuelRound {
    pub index: usize,
    pub clip: Clip,
    pub options: Vec<String>,
    pub correct_idx: usize,
    pub answer_title: String,
    pub answer_artist: String,
    pub stage: usize,
    pub my_done: Option<(bool, i32)>,
    pub opp_done: Option<(bool, i32)>,
    pub disabled: Vec<usize>,
}

pub struct DuelSession {
    pub is_host: bool,
    pub my_name: String,
    pub my_elo: i32,
    pub opp_name: String,
    pub opp_elo: i32,
    pub format: Format,
    pub total_rounds: usize,
    pub my_score: i32,
    pub opp_score: i32,
    pub phase: DuelPhase,
    pub current: Option<DuelRound>,
    pub input: String,
    pub elo_delta: Option<i32>,
    pub recorded: bool,

    // networking
    accept_rx: Option<Receiver<Result<TcpStream, String>>>,
    tx: Option<Sender<Msg>>,
    rx: Option<Receiver<Result<Msg, String>>>,
    // host track queue & background clip prep
    host_queue: Vec<usize>,
    host_pool: Vec<usize>,
    host_loading: Option<poll_promise::Promise<Result<Msg, String>>>,
    next_index: usize,
}

impl DuelSession {
    pub fn host(my_name: String, my_elo: i32, port: u16, format: Format, total_rounds: usize, pool: Vec<usize>) -> Self {
        use rand::seq::SliceRandom;
        let mut queue = pool.clone();
        queue.shuffle(&mut rand::thread_rng());
        queue.truncate(total_rounds);

        let ip = local_ip().unwrap_or_else(|| "127.0.0.1".into());
        let listen_addr = format!("{ip}:{port}");
        let (tx_acc, rx_acc) = mpsc::channel();
        std::thread::spawn(move || {
            match TcpListener::bind(("0.0.0.0", port)) {
                Ok(l) => match l.accept() {
                    Ok((s, _)) => {
                        let _ = tx_acc.send(Ok(s));
                    }
                    Err(e) => {
                        let _ = tx_acc.send(Err(e.to_string()));
                    }
                },
                Err(e) => {
                    let _ = tx_acc.send(Err(format!("Port {port}: {e}")));
                }
            }
        });
        Self {
            is_host: true,
            my_name,
            my_elo,
            opp_name: String::new(),
            opp_elo: 1000,
            format,
            total_rounds: queue.len(),
            my_score: 0,
            opp_score: 0,
            phase: DuelPhase::WaitingForGuest { listen_addr },
            current: None,
            input: String::new(),
            elo_delta: None,
            recorded: false,
            accept_rx: Some(rx_acc),
            tx: None,
            rx: None,
            host_queue: queue,
            host_pool: pool,
            host_loading: None,
            next_index: 0,
        }
    }

    pub fn join(my_name: String, my_elo: i32, addr: String) -> Self {
        let (tx_acc, rx_acc) = mpsc::channel();
        std::thread::spawn(move || {
            match TcpStream::connect(&addr) {
                Ok(s) => {
                    let _ = tx_acc.send(Ok(s));
                }
                Err(e) => {
                    let _ = tx_acc.send(Err(format!("{addr}: {e}")));
                }
            }
        });
        Self {
            is_host: false,
            my_name,
            my_elo,
            opp_name: String::new(),
            opp_elo: 1000,
            format: Format::Lite,
            total_rounds: 5,
            my_score: 0,
            opp_score: 0,
            phase: DuelPhase::Connecting,
            current: None,
            input: String::new(),
            elo_delta: None,
            recorded: false,
            accept_rx: Some(rx_acc),
            tx: None,
            rx: None,
            host_queue: vec![],
            host_pool: vec![],
            host_loading: None,
            next_index: 0,
        }
    }

    fn send(&self, m: Msg) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(m);
        }
    }

    pub fn host_start(&mut self, lib: &Library, token: &str) {
        if !self.is_host {
            return;
        }
        self.send(Msg::Start { format: self.format, total_rounds: self.total_rounds });
        self.phase = DuelPhase::LoadingRound;
        self.host_prepare_next(lib, token);
    }

    fn host_prepare_next(&mut self, lib: &Library, token: &str) {
        if self.next_index >= self.host_queue.len() {
            self.send(Msg::Bye);
            self.phase = DuelPhase::Finished;
            return;
        }
        let idx = self.next_index;
        let track_idx = self.host_queue[idx];
        let track = lib.tracks[track_idx].clone();
        let mut rng = rand::thread_rng();
        let mut opts_idx = distractors(lib, track_idx, &self.host_pool, 3, false, &mut rng);
        opts_idx.push(track_idx);
        use rand::seq::SliceRandom;
        opts_idx.shuffle(&mut rng);
        let correct_idx = opts_idx.iter().position(|&i| i == track_idx).unwrap_or(0);
        let options: Vec<String> = opts_idx.iter().map(|&i| lib.tracks[i].display()).collect();
        let tok = token.to_string();
        self.host_loading = Some(poll_promise::Promise::spawn_thread("duel-clip", move || {
            let (clip, _) = crate::resolver::load_clip(&track, &tok, None, MAX_CLIP)?;
            let (rate, pcm) = clip.to_net();
            let mut bytes = Vec::with_capacity(pcm.len() * 2);
            for s in pcm {
                bytes.extend_from_slice(&s.to_le_bytes());
            }
            let pcm_b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
            let answer_artist = track.artist();
            Ok(Msg::Round {
                index: idx,
                rate,
                pcm_b64,
                options,
                correct_idx,
                answer_title: track.title,
                answer_artist,
            })
        }));
    }

    fn apply_round(&mut self, msg: Msg) {
        if let Msg::Round { index, rate, pcm_b64, options, correct_idx, answer_title, answer_artist } = msg {
            if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(&pcm_b64) {
                let pcm: Vec<i16> = bytes.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
                let clip = Clip::from_net(rate, &pcm);
                self.current = Some(DuelRound {
                    index,
                    clip,
                    options,
                    correct_idx,
                    answer_title,
                    answer_artist,
                    stage: 0,
                    my_done: None,
                    opp_done: None,
                    disabled: vec![],
                });
                self.input.clear();
                self.phase = DuelPhase::Playing;
            }
        }
    }

    pub fn tick(&mut self, lib: &Library, token: &str) {
        if let Some(rx) = &self.accept_rx {
            if let Ok(res) = rx.try_recv() {
                self.accept_rx = None;
                match res {
                    Ok(stream) => {
                        let (tx, rx) = spawn_io(stream);
                        self.tx = Some(tx);
                        self.rx = Some(rx);
                        self.send(Msg::Hello { name: self.my_name.clone(), elo: self.my_elo });
                        self.phase = DuelPhase::Lobby;
                    }
                    Err(e) => self.phase = DuelPhase::Error(e),
                }
            }
        }

        if let Some(p) = &self.host_loading {
            if p.ready().is_some() {
                let res = self.host_loading.take().unwrap().block_and_take();
                match res {
                    Ok(msg) => {
                        self.next_index += 1;
                        self.send(msg.clone());
                        self.apply_round(msg);
                    }
                    Err(_) => {
                        // Skip broken track
                        self.next_index += 1;
                        self.host_prepare_next(lib, token);
                    }
                }
            }
        }

        let mut incoming = vec![];
        if let Some(rx) = &self.rx {
            while let Ok(r) = rx.try_recv() {
                incoming.push(r);
            }
        }
        for res in incoming {
            match res {
                Ok(Msg::Hello { name, elo }) => {
                    self.opp_name = name;
                    self.opp_elo = elo;
                }
                Ok(Msg::Start { format, total_rounds }) => {
                    self.format = format;
                    self.total_rounds = total_rounds;
                    self.phase = DuelPhase::LoadingRound;
                }
                Ok(m @ Msg::Round { .. }) => {
                    self.apply_round(m);
                }
                Ok(Msg::Answer { index, correct, points, .. }) => {
                    if let Some(r) = &mut self.current {
                        if r.index == index {
                            r.opp_done = Some((correct, points));
                            self.opp_score += points;
                            if r.my_done.is_some() {
                                self.phase = DuelPhase::RoundEnd;
                            }
                        }
                    }
                }
                Ok(Msg::NextRound) => {
                    self.phase = DuelPhase::LoadingRound;
                }
                Ok(Msg::Bye) => {
                    self.phase = DuelPhase::Finished;
                }
                Err(e) => {
                    if !matches!(self.phase, DuelPhase::Finished) {
                        self.phase = DuelPhase::Error(e);
                    }
                }
            }
        }
    }

    pub fn submit_option(&mut self, opt_idx: usize) {
        let Some(r) = &mut self.current else { return };
        if r.my_done.is_some() {
            return;
        }
        if opt_idx == r.correct_idx {
            let pts = POINTS[r.stage.min(5)];
            r.my_done = Some((true, pts));
            self.my_score += pts;
            let (idx, st) = (r.index, r.stage);
            let both = r.opp_done.is_some();
            self.send(Msg::Answer { index: idx, stage: st, correct: true, points: pts });
            if both {
                self.phase = DuelPhase::RoundEnd;
            }
        } else {
            r.disabled.push(opt_idx);
            self.advance_or_fail();
        }
    }

    pub fn submit_text(&mut self) {
        let text = self.input.trim().to_string();
        if text.is_empty() {
            return;
        }
        let Some(r) = &mut self.current else { return };
        if r.my_done.is_some() {
            return;
        }
        let dummy = crate::model::Track {
            title: r.answer_title.clone(),
            artists: vec![r.answer_artist.clone()],
            ..Default::default()
        };
        let ok = text_matches(&dummy, &text);
        self.input.clear();
        if ok {
            let pts = POINTS[r.stage.min(5)];
            r.my_done = Some((true, pts));
            self.my_score += pts;
            let (idx, st) = (r.index, r.stage);
            let both = r.opp_done.is_some();
            self.send(Msg::Answer { index: idx, stage: st, correct: true, points: pts });
            if both {
                self.phase = DuelPhase::RoundEnd;
            }
        } else {
            self.advance_or_fail();
        }
    }

    pub fn skip(&mut self) {
        self.advance_or_fail();
    }

    fn advance_or_fail(&mut self) {
        let Some(r) = &mut self.current else { return };
        if r.my_done.is_some() {
            return;
        }
        if r.stage >= 5 {
            r.my_done = Some((false, 0));
            let (idx, st) = (r.index, r.stage);
            let both = r.opp_done.is_some();
            self.send(Msg::Answer { index: idx, stage: st, correct: false, points: 0 });
            if both {
                self.phase = DuelPhase::RoundEnd;
            }
        } else {
            r.stage += 1;
        }
    }

    pub fn host_next(&mut self, lib: &Library, token: &str) {
        if !self.is_host {
            return;
        }
        if self.next_index >= self.host_queue.len() {
            self.send(Msg::Bye);
            self.phase = DuelPhase::Finished;
        } else {
            self.send(Msg::NextRound);
            self.phase = DuelPhase::LoadingRound;
            self.host_prepare_next(lib, token);
        }
    }
}

/// Standard Elo delta (K = 32).
pub fn elo_change(my: i32, opp: i32, score: f32) -> i32 {
    let expected = 1.0 / (1.0 + 10f32.powf((opp - my) as f32 / 400.0));
    (32.0 * (score - expected)).round() as i32
}

pub fn rank_name(elo: i32) -> (&'static str, egui::Color32) {
    use crate::i18n::tr;
    match elo {
        ..=899 => (tr("Steel", "Сталь"), egui::Color32::from_rgb(150, 160, 175)),
        900..=1099 => (tr("Bronze", "Бронза"), egui::Color32::from_rgb(205, 127, 50)),
        1100..=1299 => (tr("Silver", "Серебро"), egui::Color32::from_rgb(192, 200, 214)),
        1300..=1499 => (tr("Gold", "Золото"), egui::Color32::from_rgb(255, 196, 0)),
        _ => (tr("Diamond", "Алмаз"), egui::Color32::from_rgb(90, 210, 255)),
    }
}
