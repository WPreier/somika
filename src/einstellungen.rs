// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Einstellungen von somika selbst in `somika.ini` (docs/02, docs/03, cra/02 R-07).
//!
//! * Ort: neben der exe, wenn der Ordner beschreibbar ist (USB-Stick, portabel),
//!   sonst `%APPDATA%\somika\somika.ini`.
//! * Inhalt: nur Darstellungswerte (ab 0.0.14 Lage, Größe und Monitor des Fensters, ab 0.4.2
//!   auch des großen Kamerafensters).
//!   Kein Pfad, kein Befehl, keine personenbezogenen Daten.
//! * Strenge Prüfung: Datei höchstens 64 KiB, Zahlen in festen Bereichen, unbekannte
//!   Schlüssel werden ignoriert (beim Schreiben aber erhalten), fehlerhafte Werte ebenso.
//! * Eigener Leser, keine Bibliothek. Reine Funktionen, unter Linux getestet.

use crate::layout::{self, Rechteck};
use std::path::{Path, PathBuf};

pub const DATEINAME: &str = "somika.ini";
const HOECHSTENS_BYTES: u64 = 64 * 1024;
const KOPF: &str = "; somika – Einstellungen (nur Darstellung). Wird beim Schließen geschrieben.\r\n\
; Datei löschen setzt somika auf die Werkseinstellungen zurück.\r\n";

/// Eine INI-Datei als geordnete Liste von Abschnitten mit Schlüssel und Wert.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ini {
    abschnitte: Vec<(String, Vec<(String, String)>)>,
}

fn gueltiger_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
}

fn gueltiger_wert(s: &str) -> bool {
    s.chars().count() <= 512 && !s.chars().any(char::is_control)
}

impl Ini {
    /// Text lesen. Zeilen, die keiner Regel entsprechen, werden übergangen.
    pub fn lesen(text: &str) -> Self {
        let mut ini = Ini::default();
        let mut abschnitt: Option<usize> = None;
        for zeile in text.trim_start_matches('\u{feff}').lines() {
            let z = zeile.trim();
            if z.is_empty() || z.starts_with(';') || z.starts_with('#') {
                continue;
            }
            if let Some(name) = z.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
                let name = name.trim().to_ascii_lowercase();
                abschnitt = if gueltiger_name(&name) {
                    Some(ini.abschnitt_index(&name))
                } else {
                    None
                };
                continue;
            }
            let (Some(i), Some((k, v))) = (abschnitt, z.split_once('=')) else {
                continue;
            };
            let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
            if gueltiger_name(&k) && gueltiger_wert(v) {
                ini.eintragen(i, &k, v);
            }
        }
        ini
    }

    fn abschnitt_index(&mut self, name: &str) -> usize {
        if let Some(i) = self.abschnitte.iter().position(|(n, _)| n == name) {
            return i;
        }
        self.abschnitte.push((name.to_string(), Vec::new()));
        self.abschnitte.len() - 1
    }

    fn eintragen(&mut self, i: usize, k: &str, v: &str) {
        let liste = &mut self.abschnitte[i].1;
        match liste.iter_mut().find(|(n, _)| n == k) {
            Some(e) => e.1 = v.to_string(),
            None => liste.push((k.to_string(), v.to_string())),
        }
    }

    pub fn wert(&self, abschnitt: &str, schluessel: &str) -> Option<&str> {
        self.abschnitte
            .iter()
            .find(|(n, _)| n == abschnitt)?
            .1
            .iter()
            .find(|(k, _)| k == schluessel)
            .map(|(_, v)| v.as_str())
    }

    /// Ganze Zahl im Bereich `von..=bis`, sonst `None`.
    pub fn zahl(&self, abschnitt: &str, schluessel: &str, von: i64, bis: i64) -> Option<i64> {
        let z: i64 = self.wert(abschnitt, schluessel)?.parse().ok()?;
        (von..=bis).contains(&z).then_some(z)
    }

    /// Wert setzen. Ungültige Namen oder Werte werden nicht geschrieben.
    pub fn setzen(&mut self, abschnitt: &str, schluessel: &str, wert: &str) {
        if gueltiger_name(abschnitt) && gueltiger_name(schluessel) && gueltiger_wert(wert) {
            let i = self.abschnitt_index(abschnitt);
            self.eintragen(i, schluessel, wert);
        }
    }

    pub fn text(&self) -> String {
        let mut t = String::from(KOPF);
        for (name, liste) in &self.abschnitte {
            t.push_str(&format!("\r\n[{name}]\r\n"));
            for (k, v) in liste {
                t.push_str(&format!("{k}={v}\r\n"));
            }
        }
        t
    }
}

