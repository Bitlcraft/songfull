//! Smart Emoji Riddle generator for Emoji mode:
//! - Rich RU + EN dictionary with stem/prefix matching (handles Russian declensions)
//! - Progressive hint helpers (word-length blanks, first-letter reveal)
//! - Genre/mood/era fallback so almost any track can still be played if desired

use crate::model::Track;

/// Exact word matches (short words & common concepts).
const EXACT: &[(&[&str], &str)] = &[
    (&["love", "lover", "loved", "loving"], "❤"),
    (&["heart", "hearts", "heartbreak"], "💔"),
    (&["night", "nights", "midnight", "tonight"], "🌙"),
    (&["moon", "moonlight"], "🌕"),
    (&["sun", "sunny", "sunshine", "summer", "day", "morning"], "☀"),
    (&["star", "stars", "starboy", "superstar"], "⭐"),
    (&["fire", "flame", "flames", "burn", "burning", "lit"], "🔥"),
    (&["rain", "rainy", "raining"], "🌧"),
    (&["snow", "snowing", "winter", "frost"], "❄"),
    (&["sea", "ocean", "wave", "waves", "tide"], "🌊"),
    (&["money", "cash", "dollar", "dollars", "rich", "bank", "bands", "million"], "💰"),
    (&["car", "cars", "drive", "driving", "ride", "ferrari", "porsche", "bmw", "mercedes", "lamborghini"], "🚗"),
    (&["dance", "dancing", "disco", "club", "boogie"], "💃"),
    (&["party", "vibe", "vibes", "celebrate"], "🎉"),
    (&["girl", "girls", "baby", "babe", "lady", "woman", "shawty"], "👩"),
    (&["boy", "boys", "man", "men", "guy"], "👨"),
    (&["king", "kings", "prince"], "🤴"),
    (&["queen", "queens", "princess"], "👸"),
    (&["crown", "royal"], "👑"),
    (&["eye", "eyes", "look", "looking", "see", "watch"], "👀"),
    (&["kiss", "kisses", "kissing"], "💋"),
    (&["cry", "crying", "tears", "tear", "sad", "hurt", "pain"], "😢"),
    (&["happy", "smile", "smiling", "joy", "laugh"], "😊"),
    (&["angel", "angels", "halo"], "😇"),
    (&["devil", "demon", "demons", "hell", "evil", "monster"], "😈"),
    (&["ghost", "ghosts", "phantom", "spirit"], "👻"),
    (&["dead", "death", "die", "dying", "kill", "killer", "murder", "grave"], "💀"),
    (&["time", "clock", "hours", "hour", "minute", "seconds", "wait", "waiting"], "⏰"),
    (&["phone", "call", "calling", "ring", "text", "message"], "📱"),
    (&["music", "song", "songs", "melody", "beat", "rhythm", "radio", "sing", "singing"], "🎵"),
    (&["rose", "roses", "flower", "flowers", "bloom", "blossom"], "🌹"),
    (&["home", "house", "room", "door"], "🏠"),
    (&["city", "town", "street", "streets", "downtown", "moscow", "paris", "london", "tokyo", "miami", "la"], "🏙"),
    (&["road", "highway", "way", "path", "street"], "🛣"),
    (&["sky", "cloud", "clouds", "heaven", "paradise"], "☁"),
    (&["world", "earth", "planet", "global", "universe"], "🌍"),
    (&["cat", "cats", "kitty", "pussycat"], "🐱"),
    (&["dog", "dogs", "puppy", "hound"], "🐶"),
    (&["bird", "birds", "eagle", "crow", "raven", "swan"], "🐦"),
    (&["butterfly", "butterflies"], "🦋"),
    (&["wolf", "wolves"], "🐺"),
    (&["snake", "viper", "cobra"], "🐍"),
    (&["tiger", "lion", "panther"], "🐯"),
    (&["bear", "teddy"], "🐻"),
    (&["ice", "icy", "cold", "freeze", "frozen", "chill"], "🧊"),
    (&["gun", "guns", "shoot", "shooting", "glock", "bullet", "trigger"], "🔫"),
    (&["knife", "blade", "cut", "sword"], "🔪"),
    (&["bomb", "boom", "explode", "explosion", "dynamite"], "💣"),
    (&["crazy", "insane", "mad", "psycho", "wild", "loco"], "🤪"),
    (&["sleep", "sleeping", "dream", "dreams", "dreaming", "bed", "pillow", "lullaby"], "😴"),
    (&["wine", "champagne", "drink", "drinking", "drunk", "tequila", "whiskey", "vodka", "hennessy"], "🍷"),
    (&["beer", "bar", "pub"], "🍺"),
    (&["smoke", "smoking", "cigarette", "cigarettes", "blunt", "high"], "🚬"),
    (&["candy", "sweet", "sugar", "honey", "chocolate", "cake"], "🍬"),
    (&["cherry", "cherries"], "🍒"),
    (&["apple", "peach", "mango", "lemon", "orange"], "🍎"),
    (&["strawberry", "berry"], "🍓"),
    (&["coffee", "espresso", "latte", "tea"], "☕"),
    (&["diamond", "diamonds", "crystal", "jewel", "ice", "bling"], "💎"),
    (&["gold", "golden", "trophy", "champ", "champion", "win", "winner"], "🏆"),
    (&["black", "dark", "darkness", "shadow", "shadows"], "🖤"),
    (&["white", "pure", "pearl"], "🤍"),
    (&["red", "crimson", "scarlet", "blood", "bloody"], "🔴"),
    (&["blue", "cyan", "navy", "indigo"], "🔵"),
    (&["green", "emerald"], "🟢"),
    (&["pink", "magenta", "purple", "violet"], "🌸"),
    (&["yellow", "amber", "neon"], "🟡"),
    (&["light", "lights", "blinding", "shine", "shining", "glow", "bright", "flash"], "💡"),
    (&["run", "running", "runaway", "escape", "chase", "fast", "speed"], "🏃"),
    (&["fly", "flying", "flight", "wings", "soar"], "🕊"),
    (&["plane", "airplane", "jet", "airport"], "✈"),
    (&["train", "metro", "subway"], "🚆"),
    (&["rocket", "space", "galaxy", "mars", "saturn", "cosmos", "astronaut"], "🚀"),
    (&["school", "class", "teen", "youth"], "🏫"),
    (&["friend", "friends", "homie", "bro", "brother", "sister", "crew", "gang"], "🤝"),
    (&["mama", "mom", "mother", "papa", "dad", "father", "family"], "👪"),
    (&["hand", "hands", "touch", "hold", "holding"], "✋"),
    (&["head", "mind", "brain", "think", "thinking", "memory", "memories"], "🧠"),
    (&["mirror", "reflection"], "🪞"),
    (&["key", "keys", "lock", "unlock"], "🔑"),
    (&["window", "glass"], "🪟"),
    (&["book", "story", "stories", "chapter", "page"], "📖"),
    (&["letter", "letters", "note"], "✉"),
    (&["photo", "picture", "camera", "polaroid", "frame"], "📷"),
    (&["movie", "film", "cinema", "scene", "show", "tv", "drama"], "🎬"),
    (&["game", "games", "play", "player", "level", "arcade"], "🎮"),
    (&["ring", "marry", "wedding", "bride"], "💍"),
    (&["birthday", "cake"], "🎂"),
    (&["christmas", "xmas", "santa", "holiday"], "🎄"),
    (&["robot", "cyber", "machine", "electric", "digital"], "🤖"),
    (&["alien", "ufo"], "👽"),
    (&["clown", "joker", "circus"], "🤡"),
    (&["poison", "toxic", "venom"], "☠"),
    (&["pill", "pills", "medicine", "drug", "drugs"], "💊"),
    (&["police", "cop", "cops", "siren"], "🚓"),
    (&["prison", "jail", "chains", "chain"], "⛓"),
    (&["war", "battle", "fight", "fighting", "army", "soldier"], "⚔"),
    (&["peace", "calm", "quiet", "silence", "silent"], "☮"),
    (&["hot", "heat", "sweat", "spicy"], "🥵"),
    (&["cool", "swag", "boss", "flex", "drip"], "😎"),
    (&["hello", "hi", "hey", "welcome"], "👋"),
    (&["bye", "goodbye", "farewell", "leave", "leaving", "gone"], "🚪"),
    (&["stop", "pause", "halt"], "🛑"),
    (&["one", "first", "solo", "only", "1"], "1️⃣"),
    (&["two", "second", "double", "2"], "2️⃣"),
    (&["three", "third", "3"], "3️⃣"),
    (&["seven", "7"], "7️⃣"),
    (&["hundred", "100"], "💯"),
    (&["me", "myself", "i"], "🙋"),
    (&["you", "your", "yourself"], "🫵"),
    (&["we", "us", "together"], "👫"),
    (&["alone", "lonely", "lonesome", "empty"], "🧍"),
    (&["forever", "eternal", "eternity", "always", "never", "endless", "infinity"], "♾"),
    (&["new", "fresh", "young"], "🆕"),
    (&["up", "high", "higher", "rise", "rising", "top"], "⬆"),
    (&["down", "low", "fall", "falling", "deep", "under"], "⬇"),
    (&["water", "river", "lake", "swim", "swimming", "drown", "pool"], "💧"),
    (&["tree", "trees", "forest", "woods", "jungle"], "🌲"),
    (&["mountain", "mountains", "hill", "peak"], "⛰"),
    (&["island", "beach", "sand", "tropical", "palm"], "🏝"),
    (&["magic", "spell", "witch", "wizard", "fantasy", "miracle"], "🪄"),
    (&["lie", "lies", "liar", "fake", "truth"], "🤥"),
    (&["secret", "secrets", "whisper", "mystery"], "🤫"),
    (&["thunder", "lightning", "electric", "volt", "shock"], "⚡"),
    (&["wind", "breeze", "air", "breath", "breathe"], "🌬"),
    (&["storm", "hurricane", "tornado"], "⛈"),
    (&["rainbow", "colors", "color", "colorful"], "🌈"),
    (&["spring", "bloom"], "🌱"),
    (&["autumn", "november", "october", "september"], "🍂"),
    (&["lips", "mouth", "tongue", "voice"], "👄"),
    (&["bad", "worst", "broken", "wrong"], "👎"),
    (&["good", "best", "great", "perfect", "fine"], "👍"),
    (&["sex", "sexy", "body", "skin", "desire", "lust"], "🔥"),
    (&["yes", "yeah", "ok", "okay"], "✅"),
    (&["no", "nope", "not", "none", "nothing", "zero"], "❌"),
    (&["я", "мне", "меня", "мой", "моя", "моё"], "🙋"),
    (&["ты", "тебя", "тебе", "тобой", "твой", "твоя"], "🫵"),
    (&["мы", "нас", "нам", "вместе"], "👫"),
    (&["да", "ага"], "✅"),
    (&["нет", "не", "никогда", "ничего", "ноль"], "❌"),
    (&["он", "она", "они"], "👤"),
    (&["дом", "домой", "дома"], "🏠"),
    (&["сон", "сны", "снов", "спать"], "😴"),
    (&["мир", "мира", "мире"], "🌍"),
    (&["дым", "дыма", "дыму"], "💨"),
    (&["лед", "льда", "льду"], "🧊"),
    (&["яд", "яда"], "☠"),
    (&["нож", "ножа"], "🔪"),
    (&["кот", "кота", "киса", "кошка", "котик"], "🐱"),
    (&["пес", "пса", "собака"], "🐶"),
    (&["волк", "волки", "волка"], "🐺"),
    (&["май", "июнь", "июль", "август", "лето", "летом"], "☀"),
    (&["зима", "зимы", "зимой", "январь", "февраль", "декабрь"], "❄"),
    (&["весна", "весной", "март", "апрель"], "🌱"),
    (&["осень", "осенью", "сентябрь", "октябрь", "ноябрь"], "🍂"),
    (&["сто", "100"], "💯"),
    (&["один", "одна", "раз", "первый", "первая"], "1️⃣"),
    (&["два", "две", "второй"], "2️⃣"),
    (&["три", "третий"], "3️⃣"),
    (&["пять", "5"], "5️⃣"),
    (&["семь", "7"], "7️⃣"),
];

