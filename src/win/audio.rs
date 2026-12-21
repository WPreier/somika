// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Mitautor: Claude (Anthropic).

//! Audio-Endpunkte lesen: MMDevice API, EndpointVolume API, Sitzungen (Lautstärkemixer).
//! Nur dokumentierte Schnittstellen; `IPolicyConfig` liegt in `policy_config`.

use super::com::text_uebernehmen;
use super::{fehler, wert};
use crate::bericht::{AudioGeraet, DbBereich, Format, Richtung, Sitzung, Wert};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{CloseHandle, PROPERTYKEY};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    AudioSessionStateActive, AudioSessionStateExpired, AudioSessionStateInactive, DEVICE_STATE,
    DEVICE_STATE_ACTIVE, DEVICE_STATE_DISABLED, DEVICE_STATEMASK_ALL, EDataFlow, IAudioClient,
    IAudioSessionControl2, IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator, PKEY_AudioEndpoint_Disable_SysFx,
    PKEY_AudioEndpoint_FormFactor, PKEY_AudioEngine_DeviceFormat, WAVEFORMATEX,
    WAVEFORMATEXTENSIBLE, eCapture, eCommunications, eConsole, eRender,
};
use windows::Win32::System::Com::StructuredStorage::{
    PROPVARIANT, PropVariantToStringAlloc, PropVariantToUInt32,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, CoTaskMemFree, STGM_READ};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::System::Variant::VT_BLOB;
use windows::core::{GUID, Interface, PWSTR, Result};

const WAVE_FORMAT_IEEE_FLOAT: u16 = 3;
const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;
/// `KSDATAFORMAT_SUBTYPE_IEEE_FLOAT`
const UNTERFORMAT_GLEITKOMMA: GUID = GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);

