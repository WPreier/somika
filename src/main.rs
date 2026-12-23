// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! somika – Sound, Mikrofon und Kamera unter Windows 11 auf einer Seite.
//!
//! Ohne Angaben öffnet sich das Fenster (M1, ab 0.0.13); mit Befehl arbeitet es auf der Kommandozeile.

// Unter Linux wird nur die plattformunabhängige Logik gebaut und getestet.
#![cfg_attr(not(windows), allow(dead_code))]
// Fensterprogramm: beim Doppelklick öffnet sich keine Konsole. Die Befehle der Kommandozeile
// schreiben in die Konsole, aus der sie gestartet wurden (siehe `konsole_verbinden`).
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

/// Zeile auf der Kommandozeile ausgeben, unter Windows in der richtigen Codepage
/// (`win::system::schreiben`, ab 0.1.5).
macro_rules! zeile {
    () => { schreiben("\n", false) };
    ($($a:tt)*) => { schreiben(&format!("{}\n", format_args!($($a)*)), false) };
}

/// Text ohne Zeilenende ausgeben.
macro_rules! text {
    ($($a:tt)*) => { schreiben(&format!($($a)*), false) };
}

/// Fehlerzeile ausgeben (Standardfehler).
macro_rules! fehlerzeile {
    ($($a:tt)*) => { schreiben(&format!("{}\n", format_args!($($a)*)), true) };
}

#[cfg(windows)]
fn schreiben(t: &str, fehler: bool) {
    win::system::schreiben(t, fehler);
}

#[cfg(not(windows))]
fn schreiben(t: &str, fehler: bool) {
    if fehler {
        eprint!("{t}");
    } else {
        print!("{t}");
    }
}

mod admin;
mod ausgabe;
mod bericht;
mod eingabe;
mod einstellungen;
mod farben;
mod info;
mod layout;
mod mixer;
mod pegel;
mod protokoll;
mod regler;
mod sprache;
mod steuerung;
#[cfg(test)]
mod versionsressource;
mod verstaerkung;
mod vorschau;
#[cfg(windows)]
mod win;

use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const HILFE: &str = "\
somika – Sound, Mikrofon und Kamera auf einer Seite

