// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Das Programmfenster (M1, M2). Native Win32-Oberfläche mit Common Controls 6, Systemschrift,
//! DPI je Monitor (`PerMonitorV2`). Layout aus `crate::layout` (reine Funktionen, getestet).
//!
//! * 0.0.13: Bereich **Ausgabe** (Gerät, Standard, Lautstärke, Stumm, Balance, Format,
//!   „In Windows öffnen“).
//! * 0.0.14: Lage, Größe, Maximiert und Monitor in `somika.ini` (`crate::einstellungen`).
//! * 0.0.15: Windows meldet Änderungen selbst (`super::melder`); Nachlesen nur als Rückfall
//!   (alle 5 s, oder 400 ms, falls die Anmeldung scheitert).
//! * 0.1.2: Bereich **Eingabe** mit demselben Aufbau (`Bereich`, `Seite`); statt Balance eine
//!   **Pegelanzeige** (`super::pegelmesser`, `crate::pegel`), die nur misst, solange das Fenster
//!   nicht minimiert ist. Zugriffstasten Alt+A (Ausgabe) und Alt+E (Eingabe).
//! * 0.1.4: Eingabe mit **Verstärkung** (Mikrofonverstärkung aus der Audio-Topologie,
//!   `super::topologie`, `crate::verstaerkung`).
//! * 0.1.8: **Mikrofon anhören** (`super::anhoeren`) über das in somika gewählte Ausgabegerät;
//!   Rückfrage, wenn das kein Kopfhörer ist; endet beim Minimieren und bei Gerätewechsel.
//! * 0.1.9: **Lautstärkemixer** je App für das gewählte Ausgabegerät (`super::audio::Mixer`,
//!   `crate::mixer`), unter der Ausgabe (drei Spalten) bzw. unter der Eingabe (zwei Spalten).
//! * 0.1.10: **Monoaudio** (Ausgabe) und **Bei Anrufen** (Ducking, Eingabe) über die Registry
//!   des Benutzers (`super::system::audio_zahl_setzen`, `crate::steuerung`).
//! * 0.1.11: Fußzeile mit **Zurücksetzen…** (löscht somika.ini nach Rückfrage) und **Über somika**
//!   (auch F1): Task-Dialog mit Version, Hersteller, Lizenz und Links (`crate::info`).
//! * 0.2.1: Bereich **Kamera** mit Auswahl, Live-Vorschau (`super::vorschau`, `crate::vorschau`),
//!   Statuszeile und „In Windows öffnen“. Die Vorschau läuft nur, solange das Fenster nicht
//!   minimiert ist (R-04); neue oder getrennte Kameras erkennt somika über `WM_DEVICECHANGE`.
//! * 0.2.3: **Kamera-Regler** unter der Vorschau (`crate::regler`): Helligkeit, Kontrast,
//!   Weißabgleich, Belichtung, Fokus, soweit die Kamera sie hat, mit „Auto“; Doppelklick auf
//!   einen Regler stellt den Standardwert ein. Gestellt über den Thread der Vorschau.

use super::anhoeren::{self, Anhoeren, WM_ANHOEREN_ENDE};
use super::audio::{self, Endpunkt, Mixer, Pegel};
use super::com::MediaFoundation;
use super::fehler;
use super::kamera;
use super::melder::{self, GeraeteAnmeldung, PegelAnmeldung, WM_GERAETE, WM_PEGEL};
use super::monitor;
use super::pegelmesser::Pegelmesser;
use super::testton::{self, WM_TESTTON_ENDE};
use super::topologie::Verstaerkung;
use super::vorschau::WM_REGLER;
use super::vorschau::{Vorschau, WM_BILD, WM_VORSCHAU_ENDE};
use super::zugang;
use crate::admin;
use crate::ausgabe;
use crate::eingabe;
use crate::einstellungen::{self, Fensterlage};
use crate::farben::{self, Modus};
use crate::info;
use crate::layout::KameraFelder;
use crate::layout::ReglerMasse;
use crate::layout::{self, AudioFelder, Masse, Rechteck};
use crate::mixer::{self, App};
use crate::pegel::{self, Stufe};
use crate::regler::{self, Art, Befehl, Info};
use crate::sprache::{self, f as txf, t as tx};
use crate::steuerung;
use crate::verstaerkung;
use crate::vorschau;
use core::cell::{Cell, RefCell};
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, Ordering};
use windows::Win32::Foundation::COLORREF;
use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::Foundation::POINT;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::MapWindowPoints;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLACK_BRUSH, DIB_RGB_COLORS, DT_CENTER, DT_SINGLELINE,
    DT_VCENTER, DrawTextW, ExcludeClipRect, GetStockObject, HALFTONE, RestoreDC, SRCCOPY, SaveDC,
    SetBkMode, SetBrushOrgEx, SetStretchBltMode, StretchDIBits, TRANSPARENT,
};
use windows::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_WINDOW, COLOR_WINDOWTEXT,
    CreateFontIndirectW, CreateSolidBrush, DeleteObject, FillRect, GetDC, GetSysColor,
    GetSysColorBrush, GetTextExtentPoint32W, HBRUSH, HDC, HFONT, HGDIOBJ, InvalidateRect,
    RDW_ALLCHILDREN, RDW_ERASE, RDW_FRAME, RDW_INVALIDATE, RedrawWindow, ReleaseDC, SelectObject,
    SetBkColor, SetTextColor,
};
use windows::Win32::Graphics::Gdi::{CreatePen, LineTo, MoveToEx, PS_SOLID};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::BCM_SETSHIELD;
use windows::Win32::UI::Controls::SetScrollInfo;
use windows::Win32::UI::Controls::{
    BST_CHECKED, DRAWITEMSTRUCT, ICC_BAR_CLASSES, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX,
    InitCommonControlsEx, SetWindowTheme, TBM_SETPAGESIZE, TBM_SETPOS, TBM_SETRANGEMAX,
    TBM_SETRANGEMIN, TBM_SETTICFREQ, TBS_AUTOTICKS, TBS_BOTH, TBS_NOTICKS, TOOLTIPS_CLASSW,
    TRACKBAR_CLASSW, TTF_IDISHWND, TTF_SUBCLASS, TTM_ADDTOOLW, TTM_SETMAXTIPWIDTH,
    TTM_UPDATETIPTEXTW, TTS_ALWAYSTIP, TTS_NOPREFIX, TTTOOLINFOW,
};
use windows::Win32::UI::Controls::{
    TASKDIALOGCONFIG, TD_INFORMATION_ICON, TDCBF_OK_BUTTON, TDF_ALLOW_DIALOG_CANCELLATION,
    TDF_ENABLE_HYPERLINKS, TDF_POSITION_RELATIVE_TO_WINDOW, TDN_HYPERLINK_CLICKED,
    TaskDialogIndirect,
};
use windows::Win32::UI::HiDpi::GetSystemMetricsForDpi;
use windows::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, GetDpiForWindow, SystemParametersInfoForDpi,
};
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_F11;
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, GetCapture, IsWindowEnabled};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, MF_CHECKED, MF_GRAYED, MF_SEPARATOR, MF_STRING,
    MF_UNCHECKED, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_CONTEXTMENU, WM_INITDIALOG,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, BS_PUSHBUTTON, CB_ADDSTRING, CB_GETCURSEL,
    CB_RESETCONTENT, CB_SETCURSEL, CB_SETDROPPEDWIDTH, CBN_SELCHANGE, CBS_DROPDOWNLIST,
    CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DispatchMessageW, GWLP_USERDATA, GetClientRect,
    GetMessageW, GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, HMENU,
    IDC_ARROW, IDYES, IsDialogMessageW, IsIconic, IsZoomed, KillTimer, LoadCursorW, MB_DEFBUTTON2,
    MB_ICONERROR, MB_ICONWARNING, MB_OK, MB_YESNO, MINMAXINFO, MSG, MessageBoxW, NONCLIENTMETRICSW,
    PostMessageW, PostQuitMessage, RegisterClassExW, SIZE_MINIMIZED, SPI_GETNONCLIENTMETRICS,
    SW_HIDE, SW_SHOW, SW_SHOWMAXIMIZED, SW_SHOWNORMAL, SWP_NOACTIVATE, SWP_NOCOPYBITS,
    SWP_NOZORDER, SendMessageW, SetTimer, SetWindowLongPtrW, SetWindowPos, SetWindowTextW,
    ShowWindow, TranslateMessage, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_COMMAND,
    WM_CTLCOLORBTN, WM_CTLCOLORLISTBOX, WM_CTLCOLORSTATIC, WM_DESTROY, WM_DPICHANGED, WM_DRAWITEM,
    WM_ERASEBKGND, WM_GETMINMAXINFO, WM_HSCROLL, WM_MOVE, WM_SETFONT, WM_SETTINGCHANGE, WM_SIZE,
    WM_SYSCOLORCHANGE, WM_THEMECHANGED, WM_TIMER, WNDCLASSEXW, WS_CHILD, WS_CLIPCHILDREN,
    WS_CLIPSIBLINGS, WS_EX_CONTROLPARENT, WS_EX_TOPMOST, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_TABSTOP,
    WS_VISIBLE, WS_VSCROLL,
};
use windows::Win32::UI::WindowsAndMessaging::{DBT_DEVNODES_CHANGED, WM_DEVICECHANGE};
use windows::Win32::UI::WindowsAndMessaging::{
    DLGTEMPLATE, DialogBoxIndirectParamW, EndDialog, GetDlgItem, GetDlgItemTextW, SetDlgItemTextW,
};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageTime, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN};
use windows::Win32::UI::WindowsAndMessaging::{
    GetScrollInfo, SB_VERT, SCROLLINFO, SIF_PAGE, SIF_POS, SIF_RANGE, SIF_TRACKPOS, SM_CXVSCROLL,
    WHEEL_DELTA, WM_MOUSEWHEEL, WM_SYSCHAR, WM_VSCROLL,
};
use windows::Win32::UI::WindowsAndMessaging::{IsChild, WM_KEYDOWN};
use windows::Win32::UI::WindowsAndMessaging::{
    MB_ICONINFORMATION, MB_ICONQUESTION, SW_RESTORE, WM_HELP,
};
use windows::core::{HSTRING, PCWSTR, PWSTR, w};

// Kennungen der Steuerelemente: Basis je Bereich plus Versatz
mod grossbild;

const BASIS_AUSGABE: i32 = 100;
const BASIS_EINGABE: i32 = 200;
/// Mixer: Kennung des Stumm-Kästchens der Zeile i ist `BASIS_MIXER + i`
const BASIS_MIXER: i32 = 300;
/// Höchstens so viele Mixer-Zeilen werden angelegt
const MIXER_HOECHSTENS: usize = 32;
/// Takt des Mixers (Sitzungen nachlesen; läuft nicht, solange das Fenster minimiert ist)
const TAKT_MIXER: usize = 3;
const TAKT_MIXER_MS: u32 = 1000;
const V_GERAET: i32 = 1;
const V_ALS_STANDARD: i32 = 2;
const V_STUMM: i32 = 3;
const V_WINDOWS: i32 = 4;
const V_TESTTON: i32 = 5;
const V_MONO: i32 = 6;
const V_MONO_WINDOWS: i32 = 7;
const V_DUCKING: i32 = 8;
/// Knöpfe der Fußzeile
const ID_ZURUECKSETZEN: i32 = 901;
const ID_INFO: i32 = 902;
const ID_SPRACHE: i32 = 903;
/// Nach Sprachwechsel im Menü: Fenster sofort in der neuen Sprache neu öffnen (ab 0.4.6).
static NEUSTART: AtomicBool = AtomicBool::new(false);
/// Kamera-Bereich (ab 0.2.1): Auswahl, Knopf „Vorschau anhalten“, Knopf „In Windows öffnen“
const ID_KAMERA: i32 = 401;
const ID_VORSCHAU: i32 = 402;
const ID_KAMERA_WINDOWS: i32 = 403;
/// Nach einer Geräteänderung (`WM_DEVICECHANGE`) die Kameraliste einmal nach 500 ms neu lesen
const TAKT_KAMERA: usize = 4;
const TAKT_KAMERA_MS: u32 = 500;
/// Kamera-Regler: Kennung des Kästchens „Auto“ der Zeile i ist `BASIS_KAMERA_AUTO + i`
const BASIS_KAMERA_AUTO: i32 = 410;
/// Schalter der Zeile i: `BASIS_KAMERA_SCHALTER + i`, Auswahl: `BASIS_KAMERA_AUSWAHL + i` (ab 0.2.4)
const BASIS_KAMERA_SCHALTER: i32 = 440;
const BASIS_KAMERA_AUSWAHL: i32 = 470;
/// Knopf „Weitere Regler“
const ID_WEITERE: i32 = 404;
/// Doppelklick auf einen Kamera-Regler (`wparam` = Fenster des Reglers)
const WM_REGLER_STANDARD: u32 = WM_APP + 9;
/// Knöpfe „Für alle Apps speichern“ und „↺“ (ab 0.3.1, M4-1)
const ID_STANDARD: i32 = 405;
const ID_STANDARD_WEG: i32 = 406;
/// Knopf „⤢ Groß“ und die Vorschau selbst (Doppelklick): großes Kamerafenster (ab 0.4.2)
const ID_GROSS: i32 = 407;
const ID_BILD: i32 = 408;
/// Doppelklick auf ein Static mit `SS_NOTIFY`
const STN_DBLCLK: u32 = 1;
/// Großes Kamerafenster → Hauptfenster: wparam 0 Vorschau nachführen, 1 geschlossen (lparam:
/// `Box<Kamerafenster>`)
const WM_GROSS: u32 = WM_APP + 12;
/// Farbe des Drittel-Rasters (hellgrau, auf hellem und dunklem Bild sichtbar).
const RASTER_FARBE: u32 = 0x00C0_C0C0;
/// Fokus hat sich mit der Tastatur bewegt: Feld in den sichtbaren Teil blättern (ab 0.4.3)
const WM_FOKUS: u32 = WM_APP + 13;

/// Bildlauf des Hauptfensters in Pixeln (ab 0.4.3, M5-2): um so viel stehen alle Steuerelemente
/// höher (`verschieben`). Nur im Fenster-Thread.
static VERSATZ: AtomicI32 = AtomicI32::new(0);
/// Frame Server fertig (`lparam` = `Box<String>` mit der Meldung, aus `Box::into_raw`)
const WM_FRAME_SERVER: u32 = WM_APP + 10;
/// Audiogerät ein- oder ausgeschaltet (`lparam` = `Box<String>` mit der Meldung, ab 0.3.7)
const WM_AUDIO_SCHALTER: u32 = WM_APP + 11;
/// Kontextmenü der Geräteauswahl: Gerät deaktivieren bzw. deaktiviertes Gerät i aktivieren
const MENUE_AUS: usize = 1;
/// Kontextmenü: Audioverbesserungen umschalten (ab 0.3.8), Gerät umbenennen (ab 0.3.10)
const MENUE_FX: usize = 2;
const MENUE_NAME: usize = 3;
const MENUE_AN: usize = 100;
/// `E_ACCESSDENIED`: der Windows-Datenschutz sperrt die Kamera
const ZUGRIFF_VERWEIGERT: u32 = 0x8007_0005;
const TAKT: usize = 1;
/// Takt der Pegelanzeige (läuft nur, solange gemessen wird)
const TAKT_PEGEL: usize = 2;
const TAKT_PEGEL_MS: u32 = 50;
/// `TBM_GETPOS` (= `WM_USER`; in windows-rs nicht einzeln angelegt)
const TBM_GETPOS: u32 = 0x0400;
const TAKT_MS: u32 = 400;
/// Rückfall-Takt, wenn Windows Änderungen selbst meldet
const TAKT_MELDER_MS: u32 = 5000;
/// Nach so vielen Takten wird die Geräteliste neu gelesen (2 s).
const LISTE_ALLE: u32 = 5;
/// Eigene Nachricht: Layout neu berechnen (wenn WM_SIZE während einer anderen Nachricht kam).
const WM_LAYOUT: u32 = WM_APP + 1;
/// Statische Texte: einzeilig senkrecht mittig, „…“ am Ende (`SS_CENTERIMAGE | SS_ENDELLIPSIS`).
const SS_ZEILE: u32 = 0x0200 | 0x4000;
/// `SS_NOPREFIX`: „&“ wird angezeigt statt als Zugriffstaste gelesen.
const SS_NOPREFIX: u32 = 0x0080;
/// `SS_NOTIFY`: Text bekommt Mausnachrichten (für den Tooltip).
const SS_NOTIFY: u32 = 0x0100;
/// `SS_OWNERDRAW`: somika malt das Feld selbst (Pegelanzeige, `WM_DRAWITEM`).
const SS_OWNERDRAW: u32 = 0x000D;
/// `SS_RIGHT`
const SS_RIGHT: u32 = 0x0002;
/// Höhe der Pegelanzeige in DIP (docs/03: 10)
const PEGEL_HOEHE: i32 = 10;

/// Beschriftungen der Audio-Bereiche (für die Breite der Spalte), in der gewählten Sprache.
fn beschriftungen() -> [&'static str; 8] {
    [
        tx("Gerät", "Device"),
        tx("Rolle", "Role"),
        tx("Lautstärke", "Volume"),
        tx("Balance", "Balance"),
        tx("Pegel", "Level"),
        tx("Verstärkung", "Boost"),
        tx("Format", "Format"),
        tx("Bei Anrufen", "During calls"),
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Seite {
    Ausgabe,
    Eingabe,
}

impl Seite {
    fn basis(self) -> i32 {
        match self {
            Seite::Ausgabe => BASIS_AUSGABE,
            Seite::Eingabe => BASIS_EINGABE,
        }
    }
    fn ausgabe(self) -> bool {
        self == Seite::Ausgabe
    }
}

/// Steuerelemente eines Audio-Bereichs. `zweit` ist bei der Ausgabe der Balance-Regler, bei der
/// Eingabe die Pegelanzeige.
struct Felder {
    titel: HWND,
    geraet_text: HWND,
    geraet: HWND,
    rolle_text: HWND,
    rolle: HWND,
    als_standard: HWND,
    laut_text: HWND,
    laut: HWND,
    laut_zahl: HWND,
    stumm: HWND,
    zweit_text: HWND,
    zweit: HWND,
    format_text: HWND,
    format: HWND,
    /// Nur Eingabe: Beschriftung, Regler und Zahl der Verstärkung
    boost: Option<[HWND; 3]>,
    /// Nur Ausgabe: Kästchen Monoaudio und Knopf „In Windows umschalten“
    mono: Option<[HWND; 2]>,
    /// Nur Eingabe: Beschriftung und Auswahl „Bei Anrufen“
    ducking: Option<[HWND; 2]>,
    testton: Option<HWND>,
    windows: HWND,
}

impl Felder {
    fn alle(&self) -> Vec<HWND> {
        let mut v = vec![
            self.titel,
            self.geraet_text,
            self.geraet,
            self.rolle_text,
            self.rolle,
            self.als_standard,
            self.laut_text,
            self.laut,
            self.laut_zahl,
            self.stumm,
            self.zweit_text,
            self.zweit,
            self.format_text,
            self.format,
            self.windows,
        ];
        v.extend(self.testton);
        v.extend(self.boost.into_iter().flatten());
        v.extend(self.mono.into_iter().flatten());
        v.extend(self.ducking.into_iter().flatten());
        v
    }

    fn knoepfe(&self) -> Vec<HWND> {
        let mut v = vec![self.als_standard, self.windows];
        v.extend(self.testton);
        v.extend(self.mono.map(|[_, k]| k));
        v
    }
}

/// Was Bereich-Funktionen vom Fenster brauchen (kopierbar, damit `Zustand` nicht doppelt
/// ausgeliehen wird).
#[derive(Clone, Copy)]
struct Umgebung {
    hwnd: HWND,
    tipp: Option<HWND>,
    hinweis: HWND,
    /// Windows meldet Änderungen selbst (dann Lautstärke-Rückruf je Gerät anmelden)
    melder: bool,
}

impl Umgebung {
    fn hinweis(&self, t: &str) {
        // Nur bei neuem Text: der Bildschirmleser liest die Hinweiszeile vor (Live-Region, 0.4.4)
        if text_lesen(self.hinweis) != t {
            text_setzen(self.hinweis, t);
            zugang::live_geaendert(self.hinweis);
        }
    }

    /// Tooltip-Text eines Steuerelements ändern (leer: kein Tooltip).
    fn tipp_setzen(&self, ziel: HWND, t: &str) {
        let Some(tipp) = self.tipp else { return };
        let mut text: Vec<u16> = t.encode_utf16().chain([0]).collect();
        let info = TTTOOLINFOW {
            cbSize: core::mem::size_of::<TTTOOLINFOW>() as u32,
            uFlags: TTF_IDISHWND,
            hwnd: self.hwnd,
            uId: ziel.0 as usize,
            lpszText: PWSTR(text.as_mut_ptr()),
            ..Default::default()
        };
        // Der Tooltip kopiert den Text; `text` muss nur während des Aufrufs leben.
        senden(tipp, TTM_UPDATETIPTEXTW, 0, &info as *const _ as isize);
    }
}

/// Ein Audio-Bereich: Ausgabe oder Eingabe.
struct Bereich {
    seite: Seite,
    f: Felder,
    geraete: Vec<audio::Eintrag>,
    /// Gewähltes Gerät (ID) und sein geöffneter Endpunkt
    aktuell: Option<(String, Endpunkt)>,
    pegel: Option<Pegel>,
    pegel_melder: Option<PegelAnmeldung>,
    /// Nur Eingabe: Aufnahme-Strom für die Pegelanzeige (None: misst nicht)
    messer: Option<Pegelmesser>,
    /// Nur Eingabe: angezeigter Spitzenwert (0 bis 1, klingt langsam ab)
    spitze: f32,
    /// Nur Eingabe: Messen ist für dieses Gerät gescheitert (kein neuer Versuch, bis das Gerät
    /// wechselt oder das Fenster wieder sichtbar wird; sonst stünde der Fehler alle 5 s neu da)
    gescheitert: Option<String>,
    /// Nur Eingabe: Mikrofonverstärkung des gewählten Geräts (None: hat keine)
    verstaerkung: Option<Verstaerkung>,
    /// zuletzt angezeigter Wert der Verstärkung in dB
    boost_db: Option<f32>,
}

fn hs(t: &str) -> HSTRING {
    HSTRING::from(t)
}

/// Text eines Steuerelements lesen.
fn text_lesen(h: HWND) -> String {
    // SICHER: gültiges Fenster; Puffer mit passender Länge.
    unsafe {
        let n = GetWindowTextLengthW(h).max(0) as usize;
        let mut puffer = vec![0u16; n + 1];
        let gelesen = GetWindowTextW(h, &mut puffer).max(0) as usize;
        String::from_utf16_lossy(&puffer[..gelesen.min(n)])
    }
}

fn text_setzen(h: HWND, t: &str) {
    // SICHER: gültiges Fenster, nullterminierter Text.
    let _ = unsafe { SetWindowTextW(h, &hs(t)) };
}

fn senden(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    // SICHER: Nachrichten an eigene Steuerelemente mit Zahlenwerten bzw. gültigen Zeigern.
    unsafe { SendMessageW(h, msg, Some(WPARAM(w)), Some(LPARAM(l))) }.0
}

fn aktiv_setzen(h: HWND, an: bool) {
    // SICHER: gültiges Fenster.
    let _ = unsafe { EnableWindow(h, an) };
}

fn kind(
    eltern: HWND,
    klasse: PCWSTR,
    text: &str,
    stil: u32,
    id: i32,
) -> windows::core::Result<HWND> {
    // SICHER: gültiges Elternfenster, Klasse und Text nullterminiert; die Kennung ist eine Zahl
    // (bei Kindfenstern steht in `hmenu` die Kennung, kein Menü).
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            klasse,
            &hs(text),
            // WS_CLIPSIBLINGS: kein Steuerelement malt in ein Nachbar-Steuerelement hinein, auch
            // nicht kurz während des Verschiebens (das Kamerabild malt bis zu 30-mal je Sekunde)
            WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | WS_CLIPSIBLINGS.0 | stil),
            0,
            0,
            0,
            0,
            Some(eltern),
            Some(HMENU(id as isize as *mut core::ffi::c_void)),
            None,
            None,
        )
    }
}

