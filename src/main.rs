// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! somika – Sound, Mikrofon und Kamera unter Windows 11 auf einer Seite.
//!
//! Stand M0 (Vorversuch): nur die Kommandozeile. Die Oberfläche folgt mit 0.1.0.

// Unter Linux wird nur die plattformunabhängige Logik gebaut und getestet.
#![cfg_attr(not(windows), allow(dead_code))]

mod bericht;
#[cfg(windows)]
mod win;

use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const HILFE: &str = "\
somika – Sound, Mikrofon und Kamera auf einer Seite (Vorversuch M0)

Aufruf:
  somika probe [--datei <pfad.md>]
      Liest Audio-Geräte, Kameras und verfügbare Windows-Schnittstellen und gibt einen
      Bericht als Markdown aus (ohne --datei auf dem Bildschirm). Ändert nichts.
      Die Kameras werden kurz geöffnet (die Kamera-Leuchte kann kurz aufleuchten).

  somika standard <geraete-id> [alle|standard|kommunikation]
      Setzt das Standard-Audiogerät wie die Windows-Einstellungen (Vorversuch M0-3,
      nicht dokumentierte Schnittstelle IPolicyConfig). Die ID steht im Bericht von „probe“.
      Ohne Angabe: alle Rollen.

  somika version     Version anzeigen
  somika hilfe       diese Hilfe

Hersteller: Wolfgang Preier, Penguin Power Communication (PPC), https://www.ppc.at
Lizenz: Apache-2.0. Mitautor: Claude (Anthropic).";

fn main() -> ExitCode {
    let argumente: Vec<String> = std::env::args().skip(1).collect();
    match ausfuehren(&argumente) {
        Ok(()) => ExitCode::SUCCESS,
        Err(text) => {
            eprintln!("Fehler: {text}");
            ExitCode::FAILURE
        }
    }
}

/// Befehl aus der Kommandozeile.
#[derive(Debug, PartialEq, Eq)]
enum Befehl {
    Probe { datei: Option<String> },
    Standard { id: String, rollen: String },
    Version,
    Hilfe,
}

fn befehl_lesen(a: &[String]) -> Result<Befehl, String> {
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    match a.as_slice() {
        [] | ["hilfe"] | ["--help"] | ["-h"] | ["/?"] => Ok(Befehl::Hilfe),
        ["version"] | ["--version"] => Ok(Befehl::Version),
        ["probe"] => Ok(Befehl::Probe { datei: None }),
        ["probe", "--datei", pfad] => Ok(Befehl::Probe {
            datei: Some((*pfad).to_string()),
        }),
        ["standard", id] => Ok(Befehl::Standard {
            id: (*id).to_string(),
            rollen: "alle".into(),
        }),
        ["standard", id, r @ ("alle" | "standard" | "kommunikation")] => Ok(Befehl::Standard {
            id: (*id).to_string(),
            rollen: (*r).to_string(),
        }),
        _ => Err(format!("unbekannter Aufruf: {}\n\n{HILFE}", a.join(" "))),
    }
}

fn ausfuehren(a: &[String]) -> Result<(), String> {
    match befehl_lesen(a)? {
        Befehl::Hilfe => {
            println!("{HILFE}");
            Ok(())
        }
        Befehl::Version => {
            println!("somika {VERSION}");
            Ok(())
        }
        Befehl::Probe { datei } => probe(datei.as_deref()),
        Befehl::Standard { id, rollen } => standard(&id, &rollen),
    }
}

#[cfg(windows)]
fn vorbereiten() -> Result<win::com::Com, String> {
    win::system::dll_suchpfad_haerten().map_err(|e| win::fehler(&e))?;
    let build = win::system::build()?;
    if build < win::system::MINDEST_BUILD {
        return Err(format!(
            "somika braucht Windows 11 24H2 (Build {}) oder neuer; gefunden: Build {build}.",
            win::system::MINDEST_BUILD
        ));
    }
    win::com::Com::starten().map_err(|e| win::fehler(&e))
}