/// Ein Monitor, wie Windows ihn meldet (Arbeitsfläche ohne Taskleiste, in Pixeln).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Monitor {
    /// Geräteschnittstelle des Monitors (`\\?\DISPLAY#…`); bleibt über Neustarts gleich.
    pub kennung: String,
    /// Anzeige-Name (`\\.\DISPLAY1`); kann sich beim Umstecken ändern.
    pub anzeige: String,
    pub arbeit: Rechteck,
    pub dpi: u32,
    pub primaer: bool,
}

/// Gemerkte Fensterlage. Lage und Größe in Pixeln, Lage relativ zur Arbeitsfläche des Monitors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fensterlage {
    pub kennung: String,
    pub anzeige: String,
    pub x: i32,
    pub y: i32,
    pub b: i32,
    pub h: i32,
    pub dpi: u32,
    pub maximiert: bool,
}

const F: &str = "fenster";
/// Abschnitt des großen Kamerafensters (ab 0.4.2).
pub const KAMERAFENSTER: &str = "kamerafenster";

impl Fensterlage {
    pub fn aus_ini(ini: &Ini) -> Option<Self> {
        Self::aus_abschnitt(ini, F)
    }

    pub fn in_ini(&self, ini: &mut Ini) {
        self.in_abschnitt(ini, F);
    }

    /// Lage aus einem beliebigen Abschnitt (Hauptfenster: `fenster`, Kamerafenster:
    /// `kamerafenster`).
    pub fn aus_abschnitt(ini: &Ini, abschnitt: &str) -> Option<Self> {
        let z = |k, von, bis| ini.zahl(abschnitt, k, von, bis).map(|v| v as i32);
        Some(Self {
            kennung: ini.wert(abschnitt, "monitor").unwrap_or("").to_string(),
            anzeige: ini.wert(abschnitt, "anzeige").unwrap_or("").to_string(),
            x: z("x", -100_000, 100_000)?,
            y: z("y", -100_000, 100_000)?,
            b: z("breite", 100, 100_000)?,
            h: z("hoehe", 100, 100_000)?,
            dpi: ini.zahl(abschnitt, "dpi", 48, 960)? as u32,
            maximiert: ini.zahl(abschnitt, "maximiert", 0, 1).unwrap_or(0) == 1,
        })
    }

    pub fn in_abschnitt(&self, ini: &mut Ini, abschnitt: &str) {
        ini.setzen(abschnitt, "monitor", &self.kennung);
        ini.setzen(abschnitt, "anzeige", &self.anzeige);
        ini.setzen(abschnitt, "x", &self.x.to_string());
        ini.setzen(abschnitt, "y", &self.y.to_string());
        ini.setzen(abschnitt, "breite", &self.b.to_string());
        ini.setzen(abschnitt, "hoehe", &self.h.to_string());
        ini.setzen(abschnitt, "dpi", &self.dpi.to_string());
        ini.setzen(
            abschnitt,
            "maximiert",
            if self.maximiert { "1" } else { "0" },
        );
    }

