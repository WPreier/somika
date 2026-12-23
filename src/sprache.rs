// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Sprache der Oberfläche (ab 0.4.5 Deutsch/Englisch; ab 0.4.6 die 34 wichtigsten lebendigen
//! Sprachen mit mehr als 1 Million Muttersprachlern und lateinischer Schrift, fest eingebunden).
//!
//! Jeder Text steht an der Stelle seines Gebrauchs auf Deutsch und Englisch: `t("Stumm", "Mute")`.
//! Texte mit Werten nehmen `f`, das jedes `{}` der Reihe nach durch einen Wert ersetzt. Für
//! Deutsch und Englisch liefert `t` direkt die beiden Argumente (mit handgepflegten
//! Zugriffstasten). Für die übrigen 32 Sprachen sucht `katalog::uebersetzen` den englischen Text
//! in einer sortierten Tabelle; fehlt einmal ein Eintrag, fällt somika automatisch auf **Englisch**
//! zurück.
//!
//! Die Sprache wird aus `[sprache] wahl=` in `somika.ini` (`auto` oder Sprachkürzel wie `de`,
//! `en`, `es`, `fr` …) gewählt; bei `auto` oder fehlendem Eintrag erkennt somika die
//! Anzeigesprache von Windows (`GetUserDefaultUILanguage`) und fällt für nicht enthaltene Sprachen
//! auf **Englisch** zurück. Prüfbericht, Protokoll und Kommandozeile bleiben deutsch.

mod katalog;

use core::sync::atomic::{AtomicU8, Ordering};

/// Abschnitt und Schlüssel in `somika.ini`.
pub const ABSCHNITT: &str = "sprache";
pub const SCHLUESSEL: &str = "wahl";

/// Alle 34 fest eingebundenen Oberflächensprachen (lateinische Schrift, > 1 Mio. Muttersprachler).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Sprache {
    Deutsch = 0,
    Englisch = 1,
    Afrikaans = 2,
    Albanisch = 3,
    Aserbaidschanisch = 4,
    Bosnisch = 5,
    Daenisch = 6,
    Estnisch = 7,
    Filipino = 8,
    Finnisch = 9,
    Franzoesisch = 10,
    Galicisch = 11,
    Indonesisch = 12,
    Italienisch = 13,
    Katalanisch = 14,
    Kroatisch = 15,
    Lettisch = 16,
    Litauisch = 17,
    Malaiisch = 18,
    Niederlaendisch = 19,
    Norwegisch = 20,
    Polnisch = 21,
    Portugiesisch = 22,
    Rumaenisch = 23,
    Schwedisch = 24,
    Slowakisch = 25,
    Slowenisch = 26,
    Spanisch = 27,
    Swahili = 28,
    Tschechisch = 29,
    Tuerkisch = 30,
    Ungarisch = 31,
    Usbekisch = 32,
    Vietnamesisch = 33,
}

/// Alle 34 Sprachen, alphabetisch nach ihrer Eigensprache geordnet (für das Auswahlmenü).
pub const ALLE: [Sprache; 34] = [
    Sprache::Afrikaans,
    Sprache::Aserbaidschanisch,
    Sprache::Indonesisch,
    Sprache::Malaiisch,
    Sprache::Bosnisch,
    Sprache::Katalanisch,
    Sprache::Tschechisch,
    Sprache::Daenisch,
    Sprache::Deutsch,
    Sprache::Estnisch,
    Sprache::Englisch,
    Sprache::Spanisch,
    Sprache::Filipino,
    Sprache::Franzoesisch,
    Sprache::Galicisch,
    Sprache::Kroatisch,
    Sprache::Italienisch,
    Sprache::Swahili,
    Sprache::Lettisch,
    Sprache::Litauisch,
    Sprache::Ungarisch,
    Sprache::Niederlaendisch,
    Sprache::Norwegisch,
    Sprache::Usbekisch,
    Sprache::Polnisch,
    Sprache::Portugiesisch,
    Sprache::Rumaenisch,
    Sprache::Albanisch,
    Sprache::Slowakisch,
    Sprache::Slowenisch,
    Sprache::Finnisch,
    Sprache::Schwedisch,
    Sprache::Vietnamesisch,
    Sprache::Tuerkisch,
];

