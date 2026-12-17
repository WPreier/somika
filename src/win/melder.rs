// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Benachrichtigungen von Windows (M1-4, ab 0.0.15) statt Nachlesen im Takt.
//!
//! * `IMMNotificationClient`: Gerät angesteckt, abgezogen, aktiviert, Standardgerät gewechselt,
//!   Eigenschaft geändert (z. B. Format).
//! * `IAudioEndpointVolumeCallback`: Lautstärke, Stumm, Kanäle des gewählten Geräts.
//!
//! Windows ruft beide auf eigenen Threads auf. Die Rückrufe tun nichts weiter, als dem Fenster
//! eine Nachricht zu schicken (`PostMessageW` ist dafür gedacht); gelesen wird im Fenster-Thread.
//! Gleichartige Meldungen werden zusammengefasst, bis das Fenster die vorige abgeholt hat.

use core::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, PROPERTYKEY, WPARAM};
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
};
use windows::Win32::Media::Audio::{
    AUDIO_VOLUME_NOTIFICATION_DATA, DEVICE_STATE, EDataFlow, ERole, IMMDeviceEnumerator,
    IMMNotificationClient, IMMNotificationClient_Impl,
};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::{PCWSTR, Result, implement};

/// Nachricht an das Fenster: Geräteliste oder Standardgerät hat sich geändert.
pub const WM_GERAETE: u32 = WM_APP + 2;
/// Nachricht an das Fenster: Lautstärke, Stumm oder Balance haben sich geändert.
pub const WM_PEGEL: u32 = WM_APP + 3;

static GERAETE_AUSSTEHEND: AtomicBool = AtomicBool::new(false);
static PEGEL_AUSSTEHEND: AtomicBool = AtomicBool::new(false);

/// Das Fenster ruft das auf, bevor es eine Meldung bearbeitet (dann darf die nächste kommen).
pub fn abgeholt(msg: u32) {
    match msg {
        WM_GERAETE => GERAETE_AUSSTEHEND.store(false, Ordering::SeqCst),
        WM_PEGEL => PEGEL_AUSSTEHEND.store(false, Ordering::SeqCst),
        _ => {}
    }
}

fn melden(hwnd: isize, msg: u32, ausstehend: &AtomicBool) {
    if !ausstehend.swap(true, Ordering::SeqCst) {
        // SICHER: PostMessageW darf von jedem Thread aufgerufen werden; ist das Fenster schon
        // zerstört, schlägt der Aufruf nur fehl.
        let ok = unsafe {
            PostMessageW(
                Some(HWND(hwnd as *mut core::ffi::c_void)),
                msg,
                WPARAM(0),
                LPARAM(0),
            )
        };
        if ok.is_err() {
            ausstehend.store(false, Ordering::SeqCst);
        }
    }
}

#[implement(IMMNotificationClient)]
struct GeraeteMelder {
    hwnd: isize,
}

impl GeraeteMelder {
    fn melden(&self) {
        melden(self.hwnd, WM_GERAETE, &GERAETE_AUSSTEHEND);
    }
}

impl IMMNotificationClient_Impl for GeraeteMelder_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        self.melden();
        Ok(())
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        self.melden();
        Ok(())
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        self.melden();
        Ok(())
    }
    fn OnDefaultDeviceChanged(&self, _: EDataFlow, _: ERole, _: &PCWSTR) -> Result<()> {
        self.melden();
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        self.melden();
        Ok(())
    }
}

#[implement(IAudioEndpointVolumeCallback)]
struct PegelMelder {
    hwnd: isize,
}

impl IAudioEndpointVolumeCallback_Impl for PegelMelder_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        melden(self.hwnd, WM_PEGEL, &PEGEL_AUSSTEHEND);
        Ok(())
    }
}

/// Angemeldete Geräte-Benachrichtigung; beim Fallenlassen wird sie abgemeldet.
pub struct GeraeteAnmeldung {
    aufz: IMMDeviceEnumerator,
    melder: IMMNotificationClient,
}

impl GeraeteAnmeldung {
    pub fn neu(aufz: IMMDeviceEnumerator, hwnd: HWND) -> Result<Self> {
        let melder: IMMNotificationClient = GeraeteMelder {
            hwnd: hwnd.0 as isize,
        }
        .into();
        // SICHER: gültige Schnittstellen; der Melder lebt, bis er in Drop abgemeldet ist.
        unsafe { aufz.RegisterEndpointNotificationCallback(&melder)? };
        Ok(Self { aufz, melder })
    }
}

impl Drop for GeraeteAnmeldung {
    fn drop(&mut self) {
        // SICHER: derselbe Melder, der angemeldet wurde.
        let _ = unsafe {
            self.aufz
                .UnregisterEndpointNotificationCallback(&self.melder)
        };
    }
}

/// Angemeldete Lautstärke-Benachrichtigung eines Geräts; beim Fallenlassen abgemeldet.
pub struct PegelAnmeldung {
    lautstaerke: IAudioEndpointVolume,
    melder: IAudioEndpointVolumeCallback,
}

impl PegelAnmeldung {
    pub fn neu(lautstaerke: IAudioEndpointVolume, hwnd: HWND) -> Result<Self> {
        let melder: IAudioEndpointVolumeCallback = PegelMelder {
            hwnd: hwnd.0 as isize,
        }
        .into();
        // SICHER: gültige Schnittstellen; der Melder lebt, bis er in Drop abgemeldet ist.
        unsafe { lautstaerke.RegisterControlChangeNotify(&melder)? };
        Ok(Self {
            lautstaerke,
            melder,
        })
    }
}

impl Drop for PegelAnmeldung {
    fn drop(&mut self) {
        // SICHER: derselbe Melder, der angemeldet wurde.
        let _ = unsafe { self.lautstaerke.UnregisterControlChangeNotify(&self.melder) };
    }
}