    /// Lage merken: Fensterrechteck (Bildschirm-Pixel) auf Monitor `m`.
    pub fn merken(fenster: Rechteck, maximiert: bool, m: &Monitor) -> Self {
        Self {
            kennung: m.kennung.clone(),
            anzeige: m.anzeige.clone(),
            x: fenster.x - m.arbeit.x,
            y: fenster.y - m.arbeit.y,
            b: fenster.b,
            h: fenster.h,
            dpi: m.dpi,
            maximiert,
        }
    }
}

/// Gemerkte Einstellungen des großen Kamerafensters (ab 0.4.2), Abschnitt `[kamerafenster]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kamerafenster {
    pub lage: Option<Fensterlage>,
    /// Bild seitenverkehrt zeigen (nur die Anzeige, nicht die Kamera)
    pub spiegeln: bool,
    /// Immer im Vordergrund
    pub oben: bool,
    /// Drittel-Raster
    pub raster: bool,
}

impl Kamerafenster {
    pub fn aus_ini(ini: &Ini) -> Self {
        let an = |k| ini.zahl(KAMERAFENSTER, k, 0, 1).unwrap_or(0) == 1;
        Self {
            lage: Fensterlage::aus_abschnitt(ini, KAMERAFENSTER),
            spiegeln: an("spiegeln"),
            oben: an("vordergrund"),
            raster: an("raster"),
        }
    }

    pub fn in_ini(&self, ini: &mut Ini) {
        if let Some(l) = &self.lage {
            l.in_abschnitt(ini, KAMERAFENSTER);
        }
        let z = |b: bool| if b { "1" } else { "0" };
        ini.setzen(KAMERAFENSTER, "spiegeln", z(self.spiegeln));
        ini.setzen(KAMERAFENSTER, "vordergrund", z(self.oben));
        ini.setzen(KAMERAFENSTER, "raster", z(self.raster));
    }
}

/// Wo und wie groß das Fenster beim Start erscheint (Bildschirm-Pixel).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Platz {
    pub rechteck: Rechteck,
    pub maximiert: bool,
    /// Index in der Monitorliste
    pub monitor: usize,
}

fn skalieren(wert: i32, von: u32, nach: u32) -> i32 {
    ((wert as i64 * nach as i64 + von as i64 / 2) / (von as i64).max(1)) as i32
}

/// Startplatz bestimmen.
///
/// * Gemerkter Monitor vorhanden (gleiche Kennung, sonst gleicher Anzeige-Name): gleiche Lage
///   relativ zu seiner Arbeitsfläche, Größe mit seiner jetzigen Skalierung umgerechnet,
///   ganz in die Arbeitsfläche geschoben.
/// * Sonst: Hauptmonitor, Standardgröße (höchstens 80 % der Arbeitsfläche), mittig.
///
/// `standard(dpi)` liefert die Standard-Fenstergröße in Pixeln bei dieser Skalierung.
pub fn platzieren(
    gemerkt: Option<&Fensterlage>,
    monitore: &[Monitor],
    standard: impl Fn(u32) -> (i32, i32),
) -> Option<Platz> {
    platzieren_mit(gemerkt, monitore, standard, layout::MIN_FENSTER)
}

