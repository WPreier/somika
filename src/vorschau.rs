// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Kamera-Vorschau (M3-1, ab 0.2.1): Bildformat wählen, Bild in die Fläche einpassen, Zeilen
//! kopieren, Fehler verständlich benennen. Reine Rechnung ohne Windows-Code, daher unter Linux
//! getestet; Aufnahme in `win::vorschau`, Anzeige in `win::fenster`.

/// Ein Bildformat, das die Kamera anbietet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Typ {
    pub b: u32,
    pub h: u32,
    /// Bildrate als Bruch (Zähler, Nenner)
    pub rate: (u32, u32),
}

impl Typ {
    pub fn bilder_je_s(&self) -> f64 {
        if self.rate.1 == 0 {
            0.0
        } else {
            self.rate.0 as f64 / self.rate.1 as f64
        }
    }
}

/// Größte Fläche der Vorschau (docs/03: höchstens 1280 × 720).
pub const HOECHSTENS: u64 = 1280 * 720;
/// Mindestens so viele Bilder je Sekunde, sonst ruckelt die Vorschau.
pub const MINDEST_RATE: f64 = 14.5;

/// Welches Format die Vorschau nimmt: das größte bis 1280 × 720 mit mindestens 15 Bildern/s
/// (bei gleicher Größe das schnellere); gibt es keines, das kleinste. None bei leerer Liste.
pub fn typ_waehlen(typen: &[Typ]) -> Option<usize> {
    let flaeche = |t: &Typ| t.b as u64 * t.h as u64;
    let passend = typen
        .iter()
        .enumerate()
        .filter(|(_, t)| flaeche(t) > 0 && flaeche(t) <= HOECHSTENS)
        .filter(|(_, t)| t.bilder_je_s() >= MINDEST_RATE);
    let mut best: Option<(usize, &Typ)> = None;
    for (i, t) in passend {
        let besser = match best {
            None => true,
            Some((_, b)) => {
                flaeche(t) > flaeche(b)
                    || (flaeche(t) == flaeche(b) && t.bilder_je_s() > b.bilder_je_s())
            }
        };
        if besser {
            best = Some((i, t));
        }
    }
    if let Some((i, _)) = best {
        return Some(i);
    }
    typen
        .iter()
        .enumerate()
        .filter(|(_, t)| flaeche(t) > 0)
        .min_by_key(|(_, t)| flaeche(t))
        .map(|(i, _)| i)
}

/// Bild `(b, h)` mittig und unverzerrt in die Fläche `(b, h)` einpassen (Ränder bleiben frei).
/// Ergebnis: x, y, Breite, Höhe relativ zur Fläche.
pub fn einpassen(bild: (u32, u32), flaeche: (i32, i32)) -> (i32, i32, i32, i32) {
    let (fb, fh) = (flaeche.0.max(0) as i64, flaeche.1.max(0) as i64);
    let (bb, bh) = (bild.0 as i64, bild.1 as i64);
    if bb == 0 || bh == 0 || fb == 0 || fh == 0 {
        return (0, 0, 0, 0);
    }
    // so breit wie möglich; zu hoch: so hoch wie möglich
    let (b, h) = if fb * bh <= fh * bb {
        (fb, fb * bh / bb)
    } else {
        (fh * bb / bh, fh)
    };
    (
        ((fb - b) / 2) as i32,
        ((fh - h) / 2) as i32,
        b as i32,
        h as i32,
    )
}

/// Höhe der Vorschaufläche in DIP: Spaltenbreite × Seitenverhältnis, höchstens 55 % der
/// Fensterhöhe (docs/03) und höchstens `platz`.
pub fn hoehe(breite: i32, seiten: (u32, u32), fenster: i32, platz: i32) -> i32 {
    let (sb, sh) = if seiten.0 == 0 || seiten.1 == 0 {
        (16, 9)
    } else {
        seiten
    };
    let h = (breite.max(0) as i64 * sh as i64 / sb as i64) as i32;
    h.min(fenster * 55 / 100).min(platz).max(0)
}

