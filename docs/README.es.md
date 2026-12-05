<div align="center">

# ♫ SONGFULL

### Adivina la canción desde **TU** biblioteca musical — en Rust puro

[![Rust](https://img.shields.io/badge/Rust-Pure%20Rust-DEA584?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Release](https://img.shields.io/github/v/release/Bitlcraft/songfull?style=for-the-badge&color=7C5CFF&label=Descargar)](https://github.com/Bitlcraft/songfull/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-2ECC71?style=for-the-badge)](../LICENSE)

[🇬🇧 English](../README.md) · [🇷🇺 Русский](README.ru.md) · [🇺🇦 Українська](README.uk.md) · [🇩🇪 Deutsch](README.de.md) · **🇪🇸 Español**

---

*Inspirado en [songless.ru](https://songless.ru/) — todos los modos clásicos más modos originales, funcionando con tus propias canciones, playlists y archivos locales.*

</div>

## ✨ Características principales

- 🦀 **100 % Rust puro** — Interfaz nativa (`eframe`/`egui` con iconos vectoriales y Twemoji a color), decodificación nativa (`rodio` + `symphonia`), sin Electron ni WebView.
- 🎵 **Biblioteca multifuente** — Conecta **SoundCloud** (sin registro, MP3 completos), **Spotify** (OAuth PKCE), **Yandex Music**, **Deezer**, **carpetas locales** (`MP3`, `FLAC`, `OGG`, `WAV`, `M4A`) o **archivos CSV/TXT**.
- 📁 **100 % Portátil** — Todos los datos, caché y `crash.log` se guardan junto al ejecutable en `songfull_data/`.
- ⚡ **Pack Demo en 1 clic** — Prueba todos los modos al instante (Deezer / respaldo iTunes).

## 🎮 Modos de juego

### Clásicos de Songless
- **📅 Reto Diario (Daily)** — 5 canciones al día de tu biblioteca, racha diaria, archivo de 30 días y resultados copiables.
- **🎵 Playlists (5 formatos)** — **Clásico** (búsqueda), **Lite** (4 opciones), **Reverso** (al revés), **Emoji** (acertijos) y **Portadas** (2×2).
- **🏃 Maratón de Artista** — Hasta 20 canciones de un mismo artista.
- **🎲 Aleatorio 5** — 5 canciones al azar por género o de toda tu biblioteca.
- **🏆 Torneo Top-32** — Eliminatoria directa para coronar tu canción favorita.
- **📊 Mayor / Menor** — ¿Qué artista de tu biblioteca tiene más fans en Deezer?
- **🔮 Busya** — Piensa en un artista de tu biblioteca y Busya intentará adivinarlo.
- **⚔ Duelo Online 1v1** — Multijugador TCP directo con **ranking Elo** y transmisión de audio en vivo desde el host.

### Modos originales de Songfull
- **⚡ Blitz 60s** — Adivina el máximo de canciones en 60 segundos.
- **❤ Supervivencia** — Modo infinito con 3 vidas.
- **⏳ Línea de tiempo (Año)** — Escucha la canción y acierta su año de lanzamiento.
- **🎉 Fiesta Local (Hotseat)** — 2–8 jugadores en un mismo teclado usando las teclas `1`–`8`.

## 📦 Descarga y compilación

Descarga el ejecutable listo en [**Releases**](https://github.com/Bitlcraft/songfull/releases) o compílalo desde el código fuente:

```bash
git clone https://github.com/Bitlcraft/songfull.git
cd songfull
cargo run --release
```

## 📜 Licencia

[MIT](../LICENSE)
