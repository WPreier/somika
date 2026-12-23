// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Namen und Werte für die Schreibversuche M0-4 (Kamera-Standardwerte) und M0-5
//! (Monoaudio, Ducking). Ohne Windows-Code, daher auch unter Linux getestet.

/// Zu welchem Eigenschaftssatz ein Kamera-Regler gehört.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gruppe {
    /// `PROPSETID_VIDCAP_VIDEOPROCAMP` / `IAMVideoProcAmp`
    Bild,
    /// `PROPSETID_VIDCAP_CAMERACONTROL` / `IAMCameraControl`
    Kamera,
    /// Erweiterte Steuerung (`KSPROPERTYSETID_ExtendedCameraControl` /
    /// `IMFExtendedCameraController`, ab 0.3.6): Kennung = `KSPROPERTY_CAMERACONTROL_EXTENDED_*`,
    /// Wert = Schalter-Bits. Nur im Fenster, nicht auf der Kommandozeile und nicht beim Frame Server.
    Erweitert,
}

/// Kamera-Regler: Name auf der Kommandozeile, Gruppe, Kennung (`KSPROPERTY_VIDEOPROCAMP_*`
/// bzw. `KSPROPERTY_CAMERACONTROL_*`), Anzeigename.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KameraRegler {
    pub schluessel: &'static str,
    pub gruppe: Gruppe,
    pub id: u32,
    pub name: &'static str,
}

impl KameraRegler {
    /// Name in der Sprache der Oberfläche (ab 0.4.5). `name` bleibt deutsch: Er ist auch der
    /// Name auf der Kommandozeile (`kamera-standard 1 Helligkeit 160`).
    pub fn anzeige_name(&self) -> &'static str {
        let en = match self.schluessel {
            "helligkeit" => "Brightness",
            "kontrast" => "Contrast",
            "farbton" => "Hue",
            "saettigung" => "Saturation",
            "schaerfe" => "Sharpness",
            "gamma" => "Gamma",
            "farbe" => "Color on",
            "weissabgleich" => "White balance",
            "gegenlicht" => "Backlight compensation",
            "verstaerkung" => "Gain",
            "netzfrequenz" => "Power line frequency",
            "schwenken" => "Pan",
            "neigen" => "Tilt",
            "drehen" => "Roll",
            "zoom" => "Zoom",
            "belichtung" => "Exposure",
            "blende" => "Iris",
            "fokus" => "Focus",
            "videohdr" => "Video HDR",
            "autorahmen" => "Automatic framing",
            "hintergrund" => "Background",
            "blickkontakt" => "Eye contact",
            _ => return self.name,
        };
        crate::sprache::t(self.name, en)
    }
}

const fn r(schluessel: &'static str, gruppe: Gruppe, id: u32, name: &'static str) -> KameraRegler {
    KameraRegler {
        schluessel,
        gruppe,
        id,
        name,
    }
}

/// Alle Regler, die `kamera-standard` kennt. Die Kennungen sind die der Windows-Treiber-Schnittstelle
/// (gleich den Werten von `VideoProcAmpProperty` und `CameraControlProperty`).
pub const KAMERA_REGLER: [KameraRegler; 18] = [
    r("helligkeit", Gruppe::Bild, 0, "Helligkeit"),
    r("kontrast", Gruppe::Bild, 1, "Kontrast"),
    r("farbton", Gruppe::Bild, 2, "Farbton"),
    r("saettigung", Gruppe::Bild, 3, "Sättigung"),
    r("schaerfe", Gruppe::Bild, 4, "Schärfe"),
    r("gamma", Gruppe::Bild, 5, "Gamma"),
    r("farbe", Gruppe::Bild, 6, "Farbe ein"),
    r("weissabgleich", Gruppe::Bild, 7, "Weißabgleich"),
    r("gegenlicht", Gruppe::Bild, 8, "Gegenlicht"),
    r("verstaerkung", Gruppe::Bild, 9, "Verstärkung"),
    r("netzfrequenz", Gruppe::Bild, 13, "Netzfrequenz"),
    r("schwenken", Gruppe::Kamera, 0, "Schwenken"),
    r("neigen", Gruppe::Kamera, 1, "Neigen"),
    r("drehen", Gruppe::Kamera, 2, "Drehen"),
    r("zoom", Gruppe::Kamera, 3, "Zoom"),
    r("belichtung", Gruppe::Kamera, 4, "Belichtung"),
    r("blende", Gruppe::Kamera, 5, "Blende"),
    r("fokus", Gruppe::Kamera, 6, "Fokus"),
];

/// Regler zum Namen; Groß-/Kleinschreibung und Umlaute (ä = ae …, ß = ss) egal.
pub fn regler_finden(name: &str) -> Option<KameraRegler> {
    let n = name
        .to_lowercase()
        .replace('ä', "ae")
        .replace('ö', "oe")
        .replace('ü', "ue")
        .replace('ß', "ss");
    KAMERA_REGLER.iter().copied().find(|r| r.schluessel == n)
}

/// Regler zu Gruppe und Kennung (für die Anzeige gespeicherter Werte).
pub fn regler_zu(gruppe: Gruppe, id: u32) -> Option<KameraRegler> {
    KAMERA_REGLER
        .iter()
        .copied()
        .find(|r| r.gruppe == gruppe && r.id == id)
}

/// Was mit einem Kamera-Standardwert geschehen soll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardAktion {
    Setzen(i32),
    Entfernen,
}