Aufruf:
  somika
      Öffnet das Fenster (Bereiche Ausgabe, Eingabe und Kamera).

  In PowerShell bitte „| Out-Host“ anhängen, damit PowerShell auf die Ausgabe wartet,
  z. B.: .\\somika.exe probe | Out-Host

  somika probe [--datei <pfad.md>]
      Liest Audio-Geräte, Kameras und verfügbare Windows-Schnittstellen und gibt einen
      Bericht als Markdown aus (ohne --datei auf dem Bildschirm). Ändert nichts.
      Die Kameras werden kurz geöffnet (die Kamera-Leuchte kann kurz aufleuchten).

  somika standard <geraete-id> [alle|standard|kommunikation]
      Setzt das Standard-Audiogerät wie die Windows-Einstellungen (Vorversuch M0-3,
      nicht dokumentierte Schnittstelle IPolicyConfig). Die ID steht im Bericht von „probe“.
      Ohne Angabe: alle Rollen.

  somika audiogeraet <geraete-id> an|aus
      Aktiviert bzw. deaktiviert ein Audiogerät wie „Zulassen“ / „Nicht zulassen“ in den
      Windows-Einstellungen. Die ID steht im Bericht von „probe“. Im Fenster: Rechtsklick
      auf die Geräteauswahl.

  somika audioverbesserungen <geraete-id> an|aus
      Schaltet die Audioverbesserungen eines Geräts ein bzw. aus (wie der Schalter in den
      Windows-Einstellungen); wirkt, sobald eine App das Gerät neu öffnet.

  somika kamera-standard
      Zeigt alle Kameras mit Nummer und die gespeicherten „Standardwerte für alle Apps“
      (Frame Server, wie in den Windows-Einstellungen). Ändert nichts.

  somika kamera-standard <nr> <regler> <wert>
  somika kamera-standard <nr> <regler> entfernen
      Speichert einen Regler als Standardwert für alle Apps bzw. entfernt ihn wieder
      (Vorversuch M0-4). Der Wert muss im Bereich liegen, den „probe“ zeigt.
      Regler: helligkeit, kontrast, farbton, saettigung, schaerfe, gamma, farbe,
      weissabgleich, gegenlicht, verstaerkung, netzfrequenz, schwenken, neigen, drehen,
      zoom, belichtung, blende, fokus.

  somika mono [an|aus]
      Monoaudio anzeigen bzw. umschalten (Vorversuch M0-5, Registry des Benutzers).

  somika ducking [stumm|80|50|nichts|standard]
      „Wenn Windows Kommunikationsaktivität erkennt“ anzeigen bzw. ändern (Vorversuch M0-5).
      standard = Wert löschen (Windows-Vorgabe: andere Töne um 80 % verringern).

  somika verstaerkung
      Zeigt für jedes aktive Mikrofon die Lautstärke-Teile im Treiber (Audio-Topologie) und
      welcher davon als Mikrofonverstärkung gilt (wie Eigenschaften › Pegel in Windows).
      Ändert nichts.

  somika einstellungen [zuruecksetzen]
      Zeigt, wo somika.ini liegt und was darin steht (Fensterlage und Monitor), bzw.
      löscht sie (Werkseinstellungen). Bitte vorher das Fenster schließen.

  somika konsole
      Zeigt, wohin somika schreibt (Konsole, Pipe oder Datei) und in welcher Codepage
      (Prüfung der Umlaute, z. B. mit „| Out-Host“). Ändert nichts.

  somika version     Version anzeigen
  somika hilfe       diese Hilfe

Hersteller: Wolfgang Preier, Penguin Power Communication (PPC), https://www.ppc.at
Lizenz: Apache-2.0. Mitautor: Claude (Anthropic).";

fn main() -> ExitCode {
    // Allererster Schritt auf jedem Weg (Audit M4-B1): Ab hier lädt Windows nachgeladene DLLs
    // (`/DELAYLOAD` in build.rs) nur noch aus System32, nie aus dem Ordner der exe. Ein Fehler
    // wird auf den einzelnen Wegen unten noch einmal geprüft und gemeldet.
    #[cfg(windows)]
    let _ = win::system::dll_suchpfad_haerten();
    let argumente: Vec<String> = std::env::args().skip(1).collect();
    if argumente.is_empty() {
        return match fenster() {
            Ok(()) => ExitCode::SUCCESS,
            Err(text) => {
                #[cfg(windows)]
                win::fenster::meldung(&text);
                #[cfg(not(windows))]
                fehlerzeile!("Fehler: {text}");
                ExitCode::FAILURE
            }
        };
    }
    // Administrator-Aufruf aus dem Fenster (ab 0.3.4, R-03): ohne Konsole, ohne Fenster, nur
    // eine geprüfte Aktion; Ergebnis als Rückgabewert
    #[cfg(windows)]
    if argumente.first().map(String::as_str) == Some("--admin") {
        if win::system::dll_suchpfad_haerten().is_err() {
            return ExitCode::from(admin::FRAME_SERVER as u8);
        }
        let teile: Vec<&str> = argumente[1..].iter().map(String::as_str).collect();
        let code = match admin::lesen(&teile) {
            Ok(a) => win::admin::ausfuehren(&a),
            Err(_) => admin::ARGUMENTE,
        };
        return ExitCode::from(code as u8);
    }
    #[cfg(windows)]
    win::system::konsole_verbinden();
    match ausfuehren(&argumente) {
        Ok(()) => ExitCode::SUCCESS,
        Err(text) => {
            fehlerzeile!("Fehler: {text}");
            ExitCode::FAILURE
        }
    }
}

