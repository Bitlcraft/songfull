<div align="center">

# ♫ SONGFULL

### Вгадай трек зі **СВОЄЇ** медіатеки — на чистому Rust

[![Rust](https://img.shields.io/badge/Rust-Pure%20Rust-DEA584?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Release](https://img.shields.io/github/v/release/Bitlcraft/songfull?style=for-the-badge&color=7C5CFF&label=%D0%97%D0%B0%D0%B2%D0%B0%D0%BD%D1%82%D0%B0%D0%B6%D0%B8%D1%82%D0%B8)](https://github.com/Bitlcraft/songfull/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-2ECC71?style=for-the-badge)](../LICENSE)

[🇬🇧 English](../README.md) · [🇷🇺 Русский](README.ru.md) · **🇺🇦 Українська** · [🇩🇪 Deutsch](README.de.md) · [🇪🇸 Español](README.es.md)

---

*Натхненно [songless.ru](https://songless.ru/) — усі класичні режими плюс оригінальні формати, що працюють на твоїх улюблених треках, плейлистах і локальних файлах.*

</div>

## ✨ Основні можливості

- 🦀 **100% чистий Rust** — нативний інтерфейс (`eframe`/`egui` з векторними іконками та кольоровими Twemoji), декодування аудіо (`rodio` + `symphonia`), без Electron та WebView.
- 🎵 **Твоя музика з усіх джерел** — **SoundCloud** (без авторизації, повні MP3), **Spotify** (OAuth PKCE), **Deezer**, **Yandex Music**, **локальні папки** (`MP3`, `FLAC`, `OGG`, `WAV`, `M4A`) та **CSV/TXT-імпорт**.
- 📁 **Портативність** — усі дані, кеш і `crash.log` зберігаються у папці `songfull_data/` поруч із файлом програми.
- ⚡ **Демо-пак в один клік** — миттєво завантаж хіти (Deezer / iTunes) і протестуй усі режими.

## 🎮 Ігрові режими

### Класика Songless
- **📅 Щоденна гра (Daily)** — 5 треків дня з твоєї медіатеки, стрік, архів за 30 днів та копіювання результату.
- **🎵 Плейлисти (5 форматів)** — **Класика**, **Лайт** (4 варіанти), **Реверс** (навпаки), **Емодзі** та **Обкладинки** (2×2).
- **🏃 Марафон** — до 20 треків одного виконавця.
- **🎲 Випадкові 5** — за жанром або з усієї бази.
- **🏆 Топ-32** — турнірна сітка на вибування серед твоїх треків.
- **📊 Більше / Менше** — у кого з артистів більше фанатів у Deezer.
- **🔮 Буся** — загадай артиста зі своєї медіатеки, а Буся вгадає його за питаннями.
- **⚔ Онлайн-дуель 1v1** — TCP-мультиплеєр з рейтингом Ело та стрімінгом аудіо від хоста.

### Оригінальні режими Songfull
- **⚡ Бліц 60 с** — максимум треків за 60 секунд із бонусом за швидкість.
- **❤ Виживання** — нескінченний забіг із 3 життями.
- **⏳ Хронологія** — вгадай рік виходу треку на повзунку.
- **🎉 Вечірка (1 ПК)** — 2–8 гравців на одній клавіатурі (`1`–`8`).

## 📦 Запуск та збірка

Завантаж готовий `.exe` у [**Releases**](https://github.com/Bitlcraft/songfull/releases) або збери з вихідного коду:

```bash
git clone https://github.com/Bitlcraft/songfull.git
cd songfull
cargo run --release
```

## 📜 Ліцензія

[MIT](../LICENSE)
