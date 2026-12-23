// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Großes Kamerafenster (ab 0.4.2, M5): dasselbe Bild wie die Vorschau im Hauptfenster, nur
//! größer, in einem eigenen Fenster mit eigenem Eintrag in der Taskleiste.
//!
//! * Die Kamera ist nur **einmal** offen: Das Fenster malt das neueste Bild der `Vorschau` des
//!   Hauptfensters (`bild_malen`). Es öffnet selbst nichts.
//! * Die Vorschau läuft, solange **eines** der beiden Fenster sichtbar und nicht minimiert ist
//!   (R-04, F-14, F-15). Ist dieses Fenster offen und größer als 1280 × 720, holt die Vorschau
//!   bis 1920 × 1080 (`vorschau::HOECHSTENS_GROSS`); entschieden wird erst nach dem Ziehen.
//! * Bedienung: F11 oder Doppelklick Vollbild, Esc beendet Vollbild bzw. schließt; Rechtsklick:
//!   Spiegeln, Immer im Vordergrund, Drittel-Raster, Vollbild, Schließen.
//! * Lage, Größe, Monitor und die drei Schalter stehen in `somika.ini`, Abschnitt
//!   `[kamerafenster]` (`einstellungen::Kamerafenster`); Vollbild wird nicht gemerkt.
//!
//! Der Zustand dieses Fensters liegt in einer eigenen `Box` (`GWLP_USERDATA`) aus `Cell`s, damit
//! seine Nachrichten nie mit dem ausgeliehenen Zustand des Hauptfensters zusammenstoßen. Mit dem
//! Hauptfenster spricht es über `WM_GROSS` (gepostet), nur beim Malen leiht es kurz lesend aus.

use super::*;
use crate::einstellungen::Kamerafenster;
use windows::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromWindow, PAINTSTRUCT,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_F11};
use windows::Win32::UI::WindowsAndMessaging::{
    CS_DBLCLKS, DestroyWindow, GWL_STYLE, GetWindowPlacement, HWND_NOTOPMOST, HWND_TOP,
    HWND_TOPMOST, IsWindow, SIZE_MAXIMIZED, SW_RESTORE, SWP_FRAMECHANGED, SWP_NOMOVE,
    SWP_NOOWNERZORDER, SWP_NOSIZE, SetForegroundWindow, SetWindowPlacement, WINDOWPLACEMENT,
    WM_ENTERSIZEMOVE, WM_EXITSIZEMOVE, WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_NCDESTROY, WM_PAINT,
};

const KLASSE: PCWSTR = w!("somika.kamerafenster");
/// Standardgröße beim ersten Öffnen (DIP): 16:9-Bild mit Titelleiste.
const STANDARD: (i32, i32) = (960, 580);

const MENUE_SPIEGELN: usize = 1;
const MENUE_OBEN: usize = 2;
const MENUE_RASTER: usize = 3;
const MENUE_VOLLBILD: usize = 4;
const MENUE_SCHLIESSEN: usize = 5;

/// Zustand des großen Fensters (nur im Fenster-Thread).
struct Fenster {
    haupt: HWND,
    minimiert: Cell<bool>,
    /// Größe wird gerade gezogen (die Formatwahl wartet bis zum Ende)
    ziehen: Cell<bool>,
    /// Bildfläche (Pixel) für die Formatwahl, gesetzt außerhalb des Ziehens
    flaeche: Cell<(i32, i32)>,
    /// Lage im Normalzustand (Bildschirm-Pixel)
    normal: Cell<RECT>,
    maximiert: Cell<bool>,
    /// Vollbild: Platzierung und Stil davor
    vollbild: Cell<Option<(WINDOWPLACEMENT, isize)>>,
    spiegeln: Cell<bool>,
    oben: Cell<bool>,
    raster: Cell<bool>,
    /// Hauptfenster schließt: beim Zerstören nichts mehr melden
    still: Cell<bool>,
}

impl Fenster {
    fn einstellungen(&self) -> Kamerafenster {
        let n = self.normal.get();
        Kamerafenster {
            lage: monitor::zu_rechteck(&n)
                .map(|m| Fensterlage::merken(monitor::rechteck(&n), self.maximiert.get(), &m)),
            spiegeln: self.spiegeln.get(),
            oben: self.oben.get(),
            raster: self.raster.get(),
        }
    }
}