/// Befehl aus der Kommandozeile.
#[derive(Debug, PartialEq, Eq)]
enum Befehl {
    Fenster,
    Probe {
        datei: Option<String>,
    },
    Standard {
        id: String,
        rollen: String,
    },
    KameraListe,
    Audiogeraet {
        id: String,
        an: bool,
    },
    Verbesserungen {
        id: String,
        an: bool,
    },
    KameraStandard {
        nr: usize,
        regler: steuerung::KameraRegler,
        aktion: steuerung::StandardAktion,
    },
    Mono {
        an: Option<bool>,
    },
    Ducking {
        wert: Option<Option<u32>>,
    },
    Einstellungen {
        zuruecksetzen: bool,
    },
    Verstaerkung,
    Konsole,
    Version,
    Hilfe,
}

fn befehl_lesen(a: &[String]) -> Result<Befehl, String> {
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    match a.as_slice() {
        [] => Ok(Befehl::Fenster),
        ["hilfe"] | ["--help"] | ["-h"] | ["/?"] => Ok(Befehl::Hilfe),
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
        ["kamera-standard"] => Ok(Befehl::KameraListe),
        ["audiogeraet", id, a @ ("an" | "aus")] => Ok(Befehl::Audiogeraet {
            id: (*id).to_string(),
            an: *a == "an",
        }),
        ["audioverbesserungen", id, a @ ("an" | "aus")] => Ok(Befehl::Verbesserungen {
            id: (*id).to_string(),
            an: *a == "an",
        }),
        ["kamera-standard", nr, regler, wert] => {
            let nr: usize = nr
                .parse()
                .ok()
                .filter(|n| *n >= 1)
                .ok_or_else(|| format!("Kamera-Nummer ab 1 erwartet, nicht „{nr}“"))?;
            let regler = steuerung::regler_finden(regler)
                .ok_or_else(|| format!("unbekannter Regler „{regler}“ (Liste: somika hilfe)"))?;
            let aktion = if *wert == "entfernen" {
                steuerung::StandardAktion::Entfernen
            } else {
                steuerung::StandardAktion::Setzen(
                    wert.parse()
                        .map_err(|_| format!("Zahl oder „entfernen“ erwartet, nicht „{wert}“"))?,
                )
            };
            Ok(Befehl::KameraStandard { nr, regler, aktion })
        }
        ["verstaerkung"] => Ok(Befehl::Verstaerkung),
        ["konsole"] => Ok(Befehl::Konsole),
        ["einstellungen"] => Ok(Befehl::Einstellungen {
            zuruecksetzen: false,
        }),
        ["einstellungen", "zuruecksetzen"] => Ok(Befehl::Einstellungen {
            zuruecksetzen: true,
        }),
        ["mono"] => Ok(Befehl::Mono { an: None }),
        ["mono", "an"] => Ok(Befehl::Mono { an: Some(true) }),
        ["mono", "aus"] => Ok(Befehl::Mono { an: Some(false) }),
        ["ducking"] => Ok(Befehl::Ducking { wert: None }),
        ["ducking", w] => Ok(Befehl::Ducking {
            wert: Some(steuerung::ducking_wert(w).ok_or_else(|| {
                format!("stumm, 80, 50, nichts oder standard erwartet, nicht „{w}“")
            })?),
        }),
        _ => Err(format!("unbekannter Aufruf: {}\n\n{HILFE}", a.join(" "))),
    }
}

