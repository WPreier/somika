// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! „Mikrofon anhören“ (M2-3, ab 0.1.8): das gewählte Mikrofon sofort über das gewählte
//! Ausgabegerät wiedergeben, wie „Dieses Gerät als Wiedergabequelle verwenden“ in Windows, aber
//! ohne die Einstellung des Geräts zu ändern (somika schreibt dafür nichts in Windows).
//!
//! Eigener Thread mit eigenem COM (MTA). Aufnahme im gemeinsamen Modus mit dem Mischformat des
//! Mikrofons; die Wiedergabe bekommt dasselbe Format und lässt Windows umwandeln
//! (`AUTOCONVERTPCM`, `SRC_DEFAULT_QUALITY`: andere Abtastrate oder Kanalzahl). Die Daten gehen
//! nur vom Mikrofon zum Ausgabegerät; nichts wird gespeichert. Höchstens 60 ms warten im Puffer
//! der Wiedergabe (`crate::ausgabe::anhoeren_vorrat`), darüber hinaus wird verworfen.
//!
//! Am Ende bekommt das Fenster `WM_ANHOEREN_ENDE` (wParam 0 = beendet, 1 = Fehler; der Text steht
//! in `letzter_fehler`).

use super::audio::{format_aus_zeiger, geraete_aufzaehler};
use super::com::Com;
use super::fehler;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, IAudioCaptureClient, IAudioClient, IAudioRenderClient,
    WAVEFORMATEX,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoTaskMemFree};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::{HSTRING, PCWSTR};

/// Nachricht an das Fenster: Anhören ist zu Ende.
pub const WM_ANHOEREN_ENDE: u32 = WM_APP + 5;

/// Pufferlänge beider Ströme: 100 ms (Einheit 100 ns)
const PUFFER: i64 = 1_000_000;
/// Abfragetakt
const TAKT: Duration = Duration::from_millis(5);
/// Höchstens so viele Pakete je Takt (Schutz gegen eine Endlosschleife)
const PAKETE_MAX: u32 = 64;

static LETZTER_FEHLER: Mutex<String> = Mutex::new(String::new());

pub fn letzter_fehler() -> String {
    LETZTER_FEHLER.lock().map(|t| t.clone()).unwrap_or_default()
}

/// Ein laufendes Anhören. Beim Verwerfen wird es beendet (der Thread endet nach höchstens einem
/// Takt).
pub struct Anhoeren {
    stopp: Arc<AtomicBool>,
    faden: Option<JoinHandle<()>>,
}

impl Anhoeren {
    /// Vom Mikrofon `ein` auf das Ausgabegerät `aus` wiedergeben.
    pub fn starten(ein: String, aus: String, hwnd: HWND) -> Self {
        let stopp = Arc::new(AtomicBool::new(false));
        let s = stopp.clone();
        let fenster = hwnd.0 as isize;
        let faden = std::thread::Builder::new()
            .name("somika-anhoeren".into())
            .spawn(move || {
                let ergebnis = laufen(&ein, &aus, &s);
                if let Err(t) = &ergebnis
                    && let Ok(mut f) = LETZTER_FEHLER.lock()
                {
                    *f = t.clone();
                }
                // Beendet auf Wunsch des Fensters: keine Nachricht nötig
                if !s.load(Ordering::SeqCst) || ergebnis.is_err() {
                    // SICHER: PostMessageW darf von jedem Thread aufgerufen werden.
                    let _ = unsafe {
                        PostMessageW(
                            Some(HWND(fenster as *mut core::ffi::c_void)),
                            WM_ANHOEREN_ENDE,
                            WPARAM(usize::from(ergebnis.is_err())),
                            LPARAM(0),
                        )
                    };
                }
            })
            .ok();
        Self { stopp, faden }
    }
}

impl Drop for Anhoeren {
    fn drop(&mut self) {
        self.stopp.store(true, Ordering::SeqCst);
        if let Some(f) = self.faden.take() {
            let _ = f.join();
        }
    }
}