/// Russian (and some EN) stems — matches any word starting with the prefix!
const STEMS: &[(&[&str], &str)] = &[
    (&["люб", "влюб"], "❤"),
    (&["сердц", "сердеч"], "💔"),
    (&["ноч", "полноч"], "🌙"),
    (&["лун"], "🌕"),
    (&["солнц", "солнеч", "летн"], "☀"),
    (&["звезд", "звёзд"], "⭐"),
    (&["огн", "огон", "пожар", "гор", "сгор", "плам"], "🔥"),
    (&["дожд", "ливн", "ливен"], "🌧"),
    (&["снег", "снеж", "метел", "мороз", "холод"], "❄"),
    (&["мор", "океан", "волн", "пляж"], "🌊"),
    (&["денег", "деньг", "бабк", "доллар", "рубл", "миллион", "богат"], "💰"),
    (&["машин", "тачк", "авто", "гелик", "мерс", "порш", "ламб", "бмв", "драйв"], "🚗"),
    (&["танц", "диск", "клуб"], "💃"),
    (&["вечерин", "тусов", "праздн"], "🎉"),
    (&["девоч", "девуш", "малыш", "детк", "подруг", "красот"], "👩"),
    (&["мальч", "парен", "парн", "пацан"], "👨"),
    (&["корол"], "👑"),
    (&["глаз", "взгляд", "смотр", "вид"], "👀"),
    (&["поцелу", "целу"], "💋"),
    (&["слез", "слёз", "плач", "плак", "груст", "печал", "бол", "тоск"], "😢"),
    (&["счаст", "улыб", "радост", "смех"], "😊"),
    (&["ангел"], "😇"),
    (&["демон", "дьявол", "черт", "чёрт", "бес", "адск"], "😈"),
    (&["призрак", "привиден"], "👻"),
    (&["смерт", "мертв", "умр", "умир", "уби", "труп", "могил"], "💀"),
    (&["врем", "час", "минут", "секунд", "вечн"], "⏰"),
    (&["телефон", "звон", "позвон", "гудк", "сообщен"], "📱"),
    (&["музык", "песн", "песен", "мелод", "ритм", "радио", "трек", "гитар"], "🎵"),
    (&["роз", "цвет", "букет", "ромаш", "тюльпан"], "🌹"),
    (&["город", "москв", "питер", "улиц", "двор", "район", "квартал", "проспект"], "🏙"),
    (&["дорог", "трасс", "шоссе", "путь", "пут"], "🛣"),
    (&["неб", "облак", "туч", "рай"], "☁"),
    (&["птиц", "ворон", "орел", "лебед", "чайк"], "🐦"),
    (&["бабочк"], "🦋"),
    (&["зме"], "🐍"),
    (&["тигр", "льв", "пантер"], "🐯"),
    (&["медвед", "мишк"], "🐻"),
    (&["пистолет", "ствол", "пул", "выстрел", "стрел", "автомат"], "🔫"),
    (&["бомб", "взрыв"], "💣"),
    (&["безум", "сумасшед", "псих"], "🤪"),
    (&["мечт", "засып", "просып", "подушк", "кроват", "колыбел"], "😴"),
    (&["вин", "шампан", "алкогол", "пьян", "водк", "виск", "текил", "коктейл"], "🍷"),
    (&["пив"], "🍺"),
    (&["сигарет", "кур", "пепел", "табак", "кальян"], "🚬"),
    (&["конфет", "сладк", "сахар", "шоколад", "мармелад", "морожен"], "🍬"),
    (&["вишн", "черешн"], "🍒"),
    (&["яблок", "персик", "лимон", "апельсин", "банан"], "🍎"),
    (&["клубник", "малин", "ягод"], "🍓"),
    (&["кофе", "чай"], "☕"),
    (&["бриллиант", "алмаз", "кристалл", "жемчуг"], "💎"),
    (&["золот", "чемпион", "побед"], "🏆"),
    (&["черн", "чёрн", "темн", "тёмн", "тьм", "мрак", "тен"], "🖤"),
    (&["бел", "светл"], "🤍"),
    (&["красн", "ал", "кров"], "🔴"),
    (&["син", "голуб"], "🔵"),
    (&["зелен", "зелён"], "🟢"),
    (&["розов", "фиолет", "сирен"], "🌸"),
    (&["желт", "жёлт", "неон"], "🟡"),
    (&["свет", "сия", "ярк", "вспыш", "фонар", "искр", "лампоч"], "💡"),
    (&["бег", "беж", "убег", "побег", "скорост", "быстр"], "🏃"),
    (&["лет", "полёт", "полет", "крыл", "высот"], "🕊"),
    (&["самолет", "самолёт", "аэропорт", "рейс"], "✈"),
    (&["поезд", "вагон", "вокзал", "метро"], "🚆"),
    (&["ракет", "космос", "космич", "галактик", "планет", "марс", "венер", "орбит"], "🚀"),
    (&["школ", "выпускн", "урок", "класс"], "🏫"),
    (&["друг", "друз", "брат", "сестр", "банд"], "🤝"),
    (&["мам", "пап", "сем", "родител"], "👪"),
    (&["рук", "ладон", "пальц", "обним", "объя"], "✋"),
    (&["голов", "мозг", "мысл", "памят", "забы", "помн", "вспомн"], "🧠"),
    (&["зеркал", "отражен"], "🪞"),
    (&["ключ", "замок", "двер"], "🔑"),
    (&["окн", "окон", "стекл", "витрин"], "🪟"),
    (&["книг", "истор", "сказк", "страниц", "роман"], "📖"),
    (&["письм", "писем", "конверт"], "✉"),
    (&["фото", "камер", "сним", "кадр"], "📷"),
    (&["кино", "фильм", "сериал", "сцен", "театр", "драм"], "🎬"),
    (&["игр", "игрок"], "🎮"),
    (&["кольц", "свадьб", "невест"], "💍"),
    (&["новогод", "ёлка", "елка", "рождеств"], "🎄"),
    (&["робот", "кибер", "матриц"], "🤖"),
    (&["клоун", "джокер", "цирк"], "🤡"),
    (&["таблет", "лекарств", "аптек", "доктор", "врач", "больниц"], "💊"),
    (&["полиц", "мент", "сирен", "мигалк"], "🚓"),
    (&["тюрьм", "решет", "цеп", "свобод"], "⛓"),
    (&["войн", "битв", "бой", "солдат", "арми", "побед"], "⚔"),
    (&["тишин", "тих", "молч", "покой"], "🤫"),
    (&["жар", "горяч", "зной"], "🥵"),
    (&["крут", "босс", "флекс", "стил"], "😎"),
    (&["привет", "здравств"], "👋"),
    (&["проща", "уход", "ушл", "ушел", "ушёл"], "🚪"),
    (&["стоп", "останов", "пауз"], "🛑"),
    (&["одинок", "пуст"], "🧍"),
    (&["навсегд", "всегд", "бесконеч"], "♾"),
    (&["нов", "молод", "юност"], "🆕"),
    (&["вверх", "выш", "вершин"], "⬆"),
    (&["вниз", "ниж", "пад", "глубин", "дно"], "⬇"),
    (&["вод", "рек", "озер", "плыв", "тону", "капл"], "💧"),
    (&["дерев", "лес", "тайг"], "🌲"),
    (&["гор", "скал"], "⛰"),
    (&["остров"], "🏝"),
    (&["маги", "волшеб", "ведьм", "чуд"], "🪄"),
    (&["лож", "врат", "вран", "обман", "правд"], "🤥"),
    (&["секрет", "тайн", "шепот", "шёпот"], "🤫"),
    (&["гром", "молни", "гроз", "разряд", "ток"], "⚡"),
    (&["ветер", "ветр", "воздух", "дых", "дыш", "вдох"], "🌬"),
    (&["шторм", "буря", "ураган"], "⛈"),
    (&["радуг"], "🌈"),
    (&["губ", "голос", "крик", "крич"], "👄"),
    (&["плох", "зл", "слом", "разбит"], "👎"),
    (&["хорош", "лучш", "прекрас", "идеал"], "👍"),
    (&["тел", "кож", "страст"], "🔥"),
];