/// Registry-Name für Monoaudio (`HKCU\Software\Microsoft\Multimedia\Audio`).
pub const MONO: &str = "AccessibilityMonoMixState";
/// Registry-Name für „Kommunikationsaktivität“ (Ducking).
pub const DUCKING: &str = "UserDuckingPreference";

/// Ducking-Stufen wie in der Systemsteuerung „Sound › Kommunikation“.
/// `None` = Wert löschen (Windows nimmt dann die Vorgabe „um 80 % verringern“).
pub fn ducking_wert(text: &str) -> Option<Option<u32>> {
    match text {
        "stumm" => Some(Some(0)),
        "80" => Some(Some(1)),
        "50" => Some(Some(2)),
        "nichts" => Some(Some(3)),
        "standard" => Some(None),
        _ => None,
    }
}

/// Ducking-Wert als Text.
pub fn ducking_text(wert: Option<u32>) -> &'static str {
    match wert {
        Some(0) => "alle anderen Töne stummschalten",
        Some(1) | None => "andere Töne um 80 % verringern",
        Some(2) => "andere Töne um 50 % verringern",
        Some(3) => "nichts unternehmen",
        Some(_) => "unbekannter Wert",
    }
}

/// Einträge der Auswahl „Bei Anrufen“ im Fenster (ab 0.1.10). Der Index ist der Registry-Wert
/// (0 bis 3), wie in der Systemsteuerung „Sound › Kommunikation“.
pub const DUCKING_STUFEN: [&str; 4] = [
    "Alle anderen Töne stummschalten",
    "Andere Töne um 80 % verringern",
    "Andere Töne um 50 % verringern",
    "Nichts unternehmen",
];

/// Dieselben Einträge auf Englisch, wie in der englischen Systemsteuerung (ab 0.4.5).
pub const DUCKING_STUFEN_EN: [&str; 4] = [
    "Mute all other sounds",
    "Reduce the volume of other sounds by 80%",
    "Reduce the volume of other sounds by 50%",
    "Do nothing",
];

/// Einträge in der Sprache der Oberfläche.
pub fn ducking_stufen() -> [&'static str; 4] {
    [
        crate::sprache::t(DUCKING_STUFEN[0], DUCKING_STUFEN_EN[0]),
        crate::sprache::t(DUCKING_STUFEN[1], DUCKING_STUFEN_EN[1]),
        crate::sprache::t(DUCKING_STUFEN[2], DUCKING_STUFEN_EN[2]),
        crate::sprache::t(DUCKING_STUFEN[3], DUCKING_STUFEN_EN[3]),
    ]
}

/// Eintrag `i` in der Sprache der Oberfläche ("" außerhalb).
pub fn ducking_stufe(i: usize) -> &'static str {
    ducking_stufen().get(i).copied().unwrap_or("")
}

/// Index in `DUCKING_STUFEN` zum Registry-Wert; nicht gesetzt oder unbekannt = Vorgabe von
/// Windows (80 %). Ergebnis: Index und ob der Wert bekannt war.
pub fn ducking_index(wert: Option<u32>) -> (usize, bool) {
    match wert {
        Some(w) if (w as usize) < DUCKING_STUFEN.len() => (w as usize, true),
        None => (1, true),
        Some(_) => (1, false),
    }
}

/// Ducking-Wert als Kommandozeilen-Wort (zum Zurückstellen).
pub fn ducking_wort(wert: Option<u32>) -> &'static str {
    match wert {
        Some(0) => "stumm",
        Some(1) => "80",
        Some(2) => "50",
        Some(3) => "nichts",
        _ => "standard",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regler() {
        assert_eq!(regler_finden("Helligkeit").map(|r| r.id), Some(0));
        assert_eq!(regler_finden("sättigung").map(|r| r.id), Some(3));
        assert_eq!(regler_finden("Weißabgleich").map(|r| r.id), Some(7));
        assert_eq!(
            regler_finden("fokus").map(|r| (r.gruppe, r.id)),
            Some((Gruppe::Kamera, 6))
        );
        assert_eq!(regler_finden("netzfrequenz").map(|r| r.id), Some(13));
        assert!(regler_finden("lautstaerke").is_none());
        assert_eq!(regler_zu(Gruppe::Kamera, 3).map(|r| r.name), Some("Zoom"));
        // Schlüssel eindeutig
        for (i, a) in KAMERA_REGLER.iter().enumerate() {
            for b in &KAMERA_REGLER[i + 1..] {
                assert_ne!(a.schluessel, b.schluessel);
                assert!(a.gruppe != b.gruppe || a.id != b.id);
            }
        }
    }

    #[test]
    fn ducking() {
        assert_eq!(ducking_wert("stumm"), Some(Some(0)));
        assert_eq!(ducking_wert("standard"), Some(None));
        assert_eq!(ducking_wert("70"), None);
        assert_eq!(ducking_index(None), (1, true));
        assert_eq!(ducking_index(Some(3)), (3, true));
        assert_eq!(ducking_index(Some(9)), (1, false));
        for (i, t) in DUCKING_STUFEN.iter().enumerate() {
            // gleiche Bedeutung wie die Texte der Kommandozeile
            assert!(t.eq_ignore_ascii_case(ducking_text(Some(i as u32))), "{t}");
        }
        for w in [None, Some(0), Some(1), Some(2), Some(3)] {
            let zurueck = ducking_wert(ducking_wort(w)).unwrap();
            assert_eq!(ducking_text(zurueck), ducking_text(w));
        }
    }
}
