> **Deutsch** | [English](en/01-windows-analyse.md)

# 1 Analyse: Die Windows-Dialoge Sound und Kamera

Stand 0.0.1 (16.12.2026). Grundlage: Windows 11 24H2/25H2 (Build 26100/26200); ältere Windows-Versionen unterstützt somika nicht (Vorgabe Hersteller, 16.12.2026), Microsoft-Dokumentation zu Core Audio, Media Foundation und Windows.Media.Devices. Alles mit **„prüfen in M0“** markierte wird im technischen Vorversuch (Meilenstein M0) auf echten Geräten bestätigt (Testgerät **WOLFI-W1126** im Netz des Herstellers, x64 mit USB-Kamera; Studio Effects gibt es dort nicht, siehe [m0](m0/2026-12-17-wolfi-w1126.md)), bevor es in den Plan zur Umsetzung geht.

## 1.1 Überblick: Wer spricht mit wem

```mermaid
flowchart LR
  subgraph Win["Windows-Einstellungen (ms-settings:)"]
    S["System › Sound<br/>ms-settings:sound"]
    K["Bluetooth & Geräte › Kameras<br/>ms-settings:camera"]
  end
  subgraph Audio["Audio-Stack"]
    MMD["MMDevice API<br/>IMMDeviceEnumerator, IMMDevice"]
    EPV["EndpointVolume API<br/>IAudioEndpointVolume, IAudioMeterInformation"]
    SES["Sitzungen (Lautstärkemixer)<br/>IAudioSessionManager2, ISimpleAudioVolume"]
    TOP["DeviceTopology API<br/>IDeviceTopology, IAudioVolumeLevel"]
    POL["IPolicyConfig<br/>(nicht dokumentiert)"]
    AES["Audiodienst AudioSrv + AudioEndpointBuilder<br/>audiodg.exe (APOs, Effekte)"]
  end
  subgraph Video["Kamera-Stack"]
    MF["Media Foundation<br/>IMFMediaSource, IMFSourceReader"]
    WRT["Windows.Media.Capture / Devices<br/>MediaCapture, VideoDeviceController"]
    KS["Kernel Streaming Eigenschaften<br/>PROPSETID_VIDCAP_VIDEOPROCAMP / CAMERACONTROL,<br/>KSPROPERTY_CAMERACONTROL_EXTENDED_*"]
    FS["Windows Camera Frame Server<br/>(FrameServer-Dienst, Standardwerte)"]
    CFG["IMFCameraConfigurationManager<br/>IMFCameraControlDefaults (ab 22H2)"]
  end
  S --> MMD & EPV & SES & POL
  S --> AES
  K --> WRT --> FS
  K --> CFG --> FS
  MF --> KS
  WRT --> KS
  FS --> KS
  TOP --> AES
```

Beide Seiten der Windows-Einstellungen sind **keine eigenen Treiber-Dialoge**, sondern Oberflächen über dieselben Systemdienste, die auch jedes andere Programm benutzen kann. Die meisten Einstellungen sind über **dokumentierte** Schnittstellen erreichbar; ein kleiner Rest (Standardgerät setzen, Gerät aus/ein, Format setzen, räumlicher Klang) nur über die **nicht dokumentierte** COM-Schnittstelle `IPolicyConfig`, die Windows selbst benutzt.

## 1.2 Sound-Einstellungen (ms-settings:sound)

### Was der Dialog kann

