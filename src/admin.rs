// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Administrator-Aufruf `somika --admin <aktion> …` (ab 0.3.4, M4; Risikobewertung R-03).
//!
//! Manches speichert Windows nur mit Administratorrechten, z. B. Kamera-Standardwerte für alle
//! Apps (Befund W-42b). somika selbst läuft immer als normaler Benutzer (`asInvoker`); für genau
//! eine solche Aktion startet das Fenster sich selbst noch einmal mit UAC-Abfrage. Der erhöhte
//! Prozess öffnet kein Fenster, prüft **alles** erneut (er traut dem Aufrufer nicht), führt nur
//! eine Aktion aus der festen Liste aus und meldet das Ergebnis als Rückgabewert.
//!
//! Dieses Modul ist reine Rechnung (unter Linux getestet): Angaben lesen und prüfen, Kommandozeile
//! bauen, Rückgabewerte deuten. Die Ausführung steht in `win::admin`.

use crate::regler::{Info, Vorgabe};
use crate::steuerung;

/// Kamera-Standardwerte für alle Apps speichern.
pub const KAMERA_VORGABEN: &str = "kamera-vorgaben";
/// Alle Kamera-Standardwerte einer Kamera entfernen.
pub const KAMERA_ENTFERNEN: &str = "kamera-vorgaben-entfernen";
/// Audiogerät deaktivieren bzw. wieder aktivieren (ab 0.3.7, M4-3; wie „Nicht zulassen“ /
/// „Zulassen“ in den Windows-Einstellungen).
pub const AUDIO_AUS: &str = "audio-deaktivieren";
pub const AUDIO_AN: &str = "audio-aktivieren";
/// Audioverbesserungen eines Geräts ein- bzw. ausschalten (ab 0.3.8, M4-4; wie der Schalter
/// „Audioverbesserungen“ in den Windows-Einstellungen).
pub const FX_AN: &str = "audio-verbesserungen-an";
pub const FX_AUS: &str = "audio-verbesserungen-aus";
/// Audiogerät umbenennen (ab 0.3.10, M4-4; wie „Umbenennen“ in den Windows-Einstellungen).
pub const AUDIO_NAME: &str = "audio-umbenennen";
/// Längste Geräte-ID eines Audio-Endpunkts, die der erhöhte Prozess annimmt.
pub const ID_LAENGE: usize = 128;
/// Höchstens so viele Werte in einem Aufruf (somika kennt 18 Regler).
pub const HOECHSTENS: usize = 32;
/// Längster symbolischer Link, den der erhöhte Prozess annimmt.
pub const LINK_LAENGE: usize = 512;

/// Rückgabewerte des erhöhten Prozesses. 1 bis 99: so viele Werte nahm Windows nicht an.
pub const OK: u32 = 0;
pub const ARGUMENTE: u32 = 100;
pub const KAMERA_FEHLT: u32 = 101;
pub const FRAME_SERVER: u32 = 102;
/// Audiogerät gibt es nicht oder nicht im passenden Zustand (schon aus bzw. schon an).
pub const GERAET_FEHLT: u32 = 103;
/// Windows hat das Ein- oder Ausschalten des Audiogeräts abgelehnt.
pub const AUDIO: u32 = 104;

/// Was der erhöhte Prozess tun soll.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Auftrag {
    /// Werte als Standard für alle Apps speichern. `None` beim Wert: „Auto“.
    Vorgaben {
        link: String,
        werte: Vec<(steuerung::KameraRegler, Option<i32>)>,
    },
    /// Alle gespeicherten Standardwerte der Kamera entfernen.
    Entfernen { link: String },
    /// Audiogerät aktivieren (`an`) oder deaktivieren.
    Audio { id: String, an: bool },
    /// Audioverbesserungen eines aktiven Geräts ein- (`an`) oder ausschalten.
    Verbesserungen { id: String, an: bool },
    /// Audiogerät umbenennen (erster Teil des Namens, wie in den Windows-Einstellungen).
    Umbenennen { id: String, name: String },
}

