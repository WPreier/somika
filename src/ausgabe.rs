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

/// Testton (M1-3, ab 0.0.17): Sinus 440 Hz, −12 dBFS, 1 Sekunde, mit 10 ms Ein- und Ausblenden.
/// Bei zwei und mehr Kanälen erst 0,5 s nur links (Kanal 1), dann 0,5 s nur rechts (Kanal 2),
/// damit man die Seiten hört; weitere Kanäle bleiben still. Ergebnis verschränkt (Bild für Bild).
pub const TESTTON_HZ: f32 = 440.0;
const TESTTON_PEGEL: f32 = 0.25;

pub fn testton(rate: u32, kanaele: u16) -> Vec<f32> {
    let rate = rate.clamp(8_000, 768_000);
    let n = kanaele.max(1) as usize;
    let bilder = rate as usize; // 1 s
    let haelfte = bilder / 2;
    let blende = (rate as usize / 100).max(1); // 10 ms
    let mut v = vec![0.0f32; bilder * n];
    for i in 0..bilder {
        // Hüllkurve je Abschnitt (bei Stereo zwei Abschnitte, sonst einer)
        let (start, ende) = if n >= 2 {
            if i < haelfte {
                (0, haelfte)
            } else {
                (haelfte, bilder)
            }
        } else {
            (0, bilder)
        };
        let hk = ((i - start).min(ende - 1 - i) as f32 / blende as f32).min(1.0);
        let w = (2.0 * core::f32::consts::PI * TESTTON_HZ * i as f32 / rate as f32).sin()
            * TESTTON_PEGEL
            * hk;
        if n >= 2 {
            v[i * n + usize::from(i >= haelfte)] = w;
        } else {
            v[i] = w;
        }
    }
    v
}

/// Wie die Abtastwerte im Puffer des Geräts liegen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Abtastart {
    Gleitkomma32,
    Ganzzahl16,
    Ganzzahl24,
    Ganzzahl32,
}

impl Abtastart {
    /// Aus Bits je Wert (Container) und Gleitkomma; andere Formate werden nicht unterstützt.
    pub fn aus(bits: u16, gleitkomma: bool) -> Option<Self> {
        match (bits, gleitkomma) {
            (32, true) => Some(Self::Gleitkomma32),
            (16, false) => Some(Self::Ganzzahl16),
            (24, false) => Some(Self::Ganzzahl24),
            (32, false) => Some(Self::Ganzzahl32),
            _ => None,
        }
    }

    pub fn bytes(self) -> usize {
        match self {
            Self::Ganzzahl16 => 2,
            Self::Ganzzahl24 => 3,
            _ => 4,
        }
    }
}

/// Werte −1.0…1.0 in Bytes (Little Endian) der Abtastart wandeln.
pub fn in_bytes(werte: &[f32], art: Abtastart) -> Vec<u8> {
    let mut b = Vec::with_capacity(werte.len() * art.bytes());
    for &w in werte {
        let w = w.clamp(-1.0, 1.0);
        match art {
            Abtastart::Gleitkomma32 => b.extend_from_slice(&w.to_le_bytes()),
            Abtastart::Ganzzahl16 => {
                b.extend_from_slice(&((w * i16::MAX as f32).round() as i16).to_le_bytes())
            }
            Abtastart::Ganzzahl24 => {
                let z = (w * 8_388_607.0).round() as i32;
                b.extend_from_slice(&z.to_le_bytes()[..3]);
            }
            Abtastart::Ganzzahl32 => {
                b.extend_from_slice(&((w as f64 * i32::MAX as f64).round() as i32).to_le_bytes())
            }
        }
    }
    b
}

/// Bauart eines Ausgabegeräts (`EndpointFormFactor`) ist Kopfhörer (3) oder Headset (5): Beim
/// „Mikrofon anhören“ droht dann keine Rückkopplung (M2-3, ab 0.1.8).
pub fn kopfhoerer(bauform: u32) -> bool {
    matches!(bauform, 3 | 5)
}

/// „Mikrofon anhören“: höchstens so viele Bilder (Abtastwerte je Kanal) warten im Puffer der
/// Wiedergabe, 60 ms; was darüber hinaus kommt, wird verworfen, damit die Verzögerung nicht wächst
/// (Aufnahme und Wiedergabe laufen mit leicht verschiedenen Uhren).
pub fn anhoeren_vorrat(abtastrate: u32) -> u32 {
    abtastrate.clamp(8_000, 384_000) * 6 / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anhoeren() {
        assert!(kopfhoerer(3) && kopfhoerer(5));
        assert!(!kopfhoerer(1) && !kopfhoerer(0) && !kopfhoerer(10));
        assert_eq!(anhoeren_vorrat(48_000), 2_880);
        assert_eq!(anhoeren_vorrat(16_000), 960);
        assert_eq!(anhoeren_vorrat(0), 480);
    }

    #[test]
    fn testton_stereo_erst_links_dann_rechts() {
        let t = testton(48_000, 2);
        assert_eq!(t.len(), 96_000);
        let (links, rechts): (Vec<f32>, Vec<f32>) = t.chunks(2).map(|b| (b[0], b[1])).unzip();
        assert!(links[..24_000].iter().any(|w| w.abs() > 0.2));
        assert!(links[24_000..].iter().all(|w| *w == 0.0));
        assert!(rechts[..24_000].iter().all(|w| *w == 0.0));
        assert!(rechts[24_000..].iter().any(|w| w.abs() > 0.2));
        assert!(t.iter().all(|w| w.abs() <= 0.25 + 1e-6));
        // sanfter Anfang und sanftes Ende (kein Knacken)
        assert!(links[0].abs() < 1e-6 && rechts[47_999].abs() < 0.01);
        // 5.1: Kanäle 3–6 bleiben still
        let t6 = testton(44_100, 6);
        assert!(t6.chunks(6).all(|b| b[2..].iter().all(|w| *w == 0.0)));
        // Mono: ein Abschnitt über die ganze Sekunde
        let m = testton(16_000, 1);
        assert_eq!(m.len(), 16_000);
        assert!(m[7_900..8_100].iter().any(|w| w.abs() > 0.2));
    }

    #[test]
    fn abtastarten() {
        assert_eq!(Abtastart::aus(32, true), Some(Abtastart::Gleitkomma32));
        assert_eq!(Abtastart::aus(24, false), Some(Abtastart::Ganzzahl24));
        assert_eq!(Abtastart::aus(64, true), None);
        assert_eq!(Abtastart::aus(8, false), None);
        assert_eq!(
            in_bytes(&[1.0, -1.0], Abtastart::Ganzzahl16),
            [0xff, 0x7f, 0x01, 0x80]
        );
        assert_eq!(in_bytes(&[1.0], Abtastart::Ganzzahl24), [0xff, 0xff, 0x7f]);
        assert_eq!(in_bytes(&[-1.0], Abtastart::Ganzzahl24), [0x01, 0x00, 0x80]);
        assert_eq!(
            in_bytes(&[0.5], Abtastart::Gleitkomma32),
            0.5f32.to_le_bytes()
        );
        assert_eq!(
            in_bytes(&[2.0], Abtastart::Ganzzahl32),
            i32::MAX.to_le_bytes()
        );
    }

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