fn fenster(hwnd: HWND) -> Option<&'static Fenster> {
    // SICHER: GWLP_USERDATA enthält 0 oder den Zeiger aus `Box::into_raw` in `oeffnen`; er wird
    // erst bei WM_NCDESTROY freigegeben (danach kommt keine Nachricht mehr).
    let p = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const Fenster;
    // SICHER: siehe oben.
    unsafe { p.as_ref() }
}

/// Fensterklasse anmelden (einmal beim Start).
pub(super) fn registrieren(instanz: HINSTANCE) -> windows::core::Result<()> {
    let klasse = WNDCLASSEXW {
        cbSize: core::mem::size_of::<WNDCLASSEXW>() as u32,
        style: CS_DBLCLKS,
        lpfnWndProc: Some(fensterfunktion),
        hInstance: instanz,
        // SICHER: Systemcursor.
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW) }?,
        // SICHER: Systempinsel, gehört Windows.
        hbrBackground: HBRUSH(unsafe { GetStockObject(BLACK_BRUSH) }.0),
        lpszClassName: KLASSE,
        ..Default::default()
    };
    // SICHER: Zeiger auf lokale, vollständig gefüllte Struktur.
    if unsafe { RegisterClassExW(&klasse) } == 0 {
        return Err(windows::core::Error::from_thread());
    }
    Ok(())
}

/// Großes Fenster öffnen oder, wenn es schon offen ist, nach vorne holen. Aufruf ohne
/// ausgeliehenen Zustand (das Anlegen schickt Nachrichten).
pub(super) fn oeffnen(haupt: HWND) {
    let Some((offen, einst, dunkel)) = zustand(haupt).and_then(|z| {
        let z = z.try_borrow().ok()?;
        Some((z.gross, z.kamerafenster.clone(), z.modus == Modus::Dunkel))
    }) else {
        return;
    };
    if let Some(g) = offen {
        // SICHER: eigenes Fenster.
        unsafe {
            if IsIconic(g).as_bool() {
                let _ = ShowWindow(g, SW_RESTORE);
            }
            let _ = SetForegroundWindow(g);
        }
        return;
    }
    let standard = |dpi: u32| (layout::px(STANDARD.0, dpi), layout::px(STANDARD.1, dpi));
    let platz = einstellungen::platzieren_mit(
        einst.lage.as_ref(),
        &monitor::alle(),
        standard,
        layout::MIN_KAMERAFENSTER,
    );
    let (x, y, b, h) = match platz {
        Some(p) => (p.rechteck.x, p.rechteck.y, p.rechteck.b, p.rechteck.h),
        None => (CW_USEDEFAULT, CW_USEDEFAULT, STANDARD.0, STANDARD.1),
    };
    let maximiert = platz.is_some_and(|p| p.maximiert);
    let f = Box::new(Fenster {
        haupt,
        minimiert: Cell::new(false),
        ziehen: Cell::new(false),
        flaeche: Cell::new((b, h)),
        normal: Cell::new(RECT {
            left: x,
            top: y,
            right: x + b,
            bottom: y + h,
        }),
        maximiert: Cell::new(maximiert),
        vollbild: Cell::new(None),
        spiegeln: Cell::new(einst.spiegeln),
        oben: Cell::new(einst.oben),
        raster: Cell::new(einst.raster),
        still: Cell::new(false),
    });
    let ex = if einst.oben {
        WS_EX_TOPMOST
    } else {
        WINDOW_EX_STYLE(0)
    };
    // SICHER: Modul der eigenen exe; registrierte Klasse; kein Eigentümer (eigener Eintrag in der
    // Taskleiste, bleibt sichtbar, wenn das Hauptfenster minimiert ist).
    let g = unsafe {
        let Ok(instanz) = GetModuleHandleW(None) else {
            return;
        };
        CreateWindowExW(
            ex,
            KLASSE,
            &HSTRING::from(crate::sprache::t("somika – Kamera", "somika – Camera")),
            WS_OVERLAPPEDWINDOW,
            x,
            y,
            b,
            h,
            None,
            None,
            Some(instanz.into()),
            None,
        )
    };
    let Ok(g) = g else {
        return;
    };
    let zeiger = Box::into_raw(f);
    // SICHER: eigenes Fenster; der Zeiger bleibt gültig bis WM_NCDESTROY.
    unsafe {
        SetWindowLongPtrW(g, GWLP_USERDATA, zeiger as isize);
    }
    farben(g, dunkel);
    if let Some(Ok(mut z)) = zustand(haupt).map(|z| z.try_borrow_mut()) {
        z.gross = Some(g);
    }
    // SICHER: eigenes Fenster.
    unsafe {
        let _ = ShowWindow(g, SW_SHOWNORMAL);
        if maximiert {
            let _ = ShowWindow(g, SW_SHOWMAXIMIZED);
        }
    }
    flaeche_merken(g);
    melden(haupt);
}

