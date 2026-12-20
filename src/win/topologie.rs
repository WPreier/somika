// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Audio-Topologie eines Aufnahmegeräts lesen (DeviceTopology API) und die Mikrofonverstärkung
//! finden (M2-2, ab 0.1.4). Nur dokumentierte Schnittstellen.
//!
//! Weg: Endpunkt › `IDeviceTopology` › Anschluss 0 › gegenüberliegender Anschluss im Treiber ›
//! von dort rückwärts („incoming“) bis zum Mikrofon. Jeder Lautstärke-Knoten
//! (`KSNODETYPE_VOLUME` mit `IAudioVolumeLevel`) ist ein Kandidat; welcher die Verstärkung ist,
//! entscheidet `crate::verstaerkung::waehlen`.

use super::audio::geraete_aufzaehler;
use super::com::text_uebernehmen;
use crate::verstaerkung::{self, Teil};
use windows::Win32::Media::Audio::{
    Connector, IAudioVolumeLevel, IDeviceTopology, IPart, PartType, Subunit,
};
use windows::Win32::Media::KernelStreaming::{
    KSNODETYPE_ADC, KSNODETYPE_AGC, KSNODETYPE_LOUDNESS, KSNODETYPE_MUTE, KSNODETYPE_MUX,
    KSNODETYPE_SUM, KSNODETYPE_VOLUME,
};
use windows::Win32::System::Com::CLSCTX_ALL;
use windows::core::{GUID, HSTRING, Interface, PCWSTR, Result};

/// Schutz gegen Schleifen in fehlerhaften Treibern
const TIEFE_MAX: u32 = 32;
const TEILE_MAX: usize = 256;

/// Ein Teil der Topologie (für `somika verstaerkung` und die Auswahl).
pub struct Knoten {
    pub name: String,
    pub art: String,
    pub abstand: u32,
    /// Lautstärke-Knoten: Schnittstelle und Bereich (min, max, Schritt) in dB
    pub stufe: Option<(IAudioVolumeLevel, (f32, f32, f32))>,
}

impl Knoten {
    /// Aktueller Wert eines Lautstärke-Knotens in dB (Kanal 0); None ohne Lautstärke.
    pub fn jetzt_db(&self) -> Option<Result<f32>> {
        let (s, _) = self.stufe.as_ref()?;
        // SICHER: Aufruf ohne Zeiger.
        Some(unsafe { s.GetLevel(0) })
    }
}

fn art(typ: PartType, untertyp: GUID) -> String {
    let n = match untertyp {
        KSNODETYPE_VOLUME => "Lautstärke",
        KSNODETYPE_MUTE => "Stumm",
        KSNODETYPE_LOUDNESS => "Lautheit",
        KSNODETYPE_AGC => "automatische Pegelregelung",
        KSNODETYPE_SUM => "Summe",
        KSNODETYPE_MUX => "Umschalter",
        KSNODETYPE_ADC => "A/D-Wandler",
        _ if typ == Connector => return "Anschluss".into(),
        _ => return format!("Knoten {untertyp:?}"),
    };
    n.into()
}

fn stufe(teil: &IPart) -> Option<(IAudioVolumeLevel, (f32, f32, f32))> {
    let mut p: *mut core::ffi::c_void = core::ptr::null_mut();
    // SICHER: IID passt zum Zeiger; bei Erfolg gehört der Verweis uns (from_raw übernimmt ihn).
    let stufe = unsafe {
        teil.Activate(CLSCTX_ALL.0, &IAudioVolumeLevel::IID, Some(&mut p))
            .ok()?;
        if p.is_null() {
            return None;
        }
        IAudioVolumeLevel::from_raw(p)
    };
    let (mut min, mut max, mut schritt) = (0f32, 0f32, 0f32);
    // SICHER: Zeiger auf lokale Werte; Kanal 0 gibt es bei jedem Lautstärke-Knoten.
    unsafe { stufe.GetLevelRange(0, &mut min, &mut max, &mut schritt) }.ok()?;
    Some((stufe, (min, max, schritt)))
}

