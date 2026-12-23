// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Lautstärkemixer (M2-4, ab 0.1.9): Audio-Sitzungen eines Ausgabegeräts zu Apps
//! zusammenfassen, benennen und ordnen. Reine Rechnung ohne Windows-Code, daher unter Linux
//! getestet; das Lesen und Setzen steht in `win::audio::Mixer`.

/// Eine Sitzung, wie Windows sie meldet (schon gelesen).
#[derive(Debug, Clone, PartialEq)]
pub struct Roh {
    /// Prozess-ID (0 bei den Systemsounds)
    pub prozess: u32,
    /// Anzeigename der Sitzung (oft leer oder ein Ressourcenverweis „@…“)
    pub anzeige: String,
    /// Dateiname der exe, z. B. „firefox.exe“ (None: nicht lesbar)
    pub exe: Option<String>,
    /// Windows kennzeichnet die Sitzung als Systemsounds
    pub system: bool,
    /// Sitzung ist abgelaufen (Programm beendet): wird nicht angezeigt
    pub beendet: bool,
    /// Lautstärke 0 bis 1
    pub lautstaerke: f32,
    pub stumm: bool,
}

/// Eine Zeile im Mixer: alle Sitzungen eines Prozesses.
#[derive(Debug, Clone, PartialEq)]
pub struct App {
    /// Prozess-ID; 0 = Systemsounds
    pub prozess: u32,
    pub name: String,
    /// Lautstärke der lautesten Sitzung (0 bis 1)
    pub lautstaerke: f32,
    /// Alle Sitzungen stumm
    pub stumm: bool,
    /// Indizes der Sitzungen in der Eingabeliste (zum Setzen)
    pub sitzungen: Vec<usize>,
}

/// Name der Systemsounds (wie im Windows-Lautstärkemixer)
pub const SYSTEMSOUNDS: &str = "Systemsounds";

/// Name der Systemsounds in der Sprache der Oberfläche (ab 0.4.5).
pub fn systemsounds() -> &'static str {
    crate::sprache::t(SYSTEMSOUNDS, "System sounds")
}

/// Anfang des Namens einer App, deren exe somika nicht kennt („Prozess 1234“).
fn prozess_praefix() -> &'static str {
    crate::sprache::t("Prozess ", "Process ")
}

/// Name einer Sitzung: Anzeigename, sonst exe ohne „.exe“, sonst „Prozess N“.
pub fn name(r: &Roh) -> String {
    if r.system || r.prozess == 0 {
        return systemsounds().into();
    }
    let a = r.anzeige.trim();
    if !a.is_empty() && !a.starts_with('@') {
        return a.into();
    }
    if let Some(exe) = r.exe.as_deref().map(str::trim).filter(|e| !e.is_empty()) {
        let stamm = match exe.len().checked_sub(4) {
            Some(n) if exe.is_char_boundary(n) && exe[n..].eq_ignore_ascii_case(".exe") => {
                &exe[..n]
            }
            _ => exe,
        };
        if !stamm.is_empty() {
            return stamm.into();
        }
    }
    format!("{}{}", prozess_praefix(), r.prozess)
}

/// Sitzungen zu Apps zusammenfassen: je Prozess eine Zeile, abgelaufene weglassen, Systemsounds
/// zuerst, danach nach Name (ohne Groß-/Kleinschreibung) und Prozess-ID. Kommt ein Name mehrfach
/// vor, steht die Prozess-ID dahinter.
pub fn apps(roh: &[Roh]) -> Vec<App> {
    let mut v: Vec<App> = Vec::new();
    for (i, r) in roh.iter().enumerate() {
        if r.beendet {
            continue;
        }
        let prozess = if r.system { 0 } else { r.prozess };
        let lautstaerke = if r.lautstaerke.is_finite() {
            r.lautstaerke.clamp(0.0, 1.0)
        } else {
            0.0
        };
        match v.iter_mut().find(|a| a.prozess == prozess) {
            Some(a) => {
                a.lautstaerke = a.lautstaerke.max(lautstaerke);
                a.stumm &= r.stumm;
                a.sitzungen.push(i);
                // ein lesbarer Anzeigename schlägt den exe-Namen
                let n = name(r);
                if a.name.starts_with(prozess_praefix()) && !n.starts_with(prozess_praefix()) {
                    a.name = n;
                }
            }
            None => v.push(App {
                prozess,
                name: name(r),
                lautstaerke,
                stumm: r.stumm,
                sitzungen: vec![i],
            }),
        }
    }
    v.sort_by(|a, b| {
        (a.prozess != 0)
            .cmp(&(b.prozess != 0))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then(a.prozess.cmp(&b.prozess))
    });
    let doppelt: Vec<bool> = v
        .iter()
        .map(|a| {
            v.iter()
                .filter(|b| b.name.eq_ignore_ascii_case(&a.name))
                .count()
                > 1
        })
        .collect();
    for (a, d) in v.iter_mut().zip(doppelt) {
        if d && a.prozess != 0 {
            a.name = format!("{} ({})", a.name, a.prozess);
        }
    }
    v
}

