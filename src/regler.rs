// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Kamera-Regler im Fenster (M3-2, ab 0.2.3): welche Regler, Umrechnung Schieberegler ↔ Wert,
//! Anzeige mit Einheit. Ohne Windows-Code, daher auch unter Linux getestet.
//!
//! Ab 0.2.4 (M3-3) auch die **weiteren Regler** (aufklappbar), Schalter für Regler mit dem
//! Bereich 0–1 (Gegenlicht, Farbe ein) und die Auswahl für die Netzfrequenz. Ab 0.2.8 sind
//! Schwenken und Neigen nie gesperrt (Kameras mit Motor, W-41); `hinweis` erklärt im Tooltip.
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

/// Die Hauptregler aus `steuerung::KAMERA_REGLER` (für die Tests).
#[cfg(test)]
pub fn haupt() -> Vec<KameraRegler> {
    HAUPT
        .iter()
        .filter_map(|s| steuerung::regler_finden(s))
        .collect()
}

/// Die weiteren Regler (unter „Weitere Regler“), in dieser Reihenfolge: erst Bild, dann Optik.
pub const WEITERE: [&str; 13] = [
    "saettigung",
    "schaerfe",
    "gamma",
    "farbton",
    "verstaerkung",
    "gegenlicht",
    "netzfrequenz",
    "farbe",
    "zoom",
    "schwenken",
    "neigen",
    "drehen",
    "blende",
];

/// Alle Regler des Kamera-Bereichs: erst die Hauptregler, dann die weiteren.
pub fn alle() -> Vec<KameraRegler> {
    HAUPT
        .iter()
        .chain(WEITERE.iter())
        .filter_map(|s| steuerung::regler_finden(s))
        .collect()
}

/// Wie ein Regler bedient wird.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Art {
    /// Schieberegler mit Wert
    Regler,
    /// Kontrollkästchen (Bereich genau 0 bis 1)
    Schalter,
    /// Auswahlliste (Netzfrequenz)
    Auswahl,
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
    pub fn art(&self) -> Art {
        if self.regler.schluessel == "netzfrequenz" {
            Art::Auswahl
        } else if (self.min, self.max) == (0, 1) {
            Art::Schalter
        } else {
            Art::Regler
        }
    }

    /// Gehört zu den Hauptreglern (immer sichtbar)?
    pub fn ist_haupt(&self) -> bool {
        HAUPT.contains(&self.regler.schluessel)
    }

    /// Einträge der Auswahl (Wert, Text) im Bereich des Treibers. Netzfrequenz nach UVC:
    /// 0 = aus, 1 = 50 Hz, 2 = 60 Hz, 3 = automatisch; höchstens 8 Einträge.
    pub fn auswahl(&self) -> Vec<(i32, String)> {
        (self.min..=self.max)
            .step_by(self.schritt.max(1) as usize)
            .take(8)
            .map(|w| {
                let t = match (self.regler.schluessel, w) {
                    ("netzfrequenz", 0) => "Aus".to_string(),
                    ("netzfrequenz", 1) => "50 Hz (Europa)".to_string(),
                    ("netzfrequenz", 2) => "60 Hz (Amerika)".to_string(),
                    ("netzfrequenz", 3) => "Automatisch".to_string(),
                    _ => format!("Wert {w}"),
                };
                (w, t)
            })
            .collect()
    }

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

/// Zusatz im Tooltip für Regler, die je nach Kamera anders oder gar nicht wirken. Bis 0.2.7 waren
/// Schwenken und Neigen ohne Zoom gesperrt (Befund W-12, C920: Schwenken ist dort digital); bei
/// Kameras mit Motor wie der OBSBOT Tiny 2 wirken sie aber auch ohne Zoom (W-41), daher ab 0.2.8
/// nur noch ein Hinweis.
pub fn hinweis(schluessel: &str) -> &'static str {
    match schluessel {
        "schwenken" | "neigen" => " Bei Kameras ohne Motor wirkt es nur, wenn hineingezoomt ist.",
        "drehen" => {
            " Manche Kameras melden diesen Regler, ohne das Bild zu drehen (z. B. Kameras mit Schwenk-Neige-Motor ohne Drehachse)."
        }
        _ => "",
    }
}

/// Ein Wert, den somika beim Frame Server als Standard für alle Apps speichert (ab 0.3.1, M4-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vorgabe {
    pub regler: KameraRegler,
    pub wert: i32,
    /// „Auto“ speichern statt des Werts
    pub auto: bool,
}