/// Mischformat, freigegeben in Drop.
struct Mischformat(*mut WAVEFORMATEX);

impl Drop for Mischformat {
    fn drop(&mut self) {
        // SICHER: von GetMixFormat mit CoTaskMemAlloc angelegt, genau einmal freigegeben.
        unsafe { CoTaskMemFree(Some(self.0 as *const core::ffi::c_void)) };
    }
}

fn client(id: &str) -> windows::core::Result<IAudioClient> {
    let id = HSTRING::from(id);
    // SICHER: COM ist gestartet; ID nullterminiert.
    unsafe {
        geraete_aufzaehler()?
            .GetDevice(PCWSTR(id.as_ptr()))?
            .Activate(CLSCTX_ALL, None)
    }
}

fn laufen(ein: &str, aus: &str, stopp: &AtomicBool) -> Result<(), String> {
    let f = |e: windows::core::Error| fehler(&e);
    let _com = Com::starten().map_err(f)?;
    let aufnahme_client = client(ein).map_err(|e| format!("Mikrofon: {}", fehler(&e)))?;
    let wiedergabe_client = client(aus).map_err(|e| format!("Ausgabegerät: {}", fehler(&e)))?;
    // SICHER: alle Zeiger stammen aus den Aufrufen davor; Puffer werden nur im gemeldeten Umfang
    // gelesen und beschrieben (Bilder × Blockgröße des gemeinsamen Formats).
    unsafe {
        let misch = Mischformat(aufnahme_client.GetMixFormat().map_err(f)?);
        let format = format_aus_zeiger(misch.0).map_err(f)?;
        let wf = core::ptr::read_unaligned(misch.0);
        let bild = wf.nBlockAlign as usize;
        if bild == 0 {
            return Err("Format des Mikrofons unbekannt".into());
        }
        aufnahme_client
            .Initialize(AUDCLNT_SHAREMODE_SHARED, 0, PUFFER, 0, misch.0, None)
            .map_err(|e| format!("Mikrofon: {}", fehler(&e)))?;
        wiedergabe_client
            .Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                PUFFER,
                0,
                misch.0,
                None,
            )
            .map_err(|e| format!("Ausgabegerät: {}", fehler(&e)))?;
        let aufnahme: IAudioCaptureClient = aufnahme_client.GetService().map_err(f)?;
        let wiedergabe: IAudioRenderClient = wiedergabe_client.GetService().map_err(f)?;
        let puffer = wiedergabe_client.GetBufferSize().map_err(f)?;
        let vorrat = crate::ausgabe::anhoeren_vorrat(format.abtastrate).min(puffer);
        aufnahme_client.Start().map_err(f)?;
        wiedergabe_client.Start().map_err(f)?;
        let ergebnis = (|| -> windows::core::Result<()> {
            while !stopp.load(Ordering::SeqCst) {
                for _ in 0..PAKETE_MAX {
                    if aufnahme.GetNextPacketSize()? == 0 {
                        break;
                    }
                    let mut daten: *mut u8 = core::ptr::null_mut();
                    let mut bilder = 0u32;
                    let mut merkmale = 0u32;
                    aufnahme.GetBuffer(&mut daten, &mut bilder, &mut merkmale, None, None)?;
                    let frei = vorrat.saturating_sub(wiedergabe_client.GetCurrentPadding()?);
                    let n = bilder.min(frei);
                    if n > 0 {
                        let ziel = wiedergabe.GetBuffer(n)?;
                        let still = merkmale & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
                        if still || daten.is_null() {
                            wiedergabe.ReleaseBuffer(n, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32)?;
                        } else {
                            core::ptr::copy_nonoverlapping(daten, ziel, n as usize * bild);
                            wiedergabe.ReleaseBuffer(n, 0)?;
                        }
                    }
                    aufnahme.ReleaseBuffer(bilder)?;
                }
                std::thread::sleep(TAKT);
            }
            Ok(())
        })();
        let _ = aufnahme_client.Stop();
        let _ = wiedergabe_client.Stop();
        ergebnis.map_err(f)
    }
}
