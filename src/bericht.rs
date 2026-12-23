// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Daten des Prüfberichts (`somika probe`) und ihre Ausgabe als Markdown.
//!
//! Dieses Modul enthält keinen Windows-Code und wird deshalb auch unter Linux getestet.

use std::fmt::Write as _;

/// Ein Wert, der gelesen werden konnte oder mit einem Fehlertext fehlt.
pub type Wert<T> = Result<T, String>;

/// Angaben zum Betriebssystem und Rechner.
#[derive(Debug, Clone)]
pub struct System {
    pub rechner: String,
    pub windows_version: Wert<String>,
    pub build: Wert<u32>,
    pub ubr: Wert<u32>,
    pub architektur_programm: String,
    pub architektur_system: String,
    pub frame_server_standardwerte: Wert<bool>,
    pub datenschutz: Vec<(String, Wert<String>)>,
    pub audio_registry: Vec<(String, Wert<u32>)>,
}

/// Audioformat eines Endpunkts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Format {
    pub kanaele: u16,
    pub abtastrate: u32,
    pub bits: u16,
    pub gueltige_bits: u16,
    pub gleitkomma: bool,
}

/// Lautstärkebereich in dB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DbBereich {
    pub min: f32,
    pub max: f32,
    pub schritt: f32,
}

/// Programm im Lautstärkemixer.
#[derive(Debug, Clone)]
pub struct Sitzung {
    pub prozess: u32,
    pub name: String,
    pub lautstaerke: Wert<f32>,
    pub stumm: Wert<bool>,
    pub zustand: String,
}

/// Richtung eines Audio-Endpunkts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Richtung {
    Ausgabe,
    Eingabe,
}

/// Ein Audio-Endpunkt.
#[derive(Debug, Clone)]
pub struct AudioGeraet {
    pub richtung: Richtung,
    pub id: String,
    pub name: Wert<String>,
    pub zustand: u32,
    pub standard_konsole: bool,
    pub standard_kommunikation: bool,
    pub lautstaerke: Wert<f32>,
    pub stumm: Wert<bool>,
    pub kanaele: Wert<Vec<f32>>,
    pub db_bereich: Wert<DbBereich>,
    pub geraeteformat: Wert<Format>,
    pub mischformat: Wert<Format>,
    pub systemeffekte_aus: Wert<bool>,
    pub policy_config_format: Wert<Format>,
    pub sitzungen: Vec<Sitzung>,
}

/// Bereich eines Kamerareglers (`IAMVideoProcAmp`/`IAMCameraControl`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Regler {
    pub name: &'static str,
    pub min: i32,
    pub max: i32,
    pub schritt: i32,
    pub standard: i32,
    pub wert: Option<i32>,
    pub auto_moeglich: bool,
    pub auto_an: Option<bool>,
}

/// Erweiterte Kamerasteuerung (`KSPROPERTY_CAMERACONTROL_EXTENDED_*`).
#[derive(Debug, Clone)]
pub struct Erweitert {
    pub name: &'static str,
    pub faehigkeiten: Wert<(u64, u64)>,
}

/// Eine Kamera.
#[derive(Debug, Clone)]
pub struct Kamera {
    pub name: String,
    pub link: Wert<String>,
    pub geoeffnet: Wert<()>,
    pub procamp: Wert<Vec<Regler>>,
    pub camctrl: Wert<Vec<Regler>>,
    pub erweitert: Wert<Vec<Erweitert>>,
    /// Anzahl gespeicherter Frame-Server-Standardwerte (`LoadDefaults`).
    pub standardwerte: Wert<u32>,
}

/// Gesamter Bericht.
#[derive(Debug, Clone)]
pub struct Bericht {
    pub version: String,
    pub zeit: String,
    pub system: System,
    pub policy_config: Wert<String>,
    pub audio: Wert<Vec<AudioGeraet>>,
    pub kameras: Wert<Vec<Kamera>>,
}

const NICHT_GELESEN: &str = "nicht gelesen";

impl Default for System {
    fn default() -> Self {
        System {
            rechner: String::new(),
            windows_version: Err(NICHT_GELESEN.into()),
            build: Err(NICHT_GELESEN.into()),
            ubr: Err(NICHT_GELESEN.into()),
            architektur_programm: String::new(),
            architektur_system: String::new(),
            frame_server_standardwerte: Err(NICHT_GELESEN.into()),
            datenschutz: Vec::new(),
            audio_registry: Vec::new(),
        }
    }
}

