//! Spotify Web API with OAuth PKCE (user supplies their own app Client ID;
//! redirect URI http://127.0.0.1:8888/callback must be registered).

use base64::Engine;
use rand::Rng;
use serde_json::Value;
use sha2::Digest;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

use crate::model::{Source, Track};
use crate::util::{agent, enc, err_str};

pub const REDIRECT: &str = "http://127.0.0.1:8888/callback";
const SCOPES: &str = "user-library-read playlist-read-private playlist-read-collaborative user-top-read";

#[derive(Clone, Debug)]
pub struct Token {
    pub access: String,
    pub refresh: String,
}

fn b64(data: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(data)
}

fn token_from(v: Value, old_refresh: &str) -> Result<Token, String> {
    let access = v["access_token"].as_str().ok_or_else(|| format!("Spotify: {v}"))?.to_string();
    let refresh = v["refresh_token"].as_str().unwrap_or(old_refresh).to_string();
    Ok(Token { access, refresh })
}

/// Opens the browser, waits for the redirect on 127.0.0.1:8888 and exchanges the code.
pub fn login(client_id: &str, status: &dyn Fn(String)) -> Result<Token, String> {
    let verifier: String = {
        let mut rng = rand::thread_rng();
        (0..64).map(|_| {
            let c = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";
            c[rng.gen_range(0..c.len())] as char
        }).collect()
    };
    let challenge = b64(&sha2::Sha256::digest(verifier.as_bytes()));
    let state = format!("{:x}", rand::random::<u64>());
    let url = format!(
        "https://accounts.spotify.com/authorize?client_id={}&response_type=code&redirect_uri={}&code_challenge_method=S256&code_challenge={}&scope={}&state={}",
        enc(client_id), enc(REDIRECT), challenge, enc(SCOPES), state
    );
    let listener = TcpListener::bind("127.0.0.1:8888").map_err(|e| format!("port 8888: {e}"))?;
    listener.set_nonblocking(true).ok();
    let _ = open::that(&url);
    status("Spotify: waiting for browser login…".into());
    let deadline = Instant::now() + Duration::from_secs(180);
    let code = loop {
        if Instant::now() > deadline {
            return Err("Spotify login timed out".into());
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                stream.set_nonblocking(false).ok();
                let mut line = String::new();
                BufReader::new(&stream).read_line(&mut line).ok();
                let path = line.split_whitespace().nth(1).unwrap_or("").to_string();
                let q = path.split('?').nth(1).unwrap_or("");
                let get = |k: &str| {
                    q.split('&')
                        .find_map(|kv| kv.strip_prefix(&format!("{k}=")))
                        .map(|v| urlencoding::decode(v).map(|c| c.into_owned()).unwrap_or_default())
                };
                let ok = get("code").is_some() && get("state").as_deref() == Some(state.as_str());
                let body = if ok {
                    "<html><body style='background:#0A0D13;color:#fff;font-family:sans-serif;text-align:center;padding-top:80px'><h1>Songfull ✓</h1><p>Spotify connected. You can close this tab.</p></body></html>"
                } else {
                    "<html><body><h1>Songfull: login failed</h1></body></html>"
                };
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
                if let Some(e) = get("error") {
                    return Err(format!("Spotify: {e}"));
                }
                if ok {
                    break get("code").unwrap();
                }
            }
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    };
    let v: Value = agent()
        .post("https://accounts.spotify.com/api/token")
        .send_form(&[
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", REDIRECT),
            ("client_id", client_id),
            ("code_verifier", &verifier),
        ])
        .map_err(err_str)?
        .into_json()
        .map_err(|e| e.to_string())?;
    token_from(v, "")
}

pub fn refresh(client_id: &str, refresh: &str) -> Result<Token, String> {
    let v: Value = agent()
        .post("https://accounts.spotify.com/api/token")
        .send_form(&[("grant_type", "refresh_token"), ("refresh_token", refresh), ("client_id", client_id)])
        .map_err(err_str)?
        .into_json()
        .map_err(|e| e.to_string())?;
    token_from(v, refresh)
}

fn api(url: &str, tok: &Token) -> Result<Value, String> {
    let full = if url.starts_with("http") { url.to_string() } else { format!("https://api.spotify.com/v1{url}") };
    agent()
        .get(&full)
        .set("Authorization", &format!("Bearer {}", tok.access))
        .call()
        .map_err(err_str)?
        .into_json()
        .map_err(|e| e.to_string())
}

fn track_from(t: &Value) -> Option<Track> {
    let id = t["id"].as_str()?;
    let artists: Vec<String> = t["artists"].as_array()?.iter().filter_map(|a| a["name"].as_str().map(String::from)).collect();
    Some(Track {
        id: format!("spotify:{id}"),
        title: t["name"].as_str()?.to_string(),
        artists,
        album: t["album"]["name"].as_str().map(String::from),
        year: t["album"]["release_date"].as_str().and_then(|d| d.get(..4)).and_then(|y| y.parse().ok()),
        cover: t["album"]["images"][0]["url"].as_str().map(String::from),
        duration_ms: t["duration_ms"].as_u64().map(|d| d as u32),
        isrc: t["external_ids"]["isrc"].as_str().map(String::from),
        preview_url: t["preview_url"].as_str().map(String::from),
        source: Source::Spotify,
        ..Default::default()
    })
}

fn paged_tracks(first: &str, tok: &Token, status: &dyn Fn(String), label: &str) -> Result<Vec<Track>, String> {
    let mut url = first.to_string();
    let mut out = vec![];
    loop {
        let v = api(&url, tok)?;
        for item in v["items"].as_array().cloned().unwrap_or_default() {
            let t = if item["track"].is_object() { &item["track"] } else if item["item"].is_object() { &item["item"] } else { &item };
            out.extend(track_from(t));
        }
        status(format!("Spotify {label}: {}", out.len()));
        match v["next"].as_str() {
            Some(n) => url = n.to_string(),
            None => break,
        }
    }
    Ok(out)
}

pub fn liked(tok: &Token, status: &dyn Fn(String)) -> Result<Vec<Track>, String> {
    paged_tracks("/me/tracks?limit=50", tok, status, "❤")
}

pub fn top(tok: &Token, status: &dyn Fn(String)) -> Result<Vec<Track>, String> {
    paged_tracks("/me/top/tracks?limit=50&time_range=medium_term", tok, status, "top")
}

pub fn playlists(tok: &Token, status: &dyn Fn(String)) -> Result<Vec<(String, Vec<Track>)>, String> {
    let mut url = "/me/playlists?limit=50".to_string();
    let mut lists = vec![];
    loop {
        let v = api(&url, tok)?;
        for p in v["items"].as_array().cloned().unwrap_or_default() {
            if let (Some(id), Some(name)) = (p["id"].as_str(), p["name"].as_str()) {
                lists.push((id.to_string(), name.to_string()));
            }
        }
        match v["next"].as_str() {
            Some(n) => url = n.to_string(),
            None => break,
        }
    }
    let mut out = vec![];
    for (id, name) in lists {
        match paged_tracks(&format!("/playlists/{id}/tracks?limit=100"), tok, status, &name) {
            Ok(t) => out.push((name, t)),
            Err(_) => {
                if let Ok(t) = paged_tracks(&format!("/playlists/{id}/items?limit=100"), tok, status, &name) {
                    out.push((name, t));
                }
            }
        }
    }
    Ok(out)
}
