// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Betriebssystem: Version, DLL-Suchpfad, Registry-Werte, verfügbare Funktionen.

use crate::bericht::{System, Wert};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::LibraryLoader::{
    LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_DWORD, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::{HSTRING, PCWSTR};

/// Kommandozeile im Fensterprogramm: an die Konsole des aufrufenden Programms anhängen, damit die
/// Ausgabe dort erscheint und somika deren Codepage kennt (`schreiben`).
///
/// Ab 0.1.6 (Befund W-33b) auch dann, wenn die Ausgabe umgeleitet ist (`| Out-Host`, Datei):
/// Ohne Konsole liefert Windows keine brauchbare Codepage. Umgeleitete Kanäle (Pipe, Datei)
/// werden nach dem Anhängen ausdrücklich wiederhergestellt, damit die Ausgabe in der Pipe bleibt.
pub fn konsole_verbinden() {
    use windows::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
        SetStdHandle,
    };
    // SICHER: Aufrufe ohne Zeiger; ohne aufrufende Konsole schlägt AttachConsole fehl, das ist in
    // Ordnung. Wiederhergestellt werden nur Handles, die vorher gültig waren.
    unsafe {
        let gueltig = |k| {
            GetStdHandle(k)
                .ok()
                .filter(|h| !h.is_invalid() && !h.0.is_null())
        };
        let (aus, fehl) = (gueltig(STD_OUTPUT_HANDLE), gueltig(STD_ERROR_HANDLE));
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        if let Some(h) = aus {
            let _ = SetStdHandle(STD_OUTPUT_HANDLE, h);
        }
        if let Some(h) = fehl {
            let _ = SetStdHandle(STD_ERROR_HANDLE, h);
        }
    }
}

/// Wie somika die Ausgabe sieht (für `somika konsole`, ab 0.1.6).
pub struct KonsolenInfo {
    /// Standardausgabe ist eine Konsole (sonst Pipe oder Datei)
    pub konsole: bool,
    /// Codepage der Konsole (0 = keine Konsole)
    pub konsole_cp: u32,
    pub oem_cp: u32,
    pub ansi_cp: u32,
    /// Codepage, in die somika umgeleitete Ausgabe umwandelt
    pub ziel_cp: u32,
}

pub fn konsolen_info() -> KonsolenInfo {
    use windows::Win32::Globalization::{GetACP, GetOEMCP};
    use windows::Win32::System::Console::GetConsoleOutputCP;
    // SICHER: Aufrufe ohne Zeiger.
    let (konsole_cp, oem_cp, ansi_cp) = unsafe { (GetConsoleOutputCP(), GetOEMCP(), GetACP()) };
    KonsolenInfo {
        konsole: ist_konsole(false),
        konsole_cp,
        oem_cp,
        ansi_cp,
        ziel_cp: if konsole_cp != 0 { konsole_cp } else { oem_cp },
    }
}

fn ist_konsole(fehler: bool) -> bool {
    use windows::Win32::System::Console::{
        CONSOLE_MODE, GetConsoleMode, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
    };
    let kanal = if fehler {
        STD_ERROR_HANDLE
    } else {
        STD_OUTPUT_HANDLE
    };
    let mut modus = CONSOLE_MODE::default();
    // SICHER: Zeiger auf lokalen Wert; ein ungültiges Handle liefert nur einen Fehler.
    unsafe { GetStdHandle(kanal).is_ok_and(|h| GetConsoleMode(h, &mut modus).is_ok()) }
}

/// Text in die Codepage `cp` umwandeln (None, wenn Windows die Codepage nicht kennt).
fn umwandeln(text: &str, cp: u32) -> Option<Vec<u8>> {
    use windows::Win32::Globalization::WideCharToMultiByte;
    let breit: Vec<u16> = text.encode_utf16().collect();
    // SICHER: erst Größe abfragen, dann in einen passend großen Puffer schreiben.
    unsafe {
        let n = WideCharToMultiByte(cp, 0, &breit, None, None, None);
        if n <= 0 {
            return None;
        }
        let mut puffer = vec![0u8; n as usize];
        let n = WideCharToMultiByte(cp, 0, &breit, Some(&mut puffer), None, None);
        (n > 0).then(|| {
            puffer.truncate(n as usize);
            puffer
        })
    }
}

