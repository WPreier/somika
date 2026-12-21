// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Die **nicht dokumentierte** COM-Schnittstelle `IPolicyConfig`, mit der die Windows-Einstellungen
//! das Standardgerät und das Format setzen (siehe docs/01-windows-analyse.md, Abschnitt 1.2).
//!
//! Die Deklaration folgt der seit Windows 7 unveränderten, vielfach veröffentlichten Form
//! (CLSID `CPolicyConfigClient`). Weil Microsoft sie nicht zusichert, prüft somika sie vor jeder
//! Benutzung (`verfuegbar`) und schaltet die Funktion sonst ab.

#![allow(non_snake_case)]

use super::audio::{format_aus_zeiger, geraete_aufzaehler};
use crate::bericht::Format;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::{
    ERole, WAVEFORMATEX, eCommunications, eConsole, eMultimedia, eRender,
};
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree};
use windows::core::{BOOL, GUID, HRESULT, HSTRING, IUnknown, Interface, PCWSTR, Result, interface};

const CLSID_POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
pub unsafe trait IPolicyConfig: IUnknown {
    fn GetMixFormat(&self, geraet: PCWSTR, format: *mut *mut WAVEFORMATEX) -> HRESULT;
    fn GetDeviceFormat(
        &self,
        geraet: PCWSTR,
        standard: BOOL,
        format: *mut *mut WAVEFORMATEX,
    ) -> HRESULT;
    fn ResetDeviceFormat(&self, geraet: PCWSTR) -> HRESULT;
    fn SetDeviceFormat(
        &self,
        geraet: PCWSTR,
        endpunkt: *const WAVEFORMATEX,
        misch: *const WAVEFORMATEX,
    ) -> HRESULT;
    fn GetProcessingPeriod(
        &self,
        geraet: PCWSTR,
        standard: BOOL,
        standard_periode: *mut i64,
        min_periode: *mut i64,
    ) -> HRESULT;
    fn SetProcessingPeriod(&self, geraet: PCWSTR, periode: *const i64) -> HRESULT;
    fn GetShareMode(&self, geraet: PCWSTR, modus: *mut core::ffi::c_void) -> HRESULT;
    fn SetShareMode(&self, geraet: PCWSTR, modus: *const core::ffi::c_void) -> HRESULT;
    fn GetPropertyValue(
        &self,
        geraet: PCWSTR,
        fx: BOOL,
        schluessel: *const PROPERTYKEY,
        wert: *mut PROPVARIANT,
    ) -> HRESULT;
    fn SetPropertyValue(
        &self,
        geraet: PCWSTR,
        fx: BOOL,
        schluessel: *const PROPERTYKEY,
        wert: *const PROPVARIANT,
    ) -> HRESULT;
    fn SetDefaultEndpoint(&self, geraet: PCWSTR, rolle: ERole) -> HRESULT;
    fn SetEndpointVisibility(&self, geraet: PCWSTR, sichtbar: BOOL) -> HRESULT;
}

/// `IPolicyConfig` erzeugen.
pub fn erzeugen() -> Result<IPolicyConfig> {
    // SICHER: bekannte CLSID; das Ergebnis wird über QueryInterface auf die IID geprüft.
    let unbekannt: IUnknown =
        unsafe { CoCreateInstance(&CLSID_POLICY_CONFIG_CLIENT, None, CLSCTX_ALL)? };
    unbekannt.cast()
}

/// Gerätformat über `IPolicyConfig` lesen (nur lesend; dient als Prüfung der Schnittstelle).
pub fn format_lesen(pc: &IPolicyConfig, id: &str) -> Result<Format> {
    let id = HSTRING::from(id);
    let mut p: *mut WAVEFORMATEX = core::ptr::null_mut();
    // SICHER: gültige ID, Ausgabezeiger zeigt auf lokale Variable.
    unsafe {
        pc.GetDeviceFormat(PCWSTR(id.as_ptr()), BOOL(0), &mut p)
            .ok()?
    };
    // SICHER: p kommt von Windows (CoTaskMemAlloc) und wird danach freigegeben.
    let f = unsafe { format_aus_zeiger(p) };
    // SICHER: einmalige Freigabe des von Windows gelieferten Speichers.
    unsafe { CoTaskMemFree(Some(p as *const _)) };
    f
}

