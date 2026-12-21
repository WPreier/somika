// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Administrator-Aufruf (ab 0.3.4, R-03): das Fenster startet `somika --admin …` mit
//! UAC-Abfrage (`starten`), der erhöhte Prozess führt die eine Aktion aus (`ausfuehren`).
//! Prüfen und Deuten der Angaben: `crate::admin`.

use super::com::{Com, MediaFoundation};
use super::kamera;
use crate::admin::{self, Auftrag};
use crate::protokoll::{self, Weg};
use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{DEVICE_STATE_ACTIVE, DEVICE_STATE_DISABLED};
use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows::Win32::UI::Shell::{
    SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{HSTRING, Result, w};

/// So lange wartet das Fenster höchstens auf den erhöhten Prozess (UAC-Abfrage eingeschlossen).
const WARTEN_MS: u32 = 120_000;

/// Im Fenster (eigener Thread mit COM im STA): `somika --admin …` mit UAC-Abfrage starten und auf
/// das Ende warten. Ergebnis: Rückgabewert des erhöhten Prozesses, `admin::ABGEBROCHEN`, wenn
/// der Nutzer die Abfrage ablehnt. Jeder Versuch kommt ins Protokoll (ab 0.4.0, A-12).
pub fn starten(a: &Auftrag) -> Result<u32> {
    let ergebnis = starten_erhoeht(a);
    protokoll::schreiben(
        a,
        Weg::Uac,
        ergebnis.as_ref().map(|c| *c).map_err(|e| e.code().0),
    );
    ergebnis
}

fn starten_erhoeht(a: &Auftrag) -> Result<u32> {
    let zeile = admin::kommandozeile(a).ok_or_else(|| {
        windows::core::Error::from_hresult(windows::Win32::Foundation::E_INVALIDARG)
    })?;
    // Die eigene exe, nicht ein Name aus dem Suchpfad
    let exe = std::env::current_exe()
        .map_err(|_| windows::core::Error::from_hresult(windows::Win32::Foundation::E_FAIL))?;
    let exe = HSTRING::from(exe.as_os_str());
    let zeile = HSTRING::from(zeile);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: core::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: windows::core::PCWSTR(exe.as_ptr()),
        lpParameters: windows::core::PCWSTR(zeile.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SICHER: Struktur mit richtiger Größe; alle Zeichenketten leben bis nach dem Aufruf.
    if let Err(e) = unsafe { ShellExecuteExW(&mut info) } {
        return if e.code().0 as u32 == admin::ABGEBROCHEN {
            Ok(admin::ABGEBROCHEN)
        } else {
            Err(e)
        };
    }
    let prozess = info.hProcess;
    if prozess.is_invalid() {
        return Err(windows::core::Error::from_hresult(
            windows::Win32::Foundation::E_UNEXPECTED,
        ));
    }
    // SICHER: Handle des gestarteten Prozesses (SEE_MASK_NOCLOSEPROCESS); wird unten geschlossen.
    let ergebnis = unsafe {
        if WaitForSingleObject(prozess, WARTEN_MS) == WAIT_OBJECT_0 {
            let mut code = 0u32;
            GetExitCodeProcess(prozess, &mut code).map(|()| code)
        } else {
            Err(windows::core::Error::from_hresult(
                windows::Win32::Foundation::E_ABORT,
            ))
        }
    };
    // SICHER: eigenes Handle, danach nicht mehr benutzt.
    let _ = unsafe { CloseHandle(prozess) };
    ergebnis
}

/// Im Fenster (eigener Thread mit COM im STA): Audiogerät ein- oder ausschalten. Erst als
/// normaler Benutzer; nur wenn Windows das ablehnt (`E_ACCESSDENIED`), mit UAC-Abfrage als
/// `somika --admin audio-…` (R-03). Ergebnis: Rückgabewert wie beim erhöhten Prozess.
pub fn audio(a: &Auftrag) -> Result<u32> {
    let direkt = match a {
        Auftrag::Audio { id, an } => super::policy_config::sichtbar_setzen(id, *an),
        Auftrag::Verbesserungen { id, an } => super::policy_config::verbesserungen_setzen(id, *an),
        Auftrag::Umbenennen { id, name } => super::policy_config::name_setzen(id, name),
        _ => {
            return Err(windows::core::Error::from_hresult(
                windows::Win32::Foundation::E_INVALIDARG,
            ));
        }
    };
    match direkt {
        Err(e) if e.code() == windows::Win32::Foundation::E_ACCESSDENIED => starten(a),
        direkt => {
            protokoll::schreiben(
                a,
                Weg::Benutzer,
                direkt.as_ref().map(|()| admin::OK).map_err(|e| e.code().0),
            );
            direkt.map(|()| admin::OK)
        }
    }
}

/// Im erhöhten Prozess: die eine Aktion ausführen. Ergebnis: Rückgabewert (`admin::OK` usw.).
pub fn ausfuehren(a: &Auftrag) -> u32 {
    let Ok(_com) = Com::starten() else {
        return admin::FRAME_SERVER;
    };
    let Ok(_mf) = MediaFoundation::starten() else {
        return admin::FRAME_SERVER;
    };
    let kamera_fehlt = |e: &windows::core::Error| e.code().0 as u32 == kamera::NICHT_VERBUNDEN;
    match a {
        Auftrag::Audio { id, an } => {
            // Das Gerät muss es geben, und zwar im passenden Zustand (nicht dem Aufrufer glauben)
            let soll = if *an {
                DEVICE_STATE_DISABLED.0
            } else {
                DEVICE_STATE_ACTIVE.0
            };
            if super::audio::zustand(id).ok() != Some(soll) {
                return admin::GERAET_FEHLT;
            }
            match super::policy_config::sichtbar_setzen(id, *an) {
                Ok(()) => admin::OK,
                Err(_) => admin::AUDIO,
            }
        }
        Auftrag::Umbenennen { id, name } => {
            if super::audio::zustand(id).is_err() || !crate::eingabe::name_ok(name) {
                return admin::GERAET_FEHLT;
            }
            match super::policy_config::name_setzen(id, name) {
                Ok(()) => admin::OK,
                Err(_) => admin::AUDIO,
            }
        }
        Auftrag::Verbesserungen { id, an } => {
            if super::audio::zustand(id).ok() != Some(DEVICE_STATE_ACTIVE.0) {
                return admin::GERAET_FEHLT;
            }
            match super::policy_config::verbesserungen_setzen(id, *an) {
                Ok(()) => admin::OK,
                Err(_) => admin::AUDIO,
            }
        }
        Auftrag::Entfernen { link } => match kamera::vorgaben_entfernen(link) {
            Ok(()) => admin::OK,
            Err(e) if kamera_fehlt(&e) => admin::KAMERA_FEHLT,
            Err(_) => admin::FRAME_SERVER,
        },
        Auftrag::Vorgaben { link, werte } => {
            // Bereiche von der Kamera selbst, nicht vom Aufrufer
            let vorhanden = match kamera::regler_von(link) {
                Ok(v) => v,
                Err(e) if kamera_fehlt(&e) => return admin::KAMERA_FEHLT,
                Err(_) => return admin::FRAME_SERVER,
            };
            let (gut, weg) = admin::pruefen(werte, &vorhanden);
            if gut.is_empty() {
                return admin::ARGUMENTE;
            }
            match kamera::vorgaben_speichern(link, &gut) {
                Ok((_, abgelehnt)) => admin::code_nach_speichern(abgelehnt.len() + weg),
                Err(e) if kamera_fehlt(&e) => admin::KAMERA_FEHLT,
                Err(_) => admin::FRAME_SERVER,
            }
        }
    }
}
