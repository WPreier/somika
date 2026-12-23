// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Kameras lesen: Media Foundation (Aufzählung, Quelle), `IAMVideoProcAmp`, `IAMCameraControl`,
//! erweiterte Steuerungen (`IMFExtendedCameraController`, Windows Studio Effects).
//!
//! Die Probe öffnet jede Kamera kurz (die Kamera-LED kann aufleuchten) und schließt sie sofort.
//! Es wird kein Bild gelesen und nichts verändert.

use super::com::text_uebernehmen;
use super::{fehler, wert};
use crate::bericht::{Erweitert, Kamera, Regler, Wert};
use crate::regler::{Gespeichert, Vorgabe};
use crate::steuerung::{self, Gruppe, KameraRegler, StandardAktion};
use windows::Win32::Media::DirectShow::{
    CameraControl_Exposure, CameraControl_Flags_Auto, CameraControl_Focus, CameraControl_Iris,
    CameraControl_Pan, CameraControl_Roll, CameraControl_Tilt, CameraControl_Zoom,
    IAMCameraControl, IAMVideoProcAmp, VideoProcAmp_BacklightCompensation, VideoProcAmp_Brightness,
    VideoProcAmp_ColorEnable, VideoProcAmp_Contrast, VideoProcAmp_Flags_Auto, VideoProcAmp_Gain,
    VideoProcAmp_Gamma, VideoProcAmp_Hue, VideoProcAmp_Saturation, VideoProcAmp_Sharpness,
    VideoProcAmp_WhiteBalance,
};
use windows::Win32::Media::KernelStreaming::{
    KSIDENTIFIER, KSIDENTIFIER_0_0, KSPROPERTY_CAMERACONTROL_EXTENDED_BACKGROUNDSEGMENTATION,
    KSPROPERTY_CAMERACONTROL_EXTENDED_DIGITALWINDOW,
    KSPROPERTY_CAMERACONTROL_EXTENDED_EYEGAZECORRECTION,
    KSPROPERTY_CAMERACONTROL_EXTENDED_PROPERTY, KSPROPERTY_CAMERACONTROL_EXTENDED_VIDEOHDR,
    KSPROPERTY_TYPE_SET, KSPROPERTY_VIDEOPROCAMP_FLAGS_AUTO, KSPROPERTY_VIDEOPROCAMP_FLAGS_MANUAL,
    KSPROPERTY_VIDEOPROCAMP_S, PROPSETID_VIDCAP_CAMERACONTROL, PROPSETID_VIDCAP_VIDEOPROCAMP,
};
use windows::Win32::Media::MediaFoundation::{
    CLSID_CameraConfigurationManager, IMFActivate, IMFAttributes, IMFCameraConfigurationManager,
    IMFCameraControlDefaultsCollection, IMFExtendedCameraControl, IMFExtendedCameraController,
    IMFGetService, IMFMediaSource, MF_CAMERA_CONTROL_CONFIGURATION_TYPE_POSTSTART,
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

/// Alle Videoaufnahmegeräte in der Reihenfolge von Windows (diese Reihenfolge ergibt die
/// Kamera-Nummer von `kamera-standard`).
fn aktivierungen() -> Result<Vec<IMFActivate>> {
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
    let mut liste = Vec::new();
    if !feld.is_null() {
        // SICHER: Windows liefert ein Feld mit `anzahl` Einträgen.
        let eintraege = unsafe { core::slice::from_raw_parts_mut(feld, anzahl as usize) };
        for e in eintraege.iter_mut() {
            // `take` übernimmt die Referenz, Drop gibt sie später frei.
            if let Some(a) = e.take() {
                liste.push(a);
            }
        }
        // SICHER: Feld stammt von Windows (CoTaskMemAlloc), Einträge sind übernommen.
        unsafe { CoTaskMemFree(Some(feld as *const _)) };
    }
    Ok(liste)
}

/// Name und symbolischer Link aller Kameras (ohne sie zu öffnen), für die Auswahl im Fenster.
pub fn liste() -> Result<Vec<(String, String)>> {
    Ok(aktivierungen()?
        .iter()
        .filter_map(|a| {
            let link =
                text_attribut(a, &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK).ok()?;
            let name = text_attribut(a, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME)
                .unwrap_or_else(|_| crate::sprache::t("Kamera", "Camera").into());
            Some((name, link))
        })
        .collect())
}

/// Alle Videoaufnahmegeräte mit Reglerbereichen.
pub fn lesen() -> Result<Vec<Kamera>> {
    Ok(aktivierungen()?.iter().map(kamera).collect())
}

// ---------------------------------------------------------------------------------------------
// Vorversuch M0-4: Standardwerte für alle Apps (Frame Server) schreiben.
// Vorbild: Microsoft-Beispiel Windows-Camera/Samples/CameraSettingsExternalSettingsApp,
// DefaultControlHelper.cpp (DefaultControllerVidCapVideoProcAmp).
// ---------------------------------------------------------------------------------------------

/// Größe von `KSPROPERTY_VIDEOPROCAMP_S` (gleich aufgebaut wie `KSPROPERTY_CAMERACONTROL_S`).
const GROESSE: u32 = core::mem::size_of::<KSPROPERTY_VIDEOPROCAMP_S>() as u32;

fn satz(g: Gruppe) -> GUID {
    match g {
        Gruppe::Bild => PROPSETID_VIDCAP_VIDEOPROCAMP,
        Gruppe::Kamera => PROPSETID_VIDCAP_CAMERACONTROL,
        // kommt hier nicht an (`regler::vorgaben` lässt sie weg); nur der Vollständigkeit halber
        Gruppe::Erweitert => {
            windows::Win32::Media::KernelStreaming::KSPROPERTYSETID_ExtendedCameraControl
        }
    }
}

/// Liest Satz, Kennung und Wert aus einem gesperrten Steuerungspuffer.
///
/// SICHER (Vorbedingung): `zeiger` zeigt auf mindestens `groesse` lesbare Bytes.
unsafe fn eintrag_lesen(zeiger: *const core::ffi::c_void, groesse: u32) -> String {
    if zeiger.is_null() || (groesse as usize) < core::mem::size_of::<KSIDENTIFIER>() {
        return format!("unbekannter Eintrag ({groesse} Bytes)");
    }
    // SICHER: Größe oben geprüft; unaligned, weil die Ausrichtung nicht zugesichert ist.
    let id = unsafe { core::ptr::read_unaligned(zeiger as *const KSIDENTIFIER) };
    // SICHER: KSIDENTIFIER ist eine Union aus POD-Feldern; jede Bitfolge ist gültig.
    let kopf = unsafe { id.Anonymous.Anonymous };
    let gruppe = if kopf.Set == PROPSETID_VIDCAP_VIDEOPROCAMP {
        Some(Gruppe::Bild)
    } else if kopf.Set == PROPSETID_VIDCAP_CAMERACONTROL {
        Some(Gruppe::Kamera)
    } else {
        None
    };
    match gruppe.and_then(|g| steuerung::regler_zu(g, kopf.Id)) {
        Some(r) if groesse >= GROESSE => {
            // SICHER: Größe oben geprüft.
            let s =
                unsafe { core::ptr::read_unaligned(zeiger as *const KSPROPERTY_VIDEOPROCAMP_S) };
            format!("{} = {} (Regler {})", r.name, s.Value, r.schluessel)
        }
        _ => format!(
            "Satz {:?}, Kennung {} (nicht von somika)",
            kopf.Set, kopf.Id
        ),
    }
}

/// Gespeicherte Standardwerte aller Kameras: (Name, Liste als Text).
pub fn standardwerte_lesen() -> Result<Vec<(String, Wert<Vec<String>>)>> {
    let mut ergebnis = Vec::new();
    for a in aktivierungen()? {
        let name = text_attribut(&a, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME)
            .unwrap_or_else(|e| format!("(Name: {})", fehler(&e)));
        ergebnis.push((name, wert(standardwerte_texte(&a))));
    }
    Ok(ergebnis)
}

fn standardwerte_texte(a: &IMFActivate) -> Result<Vec<String>> {
    let k = konfiguration()?;
    let r = (|| {
        // SICHER: Aufruf ohne Zeiger.
        let liste = unsafe { k.LoadDefaults(a)? };
        let mut texte = Vec::new();
        // SICHER: Aufrufe ohne Zeiger; Index innerhalb der Anzahl.
        for i in 0..unsafe { liste.GetControlCount() } {
            let c = unsafe { liste.GetControl(i)? };
            let (mut z, mut g) = (core::ptr::null_mut(), 0u32);
            // SICHER: Ausgabezeiger auf lokale Variablen; Unlock folgt direkt danach.
            unsafe { c.LockControlData(&mut z, &mut g, None, None)? };
            // SICHER: Windows liefert `g` gültige Bytes ab `z`, solange gesperrt.
            texte.push(unsafe { eintrag_lesen(z, g) });
            // SICHER: zu LockControlData oben.
            unsafe { c.UnlockControlData()? };
        }
        Ok(texte)
    })();
    // SICHER: Objekt wird danach nicht mehr benutzt.
    unsafe { k.Shutdown() };
    r
}

/// Bereich (Min, Max) eines Reglers direkt von der Kamera; öffnet sie dazu kurz.
fn bereich(a: &IMFActivate, r: KameraRegler) -> Result<(i32, i32)> {
    // SICHER: öffnet die Kamera; Shutdown folgt unten in jedem Fall.
    let quelle = unsafe { a.ActivateObject::<IMFMediaSource>()? };
    let (mut min, mut max, mut schritt, mut standard, mut flags) = (0, 0, 0, 0, 0);
    let ergebnis = (|| {
        match r.gruppe {
            Gruppe::Bild => {
                let p: IAMVideoProcAmp = quelle.cast()?;
                // SICHER: Zeiger auf lokale Variablen.
                unsafe {
                    p.GetRange(
                        r.id as i32,
                        &mut min,
                        &mut max,
                        &mut schritt,
                        &mut standard,
                        &mut flags,
                    )?
                }
            }
            Gruppe::Erweitert => {
                return Err(windows::core::Error::from_hresult(
                    windows::Win32::Foundation::E_NOTIMPL,
                ));
            }
            Gruppe::Kamera => {
                let p: IAMCameraControl = quelle.cast()?;
                // SICHER: Zeiger auf lokale Variablen.
                unsafe {
                    p.GetRange(
                        r.id as i32,
                        &mut min,
                        &mut max,
                        &mut schritt,
                        &mut standard,
                        &mut flags,
                    )?
                }
            }
        }
        Ok((min, max))
    })();
    // SICHER: Quelle wird danach nicht mehr benutzt.
    let _ = unsafe { quelle.Shutdown() };
    // SICHER: gibt die von ActivateObject angelegten Objekte frei.
    let _ = unsafe { a.ShutdownObject() };
    ergebnis
}

/// Schreibt einen Standardwert in die Sammlung des Frame Servers (Flags MANUAL oder AUTO; beide
/// Zahlen sind in ProcAmp und CameraControl gleich: 2 und 1).
fn eintrag_schreiben(
    sammlung: &IMFCameraControlDefaultsCollection,
    set: GUID,
    id: u32,
    w: i32,
    auto: bool,
) -> Result<()> {
    // SICHER: Zeiger auf lokale GUID; Größen wie im Microsoft-Beispiel.
    let c = unsafe {
        sammlung.GetOrAddControl(
            MF_CAMERA_CONTROL_CONFIGURATION_TYPE_POSTSTART,
            &set,
            id,
            GROESSE,
            GROESSE,
        )?
    };
    let (mut z, mut zg, mut d, mut dg) = (core::ptr::null_mut(), 0u32, core::ptr::null_mut(), 0u32);
    // SICHER: Ausgabezeiger auf lokale Variablen; Unlock folgt in jedem Fall.
    unsafe { c.LockControlData(&mut z, &mut zg, Some(&mut d), Some(&mut dg))? };
    let geschrieben = if z.is_null() || d.is_null() || zg < GROESSE || dg < GROESSE {
        false
    } else {
        let mut s = KSPROPERTY_VIDEOPROCAMP_S::default();
        s.Property.Anonymous.Anonymous = KSIDENTIFIER_0_0 {
            Set: set,
            Id: id,
            Flags: KSPROPERTY_TYPE_SET,
        };
        s.Value = w;
        s.Flags = if auto {
            KSPROPERTY_VIDEOPROCAMP_FLAGS_AUTO as u32
        } else {
            KSPROPERTY_VIDEOPROCAMP_FLAGS_MANUAL as u32
        };
        // SICHER: beide Puffer sind gesperrt und mindestens GROESSE Bytes groß.
        unsafe {
            core::ptr::write_unaligned(z as *mut KSPROPERTY_VIDEOPROCAMP_S, s);
            core::ptr::write_unaligned(d as *mut KSPROPERTY_VIDEOPROCAMP_S, s);
        }
        true
    };
    // SICHER: zu LockControlData oben.
    unsafe { c.UnlockControlData()? };
    if geschrieben {
        Ok(())
    } else {
        Err(windows::core::Error::from_hresult(
            windows::Win32::Foundation::E_UNEXPECTED,
        ))
    }
}

/// HRESULT von `ERROR_DEVICE_NOT_CONNECTED`: keine Kamera mit diesem Link.
pub const NICHT_VERBUNDEN: u32 = 0x8007_048F;

/// Regler der Kamera mit diesem Link (Bereiche, jetzige Werte); öffnet sie dazu kurz. Für den
/// erhöhten Prozess, der dem Aufrufer die Bereiche nicht glaubt (ab 0.3.4, R-03).
pub fn regler_von(link: &str) -> Result<Vec<crate::regler::Info>> {
    let a = aktivierung_zu(link)?;
    // SICHER: öffnet die Kamera; Shutdown folgt unten in jedem Fall.
    let quelle = unsafe { a.ActivateObject::<IMFMediaSource>()? };
    let liste = Steuer::neu(&quelle).lesen();
    // SICHER: Quelle wird danach nicht mehr benutzt.
    let _ = unsafe { quelle.Shutdown() };
    // SICHER: gibt die von ActivateObject angelegten Objekte frei.
    let _ = unsafe { a.ShutdownObject() };
    Ok(liste)
}

/// Die Kamera mit diesem symbolischen Link (für den Frame Server).
fn aktivierung_zu(link: &str) -> Result<IMFActivate> {
    aktivierungen()?
        .into_iter()
        .find(|a| {
            text_attribut(a, &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK)
                .is_ok_and(|l| l.eq_ignore_ascii_case(link))
        })
        .ok_or_else(|| {
            windows::core::Error::from_hresult(windows::core::HRESULT(NICHT_VERBUNDEN as i32))
        })
}

/// Frame-Server-Sammlung der Kamera laden, `aendern` anwenden, speichern (ab 0.3.1, M4-1).
fn sammlung_aendern(
    link: &str,
    aendern: impl FnOnce(&IMFCameraControlDefaultsCollection) -> Result<()>,
) -> Result<()> {
    let a = aktivierung_zu(link)?;
    let k = konfiguration()?;
    let ergebnis = (|| {
        // SICHER: Aufruf ohne Zeiger; das IMFActivate dient als Attributspeicher.
        let sammlung = unsafe { k.LoadDefaults(&a)? };
        aendern(&sammlung)?;
        // SICHER: Aufruf ohne Zeiger.
        unsafe { k.SaveDefaults(&sammlung) }
    })();
    // SICHER: Objekt wird danach nicht mehr benutzt.
    unsafe { k.Shutdown() };
    ergebnis
}

/// Alle Werte als Standard für alle Apps speichern (wie die Windows-Einstellungen). Die Werte sind
/// schon in den Bereich des Treibers gezwungen. Jeder Wert wird einzeln gespeichert: Lehnt der
/// Frame Server einen ab (W-42: `0x8007000D` „Daten ungültig“), fällt nur dieser weg. Ergebnis:
/// die gespeicherten und die abgelehnten Vorgaben (mit Fehlercode). Fehler nur, wenn der Frame
/// Server selbst nicht geht oder kein einziger Wert gespeichert wurde.
pub fn vorgaben_speichern(link: &str, vorgaben: &[Vorgabe]) -> Result<Gespeichert> {
    let a = aktivierung_zu(link)?;
    let k = konfiguration()?;
    let ergebnis = (|| {
        // SICHER: Aufruf ohne Zeiger; das IMFActivate dient als Attributspeicher.
        let sammlung = unsafe { k.LoadDefaults(&a)? };
        let (mut gut, mut schlecht) = (Vec::new(), Vec::new());
        let mut erster = None;
        for v in vorgaben {
            let set = satz(v.regler.gruppe);
            let r = eintrag_schreiben(&sammlung, set, v.regler.id, v.wert, v.auto)
                // SICHER: Aufruf ohne Zeiger.
                .and_then(|()| unsafe { k.SaveDefaults(&sammlung) });
            match r {
                Ok(()) => gut.push(*v),
                Err(e) => {
                    // Eintrag wieder heraus, damit die Sammlung dem Gespeicherten entspricht
                    // SICHER: Zeiger auf lokale GUID.
                    let _ = unsafe { sammlung.RemoveControl(&set, v.regler.id) };
                    schlecht.push((*v, e.code().0 as u32));
                    erster.get_or_insert(e);
                }
            }
        }
        match erster {
            Some(e) if gut.is_empty() => Err(e),
            _ => Ok((gut, schlecht)),
        }
    })();
    // SICHER: Objekt wird danach nicht mehr benutzt.
    unsafe { k.Shutdown() };
    ergebnis
}

/// Alle gespeicherten Standardwerte dieser Kamera entfernen (auch die der Windows-Einstellungen);
/// danach gilt wieder, was die Kamera selbst mitbringt.
pub fn vorgaben_entfernen(link: &str) -> Result<()> {
    // SICHER: Aufruf ohne Zeiger.
    sammlung_aendern(link, |sammlung| unsafe { sammlung.RemoveAllControls() })
}

/// Setzt oder entfernt einen Standardwert für alle Apps. Liefert eine Meldung für den Nutzer.
pub fn standardwert_aendern(
    nr: usize,
    r: KameraRegler,
    aktion: StandardAktion,
) -> core::result::Result<String, String> {
    let liste = aktivierungen().map_err(|e| fehler(&e))?;
    let a = liste
        .get(nr - 1)
        .ok_or_else(|| format!("Kamera {nr} gibt es nicht ({} gefunden)", liste.len()))?;
    let name = text_attribut(a, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME).unwrap_or_default();
    if let StandardAktion::Setzen(w) = aktion {
        let (min, max) = bereich(a, r)
            .map_err(|e| format!("{} kann diese Kamera nicht ({})", r.name, fehler(&e)))?;
        if w < min || w > max {
            return Err(format!(
                "{} = {w} liegt außerhalb von {min} bis {max}",
                r.name
            ));
        }
    }
    let k = konfiguration().map_err(|e| fehler(&e))?;
    let set = satz(r.gruppe);
    let ergebnis = (|| -> Result<()> {
        // SICHER: Aufruf ohne Zeiger.
        let sammlung = unsafe { k.LoadDefaults(a)? };
        match aktion {
            StandardAktion::Entfernen => {
                // SICHER: Zeiger auf lokale GUID.
                unsafe { sammlung.RemoveControl(&set, r.id)? };
            }
            StandardAktion::Setzen(w) => {
                eintrag_schreiben(&sammlung, set, r.id, w, false)?;
            }
        }
        // SICHER: Aufruf ohne Zeiger.
        unsafe { k.SaveDefaults(&sammlung)? };
        Ok(())
    })();
    // SICHER: Objekt wird danach nicht mehr benutzt.
    unsafe { k.Shutdown() };
    ergebnis.map_err(|e| {
        if e.code() == windows::Win32::Foundation::E_ACCESSDENIED {
            // Befund W-42b: Windows speichert Kamera-Standardwerte nur mit Administratorrechten
            format!(
                "{} – braucht Administratorrechte (Eingabeaufforderung „Als Administrator ausführen“)",
                fehler(&e)
            )
        } else {
            fehler(&e)
        }
    })?;
    Ok(match aktion {
        StandardAktion::Setzen(w) => format!(
            "{name}: {} = {w} als Standard für alle Apps gespeichert.\n\
             Prüfen: Windows-Kamera-App neu öffnen; Einstellungen › Bluetooth und Geräte › Kameras › {name}.\n\
             Zurück: somika kamera-standard {nr} {} entfernen",
            r.name, r.schluessel
        ),
        StandardAktion::Entfernen => format!(
            "{name}: Standardwert für {} entfernt (die Kamera nimmt wieder ihren eigenen Wert).",
            r.name
        ),
    })
}

// ---------------------------------------------------------------------------------------------
// Regler im Fenster (M3-2, ab 0.2.3): über die Quelle, die die Vorschau ohnehin geöffnet hat.
// ---------------------------------------------------------------------------------------------

/// Regler einer geöffneten Kamera (`IAMVideoProcAmp`, `IAMCameraControl`). Lebt im Thread der
/// Vorschau, wie die Quelle selbst.
pub struct Steuer {
    bild: Option<IAMVideoProcAmp>,
    kamera: Option<IAMCameraControl>,
    /// erweiterte Steuerungen (Video-HDR, Studio Effects; ab 0.3.6)
    erweitert: Option<IMFExtendedCameraController>,
}

/// `VideoProcAmp_Flags_Manual` bzw. `CameraControl_Flags_Manual` (beide 2)
const MANUELL: i32 = 2;

impl Steuer {
    pub fn neu(quelle: &IMFMediaSource) -> Self {
        let erweitert = quelle.cast::<IMFGetService>().ok().and_then(|d| {
            // SICHER: GUID_NULL ist laut Dokumentation der Dienst für IMFExtendedCameraController.
            unsafe { d.GetService(&GUID::zeroed()) }.ok()
        });
        Self {
            bild: quelle.cast().ok(),
            kamera: quelle.cast().ok(),
            erweitert,
        }
    }

    /// Eine erweiterte Steuerung der ganzen Kamera (nicht eines Stroms).
    fn erweiterte(&self, r: KameraRegler) -> Option<IMFExtendedCameraControl> {
        // SICHER: Aufruf mit Zahlen.
        unsafe {
            self.erweitert
                .as_ref()?
                .GetExtendedCameraControl(FILTER_SCOPE, r.id)
                .ok()
        }
    }

    /// Fähigkeiten und Schalter einer erweiterten Steuerung.
    fn erweitert_lesen(&self, r: KameraRegler) -> Option<crate::regler::Info> {
        let c = self.erweiterte(r)?;
        // SICHER: Aufrufe ohne Zeiger, nur lesen.
        let (faehig, flags) = unsafe { (c.GetCapabilities(), c.GetFlags()) };
        crate::regler::erweitert_info(r, faehig, flags)
    }

    /// Bereich (min, max, Schritt, Standard) und ob Auto geht.
    fn bereich(&self, r: KameraRegler) -> Option<((i32, i32, i32, i32), bool)> {
        let (mut min, mut max, mut schritt, mut standard, mut flags) = (0, 0, 0, 0, 0);
        let id = r.id as i32;
        // SICHER: Zeiger auf lokale Variablen.
        let ok = unsafe {
            match r.gruppe {
                Gruppe::Erweitert => return None,
                Gruppe::Bild => self.bild.as_ref()?.GetRange(
                    id,
                    &mut min,
                    &mut max,
                    &mut schritt,
                    &mut standard,
                    &mut flags,
                ),
                Gruppe::Kamera => self.kamera.as_ref()?.GetRange(
                    id,
                    &mut min,
                    &mut max,
                    &mut schritt,
                    &mut standard,
                    &mut flags,
                ),
            }
        }
        .is_ok();
        // Auto-Bit ist bei beiden Schnittstellen 1
        ok.then_some((
            (min, max, schritt, standard),
            flags & VideoProcAmp_Flags_Auto.0 != 0,
        ))
    }

    /// Aktueller Wert und ob Auto an ist.
    fn stand(&self, r: KameraRegler) -> Option<(i32, bool)> {
        let (mut w, mut f) = (0, 0);
        let id = r.id as i32;
        // SICHER: Zeiger auf lokale Variablen.
        let ok = unsafe {
            match r.gruppe {
                Gruppe::Erweitert => return None,
                Gruppe::Bild => self.bild.as_ref()?.Get(id, &mut w, &mut f),
                Gruppe::Kamera => self.kamera.as_ref()?.Get(id, &mut w, &mut f),
            }
        }
        .is_ok();
        ok.then_some((w, f & VideoProcAmp_Flags_Auto.0 != 0))
    }

    /// Alle Regler des Kamera-Bereichs, die diese Kamera hat (`crate::regler::zeilen`).
    pub fn lesen(&self) -> Vec<crate::regler::Info> {
        crate::regler::zeilen()
            .into_iter()
            .filter_map(|r| {
                if r.gruppe == Gruppe::Erweitert {
                    return self.erweitert_lesen(r);
                }
                let (b, auto) = self.bereich(r)?;
                let stand = self.stand(r).unwrap_or((b.3, false));
                crate::regler::Info::neu(r, b, auto, stand)
            })
            .collect()
    }

    /// Nur Wert und Auto neu lesen (Bereiche bleiben).
    pub fn nachlesen(&self, liste: &mut [crate::regler::Info]) {
        for i in liste {
            if i.regler.gruppe == Gruppe::Erweitert {
                if let Some(n) = self.erweitert_lesen(i.regler) {
                    i.wert = i.begrenzen(n.wert);
                }
                continue;
            }
            if let Some((w, a)) = self.stand(i.regler) {
                i.wert = i.begrenzen(w);
                i.auto = a && i.auto_moeglich;
            }
        }
    }

    /// Wert setzen; `auto`: Kamera regelt selbst (nur wenn sie es kann).
    pub fn setzen(&self, i: &crate::regler::Info, wert: i32, auto: bool) -> Result<()> {
        let flags = if auto && i.auto_moeglich {
            VideoProcAmp_Flags_Auto.0
        } else {
            MANUELL
        };
        let w = i.begrenzen(wert);
        if i.regler.gruppe == Gruppe::Erweitert {
            // nur angebotene Einstellungen (R-05), dann übernehmen
            if !i.auswahl().iter().any(|(x, _)| *x == w) {
                return Err(windows::core::Error::from_hresult(
                    windows::Win32::Foundation::E_INVALIDARG,
                ));
            }
            let c = self.erweiterte(i.regler).ok_or_else(|| {
                windows::core::Error::from_hresult(windows::Win32::Foundation::E_NOINTERFACE)
            })?;
            // SICHER: Aufrufe mit Zahlen; die Nutzdaten der Steuerung bleiben, wie die Kamera
            // sie hat (beim Auto-Rahmen der zuletzt gesetzte Bildausschnitt).
            return unsafe {
                c.SetFlags(w as u64)?;
                c.CommitSettings()
            };
        }
        let id = i.regler.id as i32;
        let fehlt =
            || windows::core::Error::from_hresult(windows::Win32::Foundation::E_NOINTERFACE);
        // SICHER: Aufruf mit Zahlen; Wert liegt im Bereich, den der Treiber gemeldet hat.
        unsafe {
            match i.regler.gruppe {
                Gruppe::Erweitert => unreachable!("oben behandelt"),
                Gruppe::Bild => self.bild.as_ref().ok_or_else(fehlt)?.Set(id, w, flags),
                Gruppe::Kamera => self.kamera.as_ref().ok_or_else(fehlt)?.Set(id, w, flags),
            }
        }
    }
}
