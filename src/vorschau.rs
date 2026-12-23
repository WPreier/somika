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
/// Größte Fläche, solange das große Kamerafenster offen und größer als 1280 × 720 ist (ab 0.4.2).
pub const HOECHSTENS_GROSS: u64 = 1920 * 1080;

/// Braucht ein Fenster mit dieser Bildfläche (Pixel) mehr als 1280 × 720?
pub fn gross_noetig(b: i32, h: i32) -> bool {
    b > 1280 || h > 720
}

/// Drittel-Raster über dem Bild `(x, y, b, h)`: zwei senkrechte und zwei waagrechte Linien als
/// `(x1, y1, x2, y2)`.
pub fn raster(x: i32, y: i32, b: i32, h: i32) -> [(i32, i32, i32, i32); 4] {
    let (b3, h3) = (b / 3, h / 3);
    [
        (x + b3, y, x + b3, y + h),
        (x + b - b3, y, x + b - b3, y + h),
        (x, y + h3, x + b, y + h3),
        (x, y + h - h3, x + b, y + h - h3),
    ]
}
/// Mindestens so viele Bilder je Sekunde, sonst ruckelt die Vorschau.
pub const MINDEST_RATE: f64 = 14.5;

/// Welches Format die Vorschau nimmt: das größte bis zur Fläche `hoechstens` (`HOECHSTENS` oder
/// `HOECHSTENS_GROSS`) mit mindestens 15 Bildern/s (bei gleicher Größe das schnellere); gibt es
/// keines, das kleinste. None bei leerer Liste.
pub fn typ_waehlen(typen: &[Typ], hoechstens: u64) -> Option<usize> {
    let flaeche = |t: &Typ| t.b as u64 * t.h as u64;
    let passend = typen
        .iter()
        .enumerate()
        .filter(|(_, t)| flaeche(t) > 0 && flaeche(t) <= hoechstens)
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

/// Größte Seite eines Bildes, das die Vorschau annimmt (Befund M3-B1, Audit 0.3.0): Größe und
/// Daten kommen vom Treiber; darüber zählt ein Bild als ungültig und wird nicht gemalt (GDI rechnet
/// mit `i32`).
pub const MAX_SEITE: u32 = 16_384;

/// Passen Größe und Daten eines Bildes (32 Bit je Bildpunkt) zusammen?
pub fn groesse_ok(b: u32, h: u32, laenge: usize) -> bool {
    b > 0 && h > 0 && b <= MAX_SEITE && h <= MAX_SEITE && laenge == b as usize * h as usize * 4
}

/// Bildgröße nach dem Drehen um `grad` (0, 90, 180, 270; bei 90 und 270 sind Breite und Höhe
/// vertauscht). Andere Werte zählen als 0.
pub fn gedreht(b: u32, h: u32, grad: u32) -> (u32, u32) {
    match grad {
        90 | 270 => (h, b),
        _ => (b, h),
    }
}

/// Wie weit die Vorschau ein Bild drehen muss, damit es aufrecht steht, aus
/// `MF_MT_VIDEO_ROTATION` (Microsoft: Drehung des Bilds gegen den Uhrzeigersinn, nur 0, 90, 180
/// und 270). Ergebnis im Uhrzeigersinn; unbekannte Werte: 0 (nicht drehen).
pub fn aufrichten(rotation: u32) -> u32 {
    match rotation {
        90 => 90,
        180 => 180,
        270 => 270,
        _ => 0,
    }
}

/// Bild (32 Bit je Bildpunkt, Zeilen von oben nach unten, ohne Lücken) um `grad` im
/// Uhrzeigersinn drehen (ab 0.2.7, M3-4). Ergebnis: neue Breite und Höhe; `ziel` bleibt leer, wenn
/// die Daten nicht zur Größe passen.
pub fn drehen(quelle: &[u8], b: u32, h: u32, grad: u32, ziel: &mut Vec<u8>) -> (u32, u32) {
    ziel.clear();
    let (nb, nh) = gedreht(b, h, grad);
    let (bu, hu) = (b as usize, h as usize);
    if quelle.len() != bu * hu * 4 || bu == 0 || hu == 0 {
        return (nb, nh);
    }
    if !matches!(grad, 90 | 180 | 270) {
        ziel.extend_from_slice(quelle);
        return (nb, nh);
    }
    ziel.resize(quelle.len(), 0);
    let nbu = nb as usize;
    for y in 0..hu {
        for x in 0..bu {
            // Zielpunkt von (x, y) bei Drehung im Uhrzeigersinn
            let (zx, zy) = match grad {
                90 => (hu - 1 - y, x),
                180 => (bu - 1 - x, hu - 1 - y),
                _ => (y, bu - 1 - x),
            };
            let q = (y * bu + x) * 4;
            let z = (zy * nbu + zx) * 4;
            ziel[z..z + 4].copy_from_slice(&quelle[q..q + 4]);
        }
    }
    (nb, nh)
}

/// HRESULT, wenn die Kamera innerhalb des Zeitlimits kein Bild liefert (`ERROR_TIMEOUT`).
pub const KEINE_BILDER: u32 = 0x8007_05B4;

/// `ERROR_NOT_FOUND`: so scheitert das Öffnen der Kamera, wenn somika vom Netz gestartet
/// wurde (W-43, 21.12.2026: UNC-Pfad und verbundenes Laufwerk).
pub const NICHT_GEFUNDEN: u32 = 0x8007_0490;

/// Hinweis, wenn die Kamera bei einem Start vom Netz nicht aufgeht.
pub const VOM_NETZ: &str = "Windows öffnet die Kamera nicht für Programme, die von einer Netzwerkfreigabe \
oder einem Netzlaufwerk gestartet werden. Bitte somika auf diesen PC kopieren und von dort starten.";

pub const VOM_NETZ_EN: &str = "Windows does not open the camera for programs started from a network share \
or a network drive. Please copy somika to this PC and start it from there.";

/// `VOM_NETZ` in der Sprache der Oberfläche.
pub fn vom_netz() -> &'static str {
    crate::sprache::t(VOM_NETZ, VOM_NETZ_EN)
}

