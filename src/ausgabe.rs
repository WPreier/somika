// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Umrechnungen für den Bereich Ausgabe (Lautstärke in Prozent, Balance). Ohne Windows-Code,
//! daher unter Linux getestet.

/// Lautstärke 0.0–1.0 → 0–100 (wie Windows: gerundet).
pub fn prozent(skalar: f32) -> i32 {
    (skalar.clamp(0.0, 1.0) * 100.0).round() as i32
}

/// 0–100 → 0.0–1.0
pub fn skalar(prozent: i32) -> f32 {
    prozent.clamp(0, 100) as f32 / 100.0
}

/// Balance −100 (nur links) … 0 (Mitte) … +100 (nur rechts) aus zwei Kanälen.
/// Der lautere Kanal bestimmt die Gesamtlautstärke; der leisere wird relativ dazu angegeben.
pub fn balance(links: f32, rechts: f32) -> i32 {
    let (l, r) = (links.max(0.0), rechts.max(0.0));
    if l <= 0.0 && r <= 0.0 {
        return 0;
    }
    if l >= r {
        // rechts leiser → Balance nach links (negativ)
        -(((1.0 - r / l) * 100.0).round() as i32)
    } else {
        ((1.0 - l / r) * 100.0).round() as i32
    }
}

/// Kanalpegel (links, rechts) für Gesamtlautstärke `gesamt` (0.0–1.0) und Balance −100…+100.
pub fn kanaele(gesamt: f32, balance: i32) -> (f32, f32) {
    let g = gesamt.clamp(0.0, 1.0);
    let b = balance.clamp(-100, 100) as f32 / 100.0;
    if b >= 0.0 {
        (g * (1.0 - b), g)
    } else {
        (g, g * (1.0 + b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prozent_und_skalar() {
        assert_eq!(prozent(0.29), 29);
        assert_eq!(prozent(1.2), 100);
        assert_eq!(prozent(-1.0), 0);
        assert_eq!(skalar(50), 0.5);
        assert_eq!(skalar(150), 1.0);
        for p in 0..=100 {
            assert_eq!(prozent(skalar(p)), p);
        }
    }

    #[test]
    fn balance_hin_und_zurueck() {
        assert_eq!(balance(0.5, 0.5), 0);
        assert_eq!(balance(0.0, 0.0), 0);
        assert_eq!(balance(1.0, 0.0), -100);
        assert_eq!(balance(0.0, 1.0), 100);
        for b in -100..=100 {
            let (l, r) = kanaele(0.8, b);
            assert_eq!(balance(l, r), b, "Balance {b}");
            assert!(
                (l.max(r) - 0.8).abs() < 1e-6,
                "Gesamtlautstärke bleibt bei {b}"
            );
        }
    }
}