/// Geräte-Aufzähler (`IMMDeviceEnumerator`).
pub fn geraete_aufzaehler() -> Result<IMMDeviceEnumerator> {
    // SICHER: dokumentierte CLSID, COM ist gestartet.
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

/// Format aus einem `WAVEFORMATEX`-Zeiger lesen (auch `WAVEFORMATEXTENSIBLE`).
///
/// # Safety
/// `p` muss null sein oder auf ein gültiges `WAVEFORMATEX` zeigen, bei `cbSize >= 22` auf ein
/// vollständiges `WAVEFORMATEXTENSIBLE`.
pub unsafe fn format_aus_zeiger(p: *const WAVEFORMATEX) -> Result<Format> {
    if p.is_null() {
        return Err(windows::core::Error::from_hresult(
            windows::Win32::Foundation::E_POINTER,
        ));
    }
    // SICHER: laut Vertrag gültig; gepackte Struktur, daher unausgerichtet lesen.
    let wf = unsafe { core::ptr::read_unaligned(p) };
    let (tag, kanaele, rate, bits, cb) = (
        wf.wFormatTag,
        wf.nChannels,
        wf.nSamplesPerSec,
        wf.wBitsPerSample,
        wf.cbSize,
    );
    let mut format = Format {
        kanaele,
        abtastrate: rate,
        bits,
        gueltige_bits: bits,
        gleitkomma: tag == WAVE_FORMAT_IEEE_FLOAT,
    };
    if tag == WAVE_FORMAT_EXTENSIBLE && cb >= 22 {
        // SICHER: cbSize >= 22 heißt laut Vertrag vollständiges WAVEFORMATEXTENSIBLE.
        let ext = unsafe { core::ptr::read_unaligned(p as *const WAVEFORMATEXTENSIBLE) };
        // SICHER: bei PCM/Gleitkomma ist wValidBitsPerSample das gültige Feld der Union.
        format.gueltige_bits = unsafe { ext.Samples.wValidBitsPerSample };
        let unter = ext.SubFormat;
        format.gleitkomma = unter == UNTERFORMAT_GLEITKOMMA;
    }
    Ok(format)
}

fn eigenschaft(geraet: &IMMDevice, schluessel: &PROPERTYKEY) -> Result<PROPVARIANT> {
    // SICHER: nur lesender Zugriff auf den Property Store.
    let store = unsafe { geraet.OpenPropertyStore(STGM_READ)? };
    // SICHER: gültiger Schlüssel; PROPVARIANT gibt sich in Drop selbst frei.
    unsafe { store.GetValue(schluessel) }
}

fn name(geraet: &IMMDevice) -> Result<String> {
    let pv = eigenschaft(geraet, &PKEY_Device_FriendlyName)?;
    // SICHER: pv ist gültig; Ergebnis ist CoTaskMem und wird übernommen.
    Ok(unsafe { text_uebernehmen(PropVariantToStringAlloc(&pv)?) })
}

/// Erster Teil des Namens (`PKEY_Device_DeviceDesc`, z. B. „Digitale Ausgabe“), wie ihn
/// „Umbenennen“ in den Windows-Einstellungen ändert (ab 0.3.10).
pub fn beschreibung(id: &str) -> Option<String> {
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_DeviceDesc;
    let aufz = geraete_aufzaehler().ok()?;
    let id = windows::core::HSTRING::from(id);
    // SICHER: gültige, nullterminierte ID.
    let g = unsafe { aufz.GetDevice(windows::core::PCWSTR(id.as_ptr())) }.ok()?;
    let pv = eigenschaft(&g, &PKEY_Device_DeviceDesc).ok()?;
    // SICHER: pv ist gültig; Ergebnis ist CoTaskMem und wird übernommen.
    Some(unsafe { text_uebernehmen(PropVariantToStringAlloc(&pv).ok()?) })
}

fn geraeteformat(geraet: &IMMDevice) -> Result<Format> {
    let pv = eigenschaft(geraet, &PKEY_AudioEngine_DeviceFormat)?;
    // SICHER: Lesen des Typfelds der Union ist immer zulässig.
    let vt = unsafe { pv.Anonymous.Anonymous.vt };
    if vt != VT_BLOB {
        return Err(windows::core::Error::from_hresult(
            windows::Win32::Foundation::E_UNEXPECTED,
        ));
    }
    // SICHER: Typ ist VT_BLOB, also ist `blob` das gültige Feld.
    let blob = unsafe { pv.Anonymous.Anonymous.Anonymous.blob };
    if (blob.cbSize as usize) < core::mem::size_of::<WAVEFORMATEX>() {
        return Err(windows::core::Error::from_hresult(
            windows::Win32::Foundation::E_UNEXPECTED,
        ));
    }
    let p = blob.pBlobData as *const WAVEFORMATEX;
    // SICHER: Größe geprüft; bei EXTENSIBLE zusätzlich prüfen, dass der Blob groß genug ist.
    let wf = unsafe { core::ptr::read_unaligned(p) };
    let cb = wf.cbSize as usize;
    if (blob.cbSize as usize) < core::mem::size_of::<WAVEFORMATEX>() + cb.min(22) {
        return Err(windows::core::Error::from_hresult(
            windows::Win32::Foundation::E_UNEXPECTED,
        ));
    }
    // SICHER: Größe für WAVEFORMATEX und ggf. Erweiterung geprüft.
    unsafe { format_aus_zeiger(p) }
}

fn mischformat(geraet: &IMMDevice) -> Result<Format> {
    // SICHER: Activate liefert ein gültiges IAudioClient.
    let client: IAudioClient = unsafe { geraet.Activate(CLSCTX_ALL, None)? };
    // SICHER: Windows liefert CoTaskMem-Speicher, der hier freigegeben wird.
    let p = unsafe { client.GetMixFormat()? };
    // SICHER: p ist von Windows; danach einmalige Freigabe.
    let f = unsafe { format_aus_zeiger(p) };
    // SICHER: einmalige Freigabe.
    unsafe { CoTaskMemFree(Some(p as *const _)) };
    f
}

/// Sind die Audioverbesserungen des Geräts an? (None: nicht lesbar)
/// Ab 0.3.9 aus dem Effekt-Speicher wie die Windows-Einstellungen (W-46).
pub fn verbesserungen_an(id: &str) -> Option<bool> {
    super::policy_config::verbesserungen_an(id)
}

fn systemeffekte_aus(geraet: &IMMDevice) -> Result<bool> {
    let pv = eigenschaft(geraet, &PKEY_AudioEndpoint_Disable_SysFx)?;
    // SICHER: pv ist gültig.
    Ok(unsafe { PropVariantToUInt32(&pv) }.unwrap_or(0) == 1)
}

/// Dateiname der exe eines Prozesses (z. B. `msedge.exe`), wie ihn der Lautstärkemixer zeigt.
/// Nur Leserechte (`PROCESS_QUERY_LIMITED_INFORMATION`).
fn prozessname(pid: u32) -> Option<String> {
    // SICHER: Aufruf ohne Zeiger; Handle wird unten geschlossen.
    let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let mut puffer = [0u16; 1024];
    let mut laenge = puffer.len() as u32;
    // SICHER: Puffer und Länge passen zusammen.
    let ok = unsafe {
        QueryFullProcessImageNameW(
            h,
            PROCESS_NAME_WIN32,
            PWSTR(puffer.as_mut_ptr()),
            &mut laenge,
        )
    };
    // SICHER: Handle stammt von OpenProcess und wird nicht mehr benutzt.
    let _ = unsafe { CloseHandle(h) };
    ok.ok()?;
    let pfad = String::from_utf16_lossy(&puffer[..(laenge as usize).min(puffer.len())]);
    pfad.rsplit('\\').next().map(str::to_string)
}

fn sitzungen(geraet: &IMMDevice) -> Result<Vec<Sitzung>> {
    // SICHER: Activate liefert ein gültiges IAudioSessionManager2.
    let mgr: IAudioSessionManager2 = unsafe { geraet.Activate(CLSCTX_ALL, None)? };
    // SICHER: Aufrufe ohne Zeiger.
    let liste = unsafe { mgr.GetSessionEnumerator()? };
    let anzahl = unsafe { liste.GetCount()? };
    let mut ergebnis = Vec::new();
    for i in 0..anzahl {
        // SICHER: Index innerhalb der Anzahl.
        let s = unsafe { liste.GetSession(i)? };
        let s2: IAudioSessionControl2 = s.cast()?;
        // SICHER: Aufrufe ohne Zeiger bzw. CoTaskMem-Zeichenkette mit Übernahme.
        let prozess = unsafe { s2.GetProcessId() }.unwrap_or(0);
        let anzeige =
            unsafe { s2.GetDisplayName().map(|p| text_uebernehmen(p)) }.unwrap_or_default();
        let name = if !anzeige.is_empty() && !anzeige.starts_with('@') {
            anzeige
        } else if prozess == 0 {
            "Systemsounds".to_string()
        } else {
            match prozessname(prozess) {
                Some(n) => format!("{n} (Prozess {prozess})"),
                None => format!("Prozess {prozess}"),
            }
        };
        let zustand = match unsafe { s2.GetState() } {
            Ok(z) if z == AudioSessionStateActive => "aktiv",
            Ok(z) if z == AudioSessionStateInactive => "inaktiv",
            Ok(z) if z == AudioSessionStateExpired => "beendet",
            _ => "unbekannt",
        };
        let lautstaerke: Result<ISimpleAudioVolume> = s.cast();
        let (lautstaerke, stumm) = match lautstaerke {
            // SICHER: Aufrufe ohne Zeiger.
            Ok(v) => (
                wert(unsafe { v.GetMasterVolume() }),
                wert(unsafe { v.GetMute() }.map(|b| b.as_bool())),
            ),
            Err(e) => (Err(fehler(&e)), Err(fehler(&e))),
        };
        ergebnis.push(Sitzung {
            prozess,
            name,
            lautstaerke,
            stumm,
            zustand: zustand.into(),
        });
    }
    Ok(ergebnis)
}

fn nicht_aktiv<T>() -> Wert<T> {
    Err("Gerät nicht aktiv".into())
}

fn standard_id(
    aufz: &IMMDeviceEnumerator,
    fluss: EDataFlow,
    rolle: windows::Win32::Media::Audio::ERole,
) -> Option<String> {
    // SICHER: Aufrufe ohne Zeiger; GetId wird übernommen.
    unsafe {
        aufz.GetDefaultAudioEndpoint(fluss, rolle)
            .and_then(|g| g.GetId())
            .map(|p| text_uebernehmen(p))
            .ok()
    }
}

/// Alle Audio-Endpunkte (auch deaktivierte und nicht angeschlossene) mit ihren Werten.
pub fn lesen(
    policy_config: Option<&super::policy_config::IPolicyConfig>,
) -> Result<Vec<AudioGeraet>> {
    let aufz = geraete_aufzaehler()?;
    let mut geraete = Vec::new();
    for (fluss, richtung) in [(eRender, Richtung::Ausgabe), (eCapture, Richtung::Eingabe)] {
        let std_konsole = standard_id(&aufz, fluss, eConsole);
        let std_komm = standard_id(&aufz, fluss, eCommunications);
        // SICHER: Aufruf ohne Zeiger.
        let sammlung =
            unsafe { aufz.EnumAudioEndpoints(fluss, DEVICE_STATE(DEVICE_STATEMASK_ALL))? };
        // SICHER: Aufruf ohne Zeiger.
        let anzahl = unsafe { sammlung.GetCount()? };
        for i in 0..anzahl {
            // SICHER: Index innerhalb der Anzahl.
            let g = unsafe { sammlung.Item(i)? };
            // SICHER: CoTaskMem-Zeichenkette wird übernommen.
            let id = unsafe { text_uebernehmen(g.GetId()?) };
            // SICHER: Aufruf ohne Zeiger.
            let zustand = unsafe { g.GetState() }.map(|z| z.0).unwrap_or(0);
            let aktiv = zustand == DEVICE_STATE_ACTIVE.0;
            let (lautstaerke, stumm, kanaele, db_bereich) = if aktiv {
                // SICHER: Activate liefert ein gültiges IAudioEndpointVolume.
                match unsafe { g.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) } {
                    Ok(v) => {
                        // SICHER: Aufrufe ohne Zeiger bzw. mit Zeigern auf lokale Variablen.
                        let kanaele = unsafe {
                            v.GetChannelCount().and_then(|n| {
                                (0..n)
                                    .map(|k| v.GetChannelVolumeLevelScalar(k))
                                    .collect::<Result<Vec<f32>>>()
                            })
                        };
                        let mut b = DbBereich {
                            min: 0.0,
                            max: 0.0,
                            schritt: 0.0,
                        };
                        let bereich =
                            unsafe { v.GetVolumeRange(&mut b.min, &mut b.max, &mut b.schritt) }
                                .map(|_| b);
                        (
                            wert(unsafe { v.GetMasterVolumeLevelScalar() }),
                            wert(unsafe { v.GetMute() }.map(|b| b.as_bool())),
                            wert(kanaele),
                            wert(bereich),
                        )
                    }
                    Err(e) => (
                        Err(fehler(&e)),
                        Err(fehler(&e)),
                        Err(fehler(&e)),
                        Err(fehler(&e)),
                    ),
                }
            } else {
                (nicht_aktiv(), nicht_aktiv(), nicht_aktiv(), nicht_aktiv())
            };
            let ist_std = std_konsole.as_deref() == Some(id.as_str());
            geraete.push(AudioGeraet {
                richtung,
                name: wert(name(&g)),
                zustand,
                standard_konsole: ist_std,
                standard_kommunikation: std_komm.as_deref() == Some(id.as_str()),
                lautstaerke,
                stumm,
                kanaele,
                db_bereich,
                geraeteformat: if aktiv {
                    wert(geraeteformat(&g))
                } else {
                    nicht_aktiv()
                },
                mischformat: if aktiv {
                    wert(mischformat(&g))
                } else {
                    nicht_aktiv()
                },
                systemeffekte_aus: if aktiv {
                    wert(systemeffekte_aus(&g))
                } else {
                    nicht_aktiv()
                },
                policy_config_format: match (aktiv, policy_config) {
                    (true, Some(pc)) => wert(super::policy_config::format_lesen(pc, &id)),
                    (true, None) => Err("IPolicyConfig fehlt".into()),
                    (false, _) => nicht_aktiv(),
                },
                sitzungen: if aktiv && ist_std && richtung == Richtung::Ausgabe {
                    sitzungen(&g).unwrap_or_default()
                } else {
                    Vec::new()
                },
                id,
            });
        }
    }
    Ok(geraete)
}