fn match_word(w: &str) -> Option<&'static str> {
    if let Some((_, e)) = EXACT.iter().find(|(keys, _)| keys.iter().any(|k| *k == w)) {
        return Some(*e);
    }
    if w.chars().count() >= 3 {
        if let Some((_, e)) = STEMS.iter().find(|(stems, _)| stems.iter().any(|s| w.starts_with(s))) {
            return Some(*e);
        }
    }
    None
}

fn genre_emoji(genre: &str) -> &'static str {
    let g = genre.to_lowercase();
    if g.contains("rock") || g.contains("metal") || g.contains("punk") || g.contains("рок") {
        "🎸"
    } else if g.contains("rap") || g.contains("hip") || g.contains("рэп") {
        "🎤"
    } else if g.contains("elec") || g.contains("dance") || g.contains("house") || g.contains("edm") || g.contains("techno") {
        "🎛"
    } else if g.contains("pop") || g.contains("поп") {
        "✨"
    } else if g.contains("jazz") || g.contains("blues") || g.contains("soul") || g.contains("r&b") {
        "🎷"
    } else if g.contains("class") || g.contains("soundtrack") || g.contains("ost") {
        "🎻"
    } else if g.contains("indie") || g.contains("alt") {
        "🎧"
    } else {
        "🎵"
    }
}

