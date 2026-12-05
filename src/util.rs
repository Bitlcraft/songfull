//! Small helpers: text normalisation, hashing, HTTP, dates.

use std::io::Read;
use std::sync::OnceLock;
use std::time::Duration;

/// Normalise a title/artist for comparisons: lowercase, drop bracketed parts
/// ("(feat. X)", "[Remastered]"), drop "feat." tails, punctuation, ё→е.
pub fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth = 0i32;
    for ch in s.chars() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = (depth - 1).max(0),
            _ if depth > 0 => {}
            _ => {
                for lc in ch.to_lowercase() {
                    let lc = match lc {
                        'ё' => 'е',
                        'й' => 'и',
                        '&' => ' ',
                        c => c,
                    };
                    if lc.is_alphanumeric() {
                        out.push(lc);
                    } else {
                        out.push(' ');
                    }
                }
            }
        }
    }
    let mut words: Vec<&str> = out.split_whitespace().collect();
    if let Some(p) = words
        .iter()
        .position(|w| *w == "feat" || *w == "ft" || *w == "prod")
    {
        if p > 0 {
            words.truncate(p);
        }
    }
    words.join(" ")
}

pub fn track_key(artist: &str, title: &str) -> String {
    let a = normalize(artist.split([',', '&']).next().unwrap_or(artist));
    format!("{}|{}", a, normalize(title))
}

/// FNV-1a 64-bit — stable across runs (used for seeds and cache file names).
pub fn hash_str(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Character-level normalized Levenshtein similarity in 0..=1.
pub fn levenshtein_sim(a: &str, b: &str) -> f32 {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (m, n) = (a.len(), b.len());
    if m == 0 && n == 0 {
        return 1.0;
    }
    if m == 0 || n == 0 {
        return 0.0;
    }
    let mut prev: Vec<usize> = (0..=n).collect();
    let mut curr = vec![0usize; n + 1];
    for i in 1..=m {
        curr[0] = i;
        for j in 1..=n {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            curr[j] = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    1.0 - (prev[n] as f32 / m.max(n) as f32)
}

/// Basic Russian Cyrillic → Latin transliteration for fuzzy answer matching.
pub fn translit_ru(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let rep = match c {
            'а' => "a", 'б' => "b", 'в' => "v", 'г' => "g", 'д' => "d", 'е' => "e",
            'ж' => "zh", 'з' => "z", 'и' => "i", 'к' => "k", 'л' => "l", 'м' => "m",
            'н' => "n", 'о' => "o", 'п' => "p", 'р' => "r", 'с' => "s", 'т' => "t",
            'у' => "u", 'ф' => "f", 'х' => "h", 'ц' => "ts", 'ч' => "ch", 'ш' => "sh",
            'щ' => "sch", 'ы' => "y", 'э' => "e", 'ю' => "yu", 'я' => "ya",
            'ъ' | 'ь' => "",
            _ => {
                out.push(c);
                continue;
            }
        };
        out.push_str(rep);
    }
    out
}

/// Similarity in 0..=1 combining exact/substring/word-Jaccard and Levenshtein.
pub fn similarity(a: &str, b: &str) -> f32 {
    let (a, b) = (normalize(a), normalize(b));
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    if a == b {
        return 1.0;
    }
    let lev = levenshtein_sim(&a, &b);
    let sub = if (a.contains(&b) || b.contains(&a)) && a.len().min(b.len()) >= 4 {
        0.86
    } else {
        0.0
    };
    let wa: std::collections::HashSet<&str> = a.split(' ').collect();
    let wb: std::collections::HashSet<&str> = b.split(' ').collect();
    let jac = wa.intersection(&wb).count() as f32 / wa.union(&wb).count().max(1) as f32;
    lev.max(sub).max(jac)
}

/// Detect HTTP/HTTPS proxy from env vars or Windows Internet Settings (Clash/v2ray/VPN).
fn detect_proxy() -> Option<String> {
    for k in ["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"] {
        if let Ok(v) = std::env::var(k) {
            let v = v.trim();
            if !v.is_empty() {
                return Some(if v.contains("://") { v.to_string() } else { format!("http://{v}") });
            }
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let out = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings",
                "/v",
                "ProxyEnable",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        let enabled = String::from_utf8_lossy(&out.stdout).contains("0x1");
        if !enabled {
            return None;
        }
        let out = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings",
                "/v",
                "ProxyServer",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            if line.contains("ProxyServer") {
                if let Some(raw) = line.split_whitespace().last() {
                    // Handle "http=127.0.0.1:7897;https=127.0.0.1:7897" or bare "127.0.0.1:7897"
                    let addr = raw
                        .split(';')
                        .find_map(|part| part.strip_prefix("https=").or_else(|| part.strip_prefix("http=")))
                        .unwrap_or(raw)
                        .trim();
                    if !addr.is_empty() {
                        return Some(if addr.contains("://") { addr.to_string() } else { format!("http://{addr}") });
                    }
                }
            }
        }
    }
    None
}

pub fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        let mut b = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout(Duration::from_secs(40))
            .user_agent("Songfull/0.3 (+https://github.com/Bitlcraft/songfull)");
        if let Some(p) = detect_proxy() {
            if let Ok(proxy) = ureq::Proxy::new(&p) {
                b = b.proxy(proxy);
            }
        }
        b.build()
    })
}

pub fn err_str(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, resp) => {
            let body = resp.into_string().unwrap_or_default();
            format!("HTTP {code}: {}", body.chars().take(200).collect::<String>())
        }
        ureq::Error::Transport(t) => format!("network: {t}"),
    }
}

pub fn get_json(url: &str) -> Result<serde_json::Value, String> {
    agent()
        .get(url)
        .call()
        .map_err(err_str)?
        .into_json()
        .map_err(|e| e.to_string())
}

pub fn get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let resp = agent().get(url).call().map_err(err_str)?;
    let mut buf = Vec::new();
    resp.into_reader()
        .take(60 * 1024 * 1024)
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    Ok(buf)
}

pub fn enc(s: &str) -> String {
    urlencoding::encode(s).into_owned()
}

/// "Today" for the daily game: Moscow time, like the original.
pub fn msk_today() -> chrono::NaiveDate {
    (chrono::Utc::now() + chrono::Duration::hours(3)).date_naive()
}

pub fn seconds_to_msk_midnight() -> i64 {
    let now = chrono::Utc::now() + chrono::Duration::hours(3);
    let tomorrow = now.date_naive().succ_opt().unwrap();
    let midnight = tomorrow.and_hms_opt(0, 0, 0).unwrap();
    (midnight - now.naive_utc()).num_seconds().max(0)
}

pub fn fmt_hms(secs: i64) -> String {
    format!("{:02}:{:02}:{:02}", secs / 3600, (secs / 60) % 60, secs % 60)
}

pub fn is_cyrillic(s: &str) -> bool {
    s.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c))
}

/// Reproducible shuffle.
pub fn seeded_rng(seed: u64) -> rand::rngs::StdRng {
    use rand::SeedableRng;
    rand::rngs::StdRng::seed_from_u64(seed)
}

/// Finds the LAN address to show to a duel opponent (no packets are sent).
pub fn local_ip() -> Option<String> {
    let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("8.8.8.8:80").ok()?;
    Some(s.local_addr().ok()?.ip().to_string())
}