/// Wie `platzieren`, mit eigener Mindestgröße in DIP (Kamerafenster: `layout::MIN_KAMERAFENSTER`).
pub fn platzieren_mit(
    gemerkt: Option<&Fensterlage>,
    monitore: &[Monitor],
    standard: impl Fn(u32) -> (i32, i32),
    min: (i32, i32),
) -> Option<Platz> {
    let primaer = monitore.iter().position(|m| m.primaer).unwrap_or(0);
    let mon = monitore.get(primaer)?;
    if let Some(g) = gemerkt {
        let treffer = monitore
            .iter()
            .position(|m| !g.kennung.is_empty() && m.kennung == g.kennung)
            .or_else(|| {
                monitore
                    .iter()
                    .position(|m| !g.anzeige.is_empty() && m.anzeige == g.anzeige)
            });
        if let Some(i) = treffer {
            let m = &monitore[i];
            let a = m.arbeit;
            let min_b = layout::px(min.0, m.dpi);
            let min_h = layout::px(min.1, m.dpi);
            let b = skalieren(g.b, g.dpi, m.dpi).clamp(min_b.min(a.b), a.b.max(1));
            let h = skalieren(g.h, g.dpi, m.dpi).clamp(min_h.min(a.h), a.h.max(1));
            let x = a.x + skalieren(g.x, g.dpi, m.dpi).clamp(0, a.b - b);
            let y = a.y + skalieren(g.y, g.dpi, m.dpi).clamp(0, a.h - h);
            return Some(Platz {
                rechteck: Rechteck::neu(x, y, b, h),
                maximiert: g.maximiert,
                monitor: i,
            });
        }
    }
    let a = mon.arbeit;
    let (sb, sh) = standard(mon.dpi);
    let (b, h) = (sb.min(a.b * 4 / 5), sh.min(a.h * 4 / 5));
    Some(Platz {
        rechteck: Rechteck::neu(a.x + (a.b - b) / 2, a.y + (a.h - h) / 2, b, h),
        maximiert: false,
        monitor: primaer,
    })
}

/// Mögliche Orte der Datei in der Reihenfolge, in der gelesen und geschrieben wird.
pub fn orte(exe: Option<&Path>, appdata: Option<&Path>) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(ordner) = exe.and_then(Path::parent) {
        v.push(ordner.join(DATEINAME));
    }
    if let Some(a) = appdata.filter(|a| a.is_absolute()) {
        v.push(a.join("somika").join(DATEINAME));
    }
    v
}

pub fn orte_jetzt() -> Vec<PathBuf> {
    let exe = std::env::current_exe().ok();
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from);
    orte(exe.as_deref(), appdata.as_deref())
}

/// Erste vorhandene, gültig lesbare Datei. Fehlt sie oder ist sie zu groß: leere Einstellungen.
pub fn laden_aus(orte: &[PathBuf]) -> Ini {
    for p in orte {
        let Ok(meta) = std::fs::metadata(p) else {
            continue;
        };
        if !meta.is_file() || meta.len() > HOECHSTENS_BYTES {
            continue;
        }
        if let Ok(t) = std::fs::read_to_string(p) {
            return Ini::lesen(&t);
        }
    }
    Ini::default()
}

pub fn laden() -> Ini {
    laden_aus(&orte_jetzt())
}

/// In den ersten beschreibbaren Ort schreiben (erst `.neu`, dann umbenennen).
/// Gibt den Pfad zurück, in den geschrieben wurde.
pub fn speichern_nach(ini: &Ini, orte: &[PathBuf]) -> Result<PathBuf, String> {
    let text = ini.text();
    let mut letzter = String::from("kein Ort für somika.ini");
    for p in orte {
        if let Some(o) = p.parent() {
            let _ = std::fs::create_dir_all(o);
        }
        let neu = p.with_extension("ini.neu");
        let ergebnis = std::fs::write(&neu, &text).and_then(|_| std::fs::rename(&neu, p));
        match ergebnis {
            Ok(()) => return Ok(p.clone()),
            Err(e) => {
                let _ = std::fs::remove_file(&neu);
                letzter = format!("{}: {e}", p.display());
            }
        }
    }
    Err(letzter)
}

pub fn speichern(ini: &Ini) -> Result<PathBuf, String> {
    speichern_nach(ini, &orte_jetzt())
}

/// Alle Einstellungsdateien löschen (Werkseinstellungen). Gibt die gelöschten Pfade zurück.
pub fn zuruecksetzen() -> Vec<PathBuf> {
    orte_jetzt()
        .into_iter()
        .filter(|p| p.is_file() && std::fs::remove_file(p).is_ok())
        .collect()
}

