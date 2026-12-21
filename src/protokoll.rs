// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Protokoll der Aktionen, die Windows für alle Benutzer ändern (ab 0.4.0, cra/03 A-12):
//! Kamera-Standardwerte speichern oder entfernen und Audiogeräte deaktivieren, aktivieren,
//! umbenennen oder ihre Audioverbesserungen schalten. Jede Aktion ergibt eine Zeile, auch wenn sie
//! ohne UAC-Abfrage gelang, abgelehnt wurde oder fehlschlug.
//!
//! * Datei `somika-protokoll.txt` am selben Ort wie `somika.ini` (neben der exe, sonst
//!   `%APPDATA%\somika\`). Nur Text, eine Zeile je Aktion, durch Tabulatoren getrennt.
//! * Inhalt: Zeit (UTC), Weg (Benutzer oder UAC), Aktion, Geräte-ID bzw. symbolischer Link,
//!   Werte bzw. neuer Name, Ergebnis. Keine Benutzernamen, kein Bild, kein Ton (cra/06).
//! * Höchstens 256 KiB; darüber wird die Datei zu `somika-protokoll.alt.txt` (die vorige alte
//!   fällt weg).
//! * Abschalten: in `somika.ini` Abschnitt `[protokoll]`, `an=0`.
//! * Geschrieben wird nur vom Fenster (normaler Benutzer), nie vom erhöhten Prozess: ein
//!   Administrator-Prozess soll nicht in einen Ordner schreiben, den der Benutzer steuert.
//!
//! Reine Rechnung und Dateizugriff mit der Standardbibliothek, unter Linux getestet. Das Windows-
//! Ereignisprotokoll (in cra/03 zuerst genannt) bräuchte eine registrierte Quelle und damit selbst
//! Administratorrechte; somika nimmt deshalb die Datei.

use crate::admin::{self, Auftrag};
use crate::einstellungen::{self, Ini};
use std::io::Write;
use std::path::{Path, PathBuf};

pub const DATEINAME: &str = "somika-protokoll.txt";
pub const ALT: &str = "somika-protokoll.alt.txt";
pub const HOECHSTENS_BYTES: u64 = 256 * 1024;
const ABSCHNITT: &str = "protokoll";

/// Wie die Aktion lief: direkt als Benutzer oder als `somika --admin` nach der UAC-Abfrage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weg {
    Benutzer,
    Uac,
}

/// Ist das Protokoll eingeschaltet? Vorgabe: ja.
pub fn an(ini: &Ini) -> bool {
    ini.zahl(ABSCHNITT, "an", 0, 1).unwrap_or(1) == 1
}

/// Tage seit 1.1.1970 als (Jahr, Monat, Tag) im gregorianischen Kalender.
fn datum(tage: i64) -> (i64, u32, u32) {
    // Verfahren „civil_from_days“ (H. Hinnant), gültig für alle i64-Tage dieses Bereichs
    let z = tage + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

/// Sekunden seit 1.1.1970 als `JJJJ-MM-TT hh:mm:ss UTC`.
pub fn zeit(sekunden: u64) -> String {
    let s = sekunden as i64;
    let (y, m, d) = datum(s.div_euclid(86_400));
    let t = s.rem_euclid(86_400);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC",
        t / 3600,
        t / 60 % 60,
        t % 60
    )
}

/// Ergebnis in Worten.
pub fn ergebnis(e: Result<u32, i32>) -> String {
    match e {
        Ok(admin::OK) => "ok".into(),
        Ok(admin::ABGEBROCHEN) => "UAC-Abfrage abgelehnt".into(),
        Ok(n @ 1..=99) => format!("{n} Werte nicht angenommen"),
        Ok(admin::ARGUMENTE) => "Angaben abgelehnt (100)".into(),
        Ok(admin::KAMERA_FEHLT) => "Kamera fehlt (101)".into(),
        Ok(admin::FRAME_SERVER) => "Frame Server lehnt ab (102)".into(),
        Ok(admin::GERAET_FEHLT) => "Gerät fehlt oder schon im Zustand (103)".into(),
        Ok(admin::AUDIO) => "Windows lehnt ab (104)".into(),
        Ok(c) => format!("Rückgabewert {c}"),
        Err(h) => format!("Fehler 0x{:08X}", h as u32),
    }
}

/// Eine Zeile (mit Zeilenende). Steuerzeichen in den Angaben werden zu Leerzeichen, damit jede
/// Aktion genau eine Zeile bleibt (die Angaben sind schon von `admin` geprüft).
pub fn zeile(zeit: &str, a: &Auftrag, weg: Weg, e: Result<u32, i32>) -> String {
    let rein = |t: &str| -> String {
        t.chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect()
    };
    let teile = admin::argumente(a);
    let aktion = teile.first().map(String::as_str).unwrap_or("");
    let ziel = teile.get(1).map(String::as_str).unwrap_or("");
    let rest = teile.get(2..).unwrap_or(&[]).join(" ");
    let weg = match weg {
        Weg::Benutzer => "Benutzer",
        Weg::Uac => "UAC",
    };
    format!(
        "{zeit}\t{weg}\t{}\t{}\t{}\t{}\r\n",
        rein(aktion),
        rein(ziel),
        rein(&rest),
        ergebnis(e)
    )
}