/// Systemschrift (Meldungsschrift) für diese DPI.
fn schrift_fuer(dpi: u32) -> HFONT {
    let mut ncm = NONCLIENTMETRICSW {
        cbSize: core::mem::size_of::<NONCLIENTMETRICSW>() as u32,
        ..Default::default()
    };
    // SICHER: Zeiger auf lokale Struktur mit richtiger Größe.
    let ok = unsafe {
        SystemParametersInfoForDpi(
            SPI_GETNONCLIENTMETRICS.0,
            ncm.cbSize,
            Some(&mut ncm as *mut _ as *mut core::ffi::c_void),
            0,
            dpi,
        )
    };
    if ok.is_err() {
        return HFONT::default();
    }
    // SICHER: gültige LOGFONT aus Windows; Freigabe mit DeleteObject in `Drop`/DPI-Wechsel.
    unsafe { CreateFontIndirectW(&ncm.lfMessageFont) }
}

/// Textbreiten und -höhe in Pixeln mit der Schrift `schrift`.
fn messen(hwnd: HWND, schrift: HFONT, texte: &[&str]) -> Vec<SIZE> {
    // SICHER: DC des eigenen Fensters, wird unten freigegeben; alte Schrift wird zurückgesetzt.
    unsafe {
        let dc = GetDC(Some(hwnd));
        let alt = SelectObject(dc, HGDIOBJ(schrift.0));
        let ergebnis = texte
            .iter()
            .map(|t| {
                let w: Vec<u16> = t.encode_utf16().collect();
                let mut s = SIZE::default();
                let _ = GetTextExtentPoint32W(dc, &w, &mut s);
                s
            })
            .collect();
        SelectObject(dc, alt);
        ReleaseDC(Some(hwnd), dc);
        ergebnis
    }
}

impl Bereich {
    fn neu(seite: Seite, f: Felder) -> Self {
        Self {
            seite,
            f,
            geraete: Vec::new(),
            aktuell: None,
            pegel: None,
            pegel_melder: None,
            messer: None,
            spitze: 0.0,
            gescheitert: None,
            verstaerkung: None,
            boost_db: None,
        }
    }

    fn format_setzen(&self, u: &Umgebung, t: &str) {
        text_setzen(self.f.format, t);
        u.tipp_setzen(self.f.format, t);
    }

    /// Geräteliste neu lesen; bei Änderung Auswahlliste neu füllen. Ergebnis: Liste geändert
    /// (dann muss das Layout die Breite der aufgeklappten Liste neu setzen).
    fn liste_laden(&mut self, u: &Umgebung) -> bool {
        let neu = match audio::aktive_geraete(self.seite.ausgabe()) {
            Ok(l) => l,
            Err(e) => {
                u.hinweis(&txf(
                    "Geräte nicht lesbar: {}",
                    "Cannot read devices: {}",
                    &[&fehler(&e)],
                ));
                return false;
            }
        };
        if neu == self.geraete && self.aktuell.is_some() {
            return false;
        }
        let gewaehlt = self.aktuell.as_ref().map(|(id, _)| id.clone());
        self.geraete = neu;
        senden(self.f.geraet, CB_RESETCONTENT, 0, 0);
        for g in &self.geraete {
            let t = hs(&g.name);
            senden(self.f.geraet, CB_ADDSTRING, 0, t.as_ptr() as isize);
        }
        // bisher gewähltes Gerät behalten, sonst das Standardgerät
        let index = gewaehlt
            .and_then(|id| self.geraete.iter().position(|g| g.id == id))
            .or_else(|| self.geraete.iter().position(|g| g.standard))
            .or(if self.geraete.is_empty() {
                None
            } else {
                Some(0)
            });
        match index {
            Some(i) => {
                senden(self.f.geraet, CB_SETCURSEL, i, 0);
                self.geraet_waehlen(u, i);
            }
            None => {
                self.aktuell = None;
                self.messer = None;
                u.hinweis(if self.seite.ausgabe() {
                    tx(
                        "Kein aktives Ausgabegerät gefunden.",
                        "No active output device found.",
                    )
                } else {
                    tx(
                        "Kein aktives Eingabegerät (Mikrofon) gefunden.",
                        "No active input device (microphone) found.",
                    )
                });
                self.rolle_anzeigen();
                self.anzeigen();
            }
        }
        true
    }

    fn geraet_waehlen(&mut self, u: &Umgebung, i: usize) {
        let Some(g) = self.geraete.get(i) else { return };
        if self.aktuell.as_ref().is_some_and(|(id, _)| *id == g.id) {
            self.rolle_anzeigen();
            return;
        }
        // Pegel des bisherigen Geräts nicht weiter messen; `messen` startet neu
        let messen = self.messer.take().is_some();
        self.spitze = 0.0;
        match Endpunkt::oeffnen(&g.id) {
            Ok(e) => {
                self.format_setzen(u, &e.format_text());
                u.tipp_setzen(
                    self.f.geraet,
                    &txf(
                        "{}\nRechtsklick: umbenennen, Audioverbesserungen, deaktivieren oder deaktivierte wieder aktivieren.",
                        "{}\nRight-click: rename, audio enhancements, disable, or enable disabled devices again.",
                        &[&g.name],
                    ),
                );
                self.pegel_melder = None;
                if u.melder {
                    self.pegel_melder = PegelAnmeldung::neu(e.lautstaerke(), u.hwnd).ok();
                }
                self.verstaerkung = if self.f.boost.is_some() {
                    Verstaerkung::finden(&g.id, e.bereich_db()).ok().flatten()
                } else {
                    None
                };
                self.aktuell = Some((g.id.clone(), e));
                self.pegel = None;
            }
            Err(e) => {
                self.pegel_melder = None;
                self.aktuell = None;
                self.verstaerkung = None;
                u.hinweis(&format!("{}: {}", g.name, fehler(&e)));
            }
        }
        self.boost_einrichten(u);
        self.rolle_anzeigen();
        self.anzeigen();
        if messen {
            self.messen(u, true);
        }
        self.pegel_malen();
    }

    fn eintrag(&self) -> Option<&audio::Eintrag> {
        let id = &self.aktuell.as_ref()?.0;
        self.geraete.iter().find(|g| g.id == *id)
    }

    fn rolle_anzeigen(&self) {
        let (t, beides) = match self.eintrag() {
            Some(g) if g.standard && g.kommunikation => (
                tx("Standard und Kommunikation", "Default and communications"),
                true,
            ),
            Some(g) if g.standard => (tx("Standard", "Default"), false),
            Some(g) if g.kommunikation => (tx("Kommunikation", "Communications"), false),
            Some(_) => ("–", false),
            None => ("", true),
        };
        text_setzen(self.f.rolle, t);
        aktiv_setzen(self.f.als_standard, !beides);
    }

    /// Nur Eingabe: Regler der Verstärkung für das gewählte Gerät einrichten.
    fn boost_einrichten(&mut self, u: &Umgebung) {
        let Some([_, regler, zahl]) = self.f.boost else {
            return;
        };
        self.boost_db = None;
        match &self.verstaerkung {
            Some(v) => {
                let (n, _) = verstaerkung::raster(v.teil.bereich);
                senden(regler, TBM_SETRANGEMIN, 0, 0);
                senden(regler, TBM_SETRANGEMAX, 1, n as isize);
                senden(regler, TBM_SETPAGESIZE, 0, 1);
                aktiv_setzen(regler, true);
                u.tipp_setzen(
                    regler,
                    &txf(
                        "„{}“ im Treiber, {} bis {}",
                        "“{}” in the driver, {} to {}",
                        &[
                            &v.teil.name,
                            &verstaerkung::text(v.teil.bereich.0),
                            &verstaerkung::text(v.teil.bereich.1),
                        ],
                    ),
                );
            }
            None => {
                senden(regler, TBM_SETPOS, 1, 0);
                aktiv_setzen(regler, false);
                text_setzen(zahl, "–");
                u.tipp_setzen(
                    regler,
                    tx(
                        "Dieses Mikrofon hat keine einstellbare Verstärkung.",
                        "This microphone has no adjustable boost.",
                    ),
                );
            }
        }
        self.boost_anzeigen();
    }

    /// Nur Eingabe: Wert der Verstärkung lesen und anzeigen (wenn er sich geändert hat).
    fn boost_anzeigen(&mut self) {
        let (Some([_, regler, zahl]), Some(v)) = (self.f.boost, &self.verstaerkung) else {
            return;
        };
        let neu = v.lesen().ok();
        if neu == self.boost_db {
            return;
        }
        match neu {
            Some(db) => {
                // SICHER: Aufruf ohne Zeiger.
                if unsafe { GetCapture() } != regler {
                    let pos = verstaerkung::stellung(v.teil.bereich, db);
                    senden(regler, TBM_SETPOS, 1, pos as isize);
                }
                text_setzen(zahl, &verstaerkung::text(db));
            }
            None => text_setzen(zahl, "?"),
        }
        self.boost_db = neu;
    }

    /// Lautstärke, Stumm und Balance vom Gerät lesen und anzeigen (wenn sich etwas geändert hat).
    /// Monoaudio bzw. „Bei Anrufen“ aus der Registry anzeigen (nur bei Änderung setzen).
    fn registry_anzeigen(&self) {
        if let Some([k, _]) = self.f.mono {
            let an = super::system::audio_zahl(steuerung::MONO)
                .ok()
                .flatten()
                .unwrap_or(0)
                != 0;
            let jetzt = senden(k, BM_GETCHECK, 0, 0) == BST_CHECKED.0 as isize;
            if an != jetzt {
                let c = if an { BST_CHECKED.0 as usize } else { 0 };
                senden(k, BM_SETCHECK, c, 0);
            }
        }
        if let Some([_, liste]) = self.f.ducking
            && let Ok(w) = super::system::audio_zahl(steuerung::DUCKING)
        {
            let (i, _) = steuerung::ducking_index(w);
            if senden(liste, CB_GETCURSEL, 0, 0) != i as isize {
                senden(liste, CB_SETCURSEL, i, 0);
            }
        }
    }

    fn anzeigen(&mut self) {
        self.registry_anzeigen();
        self.boost_anzeigen();
        let neu = self.aktuell.as_ref().and_then(|(_, e)| e.lesen().ok());
        if neu == self.pegel {
            return;
        }
        let f = &self.f;
        let an = neu.is_some();
        for h in [f.laut, f.stumm, f.zweit] {
            aktiv_setzen(h, an);
        }
        if let Some(p) = &neu {
            // SICHER: Aufruf ohne Zeiger.
            let gezogen = unsafe { GetCapture() };
            let proz = ausgabe::prozent(p.gesamt);
            if gezogen != f.laut {
                senden(f.laut, TBM_SETPOS, 1, proz as isize);
            }
            text_setzen(f.laut_zahl, &proz.to_string());
            senden(
                f.stumm,
                BM_SETCHECK,
                if p.stumm { BST_CHECKED.0 as usize } else { 0 },
                0,
            );
            if self.seite.ausgabe() {
                let zwei = p.kanaele.len() == 2;
                aktiv_setzen(f.zweit, zwei);
                if zwei && gezogen != f.zweit {
                    let b = ausgabe::balance(p.kanaele[0], p.kanaele[1]);
                    senden(f.zweit, TBM_SETPOS, 1, b as isize);
                }
            }
        } else {
            text_setzen(f.laut_zahl, "");
            text_setzen(f.format, "");
        }
        self.pegel = neu;
    }

    /// Nur Eingabe: Pegel messen ein/aus (Fenster sichtbar bzw. minimiert). Ein Fehler steht
    /// einmal in der Hinweiszeile.
    fn messen(&mut self, u: &Umgebung, an: bool) {
        if self.seite.ausgabe() {
            return;
        }
        if !an {
            self.messer = None;
            self.gescheitert = None;
            self.spitze = 0.0;
            self.pegel_malen();
            return;
        }
        if self.messer.is_some() {
            return;
        }
        let Some((id, _)) = &self.aktuell else { return };
        if self.gescheitert.as_ref() == Some(id) {
            return;
        }
        match Pegelmesser::starten(id) {
            Ok(m) => self.messer = Some(m),
            Err(e) => {
                self.gescheitert = Some(id.clone());
                // E_ACCESSDENIED: Datenschutz › Mikrofon › „Desktop-Apps Zugriff erlauben“ aus
                let t = if e.code().0 as u32 == 0x8007_0005 {
                    tx(
                        "Pegel: Windows sperrt den Zugriff aufs Mikrofon (Einstellungen › Datenschutz › Mikrofon › Desktop-Apps).",
                        "Level: Windows blocks access to the microphone (Settings › Privacy › Microphone › Desktop apps).",
                    )
                    .to_string()
                } else {
                    txf(
                        "Pegel nicht messbar: {}",
                        "Cannot measure level: {}",
                        &[&fehler(&e)],
                    )
                };
                u.hinweis(&t);
            }
        }
    }

    /// Nur Eingabe: einen Takt der Pegelanzeige.
    fn pegel_takt(&mut self) {
        let Some(m) = &self.messer else { return };
        match m.spitze() {
            Ok(s) => self.spitze = pegel::abklingen(self.spitze, s),
            Err(_) => {
                // Gerät abgezogen oder gesperrt: nicht weiter messen
                self.messer = None;
                self.spitze = 0.0;
            }
        }
        self.pegel_malen();
    }

    fn pegel_malen(&self) {
        if !self.seite.ausgabe() {
            // SICHER: eigenes Steuerelement; Neuzeichnen ohne Löschen (somika malt alles).
            let _ = unsafe { InvalidateRect(Some(self.f.zweit), None, false) };
        }
    }

    /// Befehl an diesen Bereich (`v` = Versatz der Kennung). Ergebnis: Geräteliste neu geladen.
    fn befehl(&mut self, u: &Umgebung, v: i32, code: u32) -> bool {
        match (v, code) {
            (V_GERAET, CBN_SELCHANGE) => {
                let i = senden(self.f.geraet, CB_GETCURSEL, 0, 0);
                if i >= 0 {
                    self.geraet_waehlen(u, i as usize);
                }
            }
            (V_ALS_STANDARD, _) => {
                let Some((id, _)) = &self.aktuell else {
                    return false;
                };
                match super::policy_config::standard_setzen(id, super::policy_config::Rollen::Alle)
                {
                    Ok(()) => {
                        u.hinweis(tx(
                            "Als Standardgerät festgelegt (Standard und Kommunikation).",
                            "Set as default device (default and communications).",
                        ));
                        self.geraete.clear(); // erzwingt Neuladen
                        return self.liste_laden(u);
                    }
                    Err(e) => u.hinweis(&txf(
                        "Standard setzen nicht möglich: {}",
                        "Cannot set default: {}",
                        &[&fehler(&e)],
                    )),
                }
            }
            (V_STUMM, _) => {
                let an = senden(self.f.stumm, BM_GETCHECK, 0, 0) == BST_CHECKED.0 as isize;
                if let Some((_, e)) = &self.aktuell
                    && let Err(x) = e.stumm_setzen(an)
                {
                    u.hinweis(&txf("Stumm: {}", "Mute: {}", &[&fehler(&x)]));
                }
                self.anzeigen();
            }
            (V_WINDOWS, _) => einstellungen_oeffnen(u.hwnd, w!("ms-settings:sound")),
            (V_MONO_WINDOWS, _) => {
                einstellungen_oeffnen(u.hwnd, w!("ms-settings:easeofaccess-audio"));
            }
            (V_MONO, _) => {
                let Some([k, _]) = self.f.mono else {
                    return false;
                };
                let an = senden(k, BM_GETCHECK, 0, 0) == BST_CHECKED.0 as isize;
                match super::system::audio_zahl_setzen(steuerung::MONO, Some(u32::from(an))) {
                    Ok(()) => u.hinweis(&txf(
                        "Monoaudio {} gespeichert. Wirkt nach Ab- und Anmelden; sofort: „In Windows umschalten“.",
                        "Mono audio {} saved. Takes effect after signing out and in; immediately: “Switch in Windows”.",
                        &[&if an { tx("ein", "on") } else { tx("aus", "off") }],
                    )),
                    Err(x) => u.hinweis(&txf("Monoaudio: {}", "Mono audio: {}", &[&x])),
                }
                self.registry_anzeigen();
            }
            (V_DUCKING, CBN_SELCHANGE) => {
                let Some([_, liste]) = self.f.ducking else {
                    return false;
                };
                let i = senden(liste, CB_GETCURSEL, 0, 0);
                if (0..steuerung::DUCKING_STUFEN.len() as isize).contains(&i) {
                    match super::system::audio_zahl_setzen(steuerung::DUCKING, Some(i as u32)) {
                        Ok(()) => u.hinweis(&txf(
                            "Bei Anrufen: {} (wirkt sofort).",
                            "During calls: {} (takes effect immediately).",
                            &[&steuerung::ducking_stufe(i as usize)],
                        )),
                        Err(x) => u.hinweis(&txf("Bei Anrufen: {}", "During calls: {}", &[&x])),
                    }
                }
                self.registry_anzeigen();
            }
            _ => {}
        }
        false
    }

    /// Ein Regler dieses Bereichs wurde bewegt. Ergebnis: Regler gehört zu diesem Bereich.
    fn regler(&mut self, u: &Umgebung, h: HWND) -> bool {
        if let Some([_, regler, zahl]) = self.f.boost
            && h == regler
        {
            if let Some(v) = &self.verstaerkung {
                let pos = senden(h, TBM_GETPOS, 0, 0) as i32;
                let db = verstaerkung::db(v.teil.bereich, pos);
                text_setzen(zahl, &verstaerkung::text(db));
                match v.setzen(db) {
                    Ok(()) => self.boost_db = Some(db),
                    Err(x) => u.hinweis(&txf("Verstärkung: {}", "Boost: {}", &[&fehler(&x)])),
                }
            }
            return true;
        }
        let ist_balance = self.seite.ausgabe() && h == self.f.zweit;
        if h != self.f.laut && !ist_balance {
            return false;
        }
        let Some((_, e)) = &self.aktuell else {
            return true;
        };
        let pos = senden(h, TBM_GETPOS, 0, 0) as i32;
        let r = if h == self.f.laut {
            text_setzen(self.f.laut_zahl, &pos.to_string());
            e.gesamt_setzen(ausgabe::skalar(pos))
        } else {
            let gesamt = self
                .pegel
                .as_ref()
                .map(|p| p.kanaele.iter().copied().fold(0.0f32, f32::max))
                .unwrap_or(1.0);
            let (l, r) = ausgabe::kanaele(gesamt, pos);
            e.kanal_setzen(0, l).and_then(|_| e.kanal_setzen(1, r))
        };
        if let Err(x) = r {
            u.hinweis(&txf("Lautstärke: {}", "Volume: {}", &[&fehler(&x)]));
        }
        true
    }

    /// Windows meldet: Geräte, Standardgerät oder Eigenschaften (z. B. Format) geändert.
    fn geraete_geaendert(&mut self, u: &Umgebung) -> bool {
        let neu = self.liste_laden(u);
        self.rolle_anzeigen();
        if let Some((_, e)) = &self.aktuell {
            let t = e.format_text();
            self.format_setzen(u, &t);
        }
        self.anzeigen();
        neu
    }

    /// Felder in das Layout setzen.
    fn setzen(&self, f: &AudioFelder, dpi: u32, zeile: i32, schrift: HFONT, hwnd: HWND) {
        let setzen = |hw: HWND, r: Rechteck, extra_h: i32| {
            // SICHER: eigenes Steuerelement.
            verschieben(
                hw,
                layout::px(r.x, dpi),
                layout::px(r.y, dpi),
                layout::px(r.b, dpi),
                layout::px(r.h + extra_h, dpi),
            );
        };
        let s = &self.f;
        setzen(s.titel, f.titel, 0);
        setzen(s.geraet_text, f.geraet_text, 0);
        // Auswahlliste: Höhe schließt die aufgeklappte Liste ein (bis zu 10 Einträge)
        setzen(s.geraet, f.geraet, 10 * zeile);
        setzen(s.rolle_text, f.rolle_text, 0);
        setzen(s.rolle, f.rolle, 0);
        setzen(s.als_standard, f.als_standard, 0);
        setzen(s.laut_text, f.laut_text, 0);
        setzen(s.laut, f.laut, 0);
        setzen(s.laut_zahl, f.laut_zahl, 0);
        setzen(s.stumm, f.stumm, 0);
        setzen(s.zweit_text, f.balance_text, 0);
        setzen(s.zweit, f.balance, 0);
        setzen(s.format_text, f.format_text, 0);
        setzen(s.format, f.format, 0);
        if let Some([t, r, z]) = s.boost {
            setzen(t, f.boost_text, 0);
            setzen(r, f.boost, 0);
            setzen(z, f.boost_zahl, 0);
        }
        if let Some(t) = s.testton {
            setzen(t, f.testton, 0);
        }
        if let Some([k, w]) = s.mono {
            setzen(k, f.mono, 0);
            setzen(w, f.mono_windows, 0);
        }
        if let Some([t, liste]) = s.ducking {
            setzen(t, f.ducking_text, 0);
            setzen(liste, f.ducking, 4 * zeile);
            let breit = messen(hwnd, schrift, &steuerung::ducking_stufen())
                .iter()
                .map(|s| s.cx)
                .max()
                .unwrap_or(0)
                + layout::px(24, dpi);
            let feld = layout::px(f.ducking.b, dpi);
            senden(
                liste,
                CB_SETDROPPEDWIDTH,
                breit.clamp(feld, 2 * feld) as usize,
                0,
            );
        }
        setzen(s.windows, f.windows, 0);
        // Aufgeklappte Liste so breit wie der längste Name, höchstens doppelte Feldbreite
        let namen: Vec<&str> = self.geraete.iter().map(|g| g.name.as_str()).collect();
        let breit = messen(hwnd, schrift, &namen)
            .iter()
            .map(|s| s.cx)
            .max()
            .unwrap_or(0)
            + layout::px(24, dpi);
        let feld = layout::px(f.geraet.b, dpi);
        senden(
            s.geraet,
            CB_SETDROPPEDWIDTH,
            breit.clamp(feld, 2 * feld) as usize,
            0,
        );
    }
}

/// Steuerelemente einer Mixer-Zeile.
struct MixerSteuer {
    name: HWND,
    regler: HWND,
    zahl: HWND,
    stumm: HWND,
}

/// Lautstärkemixer je App (ab 0.1.9). Die Zeilen werden bei Bedarf angelegt und nie
/// zerstört, nur verborgen (höchstens `MIXER_HOECHSTENS`).
struct MixerAnzeige {
    titel: HWND,
    /// „Keine App …“ bzw. „+ N weitere …“
    rest: HWND,
    zeilen: Vec<MixerSteuer>,
    /// geöffneter Mixer des gewählten Ausgabegeräts
    quelle: Option<Mixer>,
    apps: Vec<App>,
    /// Öffnen scheiterte für dieses Gerät (Fehler nur einmal melden)
    gescheitert: Option<String>,
}

impl MixerAnzeige {
    fn alle(&self) -> Vec<HWND> {
        let mut v = vec![self.titel, self.rest];
        for z in &self.zeilen {
            v.extend([z.name, z.regler, z.zahl, z.stumm]);
        }
        v
    }

    fn kaestchen(&self) -> Vec<HWND> {
        self.zeilen.iter().map(|z| z.stumm).collect()
    }

