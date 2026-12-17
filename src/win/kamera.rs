// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Kameras lesen: Media Foundation (Aufzählung, Quelle), `IAMVideoProcAmp`, `IAMCameraControl`,
//! erweiterte Steuerungen (`IMFExtendedCameraController`, Windows Studio Effects).
//!
//! Die Probe öffnet jede Kamera kurz (die Kamera-LED kann aufleuchten) und schließt sie sofort.
//! Es wird kein Bild gelesen und nichts verändert.

use super::com::text_uebernehmen;
use super::{fehler, wert};
use crate::bericht::{Erweitert, Kamera, Regler};
use windows::Win32::Media::DirectShow::{
    CameraControl_Exposure, CameraControl_Flags_Auto, CameraControl_Focus, CameraControl_Iris,
    CameraControl_Pan, CameraControl_Roll, CameraControl_Tilt, CameraControl_Zoom,
    IAMCameraControl, IAMVideoProcAmp, VideoProcAmp_BacklightCompensation, VideoProcAmp_Brightness,
    VideoProcAmp_ColorEnable, VideoProcAmp_Contrast, VideoProcAmp_Flags_Auto, VideoProcAmp_Gain,
    VideoProcAmp_Gamma, VideoProcAmp_Hue, VideoProcAmp_Saturation, VideoProcAmp_Sharpness,
    VideoProcAmp_WhiteBalance,
};
use windows::Win32::Media::KernelStreaming::{
    KSPROPERTY_CAMERACONTROL_EXTENDED_BACKGROUNDSEGMENTATION,
    KSPROPERTY_CAMERACONTROL_EXTENDED_DIGITALWINDOW,
    KSPROPERTY_CAMERACONTROL_EXTENDED_EYEGAZECORRECTION,
    KSPROPERTY_CAMERACONTROL_EXTENDED_PROPERTY, KSPROPERTY_CAMERACONTROL_EXTENDED_VIDEOHDR,
};
use windows::Win32::Media::MediaFoundation::{
    CLSID_CameraConfigurationManager, IMFActivate, IMFAttributes, IMFCameraConfigurationManager,
    IMFExtendedCameraController, IMFGetService, IMFMediaSource,
    MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
    MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
    MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK, MFCreateAttributes,
    MFEnumDeviceSources,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::core::{GUID, Interface, PWSTR, Result};

/// Gilt für das ganze Gerät statt für einen einzelnen Datenstrom (`KSCAMERA_EXTENDEDPROP_FILTERSCOPE`).
const FILTER_SCOPE: u32 = 0xFFFF_FFFF;

const PROCAMP: [(i32, &str); 11] = [
    (VideoProcAmp_Brightness.0, "Helligkeit"),
    (VideoProcAmp_Contrast.0, "Kontrast"),
    (VideoProcAmp_Hue.0, "Farbton"),
    (VideoProcAmp_Saturation.0, "Sättigung"),
    (VideoProcAmp_Sharpness.0, "Schärfe"),
    (VideoProcAmp_Gamma.0, "Gamma"),
    (VideoProcAmp_ColorEnable.0, "Farbe ein"),
    (VideoProcAmp_WhiteBalance.0, "Weißabgleich"),
    (VideoProcAmp_BacklightCompensation.0, "Gegenlicht"),
    (VideoProcAmp_Gain.0, "Verstärkung"),
    (13, "Netzfrequenz (PowerlineFrequency)"),
];

const CAMCTRL: [(i32, &str); 7] = [
    (CameraControl_Pan.0, "Schwenken"),
    (CameraControl_Tilt.0, "Neigen"),
    (CameraControl_Roll.0, "Drehen"),
    (CameraControl_Zoom.0, "Zoom"),
    (CameraControl_Exposure.0, "Belichtung"),
    (CameraControl_Iris.0, "Blende"),
    (CameraControl_Focus.0, "Fokus"),
];

const ERWEITERT: [(KSPROPERTY_CAMERACONTROL_EXTENDED_PROPERTY, &str); 4] = [
    (
        KSPROPERTY_CAMERACONTROL_EXTENDED_BACKGROUNDSEGMENTATION,
        "Hintergrund (BACKGROUNDSEGMENTATION)",
    ),
    (
        KSPROPERTY_CAMERACONTROL_EXTENDED_EYEGAZECORRECTION,
        "Blickkontakt (EYEGAZECORRECTION)",
    ),
    (
        KSPROPERTY_CAMERACONTROL_EXTENDED_DIGITALWINDOW,
        "Auto-Rahmen (DIGITALWINDOW)",
    ),
    (
        KSPROPERTY_CAMERACONTROL_EXTENDED_VIDEOHDR,
        "Video-HDR (VIDEOHDR)",
    ),
];

fn text_attribut(a: &IMFActivate, schluessel: &GUID) -> Result<String> {
    let mut p = PWSTR::null();
    let mut laenge = 0u32;
    // SICHER: Ausgabezeiger auf lokale Variablen; Ergebnis ist CoTaskMem und wird übernommen.
    unsafe { a.GetAllocatedString(schluessel, &mut p, &mut laenge)? };
    // SICHER: siehe oben.
    Ok(unsafe { text_uebernehmen(p) })
}

fn procamp(quelle: &IMFMediaSource) -> Result<Vec<Regler>> {
    let p: IAMVideoProcAmp = quelle.cast()?;
    let mut liste = Vec::new();
    for (id, name) in PROCAMP {
        let (mut min, mut max, mut schritt, mut standard, mut flags) = (0, 0, 0, 0, 0);
        // SICHER: Zeiger auf lokale Variablen.
        if unsafe {
            p.GetRange(
                id,
                &mut min,
                &mut max,
                &mut schritt,
                &mut standard,
                &mut flags,
            )
        }
        .is_err()
        {
            continue; // nicht unterstützt
        }
        let (mut w, mut f) = (0, 0);
        // SICHER: Zeiger auf lokale Variablen.
        let aktuell = unsafe { p.Get(id, &mut w, &mut f) }.ok().map(|_| (w, f));
        liste.push(Regler {
            name,
            min,
            max,
            schritt,
            standard,
            wert: aktuell.map(|(w, _)| w),
            auto_moeglich: flags & VideoProcAmp_Flags_Auto.0 != 0,
            auto_an: aktuell.map(|(_, f)| f & VideoProcAmp_Flags_Auto.0 != 0),
        });
    }
    Ok(liste)
}

fn camctrl(quelle: &IMFMediaSource) -> Result<Vec<Regler>> {
    let p: IAMCameraControl = quelle.cast()?;
    let mut liste = Vec::new();
    for (id, name) in CAMCTRL {
        let (mut min, mut max, mut schritt, mut standard, mut flags) = (0, 0, 0, 0, 0);
        // SICHER: Zeiger auf lokale Variablen.
        if unsafe {
            p.GetRange(
                id,
                &mut min,
                &mut max,
                &mut schritt,
                &mut standard,
                &mut flags,
            )
        }
        .is_err()
        {
            continue;
        }
        let (mut w, mut f) = (0, 0);
        // SICHER: Zeiger auf lokale Variablen.
        let aktuell = unsafe { p.Get(id, &mut w, &mut f) }.ok().map(|_| (w, f));
        liste.push(Regler {
            name,
            min,
            max,
            schritt,
            standard,
            wert: aktuell.map(|(w, _)| w),
            auto_moeglich: flags & CameraControl_Flags_Auto.0 != 0,
            auto_an: aktuell.map(|(_, f)| f & CameraControl_Flags_Auto.0 != 0),
        });
    }
    Ok(liste)
}

fn erweitert(quelle: &IMFMediaSource) -> Result<Vec<Erweitert>> {
    let dienst: IMFGetService = quelle.cast()?;
    // SICHER: GUID_NULL ist laut Dokumentation der Dienst für IMFExtendedCameraController.
    let ctrl: IMFExtendedCameraController = unsafe { dienst.GetService(&GUID::zeroed())? };
    Ok(ERWEITERT
        .iter()
        .map(|(id, name)| {
            // SICHER: Aufrufe ohne Zeiger; Steuerung wird nur gelesen.
            let r = unsafe { ctrl.GetExtendedCameraControl(FILTER_SCOPE, id.0 as u32) }
                .map(|c| unsafe { (c.GetCapabilities(), c.GetFlags()) });
            Erweitert {
                name,
                faehigkeiten: wert(r),
            }
        })
        .collect())
}

/// Erzeugt den Konfigurationsmanager des Frame Servers (Kamera-Standardwerte für alle Apps).
/// Braucht gestartetes Media Foundation. Der Aufrufer muss `Shutdown` aufrufen.
fn konfiguration() -> Result<IMFCameraConfigurationManager> {
    // SICHER: Aufruf mit Konstante, Ergebnis ist ein gültiges Interface.
    unsafe {
        CoCreateInstance(
            &CLSID_CameraConfigurationManager,
            None,
            CLSCTX_INPROC_SERVER,
        )
    }
}

/// Prüft, ob der Frame Server Kamera-Standardwerte anbietet (`IMFCameraConfigurationManager`).
pub fn konfiguration_pruefen() -> Result<bool> {
    let k = konfiguration()?;
    // SICHER: Objekt wird danach nicht mehr benutzt.
    unsafe { k.Shutdown() };
    Ok(true)
}

/// Liest, wie viele Standardwerte für diese Kamera gespeichert sind. Ändert nichts.
fn standardwerte(a: &IMFActivate) -> Result<u32> {
    let k = konfiguration()?;
    // SICHER: das IMFActivate der Kamera dient als Attributspeicher; Aufruf ohne Zeiger.
    let ergebnis = unsafe { k.LoadDefaults(a) }.map(|liste| unsafe { liste.GetControlCount() });
    // SICHER: Objekt wird danach nicht mehr benutzt.
    unsafe { k.Shutdown() };
    ergebnis
}

fn kamera(a: &IMFActivate) -> Kamera {
    let name = text_attribut(a, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME)
        .unwrap_or_else(|e| format!("(Name: {})", fehler(&e)));
    let link = wert(text_attribut(
        a,
        &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK,
    ));
    // SICHER: öffnet die Kamera; Shutdown folgt unten in jedem Fall.
    match unsafe { a.ActivateObject::<IMFMediaSource>() } {
        Err(e) => Kamera {
            name,
            link,
            geoeffnet: Err(fehler(&e)),
            procamp: Err("nicht geöffnet".into()),
            camctrl: Err("nicht geöffnet".into()),
            erweitert: Err("nicht geöffnet".into()),
            standardwerte: Err("nicht geöffnet".into()),
        },
        Ok(quelle) => {
            let k = Kamera {
                name,
                link,
                geoeffnet: Ok(()),
                procamp: wert(procamp(&quelle)),
                camctrl: wert(camctrl(&quelle)),
                erweitert: wert(erweitert(&quelle)),
                standardwerte: wert(standardwerte(a)),
            };
            // SICHER: Quelle wird danach nicht mehr benutzt.
            let _ = unsafe { quelle.Shutdown() };
            // SICHER: gibt die von ActivateObject angelegten Objekte frei.
            let _ = unsafe { a.ShutdownObject() };
            k
        }
    }
}

/// Alle Videoaufnahmegeräte mit Reglerbereichen.
pub fn lesen() -> Result<Vec<Kamera>> {
    let mut attribute: Option<IMFAttributes> = None;
    // SICHER: Ausgabezeiger auf lokale Variable.
    unsafe { MFCreateAttributes(&mut attribute, 1)? };
    let attribute = attribute
        .ok_or_else(|| windows::core::Error::from_hresult(windows::Win32::Foundation::E_POINTER))?;
    // SICHER: Zeiger auf Konstanten.
    unsafe {
        attribute.SetGUID(
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
        )?
    };
    let mut feld: *mut Option<IMFActivate> = core::ptr::null_mut();
    let mut anzahl = 0u32;
    // SICHER: Ausgabezeiger auf lokale Variablen.
    unsafe { MFEnumDeviceSources(&attribute, &mut feld, &mut anzahl)? };
    let mut kameras = Vec::new();
    if !feld.is_null() {
        // SICHER: Windows liefert ein Feld mit `anzahl` Einträgen.
        let eintraege = unsafe { core::slice::from_raw_parts_mut(feld, anzahl as usize) };
        for e in eintraege.iter_mut() {
            // `take` übernimmt die Referenz, Drop gibt sie frei.
            if let Some(a) = e.take() {
                kameras.push(kamera(&a));
            }
        }
        // SICHER: Feld stammt von Windows (CoTaskMemAlloc), Einträge sind bereits freigegeben.
        unsafe { CoTaskMemFree(Some(feld as *const _)) };
    }
    Ok(kameras)
}
