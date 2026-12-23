> [Deutsch](../01-windows-analyse.md) | **English**

# 1 Analysis: The Windows Sound and Camera Settings

As of 0.0.1 (2026-12-16). Baseline: Windows 11 24H2/25H2 (Build 26100/26200); somika does not support older Windows versions (manufacturer requirement, 2026-12-16), Microsoft documentation on Core Audio, Media Foundation, and Windows.Media.Devices. Everything marked **"verify in M0"** is confirmed on real hardware during the technical pre-study (milestone M0) (test machine **WOLFI-W1126** on the manufacturer's network, x64 with a USB camera; Studio Effects are not available there, see [m0](m0/2026-12-17-wolfi-w1126.md)) before entering the implementation plan.

## 1.1 Overview: Who Talks to Whom

```mermaid
flowchart LR
  subgraph Win["Windows Settings (ms-settings:)"]
    S["System › Sound<br/>ms-settings:sound"]
    K["Bluetooth & devices › Cameras<br/>ms-settings:camera"]
  end
  subgraph Audio["Audio Stack"]
    MMD["MMDevice API<br/>IMMDeviceEnumerator, IMMDevice"]
    EPV["EndpointVolume API<br/>IAudioEndpointVolume, IAudioMeterInformation"]
    SES["Sessions (Volume Mixer)<br/>IAudioSessionManager2, ISimpleAudioVolume"]
    TOP["DeviceTopology API<br/>IDeviceTopology, IAudioVolumeLevel"]
    POL["IPolicyConfig<br/>(undocumented)"]
    AES["Audio service AudioSrv + AudioEndpointBuilder<br/>audiodg.exe (APOs, effects)"]
  end
  subgraph Video["Camera Stack"]
    MF["Media Foundation<br/>IMFMediaSource, IMFSourceReader"]
    WRT["Windows.Media.Capture / Devices<br/>MediaCapture, VideoDeviceController"]
    KS["Kernel Streaming Properties<br/>PROPSETID_VIDCAP_VIDEOPROCAMP / CAMERACONTROL,<br/>KSPROPERTY_CAMERACONTROL_EXTENDED_*"]
    FS["Windows Camera Frame Server<br/>(FrameServer service, defaults)"]
    CFG["IMFCameraConfigurationManager<br/>IMFCameraControlDefaults (from 22H2)"]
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

Both pages in Windows Settings are **not proprietary driver dialogs**, but frontends over the same system services that any other program can use. Most settings are accessible via **documented** interfaces; a small remainder (setting the default device, disabling/enabling a device, setting the format, spatial audio) is only reachable via the **undocumented** COM interface `IPolicyConfig` that Windows itself uses.

## 1.2 Sound Settings (ms-settings:sound)

### What the Dialog Can Do

| Section | Setting | Effect |
|---|---|---|
| **Output** | Select output device | Sets the default playback device (all three roles: Console, Multimedia, Communications) |
| | Volume, Mute | Endpoint volume (master) |
| | Device properties: Name, Icon | Display name of the endpoint (requires administrator privileges) |
| | Allow / Don't allow | Disables the endpoint (state `DEVICE_STATE_DISABLED`) |
| | Format (e.g., 24 bit, 48,000 Hz) | Shared-mode format of the audio engine |
| | Audio enhancements (Device Default / Off) | Enables/disables system effects (APOs) |
| | Spatial audio (Off, Windows Sonic, Dolby Atmos, DTS) | Spatial audio format of the endpoint |
| | Left/right balance | Per-channel volume levels |
| | Mono audio | Mixes left and right channels (accessibility setting, global) |
| | Test | Plays a test tone |
| **Input** | Select input device | Default recording device |
| | Input volume | Endpoint volume of the microphone |
| | Test microphone / level | Level meter (peak meter) |
| | Format, Audio enhancements, Voice Clarity (device-dependent) | Same as Output |
| **Advanced** | All sound devices, Volume mixer (per-app volume and output device), Troubleshoot | |
| **More sound settings** (`mmsys.cpl`) | Communications (ducking: attenuate other sounds during calls), Exclusive mode, "Listen to this device", **Microphone Boost** on the Levels tab | Legacy Control Panel |

### Underlying Interfaces

| Setting | Interface | Documented | Privileges |
|---|---|---|---|
| List devices, name, status, icon, change notifications | `IMMDeviceEnumerator::EnumAudioEndpoints`, `IMMDevice::OpenPropertyStore` (`PKEY_Device_FriendlyName`, `PKEY_DeviceClass_IconPath`), `IMMNotificationClient` | yes | User |
| Read default device | `IMMDeviceEnumerator::GetDefaultAudioEndpoint(eRender/eCapture, eConsole/eCommunications)` | yes | User |
| **Set default device** | `IPolicyConfig::SetDefaultEndpoint(id, rolle)` (CLSID `870AF99C-171D-4F9E-AF0D-E63DF40C2BC9`) | **no** | User |
| Volume, mute, balance | `IAudioEndpointVolume::SetMasterVolumeLevelScalar`, `SetMute`, `SetChannelVolumeLevelScalar`; external changes via `IAudioEndpointVolumeCallback` | yes | User |
| Level meter | `IAudioMeterInformation::GetPeakValue` (input: only while a capture stream is open, hence a dedicated `IAudioClient` capture stream in shared mode) | yes | User |
| Read format | `PKEY_AudioEngine_DeviceFormat` in the property store, `IAudioClient::GetMixFormat` | yes | User |
| **Set format** | `IPolicyConfig::SetDeviceFormat` | **no** | User (verify in M0) |
| Read audio enhancements | `PKEY_AudioEndpoint_Disable_SysFx`; `IAudioEffectsManager` (from Windows 11 22H2) for per-stream effects | yes | User |
| Set audio enhancements | Property store with `STGM_WRITE` | yes | **Administrator** |
| Read spatial audio | `ISpatialAudioClient` (supported formats) | yes | User |
| Set spatial audio | undocumented | **no** | – (display only + link to Windows) |
| Allow/disable device | `IPolicyConfig::SetEndpointVisibility` | **no** | Administrator assumed; from 0.3.7 tried as user first, UAC on "Access denied" (test W-45) |
| Per-app volume mixer | `IAudioSessionManager2::GetSessionEnumerator`, `IAudioSessionControl2` (process), `ISimpleAudioVolume`, `IAudioSessionNotification` | yes | User |
| Per-app output device | `IAudioPolicyConfigFactory` (WinRT, undocumented) | **no** | – (post-1.0, proposal V-04) |
| Microphone boost | `IDeviceTopology` → part named "Microphone Boost"/subtype `KSNODETYPE_LOUDNESS` → `IAudioVolumeLevel` | yes | User |
| Mono audio | Registry `HKCU\Software\Microsoft\Multimedia\Audio`, value `AccessibilityMonoMixState` (DWORD); **only takes effect after signing out and back in** (M0, W-23); immediate only via Windows Settings (`ms-settings:easeofaccess-audio`) | no (Registry) | User (confirmed in M0) |
| Ducking (Communications) | Registry `HKCU\Software\Microsoft\Multimedia\Audio`, `UserDuckingPreference` (0 = mute all, 1 = 80%, 2 = 50%, 3 = do nothing) | no (Registry) | User |
| Test tone | Own render stream `IAudioClient`/`IAudioRenderClient` with 440 Hz sine wave, 1 s | yes | User |
| Jump to Windows | `ShellExecuteW("ms-settings:sound")`, `ms-settings:sound-devices`, `ms-settings:apps-volume`, `control mmsys.cpl` | yes | User |

Important: Microsoft notes that `IAudioEndpointVolume` changes the **endpoint volume** (like the slider in Settings) and is not intended for individual application volumes; that is precisely what we want here. Per-application volume goes through `ISimpleAudioVolume` on the audio sessions.

## 1.3 Camera Settings (ms-settings:camera)

### What the Dialog Can Do

| Section | Setting | Effect |
|---|---|---|
| **List** | Connected cameras, add network cameras, disabled cameras | |
| **Per camera** | Preview | Live image |
| | Enable / Disable | Turns the device on/off in Device Manager |
| | **Brightness**, **Contrast** | VideoProcAmp properties, saved as **defaults for all apps** |
| | Rotation (0°, 90°, 180°, 270°) | Image rotation, default for all apps |
| | Video HDR | Extended control if supported by the camera |
| | **Windows Studio Effects** (NPU only, e.g., Copilot+ PCs): Background effects (Standard/Portrait blur), Eye contact (Standard/Teleprompter), Automatic framing, Portrait light, Creative filters | Extended camera controls of the driver (Driver MFT) |
| | Advanced: Allow multiple apps to use camera at the same time (from 24H2), Reset defaults, Troubleshoot | |
| **Privacy** (`ms-settings:privacy-webcam`) | Camera access globally and per app | Access consent (Consent Store) |

### Underlying Interfaces

| Setting | Interface | Documented | Privileges |
|---|---|---|---|
| List cameras | `MFEnumDeviceSources` with `MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID` (name, symbolic link); changes via `RegisterDeviceNotificationW` (`KSCATEGORY_VIDEO_CAMERA`) | yes | User |
| Preview | `IMFSourceReader` with `MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING` → RGB32 → rendered via GDI `StretchDIBits` (optional D3D11 from M5) | yes | User + desktop app camera permission |
| Brightness, contrast, saturation, sharpness, gamma, white balance, backlight compensation, power line frequency (50/60 Hz) | `IAMVideoProcAmp` (`GetRange`, `Get`, `Set`, Auto/Manual flag) via `IMFMediaSource::QueryInterface` | yes (Microsoft recommends Media Foundation for new code; `IAMVideoProcAmp` remains the path to KS properties there) | User |
| Exposure, focus, zoom, pan/tilt | `IAMCameraControl` (same pattern) | yes | User |
| **Save defaults for all apps** (like Windows) | `CoCreateInstance(CLSID_CameraConfigurationManager)` → `IMFCameraConfigurationManager::LoadDefaults` (with the camera's `IMFActivate`) → `IMFCameraControlDefaultsCollection::GetOrAddControl` / `GetOrAddExtendedControl` → `SaveDefaults` (Frame Server applies them to every app) | yes, from Windows 11 22H2 (SDK 22621) | Read: User ([m0](m0/2026-12-17-wolfi-w1126-0.0.5.md)); **Write: Administrator** (finding W-42b, 2026-12-21: "Access denied" as user, saved as administrator) |
| Studio Effects, HDR, rotation | `IMFExtendedCameraController::GetExtendedCameraControl` with `KSPROPERTY_CAMERACONTROL_EXTENDED_BACKGROUNDSEGMENTATION`, `_EYEGAZECORRECTION`, `_DIGITALWINDOW` (Auto Framing), `_VIDEOHDR`; capabilities via `GetCapabilities` | yes (Windows 11) | User |
| Enable/disable camera | SetupAPI `SetupDiSetClassInstallParamsW` + `DIF_PROPERTYCHANGE` (`DICS_ENABLE/DISABLE`) or CfgMgr `CM_Disable_DevNode` | yes | **Administrator** |
| Camera in use / access denied | `MF_E_HW_MFT_FAILED_START_STREAMING`, `E_ACCESSDENIED` on open; permission in `HKCU\…\CapabilityAccessManager\ConsentStore\webcam` (read-only, user notice) | partial | User |
| Jump to Windows | `ms-settings:camera`, `ms-settings:privacy-webcam`, `ms-settings:privacy-microphone` | yes | User |

**Important on saving:** A value set only through `IAMVideoProcAmp::Set` applies while the camera is open or until another app overwrites it. By contrast, Windows 11 stores brightness and contrast from Settings **permanently for all apps** via the Frame Server. somika does both: applies the preview value immediately, and saves it permanently via `IMFCameraConfigurationManager` with the **"Save as default for all apps"** button (just like Windows).

### Results of Technical Pre-Study M0 (as of 0.0.5)

Measured on **WOLFI-W1126** (Windows 11 26H2, Build 26300, x64) on 2026-12-17; details and findings W-01 through W-14 in [m0/2026-12-17-wolfi-w1126.md](m0/2026-12-17-wolfi-w1126.md).

* `IPolicyConfig` works on 26H2 (format of all active devices read).
* Out of 21 audio endpoints, 5 are active; the rest are old monitors, docks, and Bluetooth devices, often with identical names. The UI shows only active devices.
* Volume ranges differ widely by device (−45…0 dB in 3 dB steps, −96…0 dB, webcam microphone +14…+44 dB). Sliders work in percent like Windows.
* Sessions in the volume mixer often have no display name; somika falls back to the `.exe` filename.
* USB camera Logitech C920: all ProcAmp and CameraControl sliders present, power line frequency 1 = 50 Hz / 2 = 60 Hz (device default 60 Hz, currently set to 50 Hz). Extended controls (Studio Effects, HDR) are not reported; this is expected for USB cameras without NPU integration.
* Windows Studio Effects: **not available** on WOLFI-W1126 (confirmed in Windows Settings, 2026-12-17). No other test device is available (F-11); this part remains "not tested on real hardware".
* Frame Server defaults (`IMFCameraConfigurationManager`) are present on 26H2; `LoadDefaults` (reading) works without administrator privileges, `SaveDefaults` (writing) **does not** (correction 2026-12-21, W-42b) (second run with 0.0.5, [Findings W-15 to W-20](m0/2026-12-17-wolfi-w1126-0.0.5.md)).
* Controls with Auto mode (white balance, focus, exposure, gain) change their own values; somika displays the current value read-only in that state.
* Missing extended controls report 0x80070490 or 0x80070492; both mean "not supported".
* Write tests (M0-4, M0-5, [Findings W-21 to W-23](m0/2026-12-17-wolfi-w1126-m0-4-m0-5.md)): camera default for all apps via Frame Server **works** (Windows Camera app and Settings adopt it); ducking via the Registry **takes effect immediately**; mono audio via the Registry is reflected in the UI, **but only takes effect after signing out and back in**.

## 1.4 Implications for somika

1. **Almost everything works with documented interfaces and without administrator privileges.** somika runs as a standard user (`asInvoker`). Actions requiring administrator privileges (saving camera defaults for all apps (W-42b), disabling a device, toggling audio enhancements, renaming a device) are marked with a shield icon; clicking launches **only that single action** as a separate invocation `somika.exe --admin <aktion> <geraet>` with a UAC prompt (proposal V-02).
2. **Undocumented interfaces** (`IPolicyConfig`) are encapsulated in a single module with a startup check: if the interface is missing or does not behave as expected, the feature is disabled and the user is referred to Windows Settings. Setting the default device is the single most important feature and therefore in scope; spatial audio and per-app output device are display-only or deferred.
3. **Everything Windows does better stays in Windows:** each section includes an "Open in Windows" link (`ms-settings:`).
4. **No background service, no drivers, no system changes at startup.** somika only changes what the user explicitly modifies.

## Sources

* Microsoft Learn: [About MMDevice API](https://learn.microsoft.com/windows/desktop/CoreAudio/mmdevice-api), [IMMDeviceEnumerator::GetDefaultAudioEndpoint](https://learn.microsoft.com/windows/win32/api/mmdeviceapi/nf-mmdeviceapi-immdeviceenumerator-getdefaultaudioendpoint), [Endpoint Volume Controls](https://learn.microsoft.com/windows/win32/coreaudio/endpoint-volume-controls), [Using the Communication Device](https://learn.microsoft.com/windows/win32/coreaudio/using-the-communication-device), [Device Formats](https://learn.microsoft.com/windows/win32/coreaudio/device-formats), [IAudioClient::GetMixFormat](https://learn.microsoft.com/windows/win32/api/audioclient/nf-audioclient-iaudioclient-getmixformat)
* Microsoft Learn: [IAMVideoProcAmp](https://learn.microsoft.com/windows/win32/api/strmif/nn-strmif-iamvideoprocamp), [VideoProcAmpProperty](https://learn.microsoft.com/windows/win32/api/strmif/ne-strmif-videoprocampproperty), [Configure the Video Quality](https://learn.microsoft.com/windows/win32/directshow/configure-the-video-quality), [Capture device controls for video capture](https://learn.microsoft.com/windows/apps/develop/camera/capture-device-controls-for-video-capture), [VideoDeviceController](https://learn.microsoft.com/uwp/api/windows.media.devices.videodevicecontroller)
* Undocumented: `IPolicyConfig` (described e.g. in the Rust crate [com-policy-config](https://lib.rs/crates/com-policy-config); declared directly by somika itself rather than pulled in as a dependency)