    /// Felder setzen; `platz` None: Mixer verbergen.
    fn anordnen(&self, platz: Option<Rechteck>, m: &Masse, dpi: u32) {
        let f = platz.map(|p| layout::mixer(p, m, self.apps.len()));
        let sichtbar = f
            .as_ref()
            .map_or(0, |f| f.zeilen.len().min(self.zeilen.len()));
        zeigen(self.titel, f.is_some());
        let rest = mixer::rest_text(self.apps.len(), sichtbar);
        text_setzen(self.rest, &rest);
        zeigen(self.rest, f.is_some() && !rest.is_empty());
        if let Some(f) = &f {
            setzen_dip(self.titel, f.titel, dpi);
            setzen_dip(self.rest, f.rest, dpi);
        }
        for (i, z) in self.zeilen.iter().enumerate() {
            let an = i < sichtbar;
            if let (true, Some(f)) = (an, &f) {
                let r = f.zeilen[i];
                setzen_dip(z.name, r.name, dpi);
                setzen_dip(z.regler, r.regler, dpi);
                setzen_dip(z.zahl, r.zahl, dpi);
                setzen_dip(z.stumm, r.stumm, dpi);
            }
            for h in [z.name, z.regler, z.zahl, z.stumm] {
                zeigen(h, an);
            }
        }
    }

    /// Werte der Zeilen anzeigen; `alt`: vorher angezeigte Apps (nur Geändertes setzen).
    fn werte(&self, u: &Umgebung, alt: Option<&[App]>) {
        // SICHER: Aufruf ohne Zeiger.
        let gezogen = unsafe { GetCapture() };
        for (i, (z, a)) in self.zeilen.iter().zip(&self.apps).enumerate() {
            let vorher = alt.and_then(|v| v.get(i));
            if vorher.is_none() {
                text_setzen(z.name, &a.name);
                // Bildschirmleser: sonst heißen alle Regler nur nach der App, alle Kästchen „Stumm“
                zugang::name(z.regler, &txf("Lautstärke {}", "Volume {}", &[&a.name]));
                zugang::name(z.stumm, &txf("Stumm {}", "Mute {}", &[&a.name]));
                let tipp = if a.prozess == 0 {
                    a.name.clone()
                } else {
                    txf("{} – Prozess {}", "{} – process {}", &[&a.name, &a.prozess])
                };
                u.tipp_setzen(z.name, &tipp);
            }
            let proz = ausgabe::prozent(a.lautstaerke);
            if vorher.is_none_or(|v| ausgabe::prozent(v.lautstaerke) != proz) {
                if gezogen != z.regler {
                    senden(z.regler, TBM_SETPOS, 1, proz as isize);
                }
                text_setzen(z.zahl, &proz.to_string());
            }
            if vorher.is_none_or(|v| v.stumm != a.stumm) {
                let c = if a.stumm { BST_CHECKED.0 as usize } else { 0 };
                senden(z.stumm, BM_SETCHECK, c, 0);
            }
        }
    }
}

/// Eine Zeile der Kamera-Regler: je nach Art sind Regler, Wert und Auto sichtbar, oder der
/// Schalter, oder die Auswahl (ab 0.2.4).
struct KameraZeile {
    name: HWND,
    regler: HWND,
    zahl: HWND,
    auto: HWND,
    schalter: HWND,
    auswahl: HWND,
}

impl KameraZeile {
    fn alle(&self) -> [HWND; 6] {
        [
            self.name,
            self.regler,
            self.zahl,
            self.auto,
            self.schalter,
            self.auswahl,
        ]
    }
}

/// Kamera-Bereich (ab 0.2.1).
struct KameraAnzeige {
    titel: HWND,
    geraet_text: HWND,
    geraet: HWND,
    /// Vorschau (`SS_OWNERDRAW`, gemalt in `vorschau_malen`)
    bild: HWND,
    status: HWND,
    anhalten: HWND,
    windows: HWND,
    /// „Für alle Apps speichern“ und „↺“ (Frame Server, ab 0.3.1)
    standard: HWND,
    entfernen: HWND,
    /// „⤢ Groß“ (ab 0.4.2)
    gross: HWND,
    /// Ein Auftrag an den Frame Server läuft (Knöpfe gesperrt)
    speichert: bool,
    /// Name und symbolischer Link je Kamera (Reihenfolge von Windows)
    liste: Vec<(String, String)>,
    /// Liste wurde mindestens einmal gelesen
    geladen: bool,
    /// Symbolischer Link der gewählten Kamera
    gewaehlt: Option<String>,
    vorschau: Option<Vorschau>,
    /// Vom Benutzer angehalten (Knopf)
    angehalten: bool,
    /// Vorschau ist für diese Kamera gescheitert: kein neuer Versuch, bis eine andere Kamera
    /// gewählt, der Knopf gedrückt oder das Fenster wieder sichtbar wird
    gescheitert: Option<String>,
    /// HRESULT des letzten Fehlers (Zugriff verweigert: Knopf öffnet den Datenschutz)
    fehler_code: u32,
    /// Seitenverhältnis des laufenden Bildes (0, 0: noch keines, Layout nimmt 16:9)
    seiten: Cell<(u32, u32)>,
    /// Statuszeile zeigt schon Format und Bildrate der laufenden Vorschau
    status_gezeigt: bool,
    /// Zeilen der Regler (so viele wie `regler::zeilen`, angelegt beim Start)
    zeilen: Vec<KameraZeile>,
    /// Knopf „Weitere Regler“ / „Weniger Regler“ (ab 0.2.4)
    weitere_knopf: HWND,
    /// Weitere Regler aufgeklappt
    aufgeklappt: bool,
    /// Regler der Kamera mit dem zuletzt gemeldeten Stand (Zeile i = `stand[i]`)
    stand: Vec<Info>,
    /// Kamera, zu der `stand` gehört
    stand_link: Option<String>,
}

impl KameraAnzeige {
    fn alle(&self) -> Vec<HWND> {
        let mut v = vec![
            self.titel,
            self.geraet_text,
            self.geraet,
            self.bild,
            self.status,
            self.weitere_knopf,
            self.anhalten,
            self.windows,
            self.standard,
            self.entfernen,
        ];
        for z in &self.zeilen {
            v.extend(z.alle());
        }
        v
    }

    fn kaestchen(&self) -> Vec<HWND> {
        self.zeilen
            .iter()
            .flat_map(|z| [z.auto, z.schalter])
            .collect()
    }

    fn listen(&self) -> Vec<HWND> {
        let mut v = vec![self.geraet];
        v.extend(self.zeilen.iter().map(|z| z.auswahl));
        v
    }

    /// Hauptregler und weitere Regler der gemeldeten Liste.
    fn anzahl(&self) -> (usize, usize) {
        let haupt = self.stand.iter().filter(|i| i.ist_haupt()).count();
        (haupt, self.stand.len() - haupt)
    }

    /// Regler neu einrichten (Name, Bereich, Einträge) für die gemeldete Liste.
    fn regler_einrichten(&self, u: &Umgebung) {
        for (z, i) in self.zeilen.iter().zip(&self.stand) {
            let n = i.regler.anzeige_name();
            text_setzen(z.name, n);
            // Bildschirmleser: Schalter und Auswahl haben keine Beschriftung direkt davor
            zugang::name(z.regler, n);
            zugang::name(z.auswahl, n);
            zugang::name(z.schalter, &txf("{} ein", "{} on", &[&n]));
            zugang::name(z.auto, &txf("{} automatisch", "{} automatic", &[&n]));
            match i.art() {
                Art::Regler => {
                    senden(z.regler, TBM_SETRANGEMIN, 0, 0);
                    senden(z.regler, TBM_SETRANGEMAX, 1, i.stellungen() as isize);
                    senden(z.regler, TBM_SETPAGESIZE, 0, i.seite() as isize);
                    let extra = regler::hinweis(i.regler.schluessel);
                    u.tipp_setzen(
                        z.regler,
                        &txf(
                            "{}: {} bis {}, Standard {} (Doppelklick stellt ihn ein).{}",
                            "{}: {} to {}, default {} (double-click sets it).{}",
                            &[
                                &n,
                                &i.anzeige(i.min),
                                &i.anzeige(i.max),
                                &i.anzeige(i.standard),
                                &extra,
                            ],
                        ),
                    );
                }
                Art::Schalter => {}
                Art::Auswahl => {
                    senden(z.auswahl, CB_RESETCONTENT, 0, 0);
                    for (_, t) in i.auswahl() {
                        let t = hs(&t);
                        senden(z.auswahl, CB_ADDSTRING, 0, t.as_ptr() as isize);
                    }
                    if i.regler.schluessel == "netzfrequenz" {
                        u.tipp_setzen(
                            z.auswahl,
                            tx(
                                "Frequenz des Stromnetzes. In Europa 50 Hz, sonst flimmert das \
                                 Bild unter Lampen.",
                                "Frequency of the mains power. 50 Hz in Europe, otherwise the \
                                 picture flickers under lamps.",
                            ),
                        );
                    } else {
                        let extra = regler::hinweis(i.regler.schluessel);
                        u.tipp_setzen(z.auswahl, &format!("{n}:{extra}"));
                    }
                }
            }
        }
    }

    /// Werte, Auto und gesperrt/frei anzeigen. Regler, die gerade gezogen werden, bleiben.
    fn regler_anzeigen(&self) {
        let laeuft = self.vorschau.is_some();
        // SICHER: Aufruf ohne Zeiger.
        let gezogen = unsafe { GetCapture() };
        let haken = |an: bool| if an { BST_CHECKED.0 as usize } else { 0 };
        for (z, i) in self.zeilen.iter().zip(&self.stand) {
            let frei = laeuft;
            match i.art() {
                Art::Regler => {
                    if z.regler != gezogen {
                        senden(z.regler, TBM_SETPOS, 1, i.stellung(i.wert) as isize);
                    }
                    text_setzen(z.zahl, &i.anzeige(i.wert));
                    senden(z.auto, BM_SETCHECK, haken(i.auto), 0);
                    aktiv_setzen(z.regler, frei && !i.auto);
                    aktiv_setzen(z.auto, frei && i.auto_moeglich);
                    aktiv_setzen(z.zahl, frei);
                }
                Art::Schalter => {
                    senden(z.schalter, BM_SETCHECK, haken(i.wert != 0), 0);
                    aktiv_setzen(z.schalter, frei);
                }
                Art::Auswahl => {
                    let pos = i.auswahl().iter().position(|(w, _)| *w == i.wert);
                    senden(z.auswahl, CB_SETCURSEL, pos.unwrap_or(usize::MAX), 0);
                    aktiv_setzen(z.auswahl, frei);
                }
            }
            aktiv_setzen(z.name, frei);
        }
    }

    /// WM_REGLER: neuer Stand vom Thread. Ergebnis: andere Regler (Layout neu).
    fn regler_da(&mut self, u: &Umgebung, nummer: usize) -> bool {
        let Some(v) = &self.vorschau else {
            return false;
        };
        if v.nummer() != nummer {
            return false;
        }
        if let Some(f) = v.regler_fehler() {
            u.hinweis(&txf("Kamera-Regler: {}", "Camera controls: {}", &[&f]));
        }
        let mut neu = v.regler();
        neu.truncate(self.zeilen.len());
        let anders = !regler::gleiche_regler(&self.stand, &neu);
        self.stand = neu;
        self.stand_link = Some(v.link().to_string());
        if anders {
            self.regler_einrichten(u);
            // Knopf „Für alle Apps speichern“ braucht Regler (knopf zeigt auch die Regler an)
            self.knopf();
        } else {
            self.regler_anzeigen();
        }
        anders
    }

    /// Schieberegler bewegt. Ergebnis: gehört zur Kamera.
    fn regler_bewegt(&mut self, h: HWND) -> bool {
        let Some(n) = self.zeilen.iter().position(|z| z.regler == h) else {
            return false;
        };
        let pos = senden(h, TBM_GETPOS, 0, 0) as i32;
        if let (Some(i), Some(v)) = (self.stand.get_mut(n), &self.vorschau) {
            i.wert = i.wert_zu(pos);
            text_setzen(self.zeilen[n].zahl, &i.anzeige(i.wert));
            v.befehl(Befehl::Wert(n, i.wert));
        }
        // Zoom gibt Schwenken und Neigen frei oder sperrt sie
        self.regler_anzeigen();
        true
    }

    /// Kästchen „Auto“ der Zeile n.
    fn auto_umgeschaltet(&mut self, n: usize) {
        let Some(z) = self.zeilen.get(n) else { return };
        let an = senden(z.auto, BM_GETCHECK, 0, 0) == BST_CHECKED.0 as isize;
        if let (Some(i), Some(v)) = (self.stand.get_mut(n), &self.vorschau) {
            i.auto = an;
            v.befehl(Befehl::Auto(n, an));
        }
        self.regler_anzeigen();
    }

    /// Schalter (Gegenlicht, Farbe ein) der Zeile n.
    fn schalter_umgeschaltet(&mut self, n: usize) {
        let Some(z) = self.zeilen.get(n) else { return };
        let an = senden(z.schalter, BM_GETCHECK, 0, 0) == BST_CHECKED.0 as isize;
        if let (Some(i), Some(v)) = (self.stand.get_mut(n), &self.vorschau) {
            i.wert = i32::from(an);
            v.befehl(Befehl::Wert(n, i.wert));
        }
        self.regler_anzeigen();
    }

    /// Auswahl (Netzfrequenz) der Zeile n.
    fn auswahl_geaendert(&mut self, n: usize) {
        let Some(z) = self.zeilen.get(n) else { return };
        let pos = senden(z.auswahl, CB_GETCURSEL, 0, 0);
        if let (Some(i), Some(v)) = (self.stand.get_mut(n), &self.vorschau)
            && let Some((w, _)) = usize::try_from(pos)
                .ok()
                .and_then(|p| i.auswahl().get(p).cloned())
        {
            i.wert = w;
            v.befehl(Befehl::Wert(n, w));
        }
        self.regler_anzeigen();
    }

    /// Doppelklick auf einen Regler: Standardwert.
    fn standard(&mut self, h: HWND) {
        let Some(n) = self.zeilen.iter().position(|z| z.regler == h) else {
            return;
        };
        if let (Some(i), Some(v)) = (self.stand.get_mut(n), &self.vorschau) {
            if i.auto {
                return;
            }
            i.wert = i.standard;
            v.befehl(Befehl::Standard(n));
        }
        self.regler_anzeigen();
    }

    fn status(&self, u: &Umgebung, t: &str) {
        text_setzen(self.status, t);
        u.tipp_setzen(self.status, t);
    }

    fn anordnen(&self, u: &Umgebung, f: &KameraFelder, zeile: i32, dpi: u32) {
        setzen_dip(self.titel, f.titel, dpi);
        setzen_dip(self.geraet_text, f.geraet_text, dpi);
        // Auswahlliste: Höhe schließt die aufgeklappte Liste ein
        let mut g = f.geraet;
        g.h += 8 * zeile;
        setzen_dip(self.geraet, g, dpi);
        setzen_dip(self.bild, f.bild, dpi);
        zeigen(self.bild, f.bild.h > 0);
        setzen_dip(self.status, f.status, dpi);
        setzen_dip(self.anhalten, f.anhalten, dpi);
        setzen_dip(self.windows, f.windows, dpi);
        setzen_dip(self.standard, f.standard, dpi);
        setzen_dip(self.entfernen, f.entfernen, dpi);
        setzen_dip(self.gross, f.gross, dpi);
        // Knopf „Weitere Regler“
        let (_, weitere) = self.anzahl();
        let knopf = f.weitere_knopf.b > 0;
        if knopf {
            setzen_dip(self.weitere_knopf, f.weitere_knopf, dpi);
            let fehlen = weitere - f.weitere_gezeigt;
            if self.aufgeklappt {
                text_setzen(
                    self.weitere_knopf,
                    tx("▾ Weniger Regler", "▾ Fewer controls"),
                );
                u.tipp_setzen(
                    self.weitere_knopf,
                    &if fehlen > 0 {
                        txf(
                            "{} weitere Regler passen nicht hinein: Fenster höher ziehen.",
                            "{} more controls do not fit: make the window taller.",
                            &[&fehlen],
                        )
                    } else {
                        tx(
                            "Nur die wichtigsten Regler zeigen.",
                            "Show only the main controls.",
                        )
                        .to_string()
                    },
                );
            } else {
                text_setzen(
                    self.weitere_knopf,
                    &txf("▸ Weitere Regler ({})", "▸ More controls ({})", &[&weitere]),
                );
                u.tipp_setzen(
                    self.weitere_knopf,
                    tx(
                        "Sättigung, Schärfe, Gegenlicht, Netzfrequenz, Zoom … (soweit die Kamera sie hat)",
                        "Saturation, sharpness, backlight, power line frequency, zoom … (if the camera has them)",
                    ),
                );
            }
        }
        zeigen(self.weitere_knopf, knopf);
        for (n, z) in self.zeilen.iter().enumerate() {
            let art = self.stand.get(n).map(Info::art);
            let sichtbar = n < f.regler.len();
            if let Some(r) = f.regler.get(n) {
                setzen_dip(z.name, r.name, dpi);
                setzen_dip(z.regler, r.regler, dpi);
                setzen_dip(z.zahl, r.zahl, dpi);
                setzen_dip(z.auto, r.stumm, dpi);
                // Schalter und Auswahl nehmen den Platz von Regler, Wert und Auto ein
                let breit = Rechteck::neu(
                    r.regler.x,
                    r.regler.y,
                    r.stumm.rechts() - r.regler.x,
                    r.regler.h,
                );
                setzen_dip(z.schalter, breit, dpi);
                let mut liste = breit;
                liste.b = liste.b.min(220);
                liste.h += 4 * zeile;
                setzen_dip(z.auswahl, liste, dpi);
            }
            zeigen(z.name, sichtbar);
            let regler = sichtbar && art == Some(Art::Regler);
            for c in [z.regler, z.zahl, z.auto] {
                zeigen(c, regler);
            }
            zeigen(z.schalter, sichtbar && art == Some(Art::Schalter));
            zeigen(z.auswahl, sichtbar && art == Some(Art::Auswahl));
        }
    }

    /// Kameras neu lesen; die gewählte bleibt, wenn es sie noch gibt.
    fn liste_laden(&mut self, u: &Umgebung) {
        let neu = match kamera::liste() {
            Ok(l) => l,
            Err(e) => {
                self.status(
                    u,
                    &txf(
                        "Kameras nicht lesbar: {}",
                        "Cannot read cameras: {}",
                        &[&fehler(&e)],
                    ),
                );
                Vec::new()
            }
        };
        if self.geladen && neu == self.liste {
            return;
        }
        self.geladen = true;
        self.liste = neu;
        senden(self.geraet, CB_RESETCONTENT, 0, 0);
        for (name, _) in &self.liste {
            let t = hs(name);
            senden(self.geraet, CB_ADDSTRING, 0, t.as_ptr() as isize);
        }
        let index = self
            .gewaehlt
            .as_ref()
            .and_then(|l| self.liste.iter().position(|(_, x)| x == l))
            .or((!self.liste.is_empty()).then_some(0));
        match index {
            Some(i) => {
                senden(self.geraet, CB_SETCURSEL, i, 0);
                self.waehlen(u, i);
            }
            None => {
                self.gewaehlt = None;
                self.vorschau = None;
                u.tipp_setzen(self.geraet, "");
                self.status(u, tx("Keine Kamera gefunden.", "No camera found."));
            }
        }
        aktiv_setzen(self.geraet, !self.liste.is_empty());
    }

    fn waehlen(&mut self, u: &Umgebung, i: usize) {
        let Some((name, link)) = self.liste.get(i) else {
            return;
        };
        u.tipp_setzen(self.geraet, name);
        if self.gewaehlt.as_ref() != Some(link) {
            self.gewaehlt = Some(link.clone());
            self.gescheitert = None;
        }
    }

    /// Knopf „Vorschau anhalten“ bzw. „Vorschau starten“.
    fn umschalten(&mut self) {
        if self.gescheitert.is_some() && self.gescheitert == self.gewaehlt {
            // nach einem Fehler: noch einmal versuchen
            self.gescheitert = None;
            self.angehalten = false;
        } else {
            self.angehalten = !self.angehalten;
        }
    }

    fn knopf(&self) {
        text_setzen(
            self.anhalten,
            if self.vorschau.is_some() {
                tx("■ Vors&chau anhalten", "■ Stop p&review")
            } else {
                tx("▶ Vors&chau starten", "▶ Start p&review")
            },
        );
        aktiv_setzen(self.anhalten, self.gewaehlt.is_some());
        aktiv_setzen(
            self.standard,
            !self.speichert && self.vorschau.is_some() && !self.stand.is_empty(),
        );
        aktiv_setzen(self.entfernen, !self.speichert && self.gewaehlt.is_some());
        aktiv_setzen(self.gross, self.gewaehlt.is_some());
        self.regler_anzeigen();
    }

    fn neu_malen(&self) {
        // SICHER: eigenes Steuerelement.
        let _ = unsafe { InvalidateRect(Some(self.bild), None, false) };
    }

    /// Vorschau starten oder beenden, je nach Fenster, Knopf und Auswahl (R-04: nur solange das
    /// Hauptfenster oder das große Kamerafenster sichtbar und nicht minimiert ist). `hoechstens`:
    /// größte Bildfläche (`vorschau::HOECHSTENS` oder, mit großem Fenster, `HOECHSTENS_GROSS`);
    /// ändert sie sich, startet die Vorschau mit dem neuen Format neu.
    /// Ergebnis: die Regler-Zeilen haben sich geändert (Layout neu).
    fn nachfuehren(&mut self, u: &Umgebung, sichtbar: bool, hoechstens: u64) -> bool {
        if !sichtbar {
            // wieder sichtbar: gescheiterte Kamera noch einmal versuchen
            self.gescheitert = None;
        }
        // Während eines Auftrags an den Frame Server ist die Kamera frei (W-42a, ab 0.3.3)
        let soll = sichtbar
            && !self.speichert
            && !self.angehalten
            && self.gewaehlt.is_some()
            && self.gescheitert != self.gewaehlt;
        if !soll {
            if self.vorschau.take().is_some() && self.angehalten {
                self.status(
                    u,
                    tx(
                        "Vorschau angehalten – die Kamera ist frei.",
                        "Preview stopped – the camera is free.",
                    ),
                );
            }
        } else if self.vorschau.as_ref().map(|v| (v.link(), v.hoechstens()))
            != self.gewaehlt.as_deref().map(|l| (l, hoechstens))
            && let Some(link) = &self.gewaehlt
        {
            // Dieselbe Kamera mit anderem Format: erst die alte Vorschau beenden und die neue kurz
            // warten lassen, bis die Kamera frei ist (die Wache gibt sie binnen 200 ms frei)
            let warten = if self.vorschau.as_ref().map(Vorschau::link) == Some(link.as_str()) {
                std::time::Duration::from_millis(500)
            } else {
                std::time::Duration::ZERO
            };
            self.vorschau = None;
            self.vorschau = Some(Vorschau::starten(link, u.hwnd, hoechstens, warten));
            self.status_gezeigt = false;
            self.status(u, tx("Kamera wird gestartet …", "Starting camera …"));
        }
        // Regler einer anderen (oder keiner) Kamera ausblenden
        let weg = !self.stand.is_empty() && self.stand_link != self.gewaehlt;
        if weg {
            self.stand.clear();
            self.stand_link = None;
        }
        self.neu_malen();
        self.knopf();
        weg
    }

    /// WM_BILD: neues Bild malen. Ergebnis: Seitenverhältnis hat sich geändert (Layout neu).
    fn bild_da(&mut self, u: &Umgebung, nummer: usize) -> bool {
        let Some(v) = &self.vorschau else {
            return false;
        };
        if v.nummer() != nummer {
            return false;
        }
        v.abgeholt();
        let mut neu = false;
        if !self.status_gezeigt
            && let Some(t) = v.typ()
        {
            self.status_gezeigt = true;
            self.fehler_code = 0;
            let grad = v.drehung();
            self.status(u, &vorschau::status_text(&t, grad));
            // gedreht (90°, 270°): Hochformat, die Vorschau wird höher (ab 0.2.7)
            let seiten = vorschau::gedreht(t.b, t.h, grad);
            if self.seiten.get() != seiten {
                self.seiten.set(seiten);
                neu = true;
            }
        }
        self.neu_malen();
        neu
    }

