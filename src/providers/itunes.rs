//! iTunes Search API (no auth): fallback previews, years and genres.

use crate::model::{Enrich, Source, Track};
use crate::util::{enc, get_json, similarity};

pub struct ItHit {
    pub preview: Option<String>,
    pub enrich: Enrich,
}

/// Curated fallback demo pack via iTunes Search API (works globally even if Deezer is blocked).
pub fn demo_pack(status: &dyn Fn(String)) -> Result<(String, Vec<Track>), String> {
    const QUERIES: &[(&str, &str)] = &[
        ("The Weeknd", "Blinding Lights"),
        ("Dua Lipa", "Levitating"),
        ("Daft Punk", "Get Lucky"),
        ("Billie Eilish", "bad guy"),
        ("Queen", "Bohemian Rhapsody"),
        ("Nirvana", "Smells Like Teen Spirit"),
        ("Imagine Dragons", "Believer"),
        ("Arctic Monkeys", "Do I Wanna Know"),
        ("Linkin Park", "Numb"),
        ("Eminem", "Lose Yourself"),
        ("Kanye West", "Stronger"),
        ("Rihanna", "Diamonds"),
        ("Bruno Mars", "Uptown Funk"),
        ("Coldplay", "Viva La Vida"),
        ("Adele", "Rolling in the Deep"),
        ("Lady Gaga", "Bad Romance"),
        ("Post Malone", "Circles"),
        ("Drake", "God's Plan"),
        ("Sia", "Chandelier"),
        ("Кино", "Группа крови"),
        ("Земфира", "Искала"),
        ("Король и Шут", "Кукла колдуна"),
        ("МакSим", "Знаешь ли ты"),
        ("Баста", "Сансара"),
    ];
    let mut tracks = vec![];
    for (i, (artist, title)) in QUERIES.iter().enumerate() {
        status(format!("iTunes Demo: {}/{}", i + 1, QUERIES.len()));
        if let Some(hit) = search(artist, title) {
            if let Some(prev) = hit.preview {
                tracks.push(Track {
                    id: format!("itunes:{:x}", crate::util::hash_str(&format!("{artist}|{title}"))),
                    title: (*title).to_string(),
                    artists: vec![(*artist).to_string()],
                    album: hit.enrich.album,
                    year: hit.enrich.year,
                    genre: hit.enrich.genre,
                    duration_ms: hit.enrich.duration_ms,
                    cover: hit.enrich.cover,
                    source: Source::Import,
                    preview_url: Some(prev),
                    ..Default::default()
                });
            }
        }
    }
    if tracks.is_empty() {
        return Err("Failed to load demo pack from both Deezer and iTunes".into());
    }
    Ok(("Demo: Global & RU Hits".into(), tracks))
}

pub fn search(artist: &str, title: &str) -> Option<ItHit> {
    let term = format!("{artist} {}", crate::util::normalize(title));
    let v = get_json(&format!(
        "https://itunes.apple.com/search?term={}&entity=song&limit=10",
        enc(&term)
    ))
    .ok()?;
    let mut best: Option<(f32, &serde_json::Value)> = None;
    for r in v["results"].as_array()? {
        let s = similarity(r["trackName"].as_str().unwrap_or(""), title) * 0.6
            + similarity(r["artistName"].as_str().unwrap_or(""), artist) * 0.4;
        if best.map(|b| s > b.0).unwrap_or(true) {
            best = Some((s, r));
        }
    }
    let (score, r) = best?;
    if score < 0.55 {
        return None;
    }
    Some(ItHit {
        preview: r["previewUrl"].as_str().map(String::from),
        enrich: Enrich {
            cover: r["artworkUrl100"].as_str().map(|u| u.replace("100x100bb", "600x600bb")),
            year: r["releaseDate"].as_str().and_then(|d| d.get(..4)).and_then(|y| y.parse().ok()),
            genre: r["primaryGenreName"].as_str().map(String::from),
            album: r["collectionName"].as_str().map(String::from),
            deezer_id: None,
            duration_ms: r["trackTimeMillis"].as_u64().map(|d| d as u32),
        },
    })
}