// ---------------------------------------------------------------------------------------------
// Für das Fenster (M1): aktive Ausgabegeräte, Lautstärke lesen und setzen.
// ---------------------------------------------------------------------------------------------

/// Ein aktives Ausgabegerät für die Auswahlliste.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Eintrag {
    pub id: String,
    pub name: String,
    pub standard: bool,
    pub kommunikation: bool,
}

/// Alle **aktiven** Geräte einer Richtung (Befund M0 W-05: nur aktive anzeigen).
pub fn aktive_geraete(ausgabe: bool) -> Result<Vec<Eintrag>> {
    geraete(ausgabe, DEVICE_STATE_ACTIVE)
}

/// Alle **deaktivierten** Geräte einer Richtung (zum Wieder-Aktivieren, ab 0.3.7).
pub fn deaktivierte_geraete(ausgabe: bool) -> Result<Vec<Eintrag>> {
    geraete(ausgabe, DEVICE_STATE_DISABLED)
}

/// Zustand eines Endpunkts (`DEVICE_STATE_*`) zu seiner ID.
pub fn zustand(id: &str) -> Result<u32> {
    let aufz = geraete_aufzaehler()?;
    let id = windows::core::HSTRING::from(id);
    // SICHER: gültige, nullterminierte ID; Zustand in eine lokale Variable.
    unsafe {
        Ok(aufz
            .GetDevice(windows::core::PCWSTR(id.as_ptr()))?
            .GetState()?
            .0)
    }
}