#[cfg(windows)]
fn probe(datei: Option<&str>) -> Result<(), String> {
    let _com = vorbereiten()?;
    let policy = win::policy_config::erzeugen();
    let mut system = win::system::lesen();
    let kameras = match win::com::MediaFoundation::starten() {
        Ok(_mf) => {
            system.frame_server_standardwerte = win::wert(win::kamera::konfiguration_pruefen());
            win::wert(win::kamera::lesen())
        }
        Err(e) => Err(win::fehler(&e)),
    };
    let bericht = bericht::Bericht {
        version: VERSION.into(),
        zeit: zeit_jetzt(),
        system,
        policy_config: win::wert(win::policy_config::verfuegbar()),
        audio: win::wert(win::audio::lesen(policy.as_ref().ok())),
        kameras,
    };
    let md = bericht.markdown();
    match datei {
        None => println!("{md}"),
        Some(pfad) => {
            std::fs::write(pfad, md.as_bytes()).map_err(|e| format!("{pfad}: {e}"))?;
            println!("Bericht geschrieben: {pfad}");
        }
    }
    Ok(())
}

#[cfg(windows)]
fn standard(id: &str, rollen: &str) -> Result<(), String> {
    use win::policy_config::Rollen;
    let _com = vorbereiten()?;
    let r = match rollen {
        "standard" => Rollen::Standard,
        "kommunikation" => Rollen::Kommunikation,
        _ => Rollen::Alle,
    };
    win::policy_config::standard_setzen(id, r).map_err(|e| win::fehler(&e))?;
    println!("Standardgerät gesetzt ({rollen}): {id}");
    Ok(())
}

#[cfg(not(windows))]
fn probe(_datei: Option<&str>) -> Result<(), String> {
    Err("somika läuft nur unter Windows 11.".into())
}

#[cfg(not(windows))]
fn standard(_id: &str, _rollen: &str) -> Result<(), String> {
    Err("somika läuft nur unter Windows 11.".into())
}

/// Aktuelle Zeit in UTC als Text (ohne Abhängigkeit, aus den Sekunden seit 1970).
fn zeit_jetzt() -> String {
    let sek = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    zeit_text(sek)
}

/// Sekunden seit 1970 als `JJJJ-MM-TT hh:mm UTC` (Algorithmus „civil from days“ von H. Hinnant).
fn zeit_text(sek: u64) -> String {
    let tage = (sek / 86_400) as i64;
    let rest = sek % 86_400;
    let z = tage + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let tag = doy - (153 * mp + 2) / 5 + 1;
    let monat = if mp < 10 { mp + 3 } else { mp - 9 };
    let jahr = yoe + era * 400 + i64::from(monat <= 2);
    format!(
        "{jahr:04}-{monat:02}-{tag:02} {:02}:{:02} UTC",
        rest / 3600,
        rest % 3600 / 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(a: &[&str]) -> Vec<String> {
        a.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn befehle() {
        assert_eq!(befehl_lesen(&s(&[])), Ok(Befehl::Hilfe));
        assert_eq!(
            befehl_lesen(&s(&["probe"])),
            Ok(Befehl::Probe { datei: None })
        );
        assert_eq!(
            befehl_lesen(&s(&["probe", "--datei", "a.md"])),
            Ok(Befehl::Probe {
                datei: Some("a.md".into())
            })
        );
        assert_eq!(
            befehl_lesen(&s(&["standard", "{0.0.0}.{x}", "kommunikation"])),
            Ok(Befehl::Standard {
                id: "{0.0.0}.{x}".into(),
                rollen: "kommunikation".into()
            })
        );
        assert!(befehl_lesen(&s(&["standard", "x", "falsch"])).is_err());
        assert!(befehl_lesen(&s(&["loeschen"])).is_err());
    }

    #[test]
    fn zeit() {
        assert_eq!(zeit_text(0), "1970-01-01 00:00 UTC");
        assert_eq!(zeit_text(1_797_379_200), "2026-12-16 00:00 UTC");
        assert_eq!(zeit_text(951_782_400 + 3_661), "2000-02-29 01:01 UTC");
    }
}