/// Pfad der Datei, die gerade gelesen würde (oder der erste mögliche Ort).
pub fn pfad() -> Option<PathBuf> {
    let o = orte_jetzt();
    o.iter().find(|p| p.is_file()).or(o.first()).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mon(kennung: &str, anzeige: &str, arbeit: Rechteck, dpi: u32, primaer: bool) -> Monitor {
        Monitor {
            kennung: kennung.into(),
            anzeige: anzeige.into(),
            arbeit,
            dpi,
            primaer,
        }
    }

    fn zwei_monitore() -> Vec<Monitor> {
        vec![
            mon(
                "A",
                r"\\.\DISPLAY1",
                Rechteck::neu(0, 0, 2560, 1392),
                96,
                true,
            ),
            mon(
                "B",
                r"\\.\DISPLAY2",
                Rechteck::neu(2560, -200, 3840, 2112),
                144,
                false,
            ),
        ]
    }

    fn std(dpi: u32) -> (i32, i32) {
        (layout::px(1180, dpi), layout::px(720, dpi))
    }

    #[test]
    fn ini_lesen_streng() {
        let t = "\u{feff}; Kommentar\r\n[Fenster]\r\nX = 12\r\ny=abc\r\nbreite=99999999999\r\n\
                 schl ssel=1\r\nohne_abschnitt\r\n[fenster]\r\nhoehe=700\r\n[b@d]\r\nz=1\r\n";
        let ini = Ini::lesen(t);
        assert_eq!(ini.wert("fenster", "x"), Some("12"));
        assert_eq!(ini.zahl("fenster", "y", 0, 10), None);
        assert_eq!(ini.zahl("fenster", "breite", 0, 100_000), None);
        assert_eq!(ini.zahl("fenster", "hoehe", 0, 100_000), Some(700));
        assert_eq!(ini.wert("b@d", "z"), None);
    }

    #[test]
    fn ini_rundreise_erhaelt_unbekanntes() {
        let mut ini = Ini::lesen("[zukunft]\nkamera=x\n");
        let l = Fensterlage {
            kennung: r"\\?\DISPLAY#GSM5B7F#5&1a2b&0&UID4353#{e6f07b5f}".into(),
            anzeige: r"\\.\DISPLAY2".into(),
            x: -8,
            y: 20,
            b: 1500,
            h: 900,
            dpi: 144,
            maximiert: true,
        };
        l.in_ini(&mut ini);
        let wieder = Ini::lesen(&ini.text());
        assert_eq!(Fensterlage::aus_ini(&wieder), Some(l.clone()));
        assert_eq!(wieder.wert("zukunft", "kamera"), Some("x"));
        // Kamerafenster in eigenem Abschnitt, Hauptfenster bleibt unberührt
        let k = Kamerafenster {
            lage: Some(Fensterlage {
                maximiert: false,
                x: 40,
                ..l.clone()
            }),
            spiegeln: true,
            oben: false,
            raster: true,
        };
        let mut ini2 = wieder.clone();
        k.in_ini(&mut ini2);
        let wieder2 = Ini::lesen(&ini2.text());
        assert_eq!(Kamerafenster::aus_ini(&wieder2), k);
        assert_eq!(Fensterlage::aus_ini(&wieder2), Some(l.clone()));
        assert_eq!(
            Kamerafenster::aus_ini(&Ini::default()),
            Kamerafenster::default()
        );
        // Steuerzeichen werden nicht geschrieben
        ini.setzen("fenster", "monitor", "a\r\n[boese]");
        assert!(!Ini::lesen(&ini.text()).text().contains("[boese]"));
    }

    #[test]
    fn ohne_gemerkte_lage_mittig_auf_hauptmonitor() {
        let m = zwei_monitore();
        let p = platzieren(None, &m, std).unwrap();
        assert_eq!(p.monitor, 0);
        assert_eq!(p.rechteck, Rechteck::neu(690, 336, 1180, 720));
        assert!(!p.maximiert);
        // kleiner Bildschirm: höchstens 80 %
        let klein = vec![mon("A", "1", Rechteck::neu(0, 0, 1280, 680), 96, true)];
        let p = platzieren(None, &klein, std).unwrap();
        assert_eq!((p.rechteck.b, p.rechteck.h), (1024, 544));
        assert!(platzieren(None, &[], std).is_none());
    }

    #[test]
    fn gleicher_monitor_wird_wiedergefunden() {
        let m = zwei_monitore();
        let fenster = Rechteck::neu(2560 + 300, -200 + 100, 1800, 1100);
        let l = Fensterlage::merken(fenster, false, &m[1]);
        assert_eq!((l.x, l.y, l.dpi), (300, 100, 144));
        let p = platzieren(Some(&l), &m, std).unwrap();
        assert_eq!((p.monitor, p.rechteck), (1, fenster));
        // Anzeige-Name geändert (umgesteckt), Kennung gleich → trotzdem Monitor B
        let mut m2 = m.clone();
        m2[1].anzeige = r"\\.\DISPLAY5".into();
        assert_eq!(platzieren(Some(&l), &m2, std).unwrap().monitor, 1);
        // ohne Kennung: Anzeige-Name genügt
        let mut l2 = l.clone();
        l2.kennung.clear();
        assert_eq!(platzieren(Some(&l2), &m, std).unwrap().monitor, 1);
    }

    #[test]
    fn monitor_fehlt_dann_hauptmonitor() {
        let m = zwei_monitore();
        let l = Fensterlage::merken(Rechteck::neu(2600, 0, 1000, 800), true, &m[1]);
        let p = platzieren(Some(&l), &m[..1], std).unwrap();
        assert_eq!(p.monitor, 0);
        assert!(!p.maximiert);
    }

    #[test]
    fn andere_skalierung_und_zu_gross() {
        let mut m = zwei_monitore();
        let l = Fensterlage::merken(Rechteck::neu(2560 + 300, -100, 1800, 1200), true, &m[1]);
        // Monitor B jetzt 100 % statt 150 %: Größe und Lage umgerechnet
        m[1].dpi = 96;
        let p = platzieren(Some(&l), &m, std).unwrap();
        assert_eq!(p.rechteck, Rechteck::neu(2560 + 200, -200 + 67, 1200, 800));
        assert!(p.maximiert);
        // Arbeitsfläche kleiner geworden: ganz hineingeschoben und verkleinert
        m[1].arbeit = Rechteck::neu(2560, 0, 1000, 700);
        let p = platzieren(Some(&l), &m, std).unwrap();
        assert_eq!(p.rechteck, Rechteck::neu(2560, 0, 1000, 700));
    }

    #[test]
    fn datei_neben_exe_sonst_appdata() {
        let basis = std::env::temp_dir().join(format!("somika-test-{}", std::process::id()));
        let exe_ordner = basis.join("stick");
        let appdata = basis.join("appdata");
        std::fs::create_dir_all(&exe_ordner).unwrap();
        let o = orte(Some(&exe_ordner.join("somika.exe")), Some(&appdata));
        assert_eq!(o.len(), 2);
        let mut ini = Ini::default();
        ini.setzen("fenster", "x", "5");
        assert_eq!(speichern_nach(&ini, &o).unwrap(), o[0]);
        assert_eq!(laden_aus(&o).wert("fenster", "x"), Some("5"));
        // nicht beschreibbarer erster Ort (Ordner statt Datei) → APPDATA
        std::fs::remove_file(&o[0]).unwrap();
        std::fs::create_dir_all(&o[0]).unwrap();
        assert_eq!(speichern_nach(&ini, &o).unwrap(), o[1]);
        assert_eq!(laden_aus(&o).wert("fenster", "x"), Some("5"));
        // relative APPDATA wird nicht benutzt
        assert_eq!(orte(None, Some(Path::new("rel"))).len(), 0);
        std::fs::remove_dir_all(&basis).unwrap();
    }
}
