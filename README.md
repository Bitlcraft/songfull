# ♫ Songfull

**A pure-Rust desktop music quiz inspired by [songless.ru](https://songless.ru/) — powered by YOUR own music library.**

Play every songless.ru mode (plus original modes) using your own liked tracks, playlists, and local music from **Yandex Music**, **Spotify**, **Deezer**, **local folders (MP3/FLAC/OGG/WAV/M4A)**, or **CSV/TXT exports** (Apple Music, YouTube Music, VK, Exportify).

---

## ✨ Features

### 🎶 Your Music Library First
- **Yandex Music** — Sync Liked Tracks & Playlists with an OAuth token, or import any playlist/album/artist/track link. Plays **real MP3 intros**!
- **Spotify** — Built-in OAuth PKCE browser login (`http://127.0.0.1:8888/callback`) for Liked Songs, Top Tracks, and Playlists.
- **Deezer** — Zero-auth import from any playlist/album/artist link or User ID (plus 1-click **Demo Pack** to test immediately).
- **Local Music Scanner** — Scan any folder on your PC (reads ID3/Vorbis/FLAC tags and embedded album covers via `lofty`; plays completely offline!).
- **Universal CSV / TXT Import** — Paste `Artist - Title` lines or load Exportify / TuneMyMusic / Soundiiz CSV exports.
- **Smart Audio Resolver & Metadata Enricher** — Automatically resolves playable previews (Local → Yandex → Spotify → Deezer → iTunes) with local disk caching, and enriches missing album art, release years, and genres.

### 🎮 All Songless.ru Modes
- **📅 Daily Challenge (Ежедневная игра)** — 5 deterministic tracks from your library every day at 00:00 MSK, streak counter, 30-day archive, and Wordle-style copyable results.
- **🎵 Playlists** — Play any imported playlist or your entire library across **5 formats**:
  - **Classic (Классика)** — Type the title with live autocomplete from your library
  - **Lite (Лайт)** — 4 multiple-choice answers
  - **Reverse (Реверс)** — Audio fragment plays backwards
  - **Emoji (Эмодзи)** — Guess from automatic or custom emoji riddles (with audio hint unlocked on stage 5)
  - **Covers (Картинки)** — Listen and pick the matching album cover from a 2×2 grid
- **🏃 Artist Marathon (Марафон)** — Guess up to 20 tracks by one favorite artist from your library.
- **🎲 Random 5 (Случайный)** — 5 random tracks filtered by genre or entire library.
- **🏆 Top-32 Tournament (Топ-32)** — Knockout bracket to listen to pairs and crown your #1 favorite track.
- **📊 Higher / Lower (Больше / Меньше)** — Guess which artist from your library has more fans on Deezer.
- **🔮 Busya (Загадай артиста — Буся)** — Think of any artist in your library; Busya asks information-gain questions to guess them!
- **⚔ Online 1v1 Duel (Онлайн Дуэль)** — Pure-Rust TCP LAN / direct-IP / Radmin / Tailscale multiplayer with **live Elo rating** (Steel → Bronze → Silver → Gold → Diamond). The host streams compressed PCM clips from their library, so the guest doesn't even need the same tracks!

### 🚀 Original Songfull Modes
- **⚡ Blitz 60s (Блиц 60 сек)** — Race the 60-second clock with speed bonus points!
- **❤ Survival (Выживание)** — Endless run with 3 hearts — how far can you go?
- **⏳ Timeline (Хронология)** — Hear a track from your library and pin its release year on the slider.
- **🎉 Party Hotseat (Вечеринка на 1 ПК)** — 2–8 players on one keyboard using buzzer keys `1`–`8`!

### ⚙ Polish & Extras
- Full **Russian & English** UI toggle
- **Hard Mode** (shorter clip stages: `0.5s → 8s` instead of `1s → 16s`)
- **Intro vs Random Middle** clip start setting
- XP, Levels, Notes (Соглы), Personal Bests, and Top-32 Hall of Fame

---

## 🛠 Building from Source

Requires Rust 1.80+ (`cargo`).

```bash
git clone https://github.com/Bitlcraft/songfull.git
cd songfull
cargo run --release
```

## 📦 Prebuilt Releases

Download the latest Windows executable from the [Releases](https://github.com/Bitlcraft/songfull/releases) page — single standalone `.exe`, no runtime dependencies!

## 📜 License

MIT
