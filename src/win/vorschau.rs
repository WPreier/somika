// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Kamera-Vorschau (M3-1, ab 0.2.1): eigener Thread liest Bilder mit dem Source Reader von Media
//! Foundation, lässt sie von Windows in RGB32 umwandeln und legt jeweils das neueste Bild ab; das
//! Fenster malt es mit GDI (`super::fenster`). Nichts wird gespeichert oder weitergegeben.
//!
//! Format: das größte bis 1280 × 720 (bei großem Kamerafenster bis 1920 × 1080, ab 0.4.2) mit
//! mindestens 15 Bildern/s (`crate::vorschau`). Der
//! Thread endet, sobald `Vorschau` fallen gelassen wird (er wird nicht abgewartet, damit das
//! Fenster nie hängt; er gibt die Kamera nach dem nächsten Bild frei).
//!
//! Ab 0.2.3 (M3-2) stellt derselbe Thread auch die Regler der Kamera (`super::kamera::Steuer`):
//! Er meldet sie mit `WM_REGLER`, führt die Befehle des Fensters zwischen zwei Bildern aus und
//! liest die Werte jede Sekunde nach (bei „Auto“ ändert die Kamera sie selbst).
//!
//! Ab 0.2.7 (M3-4): Meldet die Kamera eine Drehung (`MF_MT_VIDEO_ROTATION`, z. B. eingebaute
//! Kameras in Tablets), dreht der Thread das Bild aufrecht. Eine Wache (eigener kurzer Thread)
//! beendet die Quelle, wenn die Kamera zu lange kein Bild liefert oder die Vorschau beendet
//! wurde, während der Thread auf ein Bild wartet; so bleibt die Kamera nie belegt.

use super::com::{Com, MediaFoundation};
use super::fehler;
use super::kamera::Steuer;
use crate::regler::{Befehl, Info};
use crate::vorschau::{self, Typ};
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{E_FAIL, HWND, LPARAM, WPARAM};
use windows::Win32::Media::MediaFoundation::{
    IMF2DBuffer2, IMFAttributes, IMFMediaSource, IMFMediaType, IMFSample, IMFSourceReader,
    MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
    MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK, MF_E_INVALIDMEDIATYPE,
    MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE, MF_MT_MAJOR_TYPE, MF_MT_SUBTYPE,
    MF_MT_VIDEO_ROTATION, MF_SOURCE_READER_ALL_STREAMS,
    MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, MF_SOURCE_READER_FIRST_VIDEO_STREAM,
    MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED, MF_SOURCE_READERF_ENDOFSTREAM,
    MF_SOURCE_READERF_ERROR, MF2DBuffer_LockFlags_Read, MFCreateAttributes, MFCreateDeviceSource,
    MFCreateMediaType, MFCreateSourceReaderFromMediaSource, MFGetStrideForBitmapInfoHeader,
    MFMediaType_Video, MFVideoFormat_RGB32,
};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use windows::core::{HSTRING, Interface, Result};

/// Ein neues Bild liegt bereit (`lparam` = Nummer der Vorschau).
pub const WM_BILD: u32 = WM_APP + 6;
/// Vorschau beendet (`wparam` 1 = Fehler, `lparam` = Nummer der Vorschau).
pub const WM_VORSCHAU_ENDE: u32 = WM_APP + 7;
/// Regler gelesen oder geändert (`lparam` = Nummer der Vorschau, ab 0.2.3).
pub const WM_REGLER: u32 = WM_APP + 8;
/// So oft liest der Thread die Regler nach.
const NACHLESEN: Duration = Duration::from_secs(1);
/// So lange darf das erste Bild dauern (manche Kameras brauchen beim Start einige Sekunden).
const ZEITLIMIT_START: Duration = Duration::from_secs(10);
/// So lange darf danach ein Bild ausbleiben (bei wenig Licht liefern Kameras bis 5 Bilder/s).
const ZEITLIMIT: Duration = Duration::from_secs(5);
/// So oft schaut die Wache nach.
const WACHE_TAKT: Duration = Duration::from_millis(200);

/// Das neueste Bild: 32 Bit je Bildpunkt (BGRX), Zeilen von oben nach unten.
#[derive(Default)]
pub struct Bild {
    pub b: u32,
    pub h: u32,
    pub pixel: Vec<u8>,
}