| Bereich | Einstellung | Wirkung |
|---|---|---|
| **Ausgabe** | Ausgabegerät wählen | setzt das Standard-Wiedergabegerät (alle drei Rollen Console, Multimedia, Communications) |
| | Lautstärke, Stumm | Endpunkt-Lautstärke (Master) |
| | Geräteeigenschaften: Name, Symbol | Anzeigename des Endpunkts (braucht Administratorrechte) |
| | Zulassen / nicht zulassen | Endpunkt deaktivieren (Status `DEVICE_STATE_DISABLED`) |
| | Format (z. B. 24 Bit, 48 000 Hz) | Shared-Mode-Format des Audiomoduls |
| | Audioverbesserungen (Gerätestandard / Aus) | Systemeffekte (APOs) ein/aus |
| | Räumlicher Klang (Aus, Windows Sonic, Dolby Atmos, DTS) | Spatial-Audio-Format des Endpunkts |
| | Balance links/rechts | Kanal-Lautstärken |
| | Monoaudio | Linker und rechter Kanal gemischt (Bedienungshilfe, global) |
| | Test | spielt Testton |
| **Eingabe** | Eingabegerät wählen | Standard-Aufnahmegerät |
| | Eingangslautstärke | Endpunkt-Lautstärke des Mikrofons |
| | Mikrofon testen / Pegel | Pegelanzeige (Peak-Meter) |
| | Format, Audioverbesserungen, Sprachklarheit (Voice Clarity, je nach Gerät) | wie bei Ausgabe |
| **Erweitert** | Alle Sound-Geräte, Lautstärkemixer (je App Lautstärke und Ausgabegerät), Problembehandlung | |
| **Weitere Sound-Einstellungen** (`mmsys.cpl`) | Kommunikation (Ducking: andere Töne bei Anrufen dämpfen), Exklusivmodus, „Dieses Gerät als Wiedergabequelle verwenden“, **Mikrofonverstärkung (Boost)** im Reiter Pegel | ältere Systemsteuerung |

### Schnittstellen dahinter

| Einstellung | Schnittstelle | dokumentiert | Rechte |
|---|---|---|---|
| Geräte auflisten, Name, Status, Symbol, Änderungen melden | `IMMDeviceEnumerator::EnumAudioEndpoints`, `IMMDevice::OpenPropertyStore` (`PKEY_Device_FriendlyName`, `PKEY_DeviceClass_IconPath`), `IMMNotificationClient` | ja | Benutzer |
| Standardgerät lesen | `IMMDeviceEnumerator::GetDefaultAudioEndpoint(eRender/eCapture, eConsole/eCommunications)` | ja | Benutzer |
| **Standardgerät setzen** | `IPolicyConfig::SetDefaultEndpoint(id, rolle)` (CLSID `870AF99C-171D-4F9E-AF0D-E63DF40C2BC9`) | **nein** | Benutzer |
| Lautstärke, Stumm, Balance | `IAudioEndpointVolume::SetMasterVolumeLevelScalar`, `SetMute`, `SetChannelVolumeLevelScalar`; Änderungen von außen über `IAudioEndpointVolumeCallback` | ja | Benutzer |
| Pegelanzeige | `IAudioMeterInformation::GetPeakValue` (Eingang: nur solange ein Aufnahmestrom offen ist, daher eigener Capture-Strom `IAudioClient` im Shared Mode) | ja | Benutzer |
| Format lesen | `PKEY_AudioEngine_DeviceFormat` im Property Store, `IAudioClient::GetMixFormat` | ja | Benutzer |
| **Format setzen** | `IPolicyConfig::SetDeviceFormat` | **nein** | Benutzer (prüfen in M0) |
| Audioverbesserungen lesen | `PKEY_AudioEndpoint_Disable_SysFx`; `IAudioEffectsManager` (ab Windows 11 22H2) für Effekte je Strom | ja | Benutzer |
| Audioverbesserungen setzen | Property Store mit `STGM_WRITE` | ja | **Administrator** |
| Räumlicher Klang lesen | `ISpatialAudioClient` (unterstützte Formate) | ja | Benutzer |
| Räumlicher Klang setzen | nicht dokumentiert | **nein** | – (nur Anzeige + Sprung in Windows) |
| Gerät zulassen/deaktivieren | `IPolicyConfig::SetEndpointVisibility` | **nein** | Administrator vermutet; ab 0.3.7 erst als Benutzer versucht, bei „Zugriff verweigert“ mit UAC (Test W-45) |
| Lautstärkemixer je App | `IAudioSessionManager2::GetSessionEnumerator`, `IAudioSessionControl2` (Prozess), `ISimpleAudioVolume`, `IAudioSessionNotification` | ja | Benutzer |
| Ausgabegerät je App | `IAudioPolicyConfigFactory` (WinRT, nicht dokumentiert) | **nein** | – (erst nach 1.0, Vorschlag V-04) |
| Mikrofonverstärkung | `IDeviceTopology` → Teil mit Namen „Microphone Boost“/Subtyp `KSNODETYPE_LOUDNESS` → `IAudioVolumeLevel` | ja | Benutzer |
| Monoaudio | Registry `HKCU\Software\Microsoft\Multimedia\Audio`, Wert `AccessibilityMonoMixState` (DWORD); **wirkt erst nach Ab- und Anmelden** (M0, W-23); sofort nur über die Windows-Einstellungen (`ms-settings:easeofaccess-audio`) | nein (Registry) | Benutzer (bestätigt in M0) |
| Ducking (Kommunikation) | Registry `HKCU\Software\Microsoft\Multimedia\Audio`, `UserDuckingPreference` (0 = alles stumm, 1 = 80 %, 2 = 50 %, 3 = nichts) | nein (Registry) | Benutzer |
| Testton | eigener Render-Strom `IAudioClient`/`IAudioRenderClient` mit Sinus 440 Hz, 1 s | ja | Benutzer |
| Sprung in Windows | `ShellExecuteW("ms-settings:sound")`, `ms-settings:sound-devices`, `ms-settings:apps-volume`, `control mmsys.cpl` | ja | Benutzer |