impl Default for Bericht {
    fn default() -> Self {
        Bericht {
            version: String::new(),
            zeit: String::new(),
            system: System::default(),
            policy_config: Err(NICHT_GELESEN.into()),
            audio: Err(NICHT_GELESEN.into()),
            kameras: Err(NICHT_GELESEN.into()),
        }
    }
}

/// Lautstärke 0.0–1.0 als ganze Prozent, wie Windows sie anzeigt.
pub fn prozent(skalar: f32) -> u32 {
    (skalar.clamp(0.0, 1.0) * 100.0).round() as u32
}

/// Beschreibung eines Formats wie in den Windows-Einstellungen, z. B. „2 Kanäle, 24 Bit, 48000 Hz“.
pub fn format_text(f: &Format) -> String {
    // Im Fenster in der Sprache der Oberfläche (ab 0.4.5); Prüfbericht und Kommandozeile setzen
    // keine Sprache und bleiben deutsch
    use crate::sprache::t;
    let art = if f.gleitkomma {
        t(" Gleitkomma", " float")
    } else {
        ""
    };
    let bits = if f.gueltige_bits != 0 && f.gueltige_bits != f.bits {
        format!(
            "{} Bit ({} {}){art}",
            f.gueltige_bits,
            t("in", "of"),
            f.bits
        )
    } else {
        format!("{} Bit{art}", f.bits)
    };
    let kanaele = if f.kanaele == 1 {
        t("1 Kanal", "1 channel").to_string()
    } else {
        format!("{} {}", f.kanaele, t("Kanäle", "channels"))
    };
    format!("{kanaele}, {bits}, {} Hz", f.abtastrate)
}

/// Text zum Gerätezustand (`DEVICE_STATE_*`).
pub fn zustand_text(z: u32) -> &'static str {
    match z {
        1 => "aktiv",
        2 => "deaktiviert",
        4 => "nicht vorhanden",
        8 => "nicht angeschlossen",
        _ => "unbekannt",
    }
}

/// Balance aus den Kanal-Lautstärken: −100 (ganz links) bis +100 (ganz rechts), nur bei 2 Kanälen.
pub fn balance(kanaele: &[f32]) -> Option<i32> {
    match kanaele {
        [l, r] => {
            let (l, r) = (l.clamp(0.0, 1.0), r.clamp(0.0, 1.0));
            if l == r {
                Some(0)
            } else if l > r {
                Some(-(((1.0 - r / l) * 100.0).round() as i32))
            } else {
                Some(((1.0 - l / r) * 100.0).round() as i32)
            }
        }
        _ => None,
    }
}

/// Zeichen, die eine Markdown-Tabelle zerstören würden, ersetzen (Gerätenamen kommen von Treibern).
pub fn zelle(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '|' => '¦',
            '\r' | '\n' | '\t' => ' ',
            c if c.is_control() => '?',
            c => c,
        })
        .collect()
}

fn w<T>(wert: &Wert<T>, f: impl Fn(&T) -> String) -> String {
    match wert {
        Ok(v) => zelle(&f(v)),
        Err(e) => format!("– ({})", zelle(e)),
    }
}

fn ja_nein(b: bool) -> String {
    if b { "ja".into() } else { "nein".into() }
}

