// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Betriebssystem: Version, DLL-Suchpfad, Registry-Werte, verfügbare Funktionen.

use crate::bericht::{System, Wert};
use windows::Win32::Foundation::{ERROR_SUCCESS, FreeLibrary};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW, SetDefaultDllDirectories,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW,
};
use windows::core::{HSTRING, PCWSTR, s, w};

/// Mindest-Build: Windows 11 24H2.
pub const MINDEST_BUILD: u32 = 26100;

/// DLLs nur noch aus System32 laden (Schutz vor untergeschobenen DLLs neben der portablen exe,
/// Risikobewertung R-02). Muss der erste Aufruf im Programm sein.
pub fn dll_suchpfad_haerten() -> windows::core::Result<()> {
    // SICHER: Aufruf ohne Zeiger.
    unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) }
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

/// Build-Nummer von Windows (z. B. 26100).
pub fn build() -> Wert<u32> {
    reg_text(HKEY_LOCAL_MACHINE, NT, "CurrentBuildNumber")?
        .trim()
        .parse()
        .map_err(|_| "Build-Nummer nicht lesbar".to_string())
}

/// Prüft, ob `mfsensorgroup.dll` die Funktion `MFCreateCameraConfigurationManager` anbietet
/// (Kamera-Standardwerte für alle Apps über den Frame Server).
fn frame_server_standardwerte() -> Wert<bool> {
    // SICHER: Laden nur aus System32; Freigabe unten.
    let modul =
        unsafe { LoadLibraryExW(w!("mfsensorgroup.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }
            .map_err(|e| super::fehler(&e))?;
    // SICHER: gültiges Modul, nullterminierter Name.
    let da = unsafe { GetProcAddress(modul, s!("MFCreateCameraConfigurationManager")) }.is_some();
    // SICHER: Modul stammt aus LoadLibraryExW oben und wird nicht mehr benutzt.
    let _ = unsafe { FreeLibrary(modul) };
    Ok(da)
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
        frame_server_standardwerte: frame_server_standardwerte(),
        datenschutz,
        audio_registry,
    }
}
