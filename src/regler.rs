// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Kamera-Regler im Fenster (M3-2, ab 0.2.3): welche Regler, Umrechnung Schieberegler ↔ Wert,
//! Anzeige mit Einheit. Ohne Windows-Code, daher auch unter Linux getestet.
//!
//! Die Werte kommen vom Treiber (`GetRange`, `Get`) und werden nie ungeprüft benutzt (R-05):
//! unsinnige Bereiche fallen weg, Schritte unter 1 gelten als 1, Werte werden in den Bereich
//! gezwungen.

use crate::steuerung::{self, KameraRegler};

/// Die Regler im Kamera-Bereich, in dieser Reihenfolge (wie die Kamera-Seite der
/// Windows-Einstellungen, ergänzt um Weißabgleich, Belichtung und Fokus).
pub const HAUPT: [&str; 5] = [
    "helligkeit",
    "kontrast",
    "weissabgleich",
    "belichtung",
    "fokus",
];

/// Die Hauptregler aus `steuerung::KAMERA_REGLER`.
pub fn haupt() -> Vec<KameraRegler> {
    HAUPT
        .iter()
        .filter_map(|s| steuerung::regler_finden(s))
        .collect()
}

/// Höchstens so viele Stellungen hat ein Schieberegler.
pub const HOECHSTENS: i64 = 10_000;

/// Ein Regler der Kamera mit Bereich und aktuellem Stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Info {
    pub regler: KameraRegler,
    pub min: i32,
    pub max: i32,
    pub schritt: i32,
    pub standard: i32,
    pub auto_moeglich: bool,
    pub wert: i32,
    pub auto: bool,
}

/// Was das Fenster am Regler ändern will (Index in der Liste der `Info`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Befehl {
    Wert(usize, i32),
    Auto(usize, bool),
    Standard(usize),
}

impl Info {
    /// Aus den Angaben des Treibers; None, wenn der Bereich nichts zum Einstellen bietet.
    pub fn neu(
        regler: KameraRegler,
        (min, max, schritt, standard): (i32, i32, i32, i32),
        auto_moeglich: bool,
        (wert, auto): (i32, bool),
    ) -> Option<Self> {
        if min >= max {
            return None;
        }
        // höchstens `HOECHSTENS` Stellungen (ein Treiber könnte den ganzen Zahlenbereich melden)
        let spanne = max as i64 - min as i64;
        let schritt = (schritt.max(1) as i64).max((spanne + HOECHSTENS - 1) / HOECHSTENS);
        let mut i = Self {
            regler,
            min,
            max,
            schritt: schritt.min(i32::MAX as i64) as i32,
            standard: 0,
            auto_moeglich,
            wert: 0,
            auto: auto && auto_moeglich,
        };
        i.standard = i.begrenzen(standard);
        i.wert = i.begrenzen(wert);
        Some(i)
    }

    /// Wert in den Bereich zwingen und auf das Raster des Treibers legen.
    pub fn begrenzen(&self, w: i32) -> i32 {
        let w = w.clamp(self.min, self.max) as i64;
        let s = self.schritt as i64;
        let pos = (w - self.min as i64 + s / 2) / s;
        (self.min as i64 + pos * s).min(self.max as i64) as i32
    }

    /// Anzahl der Stellungen des Schiebereglers minus 1 (Stellung 0 = `min`).
    pub fn stellungen(&self) -> i32 {
        ((self.max as i64 - self.min as i64) / self.schritt as i64) as i32
    }

    /// Stellung des Schiebereglers für einen Wert.
    pub fn stellung(&self, w: i32) -> i32 {
        ((self.begrenzen(w) as i64 - self.min as i64) / self.schritt as i64) as i32
    }

    /// Wert für eine Stellung des Schiebereglers.
    pub fn wert_zu(&self, stellung: i32) -> i32 {
        let p = stellung.clamp(0, self.stellungen()) as i64;
        self.begrenzen((self.min as i64 + p * self.schritt as i64) as i32)
    }

    /// Bild-auf/ab: etwa ein Zehntel des Bereichs, mindestens 1 Stellung.
    pub fn seite(&self) -> i32 {
        (self.stellungen() / 10).max(1)
    }

