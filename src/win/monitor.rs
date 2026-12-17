// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Monitore auflisten (für das Merken der Fensterlage, ab 0.0.14).

use crate::einstellungen::Monitor;
use crate::layout::Rechteck;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    DISPLAY_DEVICEW, EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MONITORINFOEXW, MonitorFromRect,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    EDD_GET_DEVICE_INTERFACE_NAME, MONITORINFOF_PRIMARY,
};
use windows::core::{BOOL, PCWSTR};

fn text(w: &[u16]) -> String {
    let n = w.iter().position(|&c| c == 0).unwrap_or(w.len());
    String::from_utf16_lossy(&w[..n])
}

pub fn rechteck(r: &RECT) -> Rechteck {
    Rechteck::neu(r.left, r.top, r.right - r.left, r.bottom - r.top)
}

/// Angaben zu einem Monitor lesen.
pub fn beschreiben(h: HMONITOR) -> Option<Monitor> {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = core::mem::size_of::<MONITORINFOEXW>() as u32;
    // SICHER: Zeiger auf lokale Struktur mit gesetzter Größe (MONITORINFOEXW beginnt mit MONITORINFO).
    if !unsafe { GetMonitorInfoW(h, &mut info as *mut _ as *mut MONITORINFO) }.as_bool() {
        return None;
    }
    let anzeige = text(&info.szDevice);
    // Geräteschnittstelle des ersten Monitors an dieser Anzeige (enthält Hersteller und Modell)
    let mut dd = DISPLAY_DEVICEW {
        cb: core::mem::size_of::<DISPLAY_DEVICEW>() as u32,
        ..Default::default()
    };
    // SICHER: nullterminierter Name aus GetMonitorInfoW, Zeiger auf lokale Struktur.
    let kennung = if unsafe {
        EnumDisplayDevicesW(
            PCWSTR(info.szDevice.as_ptr()),
            0,
            &mut dd,
            EDD_GET_DEVICE_INTERFACE_NAME,
        )
    }
    .as_bool()
    {
        text(&dd.DeviceID)
    } else {
        String::new()
    };
    let (mut dx, mut dy) = (96u32, 96u32);
    // SICHER: Zeiger auf lokale Variablen.
    let _ = unsafe { GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) };
    Some(Monitor {
        kennung,
        anzeige,
        arbeit: rechteck(&info.monitorInfo.rcWork),
        dpi: dx.max(48),
        primaer: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
    })
}

unsafe extern "system" fn sammeln(h: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
    // SICHER: l ist der Zeiger auf den Vec aus `alle`, der während des Aufrufs lebt.
    let liste = unsafe { &mut *(l.0 as *mut Vec<HMONITOR>) };
    liste.push(h);
    BOOL(1)
}

/// Alle angeschlossenen Monitore.
pub fn alle() -> Vec<Monitor> {
    let mut griffe: Vec<HMONITOR> = Vec::new();
    // SICHER: Rückruf schreibt nur in den lokalen Vec, dessen Zeiger übergeben wird.
    let _ = unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(sammeln),
            LPARAM(&mut griffe as *mut _ as isize),
        )
    };
    griffe.into_iter().filter_map(beschreiben).collect()
}

/// Monitor, auf dem das Rechteck (Bildschirm-Pixel) überwiegend liegt.
pub fn zu_rechteck(r: &RECT) -> Option<Monitor> {
    // SICHER: Zeiger auf lokale Struktur.
    beschreiben(unsafe { MonitorFromRect(r, MONITOR_DEFAULTTONEAREST) })
}
