// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Pegel des gewählten Eingabegeräts (M2, ab 0.1.2), wie die Anzeige in den Windows-Einstellungen.
//!
//! Windows misst den Pegel eines Aufnahmegeräts (`IAudioMeterInformation`) nur, solange ein
//! Programm aufnimmt. somika öffnet dafür einen eigenen Aufnahme-Strom im gemeinsamen Modus, nur
//! solange das Fenster sichtbar ist (nicht minimiert). Die Daten werden **sofort verworfen**:
//! Puffer holen und gleich wieder freigeben, nichts wird gelesen, gespeichert oder gesendet
//! (cra/06). Windows zeigt währenddessen das Mikrofon-Symbol in der Taskleiste mit „somika“.

use super::audio::geraete_aufzaehler;
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{AUDCLNT_SHAREMODE_SHARED, IAudioCaptureClient, IAudioClient};
use windows::Win32::System::Com::{CLSCTX_ALL, CoTaskMemFree};
use windows::core::{HSTRING, PCWSTR, Result};

/// Höchstens so viele Pakete je Abruf verwerfen (Schutz gegen eine Endlosschleife).
const PAKETE_MAX: u32 = 200;

pub struct Pegelmesser {
    client: IAudioClient,
    aufnahme: IAudioCaptureClient,
    messer: IAudioMeterInformation,
}

impl Pegelmesser {
    /// Aufnahme-Strom auf dem Gerät `id` öffnen und starten.
    pub fn starten(id: &str) -> Result<Self> {
        let id = HSTRING::from(id);
        // SICHER: COM ist gestartet; ID nullterminiert; das Mischformat wird nach Initialize
        // genau einmal freigegeben.
        unsafe {
            let geraet = geraete_aufzaehler()?.GetDevice(PCWSTR(id.as_ptr()))?;
            let messer: IAudioMeterInformation = geraet.Activate(CLSCTX_ALL, None)?;
            let client: IAudioClient = geraet.Activate(CLSCTX_ALL, None)?;
            let misch = client.GetMixFormat()?;
            // Puffer 1 s (Einheit 100 ns); abgeholt wird alle 50 ms
            let r = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 10_000_000, 0, misch, None);
            CoTaskMemFree(Some(misch as *const core::ffi::c_void));
            r?;
            let aufnahme: IAudioCaptureClient = client.GetService()?;
            client.Start()?;
            Ok(Self {
                client,
                aufnahme,
                messer,
            })
        }
    }

    /// Aufgelaufene Daten verwerfen und den Spitzenwert seit dem letzten Abruf liefern (0 bis 1).
    pub fn spitze(&self) -> Result<f32> {
        // SICHER: Zeiger auf lokale Werte; jeder geholte Puffer wird sofort und ungelesen
        // freigegeben.
        unsafe {
            for _ in 0..PAKETE_MAX {
                if self.aufnahme.GetNextPacketSize()? == 0 {
                    break;
                }
                let mut daten: *mut u8 = core::ptr::null_mut();
                let mut bilder = 0u32;
                let mut merkmale = 0u32;
                self.aufnahme
                    .GetBuffer(&mut daten, &mut bilder, &mut merkmale, None, None)?;
                self.aufnahme.ReleaseBuffer(bilder)?;
            }
            self.messer.GetPeakValue()
        }
    }
}

impl Drop for Pegelmesser {
    fn drop(&mut self) {
        // SICHER: Aufruf ohne Zeiger; der Strom wird danach mit dem Objekt freigegeben.
        let _ = unsafe { self.client.Stop() };
    }
}
