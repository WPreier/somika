// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Eingabefenster „Umbenennen“ (ab 0.3.10, M4-4): Vorlage für `DialogBoxIndirectParamW` und
//! Prüfung des neuen Namens. Reine Rechnung, unter Linux getestet; das Fenster selbst steht in
//! `win::fenster`.
//!
//! Die Vorlage ist ein `DLGTEMPLATE` mit vier `DLGITEMTEMPLATE` (Text, Eingabefeld, OK,
//! Abbrechen) in Dialogeinheiten, Schrift Segoe UI 9 pt. Jeder Eintrag beginnt auf einer
//! 4-Byte-Grenze (Windows verlangt das).

/// Längster Name, den somika annimmt (Windows zeigt längere Namen ohnehin gekürzt an).
pub const NAME_LAENGE: usize = 64;

/// Kennungen der Steuerelemente im Eingabefenster.
pub const ID_TEXT: u16 = 100;
pub const ID_FELD: u16 = 101;
pub const ID_OK: u16 = 1;
pub const ID_ABBRECHEN: u16 = 2;

// Fenster- und Steuerelement-Stile (Werte aus WinUser.h)
const WS_POPUP: u32 = 0x8000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_BORDER: u32 = 0x0080_0000;
const DS_SETFONT: u32 = 0x40;
const DS_MODALFRAME: u32 = 0x80;
const DS_CENTER: u32 = 0x800;
const ES_AUTOHSCROLL: u32 = 0x80;
const BS_DEFPUSHBUTTON: u32 = 0x1;
const SS_NOPREFIX: u32 = 0x80;
const KLASSE_KNOPF: u16 = 0x0080;
const KLASSE_FELD: u16 = 0x0081;
const KLASSE_TEXT: u16 = 0x0082;

/// Neuer Name eines Audiogeräts, wenn er taugt: ohne Leerraum am Rand, 1 bis `NAME_LAENGE`
/// Zeichen, ohne Steuerzeichen und Anführungszeichen (er wird auch an `somika --admin`
/// übergeben), ohne `\` am Ende.
pub fn name_ok(name: &str) -> bool {
    let n = name.chars().count();
    (1..=NAME_LAENGE).contains(&n)
        && name.trim() == name
        && !name.ends_with('\\')
        && name.chars().all(|c| !c.is_control() && c != '"')
}

fn text(v: &mut Vec<u16>, t: &str) {
    v.extend(t.encode_utf16());
    v.push(0);
}

fn zahl32(v: &mut Vec<u16>, w: u32) {
    v.push(w as u16);
    v.push((w >> 16) as u16);
}

fn ausrichten(v: &mut Vec<u16>) {
    if v.len() % 2 == 1 {
        v.push(0);
    }
}

fn eintrag(
    v: &mut Vec<u16>,
    stil: u32,
    (x, y, b, h): (i16, i16, i16, i16),
    id: u16,
    klasse: u16,
    t: &str,
) {
    ausrichten(v);
    zahl32(v, WS_CHILD | WS_VISIBLE | stil);
    zahl32(v, 0);
    v.extend([x as u16, y as u16, b as u16, h as u16, id, 0xFFFF, klasse]);
    text(v, t);
    v.push(0);
}

/// Vorlage des Eingabefensters als 16-Bit-Wörter (Aufrufer legt sie 4-Byte-ausgerichtet ab).
pub fn vorlage(titel: &str, frage: &str) -> Vec<u16> {
    let mut v = Vec::new();
    zahl32(
        &mut v,
        WS_POPUP | WS_CAPTION | WS_SYSMENU | DS_SETFONT | DS_MODALFRAME | DS_CENTER,
    );
    zahl32(&mut v, 0);
    v.extend([4, 0, 0, 230, 62]);
    v.extend([0, 0]); // kein Menü, Standardklasse
    text(&mut v, titel);
    v.push(9);
    text(&mut v, "Segoe UI");
    eintrag(
        &mut v,
        SS_NOPREFIX,
        (7, 7, 216, 10),
        ID_TEXT,
        KLASSE_TEXT,
        frage,
    );
    eintrag(
        &mut v,
        WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL,
        (7, 20, 216, 13),
        ID_FELD,
        KLASSE_FELD,
        "",
    );
    eintrag(
        &mut v,
        WS_TABSTOP | BS_DEFPUSHBUTTON,
        (119, 41, 50, 14),
        ID_OK,
        KLASSE_KNOPF,
        "OK",
    );
    eintrag(
        &mut v,
        WS_TABSTOP,
        (173, 41, 50, 14),
        ID_ABBRECHEN,
        KLASSE_KNOPF,
        crate::sprache::t("Abbrechen", "Cancel"),
    );
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen() {
        assert!(name_ok("Lautsprecher Büro"));
        assert!(name_ok(&"a".repeat(NAME_LAENGE)));
        assert!(!name_ok(""));
        assert!(!name_ok(" Büro"));
        assert!(!name_ok("Büro "));
        assert!(!name_ok("Bü\"ro"));
        assert!(!name_ok("Bü\nro"));
        assert!(!name_ok("Büro\\"));
        assert!(!name_ok(&"a".repeat(NAME_LAENGE + 1)));
    }

    #[test]
    fn vorlage_aufbau() {
        let v = vorlage("Umbenennen", "Neuer Name:");
        // vier Steuerelemente
        assert_eq!(v[4], 4);
        // Größe 230 × 62 Dialogeinheiten
        assert_eq!((v[7], v[8]), (230, 62));
        // Titel steht nach Menü und Klasse
        let titel: Vec<u16> = "Umbenennen".encode_utf16().collect();
        assert_eq!(&v[11..11 + titel.len()], titel.as_slice());
        // Kennungen und Klassen; jeder Eintrag (8 Wörter vor der Kennung) auf einer 4-Byte-Grenze
        // und mit WS_CHILD | WS_VISIBLE
        for (id, klasse) in [
            (ID_TEXT, KLASSE_TEXT),
            (ID_FELD, KLASSE_FELD),
            (ID_OK, KLASSE_KNOPF),
            (ID_ABBRECHEN, KLASSE_KNOPF),
        ] {
            let pos = v
                .windows(3)
                .position(|w| w == [id, 0xFFFF, klasse])
                .expect("Eintrag");
            let anfang = pos - 8;
            assert_eq!(anfang % 2, 0);
            let stil = u32::from(v[anfang]) | (u32::from(v[anfang + 1]) << 16);
            assert_eq!(stil & (WS_CHILD | WS_VISIBLE), WS_CHILD | WS_VISIBLE);
        }
        // Text des Feldes bleibt leer (der Name kommt bei WM_INITDIALOG)
        assert!(
            v.windows(5)
                .any(|w| w == [ID_FELD, 0xFFFF, KLASSE_FELD, 0, 0])
        );
    }
}