/// Text der Kommandozeile ausgeben (ab 0.1.5, Befunde W-33a und W-33b).
///
/// In eine Konsole schreibt Rust selbst richtig (`WriteConsoleW`, Unicode). In eine Pipe oder
/// Datei (z. B. `| Out-Host` in PowerShell) schreibt Rust aber UTF-8, und PowerShell liest das in
/// der Codepage der Konsole (meist 850): aus „ä“ wird „├ñ“. Deshalb wandelt somika den Text dann
/// in die Codepage der Konsole um, an die `konsole_verbinden` angehängt hat; ohne Konsole in die
/// OEM-Codepage von Windows. Nie mehr Rückfall auf UTF-8 (das war der Fehler in 0.1.5). Zeichen,
/// die es in der Codepage nicht gibt (z. B. „„“), ersetzt Windows durch ein ähnliches oder „?“.
pub fn schreiben(text: &str, fehler: bool) {
    use std::io::Write;
    let bytes: Vec<u8> = if ist_konsole(fehler) || text.is_ascii() {
        text.as_bytes().to_vec()
    } else {
        let info = konsolen_info();
        umwandeln(text, info.ziel_cp)
            .or_else(|| umwandeln(text, info.oem_cp))
            .unwrap_or_else(|| {
                text.chars()
                    .map(|c| if c.is_ascii() { c } else { '?' })
                    .collect::<String>()
                    .into_bytes()
            })
    };
    let _ = if fehler {
        std::io::stderr().write_all(&bytes)
    } else {
        std::io::stdout().write_all(&bytes)
    };
}

/// Mindest-Build: Windows 11 24H2.
pub const MINDEST_BUILD: u32 = 26100;

/// DLLs nur noch aus System32 laden (Schutz vor untergeschobenen DLLs neben der portablen exe,
/// Risikobewertung R-02). Muss der erste Aufruf im Programm sein.
pub fn dll_suchpfad_haerten() -> windows::core::Result<()> {
    // SICHER: Aufruf ohne Zeiger.
    unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) }
}

/// Wurde somika von einer Netzwerkfreigabe oder einem Netzlaufwerk gestartet? (W-43)
/// Anzeigesprache von Windows für diesen Benutzer (`LANGID`, ab 0.4.5).
pub fn anzeigesprache() -> u16 {
    // SICHER: Abfrage ohne Zeiger.
    unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() }
}

pub fn vom_netz() -> bool {
    use crate::vorschau::{Ort, ort};
    use windows::Win32::Storage::FileSystem::GetDriveTypeW;
    const DRIVE_REMOTE: u32 = 4;
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    match ort(&exe.to_string_lossy()) {
        Ort::Freigabe => true,
        Ort::Laufwerk(b) => {
            let wurzel = HSTRING::from(format!("{b}:\\"));
            // SICHER: nullterminierte Zeichenkette, die den Aufruf überlebt.
            unsafe { GetDriveTypeW(PCWSTR(wurzel.as_ptr())) == DRIVE_REMOTE }
        }
        Ort::Anders => false,
    }
}

fn reg_text(wurzel: HKEY, pfad: &str, name: &str) -> Wert<String> {
    let mut puffer = [0u16; 512];
    let mut groesse = (puffer.len() * 2) as u32;
    let (pfad, name) = (HSTRING::from(pfad), HSTRING::from(name));
    // SICHER: Puffer und Größe passen zusammen; Windows schreibt höchstens `groesse` Bytes.
    let r = unsafe {
        RegGetValueW(
            wurzel,
            PCWSTR(pfad.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(puffer.as_mut_ptr().cast()),
            Some(&mut groesse),
        )
    };
    if r != ERROR_SUCCESS {
        return Err(if r.0 == 2 {
            "nicht gesetzt".into()
        } else {
            format!("Registry-Fehler {}", r.0)
        });
    }
    let zeichen = (groesse as usize / 2).min(puffer.len());
    let ende = puffer[..zeichen]
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(zeichen);
    Ok(String::from_utf16_lossy(&puffer[..ende]))
}

fn reg_zahl(wurzel: HKEY, pfad: &str, name: &str) -> Wert<u32> {
    let mut wert = 0u32;
    let mut groesse = 4u32;
    let (pfad, name) = (HSTRING::from(pfad), HSTRING::from(name));
    // SICHER: Ziel ist ein u32 mit 4 Bytes, Größe stimmt.
    let r = unsafe {
        RegGetValueW(
            wurzel,
            PCWSTR(pfad.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut wert as *mut u32).cast()),
            Some(&mut groesse),
        )
    };
    if r != ERROR_SUCCESS {
        return Err(if r.0 == 2 {
            "nicht gesetzt".into()
        } else {
            format!("Registry-Fehler {}", r.0)
        });
    }
    Ok(wert)
}

const NT: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
const ZUSTIMMUNG: &str =
    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";
const AUDIO: &str = r"Software\Microsoft\Multimedia\Audio";

/// Zahl unter `HKCU\Software\Microsoft\Multimedia\Audio` lesen; `None` = nicht gesetzt.
pub fn audio_zahl(name: &str) -> Result<Option<u32>, String> {
    match reg_zahl(HKEY_CURRENT_USER, AUDIO, name) {
        Ok(w) => Ok(Some(w)),
        Err(e) if e == "nicht gesetzt" => Ok(None),
        Err(e) => Err(e),
    }
}

