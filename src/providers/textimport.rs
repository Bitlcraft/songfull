//! Plain-text / CSV import: "Artist - Title" lines, Exportify / TuneMyMusic /
//! Soundiiz CSV exports (works for Apple Music, YouTube Music, VK, etc.).

use crate::model::{Source, Track};
use crate::util::hash_str;

fn split_csv_line(line: &str, sep: char) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            c if c == sep && !quoted => out.push(std::mem::take(&mut cur)),
            c => cur.push(c),
        }
    }
    out.push(cur);
    out.into_iter().map(|s| s.trim().to_string()).collect()
}

pub fn parse(text: &str) -> Vec<Track> {
    let text = text.trim_start_matches('\u{feff}');
    let mut lines = text.lines().filter(|l| !l.trim().is_empty()).peekable();
    let Some(first) = lines.peek().map(|s| s.to_string()) else { return vec![] };
    let low = first.to_lowercase();
    let sep = if first.matches(';').count() > first.matches(',').count() { ';' } else { ',' };
    let mut out = vec![];
    if (low.contains("track") || low.contains("title") || low.contains("название")) && low.contains(sep) {
        // CSV with header
        let header: Vec<String> = split_csv_line(&first, sep).iter().map(|h| h.to_lowercase()).collect();
        let find = |keys: &[&str]| header.iter().position(|h| keys.iter().any(|k| h.contains(k)));
        let ti = find(&["track name", "track", "title", "name", "название"]);
        let ai = find(&["artist", "исполнитель"]);
        let al = find(&["album", "альбом"]);
        let isrc = find(&["isrc"]);
        let date = find(&["release date", "year", "год"]);
        let genre = find(&["genre", "жанр"]);
        lines.next();
        for l in lines {
            let cols = split_csv_line(l, sep);
            let get = |i: Option<usize>| i.and_then(|i| cols.get(i)).cloned().filter(|s| !s.is_empty());
            let (Some(title), Some(artist)) = (get(ti), get(ai)) else { continue };
            out.push(make(&artist, &title, get(al), get(isrc), get(date), get(genre)));
        }
    } else {
        for l in lines {
            let l = l.trim().trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ')').trim();
            let pair = [" — ", " – ", " - ", " -- ", "\t"].iter().find_map(|s| l.split_once(s));
            if let Some((a, t)) = pair {
                out.push(make(a.trim(), t.trim(), None, None, None, None));
            }
        }
    }
    out
}

fn make(artist: &str, title: &str, album: Option<String>, isrc: Option<String>, date: Option<String>, genre: Option<String>) -> Track {
    let artists = artist
        .split([';', ','])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    Track {
        id: format!("import:{:x}", hash_str(&format!("{artist}|{title}"))),
        title: title.to_string(),
        artists: if artists.is_empty() { vec![artist.to_string()] } else { artists },
        album,
        isrc,
        year: date.and_then(|d| d.get(..4).and_then(|y| y.parse().ok())),
        genre,
        source: Source::Import,
        ..Default::default()
    }
}