/// Builds an emoji riddle from a title. Returns `Some((riddle, is_strong))`.
pub fn auto_with_quality(title: &str) -> Option<(String, bool)> {
    let norm = crate::util::normalize(title);
    let words: Vec<&str> = norm.split(' ').filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return None;
    }
    let mut out = vec![];
    let mut hits = 0usize;
    let mut content_words = 0usize;
    for w in &words {
        if let Some(e) = match_word(w) {
            out.push(e.to_string());
            hits += 1;
            content_words += 1;
        } else if w.chars().count() <= 2 {
            // Skip tiny stop-words ("in", "on", "to", "в", "на", "и", "с")
            continue;
        } else {
            out.push("❓".to_string());
            content_words += 1;
        }
    }
    if hits == 0 {
        return None;
    }
    let strong = hits >= 2 || (hits == 1 && content_words <= 2);
    Some((out.join("  "), strong))
}

/// Returns the best emoji riddle for a track:
/// 1. User-authored custom emoji
/// 2. Title-word emoji riddle (from RU+EN exact + stem dictionary)
/// 3. Fallback thematic riddle (genre + era + word-count) if the library has few exact matches
pub fn riddle(t: &Track) -> Option<String> {
    if let Some(custom) = t.emoji.as_ref().filter(|e| !e.trim().is_empty()) {
        return Some(custom.trim().to_string());
    }
    auto_with_quality(&t.title).map(|(r, _)| r)
}

