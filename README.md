<div align="center">

# ♫ SONGFULL

### Guess the song from **YOUR** music library — in pure Rust

[![Rust](https://img.shields.io/badge/Rust-Pure%20Rust-DEA584?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Release](https://img.shields.io/github/v/release/Bitlcraft/songfull?style=for-the-badge&color=7C5CFF&label=Download)](https://github.com/Bitlcraft/songfull/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-2ECC71?style=for-the-badge)](LICENSE)
[![Platform](https://img.shields.io/badge/Releases-Windows%20%7C%20Linux%20%7C%20macOS-1F2937?style=for-the-badge)](https://github.com/Bitlcraft/songfull/releases)
[![Build](https://img.shields.io/github/actions/workflow/status/Bitlcraft/songfull/release.yml?style=for-the-badge&label=CI%20Build)](https://github.com/Bitlcraft/songfull/actions)

**🇬🇧 English** · [🇷🇺 Русский](docs/README.ru.md) · [🇺🇦 Українська](docs/README.uk.md) · [🇩🇪 Deutsch](docs/README.de.md) · [🇪🇸 Español](docs/README.es.md)

---

*Inspired by [songless.ru](https://songless.ru/) — every classic mode plus brand-new original modes, powered by your own liked songs, playlists, and local music files.*

</div>

## ✨ Why Songfull?

Most music quizzes force you to play with generic top-40 pools. **Songfull flips the script**: connect your own music library and play every single mode with the tracks *you* actually listen to.

- 🦀 **100% Pure Rust** — Native GPU-accelerated UI (`eframe`/`egui` with custom animated widgets, vector icons & full-color Twemoji), native audio decoding (`rodio` + `symphonia`), zero Electron, zero WebView.
- 🎵 **Multi-Source Library** — Mix tracks from **Yandex Music**, **SoundCloud**, **Spotify**, **Deezer**, **local audio folders**, and **CSV/TXT exports** into one unified library.
- 📁 **100% Portable** — All settings, library, cache, and `crash.log` live in `songfull_data/` right next to the executable.
- 🌐 **System Proxy Ready** — Automatically picks up Windows system proxy (Clash/v2ray/VPN) & `HTTP_PROXY`/`HTTPS_PROXY`.
- ⚡ **Instant Demo Pack** — Try every mode in 2 seconds with a 1-click Demo Pack (Deezer Top → Deezer Chart → iTunes Hits fallback).
- 🌍 **Bilingual UI** — Switch between **Russian** and **English** right in the top bar.

---

## 🔌 Supported Music Sources

| Source | What's Imported | Audio Playback | Auth |
| :--- | :--- | :--- | :--- |
| **Yandex Music** | Liked tracks, playlists, album/artist/playlist links | **Real full MP3 intros** | OAuth token (1-click link) |
| **SoundCloud** | Playlists/sets, user likes & uploads, single tracks, short links | **Real full MP3 intros** | **No auth needed** |
| **Spotify** | Liked songs, Top tracks, private & collaborative playlists | Preview / smart fallback | Built-in OAuth PKCE |
| **Deezer** | User favorites, playlists, albums, artist top tracks | 30s previews | **No auth needed** |
| **Local Folder** | `MP3`, `FLAC`, `OGG`, `WAV`, `M4A`, `AAC` + embedded covers | **100% offline real intros** | None |
| **CSV / TXT** | Apple Music, YouTube Music, VK, Exportify, TuneMyMusic | Smart Deezer / iTunes match | None |

> [!TIP]
> **Smart Resolver & Enricher:** Missing album art, release years, or genres? Hit **✨ Enrich** in the Library tab to automatically fill metadata via Deezer & iTunes for Cover and Timeline modes.

---

## 🎮 Game Modes

### 🏆 Songless Classics
| Mode | Description |
| :--- | :--- |
| **📅 Daily Challenge** | 5 deterministic tracks from your library every day at `00:00 MSK`. Includes streak tracking, a **30-day archive**, and Wordle-style copyable results. |
| **🎵 Playlists (5 Formats)** | Play any playlist or your whole library in **Classic** (autocomplete search), **Lite** (4 choices), **Reverse** (backwards audio), **Emoji** (auto & custom emoji riddles), or **Covers** (2×2 album art grid). |
| **🏃 Artist Marathon** | Guess up to 20 tracks from a single favorite artist in your library. |
| **🎲 Random 5** | 5 random tracks filtered by genre or from your entire collection. |
| **🏆 Top-32 Tournament** | Listen to head-to-head pairs in a knockout bracket and crown your #1 track. |
| **📊 Higher / Lower** | Guess which artist from your library has more fans on Deezer. |
| **🔮 Busya** | Think of any artist in your library — Busya asks smart questions to guess who it is! |
| **⚔ Online 1v1 Duel** | Direct TCP multiplayer (LAN / Radmin / Tailscale / IP) with **Elo rating** (`Steel → Diamond`). The host streams compressed PCM clips directly to the guest — **guests don't need the host's library!** |

### 🚀 Original Songfull Modes
| Mode | Description |
| :--- | :--- |
| **⚡ Blitz 60s** | Race against a 60-second clock — one try per track, faster answers earn bonus points. |
| **❤ Survival** | Endless run with 3 hearts — how long can your streak last? |
| **⏳ Timeline (Year)** | Listen to a track from your library and pin its exact release year on the slider. |
| **🎉 Party Hotseat** | 2–8 players on one PC using keyboard buzzers (`1`–`8`) with a live scoreboard! |

---

## 📦 Download & Quick Start

1. Download the latest standalone Windows executable from [**GitHub Releases**](https://github.com/Bitlcraft/songfull/releases).
2. Run `songfull.exe` — no installation required.
3. Click **⚡ Load Demo Pack** on the Home screen to try it immediately, or open **🎶 Library** to connect Yandex Music, Spotify, Deezer, or a local music folder.

---

## 🛠 Building from Source

Requires [Rust](https://rustup.rs/) 1.80+.

```bash
git clone https://github.com/Bitlcraft/songfull.git
cd songfull
cargo run --release
```

### Project Structure

```text
src/
├── main.rs          # Native window entry point
├── app.rs           # Application state, navigation, background jobs
├── game.rs          # Core Heardle/Songless guess engine (Classic/Lite/Reverse/Emoji/Cover)
├── minigames.rs     # Higher/Lower, Top-32 bracket, Busya AI, Timeline Year
├── party.rs         # 2–8 player Hotseat Party mode
├── net.rs           # Pure-Rust TCP 1v1 Duel protocol & PCM audio streaming + Elo
├── audio.rs         # Rodio/Symphonia clip decoder, reverse DSP, player
├── resolver.rs      # Multi-source audio resolver & disk cache
├── emoji.rs         # Automatic RU/EN emoji riddle generator
├── providers/       # Yandex Music, Spotify PKCE, Deezer, iTunes, Local tags, CSV/TXT
└── ui/              # Dark-themed egui screens
```

---

## 📜 License

Released under the [MIT License](LICENSE).
