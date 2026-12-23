// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Mikrofonverstärkung (M2-2, ab 0.1.4): welcher Teil der Audio-Topologie die „Verstärkung“
//! (englisch „Microphone Boost“) ist, und wie der Regler in Dezibel umgerechnet wird.
//! Reine Rechnung ohne Windows-Code, daher unter Linux getestet; das Lesen der Topologie steht in
//! `win::topologie`.
//!
//! Windows zeigt die Verstärkung unter Weitere Sound-Einstellungen › Aufnahme › Eigenschaften ›
//! Pegel. Sie ist ein Lautstärke-Knoten (`KSNODETYPE_VOLUME` mit `IAudioVolumeLevel`) im Treiber,
//! zusätzlich zur normalen Lautstärke. Die Namen vergibt der Treiber; es gibt keinen festen Typ.

/// Ein Lautstärke-Teil der Topologie, wie ihn `win::topologie` findet.
#[derive(Debug, Clone, PartialEq)]
pub struct Teil {
    /// Name vom Treiber, z. B. „Microphone Boost“
    pub name: String,
    /// Bereich in dB: (kleinster, größter, Schritt)
    pub bereich: (f32, f32, f32),
    /// Schritte vom Endpunkt aus (0 = gleich am Endpunkt)
    pub abstand: u32,
}

/// Höchstens so viele Reglerstellungen (bei sehr feinen Schritten wird gröber gerastert).
pub const STELLUNGEN_MAX: i32 = 200;

fn heisst_verstaerkung(name: &str) -> bool {
    let n = name.to_lowercase();
    ["boost", "verstärk", "verstaerk", "amplif"]
        .iter()
        .any(|w| n.contains(w))
}