    /// WM_VORSCHAU_ENDE: Vorschau ist von selbst beendet (Fehler, Kamera getrennt).
    fn ende(&mut self, u: &Umgebung, nummer: usize, mit_fehler: bool) {
        if self.vorschau.as_ref().map(Vorschau::nummer) != Some(nummer) {
            return;
        }
        let Some(v) = self.vorschau.take() else {
            return;
        };
        self.gescheitert = Some(v.link().to_string());
        if mit_fehler {
            let (text, code) = v.fehler();
            self.fehler_code = code;
            if code == vorschau::NICHT_GEFUNDEN && super::system::vom_netz() {
                // kurze Zeile, ganzer Hinweis im Tooltip (W-43)
                self.status(u, vorschau::vom_netz_kurz());
                u.tipp_setzen(self.status, vorschau::vom_netz());
            } else {
                let t = vorschau::fehlertext(code)
                    .map(str::to_string)
                    .unwrap_or_else(|| {
                        txf(
                            "Vorschau nicht möglich: {}",
                            "Preview not possible: {}",
                            &[&text],
                        )
                    });
                self.status(u, &t);
            }
        } else {
            self.status(u, tx("Vorschau beendet.", "Preview ended."));
        }
        self.neu_malen();
        self.knopf();
    }

    /// Text in der leeren Vorschau.
    fn leer_text(&self) -> &'static str {
        if self.gewaehlt.is_none() {
            tx("Keine Kamera", "No camera")
        } else if self.vorschau.is_some() {
            ""
        } else if self.angehalten {
            tx("Vorschau angehalten", "Preview stopped")
        } else {
            tx("Keine Vorschau", "No preview")
        }
    }

    /// Name der gewählten Kamera (für Rückfragen).
    fn name(&self) -> Option<String> {
        let l = self.gewaehlt.as_ref()?;
        self.liste
            .iter()
            .find(|(_, x)| x == l)
            .map(|(n, _)| n.clone())
    }

    /// Auftrag an den Frame Server in einem eigenen Thread (COM im MTA wie beim Befehl
    /// `kamera-standard`); das Ergebnis kommt als `WM_FRAME_SERVER`. `speichern`: jetzige Werte
    /// für alle Apps speichern, sonst alle gespeicherten entfernen.
    fn frame_server(&mut self, u: &Umgebung, hwnd: HWND, speichern: bool) {
        let Some(link) = self.gewaehlt.clone() else {
            return;
        };
        let vorgaben = regler::vorgaben(&self.stand);
        if speichern && (vorgaben.is_empty() || self.stand_link.as_ref() != Some(&link)) {
            return;
        }
        let name = self.name().unwrap_or_default();
        self.speichert = true;
        self.knopf();
        self.status(
            u,
            if speichern {
                tx(
                    "Vorschau kurz angehalten: Windows fragt nach Administratorrechten zum Speichern …",
                    "Preview paused: Windows asks for administrator rights to save …",
                )
            } else {
                tx(
                    "Vorschau kurz angehalten: Windows fragt nach Administratorrechten zum Entfernen …",
                    "Preview paused: Windows asks for administrator rights to remove …",
                )
            },
        );
        let ziel = hwnd.0 as isize;
        let gestartet = std::thread::Builder::new()
            .name("somika-frame-server".into())
            .spawn(move || {
                // Bei offener Kamera lehnt der Frame Server mit „Zugriff verweigert“ ab (W-42a):
                // erst warten, bis die angehaltene Vorschau sie freigegeben hat (Wache: 200 ms)
                std::thread::sleep(std::time::Duration::from_millis(1000));
                // Windows speichert Kamera-Standardwerte nur mit Administratorrechten (W-42b):
                // genau diese eine Aktion als `somika --admin …` mit UAC-Abfrage (R-03)
                let (auftrag, anzahl) = if speichern {
                    (admin::auftrag(&link, &vorgaben), vorgaben.len())
                } else {
                    (admin::Auftrag::Entfernen { link }, 0)
                };
                let ergebnis =
                    super::com::Com::starten_sta().and_then(|_com| super::admin::starten(&auftrag));
                let text = match ergebnis {
                    Ok(code) => admin::ergebnis_text(&name, anzahl, code),
                    Err(e) => txf(
                        "{}: nicht gespeichert ({})",
                        "{}: not saved ({})",
                        &[&name, &fehler(&e)],
                    ),
                };
                let p = Box::into_raw(Box::new(text));
                let hwnd = HWND(ziel as *mut core::ffi::c_void);
                // SICHER: Nachricht an das Fenster; der Zeiger stammt aus `Box::into_raw` und
                // wird dort mit `Box::from_raw` übernommen. Geht die Nachricht nicht hinaus,
                // gehört er noch hier und wird freigegeben.
                if unsafe {
                    PostMessageW(Some(hwnd), WM_FRAME_SERVER, WPARAM(0), LPARAM(p as isize))
                }
                .is_err()
                {
                    // SICHER: siehe oben, der Zeiger ging nicht hinaus.
                    drop(unsafe { Box::from_raw(p) });
                }
            });
        if gestartet.is_err() {
            self.speichert = false;
            self.knopf();
            self.status(
                u,
                tx(
                    "Frame Server: Thread nicht gestartet.",
                    "Frame Server: thread not started.",
                ),
            );
        }
    }

    /// `WM_FRAME_SERVER`: Auftrag fertig. Das Ergebnis steht in der Hinweiszeile (die Statuszeile
    /// zeigt gleich wieder die Vorschau); danach startet der Aufrufer die Vorschau neu.
    fn frame_server_fertig(&mut self, u: &Umgebung, text: &str) {
        self.speichert = false;
        u.hinweis(text);
    }

    /// Kamera-Einstellungen von Windows; nach „Zugriff verweigert“ den Datenschutz.
    fn windows_oeffnen(&self, hwnd: HWND) {
        if self.fehler_code == ZUGRIFF_VERWEIGERT {
            einstellungen_oeffnen(hwnd, w!("ms-settings:privacy-webcam"));
        } else {
            einstellungen_oeffnen(hwnd, w!("ms-settings:camera"));
        }
    }
}

struct Zustand {
    hwnd: HWND,
    dpi: u32,
    schrift: HFONT,
    masse: Masse,
    aus: Bereich,
    ein: Bereich,
    kamera: KameraAnzeige,
    /// Media Foundation für die Kameraliste im Fenster-Thread (None: Start gescheitert)
    _mf: Option<MediaFoundation>,
    /// Maße der Kamera-Regler (gemessen mit der Schrift)
    regler_masse: ReglerMasse,
    hinweis: HWND,
    takt: u32,
    /// Benachrichtigungen von Windows (None: Anmeldung gescheitert, dann Nachlesen im Takt).
    geraete_melder: Option<GeraeteAnmeldung>,
    /// Hell, dunkel oder Hochkontrast
    modus: Modus,
    /// Testton spielt gerade (Knopf gesperrt)
    testton_laeuft: bool,
    /// „Mikrofon anhören“ läuft: Strom, Mikrofon-ID, Ausgabe-ID
    anhoeren: Option<(Anhoeren, String, String)>,
    /// Tooltip-Fenster (voller Gerätename, volles Format)
    tipp: Option<HWND>,
    /// Fenster ist minimiert (dann misst die Pegelanzeige nicht)
    minimiert: bool,
    /// Lautstärkemixer je App
    mixer: MixerAnzeige,
    /// Knöpfe der Fußzeile: Sprache, Zurücksetzen…, Über somika
    fuss: [HWND; 3],
    /// Gewählte Sprache aus `somika.ini` (`None` oder `"auto"` = Windows-Sprache)
    sprache_wahl: Option<String>,
    /// Programmversion (für den Info-Dialog)
    version: String,
    /// Nach „Zurücksetzen“: Lage beim Schließen nicht speichern (bis zum nächsten Start)
    nicht_speichern: bool,
    /// Lage im Normalzustand (nicht maximiert, nicht minimiert), Bildschirm-Pixel
    normal: Cell<RECT>,
    maximiert: Cell<bool>,
    /// Großes Kamerafenster, wenn offen (ab 0.4.2)
    gross: Option<HWND>,
    /// Bildlauf (ab 0.4.3): Stellung und größte Stellung in Pixeln (0: keine Bildlaufleiste)
    bildlauf: Cell<i32>,
    bildlauf_max: Cell<i32>,
    /// Seine Einstellungen (aus `somika.ini`, beim Schließen aktualisiert)
    kamerafenster: einstellungen::Kamerafenster,
}

impl Zustand {
    fn u(&self) -> Umgebung {
        Umgebung {
            hwnd: self.hwnd,
            tipp: self.tipp,
            hinweis: self.hinweis,
            melder: self.geraete_melder.is_some(),
        }
    }

    /// Knöpfe außerhalb der Audio-Bereiche (Fußzeile, Kamera)
    fn knoepfe(&self) -> Vec<HWND> {
        let mut v = self.fuss.to_vec();
        v.extend([
            self.kamera.anhalten,
            self.kamera.windows,
            self.kamera.weitere_knopf,
            self.kamera.standard,
            self.kamera.entfernen,
            self.kamera.gross,
        ]);
        v
    }

    fn alle(&self) -> Vec<HWND> {
        let mut v = self.aus.f.alle();
        v.extend(self.ein.f.alle());
        v.extend(self.kamera.alle());
        v.push(self.hinweis);
        v.extend(self.fuss);
        v.extend(self.mixer.alle());
        v
    }

    fn masse_berechnen(&mut self) {
        let dpi = self.dpi;
        let mut texte: Vec<&str> = beschriftungen().to_vec();
        texte.extend([
            "100",
            tx("Stumm", "Mute"),
            tx("Als Standard", "Set as default"),
            tx("In Windows öffnen", "Open in Windows"),
            "Ag",
            tx("■ Anhören beenden", "■ Stop listening"),
            tx("In Windows umschalten", "Switch in Windows"),
            tx("Monoaudio", "Mono audio"),
            tx("▶ Vorschau starten", "▶ Start preview"),
        ]);
        let regler_texte = [
            tx("Helligkeit", "Brightness"),
            tx("Kontrast", "Contrast"),
            tx("Weißabgleich", "White balance"),
            tx("Belichtung", "Exposure"),
            tx("Fokus", "Focus"),
            tx("Sättigung", "Saturation"),
            tx("Verstärkung", "Gain"),
            tx("Netzfrequenz", "Power line freq."),
            tx("Schwenken", "Backlight"),
            tx("Farbe ein", "Color on"),
            "7500 K",
            "1/2048 s",
            tx("Auto", "Auto"),
        ];
        let rg = messen(self.hwnd, self.schrift, &regler_texte);
        let g = messen(self.hwnd, self.schrift, &texte);
        let d = |px: i32| layout::dip(px, dpi);
        let n = beschriftungen().len();
        let beschriftung = g[..n].iter().map(|s| d(s.cx)).max().unwrap_or(60) + 8;
        self.masse = Masse {
            zeile: layout::zeilenhoehe(d(g[n + 4].cy)),
            beschriftung: beschriftung.max(64),
            zahl: (d(g[n].cx) + 6).clamp(28, 64),
            stumm: d(g[n + 1].cx) + 26,
            knopf: d(g[n + 2]
                .cx
                .max(g[n + 3].cx)
                .max(g[n + 5].cx)
                .max(g[n + 6].cx)
                .max(g[n + 8].cx))
                + 24,
            kaestchen: d(g[n + 7].cx) + 26,
        };
        self.regler_masse = ReglerMasse {
            anzahl: 0,
            weitere: 0,
            knopf: false,
            beschriftung: rg[..10].iter().map(|s| d(s.cx)).max().unwrap_or(60) + 8,
            zahl: d(rg[10].cx.max(rg[11].cx)) + 6,
            auto: d(rg[12].cx) + 26,
        };
    }

    fn schrift_setzen(&mut self) {
        let neu = schrift_fuer(self.dpi);
        for h in self.alle() {
            senden(h, WM_SETFONT, neu.0 as usize, 1);
        }
        if !self.schrift.is_invalid() {
            // SICHER: alte Schrift wird von keinem Steuerelement mehr benutzt.
            let _ = unsafe { DeleteObject(HGDIOBJ(self.schrift.0)) };
        }
        self.schrift = neu;
        self.masse_berechnen();
    }

    fn layout(&self) {
        let mut rc = RECT::default();
        // Minimiert (Fläche 0): nichts anordnen, sonst stünde der Bildlauf auf der ganzen Höhe
        // SICHER: Zeiger auf lokale Struktur.
        if unsafe { GetClientRect(self.hwnd, &mut rc) }.is_err() || rc.bottom <= 0 || rc.right <= 0
        {
            return;
        }
        let dpi = self.dpi;
        let (b, h) = (layout::dip(rc.right, dpi), layout::dip(rc.bottom, dpi));
        let m = &self.masse;
        let (haupt, weitere) = self.kamera.anzahl();
        let rm = ReglerMasse {
            anzahl: haupt,
            weitere: if self.kamera.aufgeklappt { weitere } else { 0 },
            knopf: weitere > 0,
            ..self.regler_masse
        };
        // Bildlauf (ab 0.4.3, M5-2): Braucht der Inhalt mehr Höhe als das Fenster hat, wird er so
        // hoch angeordnet, wie er es braucht, und rechts erscheint eine Bildlaufleiste. Ob sie
        // nötig ist, entscheidet die Breite mit Leiste (die Leiste macht das Fenster schmaler;
        // so springt sie nicht hin und her).
        let apps = self.mixer.apps.len().min(MIXER_HOECHSTENS);
        let noetig = layout::bedarf(b, m.zeile, &rm, apps);
        // SICHER: Aufruf ohne Zeiger.
        let leiste_dip = layout::dip(unsafe { GetSystemMetricsForDpi(SM_CXVSCROLL, dpi) }, dpi);
        let entscheidet = if self.bildlauf_max.get() > 0 {
            noetig
        } else {
            layout::bedarf(b - leiste_dip, m.zeile, &rm, apps)
        };
        let hv = if entscheidet > h { noetig.max(h) } else { h };
        let max = (layout::px(hv, dpi) - rc.bottom).max(0);
        let stellung = self.bildlauf.get().clamp(0, max);
        self.bildlauf.set(stellung);
        self.bildlauf_max.set(max);
        VERSATZ.store(stellung, Ordering::Relaxed);
        let si = SCROLLINFO {
            cbSize: core::mem::size_of::<SCROLLINFO>() as u32,
            fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
            nMin: 0,
            nMax: if max > 0 { layout::px(hv, dpi) - 1 } else { 0 },
            nPage: rc.bottom.max(0) as u32 + u32::from(max == 0),
            nPos: stellung,
            nTrackPos: 0,
        };
        // SICHER: eigenes Fenster, Zeiger auf lokale Struktur mit gesetzter Größe. Ändert sich
        // dadurch die Breite, kommt WM_SIZE (Zustand ausgeliehen: als WM_LAYOUT nachgereicht).
        unsafe { SetScrollInfo(self.hwnd, SB_VERT, &si, true) };
        let ber = layout::bereiche_mixer(
            b,
            hv,
            m.zeile,
            layout::audio_hoehe(m.zeile),
            layout::mixer_hoehe(m.zeile, apps),
        );
        let fa = layout::audio(ber.ausgabe, m, true);
        let fe = layout::audio(ber.eingabe, m, false);
        self.aus.setzen(&fa, dpi, m.zeile, self.schrift, self.hwnd);
        self.ein.setzen(&fe, dpi, m.zeile, self.schrift, self.hwnd);
        let setzen = |hw: HWND, r: Rechteck| setzen_dip(hw, r, dpi);
        // Höchstens 55 % der sichtbaren Höhe für die Vorschau, nicht der ganzen Bildlauffläche
        let fk = layout::kamera(ber.kamera, m, self.kamera.seiten.get(), h, &rm);
        self.kamera.anordnen(&self.u(), &fk, m.zeile, dpi);
        // Kamerabereich samt Steuerelementen ganz neu malen: dort ändert sich mit der Höhe alles
        let k = ber.kamera;
        let rk = RECT {
            left: layout::px(k.x, dpi),
            top: layout::px(k.y, dpi) - stellung,
            right: layout::px(k.rechts(), dpi),
            bottom: layout::px(k.unten(), dpi) - stellung,
        };
        // SICHER: eigenes Fenster; Zeiger auf lokale Struktur.
        let _ = unsafe {
            RedrawWindow(
                Some(self.hwnd),
                Some(&rk),
                None,
                RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
            )
        };
        let fuss = layout::fuss(ber.hinweis, m.knopf);
        setzen(self.hinweis, fuss.hinweis);
        setzen(self.fuss[0], fuss.sprache);
        setzen(self.fuss[1], fuss.zuruecksetzen);
        setzen(self.fuss[2], fuss.info);
        self.mixer
            .anordnen(layout::mixer_platz(&ber, m.zeile), m, dpi);
    }

    /// Mixer-Zeilen anlegen, bis es `n` gibt (höchstens `MIXER_HOECHSTENS`).
    fn mixer_zeilen_anlegen(&mut self, n: usize) {
        let statik = w!("STATIC");
        let dunkel = self.modus == Modus::Dunkel;
        while self.mixer.zeilen.len() < n.min(MIXER_HOECHSTENS) {
            let id = BASIS_MIXER + self.mixer.zeilen.len() as i32;
            let h = self.hwnd;
            let neu = (|| -> windows::core::Result<MixerSteuer> {
                Ok(MixerSteuer {
                    name: kind(h, statik, "", SS_ZEILE | SS_NOPREFIX | SS_NOTIFY, 0)?,
                    regler: kind(h, TRACKBAR_CLASSW, "", WS_TABSTOP.0 | TBS_NOTICKS, 0)?,
                    zahl: kind(h, statik, "", SS_ZEILE | SS_NOPREFIX | SS_RIGHT, 0)?,
                    stumm: kind(
                        h,
                        w!("BUTTON"),
                        tx("Stumm", "Mute"),
                        WS_TABSTOP.0 | BS_AUTOCHECKBOX as u32,
                        id,
                    )?,
                })
            })();
            let Ok(z) = neu else { return };
            senden(z.regler, TBM_SETRANGEMIN, 0, 0);
            senden(z.regler, TBM_SETRANGEMAX, 1, 100);
            senden(z.regler, TBM_SETPAGESIZE, 0, 10);
            for c in [z.name, z.regler, z.zahl, z.stumm] {
                senden(c, WM_SETFONT, self.schrift.0 as usize, 0);
                zeigen(c, false);
            }
            kaestchen_thema(z.stumm, dunkel);
            if let Some(t) = self.tipp {
                tipp_anmelden(t, self.hwnd, z.name);
            }
            self.mixer.zeilen.push(z);
        }
    }

    /// Sitzungen des gewählten Ausgabegeräts lesen und anzeigen.
    fn mixer_lesen(&mut self) {
        if self.minimiert {
            return;
        }
        let u = self.u();
        let id = self.aus.aktuell.as_ref().map(|(id, _)| id.clone());
        if self.mixer.quelle.as_ref().map(Mixer::id) != id.as_deref() {
            self.mixer.quelle = None;
            if let Some(id) = &id
                && self.mixer.gescheitert.as_ref() != Some(id)
            {
                match Mixer::oeffnen(id) {
                    Ok(m) => {
                        self.mixer.quelle = Some(m);
                        self.mixer.gescheitert = None;
                    }
                    Err(e) => {
                        self.mixer.gescheitert = Some(id.clone());
                        u.hinweis(&txf(
                            "Lautstärkemixer: {}",
                            "Volume mixer: {}",
                            &[&fehler(&e)],
                        ));
                    }
                }
            }
        }
        let neu = match &mut self.mixer.quelle {
            Some(q) => match q.lesen() {
                Ok(a) => a,
                Err(_) => {
                    // Gerät weg: beim nächsten Takt neu öffnen
                    self.mixer.quelle = None;
                    Vec::new()
                }
            },
            None => Vec::new(),
        };
        let alt = core::mem::replace(&mut self.mixer.apps, neu);
        if mixer::gleiche_zeilen(&alt, &self.mixer.apps) {
            self.mixer.werte(&u, Some(&alt));
        } else {
            let n = self.mixer.apps.len();
            self.mixer_zeilen_anlegen(n);
            self.layout();
            self.mixer.werte(&u, None);
        }
    }

    /// Mixer-Regler bewegt. Ergebnis: Regler gehört zum Mixer.
    fn mixer_regler(&mut self, h: HWND) -> bool {
        let Some(i) = self.mixer.zeilen.iter().position(|z| z.regler == h) else {
            return false;
        };
        let pos = senden(h, TBM_GETPOS, 0, 0) as i32;
        let u = self.u();
        if let (Some(q), Some(a)) = (&self.mixer.quelle, self.mixer.apps.get_mut(i)) {
            text_setzen(self.mixer.zeilen[i].zahl, &pos.to_string());
            match q.lautstaerke_setzen(a, ausgabe::skalar(pos)) {
                Ok(()) => a.lautstaerke = ausgabe::skalar(pos),
                Err(e) => u.hinweis(&format!("{}: {}", a.name, fehler(&e))),
            }
        }
        true
    }

    /// Stumm-Kästchen einer Mixer-Zeile.
    fn mixer_stumm(&mut self, i: usize) {
        let Some(z) = self.mixer.zeilen.get(i) else {
            return;
        };
        let an = senden(z.stumm, BM_GETCHECK, 0, 0) == BST_CHECKED.0 as isize;
        let u = self.u();
        if let (Some(q), Some(a)) = (&self.mixer.quelle, self.mixer.apps.get_mut(i)) {
            match q.stumm_setzen(a, an) {
                Ok(()) => a.stumm = an,
                Err(e) => u.hinweis(&format!("{}: {}", a.name, fehler(&e))),
            }
        }
    }

    /// Mixer-Takt ein (Fenster sichtbar) oder aus (minimiert).
    fn mixer_takt(&self) {
        // SICHER: eigenes Fenster und eigener Takt.
        unsafe {
            if self.minimiert {
                let _ = KillTimer(Some(self.hwnd), TAKT_MIXER);
            } else {
                SetTimer(Some(self.hwnd), TAKT_MIXER, TAKT_MIXER_MS, None);
            }
        }
    }

    /// Lage und Maximiert nachführen (bei WM_SIZE, WM_MOVE); minimiert zählt nicht.
    /// Bildlauf auf `neu` Pixel stellen (begrenzt) und alles neu anordnen und malen.
    fn blaettern(&self, neu: i32) {
        let neu = neu.clamp(0, self.bildlauf_max.get());
        if neu == self.bildlauf.get() {
            return;
        }
        self.bildlauf.set(neu);
        self.layout();
        // SICHER: eigenes Fenster.
        let _ = unsafe {
            RedrawWindow(
                Some(self.hwnd),
                None,
                None,
                RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
            )
        };
    }

    /// Eine Zeile Bildlauf in Pixeln.
    fn bildlauf_zeile(&self) -> i32 {
        layout::px(self.masse.zeile + layout::ZEILENABSTAND, self.dpi)
    }

    /// WM_VSCROLL der Bildlaufleiste des Fensters.
    fn bildlauf_befehl(&self, befehl: u32) {
        let zeile = self.bildlauf_zeile();
        let mut rc = RECT::default();
        // SICHER: eigenes Fenster, Zeiger auf lokale Struktur.
        let _ = unsafe { GetClientRect(self.hwnd, &mut rc) };
        let seite = (rc.bottom - zeile).max(zeile);
        let jetzt = self.bildlauf.get();
        let neu = match befehl {
            0 => jetzt - zeile, // SB_LINEUP
            1 => jetzt + zeile, // SB_LINEDOWN
            2 => jetzt - seite, // SB_PAGEUP
            3 => jetzt + seite, // SB_PAGEDOWN
            4 | 5 => {
                // SB_THUMBPOSITION, SB_THUMBTRACK: Stellung des Schiebers
                let mut si = SCROLLINFO {
                    cbSize: core::mem::size_of::<SCROLLINFO>() as u32,
                    fMask: SIF_TRACKPOS,
                    ..Default::default()
                };
                // SICHER: eigenes Fenster, Zeiger auf lokale Struktur mit gesetzter Größe.
                match unsafe { GetScrollInfo(self.hwnd, SB_VERT, &mut si) } {
                    Ok(()) => si.nTrackPos,
                    Err(_) => jetzt,
                }
            }
            6 => 0,                       // SB_TOP
            7 => self.bildlauf_max.get(), // SB_BOTTOM
            _ => jetzt,
        };
        self.blaettern(neu);
    }