impl Bericht {
    /// Bericht als Markdown.
    pub fn markdown(&self) -> String {
        let mut m = String::new();
        let s = &self.system;
        let _ = writeln!(m, "# somika probe – {}\n", zelle(&s.rechner));
        let _ = writeln!(m, "somika {} · {}\n", self.version, self.zeit);
        let _ = writeln!(m, "## System\n\n| Angabe | Wert |\n|---|---|");
        let _ = writeln!(m, "| Windows | {} |", w(&s.windows_version, |v| v.clone()));
        let _ = writeln!(
            m,
            "| Build | {}.{} |",
            w(&s.build, |b| b.to_string()),
            w(&s.ubr, |b| b.to_string())
        );
        let _ = writeln!(
            m,
            "| Architektur System / Programm | {} / {} |",
            zelle(&s.architektur_system),
            zelle(&s.architektur_programm)
        );
        let _ = writeln!(
            m,
            "| Frame-Server-Standardwerte (`IMFCameraConfigurationManager`) | {} |",
            w(&s.frame_server_standardwerte, |b| if *b {
                "vorhanden".into()
            } else {
                "fehlt".into()
            })
        );
        let _ = writeln!(
            m,
            "| `IPolicyConfig` (Standardgerät setzen) | {} |",
            match &self.policy_config {
                Ok(t) => zelle(t),
                Err(e) => format!("fehlt ({})", zelle(e)),
            }
        );
        for (name, wert) in &s.datenschutz {
            let _ = writeln!(
                m,
                "| Datenschutz {} | {} |",
                zelle(name),
                w(wert, |v| v.clone())
            );
        }
        for (name, wert) in &s.audio_registry {
            let _ = writeln!(
                m,
                "| Registry Audio `{}` | {} |",
                zelle(name),
                w(wert, |v| v.to_string())
            );
        }

        let _ = writeln!(m, "\n## Audio\n");
        match &self.audio {
            Err(e) => {
                let _ = writeln!(m, "Fehler: {}", zelle(e));
            }
            Ok(geraete) => {
                for richtung in [Richtung::Ausgabe, Richtung::Eingabe] {
                    let titel = if richtung == Richtung::Ausgabe {
                        "Ausgabe"
                    } else {
                        "Eingabe"
                    };
                    let _ = writeln!(m, "### {titel}\n");
                    for g in geraete.iter().filter(|g| g.richtung == richtung) {
                        self.audio_geraet(&mut m, g);
                    }
                }
            }
        }

        let _ = writeln!(m, "## Kameras\n");
        match &self.kameras {
            Err(e) => {
                let _ = writeln!(m, "Fehler: {}", zelle(e));
            }
            Ok(k) if k.is_empty() => {
                let _ = writeln!(m, "keine Kamera gefunden");
            }
            Ok(k) => {
                for kamera in k {
                    kamera_md(&mut m, kamera);
                }
            }
        }
        m
    }

    fn audio_geraet(&self, m: &mut String, g: &AudioGeraet) {
        let mut standard = Vec::new();
        if g.standard_konsole {
            standard.push("Standard");
        }
        if g.standard_kommunikation {
            standard.push("Kommunikation");
        }
        let _ = writeln!(
            m,
            "#### {}{}\n",
            w(&g.name, |n| n.clone()),
            if standard.is_empty() {
                String::new()
            } else {
                format!(" ({})", standard.join(", "))
            }
        );
        let _ = writeln!(m, "| Angabe | Wert |\n|---|---|");
        let _ = writeln!(m, "| ID | `{}` |", zelle(&g.id));
        let _ = writeln!(m, "| Zustand | {} |", zustand_text(g.zustand));
        if g.zustand == 1 {
            let _ = writeln!(
                m,
                "| Lautstärke | {} % |",
                w(&g.lautstaerke, |v| prozent(*v).to_string())
            );
            let _ = writeln!(m, "| Stumm | {} |", w(&g.stumm, |v| ja_nein(*v)));
            let _ = writeln!(
                m,
                "| Kanäle | {} |",
                w(&g.kanaele, |k| {
                    let einzeln: Vec<String> =
                        k.iter().map(|v| format!("{} %", prozent(*v))).collect();
                    match balance(k) {
                        Some(b) => format!("{} (Balance {b:+})", einzeln.join(" / ")),
                        None => einzeln.join(" / "),
                    }
                })
            );
            let _ = writeln!(
                m,
                "| Bereich | {} |",
                w(&g.db_bereich, |b| format!(
                    "{:.1} bis {:.1} dB, Schritt {:.3} dB",
                    b.min, b.max, b.schritt
                ))
            );
            let _ = writeln!(
                m,
                "| Format (Einstellung) | {} |",
                w(&g.geraeteformat, format_text)
            );
            let _ = writeln!(m, "| Mischformat | {} |", w(&g.mischformat, format_text));
            let _ = writeln!(
                m,
                "| Format über `IPolicyConfig` | {} |",
                w(&g.policy_config_format, format_text)
            );
            let _ = writeln!(
                m,
                "| Audioverbesserungen | {} |",
                w(&g.systemeffekte_aus, |aus| if *aus {
                    "aus".into()
                } else {
                    "an (Gerätestandard)".into()
                })
            );
        }
        let _ = writeln!(m);
        if !g.sitzungen.is_empty() {
            let _ = writeln!(
                m,
                "Lautstärkemixer:\n\n| Prozess | Name | Zustand | Lautstärke | Stumm |\n|---|---|---|---|---|"
            );
            for s in &g.sitzungen {
                let _ = writeln!(
                    m,
                    "| {} | {} | {} | {} | {} |",
                    s.prozess,
                    zelle(&s.name),
                    zelle(&s.zustand),
                    w(&s.lautstaerke, |v| format!("{} %", prozent(*v))),
                    w(&s.stumm, |v| ja_nein(*v))
                );
            }
            let _ = writeln!(m);
        }
    }
}