fn gleich(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

/// Den Teil wählen, der die Verstärkung ist (Index in `teile`), oder keinen.
///
/// 1. Ein Teil, dessen Name nach Verstärkung klingt („Boost“, „Verstärkung“, „Amplifier“).
/// 2. Sonst ein Teil, der nur anhebt (kleinster Wert ≥ 0 dB, größter ≥ 6 dB) und **nicht** den
///    Bereich der normalen Lautstärke `endpunkt` hat (manche USB-Mikrofone wie die Logitech C920
///    haben als normale Lautstärke +14 bis +44 dB, W-08).
///
/// Bei mehreren Treffern gewinnt der nächste am Endpunkt.
pub fn waehlen(teile: &[Teil], endpunkt: Option<(f32, f32)>) -> Option<usize> {
    let gueltig = |t: &Teil| {
        let (min, max, schritt) = t.bereich;
        min.is_finite() && max.is_finite() && max > min && schritt >= 0.0
    };
    let naechster = |pruefen: &dyn Fn(&Teil) -> bool| {
        teile
            .iter()
            .enumerate()
            .filter(|(_, t)| gueltig(t) && pruefen(t))
            .min_by_key(|(_, t)| t.abstand)
            .map(|(i, _)| i)
    };
    naechster(&|t| heisst_verstaerkung(&t.name)).or_else(|| {
        naechster(&|t| {
            let (min, max, _) = t.bereich;
            let wie_endpunkt = endpunkt.is_some_and(|(a, b)| gleich(a, min) && gleich(b, max));
            min >= -0.01 && max >= 6.0 && !wie_endpunkt
        })
    })
}

/// Raster des Reglers: (Anzahl Stellungen − 1, Schritt in dB).
pub fn raster(bereich: (f32, f32, f32)) -> (i32, f32) {
    let (min, max, schritt) = bereich;
    let spanne = (max - min).max(0.0);
    if spanne == 0.0 {
        return (0, 1.0);
    }
    let schritt = if schritt > 0.0 { schritt } else { spanne };
    let n = (spanne / schritt).round() as i32;
    if n > STELLUNGEN_MAX {
        (STELLUNGEN_MAX, spanne / STELLUNGEN_MAX as f32)
    } else {
        (n.max(1), spanne / n.max(1) as f32)
    }
}

/// Reglerstellung zu dB.
pub fn db(bereich: (f32, f32, f32), stellung: i32) -> f32 {
    let (n, schritt) = raster(bereich);
    (bereich.0 + stellung.clamp(0, n) as f32 * schritt).clamp(bereich.0, bereich.1)
}

/// dB zur nächsten Reglerstellung.
pub fn stellung(bereich: (f32, f32, f32), db: f32) -> i32 {
    let (n, schritt) = raster(bereich);
    if !db.is_finite() {
        return 0;
    }
    (((db - bereich.0) / schritt).round() as i32).clamp(0, n)
}

/// Anzeige wie in Windows: „+10 dB“, „0 dB“, „+7,5 dB“.
pub fn text(db: f32) -> String {
    let db = if gleich(db, 0.0) { 0.0 } else { db };
    let ganz = (db - db.round()).abs() < 0.05;
    let zahl = if ganz {
        format!("{:.0}", db.round())
    } else {
        let z = format!("{db:.1}");
        if crate::sprache::dezimalpunkt() {
            z
        } else {
            z.replace('.', ",")
        }
    };
    if db > 0.0 {
        format!("+{zahl} dB")
    } else {
        format!("{zahl} dB")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(name: &str, min: f32, max: f32, schritt: f32, abstand: u32) -> Teil {
        Teil {
            name: name.into(),
            bereich: (min, max, schritt),
            abstand,
        }
    }

    #[test]
    fn nach_namen() {
        let teile = [
            t("Volume", -17.25, 30.0, 0.75, 0),
            t("Microphone Boost", 0.0, 30.0, 10.0, 1),
        ];
        assert_eq!(waehlen(&teile, Some((-17.25, 30.0))), Some(1));
        let de = [t("Mikrofonverstärkung", 0.0, 20.0, 10.0, 2)];
        assert_eq!(waehlen(&de, None), Some(0));
    }

    #[test]
    fn nach_bereich() {
        // Realtek ohne sprechenden Namen: zweiter Knoten hebt nur an
        let teile = [
            t("Volume", -17.25, 30.0, 0.75, 0),
            t("Volume", 0.0, 30.0, 10.0, 2),
        ];
        assert_eq!(waehlen(&teile, Some((-17.25, 30.0))), Some(1));
    }

    #[test]
    fn c920_hat_keine_verstaerkung() {
        // W-08: normale Lautstärke +14 bis +44 dB, kein weiterer Knoten
        let teile = [t("Mic Volume", 14.0, 44.0, 1.0, 0)];
        assert_eq!(waehlen(&teile, Some((14.0, 44.0))), None);
        assert_eq!(waehlen(&[], None), None);
    }

    #[test]
    fn unsinnige_bereiche() {
        let teile = [
            t("Boost", 10.0, 10.0, 1.0, 0),
            t("Boost", f32::NAN, 10.0, 1.0, 0),
            t("Volume", -10.0, 3.0, 1.0, 0),
        ];
        assert_eq!(waehlen(&teile, None), None);
    }

    #[test]
    fn naechster_gewinnt() {
        let teile = [
            t("Boost B", 0.0, 20.0, 10.0, 3),
            t("Boost A", 0.0, 30.0, 10.0, 1),
        ];
        assert_eq!(waehlen(&teile, None), Some(1));
    }

    #[test]
    fn regler() {
        let b = (0.0, 30.0, 10.0);
        assert_eq!(raster(b), (3, 10.0));
        assert_eq!(db(b, 2), 20.0);
        assert_eq!(db(b, 9), 30.0);
        assert_eq!(stellung(b, 14.0), 1);
        assert_eq!(stellung(b, 16.0), 2);
        assert_eq!(stellung(b, -5.0), 0);
        // sehr fein: auf 200 Stellungen begrenzt
        let f = (-10.0, 30.0, 0.01);
        assert_eq!(raster(f).0, STELLUNGEN_MAX);
        assert!((db(f, 200) - 30.0).abs() < 1e-4);
        assert_eq!(stellung(f, db(f, 57)), 57);
        // kein Schritt angegeben
        assert_eq!(raster((0.0, 12.0, 0.0)), (1, 12.0));
        assert_eq!(raster((5.0, 5.0, 1.0)), (0, 1.0));
    }

    #[test]
    fn anzeige() {
        assert_eq!(text(10.0), "+10 dB");
        assert_eq!(text(0.0), "0 dB");
        assert_eq!(text(-0.001), "0 dB");
        assert_eq!(text(7.5), "+7,5 dB");
        assert_eq!(text(-6.0), "-6 dB");
    }
}