impl Sprache {
    /// Sprachkürzel nach ISO 639 (für `somika.ini`, Menü und Schaltfläche).
    pub const fn code(self) -> &'static str {
        match self {
            Sprache::Deutsch => "de",
            Sprache::Englisch => "en",
            Sprache::Afrikaans => "af",
            Sprache::Albanisch => "sq",
            Sprache::Aserbaidschanisch => "az",
            Sprache::Bosnisch => "bs",
            Sprache::Daenisch => "da",
            Sprache::Estnisch => "et",
            Sprache::Filipino => "fil",
            Sprache::Finnisch => "fi",
            Sprache::Franzoesisch => "fr",
            Sprache::Galicisch => "gl",
            Sprache::Indonesisch => "id",
            Sprache::Italienisch => "it",
            Sprache::Katalanisch => "ca",
            Sprache::Kroatisch => "hr",
            Sprache::Lettisch => "lv",
            Sprache::Litauisch => "lt",
            Sprache::Malaiisch => "ms",
            Sprache::Niederlaendisch => "nl",
            Sprache::Norwegisch => "nb",
            Sprache::Polnisch => "pl",
            Sprache::Portugiesisch => "pt",
            Sprache::Rumaenisch => "ro",
            Sprache::Schwedisch => "sv",
            Sprache::Slowakisch => "sk",
            Sprache::Slowenisch => "sl",
            Sprache::Spanisch => "es",
            Sprache::Swahili => "sw",
            Sprache::Tschechisch => "cs",
            Sprache::Tuerkisch => "tr",
            Sprache::Ungarisch => "hu",
            Sprache::Usbekisch => "uz",
            Sprache::Vietnamesisch => "vi",
        }
    }

    /// Name der Sprache in ihrer eigenen Sprache (für das Auswahlmenü).
    pub const fn eigenname(self) -> &'static str {
        match self {
            Sprache::Deutsch => "Deutsch",
            Sprache::Englisch => "English",
            Sprache::Afrikaans => "Afrikaans",
            Sprache::Albanisch => "Shqip",
            Sprache::Aserbaidschanisch => "Azərbaycanca",
            Sprache::Bosnisch => "Bosanski",
            Sprache::Daenisch => "Dansk",
            Sprache::Estnisch => "Eesti",
            Sprache::Filipino => "Filipino",
            Sprache::Finnisch => "Suomi",
            Sprache::Franzoesisch => "Français",
            Sprache::Galicisch => "Galego",
            Sprache::Indonesisch => "Bahasa Indonesia",
            Sprache::Italienisch => "Italiano",
            Sprache::Katalanisch => "Català",
            Sprache::Kroatisch => "Hrvatski",
            Sprache::Lettisch => "Latviešu",
            Sprache::Litauisch => "Lietuvių",
            Sprache::Malaiisch => "Bahasa Melayu",
            Sprache::Niederlaendisch => "Nederlands",
            Sprache::Norwegisch => "Norsk",
            Sprache::Polnisch => "Polski",
            Sprache::Portugiesisch => "Português",
            Sprache::Rumaenisch => "Română",
            Sprache::Schwedisch => "Svenska",
            Sprache::Slowakisch => "Slovenčina",
            Sprache::Slowenisch => "Slovenščina",
            Sprache::Spanisch => "Español",
            Sprache::Swahili => "Kiswahili",
            Sprache::Tschechisch => "Čeština",
            Sprache::Tuerkisch => "Türkçe",
            Sprache::Ungarisch => "Magyar",
            Sprache::Usbekisch => "Oʻzbekcha",
            Sprache::Vietnamesisch => "Tiếng Việt",
        }
    }

    const fn von_u8(v: u8) -> Self {
        match v {
            0 => Sprache::Deutsch,
            1 => Sprache::Englisch,
            2 => Sprache::Afrikaans,
            3 => Sprache::Albanisch,
            4 => Sprache::Aserbaidschanisch,
            5 => Sprache::Bosnisch,
            6 => Sprache::Daenisch,
            7 => Sprache::Estnisch,
            8 => Sprache::Filipino,
            9 => Sprache::Finnisch,
            10 => Sprache::Franzoesisch,
            11 => Sprache::Galicisch,
            12 => Sprache::Indonesisch,
            13 => Sprache::Italienisch,
            14 => Sprache::Katalanisch,
            15 => Sprache::Kroatisch,
            16 => Sprache::Lettisch,
            17 => Sprache::Litauisch,
            18 => Sprache::Malaiisch,
            19 => Sprache::Niederlaendisch,
            20 => Sprache::Norwegisch,
            21 => Sprache::Polnisch,
            22 => Sprache::Portugiesisch,
            23 => Sprache::Rumaenisch,
            24 => Sprache::Schwedisch,
            25 => Sprache::Slowakisch,
            26 => Sprache::Slowenisch,
            27 => Sprache::Spanisch,
            28 => Sprache::Swahili,
            29 => Sprache::Tschechisch,
            30 => Sprache::Tuerkisch,
            31 => Sprache::Ungarisch,
            32 => Sprache::Usbekisch,
            33 => Sprache::Vietnamesisch,
            _ => Sprache::Englisch,
        }
    }
}