fn ausfuehren(a: &[String]) -> Result<(), String> {
    match befehl_lesen(a)? {
        Befehl::Fenster => fenster(),
        Befehl::Hilfe => {
            zeile!("{HILFE}");
            Ok(())
        }
        Befehl::Version => {
            zeile!("somika {VERSION}");
            Ok(())
        }
        Befehl::Probe { datei } => probe(datei.as_deref()),
        Befehl::Standard { id, rollen } => standard(&id, &rollen),
        Befehl::KameraListe => kamera_liste(),
        Befehl::Audiogeraet { id, an } => audiogeraet(&id, an, false),
        Befehl::Verbesserungen { id, an } => audiogeraet(&id, an, true),
        Befehl::KameraStandard { nr, regler, aktion } => kamera_standard(nr, regler, aktion),
        Befehl::Mono { an } => mono(an),
        Befehl::Ducking { wert } => ducking(wert),
        Befehl::Verstaerkung => verstaerkung_liste(),
        Befehl::Konsole => konsole(),
        Befehl::Einstellungen { zuruecksetzen } => einstellungen_befehl(zuruecksetzen),
    }
}

/// `somika einstellungen [zuruecksetzen]` (plattformunabhängig, nur Dateien).
fn einstellungen_befehl(zuruecksetzen: bool) -> Result<(), String> {
    if zuruecksetzen {
        let weg = einstellungen::zuruecksetzen();
        if weg.is_empty() {
            zeile!("Keine somika.ini vorhanden; somika ist schon auf Werkseinstellungen.");
        }
        for p in weg {
            zeile!("Gelöscht: {}", p.display());
        }
        return Ok(());
    }
    match einstellungen::pfad() {
        Some(p) if p.is_file() => {
            zeile!("Datei: {}\n", p.display());
            text!("{}", einstellungen::laden().text());
        }
        Some(p) => zeile!(
            "Noch keine somika.ini. Sie entsteht beim Schließen des Fensters, bevorzugt hier:\n{}",
            p.display()
        ),
        None => zeile!("Kein Ort für somika.ini gefunden."),
    }
    Ok(())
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
        None => zeile!("{md}"),
        Some(pfad) => {
            std::fs::write(pfad, md.as_bytes()).map_err(|e| format!("{pfad}: {e}"))?;
            zeile!("Bericht geschrieben: {pfad}");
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
    zeile!("Standardgerät gesetzt ({rollen}): {id}");
    Ok(())
}

/// `somika audiogeraet <id> an|aus` (ab 0.3.7): Audiogerät aktivieren bzw. deaktivieren;
/// `somika audioverbesserungen <id> an|aus` (ab 0.3.8, `fx`): Audioverbesserungen umschalten. Als
/// der Benutzer, der es aufruft (keine UAC-Abfrage; dafür ist das Fenster da).
#[cfg(windows)]
fn audiogeraet(id: &str, an: bool, fx: bool) -> Result<(), String> {
    let _com = vorbereiten()?;
    let r = if fx {
        win::policy_config::verbesserungen_setzen(id, an)
    } else {
        win::policy_config::sichtbar_setzen(id, an)
    };
    match r {
        Ok(()) => {
            let was = match (fx, an) {
                (true, true) => "Audioverbesserungen eingeschaltet",
                (true, false) => "Audioverbesserungen ausgeschaltet",
                (false, true) => "aktiviert",
                (false, false) => "deaktiviert",
            };
            zeile!("{id}: {was}");
            Ok(())
        }
        Err(e) if e.code() == windows::Win32::Foundation::E_ACCESSDENIED => Err(format!(
            "{} – braucht Administratorrechte (Eingabeaufforderung „Als Administrator ausführen“)",
            win::fehler(&e)
        )),
        Err(e) => Err(win::fehler(&e)),
    }
}

#[cfg(not(windows))]
fn audiogeraet(_id: &str, _an: bool, _fx: bool) -> Result<(), String> {
    Err("somika läuft nur unter Windows 11.".into())
}

/// Fenster: wie `vorbereiten`, aber COM im Single-Thread-Apartment (für die Oberfläche).
#[cfg(windows)]
fn fenster() -> Result<(), String> {
    win::system::dll_suchpfad_haerten().map_err(|e| win::fehler(&e))?;
    // Sprache der Oberfläche (ab 0.4.5): somika.ini, sonst Anzeigesprache von Windows
    let ini = einstellungen::laden();
    sprache::setzen(sprache::waehlen(
        ini.wert(sprache::ABSCHNITT, sprache::SCHLUESSEL),
        win::system::anzeigesprache(),
    ));
    let build = win::system::build()?;
    if build < win::system::MINDEST_BUILD {
        return Err(sprache::f(
            "somika braucht Windows 11 24H2 (Build {}) oder neuer; gefunden: Build {}.",
            "somika needs Windows 11 24H2 (build {}) or later; found: build {}.",
            &[&win::system::MINDEST_BUILD, &build],
        ));
    }
    let _com = win::com::Com::starten_sta().map_err(|e| win::fehler(&e))?;
    win::fenster::starten(VERSION)
}

#[cfg(not(windows))]
fn fenster() -> Result<(), String> {
    Err("somika läuft nur unter Windows 11.".into())
}

#[cfg(windows)]
fn kamera_liste() -> Result<(), String> {
    let _com = vorbereiten()?;
    let _mf = win::com::MediaFoundation::starten().map_err(|e| win::fehler(&e))?;
    let kameras = win::kamera::standardwerte_lesen().map_err(|e| win::fehler(&e))?;
    if kameras.is_empty() {
        zeile!("keine Kamera gefunden");
    }
    for (i, (name, werte)) in kameras.iter().enumerate() {
        zeile!("Kamera {}: {name}", i + 1);
        match werte {
            Err(e) => zeile!("  Standardwerte nicht lesbar: {e}"),
            Ok(w) if w.is_empty() => zeile!("  keine Standardwerte gespeichert"),
            Ok(w) => {
                for z in w {
                    zeile!("  {z}");
                }
            }
        }
    }
    Ok(())
}

#[cfg(windows)]
fn kamera_standard(
    nr: usize,
    regler: steuerung::KameraRegler,
    aktion: steuerung::StandardAktion,
) -> Result<(), String> {
    let _com = vorbereiten()?;
    let _mf = win::com::MediaFoundation::starten().map_err(|e| win::fehler(&e))?;
    let text = win::kamera::standardwert_aendern(nr, regler, aktion)?;
    zeile!("{text}");
    Ok(())
}

#[cfg(windows)]
fn mono(an: Option<bool>) -> Result<(), String> {
    let _com = vorbereiten()?;
    let vorher = win::system::audio_zahl(steuerung::MONO)?;
    let text = |w: Option<u32>| if w.unwrap_or(0) != 0 { "an" } else { "aus" };
    match an {
        None => zeile!("Monoaudio: {} (Registry: {vorher:?})", text(vorher)),
        Some(an) => {
            win::system::audio_zahl_setzen(steuerung::MONO, Some(u32::from(an)))?;
            let nachher = win::system::audio_zahl(steuerung::MONO)?;
            zeile!(
                "Monoaudio: vorher {}, jetzt {} (Registry gelesen: {nachher:?}).\n\
                 Zurückstellen: somika mono {}",
                text(vorher),
                text(nachher),
                text(vorher)
            );
        }
    }
    Ok(())
}

#[cfg(windows)]
fn ducking(wert: Option<Option<u32>>) -> Result<(), String> {
    let _com = vorbereiten()?;
    let vorher = win::system::audio_zahl(steuerung::DUCKING)?;
    match wert {
        None => zeile!(
            "Kommunikationsaktivität: {} (Registry: {vorher:?})",
            steuerung::ducking_text(vorher)
        ),
        Some(w) => {
            win::system::audio_zahl_setzen(steuerung::DUCKING, w)?;
            let nachher = win::system::audio_zahl(steuerung::DUCKING)?;
            zeile!(
                "Kommunikationsaktivität: vorher „{}“, jetzt „{}“ (Registry gelesen: {nachher:?}).\n\
                 Zurückstellen: somika ducking {}",
                steuerung::ducking_text(vorher),
                steuerung::ducking_text(nachher),
                steuerung::ducking_wort(vorher)
            );
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn kamera_liste() -> Result<(), String> {
    Err("somika läuft nur unter Windows 11.".into())
}

#[cfg(not(windows))]
fn kamera_standard(
    _nr: usize,
    _regler: steuerung::KameraRegler,
    _aktion: steuerung::StandardAktion,
) -> Result<(), String> {
    Err("somika läuft nur unter Windows 11.".into())
}

#[cfg(windows)]
fn verstaerkung_liste() -> Result<(), String> {
    let _com = vorbereiten()?;
    let geraete = win::audio::aktive_geraete(false).map_err(|e| win::fehler(&e))?;
    if geraete.is_empty() {
        zeile!("Kein aktives Mikrofon gefunden.");
    }
    for g in geraete {
        zeile!("{}{}", g.name, if g.standard { " (Standard)" } else { "" });
        let endpunkt = win::audio::Endpunkt::oeffnen(&g.id)
            .ok()
            .and_then(|e| e.bereich_db());
        if let Some((min, max)) = endpunkt {
            zeile!(
                "  normale Lautstärke: {} bis {}",
                verstaerkung::text(min),
                verstaerkung::text(max)
            );
        }
        match win::topologie::knoten(&g.id) {
            Ok(k) => {
                for k in &k {
                    let bereich =
                        k.stufe
                            .as_ref()
                            .map_or(String::new(), |(_, (min, max, schritt))| {
                                let jetzt = k
                                    .jetzt_db()
                                    .and_then(|r| r.ok())
                                    .map_or_else(|| "?".into(), verstaerkung::text);
                                format!(
                                    ": {} bis {}, Schritt {schritt} dB, jetzt {jetzt}",
                                    verstaerkung::text(*min),
                                    verstaerkung::text(*max)
                                )
                            });
                    zeile!("  {:>2}. {} „{}“{bereich}", k.abstand, k.art, k.name);
                }
            }
            Err(e) => zeile!("  Topologie nicht lesbar: {}", win::fehler(&e)),
        }
        match win::topologie::Verstaerkung::finden(&g.id, endpunkt) {
            Ok(Some(v)) => zeile!(
                "  → Mikrofonverstärkung: „{}“, {} bis {}\n",
                v.teil.name,
                verstaerkung::text(v.teil.bereich.0),
                verstaerkung::text(v.teil.bereich.1)
            ),
            Ok(None) => zeile!("  → keine Mikrofonverstärkung gefunden\n"),
            Err(e) => zeile!("  → Fehler: {}\n", win::fehler(&e)),
        }
    }
    Ok(())
}

#[cfg(windows)]
fn konsole() -> Result<(), String> {
    let i = win::system::konsolen_info();
    zeile!(
        "Ausgabe: {}",
        if i.konsole {
            "Konsole (Unicode)"
        } else {
            "umgeleitet (Pipe oder Datei)"
        }
    );
    zeile!("Codepage der Konsole: {}", i.konsole_cp);
    zeile!("OEM-Codepage: {}, ANSI-Codepage: {}", i.oem_cp, i.ansi_cp);
    if !i.konsole {
        zeile!("somika wandelt um in Codepage: {}", i.ziel_cp);
    }
    zeile!("Probe: Lautstärke, Größe, Übernehmen, „Anführungszeichen“, → Pfeil");
    Ok(())
}

#[cfg(not(windows))]
fn konsole() -> Result<(), String> {
    zeile!("Probe: Lautstärke, Größe, Übernehmen, „Anführungszeichen“, → Pfeil");
    Ok(())
}

#[cfg(not(windows))]
fn verstaerkung_liste() -> Result<(), String> {
    Err("somika läuft nur unter Windows 11.".into())
}

#[cfg(not(windows))]
fn mono(_an: Option<bool>) -> Result<(), String> {
    Err("somika läuft nur unter Windows 11.".into())
}

#[cfg(not(windows))]
fn ducking(_wert: Option<Option<u32>>) -> Result<(), String> {
    Err("somika läuft nur unter Windows 11.".into())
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
        assert_eq!(befehl_lesen(&s(&[])), Ok(Befehl::Fenster));
        assert_eq!(befehl_lesen(&s(&["hilfe"])), Ok(Befehl::Hilfe));
        assert_eq!(
            befehl_lesen(&s(&["einstellungen", "zuruecksetzen"])),
            Ok(Befehl::Einstellungen {
                zuruecksetzen: true
            })
        );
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
        assert_eq!(
            befehl_lesen(&s(&["audiogeraet", "{0.0.0}.{x}", "aus"])),
            Ok(Befehl::Audiogeraet {
                id: "{0.0.0}.{x}".into(),
                an: false
            })
        );
        assert!(befehl_lesen(&s(&["audiogeraet", "x"])).is_err());
        assert_eq!(
            befehl_lesen(&s(&["audioverbesserungen", "{0.0.0}.{x}", "an"])),
            Ok(Befehl::Verbesserungen {
                id: "{0.0.0}.{x}".into(),
                an: true
            })
        );
        assert!(befehl_lesen(&s(&["audiogeraet", "x", "weg"])).is_err());
        assert!(befehl_lesen(&s(&["loeschen"])).is_err());
        assert_eq!(
            befehl_lesen(&s(&["kamera-standard"])),
            Ok(Befehl::KameraListe)
        );
        assert_eq!(
            befehl_lesen(&s(&["kamera-standard", "1", "Helligkeit", "160"])),
            Ok(Befehl::KameraStandard {
                nr: 1,
                regler: steuerung::regler_finden("helligkeit").unwrap(),
                aktion: steuerung::StandardAktion::Setzen(160)
            })
        );
        assert_eq!(
            befehl_lesen(&s(&["kamera-standard", "2", "belichtung", "-7"])),
            Ok(Befehl::KameraStandard {
                nr: 2,
                regler: steuerung::regler_finden("belichtung").unwrap(),
                aktion: steuerung::StandardAktion::Setzen(-7)
            })
        );
        assert_eq!(
            befehl_lesen(&s(&["kamera-standard", "1", "kontrast", "entfernen"])),
            Ok(Befehl::KameraStandard {
                nr: 1,
                regler: steuerung::regler_finden("kontrast").unwrap(),
                aktion: steuerung::StandardAktion::Entfernen
            })
        );
        assert!(befehl_lesen(&s(&["kamera-standard", "0", "kontrast", "1"])).is_err());
        assert!(befehl_lesen(&s(&["kamera-standard", "1", "lautstaerke", "1"])).is_err());
        assert!(befehl_lesen(&s(&["kamera-standard", "1", "kontrast", "x"])).is_err());
        assert_eq!(
            befehl_lesen(&s(&["mono", "an"])),
            Ok(Befehl::Mono { an: Some(true) })
        );
        assert_eq!(befehl_lesen(&s(&["mono"])), Ok(Befehl::Mono { an: None }));
        assert_eq!(
            befehl_lesen(&s(&["verstaerkung"])),
            Ok(Befehl::Verstaerkung)
        );
        assert_eq!(befehl_lesen(&s(&["konsole"])), Ok(Befehl::Konsole));
        assert!(befehl_lesen(&s(&["mono", "ja"])).is_err());
        assert_eq!(
            befehl_lesen(&s(&["ducking", "standard"])),
            Ok(Befehl::Ducking { wert: Some(None) })
        );
        assert!(befehl_lesen(&s(&["ducking", "70"])).is_err());
    }

    #[test]
    fn zeit() {
        assert_eq!(zeit_text(0), "1970-01-01 00:00 UTC");
        assert_eq!(zeit_text(1_797_379_200), "2026-12-16 00:00 UTC");
        assert_eq!(zeit_text(951_782_400 + 3_661), "2000-02-29 01:01 UTC");
    }
}