/// Titelleiste hell oder dunkel wie das Hauptfenster.
pub(super) fn farben(g: HWND, dunkel: bool) {
    let an = windows::core::BOOL::from(dunkel);
    // SICHER: eigenes Fenster; Zeiger auf lokalen Wert mit passender Größe.
    let _ = unsafe {
        DwmSetWindowAttribute(
            g,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &an as *const _ as *const core::ffi::c_void,
            core::mem::size_of::<windows::core::BOOL>() as u32,
        )
    };
}

/// (sichtbar, braucht großes Format) für die Vorschau des Hauptfensters.
pub(super) fn stand(g: HWND) -> (bool, bool) {
    // SICHER: Abfrage ohne Zeiger.
    if !unsafe { IsWindow(Some(g)) }.as_bool() {
        return (false, false);
    }
    fenster(g).map_or((false, false), |f| {
        let (b, h) = f.flaeche.get();
        (!f.minimiert.get(), vorschau::gross_noetig(b, h))
    })
}

/// Gemerkte Einstellungen des offenen Fensters (beim Schließen des Hauptfensters).
pub(super) fn einstellungen(g: HWND) -> Option<Kamerafenster> {
    fenster(g).map(Fenster::einstellungen)
}

/// Fenster schließen, ohne dem (schon schließenden) Hauptfenster etwas zu melden.
pub(super) fn still_schliessen(g: HWND) {
    if let Some(f) = fenster(g) {
        f.still.set(true);
    }
    // SICHER: eigenes Fenster.
    let _ = unsafe { DestroyWindow(g) };
}

pub(super) fn neu_malen(g: HWND) {
    // SICHER: eigenes Fenster.
    let _ = unsafe { InvalidateRect(Some(g), None, false) };
}

pub(super) fn titel(g: HWND, kamera: Option<&str>) {
    let t = match kamera {
        Some(n) => format!("somika – {n}"),
        None => crate::sprache::t("somika – Kamera", "somika – Camera").to_string(),
    };
    text_setzen(g, &t);
}

/// Dem Hauptfenster melden: Sichtbarkeit oder Größe hat sich geändert (Vorschau nachführen).
fn melden(haupt: HWND) {
    // SICHER: Nachricht mit Zahlen an das Hauptfenster.
    let _ = unsafe { PostMessageW(Some(haupt), WM_GROSS, WPARAM(0), LPARAM(0)) };
}

/// Bildfläche für die Formatwahl übernehmen (nicht während des Ziehens).
fn flaeche_merken(g: HWND) {
    if let Some(f) = fenster(g) {
        let mut r = RECT::default();
        // SICHER: eigenes Fenster, Zeiger auf lokale Struktur.
        let _ = unsafe { GetClientRect(g, &mut r) };
        f.flaeche.set((r.right - r.left, r.bottom - r.top));
    }
}

fn normal_merken(g: HWND, f: &Fenster) {
    // SICHER: eigenes Fenster; Abfragen ohne bzw. mit lokalem Zeiger.
    unsafe {
        if f.vollbild.get().is_some() || IsIconic(g).as_bool() || IsZoomed(g).as_bool() {
            return;
        }
        let mut r = RECT::default();
        if GetWindowRect(g, &mut r).is_ok() {
            f.normal.set(r);
        }
    }
}