    /// Wert mit Einheit: Weißabgleich in Kelvin, Belichtung als Zeit (UVC: 2^Wert Sekunden,
    /// −6 = 1/64 s), sonst die Zahl.
    pub fn anzeige(&self, w: i32) -> String {
        match self.regler.schluessel {
            "weissabgleich" => format!("{w} K"),
            "belichtung" => belichtung(w),
            _ => w.to_string(),
        }
    }
}

/// Belichtungszeit zum UVC-Wert (Zweierlogarithmus der Sekunden).
pub fn belichtung(w: i32) -> String {
    if w < 0 {
        let n = 1u64 << w.unsigned_abs().min(30);
        format!("1/{n} s")
    } else {
        let n = 1u64 << (w as u32).min(30);
        format!("{n} s")
    }
}

/// Zeigen zwei Listen dieselben Regler (dann nur Werte nachführen, kein neues Layout)?
pub fn gleiche_regler(a: &[Info], b: &[Info]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            (x.regler, x.min, x.max, x.schritt, x.auto_moeglich)
                == (y.regler, y.min, y.max, y.schritt, y.auto_moeglich)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(schluessel: &str, b: (i32, i32, i32, i32), auto: bool) -> Info {
        let r = steuerung::regler_finden(schluessel).expect("Regler");
        Info::neu(r, b, auto, (b.3, auto)).expect("Bereich")
    }

    #[test]
    fn hauptregler() {
        let h = haupt();
        assert_eq!(h.len(), 5);
        assert_eq!(h[0].name, "Helligkeit");
        assert_eq!(h[4].name, "Fokus");
    }

    #[test]
    fn bereich_pruefen() {
        let r = steuerung::regler_finden("kontrast").unwrap();
        assert_eq!(Info::neu(r, (5, 5, 1, 5), false, (5, false)), None);
        assert_eq!(Info::neu(r, (9, 1, 1, 5), false, (5, false)), None);
        // Schritt 0 gilt als 1, Werte außerhalb werden begrenzt, Auto nur wenn möglich
        let i = Info::neu(r, (0, 255, 0, 400), false, (-3, true)).unwrap();
        assert_eq!((i.schritt, i.standard, i.wert, i.auto), (1, 255, 0, false));
    }

    #[test]
    fn stellungen_und_werte() {
        // Fokus der C920: 0 bis 250 in Schritten von 5
        let f = info("fokus", (0, 250, 5, 0), true);
        assert_eq!(f.stellungen(), 50);
        assert_eq!(f.stellung(125), 25);
        assert_eq!(f.wert_zu(25), 125);
        assert_eq!(f.wert_zu(99), 250);
        assert_eq!(f.begrenzen(123), 125);
        assert_eq!(f.seite(), 5);
        // Belichtung −11 bis −2
        let b = info("belichtung", (-11, -2, 1, -5), true);
        assert_eq!(b.stellungen(), 9);
        assert_eq!(b.stellung(-11), 0);
        assert_eq!(b.wert_zu(9), -2);
        assert_eq!(b.seite(), 1);
        // großer Bereich ohne Überlauf
        let g = info("helligkeit", (i32::MIN, i32::MAX, 1, 0), false);
        assert!(g.stellungen() > 0 && g.stellungen() as i64 <= HOECHSTENS);
        let oben = g.wert_zu(g.stellungen());
        assert!(oben as i64 >= i32::MAX as i64 - g.schritt as i64);
        assert_eq!(g.wert_zu(0), i32::MIN);
    }

    #[test]
    fn anzeige_mit_einheit() {
        let w = info("weissabgleich", (2000, 7500, 10, 4000), true);
        assert_eq!(w.anzeige(4000), "4000 K");
        let b = info("belichtung", (-11, -2, 1, -5), true);
        assert_eq!(b.anzeige(-6), "1/64 s");
        assert_eq!(b.anzeige(0), "1 s");
        assert_eq!(belichtung(1), "2 s");
        assert_eq!(
            info("kontrast", (0, 255, 1, 128), false).anzeige(128),
            "128"
        );
    }

    #[test]
    fn gleiche_liste() {
        let a = [info("fokus", (0, 250, 5, 0), true)];
        let mut b = a;
        b[0].wert = 50;
        assert!(gleiche_regler(&a, &b));
        b[0].max = 255;
        assert!(!gleiche_regler(&a, &b));
        assert!(!gleiche_regler(&a, &[]));
    }
}
