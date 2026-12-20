// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Pegelanzeige des Bereichs Eingabe (M2, ab 0.1.2): Spitzenwert (0 bis 1, linear wie in den
//! Windows-Einstellungen) in 20 Segmente umrechnen, langsam abklingen lassen und einfärben.
//! Reine Rechnung ohne Windows-Code, daher unter Linux getestet.

/// Anzahl der Segmente (docs/03, Abschnitt 3.2)
pub const SEGMENTE: u32 = 20;
/// Abklingen je Takt (50 ms): von voll auf null in einer Sekunde
pub const ABKLINGEN: f32 = 0.05;

/// Farbstufe eines Segments
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stufe {
    Gruen,
    Gelb,
    Rot,
}

/// Wie viele Segmente bei diesem Spitzenwert leuchten (aufgerundet: jedes Geräusch ist sichtbar).
pub fn leuchtend(spitze: f32) -> u32 {
    if !spitze.is_finite() || spitze <= 0.0 {
        return 0;
    }
    ((spitze.min(1.0) * SEGMENTE as f32).ceil() as u32).min(SEGMENTE)
}

/// Farbe des Segments `i` (0 = links): bis 70 % grün, bis 90 % gelb, darüber rot.
pub fn stufe(i: u32) -> Stufe {
    if i < SEGMENTE * 7 / 10 {
        Stufe::Gruen
    } else if i < SEGMENTE * 9 / 10 {
        Stufe::Gelb
    } else {
        Stufe::Rot
    }
}

/// Angezeigter Wert: steigt sofort, fällt um höchstens `ABKLINGEN` je Takt.
pub fn abklingen(angezeigt: f32, neu: f32) -> f32 {
    let neu = if neu.is_finite() {
        neu.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if neu >= angezeigt {
        neu
    } else {
        (angezeigt - ABKLINGEN).max(neu)
    }
}

/// Lage der Segmente in einer Breite von `breite` Pixeln mit `luecke` Pixeln Abstand:
/// (links, rechts) je Segment, lückenlos bis an den rechten Rand verteilt.
pub fn segmente(breite: i32, luecke: i32) -> Vec<(i32, i32)> {
    let n = SEGMENTE as i32;
    let nutz = (breite - luecke * (n - 1)).max(n);
    (0..n)
        .map(|i| {
            let l = i * nutz / n + i * luecke;
            let r = (i + 1) * nutz / n + i * luecke;
            (l, r)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segmente_zaehlen() {
        assert_eq!(leuchtend(0.0), 0);
        assert_eq!(leuchtend(-1.0), 0);
        assert_eq!(leuchtend(f32::NAN), 0);
        assert_eq!(leuchtend(0.001), 1);
        assert_eq!(leuchtend(0.5), 10);
        assert_eq!(leuchtend(1.0), 20);
        assert_eq!(leuchtend(3.0), 20);
    }

    #[test]
    fn farben() {
        assert_eq!(stufe(0), Stufe::Gruen);
        assert_eq!(stufe(13), Stufe::Gruen);
        assert_eq!(stufe(14), Stufe::Gelb);
        assert_eq!(stufe(17), Stufe::Gelb);
        assert_eq!(stufe(18), Stufe::Rot);
        assert_eq!(stufe(19), Stufe::Rot);
    }

    #[test]
    fn abklingen_langsam() {
        assert_eq!(abklingen(0.2, 0.8), 0.8);
        assert!((abklingen(0.8, 0.0) - 0.75).abs() < 1e-6);
        assert_eq!(abklingen(0.8, 0.79), 0.79);
        assert_eq!(abklingen(0.02, 0.0), 0.0);
        assert_eq!(abklingen(0.5, f32::NAN), 0.45);
        // nach 20 Takten ist alles aus
        let mut a = 1.0;
        for _ in 0..21 {
            a = abklingen(a, 0.0);
        }
        assert_eq!(a, 0.0);
    }

    #[test]
    fn segmente_fuellen_die_breite() {
        for breite in [120, 157, 200, 333, 800] {
            let s = segmente(breite, 2);
            assert_eq!(s.len(), 20);
            assert_eq!(s[0].0, 0);
            assert_eq!(s[19].1, breite, "{breite}");
            for w in s.windows(2) {
                assert_eq!(w[1].0 - w[0].1, 2);
                assert!(w[0].1 > w[0].0);
            }
        }
    }
}