/// Vorgabe 0 (`Deutsch`), damit die Kommandozeile und die bestehenden Unit-Tests unverändert auf
/// Deutsch laufen; das Fenster ruft beim Start immer `setzen(waehlen(...))` auf.
static AKTUELL: AtomicU8 = AtomicU8::new(Sprache::Deutsch as u8);

/// Sprache für die ganze Oberfläche festlegen (beim Start oder beim Sprachwechsel im Menü).
pub fn setzen(s: Sprache) {
    AKTUELL.store(s as u8, Ordering::Relaxed);
}

/// Aktuell eingestellte Sprache der Oberfläche.
pub fn aktuell() -> Sprache {
    Sprache::von_u8(AKTUELL.load(Ordering::Relaxed))
}

/// Verwendet die aktuelle Sprache einen Dezimalpunkt (sonst Dezimalkomma)?
pub fn dezimalpunkt() -> bool {
    matches!(
        aktuell(),
        Sprache::Englisch | Sprache::Malaiisch | Sprache::Filipino | Sprache::Swahili
    )
}

/// Sprache aus einem Kürzel (z. B. `en`, `de`, `pt-BR`, `es_ES`, `tl`, `no`, `deutsch`, `english`).
pub fn aus_code(eintrag: &str) -> Option<Sprache> {
    let norm = eintrag.trim().to_ascii_lowercase();
    let basis = norm.split(['-', '_']).next().unwrap_or("");
    match basis {
        "de" | "deutsch" | "german" => Some(Sprache::Deutsch),
        "en" | "englisch" | "english" => Some(Sprache::Englisch),
        "af" | "afrikaans" => Some(Sprache::Afrikaans),
        "sq" | "shqip" | "albanian" => Some(Sprache::Albanisch),
        "az" | "azerbaijani" => Some(Sprache::Aserbaidschanisch),
        "bs" | "bosanski" | "bosnian" => Some(Sprache::Bosnisch),
        "da" | "dansk" | "danish" => Some(Sprache::Daenisch),
        "et" | "eesti" | "estonian" => Some(Sprache::Estnisch),
        "fil" | "tl" | "filipino" | "tagalog" => Some(Sprache::Filipino),
        "fi" | "suomi" | "finnish" => Some(Sprache::Finnisch),
        "fr" | "french" => Some(Sprache::Franzoesisch),
        "gl" | "galego" | "galician" => Some(Sprache::Galicisch),
        "id" | "in" | "indonesian" => Some(Sprache::Indonesisch),
        "it" | "italiano" | "italian" => Some(Sprache::Italienisch),
        "ca" | "catalan" => Some(Sprache::Katalanisch),
        "hr" | "hrvatski" | "croatian" => Some(Sprache::Kroatisch),
        "lv" | "latvian" => Some(Sprache::Lettisch),
        "lt" | "lithuanian" => Some(Sprache::Litauisch),
        "ms" | "malay" => Some(Sprache::Malaiisch),
        "nl" | "nederlands" | "dutch" => Some(Sprache::Niederlaendisch),
        "nb" | "nn" | "no" | "norsk" | "norwegian" => Some(Sprache::Norwegisch),
        "pl" | "polski" | "polish" => Some(Sprache::Polnisch),
        "pt" | "portuguese" => Some(Sprache::Portugiesisch),
        "ro" | "romanian" => Some(Sprache::Rumaenisch),
        "sv" | "svenska" | "swedish" => Some(Sprache::Schwedisch),
        "sk" | "slovak" => Some(Sprache::Slowakisch),
        "sl" | "slovenian" => Some(Sprache::Slowenisch),
        "es" | "spanish" => Some(Sprache::Spanisch),
        "sw" | "kiswahili" | "swahili" => Some(Sprache::Swahili),
        "cs" | "czech" => Some(Sprache::Tschechisch),
        "tr" | "turkish" => Some(Sprache::Tuerkisch),
        "hu" | "magyar" | "hungarian" => Some(Sprache::Ungarisch),
        "uz" | "uzbek" => Some(Sprache::Usbekisch),
        "vi" | "vietnamese" => Some(Sprache::Vietnamesisch),
        _ => None,
    }
}

