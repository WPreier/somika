// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Hell, dunkel oder Hochkontrast (M1-1, ab 0.0.18). Reine Entscheidung und Farbwerte, unter Linux
//! getestet; das Anwenden steht in `win::fenster`.
//!
//! Regeln (docs/03):
//! * **Hochkontrast** hat Vorrang: somika malt dann nichts selbst, alle Farben kommen von Windows.
//! * Sonst folgt somika der Einstellung „Standard-App-Modus“ (Einstellungen › Personalisierung ›
//!   Farben; Registry `AppsUseLightTheme`, 0 = dunkel). Fehlt der Wert: hell.
//! * Die dunklen Farben entsprechen denen von Windows 11 (Hintergrund #202020, Text #FFFFFF).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modus {
    Hell,
    Dunkel,
    Hochkontrast,
}

pub fn modus(apps_use_light_theme: Option<u32>, hochkontrast: bool) -> Modus {
    if hochkontrast {
        Modus::Hochkontrast
    } else if apps_use_light_theme == Some(0) {
        Modus::Dunkel
    } else {
        Modus::Hell
    }
}

/// Farbe als `COLORREF`-Wert (0x00BBGGRR).
pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

/// Dunkler Hintergrund (Windows 11: Fensterhintergrund im dunklen Modus)
pub const DUNKEL_HINTERGRUND: u32 = rgb(0x20, 0x20, 0x20);
/// Hintergrund der aufgeklappten Liste
pub const DUNKEL_LISTE: u32 = rgb(0x2b, 0x2b, 0x2b);
pub const DUNKEL_TEXT: u32 = rgb(0xff, 0xff, 0xff);
/// Text gesperrter Felder (Kontrast zu #202020 ≥ 4,5 : 1)
pub const DUNKEL_TEXT_GESPERRT: u32 = rgb(0x9d, 0x9d, 0x9d);

/// Farben der Pegelanzeige (ab 0.1.2): leuchtend grün, gelb, rot und das dunkle Segment, je für
/// hell und dunkel. Im Hochkontrast nimmt somika die Systemfarben (Markierung, grauer Text).
/// Leuchtende Segmente heben sich vom Hintergrund mit mindestens 3 : 1 ab (WCAG 1.4.11).
pub struct PegelFarben {
    pub gruen: u32,
    pub gelb: u32,
    pub rot: u32,
    pub aus: u32,
}

/// Hintergrund im hellen Modus (`COLOR_BTNFACE` von Windows 11)
#[cfg(test)]
pub const HELL_HINTERGRUND: u32 = rgb(0xf0, 0xf0, 0xf0);

pub const PEGEL_HELL: PegelFarben = PegelFarben {
    gruen: rgb(0x10, 0x7c, 0x10),
    gelb: rgb(0x8a, 0x5d, 0x00),
    rot: rgb(0xc4, 0x2b, 0x1c),
    aus: rgb(0xd1, 0xd1, 0xd1),
};

pub const PEGEL_DUNKEL: PegelFarben = PegelFarben {
    gruen: rgb(0x6c, 0xcb, 0x5f),
    gelb: rgb(0xfc, 0xe1, 0x00),
    rot: rgb(0xff, 0x99, 0xa4),
    aus: rgb(0x3d, 0x3d, 0x3d),
};

/// Kontrastverhältnis nach WCAG 2.x zwischen zwei `COLORREF`-Farben (Prüfung der Farbwahl).
#[cfg(test)]
pub fn kontrast(a: u32, b: u32) -> f64 {
    fn kanal(c: u32) -> f64 {
        let c = c as f64 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    fn hell(c: u32) -> f64 {
        0.2126 * kanal(c & 0xff)
            + 0.7152 * kanal((c >> 8) & 0xff)
            + 0.0722 * kanal((c >> 16) & 0xff)
    }
    let (x, y) = (hell(a), hell(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entscheidung() {
        assert_eq!(modus(Some(0), false), Modus::Dunkel);
        assert_eq!(modus(Some(1), false), Modus::Hell);
        assert_eq!(modus(None, false), Modus::Hell);
        assert_eq!(modus(Some(0), true), Modus::Hochkontrast);
    }

    #[test]
    fn farben_lesbar() {
        assert_eq!(rgb(0x12, 0x34, 0x56), 0x0056_3412);
        assert!(kontrast(DUNKEL_TEXT, DUNKEL_HINTERGRUND) >= 7.0);
        assert!(kontrast(DUNKEL_TEXT, DUNKEL_LISTE) >= 7.0);
        assert!(kontrast(DUNKEL_TEXT_GESPERRT, DUNKEL_HINTERGRUND) >= 4.5);
        assert!(kontrast(DUNKEL_TEXT_GESPERRT, DUNKEL_LISTE) >= 4.5);
    }

    #[test]
    fn pegel_sichtbar() {
        for (f, hg) in [
            (&PEGEL_HELL, HELL_HINTERGRUND),
            (&PEGEL_DUNKEL, DUNKEL_HINTERGRUND),
        ] {
            for an in [f.gruen, f.gelb, f.rot] {
                assert!(kontrast(an, hg) >= 3.0, "{an:06X} auf {hg:06X}");
                assert!(kontrast(an, f.aus) >= 2.5, "{an:06X} neben {:06X}", f.aus);
            }
        }
    }
}