fn geraete(ausgabe: bool, zustand: DEVICE_STATE) -> Result<Vec<Eintrag>> {
    let fluss = if ausgabe { eRender } else { eCapture };
    let aufz = geraete_aufzaehler()?;
    let std_konsole = standard_id(&aufz, fluss, eConsole);
    let std_komm = standard_id(&aufz, fluss, eCommunications);
    // SICHER: Aufruf ohne Zeiger.
    let sammlung = unsafe { aufz.EnumAudioEndpoints(fluss, zustand)? };
    // SICHER: Aufruf ohne Zeiger.
    let anzahl = unsafe { sammlung.GetCount()? };
    let mut liste = Vec::new();
    for i in 0..anzahl {
        // SICHER: Index innerhalb der Anzahl; GetId wird übernommen.
        let g = unsafe { sammlung.Item(i)? };
        let id = unsafe { text_uebernehmen(g.GetId()?) };
        liste.push(Eintrag {
            name: name(&g).unwrap_or_else(|_| id.clone()),
            standard: std_konsole.as_deref() == Some(id.as_str()),
            kommunikation: std_komm.as_deref() == Some(id.as_str()),
            id,
        });
    }
    Ok(liste)
}

/// Aktueller Zustand eines Endpunkts.
#[derive(Debug, Clone, PartialEq)]
pub struct Pegel {
    pub gesamt: f32,
    pub stumm: bool,
    pub kanaele: Vec<f32>,
}

