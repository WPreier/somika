// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Versionsressource der exe (ab 0.0.20, docs/05): erzeugt eine `.res`-Datei mit `VS_VERSIONINFO`,
//! die `build.rs` dem Microsoft-Linker übergibt. Windows zeigt die Angaben unter
//! Eigenschaften › Details (Dateiversion, Produktname, Copyright …).
//!
//! Ohne Ressourcen-Compiler und ohne Bibliothek: Das Format ist klein und von Microsoft
//! beschrieben („Resource File Formats“, `VS_VERSIONINFO`, `VS_FIXEDFILEINFO`). Wird von
//! `build.rs` eingebunden und hier unter Linux getestet.

/// Sprache Deutsch (Deutschland) und Zeichensatz Unicode (1200)
pub const SPRACHE: u16 = 0x0407;
pub const ZEICHENSATZ: u16 = 1200;

/// `MAJOR.MINOR.PATCH` (ohne Vorabkennung) in vier 16-Bit-Zahlen.
pub fn zahlen(version: &str) -> Option<[u16; 4]> {
    let kern = version.split(['-', '+']).next()?;
    let mut t = kern.split('.').map(|z| z.parse::<u16>().ok());
    let v = [t.next()??, t.next()??, t.next()??, 0];
    t.next().is_none().then_some(v)
}

fn u16_le(b: &mut Vec<u8>, w: u16) {
    b.extend_from_slice(&w.to_le_bytes());
}

fn u32_le(b: &mut Vec<u8>, w: u32) {
    b.extend_from_slice(&w.to_le_bytes());
}

fn text(b: &mut Vec<u8>, t: &str) {
    for w in t.encode_utf16().chain([0]) {
        u16_le(b, w);
    }
}

fn ausrichten(b: &mut Vec<u8>) {
    while !b.len().is_multiple_of(4) {
        b.push(0);
    }
}

/// Ein Block: wLength, wValueLength, wType, Schlüssel, Wert, Kinder (jeweils auf 4 Byte).
/// `wert_laenge` zählt bei Text (`typ` 1) in Zeichen, sonst in Bytes.
fn block(schluessel: &str, typ: u16, wert: &[u8], wert_laenge: u16, kinder: &[Vec<u8>]) -> Vec<u8> {
    let mut b = vec![0, 0];
    u16_le(&mut b, wert_laenge);
    u16_le(&mut b, typ);
    text(&mut b, schluessel);
    ausrichten(&mut b);
    b.extend_from_slice(wert);
    for k in kinder {
        ausrichten(&mut b);
        b.extend_from_slice(k);
    }
    let laenge = b.len() as u16;
    b[..2].copy_from_slice(&laenge.to_le_bytes());
    b
}

fn eintrag(name: &str, wert: &str) -> Vec<u8> {
    let mut w = Vec::new();
    text(&mut w, wert);
    block(name, 1, &w, (wert.encode_utf16().count() + 1) as u16, &[])
}

/// `VS_VERSIONINFO` für eine Version und die Texte (Name, Wert).
pub fn versionsinfo(version: [u16; 4], texte: &[(&str, &str)]) -> Vec<u8> {
    let ms = (version[0] as u32) << 16 | version[1] as u32;
    let ls = (version[2] as u32) << 16 | version[3] as u32;
    let mut fest = Vec::new();
    for w in [
        0xFEEF_04BD, // Signatur
        0x0001_0000, // Strukturversion
        ms,
        ls, // Dateiversion
        ms,
        ls,          // Produktversion
        0x3F,        // gültige Flags
        0,           // Flags
        0x0004_0004, // VOS_NT_WINDOWS32
        1,           // VFT_APP
        0,
        0,
        0, // Untertyp, Datum
    ] {
        u32_le(&mut fest, w);
    }
    let tabelle_name = format!("{SPRACHE:04x}{ZEICHENSATZ:04x}");
    let eintraege: Vec<Vec<u8>> = texte.iter().map(|(n, w)| eintrag(n, w)).collect();
    let tabelle = block(&tabelle_name, 1, &[], 0, &eintraege);
    let string_info = block("StringFileInfo", 1, &[], 0, &[tabelle]);
    let mut uebersetzung = Vec::new();
    u16_le(&mut uebersetzung, SPRACHE);
    u16_le(&mut uebersetzung, ZEICHENSATZ);
    let var = block("Translation", 0, &uebersetzung, 4, &[]);
    let var_info = block("VarFileInfo", 1, &[], 0, &[var]);
    block(
        "VS_VERSION_INFO",
        0,
        &fest,
        fest.len() as u16,
        &[string_info, var_info],
    )
}

