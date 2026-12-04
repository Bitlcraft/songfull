//! iTunes Search API (no auth): fallback previews, years and genres.

use crate::model::Enrich;
use crate::util::{enc, get_json, similarity};

pub struct ItHit {
    pub preview: Option<String>,
    pub enrich: Enrich,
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