/// Ein geöffnetes Gerät mit Lautstärkesteuerung.
pub struct Endpunkt {
    geraet: IMMDevice,
    lautstaerke: IAudioEndpointVolume,
}

impl Endpunkt {
    pub fn oeffnen(id: &str) -> Result<Self> {
        let aufz = geraete_aufzaehler()?;
        let id = windows::core::HSTRING::from(id);
        // SICHER: nullterminierte ID.
        let geraet = unsafe { aufz.GetDevice(windows::core::PCWSTR(id.as_ptr()))? };
        // SICHER: Activate liefert ein gültiges IAudioEndpointVolume.
        let lautstaerke = unsafe { geraet.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)? };
        Ok(Self {
            geraet,
            lautstaerke,
        })
    }

    /// Lautstärke-Schnittstelle (für die Benachrichtigung, `super::melder`).
    pub fn lautstaerke(&self) -> IAudioEndpointVolume {
        self.lautstaerke.clone()
    }

    pub fn lesen(&self) -> Result<Pegel> {
        let v = &self.lautstaerke;
        // SICHER: Aufrufe ohne Zeiger; Kanalindex innerhalb der Anzahl.
        unsafe {
            let n = v.GetChannelCount()?;
            Ok(Pegel {
                gesamt: v.GetMasterVolumeLevelScalar()?,
                stumm: v.GetMute()?.as_bool(),
                kanaele: (0..n)
                    .map(|k| v.GetChannelVolumeLevelScalar(k))
                    .collect::<Result<_>>()?,
            })
        }
    }

    pub fn gesamt_setzen(&self, wert: f32) -> Result<()> {
        // SICHER: Wert begrenzt; kein Ereigniskontext.
        unsafe {
            self.lautstaerke
                .SetMasterVolumeLevelScalar(wert.clamp(0.0, 1.0), core::ptr::null())
        }
    }

    pub fn stumm_setzen(&self, stumm: bool) -> Result<()> {
        // SICHER: kein Ereigniskontext.
        unsafe { self.lautstaerke.SetMute(stumm, core::ptr::null()) }
    }

    pub fn kanal_setzen(&self, kanal: u32, wert: f32) -> Result<()> {
        // SICHER: Wert begrenzt; ein falscher Kanal liefert einen Fehler von Windows.
        unsafe {
            self.lautstaerke.SetChannelVolumeLevelScalar(
                kanal,
                wert.clamp(0.0, 1.0),
                core::ptr::null(),
            )
        }
    }

    /// Bauart ist Kopfhörer oder Headset (keine Rückkopplung beim Anhören, `crate::ausgabe`).
    /// Unbekannt zählt als nein.
    pub fn kopfhoerer(&self) -> bool {
        eigenschaft(&self.geraet, &PKEY_AudioEndpoint_FormFactor)
            // SICHER: PROPVARIANT aus dem Eigenschaftsspeicher.
            .and_then(|pv| unsafe { PropVariantToUInt32(&pv) })
            .is_ok_and(crate::ausgabe::kopfhoerer)
    }

    /// Bereich der normalen Lautstärke in dB (kleinster, größter).
    pub fn bereich_db(&self) -> Option<(f32, f32)> {
        let (mut min, mut max, mut schritt) = (0f32, 0f32, 0f32);
        // SICHER: Zeiger auf lokale Werte.
        unsafe {
            self.lautstaerke
                .GetVolumeRange(&mut min, &mut max, &mut schritt)
                .ok()?
        };
        Some((min, max))
    }

    /// Format aus den Einstellungen als Text, z. B. „2 Kanäle, 16 Bit, 48000 Hz“.
    pub fn format_text(&self) -> String {
        match geraeteformat(&self.geraet) {
            Ok(f) => crate::bericht::format_text(&f),
            Err(e) => format!("– ({})", fehler(&e)),
        }
    }
}