/// Ein Bild in Zeilen von oben nach unten kopieren (32 Bit je Bildpunkt). `schritt` ist der
/// Abstand zweier Zeilen im Puffer, negativ, wenn der Puffer von unten nach oben liegt (dann
/// steht die oberste Zeile am Ende). Ergebnis false (und `ziel` leer), wenn der Puffer zu kurz
/// ist oder die Angaben nicht zusammenpassen; dann wird nichts gelesen.
/// Wie `zeilen_kopieren`, aber mit der Lage der obersten Bildzeile im Puffer (`zeile0`, so wie
/// `IMF2DBuffer2::Lock2DSize` sie meldet): Bei negativem Abstand liegt sie am Ende des Puffers, die
/// Zeilen darunter davor (Bild von unten nach oben gespeichert, üblich bei RGB, ab 0.2.2).
pub fn zeilen_ab(
    puffer: &[u8],
    zeile0: usize,
    b: u32,
    h: u32,
    schritt: i32,
    ziel: &mut Vec<u8>,
) -> bool {
    ziel.clear();
    let rueck = schritt.unsigned_abs() as usize * (h as usize).saturating_sub(1);
    let anfang = if schritt >= 0 {
        Some(zeile0)
    } else {
        zeile0.checked_sub(rueck)
    };
    match anfang {
        Some(a) if a <= puffer.len() => zeilen_kopieren(&puffer[a..], b, h, schritt, ziel),
        _ => false,
    }
}

pub fn zeilen_kopieren(quelle: &[u8], b: u32, h: u32, schritt: i32, ziel: &mut Vec<u8>) -> bool {
    ziel.clear();
    let zeile = b as usize * 4;
    let abstand = schritt.unsigned_abs() as usize;
    if b == 0 || h == 0 || abstand < zeile {
        return false;
    }
    let noetig = abstand * (h as usize - 1) + zeile;
    if quelle.len() < noetig {
        return false;
    }
    ziel.reserve(zeile * h as usize);
    for r in 0..h as usize {
        let quellzeile = if schritt >= 0 { r } else { h as usize - 1 - r };
        let a = quellzeile * abstand;
        ziel.extend_from_slice(&quelle[a..a + zeile]);
    }
    true
}

/// Verständlicher Text zu bekannten Fehlern beim Öffnen oder Lesen der Kamera.
pub fn fehlertext(hresult: u32) -> Option<&'static str> {
    match hresult {
        0x8007_0005 => Some(
            "Windows sperrt die Kamera für Desktop-Apps (Einstellungen › Datenschutz und Sicherheit › Kamera).",
        ),
        0xC00D_3EA3 | 0xC00D_4E24 => Some("Die Kamera wird gerade von einer anderen App benutzt."),
        0xC00D_3EA2 => Some("Die Kamera wurde getrennt."),
        0xC00D_3704 => {
            Some("Die Kamera startet nicht (von einer anderen App belegt oder Treiberfehler).")
        }
        _ => None,
    }
}

