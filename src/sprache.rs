// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Sprache der Oberfläche (ab 0.4.5, M5-4): Deutsch oder Englisch.
//!
//! Jeder Text steht an der Stelle, an der er gebraucht wird, in beiden Sprachen: `t("Stumm",
//! "Mute")`. Texte mit Werten nehmen `f`, das jedes `{}` der Reihe nach durch einen Wert ersetzt.
//! So bleibt jede Übersetzung neben dem deutschen Text sichtbar, und es gibt keine Tabelle, die
//! auseinanderlaufen kann. Gewählt wird einmal beim Start: nach `[sprache] wahl=` in
//! `somika.ini` (`de`, `en`, `auto`), bei `auto` nach der Anzeigesprache von Windows (Deutsch,
//! wenn Windows deutsch ist, sonst Englisch). Prüfbericht, Protokoll und Kommandozeile bleiben
//! deutsch.

use core::sync::atomic::{AtomicBool, Ordering};

/// Abschnitt und Schlüssel in `somika.ini`.
pub const ABSCHNITT: &str = "sprache";
pub const SCHLUESSEL: &str = "wahl";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sprache {
    Deutsch,
    Englisch,
}

static ENGLISCH: AtomicBool = AtomicBool::new(false);

/// Sprache für die ganze Oberfläche festlegen (einmal beim Start).
pub fn setzen(s: Sprache) {
    ENGLISCH.store(s == Sprache::Englisch, Ordering::Relaxed);
}

pub fn englisch() -> bool {
    ENGLISCH.load(Ordering::Relaxed)
}

/// Sprache aus dem Eintrag in `somika.ini` (falls vorhanden) und der Sprachkennung von Windows
/// (`LANGID`, z. B. 0x0407 Deutsch (Deutschland), 0x0C07 Deutsch (Österreich)).
pub fn waehlen(eintrag: Option<&str>, windows: u16) -> Sprache {
    match eintrag.map(|e| e.trim().to_ascii_lowercase()).as_deref() {
        Some("de" | "deutsch") => Sprache::Deutsch,
        Some("en" | "englisch" | "english") => Sprache::Englisch,
        // Hauptsprache LANG_GERMAN = 0x07 (die unteren 10 Bit)
        _ if windows & 0x3FF == 0x07 => Sprache::Deutsch,
        _ => Sprache::Englisch,
    }
}

/// Text in der gewählten Sprache.
pub fn t(de: &'static str, en: &'static str) -> &'static str {
    if englisch() { en } else { de }
}

/// Text mit Werten: jedes `{}` der Vorlage wird der Reihe nach durch einen Wert ersetzt
/// (eingesetzte Werte werden nicht noch einmal durchsucht).
pub fn f(de: &str, en: &str, werte: &[&dyn core::fmt::Display]) -> String {
    einsetzen(if englisch() { en } else { de }, werte)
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
        assert_eq!(waehlen(None, 0x040C), Sprache::Englisch);
        assert_eq!(waehlen(Some("auto"), 0x0407), Sprache::Deutsch);
        assert_eq!(waehlen(Some(" EN "), 0x0407), Sprache::Englisch);
        assert_eq!(waehlen(Some("de"), 0x0409), Sprache::Deutsch);
        assert_eq!(waehlen(Some("klingonisch"), 0x0409), Sprache::Englisch);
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