/// Sprache aus der Windows-Sprachkennung (`LANGID` von `GetUserDefaultUILanguage`).
/// Nicht enthaltene Sprachen (oder kyrillische Varianten) fallen auf **Englisch** zurück.
pub fn aus_windows(windows: u16) -> Sprache {
    let haupt = windows & 0x03FF;
    let unter = windows >> 10;
    match haupt {
        0x03 => Sprache::Katalanisch,
        0x05 => Sprache::Tschechisch,
        0x06 => Sprache::Daenisch,
        0x07 => Sprache::Deutsch,
        0x09 => Sprache::Englisch,
        0x0A => Sprache::Spanisch,
        0x0B => Sprache::Finnisch,
        0x0C => Sprache::Franzoesisch,
        0x0E => Sprache::Ungarisch,
        0x10 => Sprache::Italienisch,
        0x13 => Sprache::Niederlaendisch,
        0x14 => Sprache::Norwegisch,
        0x15 => Sprache::Polnisch,
        0x16 => Sprache::Portugiesisch,
        0x18 => Sprache::Rumaenisch,
        // 0x1A teilen sich Kroatisch, Bosnisch und Serbisch: anhand der Untersprache trennen
        0x1A => match unter {
            0x00 | 0x01 | 0x04 => Sprache::Kroatisch,
            0x05 | 0x1A | 0x1E => Sprache::Bosnisch,
            _ => Sprache::Englisch,
        },
        0x1B => Sprache::Slowakisch,
        0x1C => Sprache::Albanisch,
        0x1D => Sprache::Schwedisch,
        0x1F => Sprache::Tuerkisch,
        0x21 => Sprache::Indonesisch,
        0x24 => Sprache::Slowenisch,
        0x25 => Sprache::Estnisch,
        0x26 => Sprache::Lettisch,
        0x27 => Sprache::Litauisch,
        0x2A => Sprache::Vietnamesisch,
        // Aserbaidschanisch: kyrillische Untersprachen (0x02, 0x1D) fallen auf Englisch zurück
        0x2C => {
            if matches!(unter, 0x02 | 0x1D) {
                Sprache::Englisch
            } else {
                Sprache::Aserbaidschanisch
            }
        }
        0x36 => Sprache::Afrikaans,
        0x3E => Sprache::Malaiisch,
        0x41 => Sprache::Swahili,
        // Usbekisch: kyrillische Untersprachen (0x02, 0x1D) fallen auf Englisch zurück
        0x43 => {
            if matches!(unter, 0x02 | 0x1D) {
                Sprache::Englisch
            } else {
                Sprache::Usbekisch
            }
        }
        0x56 => Sprache::Galicisch,
        0x64 => Sprache::Filipino,
        _ => Sprache::Englisch,
    }
}