/// Text der Statuszeile unter der Vorschau, solange sie läuft.
pub fn status_text(t: &Typ) -> String {
    let fps = t.bilder_je_s();
    let fps = if (fps - fps.round()).abs() < 0.05 {
        format!("{}", fps.round() as u32)
    } else {
        format!("{fps:.1}").replace('.', ",")
    };
    format!("Vorschau {} × {}, {fps} Bilder/s", t.b, t.h)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(b: u32, h: u32, fps: u32) -> Typ {
        Typ {
            b,
            h,
            rate: (fps, 1),
        }
    }

    #[test]
    fn zeilen_ab_zeile0() {
        // 1 × 3 Bild, Zeilen A, B, C (je 4 Byte, Abstand 8), oben = A
        let a = [1u8; 4];
        let b = [2u8; 4];
        let c = [3u8; 4];
        let mut von_unten = Vec::new(); // Speicher: C _ B _ A
        for (z, r) in [(c, true), (b, true), (a, false)] {
            von_unten.extend_from_slice(&z);
            if r {
                von_unten.extend_from_slice(&[0; 4]);
            }
        }
        let mut ziel = Vec::new();
        assert!(zeilen_ab(&von_unten, 16, 1, 3, -8, &mut ziel));
        assert_eq!(ziel, [a, b, c].concat());
        // von oben: zeile0 = 0, Abstand positiv
        let mut von_oben = Vec::new();
        for z in [a, b, c] {
            von_oben.extend_from_slice(&z);
            von_oben.extend_from_slice(&[0; 4]);
        }
        assert!(zeilen_ab(&von_oben, 0, 1, 3, 8, &mut ziel));
        assert_eq!(ziel, [a, b, c].concat());
        // falsche Lage: nichts kopieren, kein Absturz
        assert!(!zeilen_ab(&von_unten, 8, 1, 3, -8, &mut ziel));
        assert!(!zeilen_ab(&von_oben, 40, 1, 3, 8, &mut ziel));
        assert!(ziel.is_empty());
    }

    #[test]
    fn format_waehlen() {
        // C920-ähnlich: 1080p 30, 720p 30, 720p 10 (YUY2), 640×480 30
        let l = [
            t(1920, 1080, 30),
            t(1280, 720, 10),
            t(1280, 720, 30),
            t(640, 480, 30),
        ];
        assert_eq!(typ_waehlen(&l), Some(2));
        // nur zu große oder zu langsame: kleinstes
        let l = [t(1920, 1080, 30), t(2560, 1440, 30), t(640, 480, 5)];
        assert_eq!(typ_waehlen(&l), Some(2));
        assert_eq!(typ_waehlen(&[]), None);
        assert_eq!(typ_waehlen(&[t(0, 0, 30)]), None);
        // 29,97 zählt wie 30, 15 reicht
        let ntsc = Typ {
            b: 640,
            h: 360,
            rate: (30000, 1001),
        };
        assert_eq!(typ_waehlen(&[t(320, 240, 15), ntsc]), Some(1));
        assert_eq!(
            Typ {
                rate: (30, 0),
                ..ntsc
            }
            .bilder_je_s(),
            0.0
        );
    }

    #[test]
    fn einpassen_letterbox() {
        assert_eq!(einpassen((1280, 720), (640, 360)), (0, 0, 640, 360));
        // Fläche zu hoch: oben und unten frei
        assert_eq!(einpassen((1280, 720), (640, 480)), (0, 60, 640, 360));
        // Fläche zu breit: links und rechts frei
        assert_eq!(einpassen((640, 480), (800, 300)), (200, 0, 400, 300));
        // hochkant (gedreht)
        assert_eq!(einpassen((720, 1280), (400, 400)), (87, 0, 225, 400));
        assert_eq!(einpassen((0, 720), (400, 400)), (0, 0, 0, 0));
        assert_eq!(einpassen((1280, 720), (-5, 400)), (0, 0, 0, 0));
    }

    #[test]
    fn vorschau_hoehe() {
        assert_eq!(hoehe(480, (1280, 720), 720, 1000), 270);
        assert_eq!(hoehe(480, (640, 480), 720, 1000), 360);
        // höchstens 55 % des Fensters
        assert_eq!(hoehe(800, (640, 480), 720, 1000), 396);
        // höchstens der Platz
        assert_eq!(hoehe(480, (1280, 720), 720, 100), 100);
        // unbekannt: 16:9
        assert_eq!(hoehe(320, (0, 0), 720, 1000), 180);
        assert_eq!(hoehe(320, (16, 9), 720, -4), 0);
    }

    #[test]
    fn kopieren() {
        // 2 × 2 Bildpunkte, Zeilenabstand 12 Bytes (4 Bytes Polster je Zeile)
        let mut q = vec![0u8; 24];
        q[..8].copy_from_slice(&[1; 8]);
        q[12..20].copy_from_slice(&[2; 8]);
        let mut z = Vec::new();
        assert!(zeilen_kopieren(&q, 2, 2, 12, &mut z));
        assert_eq!(z, [[1u8; 8], [2u8; 8]].concat());
        // von unten nach oben: zweite Pufferzeile ist die oberste
        assert!(zeilen_kopieren(&q, 2, 2, -12, &mut z));
        assert_eq!(z, [[2u8; 8], [1u8; 8]].concat());
        // letzte Zeile ohne Polster genügt
        assert!(zeilen_kopieren(&q[..20], 2, 2, 12, &mut z));
        // zu kurz, Abstand zu klein, leer: nichts gelesen
        assert!(!zeilen_kopieren(&q[..19], 2, 2, 12, &mut z) && z.is_empty());
        assert!(!zeilen_kopieren(&q, 2, 2, 4, &mut z));
        assert!(!zeilen_kopieren(&q, 0, 2, 12, &mut z));
        assert!(!zeilen_kopieren(&q, 2, 0, 12, &mut z));
    }

    #[test]
    fn texte() {
        assert!(fehlertext(0x8007_0005).unwrap().contains("Datenschutz"));
        assert!(fehlertext(0xC00D_3EA3).unwrap().contains("andere"));
        assert_eq!(fehlertext(0x8000_4005), None);
        assert_eq!(
            status_text(&t(1280, 720, 30)),
            "Vorschau 1280 × 720, 30 Bilder/s"
        );
        let ntsc = Typ {
            b: 640,
            h: 360,
            rate: (30000, 1001),
        };
        assert_eq!(status_text(&ntsc), "Vorschau 640 × 360, 30 Bilder/s");
        let halb = Typ {
            b: 640,
            h: 360,
            rate: (25, 2),
        };
        assert_eq!(status_text(&halb), "Vorschau 640 × 360, 12,5 Bilder/s");
    }
}