/// Was „Für alle Apps speichern“ schreibt: jeder Regler der Kamera mit seinem jetzigen Wert (in
/// den Bereich des Treibers gezwungen, R-05), Regler mit „Auto“ als Automatik. Wie in den
/// Windows-Einstellungen gilt das danach in jeder App, die die Kamera öffnet.
pub fn vorgaben(liste: &[Info]) -> Vec<Vorgabe> {
    liste
        .iter()
        .map(|i| Vorgabe {
            regler: i.regler,
            wert: i.begrenzen(i.wert),
            auto: i.auto_moeglich && i.auto,
        })
        .collect()
}

/// Ergebnis von „Für alle Apps speichern“: gespeicherte Vorgaben und abgelehnte mit Fehlercode.
pub type Gespeichert = (Vec<Vorgabe>, Vec<(Vorgabe, u32)>);

/// Meldung nach „Für alle Apps speichern“: wie viele gespeichert, welche abgelehnt (mit
/// Fehlercode, „Auto“ dazugeschrieben, weil der Frame Server manche Automatik nicht annimmt).
pub fn speicher_text(kamera: &str, gut: usize, abgelehnt: &[(Vorgabe, u32)]) -> String {
    let mut t = format!("{kamera}: {gut} Werte als Standard für alle Apps gespeichert.");
    if !abgelehnt.is_empty() {
        let namen: Vec<String> = abgelehnt
            .iter()
            .map(|(v, code)| {
                let auto = if v.auto { " (Auto)" } else { "" };
                format!("{}{auto} 0x{code:08X}", v.regler.name)
            })
            .collect();
        t.push_str(&format!(" Nicht angenommen: {}.", namen.join(", ")));
    }
    t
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
    fn alle_regler() {
        let a = alle();
        assert_eq!(a.len(), 18);
        assert_eq!(a[..5], haupt()[..]);
        assert_eq!(a[5].name, "Sättigung");
        // jeder Regler aus steuerung genau einmal
        for r in steuerung::KAMERA_REGLER {
            assert_eq!(a.iter().filter(|x| **x == r).count(), 1, "{}", r.name);
        }
    }

    #[test]
    fn arten() {
        assert_eq!(info("gegenlicht", (0, 1, 1, 0), false).art(), Art::Schalter);
        assert_eq!(info("farbe", (0, 1, 1, 1), false).art(), Art::Schalter);
        // Gegenlicht mit größerem Bereich bleibt ein Regler
        assert_eq!(info("gegenlicht", (0, 2, 1, 0), false).art(), Art::Regler);
        let n = info("netzfrequenz", (1, 2, 1, 2), false);
        assert_eq!(n.art(), Art::Auswahl);
        assert_eq!(
            n.auswahl(),
            [
                (1, "50 Hz (Europa)".to_string()),
                (2, "60 Hz (Amerika)".to_string())
            ]
        );
        assert_eq!(info("netzfrequenz", (0, 3, 1, 1), false).auswahl().len(), 4);
        assert!(info("helligkeit", (0, 255, 1, 128), false).ist_haupt());
        assert!(!n.ist_haupt());
    }

    #[test]
    fn vorgaben_aus_dem_stand() {
        let mut l = vec![
            info("helligkeit", (0, 255, 1, 128), false),
            info("fokus", (0, 250, 5, 0), true),
            info("weissabgleich", (2000, 6500, 1, 4000), true),
        ];
        l[0].wert = 300; // Treiber meldet Unsinn: wird begrenzt
        l[1].wert = 42;
        l[1].auto = false;
        l[2].auto = true;
        let v = vorgaben(&l);
        assert_eq!(v.len(), 3);
        assert_eq!(
            (v[0].regler.schluessel, v[0].wert, v[0].auto),
            ("helligkeit", 255, false)
        );
        assert_eq!((v[1].wert, v[1].auto), (40, false));
        assert!(v[2].auto);
        // Auto ohne Fähigkeit zählt nicht
        l[0].auto = true;
        assert!(!vorgaben(&l)[0].auto);
        assert!(vorgaben(&[]).is_empty());
    }

    #[test]
    fn text_nach_dem_speichern() {
        let l = [
            info("helligkeit", (0, 255, 1, 128), false),
            info("weissabgleich", (2000, 6500, 1, 4000), true),
        ];
        let mut v = vorgaben(&l);
        v[1].auto = true;
        assert_eq!(
            speicher_text("C920", 9, &[]),
            "C920: 9 Werte als Standard für alle Apps gespeichert."
        );
        assert_eq!(
            speicher_text("C920", 8, &[(v[1], 0x8007_000D)]),
            "C920: 8 Werte als Standard für alle Apps gespeichert. Nicht angenommen: \
             Weißabgleich (Auto) 0x8007000D."
        );
    }

    #[test]
    fn hinweise() {
        assert!(hinweis("schwenken").contains("ohne Motor"));
        assert_eq!(hinweis("neigen"), hinweis("schwenken"));
        assert!(hinweis("drehen").contains("ohne das Bild zu drehen"));
        assert_eq!(hinweis("zoom"), "");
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