impl Bild {
    /// Passen Größe und Daten zusammen (sonst nicht malen)?
    pub fn gueltig(&self) -> bool {
        vorschau::groesse_ok(self.b, self.h, self.pixel.len())
    }
}

#[derive(Default)]
struct Geteilt {
    bild: Mutex<Bild>,
    typ: Mutex<Option<Typ>>,
    /// Drehung im Uhrzeigersinn, mit der die Bilder aufrecht stehen (0, 90, 180, 270)
    drehung: AtomicU32,
    fehler: Mutex<(String, u32)>,
    /// Ein WM_BILD ist unterwegs (nicht für jedes Bild eine Nachricht)
    gemeldet: AtomicBool,
    /// Regler der Kamera mit aktuellem Stand
    regler: Mutex<Vec<Info>>,
    /// Befehle des Fensters, noch nicht ausgeführt
    befehle: Mutex<Vec<Befehl>>,
    /// Letzter Fehler beim Setzen eines Reglers (abgeholt vom Fenster)
    regler_fehler: Mutex<Option<String>>,
}

static NUMMER: AtomicUsize = AtomicUsize::new(1);

pub struct Vorschau {
    nummer: usize,
    link: String,
    /// Größte Bildfläche (`vorschau::HOECHSTENS` oder `HOECHSTENS_GROSS`)
    hoechstens: u64,
    stopp: Arc<AtomicBool>,
    geteilt: Arc<Geteilt>,
}