/// Sprache aus dem Eintrag in `somika.ini` (falls vorhanden) und der Sprachkennung von Windows
/// (`LANGID`, z. B. `0x0407` Deutsch (Deutschland), `0x0C07` Deutsch (Österreich)).
/// Rückfall bei unbekannten Sprachen ist immer **Englisch**.
pub fn waehlen(eintrag: Option<&str>, windows: u16) -> Sprache {
    match eintrag.map(str::trim) {
        None | Some("") => aus_windows(windows),
        Some(w) if w.eq_ignore_ascii_case("auto") => aus_windows(windows),
        Some(w) => aus_code(w).unwrap_or(Sprache::Englisch),
    }
}

/// Text in der gewählten Sprache (mit Rückfall auf Englisch).
pub fn t(de: &'static str, en: &'static str) -> &'static str {
    match aktuell() {
        Sprache::Deutsch => de,
        Sprache::Englisch => en,
        s => katalog::uebersetzen(s, en).unwrap_or(en),
    }
}

/// Text mit Werten: jedes `{}` der Vorlage wird der Reihe nach durch einen Wert ersetzt
/// (eingesetzte Werte werden nicht noch einmal durchsucht).
pub fn f(de: &str, en: &str, werte: &[&dyn core::fmt::Display]) -> String {
    let vorlage = match aktuell() {
        Sprache::Deutsch => de,
        Sprache::Englisch => en,
        s => katalog::uebersetzen(s, en).unwrap_or(en),
    };
    einsetzen(vorlage, werte)
}