    /// Das Feld mit dem Tastaturfokus ganz in den sichtbaren Teil blättern.
    fn fokus_zeigen(&self) {
        if self.bildlauf_max.get() == 0 {
            return;
        }
        // SICHER: Abfragen ohne Zeiger bzw. mit lokalen Strukturen; eigenes Fenster.
        let (oben, unten, hoehe) = unsafe {
            let f = GetFocus();
            if f.is_invalid() || !IsChild(self.hwnd, f).as_bool() {
                return;
            }
            let mut r = RECT::default();
            let mut c = RECT::default();
            if GetWindowRect(f, &mut r).is_err() || GetClientRect(self.hwnd, &mut c).is_err() {
                return;
            }
            let mut p = [
                POINT {
                    x: r.left,
                    y: r.top,
                },
                POINT {
                    x: r.right,
                    y: r.bottom,
                },
            ];
            MapWindowPoints(None, Some(self.hwnd), &mut p);
            (p[0].y, p[1].y, c.bottom)
        };
        self.blaettern(layout::bildlauf_zeigen(
            oben,
            unten,
            hoehe,
            self.bildlauf.get(),
            self.bildlauf_max.get(),
        ));
    }

    fn lage_nachfuehren(&self) {
        // SICHER: Abfragen zum eigenen Fenster, Zeiger auf lokale Struktur.
        unsafe {
            if IsIconic(self.hwnd).as_bool() {
                return;
            }
            let max = IsZoomed(self.hwnd).as_bool();
            self.maximiert.set(max);
            let mut r = RECT::default();
            if !max && GetWindowRect(self.hwnd, &mut r).is_ok() {
                self.normal.set(r);
            }
        }
    }

    fn testton_knopf(&self) {
        if let Some(t) = self.aus.f.testton {
            aktiv_setzen(t, self.aus.aktuell.is_some() && !self.testton_laeuft);
        }
    }

    fn anhoeren_knopf(&self) {
        let Some(k) = self.ein.f.testton else { return };
        let laeuft = self.anhoeren.is_some();
        text_setzen(
            k,
            if laeuft {
                tx("■ An&hören beenden", "■ Stop listening (&H)")
            } else {
                tx("Mikrofon an&hören", "Listen to microp&hone")
            },
        );
        aktiv_setzen(
            k,
            laeuft || (self.ein.aktuell.is_some() && self.aus.aktuell.is_some()),
        );
    }

    /// Vor dem Start: Rückfrage, wenn das Ausgabegerät kein Kopfhörer ist (Rückkopplung).
    fn anhoeren_frage(&self) -> Option<String> {
        if self.anhoeren.is_some() || self.ein.aktuell.is_none() {
            return None;
        }
        let (_, e) = self.aus.aktuell.as_ref()?;
        if e.kopfhoerer() {
            return None;
        }
        let name = self
            .aus
            .eintrag()
            .map_or(tx("Das Ausgabegerät", "The output device"), |g| {
                g.name.as_str()
            });
        Some(txf(
            "„{}“ ist kein Kopfhörer.\n\nWenn das Mikrofon den Lautsprecher hört, entsteht \
             eine Rückkopplung (lautes Pfeifen). Lautstärke vorher leiser stellen.\n\n\
             Trotzdem anhören?",
            "“{}” is not a headset.\n\nIf the microphone hears the speaker, you get \
             feedback (loud whistling). Turn the volume down first.\n\n\
             Listen anyway?",
            &[&name],
        ))
    }

    /// Anhören ein- oder ausschalten (Knopf).
    fn anhoeren_umschalten(&mut self) {
        let u = self.u();
        if self.anhoeren.take().is_some() {
            u.hinweis(tx("Anhören beendet.", "Listening stopped."));
        } else if let (Some((ein, _)), Some((aus, _))) = (&self.ein.aktuell, &self.aus.aktuell) {
            let a = Anhoeren::starten(ein.clone(), aus.clone(), self.hwnd);
            let mikrofon = self.ein.eintrag().map_or("", |g| g.name.as_str());
            let ausgabe = self.aus.eintrag().map_or("", |g| g.name.as_str());
            u.hinweis(&txf(
                "„{}“ ist über „{}“ zu hören. Beenden: Knopf noch einmal oder Fenster minimieren.",
                "“{}” can be heard through “{}”. To stop: press the button again or minimise the window.",
                &[&mikrofon, &ausgabe],
            ));
            self.anhoeren = Some((a, ein.clone(), aus.clone()));
        }
        self.anhoeren_knopf();
    }

    /// Anhören beenden, wenn das Fenster minimiert ist oder ein Gerät gewechselt hat (R-04).
    fn anhoeren_pruefen(&mut self) {
        let Some((_, ein, aus)) = &self.anhoeren else {
            self.anhoeren_knopf();
            return;
        };
        let gleich = |b: &Bereich, id: &String| b.aktuell.as_ref().is_some_and(|(x, _)| x == id);
        let grund = if self.minimiert {
            Some(tx("Fenster minimiert", "window minimised"))
        } else if !gleich(&self.ein, ein) || !gleich(&self.aus, aus) {
            Some(tx("Gerät gewechselt", "device changed"))
        } else {
            None
        };
        if let Some(g) = grund {
            self.anhoeren = None;
            self.u().hinweis(&txf(
                "Anhören beendet ({}).",
                "Listening stopped ({}).",
                &[&g],
            ));
        }
        self.anhoeren_knopf();
    }

    /// Pegel messen, wenn das Fenster sichtbar ist; den Takt dazu ein- oder ausschalten. Prüft
    /// auch, ob „Mikrofon anhören“ weiterlaufen darf.
    fn messen_nachfuehren(&mut self) {
        self.anhoeren_pruefen();
        let u = self.u();
        self.ein.messen(&u, !self.minimiert);
        // SICHER: eigenes Fenster und eigener Takt.
        unsafe {
            if self.ein.messer.is_some() {
                SetTimer(Some(self.hwnd), TAKT_PEGEL, TAKT_PEGEL_MS, None);
            } else {
                let _ = KillTimer(Some(self.hwnd), TAKT_PEGEL);
            }
        }
    }

    fn liste_laden(&mut self) {
        let u = self.u();
        let a = self.aus.liste_laden(&u);
        let e = self.ein.liste_laden(&u);
        if a || e {
            self.layout();
        }
        self.testton_knopf();
        self.messen_nachfuehren();
    }

    /// Kameraliste neu lesen (Start, `WM_DEVICECHANGE`) und die Vorschau nachführen.
    fn kamera_liste(&mut self) {
        let u = self.u();
        self.kamera.liste_laden(&u);
        self.kamera_nachfuehren();
    }

    fn kamera_nachfuehren(&mut self) {
        let u = self.u();
        let (gross_sichtbar, gross_format) = self.gross.map_or((false, false), grossbild::stand);
        let hoechstens = if gross_format {
            vorschau::HOECHSTENS_GROSS
        } else {
            vorschau::HOECHSTENS
        };
        if self
            .kamera
            .nachfuehren(&u, !self.minimiert || gross_sichtbar, hoechstens)
        {
            self.layout();
        }
        if let Some(g) = self.gross {
            grossbild::titel(g, self.kamera.name().as_deref());
            grossbild::neu_malen(g);
        }
    }

    /// Das große Kamerafenster wurde geschlossen.
    fn gross_zu(&mut self, einst: einstellungen::Kamerafenster) {
        self.gross = None;
        self.kamerafenster = einst;
        self.kamera_nachfuehren();
    }

    fn befehl(&mut self, id: i32, code: u32) {
        let u = self.u();
        match id {
            ID_KAMERA => {
                if code == CBN_SELCHANGE {
                    let i = senden(self.kamera.geraet, CB_GETCURSEL, 0, 0);
                    if i >= 0 {
                        self.kamera.waehlen(&u, i as usize);
                    }
                    self.kamera_nachfuehren();
                }
                return;
            }
            ID_VORSCHAU => {
                self.kamera.umschalten();
                self.kamera_nachfuehren();
                return;
            }
            ID_KAMERA_WINDOWS => {
                self.kamera.windows_oeffnen(self.hwnd);
                return;
            }
            ID_STANDARD | ID_STANDARD_WEG => {
                // Vorschau anhalten (gibt die Kamera frei), dann der Auftrag
                self.kamera.frame_server(&u, self.hwnd, id == ID_STANDARD);
                self.kamera_nachfuehren();
                return;
            }
            ID_WEITERE => {
                self.kamera.aufgeklappt = !self.kamera.aufgeklappt;
                self.layout();
                return;
            }
            _ if (BASIS_KAMERA_AUTO..BASIS_KAMERA_SCHALTER).contains(&id) => {
                self.kamera
                    .auto_umgeschaltet((id - BASIS_KAMERA_AUTO) as usize);
                return;
            }
            _ if (BASIS_KAMERA_SCHALTER..BASIS_KAMERA_AUSWAHL).contains(&id) => {
                self.kamera
                    .schalter_umgeschaltet((id - BASIS_KAMERA_SCHALTER) as usize);
                return;
            }
            _ if (BASIS_KAMERA_AUSWAHL..BASIS_KAMERA_AUSWAHL + 30).contains(&id) => {
                if code == CBN_SELCHANGE {
                    self.kamera
                        .auswahl_geaendert((id - BASIS_KAMERA_AUSWAHL) as usize);
                }
                return;
            }
            _ => {}
        }
        if id == BASIS_AUSGABE + V_TESTTON {
            let Some((gid, _)) = &self.aus.aktuell else {
                return;
            };
            if self.testton_laeuft {
                return;
            }
            self.testton_laeuft = true;
            self.testton_knopf();
            u.hinweis(tx(
                "Testton: 440 Hz, erst links, dann rechts …",
                "Test tone: 440 Hz, first left, then right …",
            ));
            testton::starten(gid.clone(), self.hwnd);
            return;
        }
        if (BASIS_MIXER..BASIS_MIXER + MIXER_HOECHSTENS as i32).contains(&id) {
            self.mixer_stumm((id - BASIS_MIXER) as usize);
            return;
        }
        let neu = if (BASIS_AUSGABE..BASIS_EINGABE).contains(&id) {
            self.aus.befehl(&u, id - BASIS_AUSGABE, code)
        } else if (BASIS_EINGABE..BASIS_EINGABE + 100).contains(&id) {
            self.ein.befehl(&u, id - BASIS_EINGABE, code)
        } else {
            false
        };
        if neu {
            self.layout();
        }
        self.testton_knopf();
        self.messen_nachfuehren();
        if id == BASIS_AUSGABE + V_GERAET {
            self.mixer_lesen();
        }
    }

    fn regler(&mut self, h: HWND) {
        if self.kamera.regler_bewegt(h) || self.mixer_regler(h) {
            return;
        }
        let u = self.u();
        if !self.aus.regler(&u, h) {
            self.ein.regler(&u, h);
        }
    }

    fn anzeigen(&mut self) {
        self.aus.anzeigen();
        self.ein.anzeigen();
    }

    fn geraete_geaendert(&mut self) {
        let u = self.u();
        let a = self.aus.geraete_geaendert(&u);
        let e = self.ein.geraete_geaendert(&u);
        if a || e {
            self.layout();
        }
        self.testton_knopf();
        self.messen_nachfuehren();
        self.mixer_lesen();
    }

    fn takt(&mut self) {
        if self.geraete_melder.is_some() {
            // Rückfall: alles nachlesen, falls eine Meldung verloren ging
            self.geraete_geaendert();
            return;
        }
        self.takt = self.takt.wrapping_add(1);
        if self.takt.is_multiple_of(LISTE_ALLE) {
            self.liste_laden();
            self.aus.rolle_anzeigen();
            self.ein.rolle_anzeigen();
        }
        self.anzeigen();
    }
}

impl Drop for Zustand {
    fn drop(&mut self) {
        if !self.schrift.is_invalid() {
            // SICHER: Fenster ist zerstört, die Schrift wird nicht mehr benutzt.
            let _ = unsafe { DeleteObject(HGDIOBJ(self.schrift.0)) };
        }
    }
}

// Dunkle Pinsel für WM_CTLCOLOR*: außerhalb des Zustands, weil Steuerelemente sich auch dann
// neu malen, wenn der Zustand gerade ausgeliehen ist. 0 = nicht dunkel (Windows malt selbst).
static PINSEL_HINTERGRUND: AtomicIsize = AtomicIsize::new(0);
static PINSEL_LISTE: AtomicIsize = AtomicIsize::new(0);

fn dunkler_pinsel(liste: bool) -> Option<HBRUSH> {
    let p = if liste {
        &PINSEL_LISTE
    } else {
        &PINSEL_HINTERGRUND
    }
    .load(Ordering::Relaxed);
    (p != 0).then_some(HBRUSH(p as *mut core::ffi::c_void))
}

/// Hell, dunkel oder Hochkontrast anwenden (beim Start und wenn Windows umschaltet).
fn farben_anwenden(
    hwnd: HWND,
    bereiche: [&Felder; 2],
    kaestchen: &[HWND],
    knoepfe: &[HWND],
    listen: &[HWND],
    tipp: Option<HWND>,
) -> Modus {
    let modus = super::system::farbmodus();
    let dunkel = modus == Modus::Dunkel;
    for (ziel, farbe) in [
        (&PINSEL_HINTERGRUND, farben::DUNKEL_HINTERGRUND),
        (&PINSEL_LISTE, farben::DUNKEL_LISTE),
    ] {
        let alt = ziel.swap(0, Ordering::Relaxed);
        if alt != 0 {
            // SICHER: eigener Pinsel; nach dem Austausch benutzt ihn kein Zeichnen mehr.
            let _ = unsafe { DeleteObject(HGDIOBJ(alt as *mut core::ffi::c_void)) };
        }
        if dunkel {
            // SICHER: Aufruf ohne Zeiger.
            let p = unsafe { CreateSolidBrush(COLORREF(farbe)) };
            ziel.store(p.0 as isize, Ordering::Relaxed);
        }
    }
    let an = windows::core::BOOL::from(dunkel);
    // SICHER: eigene Fenster; Zeiger auf lokale Werte; Themenamen sind feste Zeichenketten.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &an as *const _ as *const core::ffi::c_void,
            core::mem::size_of::<windows::core::BOOL>() as u32,
        );
        let thema = |h: HWND, name: PCWSTR| {
            let _ = if dunkel {
                SetWindowTheme(h, name, PCWSTR::null())
            } else {
                SetWindowTheme(h, PCWSTR::null(), PCWSTR::null())
            };
        };
        for f in bereiche {
            for k in f.knoepfe() {
                thema(k, w!("DarkMode_Explorer"));
            }
            thema(f.geraet, w!("DarkMode_CFD"));
            if let Some([_, liste]) = f.ducking {
                thema(liste, w!("DarkMode_CFD"));
            }
            // Kontrollkästchen: mit Thema malt Windows den Text immer schwarz; ohne Thema gilt
            // die Textfarbe aus WM_CTLCOLORSTATIC.
            kaestchen_thema(f.stumm, dunkel);
            if let Some([k, _]) = f.mono {
                kaestchen_thema(k, dunkel);
            }
        }
        for &k in kaestchen {
            kaestchen_thema(k, dunkel);
        }
        for &k in knoepfe {
            thema(k, w!("DarkMode_Explorer"));
        }
        for &l in listen {
            thema(l, w!("DarkMode_CFD"));
        }
        if let Some(t) = tipp {
            thema(t, w!("DarkMode_Explorer"));
        }
        let _ = RedrawWindow(
            Some(hwnd),
            None,
            None,
            RDW_ERASE | RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_FRAME,
        );
    }
    modus
}

/// Pegelanzeige malen: 20 Segmente, senkrecht mittig, `PEGEL_HOEHE` DIP hoch.
fn pegel_malen(d: &DRAWITEMSTRUCT, spitze: f32, modus: Modus, an: bool) {
    let hdc = d.hDC;
    let r = d.rcItem;
    // SICHER: Aufruf ohne Zeiger.
    let dpi = unsafe { GetDpiForWindow(d.hwndItem) }.max(96);
    // SICHER: Gerätekontext und Rechteck kommen von Windows für WM_DRAWITEM; eigene Pinsel werden
    // gleich wieder freigegeben, Systempinsel gehören Windows.
    unsafe {
        let hg = dunkler_pinsel(false).unwrap_or_else(|| GetSysColorBrush(COLOR_BTNFACE));
        FillRect(hdc, &r, hg);
        let h = layout::px(PEGEL_HOEHE, dpi).min(r.bottom - r.top);
        let oben = r.top + (r.bottom - r.top - h) / 2;
        let leuchtend = if an { pegel::leuchtend(spitze) } else { 0 };
        let farben = match modus {
            Modus::Dunkel => Some(&farben::PEGEL_DUNKEL),
            Modus::Hell => Some(&farben::PEGEL_HELL),
            Modus::Hochkontrast => None,
        };
        for (i, (l, re)) in pegel::segmente(r.right - r.left, layout::px(2, dpi).max(1))
            .into_iter()
            .enumerate()
        {
            let i = i as u32;
            let seg = RECT {
                left: r.left + l,
                top: oben,
                right: r.left + re,
                bottom: oben + h,
            };
            let ein = i < leuchtend;
            match farben {
                Some(f) => {
                    let c = if !ein {
                        f.aus
                    } else {
                        match pegel::stufe(i) {
                            Stufe::Gruen => f.gruen,
                            Stufe::Gelb => f.gelb,
                            Stufe::Rot => f.rot,
                        }
                    };
                    let p = CreateSolidBrush(COLORREF(c));
                    FillRect(hdc, &seg, p);
                    let _ = DeleteObject(HGDIOBJ(p.0));
                }
                None => {
                    let p = GetSysColorBrush(if ein { COLOR_HIGHLIGHT } else { COLOR_GRAYTEXT });
                    FillRect(hdc, &seg, p);
                }
            }
        }
    }
}

/// Zeilen der Kamera-Regler anlegen (verborgen, bis die Kamera sie meldet).
fn kamera_zeilen(hwnd: HWND) -> windows::core::Result<Vec<KameraZeile>> {
    let statik = w!("STATIC");
    let knopf = w!("BUTTON");
    let kaestchen = WS_TABSTOP.0 | BS_AUTOCHECKBOX as u32;
    (0..regler::zeilen().len() as i32)
        .map(|i| {
            let z = KameraZeile {
                name: kind(hwnd, statik, "", SS_ZEILE | SS_NOPREFIX, 0)?,
                regler: kind(hwnd, TRACKBAR_CLASSW, "", WS_TABSTOP.0 | TBS_NOTICKS, 0)?,
                zahl: kind(hwnd, statik, "", SS_ZEILE | SS_NOPREFIX | SS_RIGHT, 0)?,
                auto: kind(
                    hwnd,
                    knopf,
                    tx("Auto", "Auto"),
                    kaestchen,
                    BASIS_KAMERA_AUTO + i,
                )?,
                schalter: kind(
                    hwnd,
                    knopf,
                    tx("Ein", "On"),
                    kaestchen,
                    BASIS_KAMERA_SCHALTER + i,
                )?,
                auswahl: kind(
                    hwnd,
                    w!("COMBOBOX"),
                    "",
                    WS_TABSTOP.0 | CBS_DROPDOWNLIST as u32 | WS_VSCROLL.0,
                    BASIS_KAMERA_AUSWAHL + i,
                )?,
            };
            // SICHER: eigenes Steuerelement; die Funktion bleibt für das ganze Programm gültig.
            let _ = unsafe { SetWindowSubclass(z.regler, Some(regler_unterklasse), 1, 0) };
            for c in z.alle() {
                zeigen(c, false);
            }
            Ok(z)
        })
        .collect()
}

// Letzter Klick auf einen Kamera-Regler (Fenster, Zeit), für den Doppelklick. Nur im Fenster-Thread.
static KLICK_FENSTER: AtomicIsize = AtomicIsize::new(0);
static KLICK_ZEIT: AtomicIsize = AtomicIsize::new(0);

