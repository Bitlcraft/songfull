//! Audio: decoding clips (any format symphonia knows) and playing fragments.

use rodio::Source;
use std::io::{BufReader, Cursor, Read, Seek};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

/// Decoded PCM fragment kept in memory (max ~16-30 s).
#[derive(Clone)]
pub struct Clip {
    pub rate: u32,
    pub channels: u16,
    pub samples: Arc<Vec<f32>>,
}

impl Clip {
    pub fn secs(&self) -> f32 {
        self.samples.len() as f32 / (self.rate as f32 * self.channels as f32)
    }

    /// First `secs` seconds; optionally reversed (frames reversed, channels kept).
    pub fn segment(&self, secs: f32, reverse: bool) -> Vec<f32> {
        let ch = self.channels as usize;
        let frames = ((secs * self.rate as f32) as usize).min(self.samples.len() / ch);
        let mut v: Vec<f32> = self.samples[..frames * ch].to_vec();
        if reverse {
            let mut out = Vec::with_capacity(v.len());
            for f in (0..frames).rev() {
                out.extend_from_slice(&v[f * ch..f * ch + ch]);
            }
            v = out;
        }
        // tiny fade in/out to avoid clicks
        let fade = (self.rate as usize / 100).min(frames / 2);
        for f in 0..fade {
            let g = f as f32 / fade as f32;
            for c in 0..ch {
                v[f * ch + c] *= g;
                let e = (frames - 1 - f) * ch + c;
                v[e] *= g;
            }
        }
        v
    }

    /// Mono 22.05 kHz i16 — compact form for sending over the network.
    pub fn to_net(&self) -> (u32, Vec<i16>) {
        let ch = self.channels as usize;
        let step = (self.rate as f32 / 22050.0).max(1.0);
        let frames = self.samples.len() / ch;
        let mut out = Vec::with_capacity((frames as f32 / step) as usize + 1);
        let mut pos = 0.0f32;
        while (pos as usize) < frames {
            let f = pos as usize;
            let mut s = 0.0;
            for c in 0..ch {
                s += self.samples[f * ch + c];
            }
            out.push(((s / ch as f32).clamp(-1.0, 1.0) * 32767.0) as i16);
            pos += step;
        }
        ((self.rate as f32 / step) as u32, out)
    }

    pub fn from_net(rate: u32, pcm: &[i16]) -> Clip {
        Clip {
            rate,
            channels: 1,
            samples: Arc::new(pcm.iter().map(|s| *s as f32 / 32768.0).collect()),
        }
    }
}

pub enum AudioSrc {
    File(PathBuf),
    Bytes(Vec<u8>),
}

/// Decode `max_secs` seconds. `start_frac` = None → from the start, Some(f) →
/// from f·(duration − max_secs).
pub fn decode_clip(src: AudioSrc, start_frac: Option<f32>, max_secs: f32, known_ms: Option<u32>) -> Result<Clip, String> {
    match src {
        AudioSrc::File(p) => {
            let f = std::fs::File::open(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            decode(BufReader::new(f), start_frac, max_secs, known_ms)
        }
        AudioSrc::Bytes(b) => decode(Cursor::new(b), start_frac, max_secs, known_ms),
    }
}

fn decode<R: Read + Seek + Send + Sync + 'static>(r: R, start_frac: Option<f32>, max_secs: f32, known_ms: Option<u32>) -> Result<Clip, String> {
    let dec = rodio::Decoder::new(r).map_err(|e| format!("decode: {e}"))?;
    let ch = dec.channels().max(1);
    let rate = dec.sample_rate().max(8000);
    let total = dec
        .total_duration()
        .map(|d| d.as_secs_f32())
        .or(known_ms.map(|m| m as f32 / 1000.0));
    let offset = match (start_frac, total) {
        (Some(f), Some(t)) if t > max_secs + 1.0 => f.clamp(0.0, 1.0) * (t - max_secs - 0.5),
        _ => 0.0,
    };
    let skip = (offset * rate as f32) as usize * ch as usize;
    let take = (max_secs * rate as f32) as usize * ch as usize;
    let samples: Vec<f32> = dec.skip(skip).take(take).map(|s| s as f32 / 32768.0).collect();
    if samples.len() < (rate as usize * ch as usize) / 2 {
        if skip > 0 {
            return Err("offset beyond end".into());
        }
        return Err("audio is empty".into());
    }
    Ok(Clip { rate, channels: ch, samples: Arc::new(samples) })
}

/// Wraps the rodio output; one fragment plays at a time.
pub struct Player {
    _stream: Option<rodio::OutputStream>,
    handle: Option<rodio::OutputStreamHandle>,
    sink: Option<rodio::Sink>,
    started: Option<Instant>,
    length: f32,
    pub volume: f32,
    /// Opaque tag of what is currently playing (e.g. a track index).
    pub tag: Option<String>,
}

impl Player {
    pub fn new(volume: f32) -> Self {
        let (stream, handle) = match rodio::OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(e) => {
                eprintln!("audio output unavailable: {e}");
                (None, None)
            }
        };
        Self { _stream: stream, handle, sink: None, started: None, length: 0.0, volume, tag: None }
    }

    pub fn available(&self) -> bool {
        self.handle.is_some()
    }

    pub fn play(&mut self, clip: &Clip, secs: f32, reverse: bool, tag: impl Into<String>) {
        self.stop();
        let Some(h) = &self.handle else { return };
        let Ok(sink) = rodio::Sink::try_new(h) else { return };
        let data = clip.segment(secs, reverse);
        self.length = data.len() as f32 / (clip.rate as f32 * clip.channels as f32);
        sink.set_volume(self.volume);
        sink.append(rodio::buffer::SamplesBuffer::new(clip.channels, clip.rate, data));
        sink.play();
        self.sink = Some(sink);
        self.started = Some(Instant::now());
        self.tag = Some(tag.into());
    }

    pub fn stop(&mut self) {
        if let Some(s) = self.sink.take() {
            s.stop();
        }
        self.started = None;
        self.tag = None;
    }

    pub fn set_volume(&mut self, v: f32) {
        self.volume = v;
        if let Some(s) = &self.sink {
            s.set_volume(v);
        }
    }

    /// (elapsed, total) while something plays.
    pub fn progress(&mut self) -> Option<(f32, f32)> {
        let st = self.started?;
        let el = st.elapsed().as_secs_f32();
        let done = self.sink.as_ref().map(|s| s.empty()).unwrap_or(true);
        if done || el > self.length + 0.3 {
            self.started = None;
            self.tag = None;
            return None;
        }
        Some((el.min(self.length), self.length))
    }

    pub fn is_playing_tag(&mut self, tag: &str) -> bool {
        self.progress().is_some() && self.tag.as_deref() == Some(tag)
    }
}