/// Zahl unter `HKCU\Software\Microsoft\Multimedia\Audio` schreiben (`Some`) oder löschen
/// (`None`). Nur die beiden Namen aus `steuerung` sind erlaubt (Risikobewertung R-12).
pub fn audio_zahl_setzen(name: &str, wert: Option<u32>) -> Result<(), String> {
    if name != crate::steuerung::MONO && name != crate::steuerung::DUCKING {
        return Err(format!("Registry-Wert {name} wird nicht verändert"));
    }
    let (pfad, name_w) = (HSTRING::from(AUDIO), HSTRING::from(name));
    let r = match wert {
        // SICHER: Zeiger auf ein lokales u32 mit 4 Bytes; nullterminierte Zeichenketten.
        Some(w) => unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                PCWSTR(pfad.as_ptr()),
                PCWSTR(name_w.as_ptr()),
                REG_DWORD.0,
                Some((&w as *const u32).cast()),
                4,
            )
        },
        // SICHER: nullterminierte Zeichenketten.
        None => unsafe {
            RegDeleteKeyValueW(
                HKEY_CURRENT_USER,
                PCWSTR(pfad.as_ptr()),
                PCWSTR(name_w.as_ptr()),
            )
        },
    };
    if r == ERROR_SUCCESS || (wert.is_none() && r == ERROR_FILE_NOT_FOUND) {
        Ok(())
    } else {
        Err(format!("Registry-Fehler {} bei {name}", r.0))
    }
}

/// Build-Nummer von Windows (z. B. 26100).
pub fn build() -> Wert<u32> {
    reg_text(HKEY_LOCAL_MACHINE, NT, "CurrentBuildNumber")?
        .trim()
        .parse()
        .map_err(|_| "Build-Nummer nicht lesbar".to_string())
}

/// Systemangaben für den Bericht.
pub fn lesen() -> System {
    let anzeige = reg_text(HKEY_LOCAL_MACHINE, NT, "DisplayVersion");
    let build = build();
    let windows_version = match (&build, &anzeige) {
        (Ok(b), Ok(a)) => Ok(format!("Windows {} {a}", if *b >= 22000 { 11 } else { 10 })),
        (_, Err(e)) | (Err(e), _) => Err(e.clone()),
    };
    let architektur_system = std::env::var("PROCESSOR_ARCHITEW6432")
        .or_else(|_| std::env::var("PROCESSOR_ARCHITECTURE"))
        .unwrap_or_else(|_| "unbekannt".into());
    let mut datenschutz = Vec::new();
    for (name, schluessel) in [("Kamera", "webcam"), ("Mikrofon", "microphone")] {
        datenschutz.push((
            format!("{name} gesamt"),
            reg_text(
                HKEY_CURRENT_USER,
                &format!(r"{ZUSTIMMUNG}\{schluessel}"),
                "Value",
            ),
        ));
        datenschutz.push((
            format!("{name} Desktop-Apps"),
            reg_text(
                HKEY_CURRENT_USER,
                &format!(r"{ZUSTIMMUNG}\{schluessel}\NonPackaged"),
                "Value",
            ),
        ));
    }
    let audio_registry = ["UserDuckingPreference", "AccessibilityMonoMixState"]
        .into_iter()
        .map(|n| (n.to_string(), reg_zahl(HKEY_CURRENT_USER, AUDIO, n)))
        .collect();
    System {
        rechner: std::env::var("COMPUTERNAME").unwrap_or_else(|_| "unbekannt".into()),
        windows_version,
        build,
        ubr: reg_zahl(HKEY_LOCAL_MACHINE, NT, "UBR"),
        architektur_programm: std::env::consts::ARCH.to_string(),
        architektur_system,
        // braucht Media Foundation; main.rs füllt den Wert mit kamera::konfiguration_pruefen()
        frame_server_standardwerte: Err("nicht geprüft".into()),
        datenschutz,
        audio_registry,
    }
}

/// Hell, dunkel oder Hochkontrast, wie in Windows eingestellt (ab 0.0.18, `crate::farben`).
pub fn farbmodus() -> crate::farben::Modus {
    use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    };
    let hell = reg_zahl(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "AppsUseLightTheme",
    )
    .ok();
    let mut hc = HIGHCONTRASTW {
        cbSize: core::mem::size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    // SICHER: Zeiger auf lokale Struktur mit gesetzter Größe.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            Some(&mut hc as *mut _ as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .is_ok();
    crate::farben::modus(hell, ok && hc.dwFlags.0 & HCF_HIGHCONTRASTON.0 != 0)
}