fn sammeln(teil: &IPart, abstand: u32, liste: &mut Vec<Knoten>, gesehen: &mut Vec<u32>) {
    if abstand > TIEFE_MAX || liste.len() >= TEILE_MAX {
        return;
    }
    // SICHER: Aufrufe ohne Zeiger; Texte werden übernommen und freigegeben.
    unsafe {
        let Ok(id) = teil.GetLocalId() else { return };
        if gesehen.contains(&id) {
            return;
        }
        gesehen.push(id);
        let typ = teil.GetPartType().unwrap_or(Subunit);
        let untertyp = teil.GetSubType().unwrap_or_default();
        let name = teil
            .GetName()
            .map(|t| text_uebernehmen(t))
            .unwrap_or_default();
        let stufe = if typ == Subunit && untertyp == KSNODETYPE_VOLUME {
            stufe(teil)
        } else {
            None
        };
        liste.push(Knoten {
            name,
            art: art(typ, untertyp),
            abstand,
            stufe,
        });
        // Ende der Kette: EnumPartsIncoming liefert dann E_NOTFOUND
        let Ok(davor) = teil.EnumPartsIncoming() else {
            return;
        };
        let n = davor.GetCount().unwrap_or(0);
        for i in 0..n {
            if let Ok(t) = davor.GetPart(i) {
                sammeln(&t, abstand + 1, liste, gesehen);
            }
        }
    }
}

/// Alle Teile vom Endpunkt `id` rückwärts bis zum Mikrofon.
pub fn knoten(id: &str) -> Result<Vec<Knoten>> {
    let id = HSTRING::from(id);
    // SICHER: COM ist gestartet; ID nullterminiert; Verweise werden von windows-rs freigegeben.
    let start: IPart = unsafe {
        let geraet = geraete_aufzaehler()?.GetDevice(PCWSTR(id.as_ptr()))?;
        let topo: IDeviceTopology = geraet.Activate(CLSCTX_ALL, None)?;
        topo.GetConnector(0)?.GetConnectedTo()?.cast()?
    };
    let mut liste = Vec::new();
    sammeln(&start, 0, &mut liste, &mut Vec::new());
    Ok(liste)
}

/// Die gefundene Verstärkung eines Mikrofons.
pub struct Verstaerkung {
    stufe: IAudioVolumeLevel,
    pub teil: Teil,
}

impl Verstaerkung {
    /// Verstärkung des Geräts `id` suchen; `endpunkt` = Bereich der normalen Lautstärke in dB.
    pub fn finden(id: &str, endpunkt: Option<(f32, f32)>) -> Result<Option<Self>> {
        let alle = knoten(id)?;
        let (teile, stufen): (Vec<Teil>, Vec<IAudioVolumeLevel>) = alle
            .into_iter()
            .filter_map(|k| {
                let (s, bereich) = k.stufe?;
                Some((
                    Teil {
                        name: k.name,
                        bereich,
                        abstand: k.abstand,
                    },
                    s,
                ))
            })
            .unzip();
        Ok(verstaerkung::waehlen(&teile, endpunkt).map(|i| Self {
            stufe: stufen[i].clone(),
            teil: teile[i].clone(),
        }))
    }

    /// Aktueller Wert in dB (Kanal 0).
    pub fn lesen(&self) -> Result<f32> {
        // SICHER: Aufruf ohne Zeiger.
        unsafe { self.stufe.GetLevel(0) }
    }

    /// Wert in dB für alle Kanäle setzen (begrenzt auf den Bereich).
    pub fn setzen(&self, db: f32) -> Result<()> {
        let (min, max, _) = self.teil.bereich;
        // SICHER: Wert begrenzt; kein Ereigniskontext.
        unsafe { self.stufe.SetLevelUniform(db.clamp(min, max), None) }
    }
}
