// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! COM und Media Foundation starten und beenden (RAII), Zeichenketten von Windows übernehmen.

use windows::Win32::Media::MediaFoundation::{
    MF_VERSION, MFSTARTUP_NOSOCKET, MFShutdown, MFStartup,
};
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, COINIT_MULTITHREADED, CoInitializeEx,
    CoTaskMemFree, CoUninitialize,
};
use windows::core::{PWSTR, Result};

/// Solange dieser Wert lebt, ist COM im aktuellen Thread gestartet.
pub struct Com(());

impl Com {
    pub fn starten() -> Result<Com> {
        // SICHER: Aufruf ohne Zeiger; das passende CoUninitialize macht Drop genau einmal.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
        Ok(Com(()))
    }

    /// Für den Fenster-Thread: Single-Thread-Apartment (Voraussetzung für Shell-Aufrufe).
    pub fn starten_sta() -> Result<Com> {
        // SICHER: Aufruf ohne Zeiger; das passende CoUninitialize macht Drop genau einmal.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).ok()? };
        Ok(Com(()))
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SICHER: gehört zum erfolgreichen CoInitializeEx in `starten`.
        unsafe { CoUninitialize() };
    }
}

/// Solange dieser Wert lebt, ist Media Foundation gestartet.
pub struct MediaFoundation(());

impl MediaFoundation {
    pub fn starten() -> Result<MediaFoundation> {
        // SICHER: Aufruf ohne Zeiger; MFShutdown folgt in Drop.
        unsafe { MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET)? };
        Ok(MediaFoundation(()))
    }
}

impl Drop for MediaFoundation {
    fn drop(&mut self) {
        // SICHER: gehört zum erfolgreichen MFStartup; ein Fehler beim Beenden ist hier ohne Folgen.
        let _ = unsafe { MFShutdown() };
    }
}

/// Eine von Windows mit `CoTaskMemAlloc` gelieferte Zeichenkette übernehmen und freigeben.
///
/// # Safety
/// `p` muss null sein oder auf eine nullterminierte UTF-16-Zeichenkette aus `CoTaskMemAlloc` zeigen,
/// die danach nicht mehr benutzt wird.
pub unsafe fn text_uebernehmen(p: PWSTR) -> String {
    if p.is_null() {
        return String::new();
    }
    // SICHER: laut Vertrag nullterminiert und gültig.
    let text = unsafe { p.to_string() }.unwrap_or_else(|_| String::from("(ungültiges UTF-16)"));
    // SICHER: laut Vertrag mit CoTaskMemAlloc angelegt und nur hier freigegeben.
    unsafe { CoTaskMemFree(Some(p.0 as *const _)) };
    text
}