/// Always produces a playable riddle (used as fallback if a playlist has too few direct matches).
pub fn riddle_or_fallback(t: &Track) -> String {
    if let Some(r) = riddle(t) {
        return r;
    }
    let mut parts = vec![];
    parts.push(t.genre.as_deref().map(genre_emoji).unwrap_or("🎵").to_string());
    if let Some(y) = t.year {
        parts.push(if y < 1990 {
            "📼"
        } else if y < 2005 {
            "💿"
        } else if y < 2015 {
            "📱"
        } else {
            "⚡"
        }
        .to_string());
    }
    // Check artist name for recognizable emoji cues
    for w in crate::util::normalize(t.main_artist()).split(' ') {
        if let Some(e) = match_word(w) {
            parts.push(e.to_string());
            break;
        }
    }
    if parts.len() < 2 {
        parts.push("❓".to_string());
    }
    parts.join("  ")
}

/// Word-length mask for progressive Emoji hints:
/// `reveal_first = false` → `_ _ _ _   _ _ _ _ _`
/// `reveal_first = true`  → `Г _ _ _ _ _   К _ _ _ _`
pub fn letter_mask(title: &str, reveal_first: bool) -> String {
    let clean: String = title
        .chars()
        .take_while(|c| *c != '(' && *c != '[')
        .collect();
    let mut words_out = vec![];
    for word in clean.split_whitespace() {
        let mut chars_out = vec![];
        let mut first = true;
        for ch in word.chars() {
            if ch.is_alphanumeric() {
                if reveal_first && first {
                    chars_out.push(ch.to_uppercase().to_string());
                } else {
                    chars_out.push("_".to_string());
                }
                first = false;
            }
        }
        if !chars_out.is_empty() {
            words_out.push(chars_out.join(" "));
        }
    }
    words_out.join("     ")
}