Wichtig: Microsoft weist darauf hin, dass `IAudioEndpointVolume` die **Endpunkt-Lautstärke** ändert (wie der Schieberegler in den Einstellungen) und nicht für die Lautstärke einzelner Programme gedacht ist; genau das wollen wir hier. Die Lautstärke einzelner Programme läuft über `ISimpleAudioVolume` der Sitzungen.

## 1.3 Kamera-Einstellungen (ms-settings:camera)

### Was der Dialog kann

| Bereich | Einstellung | Wirkung |
|---|---|---|
| **Liste** | angeschlossene Kameras, Netzwerkkameras hinzufügen, deaktivierte Kameras | |
| **je Kamera** | Vorschau | Live-Bild |
| | Aktivieren / Deaktivieren | Gerät im Geräte-Manager aus/ein |
| | **Helligkeit**, **Kontrast** | VideoProcAmp-Eigenschaften, als **Standard für alle Apps** gespeichert |
| | Drehung (0°, 90°, 180°, 270°) | Bilddrehung, Standard für alle Apps |
| | Video-HDR | erweiterte Steuerung, wenn die Kamera es kann |
| | **Windows Studio Effects** (nur mit NPU, z. B. Copilot+ PCs): Hintergrundeffekte (Weichzeichnen Standard/Porträt), Blickkontakt (Standard/Teleprompter), Automatische Bildausschnitt-Anpassung (Auto Framing), Porträtbeleuchtung, kreative Filter | Erweiterte Kamerasteuerungen des Treibers (Driver-MFT) |
| | Erweitert: mehreren Apps gleichzeitig Zugriff erlauben (ab 24H2), Standardwerte zurücksetzen, Problembehandlung | |
| **Datenschutz** (`ms-settings:privacy-webcam`) | Kamerazugriff gesamt und je App | Zugriffsfreigabe (Consent Store) |

### Schnittstellen dahinter