/// Vollbild auf dem Monitor des Fensters ein- oder ausschalten (Verfahren nach R. Chen: Rahmen
/// weg, Fenster auf die ganze Monitorfläche; zurück mit der gemerkten Platzierung).
fn vollbild_umschalten(g: HWND, f: &Fenster) {
    // SICHER: eigenes Fenster; Zeiger auf lokale Strukturen mit gesetzter Größe.
    unsafe {
        if let Some((wp, stil)) = f.vollbild.take() {
            SetWindowLongPtrW(g, GWL_STYLE, stil);
            let _ = SetWindowPlacement(g, &wp);
            let _ = SetWindowPos(
                g,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
            );
        } else {
            let mut wp = WINDOWPLACEMENT {
                length: core::mem::size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            let mut mi = MONITORINFO {
                cbSize: core::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let mon = MonitorFromWindow(g, MONITOR_DEFAULTTONEAREST);
            if GetWindowPlacement(g, &mut wp).is_err() || !GetMonitorInfoW(mon, &mut mi).as_bool() {
                return;
            }
            let stil = GetWindowLongPtrW(g, GWL_STYLE);
            f.vollbild.set(Some((wp, stil)));
            SetWindowLongPtrW(g, GWL_STYLE, stil & !(WS_OVERLAPPEDWINDOW.0 as isize));
            let r = mi.rcMonitor;
            let _ = SetWindowPos(
                g,
                Some(HWND_TOP),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
            );
        }
    }
    flaeche_merken(g);
    melden(f.haupt);
}

fn oben_setzen(g: HWND, an: bool) {
    let nach = if an { HWND_TOPMOST } else { HWND_NOTOPMOST };
    // SICHER: eigenes Fenster.
    let _ = unsafe {
        SetWindowPos(
            g,
            Some(nach),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    };
}

/// Rechtsklick-Menü (Maus: an der Maus; Tastatur, `lparam` = -1: Mitte des Fensters).
fn menue(g: HWND, f: &Fenster, lparam: LPARAM) {
    let haken = |an: bool| if an { MF_CHECKED } else { MF_UNCHECKED };
    // SICHER: Menü wird unten wieder zerstört; Texte sind feste Zeichenketten.
    let wahl = unsafe {
        let Ok(m) = CreatePopupMenu() else {
            return;
        };
        let _ = AppendMenuW(
            m,
            MF_STRING | haken(f.spiegeln.get()),
            MENUE_SPIEGELN,
            &HSTRING::from(tx("&Spiegeln", "&Mirror")),
        );
        let _ = AppendMenuW(
            m,
            MF_STRING | haken(f.oben.get()),
            MENUE_OBEN,
            &HSTRING::from(tx("&Immer im Vordergrund", "Always on &top")),
        );
        let _ = AppendMenuW(
            m,
            MF_STRING | haken(f.raster.get()),
            MENUE_RASTER,
            &HSTRING::from(tx("&Drittel-Raster", "Rule of thirds &grid")),
        );
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(
            m,
            MF_STRING | haken(f.vollbild.get().is_some()),
            MENUE_VOLLBILD,
            &HSTRING::from(tx("&Vollbild\tF11", "&Full screen\tF11")),
        );
        let _ = AppendMenuW(
            m,
            MF_STRING,
            MENUE_SCHLIESSEN,
            &HSTRING::from(tx("S&chließen\tEsc", "&Close\tEsc")),
        );
        let (mut x, mut y) = (
            (lparam.0 & 0xFFFF) as i16 as i32,
            ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
        );
        if lparam.0 == -1 {
            let mut r = RECT::default();
            let _ = GetWindowRect(g, &mut r);
            (x, y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
        }
        let w = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, x, y, None, g, None);
        let _ = DestroyMenu(m);
        w.0 as usize
    };
    match wahl {
        MENUE_SPIEGELN => {
            f.spiegeln.set(!f.spiegeln.get());
            neu_malen(g);
        }
        MENUE_OBEN => {
            f.oben.set(!f.oben.get());
            oben_setzen(g, f.oben.get());
        }
        MENUE_RASTER => {
            f.raster.set(!f.raster.get());
            neu_malen(g);
        }
        MENUE_VOLLBILD => vollbild_umschalten(g, f),
        MENUE_SCHLIESSEN => {
            // SICHER: eigenes Fenster.
            let _ = unsafe { DestroyWindow(g) };
        }
        _ => {}
    }
}

unsafe extern "system" fn fensterfunktion(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let Some(f) = fenster(hwnd) else {
        // SICHER: Standardbehandlung von Windows (vor dem Setzen des Zustands).
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    };
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            // SICHER: eigenes Fenster; BeginPaint/EndPaint paarweise.
            let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
            // Ist der Zustand des Hauptfensters gerade ausgeliehen, bleibt das alte Bild stehen;
            // das nächste Bild malt neu.
            if let Some(Ok(z)) = zustand(f.haupt).map(|z| z.try_borrow()) {
                let mut r = RECT::default();
                // SICHER: eigenes Fenster, Zeiger auf lokale Struktur.
                let _ = unsafe { GetClientRect(hwnd, &mut r) };
                bild_malen(
                    hdc,
                    r,
                    z.kamera.vorschau.as_ref(),
                    z.kamera.leer_text(),
                    z.schrift,
                    f.spiegeln.get(),
                    f.raster.get(),
                );
            }
            // SICHER: siehe oben.
            let _ = unsafe { EndPaint(hwnd, &ps) };
            return LRESULT(0);
        }
        // Alles malt WM_PAINT (schwarze Ränder eingeschlossen): kein Flackern
        WM_ERASEBKGND => return LRESULT(1),
        WM_SIZE => {
            let minimiert = wparam.0 == SIZE_MINIMIZED as usize;
            let vorher = f.minimiert.replace(minimiert);
            if !minimiert && f.vollbild.get().is_none() {
                f.maximiert.set(wparam.0 == SIZE_MAXIMIZED as usize);
            }
            normal_merken(hwnd, f);
            if !f.ziehen.get() {
                if !minimiert {
                    flaeche_merken(hwnd);
                }
                melden(f.haupt);
            } else if vorher != minimiert {
                melden(f.haupt);
            }
            neu_malen(hwnd);
            return LRESULT(0);
        }
        WM_MOVE => normal_merken(hwnd, f),
        WM_ENTERSIZEMOVE => f.ziehen.set(true),
        WM_EXITSIZEMOVE => {
            f.ziehen.set(false);
            flaeche_merken(hwnd);
            melden(f.haupt);
        }
        WM_GETMINMAXINFO => {
            // SICHER: bei WM_GETMINMAXINFO zeigt lparam auf eine gültige MINMAXINFO.
            let mmi = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
            // SICHER: Aufruf ohne Zeiger.
            let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
            mmi.ptMinTrackSize.x = layout::px(layout::MIN_KAMERAFENSTER.0, dpi);
            mmi.ptMinTrackSize.y = layout::px(layout::MIN_KAMERAFENSTER.1, dpi);
            return LRESULT(0);
        }
        WM_DPICHANGED => {
            if f.vollbild.get().is_none() {
                // SICHER: bei WM_DPICHANGED zeigt lparam auf das vorgeschlagene Rechteck.
                let r = unsafe { *(lparam.0 as *const RECT) };
                // SICHER: eigenes Fenster.
                let _ = unsafe {
                    SetWindowPos(
                        hwnd,
                        None,
                        r.left,
                        r.top,
                        r.right - r.left,
                        r.bottom - r.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    )
                };
            }
            return LRESULT(0);
        }
        WM_LBUTTONDBLCLK => {
            vollbild_umschalten(hwnd, f);
            return LRESULT(0);
        }
        WM_KEYDOWN => {
            if wparam.0 == VK_F11.0 as usize {
                vollbild_umschalten(hwnd, f);
                return LRESULT(0);
            }
            if wparam.0 == VK_ESCAPE.0 as usize {
                if f.vollbild.get().is_some() {
                    vollbild_umschalten(hwnd, f);
                } else {
                    // SICHER: eigenes Fenster.
                    let _ = unsafe { DestroyWindow(hwnd) };
                }
                return LRESULT(0);
            }
        }
        WM_CONTEXTMENU => {
            menue(hwnd, f, lparam);
            return LRESULT(0);
        }
        WM_DESTROY => {
            if !f.still.get() {
                let einst = f.einstellungen();
                match zustand(f.haupt).map(|z| z.try_borrow_mut()) {
                    Some(Ok(mut z)) => z.gross_zu(einst),
                    Some(Err(_)) => {
                        // Hauptfenster beschäftigt: Einstellungen nachreichen
                        let p = Box::into_raw(Box::new(einst));
                        // SICHER: Nachricht an das Hauptfenster; der Zeiger stammt aus
                        // `Box::into_raw` und wird dort übernommen, sonst hier freigegeben.
                        if unsafe {
                            PostMessageW(Some(f.haupt), WM_GROSS, WPARAM(1), LPARAM(p as isize))
                        }
                        .is_err()
                        {
                            // SICHER: der Zeiger ging nicht hinaus.
                            drop(unsafe { Box::from_raw(p) });
                        }
                    }
                    None => {}
                }
            }
            return LRESULT(0);
        }
        WM_NCDESTROY => {
            // SICHER: eigenes Fenster; der Zeiger stammt aus `Box::into_raw` in `oeffnen` und
            // wird genau hier einmal übernommen; danach kommt keine Nachricht mehr.
            unsafe {
                let p = SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) as *mut Fenster;
                if !p.is_null() {
                    drop(Box::from_raw(p));
                }
            }
        }
        _ => {}
    }
    // SICHER: Standardbehandlung von Windows.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
