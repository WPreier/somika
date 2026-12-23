// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Info-Dialog „Über somika“ (M2-6, ab 0.1.11; Audit 2026-12-19, M-5; cra/03 A-03): Version,
//! Hersteller, Lizenz, Updates und Links. Reine Texte ohne Windows-Code, daher unter Linux
//! getestet; angezeigt wird der Dialog in `win::fenster`.

/// Neue Versionen und Versionshinweise
pub const RELEASES: &str = "https://github.com/WPreier/somika/releases";
/// Sicherheitslücken melden (SECURITY.md, vertraulich über GitHub)
pub const SICHERHEIT: &str = "https://github.com/WPreier/somika/security/policy";
/// Quellcode und Doku
pub const QUELLCODE: &str = "https://github.com/WPreier/somika";
/// Lizenztext
pub const LIZENZ: &str = "https://www.apache.org/licenses/LICENSE-2.0";

/// Nur diese Links öffnet der Dialog (im Browser, auf Klick des Nutzers).
pub const LINKS: [&str; 4] = [RELEASES, SICHERHEIT, QUELLCODE, LIZENZ];

/// Darf dieser Link geöffnet werden? Nur genau die Links aus `LINKS`.
pub fn link_erlaubt(url: &str) -> bool {
    LINKS.contains(&url)
}

/// Architektur so, wie sie im Dateinamen der exe steht (x64, ARM64).
pub fn architektur(arch: &str) -> &str {
    match arch {
        "x86_64" => "x64",
        "aarch64" => "ARM64",
        andere => andere,
    }
}

/// Überschrift des Dialogs.
pub fn ueberschrift(version: &str) -> String {
    format!("somika {version}")
}

/// Inhalt des Dialogs mit Links (`<a href="…">…</a>`, wie es der Task-Dialog von Windows
/// erwartet). `einstellungen`: Ort der somika.ini, falls bekannt.
pub fn inhalt(version: &str, arch: &str, einstellungen: Option<&str>) -> String {
    use crate::sprache::{f, t};
    let a = architektur(arch);
    let datei = match einstellungen {
        Some(p) => f(
            "Einstellungen (Fensterlage): {}",
            "Settings (window position): {}",
            &[&p],
        ),
        None => t(
            "Einstellungen (Fensterlage): noch keine gespeichert",
            "Settings (window position): none saved yet",
        )
        .to_string(),
    };
    let intro = t(
        "Sound, Mikrofon und Kamera unter Windows 11 auf einer Seite.",
        "Sound, microphone and camera on Windows 11 on one page.",
    );
    let ver = f("Version {} für {}", "Version {} for {}", &[&version, &a]);
    let herst = t(
        "Hersteller: Wolfgang Preier, Penguin Power Communication (PPC)",
        "Manufacturer: Wolfgang Preier, Penguin Power Communication (PPC)",
    );
    let mit = t(
        "Mitautor: Claude (Anthropic)",
        "Co-author: Claude (Anthropic)",
    );
    let liz = t("Lizenz", "Licence");
    let code = t("Quellcode", "source code");
    let hinweis = t(
        "somika sucht nicht selbst nach Updates und verbindet sich nie mit dem Internet. Neue Versionen:",
        "somika does not look for updates itself and never connects to the internet. New versions:",
    );
    let luecke = t(
        "Sicherheitslücke gefunden?",
        "Found a security vulnerability?",
    );
    let melden = t("Vertraulich melden", "Report it privately");
    format!(
        "{intro}\n\n\
         {ver}\n\
         {herst}\n\
         {mit}\n\
         {liz}: <a href=\"{LIZENZ}\">Apache-2.0</a>, <a href=\"{QUELLCODE}\">{code}</a>\n\n\
         {hinweis} <a href=\"{RELEASES}\">GitHub › Releases</a>\n\
         {luecke} <a href=\"{SICHERHEIT}\">{melden}</a>\n\n\
         {datei}"
    )
}

/// Fußzeile des Dialogs.
pub const FUSS: &str = "Sicherheitsupdates 5 Jahre ab Version 1.0.0. Links öffnen den Browser.";

/// Fußzeile in der Sprache der Oberfläche (ab 0.4.5).
pub fn fuss() -> &'static str {
    crate::sprache::t(
        FUSS,
        "Security updates for 5 years from version 1.0.0. Links open the browser.",
    )
}

/// Inhalt ohne Links (Rückfall, wenn Windows den Task-Dialog nicht zeigen kann).
pub fn ohne_links(text: &str) -> String {
    let mut aus = String::new();
    let mut rest = text;
    while let Some(a) = rest.find("<a href=\"") {
        aus.push_str(&rest[..a]);
        let nach = &rest[a + 9..];
        let Some(ende_url) = nach.find("\">") else {
            rest = nach;
            break;
        };
        let url = &nach[..ende_url];
        let nach = &nach[ende_url + 2..];
        let Some(ende) = nach.find("</a>") else {
            rest = nach;
            break;
        };
        aus.push_str(&nach[..ende]);
        aus.push_str(" (");
        aus.push_str(url);
        aus.push(')');
        rest = &nach[ende + 4..];
    }
    aus.push_str(rest);
    aus
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links() {
        for l in LINKS {
            assert!(link_erlaubt(l));
            assert!(l.starts_with("https://"));
        }
        assert!(!link_erlaubt(
            "https://github.com/WPreier/somika/releases/x"
        ));
        assert!(!link_erlaubt("file:///C:/Windows/system32/cmd.exe"));
        assert!(!link_erlaubt(""));
    }

    #[test]
    fn text() {
        let t = inhalt("0.1.11", "x86_64", Some(r"C:\somika\somika.ini"));
        assert!(t.contains("Version 0.1.11 für x64"));
        assert!(t.contains(r"C:\somika\somika.ini"));
        assert!(t.contains("Wolfgang Preier"));
        // jeder Link im Text ist erlaubt
        for teil in t.split("<a href=\"").skip(1) {
            let url = &teil[..teil.find('"').unwrap()];
            assert!(link_erlaubt(url), "{url}");
        }
        assert_eq!(t.matches("<a href=").count(), 4);
        assert!(inhalt("1.0.0", "aarch64", None).contains("für ARM64"));
        assert!(inhalt("1.0.0", "aarch64", None).contains("noch keine gespeichert"));
        assert_eq!(ueberschrift("0.1.11"), "somika 0.1.11");
    }

    #[test]
    fn rueckfall_ohne_links() {
        assert_eq!(
            ohne_links("A <a href=\"https://x\">B</a> C"),
            "A B (https://x) C"
        );
        let t = ohne_links(&inhalt("0.1.11", "x86_64", None));
        assert!(!t.contains("<a") && !t.contains("</a>"));
        assert!(t.contains(&format!("GitHub › Releases ({RELEASES})")));
        assert_eq!(ohne_links("kaputt <a href=\"x"), "kaputt x");
        assert_eq!(architektur("riscv64"), "riscv64");
    }
}