impl Vorschau {
    /// Vorschau der Kamera mit diesem symbolischen Link starten; Nachrichten an `hwnd`. Das
    /// Format ist das größte bis zur Fläche `hoechstens` (`vorschau::typ_waehlen`). `warten`: so
    /// lange vor dem Öffnen warten (Formatwechsel derselben Kamera: die alte Vorschau gibt sie
    /// erst frei, ab 0.4.2).
    pub fn starten(link: &str, hwnd: HWND, hoechstens: u64, warten: Duration) -> Self {
        let nummer = NUMMER.fetch_add(1, Ordering::Relaxed);
        let stopp = Arc::new(AtomicBool::new(false));
        let geteilt = Arc::new(Geteilt::default());
        let (s, g, l) = (stopp.clone(), geteilt.clone(), link.to_string());
        let ziel = hwnd.0 as isize;
        let gestartet = std::thread::Builder::new()
            .name("somika-vorschau".into())
            .spawn(move || {
                let hwnd = HWND(ziel as *mut core::ffi::c_void);
                let bis = Instant::now() + warten;
                while Instant::now() < bis {
                    if s.load(Ordering::Relaxed) {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                let ergebnis = laufen(&l, &g, &s, hwnd, nummer, hoechstens);
                if let Err(e) = &ergebnis
                    && let Ok(mut f) = g.fehler.lock()
                {
                    *f = (fehler(e), e.code().0 as u32);
                }
                if !s.load(Ordering::Relaxed) {
                    // SICHER: Nachricht mit Zahlen an das Fenster; ist es schon zu, geht sie verloren.
                    let _ = unsafe {
                        PostMessageW(
                            Some(hwnd),
                            WM_VORSCHAU_ENDE,
                            WPARAM(usize::from(ergebnis.is_err())),
                            LPARAM(nummer as isize),
                        )
                    };
                }
            });
        if let Err(e) = gestartet
            && let Ok(mut f) = geteilt.fehler.lock()
        {
            *f = (e.to_string(), 0);
        }
        Self {
            nummer,
            link: link.to_string(),
            hoechstens,
            stopp,
            geteilt,
        }
    }

    pub fn nummer(&self) -> usize {
        self.nummer
    }

    pub fn link(&self) -> &str {
        &self.link
    }

    pub fn hoechstens(&self) -> u64 {
        self.hoechstens
    }

    /// Format der laufenden Vorschau (None, solange die Kamera startet).
    pub fn typ(&self) -> Option<Typ> {
        self.geteilt.typ.lock().ok().and_then(|t| *t)
    }

    /// Wie weit die Vorschau die Bilder dreht (0, 90, 180, 270 Grad im Uhrzeigersinn).
    pub fn drehung(&self) -> u32 {
        self.geteilt.drehung.load(Ordering::Relaxed)
    }

    /// Fehlertext und HRESULT, nachdem die Vorschau mit Fehler endete.
    pub fn fehler(&self) -> (String, u32) {
        self.geteilt
            .fehler
            .lock()
            .map(|f| f.clone())
            .unwrap_or_default()
    }

    /// Regler der Kamera (leer, solange die Kamera startet oder keine hat).
    pub fn regler(&self) -> Vec<Info> {
        self.geteilt
            .regler
            .lock()
            .map(|r| r.clone())
            .unwrap_or_default()
    }

    /// Befehl an die Kamera (wird zwischen zwei Bildern ausgeführt).
    pub fn befehl(&self, b: Befehl) {
        if let Ok(mut l) = self.geteilt.befehle.lock() {
            // ein neuer Wert für denselben Regler ersetzt den alten (Schieben erzeugt viele)
            if let Befehl::Wert(i, _) = b {
                l.retain(|x| !matches!(x, Befehl::Wert(j, _) if *j == i));
            }
            l.push(b);
        }
    }

    /// Fehler beim Setzen abholen.
    pub fn regler_fehler(&self) -> Option<String> {
        self.geteilt
            .regler_fehler
            .lock()
            .ok()
            .and_then(|mut f| f.take())
    }

    /// WM_BILD abgeholt: das nächste Bild darf wieder eine Nachricht schicken.
    pub fn abgeholt(&self) {
        self.geteilt.gemeldet.store(false, Ordering::Relaxed);
    }

    /// Mit dem neuesten Bild arbeiten (None: noch keines). Der Thread sperrt nur kurz zum
    /// Austauschen der Puffer.
    pub fn mit_bild<R>(&self, f: impl FnOnce(&Bild) -> R) -> Option<R> {
        let b = self.geteilt.bild.lock().ok()?;
        b.gueltig().then(|| f(&b))
    }
}

impl Drop for Vorschau {
    fn drop(&mut self) {
        self.stopp.store(true, Ordering::Relaxed);
    }
}

fn attribute(n: u32) -> Result<IMFAttributes> {
    let mut a: Option<IMFAttributes> = None;
    // SICHER: Ausgabezeiger auf lokale Variable.
    unsafe { MFCreateAttributes(&mut a, n)? };
    a.ok_or_else(|| windows::core::Error::from_hresult(E_FAIL))
}

/// Oberer und unterer Teil eines 64-Bit-Attributs (Größe, Bildrate).
fn paar(w: u64) -> (u32, u32) {
    ((w >> 32) as u32, w as u32)
}

fn typ_von(t: &IMFMediaType) -> Typ {
    // SICHER: Lesen von Attributen mit Zeigern auf Konstanten.
    let (b, h) = paar(unsafe { t.GetUINT64(&MF_MT_FRAME_SIZE) }.unwrap_or(0));
    // SICHER: wie oben.
    let rate = paar(unsafe { t.GetUINT64(&MF_MT_FRAME_RATE) }.unwrap_or(0));
    Typ { b, h, rate }
}

/// Größe und Zeilenabstand des aktuellen Ausgabeformats (RGB32).
fn ausgabe(leser: &IMFSourceReader, strom: u32) -> Result<(u32, u32, i32)> {
    // SICHER: Aufrufe mit Zahlen und Zeigern auf Konstanten.
    unsafe {
        let t = leser.GetCurrentMediaType(strom)?;
        let (b, h) = paar(t.GetUINT64(&MF_MT_FRAME_SIZE)?);
        // Fehlt die Angabe, ist RGB von unten nach oben gespeichert (negativer Abstand,
        // Microsoft „Image Stride“); so liefert es z. B. die Logitech C920 (W-38, 0.2.2).
        let schritt = match t.GetUINT32(&MF_MT_DEFAULT_STRIDE) {
            Ok(s) => s as i32,
            Err(_) => -MFGetStrideForBitmapInfoHeader(MFVideoFormat_RGB32.data1, b)?.abs(),
        };
        Ok((b, h, schritt))
    }
}

/// Bild über `IMF2DBuffer2` kopieren: Windows meldet dort die oberste Zeile und den echten
/// Zeilenabstand (negativ, wenn von unten nach oben gespeichert). Ergebnis false: Puffer kann
/// das nicht (dann der Weg über `MF_MT_DEFAULT_STRIDE`).
fn zweidimensional(probe: &IMFSample, b: u32, h: u32, ziel: &mut Vec<u8>) -> bool {
    // SICHER: Puffer stammt aus der Probe; er wird gesperrt, nur innerhalb des gemeldeten
    // Speichers (Anfang, Länge) gelesen und wieder entsperrt.
    unsafe {
        let Ok(puffer) = probe.GetBufferByIndex(0) else {
            return false;
        };
        let Ok(zwei) = puffer.cast::<IMF2DBuffer2>() else {
            return false;
        };
        let mut zeile0: *mut u8 = core::ptr::null_mut();
        let mut abstand = 0i32;
        let mut anfang: *mut u8 = core::ptr::null_mut();
        let mut laenge = 0u32;
        if zwei
            .Lock2DSize(
                MF2DBuffer_LockFlags_Read,
                &mut zeile0,
                &mut abstand,
                &mut anfang,
                &mut laenge,
            )
            .is_err()
        {
            return false;
        }
        let ok = !anfang.is_null()
            && zeile0 >= anfang
            && (zeile0 as usize) < anfang as usize + laenge as usize
            && {
                let daten = core::slice::from_raw_parts(anfang, laenge as usize);
                let versatz = zeile0 as usize - anfang as usize;
                vorschau::zeilen_ab(daten, versatz, b, h, abstand, ziel)
            };
        let _ = zwei.Unlock2D();
        ok
    }
}

/// Stand der Regler ablegen und dem Fenster melden.
fn regler_melden(g: &Geteilt, stand: &[Info], hwnd: HWND, nummer: usize) {
    if let Ok(mut r) = g.regler.lock() {
        *r = stand.to_vec();
    }
    // SICHER: Nachricht mit Zahlen an das Fenster.
    let _ = unsafe { PostMessageW(Some(hwnd), WM_REGLER, WPARAM(0), LPARAM(nummer as isize)) };
}

/// Gemeinsamer Stand von Vorschau-Thread und Wache.
struct Wache {
    /// Beginn; alle Zeiten zählen ab hier
    start: Instant,
    /// Millisekunden seit `start`, als das letzte Bild kam (0: noch keines)
    letztes: AtomicU64,
    /// Vorschau-Thread ist fertig (die Wache endet)
    fertig: AtomicBool,
    /// Die Wache hat die Quelle wegen des Zeitlimits beendet
    abgelaufen: AtomicBool,
}

/// Wache starten: beendet die Quelle, wenn die Vorschau angehalten wurde oder zu lange kein Bild
/// kam. Ergebnis None, wenn der Thread nicht startet (dann gibt es nur kein Zeitlimit).
fn wache_starten(quelle: &IMFMediaSource, stopp: Arc<AtomicBool>) -> Option<Arc<Wache>> {
    let w = Arc::new(Wache {
        start: Instant::now(),
        letztes: AtomicU64::new(0),
        fertig: AtomicBool::new(false),
        abgelaufen: AtomicBool::new(false),
    });
    let w2 = w.clone();
    // Die Schnittstelle wandert als Zahl in den Thread: Media-Foundation-Quellen sind laut
    // Microsoft frei verwendbar aus jedem Thread (free-threaded); beide Threads laufen im MTA.
    let roh = quelle.clone().into_raw() as usize;
    let gestartet = std::thread::Builder::new()
        .name("somika-wache".into())
        .spawn(move || {
            // SICHER: `roh` ist der Zeiger aus `into_raw` oben (eine eigene Referenz); `from_raw`
            // übernimmt sie und gibt sie am Ende frei.
            let quelle = unsafe { IMFMediaSource::from_raw(roh as *mut core::ffi::c_void) };
            let _com = Com::starten();
            while !w2.fertig.load(Ordering::Relaxed) {
                std::thread::sleep(WACHE_TAKT);
                let letztes = w2.letztes.load(Ordering::Relaxed);
                let grenze = if letztes == 0 {
                    ZEITLIMIT_START
                } else {
                    Duration::from_millis(letztes) + ZEITLIMIT
                };
                let zu_lang = w2.start.elapsed() > grenze;
                if stopp.load(Ordering::Relaxed) || zu_lang {
                    if zu_lang && !stopp.load(Ordering::Relaxed) {
                        w2.abgelaufen.store(true, Ordering::Relaxed);
                    }
                    // SICHER: Quelle ist gültig (eigene Referenz); Shutdown lässt ein wartendes
                    // ReadSample mit Fehler zurückkehren und gibt die Kamera frei. Ein zweites
                    // Shutdown im Vorschau-Thread ist harmlos (MF_E_SHUTDOWN).
                    let _ = unsafe { quelle.Shutdown() };
                    break;
                }
            }
        });
    if gestartet.is_ok() {
        Some(w)
    } else {
        // SICHER: der Thread ist nicht gestartet, die Referenz aus `into_raw` gehört noch uns.
        drop(unsafe { IMFMediaSource::from_raw(roh as *mut core::ffi::c_void) });
        None
    }
}

fn laufen(
    link: &str,
    g: &Geteilt,
    stopp: &Arc<AtomicBool>,
    hwnd: HWND,
    nummer: usize,
    hoechstens: u64,
) -> Result<()> {
    let _com = Com::starten()?;
    let _mf = MediaFoundation::starten()?;
    let a = attribute(2)?;
    let link = HSTRING::from(link);
    // SICHER: Zeiger auf Konstanten und eine nullterminierte Zeichenkette, die bis danach lebt.
    let quelle = unsafe {
        a.SetGUID(
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE,
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID,
        )?;
        a.SetString(
            &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK,
            &link,
        )?;
        MFCreateDeviceSource(&a)?
    };
    let wache = wache_starten(&quelle, stopp.clone());
    let ergebnis = lesen(
        &quelle,
        g,
        stopp,
        hwnd,
        nummer,
        wache.as_deref(),
        hoechstens,
    );
    if let Some(w) = &wache {
        w.fertig.store(true, Ordering::Relaxed);
    }
    let ergebnis = match ergebnis {
        Err(_) if wache.is_some_and(|w| w.abgelaufen.load(Ordering::Relaxed)) => {
            Err(windows::core::Error::from_hresult(windows::core::HRESULT(
                vorschau::KEINE_BILDER as i32,
            )))
        }
        e => e,
    };
    // SICHER: Quelle wird danach nicht mehr benutzt; gibt die Kamera frei.
    let _ = unsafe { quelle.Shutdown() };
    ergebnis
}

fn lesen(
    quelle: &IMFMediaSource,
    g: &Geteilt,
    stopp: &AtomicBool,
    hwnd: HWND,
    nummer: usize,
    wache: Option<&Wache>,
    hoechstens: u64,
) -> Result<()> {
    let strom = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
    let ra = attribute(1)?;
    // SICHER: alle Schnittstellen stammen aus den Aufrufen davor; Zahlen und Zeiger auf
    // Konstanten; Indizes innerhalb der gelesenen Liste.
    let leser = unsafe {
        ra.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
        let leser = MFCreateSourceReaderFromMediaSource(quelle, &ra)?;
        let _ = leser.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false);
        leser.SetStreamSelection(strom, true)?;
        let mut typen = Vec::new();
        let mut nativ = Vec::new();
        for i in 0..512 {
            let Ok(t) = leser.GetNativeMediaType(strom, i) else {
                break;
            };
            typen.push(typ_von(&t));
            nativ.push(t);
        }
        let i = vorschau::typ_waehlen(&typen, hoechstens)
            .ok_or_else(|| windows::core::Error::from_hresult(MF_E_INVALIDMEDIATYPE))?;
        leser.SetCurrentMediaType(strom, None, &nativ[i])?;
        let rotation = nativ[i].GetUINT32(&MF_MT_VIDEO_ROTATION).unwrap_or(0);
        g.drehung
            .store(vorschau::aufrichten(rotation), Ordering::Relaxed);
        let aus = MFCreateMediaType()?;
        aus.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        aus.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
        aus.SetUINT64(
            &MF_MT_FRAME_SIZE,
            ((typen[i].b as u64) << 32) | typen[i].h as u64,
        )?;
        leser.SetCurrentMediaType(strom, None, &aus)?;
        if let Ok(mut t) = g.typ.lock() {
            *t = Some(typen[i]);
        }
        leser
    };
    let (mut b, mut h, mut schritt) = ausgabe(&leser, strom)?;
    let steuer = Steuer::neu(quelle);
    let mut stand = steuer.lesen();
    regler_melden(g, &stand, hwnd, nummer);
    let mut gelesen = Instant::now();
    let mut zwischen = Vec::new();
    let mut gedreht = Vec::new();
    let grad = g.drehung.load(Ordering::Relaxed);
    while !stopp.load(Ordering::Relaxed) {
        let befehle = g
            .befehle
            .lock()
            .map(|mut l| core::mem::take(&mut *l))
            .unwrap_or_default();
        if !befehle.is_empty() || gelesen.elapsed() >= NACHLESEN {
            for bf in befehle {
                let (i, wert, auto) = match bf {
                    Befehl::Wert(i, w) => (i, Some(w), false),
                    Befehl::Auto(i, a) => (i, None, a),
                    Befehl::Standard(i) => (i, stand.get(i).map(|x| x.standard), false),
                };
                let Some(info) = stand.get(i) else { continue };
                if let Err(e) = steuer.setzen(info, wert.unwrap_or(info.wert), auto)
                    && let Ok(mut f) = g.regler_fehler.lock()
                {
                    *f = Some(format!("{}: {}", info.regler.name, fehler(&e)));
                }
            }
            let mut neu = stand.clone();
            steuer.nachlesen(&mut neu);
            gelesen = Instant::now();
            if neu != stand || g.regler_fehler.lock().is_ok_and(|f| f.is_some()) {
                stand = neu;
                regler_melden(g, &stand, hwnd, nummer);
            }
        }
        let mut merkmale = 0u32;
        let mut probe: Option<IMFSample> = None;
        // SICHER: Ausgabezeiger auf lokale Variablen.
        unsafe { leser.ReadSample(strom, 0, None, Some(&mut merkmale), None, Some(&mut probe))? };
        if stopp.load(Ordering::Relaxed) {
            break;
        }
        if merkmale & (MF_SOURCE_READERF_ERROR.0 as u32 | MF_SOURCE_READERF_ENDOFSTREAM.0 as u32)
            != 0
        {
            return Err(windows::core::Error::from_hresult(E_FAIL));
        }
        if merkmale & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32 != 0 {
            (b, h, schritt) = ausgabe(&leser, strom)?;
        }
        let Some(probe) = probe else { continue };
        if let Some(w) = wache {
            let ms = w.start.elapsed().as_millis().max(1) as u64;
            w.letztes.store(ms, Ordering::Relaxed);
        }
        if !zweidimensional(&probe, b, h, &mut zwischen) {
            // SICHER: Puffer wird gesperrt, nur im gemeldeten Umfang gelesen und wieder entsperrt.
            unsafe {
                let puffer = probe.ConvertToContiguousBuffer()?;
                let mut zeiger: *mut u8 = core::ptr::null_mut();
                let mut laenge = 0u32;
                puffer.Lock(&mut zeiger, None, Some(&mut laenge))?;
                if !zeiger.is_null() {
                    let daten = core::slice::from_raw_parts(zeiger, laenge as usize);
                    vorschau::zeilen_kopieren(daten, b, h, schritt, &mut zwischen);
                }
                let _ = puffer.Unlock();
            }
        }
        if zwischen.is_empty() {
            continue;
        }
        let (mut bb, mut bh) = (b, h);
        if grad != 0 {
            (bb, bh) = vorschau::drehen(&zwischen, b, h, grad, &mut gedreht);
            core::mem::swap(&mut zwischen, &mut gedreht);
            if zwischen.is_empty() {
                continue;
            }
        }
        if let Ok(mut bild) = g.bild.lock() {
            core::mem::swap(&mut bild.pixel, &mut zwischen);
            bild.b = bb;
            bild.h = bh;
        }
        if !g.gemeldet.swap(true, Ordering::Relaxed) {
            // SICHER: Nachricht mit Zahlen an das Fenster.
            let _ =
                unsafe { PostMessageW(Some(hwnd), WM_BILD, WPARAM(0), LPARAM(nummer as isize)) };
        }
    }
    Ok(())
}
