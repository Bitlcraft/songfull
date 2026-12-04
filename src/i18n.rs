//! Tiny runtime i18n: every UI string is written as `tr("English", "Русский")`.

use std::sync::atomic::{AtomicU8, Ordering};

static LANG: AtomicU8 = AtomicU8::new(0);

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize, Default)]
pub enum Lang {
    #[default]
    Ru,
    En,
}

pub fn set_lang(l: Lang) {
    LANG.store(if l == Lang::En { 1 } else { 0 }, Ordering::Relaxed);
}

pub fn is_en() -> bool {
    LANG.load(Ordering::Relaxed) == 1
}

/// Pick the string for the current language.
pub fn tr(en: &'static str, ru: &'static str) -> &'static str {
    if is_en() {
        en
    } else {
        ru
    }
}

/// Russian plural helper: (1 трек, 2 трека, 5 треков).
pub fn plural_ru<'a>(n: i64, one: &'a str, few: &'a str, many: &'a str) -> &'a str {
    let n = n.abs();
    let (d10, d100) = (n % 10, n % 100);
    if d10 == 1 && d100 != 11 {
        one
    } else if (2..=4).contains(&d10) && !(12..=14).contains(&d100) {
        few
    } else {
        many
    }
}

pub fn tracks_word(n: usize) -> String {
    if is_en() {
        format!("{n} {}", if n == 1 { "track" } else { "tracks" })
    } else {
        format!("{n} {}", plural_ru(n as i64, "трек", "трека", "треков"))
    }
}