/// Schnittstelle prüfen: erzeugen und, falls es ein Standard-Ausgabegerät gibt, dessen Format lesen.
/// Ergebnis ist ein Text für den Bericht; ein Fehler heißt: Schnittstelle fehlt oder antwortet falsch.
pub fn verfuegbar() -> Result<String> {
    let pc = erzeugen()?;
    let aufz = geraete_aufzaehler()?;
    // SICHER: Aufruf ohne Zeiger.
    let geraet = match unsafe { aufz.GetDefaultAudioEndpoint(eRender, eConsole) } {
        Ok(g) => g,
        Err(_) => return Ok("vorhanden (nicht geprüft: kein Standard-Ausgabegerät)".into()),
    };
    // SICHER: GetId liefert CoTaskMem-Zeichenkette, die text_uebernehmen freigibt.
    let id = unsafe { super::com::text_uebernehmen(geraet.GetId()?) };
    format_lesen(&pc, &id)
        .map(|_| "vorhanden und funktionsfähig (Format des Standardgeräts gelesen)".into())
}

/// Welche Rollen gesetzt werden sollen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rollen {
    /// Standard (Konsole und Multimedia) und Kommunikation, wie die Windows-Einstellungen.
    Alle,
    /// Nur Standard (Konsole und Multimedia).
    Standard,
    /// Nur Kommunikation.
    Kommunikation,
}

/// Audiogerät aktivieren (`an`) oder deaktivieren, wie „Zulassen“ / „Nicht zulassen“ in den
/// Windows-Einstellungen (ab 0.3.7, M4-3). Ob das Administratorrechte braucht, zeigt der Versuch:
/// dann kommt `E_ACCESSDENIED`, und das Fenster nimmt `somika --admin`.
pub fn sichtbar_setzen(id: &str, an: bool) -> Result<()> {
    let pc = erzeugen()?;
    let id = HSTRING::from(id);
    // SICHER: gültige, nullterminierte ID.
    unsafe {
        pc.SetEndpointVisibility(PCWSTR(id.as_ptr()), BOOL::from(an))
            .ok()
    }
}

/// Audioverbesserungen ein- (`an`) oder ausschalten (ab 0.3.8, M4-4): schreibt
/// `PKEY_AudioEndpoint_Disable_SysFx` (1 = aus) in den Effekt-Speicher und (ab 0.3.9) die
/// Eigenschaften des Endpunkts, wie der
/// Schalter „Audioverbesserungen“ in den Windows-Einstellungen. Wie `sichtbar_setzen`: braucht
/// Windows Administratorrechte, kommt `E_ACCESSDENIED`.
pub fn verbesserungen_setzen(id: &str, an: bool) -> Result<()> {
    use windows::Win32::Media::Audio::PKEY_AudioEndpoint_Disable_SysFx;
    use windows::Win32::System::Com::StructuredStorage::{
        PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0,
    };
    let pc = erzeugen()?;
    let id = HSTRING::from(id);
    let wert = PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: core::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: windows::Win32::System::Variant::VT_UI4,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: PROPVARIANT_0_0_0 {
                    ulVal: u32::from(!an),
                },
            }),
        },
    };
    // Erst der Effekt-Speicher (FxProperties): den liest der Schalter in den Windows-Einstellungen
    // und die Audioverarbeitung (Befund W-46: nur der Endpunkt-Speicher wirkte nicht). Dann der
    // Endpunkt-Speicher, damit Leser von `OpenPropertyStore` dasselbe sehen.
    for fx in [true, false] {
        // SICHER: gültige ID, Schlüssel und Wert leben bis nach dem Aufruf; VT_UI4 braucht keine
        // Freigabe.
        unsafe {
            pc.SetPropertyValue(
                PCWSTR(id.as_ptr()),
                BOOL::from(fx),
                &PKEY_AudioEndpoint_Disable_SysFx,
                &wert,
            )
            .ok()?
        };
    }
    Ok(())
}