/// Ist das eine Geräte-ID eines Audio-Endpunkts, wie Windows sie liefert
/// (`{0.0.0.00000000}.{8b2a…-…}`)? Nur Ziffern, Hex-Buchstaben, Punkt, Bindestrich und
/// geschweifte Klammern.
pub fn id_ok(id: &str) -> bool {
    id.starts_with("{0.0.")
        && id.len() <= ID_LAENGE
        && id.ends_with('}')
        && id
            .chars()
            .all(|c| c.is_ascii_hexdigit() || matches!(c, '.' | '-' | '{' | '}'))
}

/// Ist das ein symbolischer Link einer Kamera, wie Windows ihn liefert? Nur Zeichen, die sich
/// sicher in einer Kommandozeile übergeben lassen: kein Anführungszeichen, kein Steuerzeichen,
/// kein `\` am Ende (das würde das schließende Anführungszeichen schützen).
pub fn link_ok(l: &str) -> bool {
    l.starts_with(r"\\?\")
        && l.len() <= LINK_LAENGE
        && !l.ends_with('\\')
        && l.chars().all(|c| !c.is_control() && c != '"' && c != ' ')
}

/// Angaben nach `--admin` lesen und prüfen. Unbekanntes wird abgelehnt, nicht übergangen.
pub fn lesen(a: &[&str]) -> Result<Auftrag, String> {
    match a {
        [aktion @ (AUDIO_AUS | AUDIO_AN), id] if id_ok(id) => Ok(Auftrag::Audio {
            id: (*id).to_string(),
            an: *aktion == AUDIO_AN,
        }),
        [AUDIO_NAME, id, name] if id_ok(id) && crate::eingabe::name_ok(name) => {
            Ok(Auftrag::Umbenennen {
                id: (*id).to_string(),
                name: (*name).to_string(),
            })
        }
        [aktion @ (FX_AUS | FX_AN), id] if id_ok(id) => Ok(Auftrag::Verbesserungen {
            id: (*id).to_string(),
            an: *aktion == FX_AN,
        }),
        [KAMERA_ENTFERNEN, link] if link_ok(link) => Ok(Auftrag::Entfernen {
            link: (*link).to_string(),
        }),
        [KAMERA_VORGABEN, link, werte @ ..] if link_ok(link) => {
            if werte.is_empty() || werte.len() > HOECHSTENS {
                return Err(format!("1 bis {HOECHSTENS} Werte erwartet"));
            }
            let mut liste: Vec<(steuerung::KameraRegler, Option<i32>)> = Vec::new();
            for w in werte {
                let (schluessel, zahl) = w
                    .split_once('=')
                    .ok_or_else(|| format!("„regler=wert“ erwartet, nicht „{w}“"))?;
                // nur die eigenen Kennungen (keine Umlaute, keine Großbuchstaben)
                let r = crate::regler::alle()
                    .into_iter()
                    .find(|r| r.schluessel == schluessel)
                    .ok_or_else(|| format!("unbekannter Regler „{schluessel}“"))?;
                if liste.iter().any(|(x, _)| x.schluessel == r.schluessel) {
                    return Err(format!("Regler „{schluessel}“ doppelt"));
                }
                let wert = match zahl {
                    "auto" => None,
                    z => Some(
                        z.parse::<i32>()
                            .map_err(|_| format!("Zahl oder „auto“ erwartet, nicht „{z}“"))?,
                    ),
                };
                liste.push((r, wert));
            }
            Ok(Auftrag::Vorgaben {
                link: (*link).to_string(),
                werte: liste,
            })
        }
        _ => Err("unbekannte oder ungültige Administrator-Aktion".into()),
    }
}

/// Angaben für den Aufruf (ohne `--admin`), passend zu `lesen`.
pub fn argumente(a: &Auftrag) -> Vec<String> {
    match a {
        Auftrag::Entfernen { link } => vec![KAMERA_ENTFERNEN.into(), link.clone()],
        Auftrag::Audio { id, an } => {
            vec![if *an { AUDIO_AN } else { AUDIO_AUS }.into(), id.clone()]
        }
        Auftrag::Verbesserungen { id, an } => {
            vec![if *an { FX_AN } else { FX_AUS }.into(), id.clone()]
        }
        Auftrag::Umbenennen { id, name } => vec![AUDIO_NAME.into(), id.clone(), name.clone()],
        Auftrag::Vorgaben { link, werte } => {
            let mut v = vec![KAMERA_VORGABEN.into(), link.clone()];
            v.extend(werte.iter().map(|(r, w)| match w {
                Some(z) => format!("{}={z}", r.schluessel),
                None => format!("{}=auto", r.schluessel),
            }));
            v
        }
    }
}

/// Kommandozeile für `ShellExecuteExW` (`lpParameters`): `--admin` und jede Angabe in
/// Anführungszeichen. Nur Angaben, die `link_ok` bzw. die Regler-Kennungen erlauben, daher ist
/// kein weiteres Maskieren nötig; alles andere ergibt None.
pub fn kommandozeile(a: &Auftrag) -> Option<String> {
    let teile = argumente(a);
    let sicher = |t: &str| !t.ends_with('\\') && t.chars().all(|c| !c.is_control() && c != '"');
    teile.iter().all(|t| sicher(t)).then(|| {
        std::iter::once("--admin".to_string())
            .chain(teile.iter().map(|t| format!("\"{t}\"")))
            .collect::<Vec<_>>()
            .join(" ")
    })
}

/// Die Vorgaben des Fensters als Auftrag.
pub fn auftrag(link: &str, vorgaben: &[Vorgabe]) -> Auftrag {
    Auftrag::Vorgaben {
        link: link.to_string(),
        werte: vorgaben
            .iter()
            .map(|v| (v.regler, (!v.auto).then_some(v.wert)))
            .collect(),
    }
}

/// Im erhöhten Prozess: gewünschte Werte gegen das prüfen, was die Kamera wirklich meldet.
/// Regler, die sie nicht hat, fallen weg (Zahl im zweiten Teil); Werte werden in ihren Bereich
/// gezwungen (R-05); „Auto“ nur, wo die Kamera Auto kann, sonst der jetzige Wert.
pub fn pruefen(
    werte: &[(steuerung::KameraRegler, Option<i32>)],
    vorhanden: &[Info],
) -> (Vec<Vorgabe>, usize) {
    let mut gut = Vec::new();
    let mut weg = 0;
    for (r, w) in werte {
        match vorhanden.iter().find(|i| i.regler == *r) {
            Some(i) => gut.push(Vorgabe {
                regler: *r,
                wert: i.begrenzen(w.unwrap_or(i.wert)),
                auto: w.is_none() && i.auto_moeglich,
            }),
            None => weg += 1,
        }
    }
    (gut, weg)
}

/// Rückgabewert des erhöhten Prozesses nach dem Speichern: Anzahl nicht gespeicherter Werte.
pub fn code_nach_speichern(abgelehnt: usize) -> u32 {
    abgelehnt.min(99) as u32
}

/// `ERROR_CANCELLED` als HRESULT: der Nutzer hat die UAC-Abfrage abgelehnt.
pub const ABGEBROCHEN: u32 = 0x8007_04C7;

/// Meldung im Fenster zum Rückgabewert (`code`) des erhöhten Prozesses. `anzahl`: so viele Werte
/// wurden geschickt (0 beim Entfernen).
pub fn ergebnis_text(kamera: &str, anzahl: usize, code: u32) -> String {
    use crate::sprache::{f, t};
    match code {
        OK if anzahl == 0 => f(
            "{}: gespeicherte Standardwerte entfernt; die Kamera nimmt beim nächsten Öffnen \
             wieder ihre eigenen.",
            "{}: saved default values removed; the camera uses its own again the next time it is \
             opened.",
            &[&kamera],
        ),
        OK => f(
            "{}: {} Werte als Standard für alle Apps gespeichert.",
            "{}: {} values saved as defaults for all apps.",
            &[&kamera, &anzahl],
        ),
        1..=99 => {
            let ok = anzahl.saturating_sub(code as usize);
            f(
                "{}: {} von {} Werten als Standard für alle Apps gespeichert; {} nahm Windows \
                 nicht an.",
                "{}: {} of {} values saved as defaults for all apps; Windows did not accept {}.",
                &[&kamera, &ok, &anzahl, &code],
            )
        }
        ARGUMENTE => f(
            "{}: nicht gespeichert (Angaben abgelehnt).",
            "{}: not saved (values rejected).",
            &[&kamera],
        ),
        KAMERA_FEHLT => f(
            "{}: nicht gespeichert (Kamera nicht gefunden).",
            "{}: not saved (camera not found).",
            &[&kamera],
        ),
        FRAME_SERVER => f(
            "{}: nicht gespeichert (Frame Server von Windows).",
            "{}: not saved (Windows Frame Server).",
            &[&kamera],
        ),
        ABGEBROCHEN => t(
            "Abgebrochen: Ohne Administratorrechte speichert Windows keine Kamera-Standardwerte.",
            "Cancelled: without administrator rights Windows does not save camera default values.",
        )
        .to_string(),
        c => {
            let hex = format!("0x{c:08X}");
            f(
                "{}: nicht gespeichert (Rückgabewert {}).",
                "{}: not saved (return value {}).",
                &[&kamera, &hex],
            )
        }
    }
}

/// Meldung zum Ein- oder Ausschalten eines Audiogeräts (`code`: Rückgabewert des erhöhten
/// Prozesses bzw. `OK`, wenn es ohne ihn ging).
pub fn audio_text(geraet: &str, an: bool, code: u32) -> String {
    use crate::sprache::f;
    match (an, code) {
        (true, OK) => f("{}: aktiviert.", "{}: enabled.", &[&geraet]),
        (false, OK) => f(
            "{}: deaktiviert. Wieder einschalten: Rechtsklick auf die Geräteauswahl.",
            "{}: disabled. To enable it again: right-click on the device list.",
            &[&geraet],
        ),
        (true, GERAET_FEHLT) => f(
            "{}: nicht aktiviert (Gerät nicht gefunden oder schon aktiviert).",
            "{}: not enabled (device not found or already enabled).",
            &[&geraet],
        ),
        (false, GERAET_FEHLT) => f(
            "{}: nicht deaktiviert (Gerät nicht gefunden oder schon deaktiviert).",
            "{}: not disabled (device not found or already disabled).",
            &[&geraet],
        ),
        (true, AUDIO) => f(
            "{}: nicht aktiviert (Windows hat abgelehnt).",
            "{}: not enabled (Windows refused).",
            &[&geraet],
        ),
        (false, AUDIO) => f(
            "{}: nicht deaktiviert (Windows hat abgelehnt).",
            "{}: not disabled (Windows refused).",
            &[&geraet],
        ),
        (true, ARGUMENTE) => f(
            "{}: nicht aktiviert (Angaben abgelehnt).",
            "{}: not enabled (values rejected).",
            &[&geraet],
        ),
        (false, ARGUMENTE) => f(
            "{}: nicht deaktiviert (Angaben abgelehnt).",
            "{}: not disabled (values rejected).",
            &[&geraet],
        ),
        (true, ABGEBROCHEN) => f(
            "Abgebrochen: {} bleibt deaktiviert.",
            "Cancelled: {} stays disabled.",
            &[&geraet],
        ),
        (false, ABGEBROCHEN) => f(
            "Abgebrochen: {} bleibt aktiv.",
            "Cancelled: {} stays enabled.",
            &[&geraet],
        ),
        (true, c) => {
            let hex = format!("0x{c:08X}");
            f(
                "{}: nicht aktiviert (Rückgabewert {}).",
                "{}: not enabled (return value {}).",
                &[&geraet, &hex],
            )
        }
        (false, c) => {
            let hex = format!("0x{c:08X}");
            f(
                "{}: nicht deaktiviert (Rückgabewert {}).",
                "{}: not disabled (return value {}).",
                &[&geraet, &hex],
            )
        }
    }
}

/// Meldung zum Umschalten der Audioverbesserungen (`code` wie bei `audio_text`).
pub fn verbesserungen_text(geraet: &str, an: bool, code: u32) -> String {
    use crate::sprache::f;
    match (an, code) {
        (true, OK) => f(
            "{}: Audioverbesserungen eingeschaltet. Wirkt, sobald eine App das Gerät neu öffnet.",
            "{}: audio enhancements turned on. Takes effect as soon as an app opens the device \
             again.",
            &[&geraet],
        ),
        (false, OK) => f(
            "{}: Audioverbesserungen ausgeschaltet. Wirkt, sobald eine App das Gerät neu öffnet.",
            "{}: audio enhancements turned off. Takes effect as soon as an app opens the device \
             again.",
            &[&geraet],
        ),
        (true, GERAET_FEHLT) => f(
            "{}: Audioverbesserungen nicht eingeschaltet (Gerät nicht aktiv).",
            "{}: audio enhancements not turned on (device not active).",
            &[&geraet],
        ),
        (false, GERAET_FEHLT) => f(
            "{}: Audioverbesserungen nicht ausgeschaltet (Gerät nicht aktiv).",
            "{}: audio enhancements not turned off (device not active).",
            &[&geraet],
        ),
        (true, AUDIO) => f(
            "{}: Audioverbesserungen nicht eingeschaltet (Windows hat abgelehnt).",
            "{}: audio enhancements not turned on (Windows refused).",
            &[&geraet],
        ),
        (false, AUDIO) => f(
            "{}: Audioverbesserungen nicht ausgeschaltet (Windows hat abgelehnt).",
            "{}: audio enhancements not turned off (Windows refused).",
            &[&geraet],
        ),
        (true, ARGUMENTE) => f(
            "{}: Audioverbesserungen nicht eingeschaltet (Angaben abgelehnt).",
            "{}: audio enhancements not turned on (values rejected).",
            &[&geraet],
        ),
        (false, ARGUMENTE) => f(
            "{}: Audioverbesserungen nicht ausgeschaltet (Angaben abgelehnt).",
            "{}: audio enhancements not turned off (values rejected).",
            &[&geraet],
        ),
        (_, ABGEBROCHEN) => f(
            "Abgebrochen: Audioverbesserungen von {} unverändert.",
            "Cancelled: audio enhancements of {} unchanged.",
            &[&geraet],
        ),
        (true, c) => {
            let hex = format!("0x{c:08X}");
            f(
                "{}: Audioverbesserungen nicht eingeschaltet (Rückgabewert {}).",
                "{}: audio enhancements not turned on (return value {}).",
                &[&geraet, &hex],
            )
        }
        (false, c) => {
            let hex = format!("0x{c:08X}");
            f(
                "{}: Audioverbesserungen nicht ausgeschaltet (Rückgabewert {}).",
                "{}: audio enhancements not turned off (return value {}).",
                &[&geraet, &hex],
            )
        }
    }
}

/// Meldung zum Umbenennen (`code` wie bei `audio_text`).
pub fn name_text(geraet: &str, neu: &str, code: u32) -> String {
    use crate::sprache::f;
    match code {
        OK => f(
            "„{}“ heißt jetzt „{}“.",
            "“{}” is now called “{}”.",
            &[&geraet, &neu],
        ),
        GERAET_FEHLT => f(
            "{}: nicht umbenannt (Gerät nicht gefunden).",
            "{}: not renamed (device not found).",
            &[&geraet],
        ),
        AUDIO => f(
            "{}: nicht umbenannt (Windows hat abgelehnt).",
            "{}: not renamed (Windows refused).",
            &[&geraet],
        ),
        ARGUMENTE => f(
            "{}: nicht umbenannt (Name abgelehnt).",
            "{}: not renamed (name rejected).",
            &[&geraet],
        ),
        ABGEBROCHEN => f(
            "Abgebrochen: {} behält seinen Namen.",
            "Cancelled: {} keeps its name.",
            &[&geraet],
        ),
        c => {
            let hex = format!("0x{c:08X}");
            f(
                "{}: nicht umbenannt (Rückgabewert {}).",
                "{}: not renamed (return value {}).",
                &[&geraet, &hex],
            )
        }
    }
}

/// Meldung zum Ergebnis eines Audio-Auftrags (Gerät oder Audioverbesserungen).
pub fn auftrag_text(a: &Auftrag, geraet: &str, code: u32) -> String {
    match a {
        Auftrag::Verbesserungen { an, .. } => verbesserungen_text(geraet, *an, code),
        Auftrag::Audio { an, .. } => audio_text(geraet, *an, code),
        Auftrag::Umbenennen { name, .. } => name_text(geraet, name, code),
        _ => ergebnis_text(geraet, 0, code),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINK: &str = r"\\?\usb#vid_046d&pid_082d&mi_00#7&1f3a&0&0000#{e5323777-f976-4f5b-9b55-b94699c46e44}\global";

    fn r(s: &str) -> steuerung::KameraRegler {
        crate::regler::alle()
            .into_iter()
            .find(|r| r.schluessel == s)
            .expect("Regler")
    }

    #[test]
    fn links() {
        assert!(link_ok(LINK));
        assert!(!link_ok("C:\\Windows\\system32"));
        assert!(!link_ok(r"\\?\usb#x\"));
        assert!(!link_ok("\\\\?\\usb#\"x"));
        assert!(!link_ok("\\\\?\\usb# x"));
        assert!(!link_ok("\\\\?\\usb#\nx"));
        assert!(!link_ok(&format!(r"\\?\{}", "a".repeat(LINK_LAENGE))));
    }

    #[test]
    fn lesen_und_bauen_passen_zusammen() {
        let a = Auftrag::Vorgaben {
            link: LINK.into(),
            werte: vec![(r("helligkeit"), Some(150)), (r("fokus"), None)],
        };
        let teile = argumente(&a);
        assert_eq!(teile[2..], ["helligkeit=150", "fokus=auto"]);
        let s: Vec<&str> = teile.iter().map(String::as_str).collect();
        assert_eq!(lesen(&s), Ok(a.clone()));
        let k = kommandozeile(&a).expect("Zeile");
        assert!(k.starts_with("--admin \"kamera-vorgaben\" \"\\\\?\\usb#"));
        assert!(k.ends_with("\"helligkeit=150\" \"fokus=auto\""));
        let e = Auftrag::Entfernen { link: LINK.into() };
        let teile = argumente(&e);
        let s: Vec<&str> = teile.iter().map(String::as_str).collect();
        assert_eq!(lesen(&s), Ok(e));
    }

    #[test]
    fn lesen_lehnt_ab() {
        assert!(lesen(&[]).is_err());
        assert!(lesen(&["format-c", LINK]).is_err());
        assert!(lesen(&[KAMERA_ENTFERNEN]).is_err());
        assert!(lesen(&[KAMERA_ENTFERNEN, "C:\\x"]).is_err());
        assert!(lesen(&[KAMERA_ENTFERNEN, LINK, "mehr"]).is_err());
        assert!(lesen(&[KAMERA_VORGABEN, LINK]).is_err());
        assert!(lesen(&[KAMERA_VORGABEN, LINK, "helligkeit"]).is_err());
        assert!(lesen(&[KAMERA_VORGABEN, LINK, "Helligkeit=1"]).is_err());
        assert!(lesen(&[KAMERA_VORGABEN, LINK, "laut=1"]).is_err());
        assert!(lesen(&[KAMERA_VORGABEN, LINK, "helligkeit=1e3"]).is_err());
        assert!(lesen(&[KAMERA_VORGABEN, LINK, "helligkeit=1", "helligkeit=2"]).is_err());
        let viele = vec!["helligkeit=1"; HOECHSTENS + 1];
        let mut a = vec![KAMERA_VORGABEN, LINK];
        a.extend(viele);
        assert!(lesen(&a).is_err());
    }

    #[test]
    fn pruefen_gegen_die_kamera() {
        let h = Info::neu(r("helligkeit"), (0, 255, 1, 128), false, (128, false)).expect("h");
        let f = Info::neu(r("fokus"), (0, 250, 5, 0), true, (40, false)).expect("f");
        let werte = [
            (r("helligkeit"), Some(999)),
            (r("fokus"), None),
            (r("zoom"), Some(100)),
        ];
        let (gut, weg) = pruefen(&werte, &[h, f]);
        assert_eq!(weg, 1);
        assert_eq!((gut[0].wert, gut[0].auto), (255, false));
        assert_eq!((gut[1].wert, gut[1].auto), (40, true));
        // Auto ohne Fähigkeit: jetziger Wert, kein Auto
        let (gut, _) = pruefen(&[(r("helligkeit"), None)], &[h]);
        assert_eq!((gut[0].wert, gut[0].auto), (128, false));
    }

    #[test]
    fn texte() {
        assert!(ergebnis_text("C920", 9, OK).contains("9 Werte"));
        assert!(ergebnis_text("C920", 0, OK).contains("entfernt"));
        assert!(ergebnis_text("C920", 9, 2).contains("7 von 9"));
        assert!(ergebnis_text("C920", 9, ABGEBROCHEN).starts_with("Abgebrochen"));
        assert!(ergebnis_text("C920", 9, KAMERA_FEHLT).contains("nicht gefunden"));
        assert_eq!(code_nach_speichern(500), 99);
        let v = [Vorgabe {
            regler: r("fokus"),
            wert: 40,
            auto: true,
        }];
        assert_eq!(
            auftrag(LINK, &v),
            Auftrag::Vorgaben {
                link: LINK.into(),
                werte: vec![(r("fokus"), None)]
            }
        );
    }

    const ID: &str = "{0.0.0.00000000}.{8b2a3e5c-1f00-4d7e-9a1b-0c2d3e4f5a6b}";

    #[test]
    fn audiogeraet() {
        assert!(id_ok(ID));
        assert!(id_ok(
            "{0.0.1.00000000}.{8B2A3E5C-1F00-4D7E-9A1B-0C2D3E4F5A6B}"
        ));
        assert!(!id_ok("{0.0.0}.{x}"));
        assert!(!id_ok("{0.0.0.0}\\x}"));
        assert!(!id_ok("{0.0.0.0} {a}"));
        assert!(!id_ok("{0.0.0.0}\"\"}"));
        assert!(!id_ok(&format!("{{0.0.{}}}", "0".repeat(ID_LAENGE))));
        for an in [false, true] {
            let a = Auftrag::Audio { id: ID.into(), an };
            let teile = argumente(&a);
            let s: Vec<&str> = teile.iter().map(String::as_str).collect();
            assert_eq!(lesen(&s), Ok(a.clone()));
            assert!(kommandozeile(&a).unwrap().ends_with(&format!("\"{ID}\"")));
        }
        assert!(lesen(&[AUDIO_AUS]).is_err());
        assert!(lesen(&[AUDIO_AUS, ID, "mehr"]).is_err());
        assert!(lesen(&[AUDIO_AN, LINK]).is_err());
        assert!(lesen(&[KAMERA_ENTFERNEN, ID]).is_err());
        assert!(audio_text("Lautsprecher", false, OK).contains("Rechtsklick"));
        assert_eq!(audio_text("Mikrofon", true, OK), "Mikrofon: aktiviert.");
        assert!(audio_text("X", false, ABGEBROCHEN).contains("bleibt aktiv"));
        assert!(audio_text("X", true, GERAET_FEHLT).contains("schon aktiviert"));
        for an in [false, true] {
            let a = Auftrag::Verbesserungen { id: ID.into(), an };
            let teile = argumente(&a);
            let s: Vec<&str> = teile.iter().map(String::as_str).collect();
            assert_eq!(lesen(&s), Ok(a.clone()));
            assert!(auftrag_text(&a, "X", OK).contains("Audioverbesserungen"));
        }
        assert!(lesen(&[FX_AN, "{0.0.0}.{x}"]).is_err());
        assert!(verbesserungen_text("X", false, OK).contains("ausgeschaltet"));
        assert!(verbesserungen_text("X", true, ABGEBROCHEN).starts_with("Abgebrochen"));
        let a = Auftrag::Umbenennen {
            id: ID.into(),
            name: "Lautsprecher Büro".into(),
        };
        let teile = argumente(&a);
        let s: Vec<&str> = teile.iter().map(String::as_str).collect();
        assert_eq!(lesen(&s), Ok(a.clone()));
        assert!(
            kommandozeile(&a)
                .unwrap()
                .ends_with("\"Lautsprecher Büro\"")
        );
        assert!(auftrag_text(&a, "Digitale Ausgabe", OK).contains("heißt jetzt"));
        assert!(lesen(&[AUDIO_NAME, ID, "a\"b"]).is_err());
        assert!(lesen(&[AUDIO_NAME, ID, " x"]).is_err());
        assert!(lesen(&[AUDIO_NAME, ID]).is_err());
    }
}