/// Eine Zeile an die erste beschreibbare Datei anhängen. Ist sie zu groß, wird sie vorher zur
/// alten Datei. Verknüpfungen (Symlinks) und Ordner an der Stelle der Datei werden übergangen.
pub fn anhaengen(orte: &[PathBuf], text: &str) -> Result<PathBuf, String> {
    let mut letzter = String::from("kein Ort für das Protokoll");
    for p in orte {
        match anhaengen_an(p, text) {
            Ok(()) => return Ok(p.clone()),
            Err(e) => letzter = format!("{}: {e}", p.display()),
        }
    }
    Err(letzter)
}

fn anhaengen_an(p: &Path, text: &str) -> std::io::Result<()> {
    if let Some(o) = p.parent() {
        std::fs::create_dir_all(o)?;
    }
    if let Ok(m) = std::fs::symlink_metadata(p) {
        if !m.is_file() {
            return Err(std::io::Error::other("keine gewöhnliche Datei"));
        }
        if m.len() > HOECHSTENS_BYTES {
            let alt = p.with_file_name(ALT);
            let _ = std::fs::remove_file(&alt);
            std::fs::rename(p, &alt)?;
        }
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(p)?
        .write_all(text.as_bytes())
}

/// Orte der Protokolldatei: dieselben wie für `somika.ini`.
pub fn orte() -> Vec<PathBuf> {
    einstellungen::orte_jetzt()
        .into_iter()
        .map(|p| p.with_file_name(DATEINAME))
        .collect()
}

/// Im Fenster nach jeder Aktion aufrufen. Fehler beim Schreiben ändern nichts an der Aktion.
pub fn schreiben(a: &Auftrag, weg: Weg, e: Result<u32, i32>) {
    if !an(&einstellungen::laden()) {
        return;
    }
    let jetzt = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let _ = anhaengen(&orte(), &zeile(&zeit(jetzt), a, weg, e));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeit_utc() {
        assert_eq!(zeit(0), "1970-01-01 00:00:00 UTC");
        // 21.12.2026 17:46:50 UTC
        assert_eq!(zeit(1_797_875_210), "2026-12-21 17:46:50 UTC");
        // Schalttag
        assert_eq!(zeit(951_782_400), "2000-02-29 00:00:00 UTC");
    }

    #[test]
    fn zeilen_und_ergebnis() {
        let a = Auftrag::Umbenennen {
            id: "{0.0.0.00000000}.{abc}".into(),
            name: "Büro\nlinks".into(),
        };
        let z = zeile("T", &a, Weg::Uac, Ok(admin::OK));
        assert_eq!(
            z,
            "T\tUAC\taudio-umbenennen\t{0.0.0.00000000}.{abc}\tBüro links\tok\r\n"
        );
        assert_eq!(z.matches('\n').count(), 1);
        let b = Auftrag::Audio {
            id: "{0.0.1.00000000}.{d}".into(),
            an: false,
        };
        assert!(
            zeile("T", &b, Weg::Benutzer, Err(0x8007_0005u32 as i32)).ends_with(
                "\tBenutzer\taudio-deaktivieren\t{0.0.1.00000000}.{d}\t\tFehler 0x80070005\r\n"
            )
        );
        assert_eq!(ergebnis(Ok(admin::ABGEBROCHEN)), "UAC-Abfrage abgelehnt");
        assert_eq!(ergebnis(Ok(3)), "3 Werte nicht angenommen");
    }

    #[test]
    fn schalter_in_der_ini() {
        assert!(an(&Ini::default()));
        assert!(!an(&Ini::lesen("[protokoll]\nan=0\n")));
        assert!(an(&Ini::lesen("[protokoll]\nan=7\n")));
    }

    #[test]
    fn anhaengen_und_wechseln() {
        let o = std::env::temp_dir().join(format!("somika-protokoll-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&o);
        let p = o.join(DATEINAME);
        assert_eq!(anhaengen(std::slice::from_ref(&p), "a\r\n"), Ok(p.clone()));
        anhaengen(std::slice::from_ref(&p), "b\r\n").unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "a\r\nb\r\n");
        // zu groß: wird zur alten Datei, neue beginnt leer
        std::fs::write(&p, vec![b'x'; HOECHSTENS_BYTES as usize + 1]).unwrap();
        anhaengen(std::slice::from_ref(&p), "c\r\n").unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "c\r\n");
        assert!(o.join(ALT).is_file());
        // ein Ordner an der Stelle der Datei: nächster Ort
        let q = o.join("q").join(DATEINAME);
        std::fs::create_dir_all(&q).unwrap();
        assert_eq!(anhaengen(&[q, p.clone()], "d\r\n"), Ok(p.clone()));
        let _ = std::fs::remove_dir_all(&o);
    }
}