/// Sind die Audioverbesserungen an? Liest zuerst den Effekt-Speicher (wie die
/// Windows-Einstellungen), dann den Endpunkt-Speicher. Ohne Eintrag: an (Windows-Vorgabe).
/// None: nicht lesbar.
pub fn verbesserungen_an(id: &str) -> Option<bool> {
    use windows::Win32::Media::Audio::PKEY_AudioEndpoint_Disable_SysFx;
    use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToUInt32};
    let pc = erzeugen().ok()?;
    let id = HSTRING::from(id);
    for fx in [true, false] {
        let mut pv = PROPVARIANT::default();
        // SICHER: gültige ID; `pv` wird von Windows gefüllt und unten freigegeben.
        let gelesen = unsafe {
            pc.GetPropertyValue(
                PCWSTR(id.as_ptr()),
                BOOL::from(fx),
                &PKEY_AudioEndpoint_Disable_SysFx,
                &mut pv,
            )
            .ok()
        };
        // SICHER: `pv` ist gültig (leer oder von Windows gefüllt).
        let wert = gelesen
            .as_ref()
            .ok()
            .and_then(|()| unsafe { PropVariantToUInt32(&pv) }.ok());
        // SICHER: einmalige Freigabe.
        let _ = unsafe { PropVariantClear(&mut pv) };
        if let Some(w) = wert {
            return Some(w == 0);
        }
        if gelesen.is_ok() && fx {
            // Effekt-Speicher lesbar, aber ohne Eintrag: Windows-Vorgabe „an“
            return Some(true);
        }
    }
    Some(true)
}

/// Audiogerät umbenennen (ab 0.3.10, M4-4): schreibt `PKEY_Device_DeviceDesc` des Endpunkts,
/// den ersten Teil des Namens („Digitale Ausgabe“ in „Digitale Ausgabe (AMD …)“), wie
/// „Umbenennen“ in den Windows-Einstellungen. Der Teil in Klammern kommt vom Treiber.
pub fn name_setzen(id: &str, name: &str) -> Result<()> {
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_DeviceDesc;
    use windows::Win32::System::Com::StructuredStorage::{
        PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0,
    };
    let pc = erzeugen()?;
    let id = HSTRING::from(id);
    let name = HSTRING::from(name);
    // SICHER: kopiert den Namen in CoTaskMem-Speicher; `PROPVARIANT` gibt ihn beim Drop mit
    // `PropVariantClear` (CoTaskMemFree) wieder frei.
    let text = unsafe { windows::Win32::UI::Shell::SHStrDupW(&name)? };
    let wert = PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: core::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: windows::Win32::System::Variant::VT_LPWSTR,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: PROPVARIANT_0_0_0 { pwszVal: text },
            }),
        },
    };
    // SICHER: gültige ID, Schlüssel und Wert leben bis nach dem Aufruf.
    unsafe {
        pc.SetPropertyValue(
            PCWSTR(id.as_ptr()),
            BOOL::from(false),
            &PKEY_Device_DeviceDesc,
            &wert,
        )
        .ok()
    }
}

/// Standardgerät setzen (M0-3).
pub fn standard_setzen(id: &str, rollen: Rollen) -> Result<()> {
    let pc = erzeugen()?;
    let id = HSTRING::from(id);
    let liste: &[ERole] = match rollen {
        Rollen::Alle => &[eConsole, eMultimedia, eCommunications],
        Rollen::Standard => &[eConsole, eMultimedia],
        Rollen::Kommunikation => &[eCommunications],
    };
    for rolle in liste {
        // SICHER: gültige, nullterminierte ID; Rolle aus der festen Liste.
        unsafe { pc.SetDefaultEndpoint(PCWSTR(id.as_ptr()), *rolle).ok()? };
    }
    Ok(())
}
