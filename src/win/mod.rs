// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Alle Aufrufe von Windows. Nur in diesem Modul (und seinen Untermodulen) steht `unsafe`;
//! jede Stelle trägt einen Kommentar `SICHER:` mit der Begründung.

pub mod admin;
pub mod anhoeren;
pub mod audio;
pub mod com;
pub mod fenster;
pub mod kamera;
pub mod melder;
pub mod monitor;
pub mod pegelmesser;
pub mod policy_config;
pub mod system;
pub mod testton;
pub mod topologie;
pub mod vorschau;
pub mod zugang;

/// Fehler von Windows als lesbarer Text mit HRESULT.
pub fn fehler(e: &windows::core::Error) -> String {
    let text = e.message();
    let text = text.trim();
    if text.is_empty() {
        format!("HRESULT 0x{:08X}", e.code().0 as u32)
    } else {
        format!("{text} (0x{:08X})", e.code().0 as u32)
    }
}

/// Ergebnis von Windows in einen Berichtswert umwandeln.
pub fn wert<T>(r: windows::core::Result<T>) -> crate::bericht::Wert<T> {
    r.map_err(|e| fehler(&e))
}