| Einstellung | Schnittstelle | dokumentiert | Rechte |
|---|---|---|---|
| Kameras auflisten | `MFEnumDeviceSources` mit `MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID` (Name, symbolischer Link); Änderungen über `RegisterDeviceNotificationW` (`KSCATEGORY_VIDEO_CAMERA`) | ja | Benutzer |
| Vorschau | `IMFSourceReader` mit `MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING` → RGB32 → Ausgabe per GDI `StretchDIBits` (ab M5 optional D3D11) | ja | Benutzer + Kamerafreigabe für Desktop-Apps |
| Helligkeit, Kontrast, Sättigung, Schärfe, Gamma, Weißabgleich, Gegenlicht, Netzfrequenz (50/60 Hz) | `IAMVideoProcAmp` (`GetRange`, `Get`, `Set`, Flag Auto/Manuell) über `IMFMediaSource::QueryInterface` | ja (Microsoft empfiehlt für Neues Media Foundation; `IAMVideoProcAmp` ist dort weiter der Weg zu den KS-Eigenschaften) | Benutzer |
| Belichtung, Fokus, Zoom, Schwenk/Neigung | `IAMCameraControl` (gleiches Muster) | ja | Benutzer |
| **Standard für alle Apps speichern** (wie Windows) | `CoCreateInstance(CLSID_CameraConfigurationManager)` → `IMFCameraConfigurationManager::LoadDefaults` (mit dem `IMFActivate` der Kamera) → `IMFCameraControlDefaultsCollection::GetOrAddControl` / `GetOrAddExtendedControl` → `SaveDefaults` (Frame Server wendet sie bei jeder App an) | ja, ab Windows 11 22H2 (SDK 22621) | Lesen: Benutzer ([m0](m0/2026-12-17-wolfi-w1126-0.0.5.md)); **Schreiben: Administrator** (Befund W-42b, 21.12.2026: als Benutzer „Zugriff verweigert“, als Administrator gespeichert) |
| Studio Effects, HDR, Drehung | `IMFExtendedCameraController::GetExtendedCameraControl` mit `KSPROPERTY_CAMERACONTROL_EXTENDED_BACKGROUNDSEGMENTATION`, `_EYEGAZECORRECTION`, `_DIGITALWINDOW` (Auto Framing), `_VIDEOHDR`; Fähigkeiten über `GetCapabilities` | ja (Windows 11) | Benutzer |
| Kamera aktivieren/deaktivieren | SetupAPI `SetupDiSetClassInstallParamsW` + `DIF_PROPERTYCHANGE` (`DICS_ENABLE/DISABLE`) bzw. CfgMgr `CM_Disable_DevNode` | ja | **Administrator** |
| Kamera belegt / Zugriff verweigert | `MF_E_HW_MFT_FAILED_START_STREAMING`, `E_ACCESSDENIED` beim Öffnen; Freigabe in `HKCU\…\CapabilityAccessManager\ConsentStore\webcam` (nur lesen, Hinweis an Nutzer) | teils | Benutzer |
| Sprung in Windows | `ms-settings:camera`, `ms-settings:privacy-webcam`, `ms-settings:privacy-microphone` | ja | Benutzer |

**Wichtig zum Speichern:** Ein Wert, der nur über `IAMVideoProcAmp::Set` gesetzt wird, gilt, solange die Kamera geöffnet ist oder bis eine andere App ihn überschreibt. Windows 11 speichert Helligkeit und Kontrast aus den Einstellungen dagegen **dauerhaft für alle Apps** über den Frame Server. somika macht beides: Vorschau-Wert sofort setzen, und mit der Schaltfläche **„Als Standard für alle Apps“** über `IMFCameraConfigurationManager` dauerhaft speichern (wie Windows).

### Ergebnisse des Vorversuchs M0 (Stand 0.0.5)

Gemessen auf **WOLFI-W1126** (Windows 11 26H2, Build 26300, x64) am 17.12.2026; Einzelheiten und Befunde W-01 bis W-14 in [m0/2026-12-17-wolfi-w1126.md](m0/2026-12-17-wolfi-w1126.md).

* `IPolicyConfig` funktioniert auf 26H2 (Format aller aktiven Geräte gelesen).
* Von 21 Audio-Endpunkten sind 5 aktiv; der Rest sind alte Monitore, Docks und Bluetooth-Geräte, oft mit gleichem Namen. Die Oberfläche zeigt nur aktive Geräte.
* Lautstärkebereiche sind je Gerät sehr verschieden (−45…0 dB in 3-dB-Schritten, −96…0 dB, Webcam-Mikrofon +14…+44 dB). Regler arbeiten in Prozent wie Windows.
* Sitzungen im Lautstärkemixer haben oft keinen Anzeigenamen; somika nimmt dann den Namen der exe.
* USB-Kamera Logitech C920: alle ProcAmp- und CameraControl-Regler vorhanden, Netzfrequenz 1 = 50 Hz / 2 = 60 Hz (Gerätestandard 60 Hz, eingestellt 50 Hz). Erweiterte Steuerungen (Studio Effects, HDR) meldet sie nicht; das ist bei USB-Kameras ohne NPU-Anbindung erwartet.
* Windows Studio Effects: auf WOLFI-W1126 **nicht vorhanden** (in den Einstellungen bestätigt, 17.12.2026). Ein anderes Gerät gibt es nicht (F-11); dieser Teil bleibt „nicht auf echter Hardware geprüft“.
* Frame-Server-Standardwerte (`IMFCameraConfigurationManager`) sind auf 26H2 vorhanden; `LoadDefaults` (Lesen) funktioniert ohne Administratorrechte, `SaveDefaults` (Schreiben) **nicht** (Korrektur 21.12.2026, W-42b) (zweiter Lauf mit 0.0.5, [Befunde W-15 bis W-20](m0/2026-12-17-wolfi-w1126-0.0.5.md)).
* Regler mit Automatik (Weißabgleich, Fokus, Belichtung, Verstärkung) ändern ihren Wert selbst; somika zeigt ihn dann nur an.
* Fehlende erweiterte Steuerungen melden sich als 0x80070490 oder 0x80070492; beides heißt „nicht unterstützt“.
* Schreibversuche (M0-4, M0-5, [Befunde W-21 bis W-23](m0/2026-12-17-wolfi-w1126-m0-4-m0-5.md)): Kamera-Standardwert für alle Apps über den Frame Server **funktioniert** (Windows-Kamera-App und Einstellungen übernehmen ihn); Ducking über die Registry **funktioniert sofort**; Monoaudio über die Registry wird angezeigt, **wirkt aber erst nach Ab- und Anmelden**.