/// Unterklasse der Kamera-Regler: Doppelklick meldet `WM_REGLER_STANDARD` an das Hauptfenster.
/// Der Schieberegler kennt selbst keinen Doppelklick; ohne `CS_DBLCLKS` kommen zwei einfache
/// Klicks, die hier nach der Doppelklickzeit von Windows erkannt werden.
unsafe extern "system" fn regler_unterklasse(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _daten: usize,
) -> LRESULT {
    if msg == WM_LBUTTONDOWN || msg == WM_LBUTTONDBLCLK {
        // SICHER: Abfragen ohne Zeiger.
        let (jetzt, grenze) = unsafe { (GetMessageTime() as isize, GetDoubleClickTime() as isize) };
        let doppelt = msg == WM_LBUTTONDBLCLK
            || (KLICK_FENSTER.load(Ordering::Relaxed) == hwnd.0 as isize
                && jetzt.wrapping_sub(KLICK_ZEIT.load(Ordering::Relaxed)) <= grenze);
        if doppelt {
            KLICK_FENSTER.store(0, Ordering::Relaxed);
            // SICHER: Elternfenster des eigenen Steuerelements; Nachricht mit Zahlen.
            unsafe {
                if let Ok(eltern) = windows::Win32::UI::WindowsAndMessaging::GetParent(hwnd) {
                    let _ = PostMessageW(
                        Some(eltern),
                        WM_REGLER_STANDARD,
                        WPARAM(hwnd.0 as usize),
                        LPARAM(0),
                    );
                }
            }
        } else {
            KLICK_FENSTER.store(hwnd.0 as isize, Ordering::Relaxed);
            KLICK_ZEIT.store(jetzt, Ordering::Relaxed);
        }
    }
    // SICHER: Standardbehandlung des Schiebereglers.
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

/// Vorschau malen: neuestes Bild eingepasst (Seitenverhältnis bleibt), Ränder schwarz; ohne
/// Bild ein kurzer Text in der Mitte.
fn vorschau_malen(d: &DRAWITEMSTRUCT, v: Option<&Vorschau>, leer: &str, schrift: HFONT) {
    bild_malen(d.hDC, d.rcItem, v, leer, schrift, false, false);
}

/// Neuestes Bild in das Rechteck `r` malen (auch für das große Kamerafenster, ab 0.4.2):
/// eingepasst, Ränder schwarz; `spiegeln`: seitenverkehrt (nur die Anzeige); `raster`:
/// Drittel-Linien über dem Bild.
fn bild_malen(
    hdc: HDC,
    r: RECT,
    v: Option<&Vorschau>,
    leer: &str,
    schrift: HFONT,
    spiegeln: bool,
    raster: bool,
) {
    let flaeche = (r.right - r.left, r.bottom - r.top);
    // SICHER: Gerätekontext und Rechteck kommen von Windows für WM_DRAWITEM; der Zustand des
    // Gerätekontexts wird mit SaveDC/RestoreDC wiederhergestellt; die Bilddaten passen zu Breite
    // und Höhe (`Bild::gueltig`) und bleiben während des Aufrufs gesperrt.
    unsafe {
        let zustand = SaveDC(hdc);
        let gemalt = v
            .and_then(|v| {
                v.mit_bild(|b| {
                    let (x, y, w, h) = vorschau::einpassen((b.b, b.h), flaeche);
                    let info = BITMAPINFO {
                        bmiHeader: BITMAPINFOHEADER {
                            biSize: core::mem::size_of::<BITMAPINFOHEADER>() as u32,
                            biWidth: b.b as i32,
                            // negativ: Zeilen von oben nach unten
                            biHeight: -(b.h as i32),
                            biPlanes: 1,
                            biBitCount: 32,
                            biCompression: BI_RGB.0,
                            ..Default::default()
                        },
                        ..Default::default()
                    };
                    SetStretchBltMode(hdc, HALFTONE);
                    let _ = SetBrushOrgEx(hdc, 0, 0, None);
                    // Gespiegelt: negative Zielbreite, Ursprung am rechten Rand
                    let (zx, zb) = if spiegeln {
                        (r.left + x + w - 1, -w)
                    } else {
                        (r.left + x, w)
                    };
                    StretchDIBits(
                        hdc,
                        zx,
                        r.top + y,
                        zb,
                        h,
                        0,
                        0,
                        b.b as i32,
                        b.h as i32,
                        Some(b.pixel.as_ptr() as *const core::ffi::c_void),
                        &info,
                        DIB_RGB_COLORS,
                        SRCCOPY,
                    );
                    if raster {
                        let stift = CreatePen(PS_SOLID, 1, COLORREF(RASTER_FARBE));
                        let alt = SelectObject(hdc, HGDIOBJ(stift.0));
                        for (x1, y1, x2, y2) in vorschau::raster(r.left + x, r.top + y, w, h) {
                            let _ = MoveToEx(hdc, x1, y1, None);
                            let _ = LineTo(hdc, x2, y2);
                        }
                        SelectObject(hdc, alt);
                        let _ = DeleteObject(HGDIOBJ(stift.0));
                    }
                    ExcludeClipRect(hdc, r.left + x, r.top + y, r.left + x + w, r.top + y + h);
                })
            })
            .is_some();
        // Ohne Bild im Hochkontrast die Farben von Windows (ab 0.4.4, M5-3); mit Bild bleiben die
        // Ränder schwarz wie in jedem Videoprogramm
        let hc = !gemalt && super::system::farbmodus() == Modus::Hochkontrast;
        if hc {
            FillRect(hdc, &r, GetSysColorBrush(COLOR_WINDOW));
        } else {
            FillRect(hdc, &r, HBRUSH(GetStockObject(BLACK_BRUSH).0));
        }
        if !gemalt && !leer.is_empty() {
            SelectObject(hdc, HGDIOBJ(schrift.0));
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(
                hdc,
                if hc {
                    COLORREF(GetSysColor(COLOR_WINDOWTEXT))
                } else {
                    COLORREF(farben::DUNKEL_TEXT_GESPERRT)
                },
            );
            let mut text: Vec<u16> = leer.encode_utf16().collect();
            let mut rc = r;
            DrawTextW(
                hdc,
                &mut text,
                &mut rc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
        }
        let _ = RestoreDC(hdc, zustand);
    }
}

fn zustand(hwnd: HWND) -> Option<&'static RefCell<Zustand>> {
    // SICHER: GWLP_USERDATA enthält entweder 0 oder den Zeiger aus `Box::into_raw` in `starten`,
    // der bis nach dem Ende der Nachrichtenschleife gültig bleibt.
    let p = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const RefCell<Zustand>;
    // SICHER: siehe oben.
    unsafe { p.as_ref() }
}

unsafe extern "system" fn fensterfunktion(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_SIZE => {
            if let Some(z) = zustand(hwnd) {
                match z.try_borrow_mut() {
                    Ok(mut z) => {
                        z.lage_nachfuehren();
                        z.layout();
                        let minimiert = wparam.0 == SIZE_MINIMIZED as usize;
                        if minimiert != z.minimiert {
                            z.minimiert = minimiert;
                            z.messen_nachfuehren();
                            z.mixer_takt();
                            z.mixer_lesen();
                            z.kamera_nachfuehren();
                        }
                    }
                    Err(_) => {
                        // SICHER: eigene Nachricht an das eigene Fenster.
                        let _ =
                            unsafe { PostMessageW(Some(hwnd), WM_LAYOUT, WPARAM(0), LPARAM(0)) };
                    }
                }
            }
            return LRESULT(0);
        }
        WM_LAYOUT => {
            if let Some(Ok(z)) = zustand(hwnd).map(|z| z.try_borrow()) {
                z.lage_nachfuehren();
                z.layout();
            }
            return LRESULT(0);
        }
        WM_MOVE => {
            match zustand(hwnd).map(|z| z.try_borrow()) {
                Some(Ok(z)) => z.lage_nachfuehren(),
                Some(Err(_)) => {
                    // SICHER: eigene Nachricht an das eigene Fenster.
                    let _ = unsafe { PostMessageW(Some(hwnd), WM_LAYOUT, WPARAM(0), LPARAM(0)) };
                }
                None => {}
            }
        }
        WM_GETMINMAXINFO => {
            // SICHER: bei WM_GETMINMAXINFO zeigt lparam auf eine gültige MINMAXINFO.
            let mmi = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
            // SICHER: Aufruf ohne Zeiger.
            let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
            mmi.ptMinTrackSize.x = layout::px(layout::MIN_FENSTER.0, dpi);
            mmi.ptMinTrackSize.y = layout::px(layout::MIN_FENSTER.1, dpi);
            return LRESULT(0);
        }
        WM_DPICHANGED => {
            if let Some(Ok(mut z)) = zustand(hwnd).map(|z| z.try_borrow_mut()) {
                z.dpi = ((wparam.0 >> 16) & 0xFFFF) as u32;
                z.schrift_setzen();
            }
            // SICHER: bei WM_DPICHANGED zeigt lparam auf das von Windows vorgeschlagene Rechteck.
            let r = unsafe { *(lparam.0 as *const RECT) };
            // SICHER: eigenes Fenster; löst WM_SIZE aus (Zustand ist hier nicht ausgeliehen).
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
            return LRESULT(0);
        }
        WM_HELP => {
            info_zeigen(hwnd);
            return LRESULT(1);
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as i32;
            // Dialoge ohne ausgeliehenen Zustand (eigene Nachrichtenschleife)
            if id == ID_SPRACHE {
                sprache_menue(hwnd);
                return LRESULT(0);
            }
            if id == ID_INFO {
                info_zeigen(hwnd);
                return LRESULT(0);
            }
            if id == ID_ZURUECKSETZEN {
                zuruecksetzen(hwnd);
                return LRESULT(0);
            }
            // Großes Kamerafenster: Anlegen schickt Nachrichten, daher ohne ausgeliehenen Zustand
            if id == ID_GROSS || (id == ID_BILD && ((wparam.0 >> 16) & 0xFFFF) as u32 == STN_DBLCLK)
            {
                let kamera = zustand(hwnd)
                    .and_then(|z| z.try_borrow().ok().map(|z| z.kamera.gewaehlt.is_some()));
                if kamera == Some(true) {
                    grossbild::oeffnen(hwnd);
                }
                return LRESULT(0);
            }
            if id == ID_STANDARD_WEG {
                // Rückfrage ohne ausgeliehenen Zustand (eigene Nachrichtenschleife)
                let name = zustand(hwnd)
                    .and_then(|z| z.try_borrow().ok().and_then(|z| z.kamera.name()))
                    .unwrap_or_default();
                if !standard_entfernen_fragen(hwnd, &name) {
                    return LRESULT(0);
                }
            }
            if id == BASIS_EINGABE + V_TESTTON {
                // Rückfrage ohne ausgeliehenen Zustand (das Meldungsfenster hat eine eigene
                // Nachrichtenschleife, die wieder hier ankommt)
                let frage = zustand(hwnd)
                    .and_then(|z| z.try_borrow().ok())
                    .and_then(|z| z.anhoeren_frage());
                if let Some(t) = frage {
                    // SICHER: eigenes Fenster als Eltern, nullterminierte Texte.
                    let antwort = unsafe {
                        MessageBoxW(
                            Some(hwnd),
                            &hs(&t),
                            &hs(tx(
                                "somika – Mikrofon anhören",
                                "somika – Listen to microphone",
                            )),
                            MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
                        )
                    };
                    if antwort != IDYES {
                        return LRESULT(0);
                    }
                }
                if let Some(Ok(mut z)) = zustand(hwnd).map(|z| z.try_borrow_mut()) {
                    z.anhoeren_umschalten();
                }
                return LRESULT(0);
            }
            if let Some(Ok(mut z)) = zustand(hwnd).map(|z| z.try_borrow_mut()) {
                z.befehl(
                    (wparam.0 & 0xFFFF) as i32,
                    ((wparam.0 >> 16) & 0xFFFF) as u32,
                );
            }
            return LRESULT(0);
        }
        WM_VSCROLL if lparam.0 == 0 => {
            if let Some(Ok(z)) = zustand(hwnd).map(|z| z.try_borrow()) {
                z.bildlauf_befehl((wparam.0 & 0xFFFF) as u32);
            }
            return LRESULT(0);
        }
        WM_MOUSEWHEEL => {
            if let Some(Ok(z)) = zustand(hwnd).map(|z| z.try_borrow())
                && z.bildlauf_max.get() > 0
            {
                // drei Zeilen je Raste, wie Windows
                let delta = ((wparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
                let neu = z.bildlauf.get() - delta * 3 * z.bildlauf_zeile() / WHEEL_DELTA as i32;
                z.blaettern(neu);
                return LRESULT(0);
            }
        }
        WM_FOKUS => {
            if let Some(Ok(z)) = zustand(hwnd).map(|z| z.try_borrow()) {
                z.fokus_zeigen();
            }
            return LRESULT(0);
        }
        WM_HSCROLL => {
            if let Some(Ok(mut z)) = zustand(hwnd).map(|z| z.try_borrow_mut()) {
                z.regler(HWND(lparam.0 as *mut core::ffi::c_void));
            }
            return LRESULT(0);
        }
        WM_GERAETE | WM_PEGEL => {
            melder::abgeholt(msg);
            match zustand(hwnd).map(|z| z.try_borrow_mut()) {
                Some(Ok(mut z)) => {
                    if msg == WM_GERAETE {
                        z.geraete_geaendert();
                    } else {
                        z.anzeigen();
                    }
                }
                Some(Err(_)) => {
                    // gerade beschäftigt (z. B. Regler setzt die Lautstärke): später noch einmal
                    // SICHER: eigene Nachricht an das eigene Fenster.
                    let _ = unsafe { PostMessageW(Some(hwnd), msg, WPARAM(0), LPARAM(0)) };
                }
                None => {}
            }
            return LRESULT(0);
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN | WM_CTLCOLORLISTBOX => {
            let liste = msg == WM_CTLCOLORLISTBOX;
            if let Some(p) = dunkler_pinsel(liste) {
                let hdc = HDC(wparam.0 as *mut core::ffi::c_void);
                let ctl = HWND(lparam.0 as *mut core::ffi::c_void);
                // SICHER: Gerätekontext und Steuerelement kommen von Windows für diese Nachricht.
                unsafe {
                    let text = if IsWindowEnabled(ctl).as_bool() {
                        farben::DUNKEL_TEXT
                    } else {
                        farben::DUNKEL_TEXT_GESPERRT
                    };
                    SetTextColor(hdc, COLORREF(text));
                    SetBkColor(
                        hdc,
                        COLORREF(if liste {
                            farben::DUNKEL_LISTE
                        } else {
                            farben::DUNKEL_HINTERGRUND
                        }),
                    );
                }
                return LRESULT(p.0 as isize);
            }
        }
        WM_DRAWITEM => {
            // SICHER: bei WM_DRAWITEM zeigt lparam auf eine gültige DRAWITEMSTRUCT.
            let d = unsafe { &*(lparam.0 as *const DRAWITEMSTRUCT) };
            if let Some(Ok(z)) = zustand(hwnd).map(|z| z.try_borrow()) {
                if d.hwndItem == z.ein.f.zweit {
                    pegel_malen(d, z.ein.spitze, z.modus, z.ein.messer.is_some());
                    return LRESULT(1);
                }
                if d.hwndItem == z.kamera.bild {
                    vorschau_malen(
                        d,
                        z.kamera.vorschau.as_ref(),
                        z.kamera.leer_text(),
                        z.schrift,
                    );
                    return LRESULT(1);
                }
            }
        }
        WM_ERASEBKGND => {
            if let Some(p) = dunkler_pinsel(false) {
                let mut rc = RECT::default();
                // SICHER: eigenes Fenster; Gerätekontext kommt von Windows.
                unsafe {
                    let _ = GetClientRect(hwnd, &mut rc);
                    FillRect(HDC(wparam.0 as *mut core::ffi::c_void), &rc, p);
                }
                return LRESULT(1);
            }
        }
        WM_SETTINGCHANGE | WM_SYSCOLORCHANGE | WM_THEMECHANGED => {
            if let Some(Ok(mut z)) = zustand(hwnd).map(|z| z.try_borrow_mut()) {
                let mut k = z.mixer.kaestchen();
                k.extend(z.kamera.kaestchen());
                let kn = z.knoepfe();
                z.modus = farben_anwenden(
                    hwnd,
                    [&z.aus.f, &z.ein.f],
                    &k,
                    &kn,
                    &z.kamera.listen(),
                    z.tipp,
                );
                z.ein.pegel_malen();
                if let Some(g) = z.gross {
                    grossbild::farben(g, z.modus == Modus::Dunkel);
                }
            }
        }
        WM_ANHOEREN_ENDE => {
            if let Some(Ok(mut z)) = zustand(hwnd).map(|z| z.try_borrow_mut()) {
                z.anhoeren = None;
                z.anhoeren_knopf();
                if wparam.0 != 0 {
                    z.u().hinweis(&txf(
                        "Anhören nicht möglich: {}",
                        "Cannot listen: {}",
                        &[&anhoeren::letzter_fehler()],
                    ));
                }
            }
            return LRESULT(0);
        }
        WM_BILD | WM_VORSCHAU_ENDE => {
            match zustand(hwnd).map(|z| z.try_borrow_mut()) {
                Some(Ok(mut z)) => {
                    let u = z.u();
                    let nummer = lparam.0 as usize;
                    if msg == WM_BILD {
                        if z.kamera.bild_da(&u, nummer) {
                            z.layout();
                        }
                    } else {
                        z.kamera.ende(&u, nummer, wparam.0 != 0);
                    }
                    if let Some(g) = z.gross {
                        grossbild::neu_malen(g);
                    }
                }
                Some(Err(_)) => {
                    // gerade beschäftigt: später noch einmal (sonst bliebe WM_BILD aus)
                    // SICHER: eigene Nachricht an das eigene Fenster.
                    let _ = unsafe { PostMessageW(Some(hwnd), msg, wparam, lparam) };
                }
                None => {}
            }
            return LRESULT(0);
        }
        WM_GROSS => {
            let einst = (wparam.0 == 1).then(|| {
                // SICHER: `lparam` stammt aus `Box::into_raw` in `grossbild` (WM_DESTROY); nur
                // dort wird WM_GROSS mit wparam 1 geschickt, jede Nachricht genau einmal.
                unsafe { Box::from_raw(lparam.0 as *mut einstellungen::Kamerafenster) }
            });
            match zustand(hwnd).map(|z| z.try_borrow_mut()) {
                Some(Ok(mut z)) => match einst {
                    Some(e) => z.gross_zu(*e),
                    None => z.kamera_nachfuehren(),
                },
                Some(Err(_)) => {
                    let l = einst.map_or(0, |e| Box::into_raw(e) as isize);
                    // SICHER: eigene Nachricht an das eigene Fenster; siehe oben.
                    if unsafe { PostMessageW(Some(hwnd), msg, wparam, LPARAM(l)) }.is_err()
                        && l != 0
                    {
                        // SICHER: der Zeiger ging nicht hinaus.
                        drop(unsafe { Box::from_raw(l as *mut einstellungen::Kamerafenster) });
                    }
                }
                None => {}
            }
            return LRESULT(0);
        }
        WM_REGLER => {
            match zustand(hwnd).map(|z| z.try_borrow_mut()) {
                Some(Ok(mut z)) => {
                    let u = z.u();
                    if z.kamera.regler_da(&u, lparam.0 as usize) {
                        z.layout();
                    }
                }
                Some(Err(_)) => {
                    // SICHER: eigene Nachricht an das eigene Fenster.
                    let _ = unsafe { PostMessageW(Some(hwnd), msg, wparam, lparam) };
                }
                None => {}
            }
            return LRESULT(0);
        }
        WM_FRAME_SERVER => {
            // SICHER: `lparam` stammt aus `Box::into_raw` im Thread von `frame_server`; nur
            // dieser schickt WM_FRAME_SERVER, jede Nachricht wird genau einmal übernommen.
            let text = unsafe { Box::from_raw(lparam.0 as *mut String) };
            match zustand(hwnd).map(|z| z.try_borrow_mut()) {
                Some(Ok(mut z)) => {
                    let u = z.u();
                    z.kamera.frame_server_fertig(&u, &text);
                    z.kamera_nachfuehren();
                }
                Some(Err(_)) => {
                    // Zustand ausgeliehen: später noch einmal (Zeiger wieder abgeben)
                    let p = Box::into_raw(text);
                    // SICHER: eigene Nachricht an das eigene Fenster; siehe oben.
                    if unsafe { PostMessageW(Some(hwnd), msg, wparam, LPARAM(p as isize)) }.is_err()
                    {
                        // SICHER: der Zeiger ging nicht hinaus.
                        drop(unsafe { Box::from_raw(p) });
                    }
                }
                None => {}
            }
            return LRESULT(0);
        }
        WM_AUDIO_SCHALTER => {
            // SICHER: `lparam` stammt aus `Box::into_raw` im Thread von `audio_schalten`; nur
            // dieser schickt WM_AUDIO_SCHALTER, jede Nachricht wird genau einmal übernommen.
            let text = unsafe { Box::from_raw(lparam.0 as *mut String) };
            match zustand(hwnd).map(|z| z.try_borrow()) {
                Some(Ok(z)) => z.u().hinweis(&text),
                Some(Err(_)) => {
                    let p = Box::into_raw(text);
                    // SICHER: eigene Nachricht an das eigene Fenster; siehe oben.
                    if unsafe { PostMessageW(Some(hwnd), msg, wparam, LPARAM(p as isize)) }.is_err()
                    {
                        // SICHER: der Zeiger ging nicht hinaus.
                        drop(unsafe { Box::from_raw(p) });
                    }
                }
                None => {}
            }
            return LRESULT(0);
        }
        WM_CONTEXTMENU => {
            if audio_menue(hwnd, HWND(wparam.0 as *mut core::ffi::c_void), lparam) {
                return LRESULT(0);
            }
        }
        WM_REGLER_STANDARD => {
            if let Some(Ok(mut z)) = zustand(hwnd).map(|z| z.try_borrow_mut()) {
                z.kamera.standard(HWND(wparam.0 as *mut core::ffi::c_void));
            }
            return LRESULT(0);
        }
        WM_DEVICECHANGE => {
            if wparam.0 == DBT_DEVNODES_CHANGED as usize {
                // Meldungen kommen in Schüben: einmal nach 500 ms nachlesen
                // SICHER: eigenes Fenster und eigener Takt.
                unsafe { SetTimer(Some(hwnd), TAKT_KAMERA, TAKT_KAMERA_MS, None) };
            }
            return LRESULT(1);
        }
        WM_TESTTON_ENDE => {
            if let Some(Ok(mut z)) = zustand(hwnd).map(|z| z.try_borrow_mut()) {
                z.testton_laeuft = false;
                z.testton_knopf();
                if wparam.0 == 0 {
                    z.u().hinweis(tx("Testton beendet.", "Test tone finished."));
                } else {
                    z.u().hinweis(&txf(
                        "Testton nicht möglich: {}",
                        "Cannot play test tone: {}",
                        &[&testton::letzter_fehler()],
                    ));
                }
            }
            return LRESULT(0);
        }
        WM_TIMER => {
            if let Some(Ok(mut z)) = zustand(hwnd).map(|z| z.try_borrow_mut()) {
                if wparam.0 == TAKT_PEGEL {
                    z.ein.pegel_takt();
                } else if wparam.0 == TAKT_MIXER {
                    z.mixer_lesen();
                } else if wparam.0 == TAKT_KAMERA {
                    // SICHER: eigenes Fenster und eigener Takt.
                    let _ = unsafe { KillTimer(Some(hwnd), TAKT_KAMERA) };
                    z.kamera_liste();
                } else {
                    z.takt();
                }
            }
            return LRESULT(0);
        }
        WM_DESTROY => {
            // Großes Kamerafenster zuerst schließen (Einstellungen merken), dann die Kamera
            // sofort freigeben
            let gross = zustand(hwnd).and_then(|z| z.try_borrow().ok().and_then(|z| z.gross));
            if let Some(g) = gross {
                let einst = grossbild::einstellungen(g);
                grossbild::still_schliessen(g);
                if let Some(Ok(mut z)) = zustand(hwnd).map(|z| z.try_borrow_mut()) {
                    z.gross = None;
                    if let Some(e) = einst {
                        z.kamerafenster = e;
                    }
                }
            }
            if let Some(Ok(mut z)) = zustand(hwnd).map(|z| z.try_borrow_mut()) {
                z.kamera.vorschau = None;
            }
            // SICHER: eigenes Fenster und eigener Takt.
            unsafe {
                let _ = KillTimer(Some(hwnd), TAKT);
                let _ = KillTimer(Some(hwnd), TAKT_PEGEL);
                let _ = KillTimer(Some(hwnd), TAKT_MIXER);
                let _ = KillTimer(Some(hwnd), TAKT_KAMERA);
                PostQuitMessage(0);
            }
            return LRESULT(0);
        }
        _ => {}
    }
    // SICHER: Standardbehandlung von Windows.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

/// Tooltip-Fenster anlegen und die Steuerelemente anmelden (Text kommt mit `tipp_setzen`).
fn tooltip(eltern: HWND, ziele: &[HWND]) -> Option<HWND> {
    // SICHER: Systemklasse, Elternfenster gültig.
    let tipp = unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST,
            TOOLTIPS_CLASSW,
            PCWSTR::null(),
            WINDOW_STYLE(WS_POPUP.0 | TTS_ALWAYSTIP | TTS_NOPREFIX),
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            Some(eltern),
            None,
            None,
            None,
        )
    }
    .ok()?;
    // SICHER: Aufruf ohne Zeiger.
    let dpi = unsafe { GetDpiForWindow(eltern) }.max(96);
    senden(tipp, TTM_SETMAXTIPWIDTH, 0, layout::px(480, dpi) as isize);
    for &ziel in ziele {
        tipp_anmelden(tipp, eltern, ziel);
    }
    Some(tipp)
}

/// Ein Steuerelement beim Tooltip anmelden (zunächst ohne Text).
fn tipp_anmelden(tipp: HWND, eltern: HWND, ziel: HWND) {
    let mut leer = [0u16];
    let info = TTTOOLINFOW {
        cbSize: core::mem::size_of::<TTTOOLINFOW>() as u32,
        uFlags: TTF_IDISHWND | TTF_SUBCLASS,
        hwnd: eltern,
        uId: ziel.0 as usize,
        lpszText: PWSTR(leer.as_mut_ptr()),
        ..Default::default()
    };
    senden(tipp, TTM_ADDTOOLW, 0, &info as *const _ as isize);
}

/// Eine Seite der Windows-Einstellungen öffnen (`ms-settings:…`).
fn einstellungen_oeffnen(hwnd: HWND, ziel: PCWSTR) {
    // SICHER: feste, nullterminierte Zeichenketten; öffnet die Windows-Einstellungen.
    unsafe {
        ShellExecuteW(
            Some(hwnd),
            w!("open"),
            ziel,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
}

/// Steuerelement zeigen oder verbergen.
fn zeigen(h: HWND, an: bool) {
    // SICHER: eigenes Steuerelement.
    let _ = unsafe { ShowWindow(h, if an { SW_SHOW } else { SW_HIDE }) };
}

/// Steuerelement an ein Rechteck in DIP setzen.
fn setzen_dip(h: HWND, r: Rechteck, dpi: u32) {
    verschieben(
        h,
        layout::px(r.x, dpi),
        layout::px(r.y, dpi),
        layout::px(r.b, dpi),
        layout::px(r.h, dpi),
    );
}

/// Steuerelement an eine Stelle in Pixeln setzen. `SWP_NOCOPYBITS`: Windows kopiert den alten
/// Bildinhalt nicht an die neue Stelle, das Steuerelement malt sich ganz neu. Sonst wandern beim
/// Höhe-Ändern Reste (z. B. Teile des laufenden Kamerabilds) mit den Reglern mit (W-40a, 0.2.6).
fn verschieben(h: HWND, x: i32, y: i32, b: i32, hoehe: i32) {
    // SICHER: eigenes Steuerelement; keine Zeiger.
    let _ = unsafe {
        SetWindowPos(
            h,
            None,
            x,
            y - VERSATZ.load(Ordering::Relaxed),
            b,
            hoehe,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS,
        )
    };
}

/// Kontrollkästchen ohne Thema im dunklen Modus (sonst malt Windows den Text schwarz).
fn kaestchen_thema(h: HWND, dunkel: bool) {
    // SICHER: eigenes Steuerelement; Themenamen sind feste Zeichenketten.
    let _ = unsafe {
        if dunkel {
            SetWindowTheme(h, w!(""), w!(""))
        } else {
            SetWindowTheme(h, PCWSTR::null(), PCWSTR::null())
        }
    };
}

/// Stil des Hauptfensters
const FENSTER_STIL: WINDOW_STYLE = WINDOW_STYLE(WS_OVERLAPPEDWINDOW.0 | WS_CLIPCHILDREN.0);

/// Vorgabegröße des Fensters (1180 × 720 DIP Innenfläche) in Pixeln bei `dpi`.
fn standard_groesse(dpi: u32) -> (i32, i32) {
    let mut r = RECT {
        left: 0,
        top: 0,
        right: layout::px(1180, dpi),
        bottom: layout::px(720, dpi),
    };
    // SICHER: Zeiger auf lokale Struktur.
    let _ =
        unsafe { AdjustWindowRectExForDpi(&mut r, FENSTER_STIL, false, WS_EX_CONTROLPARENT, dpi) };
    (r.right - r.left, r.bottom - r.top)
}

/// Info-Dialog „Über somika“ (Task-Dialog mit Links; Rückfall: Meldungsfenster ohne Links).
fn info_zeigen(hwnd: HWND) {
    let Some(version) = zustand(hwnd)
        .and_then(|z| z.try_borrow().ok())
        .map(|z| z.version.clone())
    else {
        return;
    };
    let ini = einstellungen::pfad()
        .filter(|p| p.is_file())
        .map(|p| p.display().to_string());
    let inhalt = info::inhalt(&version, std::env::consts::ARCH, ini.as_deref());
    let (titel, ueber, text, fuss) = (
        hs(tx("Über somika", "About somika")),
        hs(&info::ueberschrift(&version)),
        hs(&inhalt),
        hs(info::fuss()),
    );
    let mut konfig = TASKDIALOGCONFIG {
        cbSize: core::mem::size_of::<TASKDIALOGCONFIG>() as u32,
        hwndParent: hwnd,
        dwFlags: TDF_ENABLE_HYPERLINKS
            | TDF_ALLOW_DIALOG_CANCELLATION
            | TDF_POSITION_RELATIVE_TO_WINDOW,
        dwCommonButtons: TDCBF_OK_BUTTON,
        pszWindowTitle: PCWSTR(titel.as_ptr()),
        pszMainInstruction: PCWSTR(ueber.as_ptr()),
        pszContent: PCWSTR(text.as_ptr()),
        pszFooter: PCWSTR(fuss.as_ptr()),
        pfCallback: Some(info_rueckruf),
        ..Default::default()
    };
    konfig.Anonymous1.pszMainIcon = TD_INFORMATION_ICON;
    // SICHER: Konfiguration mit gültigen, nullterminierten Texten, die bis nach dem Aufruf leben.
    if unsafe { TaskDialogIndirect(&konfig, None, None, None) }.is_err() {
        let t = hs(&format!(
            "{}\n\n{}\n\n{}",
            info::ueberschrift(&version),
            info::ohne_links(&inhalt),
            info::fuss()
        ));
        // SICHER: eigenes Fenster als Eltern, nullterminierte Texte.
        unsafe {
            MessageBoxW(
                Some(hwnd),
                &t,
                &hs(tx("Über somika", "About somika")),
                MB_OK | MB_ICONINFORMATION,
            )
        };
    }
}

/// Rückruf des Info-Dialogs: Klick auf einen Link öffnet ihn im Browser, aber nur Links aus
/// `info::LINKS`.
unsafe extern "system" fn info_rueckruf(
    hwnd: HWND,
    msg: u32,
    _wparam: WPARAM,
    lparam: LPARAM,
    _daten: isize,
) -> windows::core::HRESULT {
    if msg == TDN_HYPERLINK_CLICKED.0 as u32 && lparam.0 != 0 {
        let p = PCWSTR(lparam.0 as *const u16);
        // SICHER: bei TDN_HYPERLINK_CLICKED zeigt lparam auf den nullterminierten Link.
        let url = unsafe { p.to_string() }.unwrap_or_default();
        if info::link_erlaubt(&url) {
            einstellungen_oeffnen(hwnd, p);
        }
    }
    windows::core::HRESULT(0)
}

/// „Zurücksetzen…“: nach Rückfrage somika.ini löschen und das Fenster an die Vorgabestelle setzen.
/// Rückfrage vor „↺“: Gespeicherte Standardwerte der Kamera entfernen? Vorgabe „Nein“.
/// Rechtsklick (oder Umschalt+F10) auf die Geräteauswahl von Ausgabe oder Eingabe (ab 0.3.7,
/// M4-3): Menü „… deaktivieren“ und „… aktivieren“ für die deaktivierten Geräte dieser Richtung.
/// Ergebnis: Das Menü gehörte zu somika.
fn audio_menue(hwnd: HWND, ziel: HWND, lparam: LPARAM) -> bool {
    // Nur kurz ausleihen: Menü und Rückfrage laufen in eigenen Nachrichtenschleifen
    let Some((ausgabe, aktuell)) = zustand(hwnd).and_then(|z| {
        let z = z.try_borrow().ok()?;
        let b = [&z.aus, &z.ein].into_iter().find(|b| b.f.geraet == ziel)?;
        let aktuell = b.aktuell.as_ref().map(|(id, _)| {
            let name = b
                .geraete
                .iter()
                .find(|g| g.id == *id)
                .map_or_else(|| id.clone(), |g| g.name.clone());
            (id.clone(), name)
        });
        Some((b.seite.ausgabe(), aktuell))
    }) else {
        return false;
    };
    let aus = audio::deaktivierte_geraete(ausgabe).unwrap_or_default();
    let fx = aktuell
        .as_ref()
        .and_then(|(id, _)| audio::verbesserungen_an(id));
    // SICHER: Menü wird unten wieder zerstört; Texte leben bis nach dem Aufruf.
    let wahl = unsafe {
        let Ok(menue) = CreatePopupMenu() else {
            return true;
        };
        if let Some((_, name)) = &aktuell {
            let t = hs(&txf("„{}“ deaktivieren …", "Disable “{}” …", &[name]));
            let _ = AppendMenuW(menue, MF_STRING, MENUE_AUS, &t);
        }
        if aktuell.is_some() {
            let _ = AppendMenuW(
                menue,
                MF_STRING,
                MENUE_NAME,
                &hs(tx("Umbenennen …", "Rename …")),
            );
        }
        if let Some(an) = fx {
            let haken = if an { MF_CHECKED } else { MF_UNCHECKED };
            let _ = AppendMenuW(
                menue,
                MF_STRING | haken,
                MENUE_FX,
                &hs(tx("Audioverbesserungen", "Audio enhancements")),
            );
        }
        let _ = AppendMenuW(menue, MF_SEPARATOR, 0, None);
        if aus.is_empty() {
            let _ = AppendMenuW(
                menue,
                MF_STRING | MF_GRAYED,
                0,
                &hs(tx("Keine deaktivierten Geräte", "No disabled devices")),
            );
        }
        for (i, g) in aus.iter().enumerate().take(32) {
            let t = hs(&txf("„{}“ aktivieren", "Enable “{}”", &[&g.name]));
            let _ = AppendMenuW(menue, MF_STRING, MENUE_AN + i, &t);
        }
        // Tastatur (lparam = -1): unter der Auswahl
        let (mut x, mut y) = (
            (lparam.0 & 0xFFFF) as i16 as i32,
            ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
        );
        if lparam.0 == -1 {
            let mut r = RECT::default();
            let _ = GetWindowRect(ziel, &mut r);
            (x, y) = (r.left, r.bottom);
        }
        let w = TrackPopupMenu(
            menue,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            x,
            y,
            None,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menue);
        w.0 as usize
    };
    let auftrag = match wahl {
        MENUE_AUS => aktuell
            .filter(|(_, name)| audio_aus_fragen(hwnd, name))
            .map(|(id, name)| (admin::Auftrag::Audio { id, an: false }, name)),
        MENUE_NAME => aktuell.and_then(|(id, name)| {
            let alt = audio::beschreibung(&id).unwrap_or_else(|| name.clone());
            name_fragen(hwnd, &alt)
                .filter(|neu| *neu != alt)
                .map(|neu| (admin::Auftrag::Umbenennen { id, name: neu }, name))
        }),
        MENUE_FX => aktuell
            .zip(fx)
            .map(|((id, name), an)| (admin::Auftrag::Verbesserungen { id, an: !an }, name)),
        n if n >= MENUE_AN => aus.get(n - MENUE_AN).map(|g| {
            (
                admin::Auftrag::Audio {
                    id: g.id.clone(),
                    an: true,
                },
                g.name.clone(),
            )
        }),
        _ => None,
    };
    if let Some((auftrag, name)) = auftrag {
        audio_schalten(hwnd, auftrag, name);
    }
    true
}

/// Zustand des Eingabefensters „Umbenennen“ (über `lparam` von WM_INITDIALOG und
/// `GWLP_USERDATA`).
struct Eingabe {
    alt: String,
    neu: Option<String>,
}

const EM_SETSEL: u32 = 0x00B1;
const EM_LIMITTEXT: u32 = 0x00C5;

/// Eingabefenster „Umbenennen“ (Vorlage aus `crate::eingabe`). Ergebnis: neuer, geprüfter Name.
fn name_fragen(hwnd: HWND, alt: &str) -> Option<String> {
    let v = eingabe::vorlage(
        tx(
            "somika – Audiogerät umbenennen",
            "somika – Rename audio device",
        ),
        &txf("Neuer Name für „{}“:", "New name for “{}”:", &[&alt]),
    );
    // Windows verlangt die Vorlage auf einer 4-Byte-Grenze
    let mut puffer = vec![0u32; v.len().div_ceil(2)];
    // SICHER: Puffer hat mindestens `v.len()` 16-Bit-Wörter; Bereiche überlappen nicht.
    unsafe {
        core::ptr::copy_nonoverlapping(v.as_ptr(), puffer.as_mut_ptr().cast::<u16>(), v.len())
    };
    let mut e = Eingabe {
        alt: alt.to_string(),
        neu: None,
    };
    // SICHER: Vorlage und Zustand leben bis nach dem (modalen) Aufruf.
    let r = unsafe {
        DialogBoxIndirectParamW(
            GetModuleHandleW(None).ok().map(|h| HINSTANCE(h.0)),
            puffer.as_ptr().cast::<DLGTEMPLATE>(),
            Some(hwnd),
            Some(eingabe_rueckruf),
            LPARAM(&mut e as *mut Eingabe as isize),
        )
    };
    if r == 1 { e.neu } else { None }
}

unsafe extern "system" fn eingabe_rueckruf(
    dlg: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> isize {
    let feld = i32::from(eingabe::ID_FELD);
    match msg {
        WM_INITDIALOG => {
            // SICHER: `lparam` zeigt auf das `Eingabe` von `name_fragen`, das den Dialog überlebt.
            unsafe {
                SetWindowLongPtrW(dlg, GWLP_USERDATA, lparam.0);
                let e = &*(lparam.0 as *const Eingabe);
                let _ = SetDlgItemTextW(dlg, feld, &hs(&e.alt));
                if let Ok(f) = GetDlgItem(Some(dlg), feld) {
                    senden(f, EM_LIMITTEXT, eingabe::NAME_LAENGE, 0);
                    senden(f, EM_SETSEL, 0, -1);
                    let _ = SetFocus(Some(f));
                }
            }
            // Fokus selbst gesetzt
            0
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as u16;
            if id == eingabe::ID_OK {
                let mut puffer = [0u16; eingabe::NAME_LAENGE * 2 + 2];
                // SICHER: Puffer mit Länge; Windows schreibt höchstens so viel.
                let n = unsafe { GetDlgItemTextW(dlg, feld, &mut puffer) } as usize;
                let t = String::from_utf16_lossy(&puffer[..n.min(puffer.len())]);
                let t = t.trim();
                if eingabe::name_ok(t) {
                    // SICHER: Zeiger aus WM_INITDIALOG, Zustand lebt noch (modaler Dialog).
                    unsafe {
                        let e = GetWindowLongPtrW(dlg, GWLP_USERDATA) as *mut Eingabe;
                        if let Some(e) = e.as_mut() {
                            e.neu = Some(t.to_string());
                        }
                        let _ = EndDialog(dlg, 1);
                    }
                } else {
                    // SICHER: eigenes Steuerelement, nullterminierter Text.
                    let _ = unsafe {
                        SetDlgItemTextW(
                            dlg,
                            i32::from(eingabe::ID_TEXT),
                            &hs(tx(
                                "1 bis 64 Zeichen, ohne Anführungszeichen:",
                                "1 to 64 characters, without quotation marks:",
                            )),
                        )
                    };
                }
                return 1;
            }
            if id == eingabe::ID_ABBRECHEN {
                // SICHER: eigener Dialog.
                let _ = unsafe { EndDialog(dlg, 0) };
                return 1;
            }
            0
        }
        _ => 0,
    }
}

fn audio_aus_fragen(hwnd: HWND, name: &str) -> bool {
    let t = txf(
        "„{}“ deaktivieren?\n\nWindows und alle Apps können das Gerät dann nicht mehr \
         benutzen, bis Du es wieder aktivierst (Rechtsklick auf die Geräteauswahl). Braucht \
         Windows dafür Administratorrechte, fragt es nach.",
        "Disable “{}”?\n\nWindows and all apps can then no longer use the device until you \
         enable it again (right-click on the device list). If Windows needs administrator \
         rights for this, it asks.",
        &[&name],
    );
    // SICHER: eigenes Fenster als Eltern, nullterminierte Texte.
    let antwort = unsafe {
        MessageBoxW(
            Some(hwnd),
            &hs(&t),
            &hs(tx(
                "somika – Audiogerät deaktivieren",
                "somika – Disable audio device",
            )),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        )
    };
    antwort == IDYES
}

/// Audiogerät im eigenen Thread ein- oder ausschalten (eine UAC-Abfrage darf das Fenster nicht
/// blockieren); das Ergebnis kommt als WM_AUDIO_SCHALTER in die Hinweiszeile.
fn audio_schalten(hwnd: HWND, auftrag: admin::Auftrag, name: String) {
    let ziel = hwnd.0 as isize;
    let _ = std::thread::Builder::new()
        .name("somika-audio-schalter".into())
        .spawn(move || {
            let ergebnis =
                super::com::Com::starten_sta().and_then(|_com| super::admin::audio(&auftrag));
            let text = match ergebnis {
                Ok(code) => admin::auftrag_text(&auftrag, &name, code),
                Err(e) => txf(
                    "{}: nicht geändert ({})",
                    "{}: not changed ({})",
                    &[&name, &fehler(&e)],
                ),
            };
            let p = Box::into_raw(Box::new(text));
            let hwnd = HWND(ziel as *mut core::ffi::c_void);
            // SICHER: wie bei `frame_server`: Zeiger aus `Box::into_raw`, wird im Fenster mit
            // `Box::from_raw` übernommen oder hier freigegeben, wenn die Nachricht nicht hinausgeht.
            if unsafe { PostMessageW(Some(hwnd), WM_AUDIO_SCHALTER, WPARAM(0), LPARAM(p as isize)) }
                .is_err()
            {
                // SICHER: siehe oben.
                drop(unsafe { Box::from_raw(p) });
            }
        });
}

fn standard_entfernen_fragen(hwnd: HWND, name: &str) -> bool {
    let t = txf(
        "Alle für {} gespeicherten Standardwerte entfernen?\n\nDas betrifft alle Apps und \
         auch Werte, die in den Windows-Einstellungen (Kameras) gespeichert wurden. Danach nimmt \
         die Kamera wieder ihre eigenen Werte, sobald eine App sie neu öffnet.",
        "Remove all default values saved for {}?\n\nThis affects all apps and also values \
         saved in Windows Settings (Cameras). The camera then uses its own values again as \
         soon as an app opens it.",
        &[&name],
    );
    // SICHER: eigenes Fenster als Eltern, nullterminierte Texte.
    let antwort = unsafe {
        MessageBoxW(
            Some(hwnd),
            &hs(&t),
            &hs(tx(
                "somika – Kamera-Standardwerte",
                "somika – Camera default values",
            )),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        )
    };
    antwort == IDYES
}

/// Sprachauswahl in der Fußzeile (ab 0.4.6): „Automatisch (Windows)“ und alle 34 fest
/// eingebundenen Sprachen mit lateinischer Schrift. Ein Sprachwechsel speichert `[sprache] wahl=`
/// in `somika.ini` und öffnet das Fenster sofort in der neuen Sprache.
fn sprache_menue(hwnd: HWND) {
    use windows::Win32::UI::WindowsAndMessaging::{DestroyWindow, TPM_BOTTOMALIGN, TPM_LEFTALIGN};
    let Some((knopf, wahl_jetzt)) = zustand(hwnd).and_then(|z| {
        let z = z.try_borrow().ok()?;
        Some((z.fuss[0], z.sprache_wahl.clone()))
    }) else {
        return;
    };
    let erkannt = sprache::aus_windows(super::system::anzeigesprache());
    let auto_aktiv = wahl_jetzt
        .as_deref()
        .is_none_or(|w| w.trim().is_empty() || w.trim().eq_ignore_ascii_case("auto"));
    let manuell = if auto_aktiv {
        None
    } else {
        wahl_jetzt.as_deref().and_then(sprache::aus_code)
    };
    let haken = |an: bool| if an { MF_CHECKED } else { MF_UNCHECKED };
    let auto_text = txf(
        "Automatisch (Windows: {})",
        "Auto (Windows: {})",
        &[&erkannt.eigenname()],
    );
    // SICHER: Menü wird unten wieder zerstört; Texte sind nullterminierte HSTRINGs.
    let gewaehlt = unsafe {
        let Ok(m) = CreatePopupMenu() else {
            return;
        };
        let _ = AppendMenuW(m, MF_STRING | haken(auto_aktiv), 1, &hs(&auto_text));
        let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
        for (i, s) in sprache::ALLE.iter().enumerate() {
            let eintrag = format!("{} ({})", s.eigenname(), s.code());
            let _ = AppendMenuW(
                m,
                MF_STRING | haken(manuell == Some(*s)),
                i + 2,
                &hs(&eintrag),
            );
        }
        let mut r = RECT::default();
        let _ = GetWindowRect(knopf, &mut r);
        let w = TrackPopupMenu(
            m,
            TPM_RETURNCMD | TPM_LEFTALIGN | TPM_BOTTOMALIGN,
            r.left,
            r.top,
            None,
            hwnd,
            None,
        );
        let _ = DestroyMenu(m);
        w.0 as usize
    };
    let neu_wert: &str = match gewaehlt {
        0 => return,
        1 => "auto",
        n => match sprache::ALLE.get(n - 2) {
            Some(s) => s.code(),
            None => return,
        },
    };
    let neu_sprache = sprache::waehlen(Some(neu_wert), super::system::anzeigesprache());
    if let Some(Ok(mut z)) = zustand(hwnd).map(|z| z.try_borrow_mut()) {
        z.sprache_wahl = Some(neu_wert.to_string());
        z.nicht_speichern = false;
    }
    if neu_sprache != sprache::aktuell() {
        sprache::setzen(neu_sprache);
        NEUSTART.store(true, Ordering::Relaxed);
        // SICHER: eigenes Fenster; `starten` öffnet das Fenster sofort in der neuen Sprache.
        let _ = unsafe { DestroyWindow(hwnd) };
    } else {
        let mut ini = einstellungen::laden();
        ini.setzen(sprache::ABSCHNITT, sprache::SCHLUESSEL, neu_wert);
        let _ = einstellungen::speichern(&ini);
        if let Some(Ok(z)) = zustand(hwnd).map(|z| z.try_borrow()) {
            let text = if neu_wert == "auto" {
                txf(
                    "Sprache: Automatisch ({}).",
                    "Language: Auto ({}).",
                    &[&neu_sprache.eigenname()],
                )
            } else {
                txf("Sprache: {}.", "Language: {}.", &[&neu_sprache.eigenname()])
            };
            z.u().hinweis(&text);
        }
    }
}

fn zuruecksetzen(hwnd: HWND) {
    // SICHER: eigenes Fenster als Eltern, nullterminierte Texte.
    let antwort = unsafe {
        MessageBoxW(
            Some(hwnd),
            &hs(tx(
                "somika vergisst Fensterlage, Größe und Monitor (somika.ini wird gelöscht) und \
                setzt das Fenster mittig auf den Hauptmonitor.\n\nWindows-Einstellungen \
                (Lautstärke, Standardgeräte, Monoaudio, Bei Anrufen) bleiben, wie sie sind.\n\n\
                Zurücksetzen?",
                "somika forgets the window position, size and monitor (somika.ini is deleted) and \
                centres the window on the main monitor.\n\nWindows settings \
                (volume, default devices, mono audio, during calls) stay as they are.\n\n\
                Reset?",
            )),
            &hs(tx("somika – Zurücksetzen", "somika – Reset")),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        )
    };
    if antwort != IDYES {
        return;
    }
    let geloescht = einstellungen::zuruecksetzen();
    if let Some(Ok(mut z)) = zustand(hwnd).map(|z| z.try_borrow_mut()) {
        z.nicht_speichern = true;
        z.sprache_wahl = None;
        let t = if geloescht.is_empty() {
            tx(
                "Zurückgesetzt (es gab keine somika.ini). Die Lage wird bis zum nächsten Start nicht gespeichert.",
                "Reset (there was no somika.ini). The position is not saved until the next start.",
            )
        } else {
            tx(
                "Zurückgesetzt: somika.ini gelöscht. Die Lage wird bis zum nächsten Start nicht gespeichert.",
                "Reset: somika.ini deleted. The position is not saved until the next start.",
            )
        };
        z.u().hinweis(t);
    }
    if let Some(p) = einstellungen::platzieren(None, &monitor::alle(), standard_groesse) {
        let r = p.rechteck;
        // SICHER: eigenes Fenster; der Zustand ist nicht ausgeliehen (löst WM_SIZE aus).
        unsafe {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetWindowPos(
                hwnd,
                None,
                r.x,
                r.y,
                r.b,
                r.h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}

/// Fensterlage mit Monitor in somika.ini schreiben. Fehler werden übergangen: Das Fenster ist
/// schon zu, und ohne Datei startet somika beim nächsten Mal einfach mittig.
fn lage_speichern(normal: RECT, maximiert: bool, mut ini: einstellungen::Ini) {
    if let Some(m) = monitor::zu_rechteck(&normal) {
        Fensterlage::merken(monitor::rechteck(&normal), maximiert, &m).in_ini(&mut ini);
    }
    let _ = einstellungen::speichern(&ini);
}

/// Steuerelemente eines Audio-Bereichs anlegen (in Tab-Reihenfolge).
fn felder_anlegen(hwnd: HWND, seite: Seite) -> windows::core::Result<Felder> {
    let t = WS_TABSTOP.0;
    let st = SS_ZEILE;
    // Werte (Gerätenamen, Meldungen): „&“ ist ein Zeichen, kein Zugriffstasten-Zeichen
    let wert = SS_ZEILE | SS_NOPREFIX;
    let statik = w!("STATIC");
    let knopf = w!("BUTTON");
    let b = seite.basis();
    let aus = seite.ausgabe();
    // Zugriffstasten Deutsch: Ausgabe A G S L U B O I W T; Eingabe E R D M V N H F; Mixer X;
    // Kamera K C Ö P; Fuß Z Ü. Englisch (ab 0.4.5): Output O D S V M B U W I T; Input N F L E G
    // A H P; Mixer X; Camera C R Y; Fuß K (About). Ohne Taste: Kamera „Open in Windows“, „Reset“.
    let (titel, geraet, standard, laut, stumm, windows) = if aus {
        (
            tx("&AUSGABE", "&OUTPUT"),
            tx("&Gerät", "&Device"),
            tx("Als &Standard", "&Set as default"),
            tx("&Lautstärke", "&Volume"),
            tx("St&umm", "&Mute"),
            tx("In &Windows öffnen", "Open &in Windows"),
        )
    } else {
        (
            tx("&EINGABE", "I&NPUT"),
            tx("Gerät", "Device"),
            tx("Als Standar&d", "Set as de&fault"),
            tx("Lautstä&rke", "Vo&lume"),
            tx("Stu&mm", "Mut&e"),
            tx("In Windows ö&ffnen", "O&pen in Windows"),
        )
    };
    let titel = kind(hwnd, statik, titel, st, 0)?;
    let geraet_text = kind(hwnd, statik, geraet, st, 0)?;
    let geraet = kind(
        hwnd,
        w!("COMBOBOX"),
        "",
        t | CBS_DROPDOWNLIST as u32 | WS_VSCROLL.0,
        b + V_GERAET,
    )?;
    let rolle_text = kind(hwnd, statik, tx("Rolle", "Role"), st, 0)?;
    let rolle = kind(hwnd, statik, "", wert, 0)?;
    let als_standard = kind(
        hwnd,
        knopf,
        standard,
        t | BS_PUSHBUTTON as u32,
        b + V_ALS_STANDARD,
    )?;
    let laut_text = kind(hwnd, statik, laut, st, 0)?;
    let laut_regler = kind(hwnd, TRACKBAR_CLASSW, "", t | TBS_NOTICKS, 0)?;
    let laut_zahl = kind(hwnd, statik, "", wert | SS_RIGHT, 0)?;
    let stumm = kind(hwnd, knopf, stumm, t | BS_AUTOCHECKBOX as u32, b + V_STUMM)?;
    let (zweit_text, zweit) = if aus {
        (
            kind(hwnd, statik, tx("&Balance", "&Balance"), st, 0)?,
            kind(hwnd, TRACKBAR_CLASSW, "", t | TBS_AUTOTICKS | TBS_BOTH, 0)?,
        )
    } else {
        (
            kind(hwnd, statik, tx("Pegel", "Level"), st, 0)?,
            kind(hwnd, statik, "", SS_OWNERDRAW, 0)?,
        )
    };
    let boost = if aus {
        None
    } else {
        Some([
            kind(hwnd, statik, tx("&Verstärkung", "&Gain"), st, 0)?,
            kind(hwnd, TRACKBAR_CLASSW, "", t | TBS_NOTICKS, 0)?,
            kind(hwnd, statik, "", wert | SS_RIGHT, 0)?,
        ])
    };
    let format_text = kind(hwnd, statik, tx("Format", "Format"), st, 0)?;
    let format = kind(hwnd, statik, "", wert | SS_NOTIFY, 0)?;
    // Ausgabe: Monoaudio; Eingabe: Bei Anrufen (ab 0.1.10)
    let (mono, ducking) = if aus {
        let k = kind(
            hwnd,
            knopf,
            tx("Mon&oaudio", "Mono a&udio"),
            t | BS_AUTOCHECKBOX as u32,
            b + V_MONO,
        )?;
        let w = kind(
            hwnd,
            knopf,
            tx("&In Windows umschalten", "S&witch in Windows"),
            t | BS_PUSHBUTTON as u32,
            b + V_MONO_WINDOWS,
        )?;
        (Some([k, w]), None)
    } else {
        let text = kind(hwnd, statik, tx("Bei A&nrufen", "During c&alls"), st, 0)?;
        let liste = kind(
            hwnd,
            w!("COMBOBOX"),
            "",
            t | CBS_DROPDOWNLIST as u32 | WS_VSCROLL.0,
            b + V_DUCKING,
        )?;
        for stufe in steuerung::ducking_stufen() {
            let h = hs(stufe);
            senden(liste, CB_ADDSTRING, 0, h.as_ptr() as isize);
        }
        (None, Some([text, liste]))
    };
    // links unten: Testton (Ausgabe) bzw. Mikrofon anhören (Eingabe)
    let testton = Some(kind(
        hwnd,
        knopf,
        if aus {
            tx("▶ &Testton", "▶ &Test tone")
        } else {
            tx("Mikrofon an&hören", "Listen to microp&hone")
        },
        t | BS_PUSHBUTTON as u32,
        b + V_TESTTON,
    )?);
    let windows = kind(
        hwnd,
        knopf,
        windows,
        t | BS_PUSHBUTTON as u32,
        b + V_WINDOWS,
    )?;
    senden(laut_regler, TBM_SETRANGEMIN, 0, 0);
    senden(laut_regler, TBM_SETRANGEMAX, 1, 100);
    senden(laut_regler, TBM_SETPAGESIZE, 0, 10);
    // Bildschirmleser (ab 0.4.4): Ausgabe und Eingabe unterscheidbar
    let bereich = if aus {
        tx("Ausgabe", "Output")
    } else {
        tx("Eingabe", "Input")
    };
    zugang::name(geraet, &txf("{}: Gerät", "{}: Device", &[&bereich]));
    zugang::name(
        laut_regler,
        &txf("{}: Lautstärke", "{}: Volume", &[&bereich]),
    );
    zugang::name(stumm, &txf("{}: Stumm", "{}: Mute", &[&bereich]));
    if !aus {
        zugang::name(zweit, tx("Eingabe: Pegel", "Input: Level"));
    }
    if aus {
        senden(zweit, TBM_SETRANGEMIN, 0, -100);
        senden(zweit, TBM_SETRANGEMAX, 1, 100);
        senden(zweit, TBM_SETPAGESIZE, 0, 10);
        senden(zweit, TBM_SETTICFREQ, 100, 0);
    }
    Ok(Felder {
        titel,
        geraet_text,
        geraet,
        rolle_text,
        rolle,
        als_standard,
        laut_text,
        laut: laut_regler,
        laut_zahl,
        stumm,
        zweit_text,
        zweit,
        format_text,
        format,
        boost,
        mono,
        ducking,
        testton,
        windows,
    })
}

/// Fehlermeldung als Meldungsfenster (im Fenstermodus gibt es keine Konsole).
pub fn meldung(text: &str) {
    // SICHER: nullterminierte Texte, kein Elternfenster.
    unsafe { MessageBoxW(None, &hs(text), w!("somika"), MB_OK | MB_ICONERROR) };
}

/// Fenster öffnen und die Nachrichtenschleife bis zum Schließen ausführen. Bei einem
/// Sprachwechsel im Fußzeilen-Menü wird das Fenster sofort in der neuen Sprache neu geöffnet.
pub fn starten(version: &str) -> Result<(), String> {
    let e = |x: windows::core::Error| fehler(&x);
    let icc = INITCOMMONCONTROLSEX {
        dwSize: core::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_BAR_CLASSES | ICC_STANDARD_CLASSES,
    };
    // SICHER: Zeiger auf lokale Struktur.
    let _ = unsafe { InitCommonControlsEx(&icc) };
    // SICHER: Modul der eigenen exe.
    let instanz: HINSTANCE = unsafe { GetModuleHandleW(None) }.map_err(e)?.into();
    let klasse = WNDCLASSEXW {
        cbSize: core::mem::size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(fensterfunktion),
        hInstance: instanz,
        // SICHER: Systemcursor.
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW) }.map_err(e)?,
        // SICHER: Systemfarbe, gehört Windows.
        hbrBackground: unsafe { GetSysColorBrush(COLOR_BTNFACE) },
        lpszClassName: w!("somika.fenster"),
        ..Default::default()
    };
    // SICHER: Zeiger auf lokale, vollständig gefüllte Struktur.
    if unsafe { RegisterClassExW(&klasse) } == 0 {
        return Err(e(windows::core::Error::from_thread()));
    }
    grossbild::registrieren(instanz).map_err(e)?;
    loop {
        if !fenster_lauf(version, instanz)? {
            return Ok(());
        }
    }
}

fn fenster_lauf(version: &str, instanz: HINSTANCE) -> Result<bool, String> {
    let e = |x: windows::core::Error| fehler(&x);
    let titel = format!("somika {version}");
    let stil = FENSTER_STIL;

    // Startplatz: gemerkter Monitor und Lage aus somika.ini, sonst Hauptmonitor mittig mit
    // 1180 × 720 DIP (höchstens 80 % der Arbeitsfläche). Das Fenster wird gleich dort angelegt,
    // damit es von Anfang an die Skalierung dieses Monitors hat (kein WM_DPICHANGED beim Start).
    let ini = einstellungen::laden();
    let sprache_wahl = ini
        .wert(sprache::ABSCHNITT, sprache::SCHLUESSEL)
        .map(str::to_string);
    sprache::setzen(sprache::waehlen(
        sprache_wahl.as_deref(),
        super::system::anzeigesprache(),
    ));
    let gemerkt = Fensterlage::aus_ini(&ini);
    let standard = standard_groesse;
    let platz = einstellungen::platzieren(gemerkt.as_ref(), &monitor::alle(), standard);
    let (px, py, pb, ph) = match platz {
        Some(p) => (p.rechteck.x, p.rechteck.y, p.rechteck.b, p.rechteck.h),
        None => {
            let (b, h) = standard(96);
            (100, 100, b, h)
        }
    };
    let maximiert = platz.is_some_and(|p| p.maximiert);
    // SICHER: registrierte Klasse, nullterminierte Texte.
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_CONTROLPARENT,
            w!("somika.fenster"),
            &hs(&titel),
            stil,
            px,
            py,
            pb,
            ph,
            None,
            None,
            Some(instanz),
            None,
        )
    }
    .map_err(e)?;
    // SICHER: Aufruf ohne Zeiger.
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);

    let aus = Bereich::neu(
        Seite::Ausgabe,
        felder_anlegen(hwnd, Seite::Ausgabe).map_err(e)?,
    );
    let ein = Bereich::neu(
        Seite::Eingabe,
        felder_anlegen(hwnd, Seite::Eingabe).map_err(e)?,
    );
    let statik = w!("STATIC");
    // Zugriffstasten Kamera: K (Titel → Auswahl), C (Vorschau), Ö (In Windows öffnen)
    let knopf_k = WS_TABSTOP.0 | BS_PUSHBUTTON as u32;
    let kamera = KameraAnzeige {
        titel: kind(hwnd, statik, tx("&KAMERA", "&CAMERA"), SS_ZEILE, 0).map_err(e)?,
        geraet_text: kind(hwnd, statik, tx("Gerät", "Device"), SS_ZEILE, 0).map_err(e)?,
        geraet: kind(
            hwnd,
            w!("COMBOBOX"),
            "",
            WS_TABSTOP.0 | CBS_DROPDOWNLIST as u32 | WS_VSCROLL.0,
            ID_KAMERA,
        )
        .map_err(e)?,
        bild: kind(hwnd, statik, "", SS_OWNERDRAW | SS_NOTIFY, ID_BILD).map_err(e)?,
        status: kind(hwnd, statik, "", SS_ZEILE | SS_NOPREFIX | SS_NOTIFY, 0).map_err(e)?,
        zeilen: kamera_zeilen(hwnd).map_err(e)?,
        weitere_knopf: kind(
            hwnd,
            w!("BUTTON"),
            tx("▸ Weitere Regler", "▸ More controls"),
            WS_TABSTOP.0 | BS_PUSHBUTTON as u32,
            ID_WEITERE,
        )
        .map_err(e)?,
        aufgeklappt: false,
        stand: Vec::new(),
        stand_link: None,
        anhalten: kind(
            hwnd,
            w!("BUTTON"),
            tx("■ Vors&chau anhalten", "■ Stop p&review"),
            knopf_k,
            ID_VORSCHAU,
        )
        .map_err(e)?,
        windows: kind(
            hwnd,
            w!("BUTTON"),
            tx("In Windows &öffnen", "Open in Windows"),
            knopf_k,
            ID_KAMERA_WINDOWS,
        )
        .map_err(e)?,
        standard: kind(
            hwnd,
            w!("BUTTON"),
            tx("Für alle A&pps speichern", "Appl&y to all apps"),
            knopf_k,
            ID_STANDARD,
        )
        .map_err(e)?,
        entfernen: kind(hwnd, w!("BUTTON"), "↺", knopf_k, ID_STANDARD_WEG).map_err(e)?,
        gross: kind(
            hwnd,
            w!("BUTTON"),
            tx("⤢ Groß", "⤢ Large"),
            knopf_k,
            ID_GROSS,
        )
        .map_err(e)?,
        speichert: false,
        liste: Vec::new(),
        geladen: false,
        gewaehlt: None,
        vorschau: None,
        angehalten: false,
        gescheitert: None,
        fehler_code: 0,
        seiten: Cell::new((0, 0)),
        status_gezeigt: false,
    };
    let hinweis = kind(hwnd, statik, "", SS_ZEILE | SS_NOPREFIX, 0).map_err(e)?;
    zugang::name(hinweis, tx("Hinweis", "Notice"));
    zugang::live_region(hinweis);
    zugang::name(
        kamera.bild,
        tx(
            "Kamerabild (Doppelklick: groß)",
            "Camera picture (double-click: large)",
        ),
    );
    // Mixer zuletzt: Alt+X springt zum ersten Regler (die Zeilen folgen in der Tab-Reihenfolge)
    let mixer = MixerAnzeige {
        titel: kind(
            hwnd,
            statik,
            tx("LAUTSTÄRKEMI&XER", "VOLUME MI&XER"),
            SS_ZEILE,
            0,
        )
        .map_err(e)?,
        rest: kind(hwnd, statik, "", SS_ZEILE | SS_NOPREFIX, 0).map_err(e)?,
        zeilen: Vec::new(),
        quelle: None,
        apps: Vec::new(),
        gescheitert: None,
    };
    let knopf_stil = WS_TABSTOP.0 | BS_PUSHBUTTON as u32;
    let sprache_text = format!("{} ▾", sprache::aktuell().code().to_ascii_uppercase());
    let fuss = [
        kind(hwnd, w!("BUTTON"), &sprache_text, knopf_stil, ID_SPRACHE).map_err(e)?,
        kind(
            hwnd,
            w!("BUTTON"),
            tx("&Zurücksetzen …", "Reset …"),
            knopf_stil,
            ID_ZURUECKSETZEN,
        )
        .map_err(e)?,
        kind(
            hwnd,
            w!("BUTTON"),
            tx("&Über somika", "About somi&ka"),
            knopf_stil,
            ID_INFO,
        )
        .map_err(e)?,
    ];
    zugang::name(
        fuss[0],
        &txf(
            "Sprache: {}",
            "Language: {}",
            &[&sprache::aktuell().eigenname()],
        ),
    );
    let mut tipp_ziele = vec![aus.f.geraet, aus.f.format, ein.f.geraet, ein.f.format];
    tipp_ziele.extend(fuss);
    tipp_ziele.extend(ein.f.boost.map(|[_, regler, _]| regler));
    tipp_ziele.extend(aus.f.mono.into_iter().flatten());
    tipp_ziele.extend(ein.f.ducking.map(|[_, liste]| liste));
    tipp_ziele.extend([
        kamera.geraet,
        kamera.status,
        kamera.anhalten,
        kamera.windows,
        kamera.standard,
        kamera.entfernen,
        kamera.gross,
    ]);
    tipp_ziele.extend(kamera.zeilen.iter().flat_map(|z| [z.regler, z.auswahl]));
    tipp_ziele.push(kamera.weitere_knopf);
    let tipp = tooltip(hwnd, &tipp_ziele);
    let mut z = Zustand {
        hwnd,
        dpi,
        schrift: HFONT::default(),
        masse: Masse {
            zeile: 28,
            beschriftung: 80,
            zahl: 28,
            stumm: 64,
            knopf: 120,
            kaestchen: 96,
        },
        aus,
        ein,
        kamera,
        _mf: MediaFoundation::starten().ok(),
        regler_masse: ReglerMasse::default(),
        hinweis,
        takt: 0,
        geraete_melder: audio::geraete_aufzaehler()
            .and_then(|a| GeraeteAnmeldung::neu(a, hwnd))
            .ok(),
        testton_laeuft: false,
        anhoeren: None,
        modus: Modus::Hell,
        tipp,
        minimiert: false,
        mixer,
        fuss,
        sprache_wahl,
        version: version.to_string(),
        nicht_speichern: false,
        normal: Cell::new(RECT {
            left: px,
            top: py,
            right: px + pb,
            bottom: py + ph,
        }),
        maximiert: Cell::new(false),
        gross: None,
        bildlauf: Cell::new(0),
        bildlauf_max: Cell::new(0),
        kamerafenster: einstellungen::Kamerafenster::aus_ini(&ini),
    };
    z.schrift_setzen();
    let kn = z.knoepfe();
    let k = z.kamera.kaestchen();
    z.modus = farben_anwenden(
        hwnd,
        [&z.aus.f, &z.ein.f],
        &k,
        &kn,
        &z.kamera.listen(),
        z.tipp,
    );
    z.u().hinweis(tx(
        "Änderungen wirken sofort in Windows.",
        "Changes take effect in Windows immediately.",
    ));
    if let Some([k, w]) = z.aus.f.mono {
        let u = z.u();
        u.tipp_setzen(
            k,
            tx(
                "Monoaudio (Barrierefreiheit › Audio): links und rechts zusammen. somika speichert \
                 die Einstellung; Windows übernimmt sie erst nach Ab- und Anmelden.",
                "Mono audio (Accessibility › Audio): left and right combined. somika saves the \
                 setting; Windows applies it only after signing out and in.",
            ),
        );
        u.tipp_setzen(
            w,
            tx(
                "Öffnet Barrierefreiheit › Audio; dort wirkt das Umschalten sofort.",
                "Opens Accessibility › Audio; switching there takes effect immediately.",
            ),
        );
    }
    z.u().tipp_setzen(
        z.fuss[0],
        &txf(
            "Sprache wählen (aktuell: {}).",
            "Choose language (current: {}).",
            &[&sprache::aktuell().eigenname()],
        ),
    );
    z.u().tipp_setzen(
        z.fuss[1],
        tx(
            "Vergisst Fensterlage und Monitor (löscht somika.ini). Windows-Einstellungen bleiben, \
             wie sie sind.",
            "Forgets window position and monitor (deletes somika.ini). Windows settings stay as \
             they are.",
        ),
    );
    z.u().tipp_setzen(
        z.fuss[2],
        tx(
            "Version, Hersteller, Lizenz, Updates (F1)",
            "Version, manufacturer, licence, updates (F1)",
        ),
    );
    if let Some([_, liste]) = z.ein.f.ducking {
        z.u().tipp_setzen(
            liste,
            tx(
                "Was Windows mit anderen Tönen macht, wenn es ein Gespräch erkennt \
                 (Systemsteuerung › Sound › Kommunikation).",
                "What Windows does with other sounds when it detects a call \
                 (Control Panel › Sound › Communications).",
            ),
        );
    }
    z.u().tipp_setzen(
        z.kamera.anhalten,
        tx(
            "Hält die Vorschau an und gibt die Kamera frei. Beim Minimieren hält somika sie selbst an.",
            "Stops the preview and frees the camera. somika stops it by itself when minimised.",
        ),
    );
    // Schild-Symbol: diese zwei Knöpfe fragen nach Administratorrechten (ab 0.3.4)
    for k in [z.kamera.standard, z.kamera.entfernen] {
        senden(k, BCM_SETSHIELD, 0, 1);
    }
    z.u().tipp_setzen(
        z.kamera.standard,
        tx(
            "Speichert die jetzigen Werte als Standard für alle Apps (wie Einstellungen › Kameras); \
             sie gelten, sobald eine App die Kamera öffnet. Braucht Administratorrechte (UAC).",
            "Saves the current values as defaults for all apps (like Settings › Cameras); they \
             apply as soon as an app opens the camera. Needs administrator rights (UAC).",
        ),
    );
    z.u().tipp_setzen(
        z.kamera.entfernen,
        tx(
            "Gespeicherte Standardwerte dieser Kamera entfernen (für alle Apps; braucht \
             Administratorrechte)",
            "Remove the saved default values of this camera (for all apps; needs administrator \
             rights)",
        ),
    );
    z.u().tipp_setzen(
        z.kamera.gross,
        tx(
            "Kamerabild groß in einem eigenen Fenster (F11 oder Doppelklick auf die Vorschau). \
             Dort: F11 oder Doppelklick für Vollbild, Rechtsklick für Spiegeln, Raster und mehr.",
            "Camera picture large in its own window (F11 or double-click on the preview). \
             There: F11 or double-click for full screen, right-click for mirror, grid and more.",
        ),
    );
    z.u().tipp_setzen(
        z.kamera.windows,
        tx(
            "Öffnet Einstellungen › Bluetooth und Geräte › Kameras (nach „gesperrt“: Datenschutz › \
             Kamera).",
            "Opens Settings › Bluetooth & devices › Cameras (after “blocked”: Privacy › Camera).",
        ),
    );
    z.liste_laden();
    z.mixer_lesen();
    z.mixer_takt();
    z.kamera_liste();
    let takt_ms = if z.geraete_melder.is_some() {
        TAKT_MELDER_MS
    } else {
        TAKT_MS
    };
    let zeiger = Box::into_raw(Box::new(RefCell::new(z)));
    // SICHER: Zeiger bleibt gültig, bis er nach der Nachrichtenschleife wieder übernommen wird.
    unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, zeiger as isize) };

    // SICHER: eigenes Fenster; der Zustand ist nicht ausgeliehen.
    unsafe {
        // Der erste Aufruf kann von Windows durch die Startangaben des Aufrufers (Explorer,
        // Verknüpfung) ersetzt werden; Maximieren daher als zweiter Aufruf.
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        if maximiert {
            let _ = ShowWindow(hwnd, SW_SHOWMAXIMIZED);
        }
        SetTimer(Some(hwnd), TAKT, takt_ms, None);
    }

    let mut msg = MSG::default();
    // SICHER: Standard-Nachrichtenschleife; IsDialogMessageW für Tab-Taste und Zugriffstasten.
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            // F11 im Hauptfenster (auch in einem Steuerelement): großes Kamerafenster
            if msg.message == WM_KEYDOWN
                && msg.wParam.0 == VK_F11.0 as usize
                && (msg.hwnd == hwnd || IsChild(hwnd, msg.hwnd).as_bool())
            {
                let _ = PostMessageW(Some(hwnd), WM_COMMAND, WPARAM(ID_GROSS as usize), LPARAM(0));
                continue;
            }
            if IsDialogMessageW(hwnd, &msg).as_bool() {
                // Tab, Pfeiltasten, Zugriffstasten: das Feld mit dem Fokus zeigen (Bildlauf)
                if msg.message == WM_KEYDOWN || msg.message == WM_SYSCHAR {
                    let _ = PostMessageW(Some(hwnd), WM_FOKUS, WPARAM(0), LPARAM(0));
                }
            } else {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
    }
    // SICHER: Zeiger aus Box::into_raw oben, das Fenster gibt es nicht mehr.
    let z = unsafe { Box::from_raw(zeiger) }.into_inner();
    if !z.nicht_speichern {
        let mut ini = ini;
        if let Some(w) = &z.sprache_wahl {
            ini.setzen(sprache::ABSCHNITT, sprache::SCHLUESSEL, w);
        }
        z.kamerafenster.in_ini(&mut ini);
        lage_speichern(z.normal.get(), z.maximiert.get(), ini);
    }
    Ok(NEUSTART.swap(false, Ordering::Relaxed))
}