fn einsetzen(vorlage: &str, werte: &[&dyn core::fmt::Display]) -> String {
    use core::fmt::Write;
    let mut s = String::with_capacity(vorlage.len() + 16 * werte.len());
    let mut w = werte.iter();
    let mut teile = vorlage.split("{}");
    if let Some(erster) = teile.next() {
        s.push_str(erster);
    }
    for teil in teile {
        if let Some(x) = w.next() {
            let _ = write!(s, "{x}");
        }
        s.push_str(teil);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wahl() {
        assert_eq!(waehlen(None, 0x0407), Sprache::Deutsch);
        assert_eq!(waehlen(None, 0x0C07), Sprache::Deutsch);
        assert_eq!(waehlen(None, 0x0807), Sprache::Deutsch);
        assert_eq!(waehlen(None, 0x0409), Sprache::Englisch);
        assert_eq!(waehlen(None, 0x040C), Sprache::Franzoesisch);
        assert_eq!(waehlen(None, 0x0C0A), Sprache::Spanisch);
        assert_eq!(waehlen(None, 0x0416), Sprache::Portugiesisch);
        assert_eq!(waehlen(None, 0x0410), Sprache::Italienisch);
        assert_eq!(waehlen(None, 0x0413), Sprache::Niederlaendisch);
        assert_eq!(waehlen(None, 0x0415), Sprache::Polnisch);
        assert_eq!(waehlen(None, 0x0418), Sprache::Rumaenisch);
        assert_eq!(waehlen(None, 0x0405), Sprache::Tschechisch);
        assert_eq!(waehlen(None, 0x041B), Sprache::Slowakisch);
        assert_eq!(waehlen(None, 0x040E), Sprache::Ungarisch);
        assert_eq!(waehlen(None, 0x041D), Sprache::Schwedisch);
        assert_eq!(waehlen(None, 0x0406), Sprache::Daenisch);
        assert_eq!(waehlen(None, 0x0414), Sprache::Norwegisch);
        assert_eq!(waehlen(None, 0x040B), Sprache::Finnisch);
        assert_eq!(waehlen(None, 0x041A), Sprache::Kroatisch);
        assert_eq!(waehlen(None, 0x141A), Sprache::Bosnisch);
        assert_eq!(waehlen(None, 0x0C1A), Sprache::Englisch); // Serbisch (Kyrillisch) -> Fallback
        assert_eq!(waehlen(None, 0x0424), Sprache::Slowenisch);
        assert_eq!(waehlen(None, 0x041C), Sprache::Albanisch);
        assert_eq!(waehlen(None, 0x0427), Sprache::Litauisch);
        assert_eq!(waehlen(None, 0x0426), Sprache::Lettisch);
        assert_eq!(waehlen(None, 0x0425), Sprache::Estnisch);
        assert_eq!(waehlen(None, 0x0403), Sprache::Katalanisch);
        assert_eq!(waehlen(None, 0x0456), Sprache::Galicisch);
        assert_eq!(waehlen(None, 0x041F), Sprache::Tuerkisch);
        assert_eq!(waehlen(None, 0x042C), Sprache::Aserbaidschanisch);
        assert_eq!(waehlen(None, 0x082C), Sprache::Englisch); // Kyrillisch -> Fallback
        assert_eq!(waehlen(None, 0x0443), Sprache::Usbekisch);
        assert_eq!(waehlen(None, 0x0843), Sprache::Englisch); // Kyrillisch -> Fallback
        assert_eq!(waehlen(None, 0x042A), Sprache::Vietnamesisch);
        assert_eq!(waehlen(None, 0x0421), Sprache::Indonesisch);
        assert_eq!(waehlen(None, 0x043E), Sprache::Malaiisch);
        assert_eq!(waehlen(None, 0x0464), Sprache::Filipino);
        assert_eq!(waehlen(None, 0x0441), Sprache::Swahili);
        assert_eq!(waehlen(None, 0x0436), Sprache::Afrikaans);
        // Nicht-lateinische Sprachen fallen auf Englisch zurück
        assert_eq!(waehlen(None, 0x0411), Sprache::Englisch); // Japanisch
        assert_eq!(waehlen(None, 0x0401), Sprache::Englisch); // Arabisch
        assert_eq!(waehlen(None, 0x0419), Sprache::Englisch); // Russisch
        assert_eq!(waehlen(Some("auto"), 0x0407), Sprache::Deutsch);
        assert_eq!(waehlen(Some(" EN "), 0x0407), Sprache::Englisch);
        assert_eq!(waehlen(Some("de"), 0x0409), Sprache::Deutsch);
        assert_eq!(waehlen(Some("pt-BR"), 0x0409), Sprache::Portugiesisch);
        assert_eq!(waehlen(Some("tl"), 0x0409), Sprache::Filipino);
        assert_eq!(waehlen(Some("klingonisch"), 0x0407), Sprache::Englisch);
    }

    #[test]
    fn alle_sprachen_vollstaendig() {
        assert_eq!(ALLE.len(), 34);
        for (i, &s) in ALLE.iter().enumerate() {
            assert_eq!(aus_code(s.code()), Some(s), "code {}", s.code());
            assert_eq!(Sprache::von_u8(s as u8), s);
            assert!(!s.eigenname().is_empty());
            for &b in &ALLE[i + 1..] {
                assert_ne!(s, b);
                assert_ne!(s.code(), b.code());
            }
        }
    }

    #[test]
    fn katalog_vollstaendig_und_konsistent() {
        katalog::pruefen();
    }

    #[test]
    fn werte_einsetzen() {
        assert_eq!(einsetzen("a {} b {}", &[&1, &"x"]), "a 1 b x");
        // eingesetzte Werte mit {} bleiben, wie sie sind
        assert_eq!(einsetzen("{}: {}", &[&"{}", &2]), "{}: 2");
        // zu wenige Werte: Platzhalter fällt weg; zu viele: werden ignoriert
        assert_eq!(einsetzen("{} und {}", &[&"eins"]), "eins und ");
        assert_eq!(einsetzen("ohne", &[&1]), "ohne");
    }
}
