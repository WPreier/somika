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
/// Höchstens so viele Werte in einem Aufruf (somika kennt 18 Regler).
pub const HOECHSTENS: usize = 32;
/// Längster symbolischer Link, den der erhöhte Prozess annimmt.
pub const LINK_LAENGE: usize = 512;

/// Rückgabewerte des erhöhten Prozesses. 1 bis 99: so viele Werte nahm Windows nicht an.
pub const OK: u32 = 0;
pub const ARGUMENTE: u32 = 100;
pub const KAMERA_FEHLT: u32 = 101;
pub const FRAME_SERVER: u32 = 102;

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
    match code {
        OK if anzahl == 0 => format!(
            "{kamera}: gespeicherte Standardwerte entfernt; die Kamera nimmt beim nächsten Öffnen \
             wieder ihre eigenen."
        ),
        OK => format!("{kamera}: {anzahl} Werte als Standard für alle Apps gespeichert."),
        1..=99 => format!(
            "{kamera}: {} von {anzahl} Werten als Standard für alle Apps gespeichert; {code} \
             nahm Windows nicht an.",
            anzahl.saturating_sub(code as usize)
        ),
        ARGUMENTE => format!("{kamera}: nicht gespeichert (Angaben abgelehnt)."),
        KAMERA_FEHLT => format!("{kamera}: nicht gespeichert (Kamera nicht gefunden)."),
        FRAME_SERVER => format!("{kamera}: nicht gespeichert (Frame Server von Windows)."),
        ABGEBROCHEN => "Abgebrochen: Ohne Administratorrechte speichert Windows keine \
                        Kamera-Standardwerte."
            .to_string(),
        c => format!("{kamera}: nicht gespeichert (Rückgabewert 0x{c:08X})."),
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
}