/// Kurzform für die Statuszeile; der ganze Hinweis steht im Tooltip.
pub const VOM_NETZ_KURZ: &str = "Vom Netz gestartet: keine Kamera. somika auf diesen PC kopieren.";
pub const VOM_NETZ_KURZ_EN: &str = "Started from the network: no camera. Copy somika to this PC.";

/// `VOM_NETZ_KURZ` in der Sprache der Oberfläche.
pub fn vom_netz_kurz() -> &'static str {
    crate::sprache::t(VOM_NETZ_KURZ, VOM_NETZ_KURZ_EN)
}

/// Woher die exe gestartet wurde, nach ihrem Pfad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ort {
    /// `\\server\freigabe\…` oder `\\?\UNC\…`.
    Freigabe,
    /// Laufwerksbuchstabe; ob er ein Netzlaufwerk ist, fragt der Windows-Teil.
    Laufwerk(char),
    /// Alles andere (z. B. `\\?\Volume{…}`).
    Anders,
}

/// Pfad der exe einordnen (reine Funktion).
pub fn ort(pfad: &str) -> Ort {
    let ohne = pfad.strip_prefix(r"\\?\").unwrap_or(pfad);
    let ist_lang = ohne.len() != pfad.len();
    if ist_lang
        && ohne
            .get(..4)
            .is_some_and(|k| k.eq_ignore_ascii_case(r"UNC\"))
    {
        return Ort::Freigabe;
    }
    let mut z = ohne.chars();
    match (z.next(), z.next()) {
        (Some(b), Some(':')) if b.is_ascii_alphabetic() => Ort::Laufwerk(b.to_ascii_uppercase()),
        _ if !ist_lang && pfad.starts_with(r"\\") && !pfad.starts_with(r"\\.\") => Ort::Freigabe,
        _ => Ort::Anders,
    }
}

/// Verständlicher Text zu bekannten Fehlern beim Öffnen oder Lesen der Kamera.
pub fn fehlertext(hresult: u32) -> Option<&'static str> {
    use crate::sprache::t;
    match hresult {
        0x8007_0005 => Some(t(
            "Windows sperrt die Kamera für Desktop-Apps (Einstellungen › Datenschutz und Sicherheit › Kamera).",
            "Windows blocks the camera for desktop apps (Settings › Privacy & security › Camera).",
        )),
        0xC00D_3EA3 | 0xC00D_4E24 => Some(t(
            "Die Kamera wird gerade von einer anderen App benutzt.",
            "The camera is being used by another app.",
        )),
        0xC00D_3EA2 => Some(t(
            "Die Kamera wurde getrennt.",
            "The camera was disconnected.",
        )),
        0xC00D_3704 => Some(t(
            "Die Kamera startet nicht (von einer anderen App belegt oder Treiberfehler).",
            "The camera does not start (used by another app or a driver error).",
        )),
        KEINE_BILDER => Some(t(
            "Die Kamera liefert keine Bilder. Kamera abziehen und wieder anstecken, dann „Vorschau starten“.",
            "The camera delivers no pictures. Unplug the camera and plug it in again, then “Start preview”.",
        )),
        _ => None,
    }
}

/// Text der Statuszeile unter der Vorschau, solange sie läuft.
pub fn status_text(t: &Typ, grad: u32) -> String {
    let fps = t.bilder_je_s();
    let en = crate::sprache::englisch();
    let fps = if (fps - fps.round()).abs() < 0.05 {
        format!("{}", fps.round() as u32)
    } else if en {
        format!("{fps:.1}")
    } else {
        format!("{fps:.1}").replace('.', ",")
    };
    let drehung = match (matches!(grad, 90 | 180 | 270), en) {
        (false, _) => String::new(),
        (true, false) => format!(", um {grad}° gedreht"),
        (true, true) => format!(", rotated by {grad}°"),
    };
    if en {
        format!("Preview {} × {}, {fps} fps{drehung}", t.b, t.h)
    } else {
        format!("Vorschau {} × {}, {fps} Bilder/s{drehung}", t.b, t.h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bild 3 × 2 mit Bildpunkten 1..6 (je ein Byte gesetzt, Rest 0).
    fn klein() -> Vec<u8> {
        (1..=6u8).flat_map(|v| [v, 0, 0, 0]).collect()
    }

    fn werte(p: &[u8]) -> Vec<u8> {
        p.chunks(4).map(|c| c[0]).collect()
    }

    #[test]
    fn drehen_um_alle_winkel() {
        // 1 2 3
        // 4 5 6
        let mut z = Vec::new();
        assert_eq!(drehen(&klein(), 3, 2, 0, &mut z), (3, 2));
        assert_eq!(werte(&z), [1, 2, 3, 4, 5, 6]);
        // im Uhrzeigersinn: 4 1 / 5 2 / 6 3
        assert_eq!(drehen(&klein(), 3, 2, 90, &mut z), (2, 3));
        assert_eq!(werte(&z), [4, 1, 5, 2, 6, 3]);
        assert_eq!(drehen(&klein(), 3, 2, 180, &mut z), (3, 2));
        assert_eq!(werte(&z), [6, 5, 4, 3, 2, 1]);
        // 3 6 / 2 5 / 1 4
        assert_eq!(drehen(&klein(), 3, 2, 270, &mut z), (2, 3));
        assert_eq!(werte(&z), [3, 6, 2, 5, 1, 4]);
        // viermal 90° ergibt das Ausgangsbild
        let mut a = klein();
        let (mut b, mut h) = (3, 2);
        for _ in 0..4 {
            (b, h) = drehen(&a.clone(), b, h, 90, &mut a);
        }
        assert_eq!((b, h, werte(&a)), (3, 2, vec![1, 2, 3, 4, 5, 6]));
    }

    #[test]
    fn groesse_begrenzt() {
        assert!(groesse_ok(1280, 720, 1280 * 720 * 4));
        assert!(!groesse_ok(1280, 720, 1280 * 720 * 4 - 1));
        assert!(!groesse_ok(0, 720, 0));
        assert!(!groesse_ok(MAX_SEITE + 1, 1, (MAX_SEITE as usize + 1) * 4));
        assert!(groesse_ok(MAX_SEITE, 1, MAX_SEITE as usize * 4));
    }

    #[test]
    fn drehen_prueft_die_groesse() {
        let mut z = vec![9];
        drehen(&klein()[..20], 3, 2, 90, &mut z);
        assert!(z.is_empty());
        drehen(&[], 0, 0, 90, &mut z);
        assert!(z.is_empty());
        assert_eq!(gedreht(1280, 720, 270), (720, 1280));
        assert_eq!(gedreht(1280, 720, 45), (1280, 720));
        assert_eq!(aufrichten(90), 90);
        assert_eq!(aufrichten(7), 0);
        assert!(fehlertext(KEINE_BILDER).unwrap().contains("keine Bilder"));
    }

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
        assert_eq!(typ_waehlen(&l, HOECHSTENS), Some(2));
        // nur zu große oder zu langsame: kleinstes
        let l = [t(1920, 1080, 30), t(2560, 1440, 30), t(640, 480, 5)];
        assert_eq!(typ_waehlen(&l, HOECHSTENS), Some(2));
        assert_eq!(typ_waehlen(&[], HOECHSTENS), None);
        assert_eq!(typ_waehlen(&[t(0, 0, 30)], HOECHSTENS), None);
        // 29,97 zählt wie 30, 15 reicht
        let ntsc = Typ {
            b: 640,
            h: 360,
            rate: (30000, 1001),
        };
        assert_eq!(typ_waehlen(&[t(320, 240, 15), ntsc], HOECHSTENS), Some(1));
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
    fn format_gross() {
        // großes Fenster: 1080p mit 30 Bildern/s; 4K bleibt draußen
        let l = [
            t(3840, 2160, 30),
            t(1920, 1080, 30),
            t(1280, 720, 30),
            t(640, 480, 30),
        ];
        assert_eq!(typ_waehlen(&l, HOECHSTENS_GROSS), Some(1));
        assert_eq!(typ_waehlen(&l, HOECHSTENS), Some(2));
        // 1080p nur mit 5 Bildern/s (YUY2 über USB 2): dann 720p
        let l = [t(1920, 1080, 5), t(1280, 720, 30)];
        assert_eq!(typ_waehlen(&l, HOECHSTENS_GROSS), Some(1));
        assert!(!gross_noetig(1280, 720));
        assert!(gross_noetig(1281, 600));
        assert!(gross_noetig(800, 721));
    }

    #[test]
    fn raster_drittel() {
        assert_eq!(
            raster(10, 20, 300, 90),
            [
                (110, 20, 110, 110),
                (210, 20, 210, 110),
                (10, 50, 310, 50),
                (10, 80, 310, 80)
            ]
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
    }

    #[test]
    fn ort_der_exe() {
        assert_eq!(ort(r"\\pc2\tools\somika.exe"), Ort::Freigabe);
        assert_eq!(ort(r"\\?\UNC\pc2\tools\somika.exe"), Ort::Freigabe);
        assert_eq!(ort(r"\\?\unc\pc2\t\somika.exe"), Ort::Freigabe);
        assert_eq!(ort(r"z:\somika.exe"), Ort::Laufwerk('Z'));
        assert_eq!(ort(r"\\?\C:\Tools\somika.exe"), Ort::Laufwerk('C'));
        assert_eq!(ort(r"\\.\pipe\x"), Ort::Anders);
        assert_eq!(ort(r"\\?\Volume{1}\somika.exe"), Ort::Anders);
        assert_eq!(ort(""), Ort::Anders);
        assert!(VOM_NETZ.contains("kopieren") && VOM_NETZ_KURZ.contains("kopieren"));
        assert!(VOM_NETZ_KURZ.chars().count() <= 70);
        assert_eq!(
            status_text(&t(1280, 720, 30), 0),
            "Vorschau 1280 × 720, 30 Bilder/s"
        );
        let ntsc = Typ {
            b: 640,
            h: 360,
            rate: (30000, 1001),
        };
        assert_eq!(status_text(&ntsc, 0), "Vorschau 640 × 360, 30 Bilder/s");
        let halb = Typ {
            b: 640,
            h: 360,
            rate: (25, 2),
        };
        assert_eq!(status_text(&halb, 0), "Vorschau 640 × 360, 12,5 Bilder/s");
        assert_eq!(
            status_text(&halb, 90),
            "Vorschau 640 × 360, 12,5 Bilder/s, um 90° gedreht"
        );
    }
}