/// Gleiche Zeilen (Prozess und Name in derselben Reihenfolge)? Dann bleiben die Steuerelemente,
/// und nur die Werte werden nachgeführt.
pub fn gleiche_zeilen(a: &[App], b: &[App]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.prozess == y.prozess && x.name == y.name)
}

/// Text der Zeile unter dem Mixer: keine App, oder wie viele nicht hineinpassen.
pub fn rest_text(gesamt: usize, sichtbar: usize) -> String {
    if gesamt == 0 {
        crate::sprache::t(
            "Keine App nutzt gerade dieses Gerät.",
            "No app is using this device right now.",
        )
        .into()
    } else if sichtbar < gesamt {
        let n = gesamt - sichtbar;
        if n == 1 {
            crate::sprache::t(
                "+ 1 weitere App (Fenster höher ziehen)",
                "+ 1 more app (make the window taller)",
            )
            .into()
        } else {
            crate::sprache::f(
                "+ {} weitere Apps (Fenster höher ziehen)",
                "+ {} more apps (make the window taller)",
                &[&n],
            )
        }
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roh(prozess: u32, anzeige: &str, exe: Option<&str>) -> Roh {
        Roh {
            prozess,
            anzeige: anzeige.into(),
            exe: exe.map(Into::into),
            system: false,
            beendet: false,
            lautstaerke: 1.0,
            stumm: false,
        }
    }

    #[test]
    fn namen() {
        assert_eq!(name(&roh(0, "", None)), "Systemsounds");
        let mut s = roh(77, "@%SystemRoot%\\System32\\AudioSrv.Dll,-202", None);
        s.system = true;
        assert_eq!(name(&s), "Systemsounds");
        assert_eq!(name(&roh(10, "Musik", Some("x.exe"))), "Musik");
        assert_eq!(name(&roh(10, "@res,-1", Some("Firefox.EXE"))), "Firefox");
        assert_eq!(name(&roh(10, "  ", Some("tool"))), "tool");
        assert_eq!(name(&roh(10, "", Some(".exe"))), "Prozess 10");
        assert_eq!(name(&roh(10, "", Some("ä.exe"))), "ä");
        assert_eq!(name(&roh(10, "", Some("äö"))), "äö");
        assert_eq!(name(&roh(10, "", None)), "Prozess 10");
    }

    #[test]
    fn zusammenfassen_und_ordnen() {
        let mut a1 = roh(20, "", Some("zoom.exe"));
        a1.lautstaerke = 0.3;
        a1.stumm = true;
        let mut a2 = roh(20, "", Some("zoom.exe"));
        a2.lautstaerke = 0.8;
        let mut weg = roh(30, "", Some("alt.exe"));
        weg.beendet = true;
        let mut sys = roh(0, "", None);
        sys.lautstaerke = 2.0; // wird begrenzt
        let r = vec![a1, roh(5, "Browser", None), weg, a2, sys];
        let v = apps(&r);
        let namen: Vec<&str> = v.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(namen, ["Systemsounds", "Browser", "zoom"]);
        assert_eq!(v[0].lautstaerke, 1.0);
        assert_eq!(v[2].sitzungen, [0, 3]);
        assert_eq!(v[2].lautstaerke, 0.8);
        assert!(!v[2].stumm, "nur stumm, wenn alle Sitzungen stumm sind");
    }

    #[test]
    fn doppelte_namen_bekommen_die_prozess_id() {
        let v = apps(&[
            roh(9, "", Some("chrome.exe")),
            roh(3, "", Some("Chrome.exe")),
        ]);
        let namen: Vec<&str> = v.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(namen, ["Chrome (3)", "chrome (9)"]);
    }

    #[test]
    fn lesbarer_name_gewinnt() {
        let v = apps(&[roh(4, "", None), roh(4, "Spiel", None)]);
        assert_eq!(v[0].name, "Spiel");
        assert!(!apps(&[roh(4, "", None)])[0].stumm);
        let mut nan = roh(1, "x", None);
        nan.lautstaerke = f32::NAN;
        assert_eq!(apps(&[nan])[0].lautstaerke, 0.0);
    }

    #[test]
    fn zeilen_vergleichen() {
        let a = apps(&[roh(1, "a", None), roh(2, "b", None)]);
        let mut b = a.clone();
        b[0].lautstaerke = 0.1;
        assert!(gleiche_zeilen(&a, &b), "nur Werte geändert");
        b.pop();
        assert!(!gleiche_zeilen(&a, &b));
    }

    #[test]
    fn rest() {
        assert_eq!(rest_text(0, 0), "Keine App nutzt gerade dieses Gerät.");
        assert_eq!(rest_text(3, 3), "");
        assert_eq!(rest_text(4, 3), "+ 1 weitere App (Fenster höher ziehen)");
        assert_eq!(rest_text(5, 2), "+ 3 weitere Apps (Fenster höher ziehen)");
    }
}