fn regler_md(m: &mut String, titel: &str, regler: &Wert<Vec<Regler>>) {
    let _ = writeln!(m, "{titel}:\n");
    match regler {
        Err(e) => {
            let _ = writeln!(m, "– ({})\n", zelle(e));
        }
        Ok(r) if r.is_empty() => {
            let _ = writeln!(m, "keine\n");
        }
        Ok(r) => {
            let _ = writeln!(
                m,
                "| Regler | Min | Max | Schritt | Standard | Wert | Auto |\n|---|---|---|---|---|---|---|"
            );
            for x in r {
                let auto = match (x.auto_moeglich, x.auto_an) {
                    (false, _) => "–".to_string(),
                    (true, Some(true)) => "möglich, an".to_string(),
                    (true, Some(false)) => "möglich, aus".to_string(),
                    (true, None) => "möglich".to_string(),
                };
                let wert = x.wert.map(|v| v.to_string()).unwrap_or_else(|| "–".into());
                let _ = writeln!(
                    m,
                    "| {} | {} | {} | {} | {} | {} | {} |",
                    x.name, x.min, x.max, x.schritt, x.standard, wert, auto
                );
            }
            let _ = writeln!(m);
        }
    }
}

fn kamera_md(m: &mut String, k: &Kamera) {
    let _ = writeln!(m, "### {}\n", zelle(&k.name));
    let _ = writeln!(m, "Link: `{}`\n", w(&k.link, |l| l.clone()));
    if let Err(e) = &k.geoeffnet {
        let _ = writeln!(m, "Öffnen nicht möglich: {}\n", zelle(e));
        return;
    }
    regler_md(m, "Bildregler (`IAMVideoProcAmp`)", &k.procamp);
    regler_md(m, "Kamerasteuerung (`IAMCameraControl`)", &k.camctrl);
    let _ = writeln!(
        m,
        "Gespeicherte Standardwerte (Frame Server): {}\n",
        w(&k.standardwerte, |n| n.to_string())
    );
    let _ = writeln!(
        m,
        "Erweiterte Steuerungen (`IMFExtendedCameraController`):\n"
    );
    match &k.erweitert {
        Err(e) => {
            let _ = writeln!(m, "– ({})\n", zelle(e));
        }
        Ok(liste) => {
            let _ = writeln!(m, "| Steuerung | Fähigkeiten | aktuell |\n|---|---|---|");
            for e in liste {
                let (f, a) = match &e.faehigkeiten {
                    Ok((f, a)) => (format!("0x{f:016X}"), format!("0x{a:016X}")),
                    Err(x) => (format!("– ({})", zelle(x)), "–".into()),
                };
                let _ = writeln!(m, "| {} | {} | {} |", e.name, f, a);
            }
            let _ = writeln!(m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prozent_rundet_und_begrenzt() {
        assert_eq!(prozent(0.625), 63);
        assert_eq!(prozent(1.5), 100);
        assert_eq!(prozent(-0.1), 0);
    }

    #[test]
    fn format_wie_windows() {
        let f = Format {
            kanaele: 2,
            abtastrate: 48000,
            bits: 32,
            gueltige_bits: 24,
            gleitkomma: false,
        };
        assert_eq!(format_text(&f), "2 Kanäle, 24 Bit (in 32), 48000 Hz");
        let f = Format {
            kanaele: 1,
            abtastrate: 44100,
            bits: 32,
            gueltige_bits: 32,
            gleitkomma: true,
        };
        assert_eq!(format_text(&f), "1 Kanal, 32 Bit Gleitkomma, 44100 Hz");
    }

    #[test]
    fn balance_berechnen() {
        assert_eq!(balance(&[1.0, 1.0]), Some(0));
        assert_eq!(balance(&[1.0, 0.5]), Some(-50));
        assert_eq!(balance(&[0.25, 1.0]), Some(75));
        assert_eq!(balance(&[0.0, 0.0]), Some(0));
        assert_eq!(balance(&[1.0]), None);
    }

    #[test]
    fn zelle_entschaerft_treibernamen() {
        assert_eq!(zelle("a|b\nc\u{7}"), "a¦b c?");
    }

    #[test]
    fn bericht_ohne_geraete() {
        let b = Bericht {
            version: "0.0.3".into(),
            zeit: "jetzt".into(),
            policy_config: Err("Test".into()),
            audio: Ok(vec![]),
            kameras: Ok(vec![]),
            ..Default::default()
        };
        let md = b.markdown();
        assert!(md.contains("keine Kamera gefunden"));
        assert!(md.contains("fehlt (Test)"));
    }
}