/// `.res`-Datei: leerer Kopf (kennzeichnet 32-Bit-Ressourcen), dann `RT_VERSION` Nummer 1.
pub fn res_datei(versionsinfo: &[u8]) -> Vec<u8> {
    let mut b = Vec::new();
    // leere Ressource: DataSize 0, HeaderSize 32, Typ 0, Name 0
    u32_le(&mut b, 0);
    u32_le(&mut b, 32);
    for w in [0xFFFF, 0, 0xFFFF, 0] {
        u16_le(&mut b, w);
    }
    b.extend_from_slice(&[0; 16]);
    // RT_VERSION (16), Name 1
    u32_le(&mut b, versionsinfo.len() as u32);
    u32_le(&mut b, 32);
    for w in [0xFFFF, 16, 0xFFFF, 1] {
        u16_le(&mut b, w);
    }
    u32_le(&mut b, 0); // DataVersion
    u16_le(&mut b, 0x0030); // MOVEABLE | PURE
    u16_le(&mut b, SPRACHE);
    u32_le(&mut b, 0); // Version
    u32_le(&mut b, 0); // Characteristics
    b.extend_from_slice(versionsinfo);
    ausrichten(&mut b);
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u16_an(b: &[u8], i: usize) -> u16 {
        u16::from_le_bytes([b[i], b[i + 1]])
    }

    #[test]
    fn versionsnummern() {
        assert_eq!(zahlen("0.0.20"), Some([0, 0, 20, 0]));
        assert_eq!(zahlen("1.2.3-rc.1"), Some([1, 2, 3, 0]));
        assert_eq!(zahlen("1.2"), None);
        assert_eq!(zahlen("1.2.3.4"), None);
        assert_eq!(zahlen("1.x.3"), None);
    }

    #[test]
    fn aufbau_wie_beschrieben() {
        let vi = versionsinfo([0, 1, 0, 0], &[("ProductName", "somika")]);
        // Gesamtlänge steht am Anfang, Wertlänge 52 (VS_FIXEDFILEINFO), Typ 0
        assert_eq!(u16_an(&vi, 0) as usize, vi.len());
        assert_eq!(u16_an(&vi, 2), 52);
        assert_eq!(u16_an(&vi, 4), 0);
        // Schlüssel ab Byte 6, danach auf 4 Byte ausgerichtet: 6 + 16 Zeichen * 2 = 38 → 40
        let sig = u32::from_le_bytes(vi[40..44].try_into().unwrap());
        assert_eq!(sig, 0xFEEF_04BD);
        // Dateiversion 0.1.0.0
        assert_eq!(u32::from_le_bytes(vi[48..52].try_into().unwrap()), 1);
        // Texte enthalten
        let utf16 = |t: &str| {
            t.encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<u8>>()
        };
        let enthaelt = |n: &[u8]| vi.windows(n.len()).any(|w| w == n);
        for t in [
            "StringFileInfo",
            "040704b0",
            "somika",
            "VarFileInfo",
            "Translation",
        ] {
            assert!(enthaelt(&utf16(t)), "{t} fehlt");
        }
        assert_eq!(vi.len() % 4, 0);
        let res = res_datei(&vi);
        assert_eq!(&res[..8], &[0, 0, 0, 0, 32, 0, 0, 0]);
        assert_eq!(
            u32::from_le_bytes(res[32..36].try_into().unwrap()) as usize,
            vi.len()
        );
        assert_eq!(u16_an(&res, 42), 16); // RT_VERSION
        assert_eq!(&res[64..], &vi[..]);
    }
}
