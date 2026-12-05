<div align="center">

# ♫ SONGFULL

### Errate Songs aus **DEINER** eigenen Musikbibliothek — in reinem Rust

[![Rust](https://img.shields.io/badge/Rust-Pure%20Rust-DEA584?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Release](https://img.shields.io/github/v/release/Bitlcraft/songfull?style=for-the-badge&color=7C5CFF&label=Download)](https://github.com/Bitlcraft/songfull/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-2ECC71?style=for-the-badge)](../LICENSE)

[🇬🇧 English](../README.md) · [🇷🇺 Русский](README.ru.md) · [🇺🇦 Українська](README.uk.md) · **🇩🇪 Deutsch** · [🇪🇸 Español](README.es.md)

---

*Inspiriert von [songless.ru](https://songless.ru/) — alle klassischen Modi plus brandneue Spielmodi, angetrieben von deinen Lieblingssongs, Playlists und lokalen Audiodateien.*

</div>

## ✨ Highlights

- 🦀 **100 % reines Rust** — Native GUI (`eframe`/`egui` mit Vektor-Icons & farbigen Twemoji), Audiodecodierung (`rodio` + `symphonia`), kein Electron, kein WebView.
- 🎵 **Multi-Quellen-Bibliothek** — Verbinde **SoundCloud** (ohne Login, volle MP3s), **Spotify** (OAuth PKCE), **Yandex Music**, **Deezer**, **lokale Musikordner** (`MP3`, `FLAC`, `OGG`, `WAV`, `M4A`) oder **CSV/TXT-Exporte**.
- 📁 **Portabel** — Alle Daten, Cache & `crash.log` liegen direkt neben der App in `songfull_data/`.
- ⚡ **Demo-Paket mit 1 Klick** — Teste alle Modi sofort (Deezer / iTunes Fallback).

## 🎮 Spielmodi

### Songless-Klassiker
- **📅 Tägliche Challenge (Daily)** — 5 Tracks pro Tag aus deiner Bibliothek, Streak-Zähler, 30-Tage-Archiv & teilbare Ergebnisse.
- **🎵 Playlists (5 Formate)** — **Klassik** (Suche), **Lite** (4 Antworten), **Reverse** (rückwärts), **Emoji** (Rätsel) & **Cover** (2×2-Auswahl).
- **🏃 Künstler-Marathon** — Bis zu 20 Tracks deines Lieblingskünstlers.
- **🎲 Zufall 5** — 5 zufällige Tracks nach Genre oder aus der gesamten Sammlung.
- **🏆 Top-32-Turnier** — K.-o.-Bracket für deine Lieblingstracks.
- **📊 Höher / Niedriger** — Welcher Künstler hat mehr Deezer-Fans?
- **🔮 Busya** — Denke an einen Künstler aus deiner Bibliothek — Busya errät ihn!
- **⚔ Online 1v1 Duell** — Direktes TCP-Multiplayer-Duell mit **Elo-Wertung** & Audio-Streaming vom Host.

### Originale Songfull-Modi
- **⚡ Blitz 60s** — So viele Tracks wie möglich in 60 Sekunden.
- **❤ Überleben** — Endlosmodus mit 3 Leben.
- **⏳ Zeitstrahl (Jahr)** — Errate das Erscheinungsjahr per Schieberegler.
- **🎉 Party-Hotseat** — 2–8 Spieler an einer Tastatur mit Buzzer-Tasten (`1`–`8`).

## 📦 Download & Kompilieren

Lade die fertige Windows-Datei unter [**Releases**](https://github.com/Bitlcraft/songfull/releases) herunter oder kompiliere selbst:

```bash
git clone https://github.com/Bitlcraft/songfull.git
cd songfull
cargo run --release
```

## 📜 Lizenz

[MIT](../LICENSE)
