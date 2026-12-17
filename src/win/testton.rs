// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Testton auf dem gewählten Ausgabegerät (M1-3, ab 0.0.17), wie der Knopf „Testen“ in den
//! Windows-Einstellungen. Eigener Thread mit eigenem COM (MTA); gemeinsamer Modus mit dem
//! Mischformat des Geräts, daher keine Formatumwandlung nötig. Am Ende bekommt das Fenster
//! `WM_TESTTON_ENDE` (wParam 0 = gut, 1 = Fehler; der Text steht in `letzter_fehler`).

use super::audio::{format_aus_zeiger, geraete_aufzaehler};
use super::com::Com;
use super::fehler;
use crate::ausgabe::{self, Abtastart};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Media::Audio::{
    AUDCLNT_SHAREMODE_SHARED, IAudioClient, IAudioRenderClient, WAVEFORMATEX,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoTaskMemFree};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::{HSTRING, PCWSTR};

/// Nachricht an das Fenster: Testton ist zu Ende.
pub const WM_TESTTON_ENDE: u32 = WM_APP + 4;

static LETZTER_FEHLER: Mutex<String> = Mutex::new(String::new());

pub fn letzter_fehler() -> String {
    LETZTER_FEHLER.lock().map(|t| t.clone()).unwrap_or_default()
}

/// Testton im Hintergrund starten.
pub fn starten(geraet_id: String, hwnd: HWND) {
    let fenster = hwnd.0 as isize;
    let _ = std::thread::Builder::new()
        .name("somika-testton".into())
        .spawn(move || {
            let ergebnis = abspielen(&geraet_id);
            if let Err(t) = &ergebnis
                && let Ok(mut f) = LETZTER_FEHLER.lock()
            {
                *f = t.clone();
            }
            // SICHER: PostMessageW darf von jedem Thread aufgerufen werden.
            let _ = unsafe {
                PostMessageW(
                    Some(HWND(fenster as *mut core::ffi::c_void)),
                    WM_TESTTON_ENDE,
                    WPARAM(usize::from(ergebnis.is_err())),
                    LPARAM(0),
                )
            };
        });
}

/// Mischformat, freigegeben in Drop.
struct Mischformat(*mut WAVEFORMATEX);

impl Drop for Mischformat {
    fn drop(&mut self) {
        // SICHER: von GetMixFormat mit CoTaskMemAlloc angelegt, genau einmal freigegeben.
        unsafe { CoTaskMemFree(Some(self.0 as *const core::ffi::c_void)) };
    }
}

fn abspielen(geraet_id: &str) -> Result<(), String> {
    let f = |e: windows::core::Error| fehler(&e);
    let _com = Com::starten().map_err(f)?;
    let id = HSTRING::from(geraet_id);
    // SICHER: COM ist gestartet; ID nullterminiert; alle Zeiger stammen aus den Aufrufen davor.
    unsafe {
        let geraet = geraete_aufzaehler()
            .map_err(f)?
            .GetDevice(PCWSTR(id.as_ptr()))
            .map_err(f)?;
        let client: IAudioClient = geraet.Activate(CLSCTX_ALL, None).map_err(f)?;
        let misch = Mischformat(client.GetMixFormat().map_err(f)?);
        let format = format_aus_zeiger(misch.0).map_err(f)?;
        let art = Abtastart::aus(format.bits, format.gleitkomma).ok_or_else(|| {
            format!(
                "Format des Geräts wird für den Testton nicht unterstützt ({} Bit)",
                format.bits
            )
        })?;
        // Puffer 200 ms (Einheit 100 ns)
        client
            .Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 2_000_000, 0, misch.0, None)
            .map_err(f)?;
        let render: IAudioRenderClient = client.GetService().map_err(f)?;
        let puffer = client.GetBufferSize().map_err(f)?;
        let kanaele = format.kanaele.max(1) as usize;
        let werte = ausgabe::testton(format.abtastrate, format.kanaele);
        let daten = ausgabe::in_bytes(&werte, art);
        let bild = kanaele * art.bytes();
        let bilder = (daten.len() / bild) as u32;
        let mut pos = 0u32;
        let mut gestartet = false;
        let frist = Instant::now() + Duration::from_secs(5);
        while pos < bilder && Instant::now() < frist {
            let frei = puffer.saturating_sub(client.GetCurrentPadding().map_err(f)?);
            let n = frei.min(bilder - pos);
            if n > 0 {
                let ziel = render.GetBuffer(n).map_err(f)?;
                let von = pos as usize * bild;
                core::ptr::copy_nonoverlapping(daten[von..].as_ptr(), ziel, n as usize * bild);
                render.ReleaseBuffer(n, 0).map_err(f)?;
                pos += n;
            }
            if !gestartet {
                client.Start().map_err(f)?;
                gestartet = true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        // ausklingen lassen, bis der Puffer leer ist
        while client.GetCurrentPadding().map_err(f)? > 0 && Instant::now() < frist {
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = client.Stop();
    }
    Ok(())
}