/// Splits an emoji riddle string into individual emoji clusters (handles keycaps, ZWJ, skin tones).
pub fn split_clusters(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in s.split_whitespace() {
        let chars: Vec<char> = part.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let mut cluster = String::new();
            cluster.push(chars[i]);
            i += 1;
            while i < chars.len() {
                let c = chars[i];
                let is_mod = matches!(c as u32, 0xFE0E | 0xFE0F | 0x20E3 | 0x1F3FB..=0x1F3FF);
                if is_mod {
                    cluster.push(c);
                    i += 1;
                } else if c == '\u{200D}' && i + 1 < chars.len() {
                    cluster.push(c);
                    cluster.push(chars[i + 1]);
                    i += 2;
                } else {
                    break;
                }
            }
            out.push(cluster);
        }
    }
    out
}

/// Twemoji 15.1 full-color 72×72 PNG URL for a single emoji cluster.
pub fn twemoji_url(cluster: &str) -> Option<String> {
    let has_zwj = cluster.contains('\u{200D}');
    let codes: Vec<String> = cluster
        .chars()
        .filter(|&c| c != '\u{FE0E}' && (has_zwj || c != '\u{FE0F}'))
        .map(|c| format!("{:x}", c as u32))
        .collect();
    if codes.is_empty() {
        return None;
    }
    Some(format!(
        "https://cdn.jsdelivr.net/gh/jdecked/twemoji@15.1.0/assets/72x72/{}.png",
        codes.join("-")
    ))
}
