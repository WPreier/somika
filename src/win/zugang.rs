// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Bedienungshilfen für Bildschirmleser wie die Sprachausgabe von Windows (ab 0.4.4, M5-3).
//!
//! Die Steuerelemente von Windows sind von sich aus zugänglich; ihren Namen nimmt der
//! Bildschirmleser aus ihrem Text oder aus der Beschriftung davor. Wo das nicht reicht (Schieberegler
//! im Mixer, Kamera-Schalter und -Auswahl ohne eigene Beschriftung, zweimal „Stumm“), setzt somika
//! den Namen mit der *dynamischen Annotation* von Windows (`IAccPropServices`, oleacc). Die
//! Hinweiszeile ist eine *Live-Region*: Ändert sich ihr Text, liest der Bildschirmleser ihn vor,
//! ohne dass der Fokus wandert.
//!
//! Der Dienst wird beim ersten Gebrauch im Fenster-Thread (COM-STA) geholt. Gibt es ihn nicht,
//! tun die Funktionen nichts: somika bleibt bedienbar, nur ohne die zusätzlichen Namen.

use core::cell::OnceCell;
use core::mem::ManuallyDrop;

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{
    CLSID_AccPropServices, IAccPropServices, LiveSetting_Property_GUID, NotifyWinEvent,
    PROPID_ACC_NAME, Polite,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, EVENT_OBJECT_LIVEREGIONCHANGED, OBJID_CLIENT,
};
use windows::core::HSTRING;

thread_local! {
    // Nie freigegeben: lebt bis zum Ende des Fenster-Threads; ein Release nach dem Ende von COM
    // (Thread-Ende) wäre falsch.
    static DIENST: OnceCell<Option<ManuallyDrop<IAccPropServices>>> = const { OnceCell::new() };
}

fn mit_dienst(f: impl FnOnce(&IAccPropServices)) {
    DIENST.with(|d| {
        let d = d.get_or_init(|| {
            // SICHER: COM ist im Fenster-Thread gestartet (STA); oleacc ist Teil von Windows und
            // wird über die Registrierung mit vollem Pfad geladen.
            unsafe { CoCreateInstance(&CLSID_AccPropServices, None, CLSCTX_INPROC_SERVER) }
                .ok()
                .map(ManuallyDrop::new)
        });
        if let Some(d) = d {
            f(d);
        }
    });
}

/// Namen setzen, den ein Bildschirmleser für das Steuerelement vorliest.
pub fn name(h: HWND, text: &str) {
    if h.is_invalid() {
        return;
    }
    mit_dienst(|d| {
        // SICHER: eigenes Steuerelement; Text als HSTRING, den oleacc kopiert.
        let _ = unsafe {
            d.SetHwndPropStr(
                h,
                OBJID_CLIENT.0 as u32,
                CHILDID_SELF,
                PROPID_ACC_NAME,
                &HSTRING::from(text),
            )
        };
    });
}

/// Steuerelement als Live-Region kennzeichnen (höflich: wartet, bis der Bildschirmleser fertig
/// gesprochen hat).
pub fn live_region(h: HWND) {
    mit_dienst(|d| {
        let v = VARIANT::from(Polite.0);
        // SICHER: eigenes Steuerelement; der VARIANT ist eine Zahl und wird kopiert.
        let _ = unsafe {
            d.SetHwndProp(
                h,
                OBJID_CLIENT.0 as u32,
                CHILDID_SELF,
                LiveSetting_Property_GUID,
                &v,
            )
        };
    });
}

/// Der Text einer Live-Region hat sich geändert: Bildschirmleser liest ihn vor.
pub fn live_geaendert(h: HWND) {
    // SICHER: Ereignis zu einem eigenen Fenster, keine Zeiger.
    unsafe {
        NotifyWinEvent(
            EVENT_OBJECT_LIVEREGIONCHANGED,
            h,
            OBJID_CLIENT.0,
            CHILDID_SELF as i32,
        )
    };
}