/// Lautstärkemixer eines Ausgabegeräts (ab 0.1.9): liest die Sitzungen, fasst sie zu Apps
/// zusammen (`crate::mixer`) und setzt Lautstärke und Stumm je App.
pub struct Mixer {
    id: String,
    verwalter: IAudioSessionManager2,
    /// Lautstärke-Schnittstellen der zuletzt gelesenen Sitzungen (Index wie `App::sitzungen`)
    regler: Vec<ISimpleAudioVolume>,
    /// Prozessnamen (nicht jede Sekunde neu nachschlagen)
    namen: std::collections::HashMap<u32, Option<String>>,
}

impl Mixer {
    pub fn oeffnen(id: &str) -> Result<Self> {
        let aufz = geraete_aufzaehler()?;
        let h = windows::core::HSTRING::from(id);
        // SICHER: nullterminierte ID; Activate liefert ein gültiges IAudioSessionManager2.
        let verwalter = unsafe {
            aufz.GetDevice(windows::core::PCWSTR(h.as_ptr()))?
                .Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)?
        };
        Ok(Self {
            id: id.to_string(),
            verwalter,
            regler: Vec::new(),
            namen: Default::default(),
        })
    }

    /// Geräte-ID, zu der dieser Mixer gehört.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Sitzungen neu lesen. Sitzungen, die sich nicht lesen lassen, werden übergangen.
    pub fn lesen(&mut self) -> Result<Vec<crate::mixer::App>> {
        // SICHER: Aufrufe ohne Zeiger; Index innerhalb der Anzahl; Zeichenkette aus CoTaskMem
        // wird übernommen und freigegeben.
        let liste = unsafe { self.verwalter.GetSessionEnumerator()? };
        let anzahl = unsafe { liste.GetCount()? };
        let mut roh = Vec::new();
        let mut regler = Vec::new();
        for i in 0..anzahl {
            let Ok(s) = (unsafe { liste.GetSession(i) }) else {
                continue;
            };
            let (Ok(s2), Ok(v)) = (
                s.cast::<IAudioSessionControl2>(),
                s.cast::<ISimpleAudioVolume>(),
            ) else {
                continue;
            };
            let (Ok(lautstaerke), Ok(stumm)) =
                (unsafe { v.GetMasterVolume() }, unsafe { v.GetMute() })
            else {
                continue;
            };
            let prozess = unsafe { s2.GetProcessId() }.unwrap_or(0);
            let anzeige =
                unsafe { s2.GetDisplayName().map(|p| text_uebernehmen(p)) }.unwrap_or_default();
            // S_OK: Systemsounds, S_FALSE: nicht
            let system = unsafe { s2.IsSystemSoundsSession() }.0 == 0;
            let beendet = unsafe { s2.GetState() }.is_ok_and(|z| z == AudioSessionStateExpired);
            let exe = if prozess == 0 || system {
                None
            } else {
                self.namen
                    .entry(prozess)
                    .or_insert_with(|| prozessname(prozess))
                    .clone()
            };
            roh.push(crate::mixer::Roh {
                prozess,
                anzeige,
                exe,
                system,
                beendet,
                lautstaerke,
                stumm: stumm.as_bool(),
            });
            regler.push(v);
        }
        // Namen beendeter Prozesse vergessen (Prozess-IDs werden wiederverwendet)
        self.namen
            .retain(|pid, _| roh.iter().any(|r| r.prozess == *pid && !r.beendet));
        self.regler = regler;
        Ok(crate::mixer::apps(&roh))
    }

    /// Lautstärke (0 bis 1) für alle Sitzungen einer App setzen.
    pub fn lautstaerke_setzen(&self, app: &crate::mixer::App, wert: f32) -> Result<()> {
        for &i in &app.sitzungen {
            if let Some(v) = self.regler.get(i) {
                // SICHER: Wert begrenzt; kein Ereigniskontext.
                unsafe { v.SetMasterVolume(wert.clamp(0.0, 1.0), core::ptr::null())? };
            }
        }
        Ok(())
    }

    /// Stumm für alle Sitzungen einer App setzen.
    pub fn stumm_setzen(&self, app: &crate::mixer::App, stumm: bool) -> Result<()> {
        for &i in &app.sitzungen {
            if let Some(v) = self.regler.get(i) {
                // SICHER: kein Ereigniskontext.
                unsafe { v.SetMute(stumm, core::ptr::null())? };
            }
        }
        Ok(())
    }
}