## 1.4 Folgen für somika

1. **Fast alles geht mit dokumentierten Schnittstellen und ohne Administratorrechte.** somika läuft als normaler Benutzer (`asInvoker`). Funktionen, die Administratorrechte brauchen (Kamera-Standardwerte für alle Apps speichern (W-42b), Gerät deaktivieren, Audioverbesserungen umschalten, Name ändern), zeigt somika mit Schild-Symbol; ein Klick startet **nur diese eine Aktion** als eigener Aufruf `somika.exe --admin <aktion> <geraet>` mit UAC-Abfrage (Vorschlag V-02).
2. **Nicht dokumentierte Schnittstellen** (`IPolicyConfig`) kapselt somika in einem Modul mit Prüfung beim Start: Wenn die Schnittstelle fehlt oder sich verhält wie erwartet nicht, wird die Funktion ausgegraut und auf die Windows-Einstellungen verwiesen. Das Standardgerät setzen ist die wichtigste Funktion überhaupt, deshalb Teil des Umfangs; räumlicher Klang und Ausgabegerät je App nur Anzeige bzw. später.
3. **Alles, was Windows besser kann, bleibt bei Windows:** Jeder Bereich hat einen Link „In Windows öffnen“ (`ms-settings:`).
4. **Kein Hintergrunddienst, keine Treiber, keine Systemänderung beim Start.** somika ändert nur, was der Nutzer ausdrücklich ändert.

## Quellen

* Microsoft Learn: [About MMDevice API](https://learn.microsoft.com/windows/desktop/CoreAudio/mmdevice-api), [IMMDeviceEnumerator::GetDefaultAudioEndpoint](https://learn.microsoft.com/windows/win32/api/mmdeviceapi/nf-mmdeviceapi-immdeviceenumerator-getdefaultaudioendpoint), [Endpoint Volume Controls](https://learn.microsoft.com/windows/win32/coreaudio/endpoint-volume-controls), [Using the Communication Device](https://learn.microsoft.com/windows/win32/coreaudio/using-the-communication-device), [Device Formats](https://learn.microsoft.com/windows/win32/coreaudio/device-formats), [IAudioClient::GetMixFormat](https://learn.microsoft.com/windows/win32/api/audioclient/nf-audioclient-iaudioclient-getmixformat)
* Microsoft Learn: [IAMVideoProcAmp](https://learn.microsoft.com/windows/win32/api/strmif/nn-strmif-iamvideoprocamp), [VideoProcAmpProperty](https://learn.microsoft.com/windows/win32/api/strmif/ne-strmif-videoprocampproperty), [Configure the Video Quality](https://learn.microsoft.com/windows/win32/directshow/configure-the-video-quality), [Capture device controls for video capture](https://learn.microsoft.com/windows/apps/develop/camera/capture-device-controls-for-video-capture), [VideoDeviceController](https://learn.microsoft.com/uwp/api/windows.media.devices.videodevicecontroller)
* Nicht dokumentiert: `IPolicyConfig` (Beschreibung z. B. im Rust-Crate [com-policy-config](https://lib.rs/crates/com-policy-config); wird von somika selbst deklariert, nicht als Abhängigkeit eingebunden)
