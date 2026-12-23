> [Deutsch](../09-pruefprogramm.md) | **English**

# 9 The Diagnostic Tool `somika probe` (Preliminary Experiment M0)

As of 0.0.4 (2026-12-16). Explains what the diagnostic tool does, how the code is structured, and how to read the report.

## 9.1 Why?

Before building the user interface (from 0.1.0 onward), we test on real machines what Windows and the connected devices actually support. Drivers differ widely: one camera exposes 15 controls, another exposes 3; some microphones allow 24-bit audio, others do not. The report shows this in black and white and determines which fields the UI provides.

## 9.2 Commands

From 0.0.13 onward, somika is a **windowed application**: `somika.exe` without arguments (or double-clicking it) opens the window. The commands below continue to work; in **PowerShell**, append `| Out-Host`, otherwise PowerShell does not wait for completion and output appears only after the prompt, e.g. `.\somika.exe probe --datei bericht.md | Out-Host`.

| Command | Effect | Modifies anything? |
|---|---|---|
| `somika` (no arguments) | Open the window | only what you change in the window |
| `somika probe` | Print report to the screen (Markdown) | no |
| `somika probe --datei bericht.md` | Write report to a file (UTF-8) | no |
| `somika standard <ID> [alle\|standard\|kommunikation]` | Set default audio device (test M0-3) | **yes**, same as in Windows Settings |
| `somika kamera-standard` | List cameras with index and their saved "default values for all apps" (Frame Server) | no |
| `somika kamera-standard <nr> <regler> <wert>` | Save a control value as default for all apps (test M0-4); the value is validated against the camera's supported range first | **yes**, same as "Default" in Windows camera settings; undo with `… entfernen` |
| `somika kamera-standard <nr> <regler> entfernen` | Delete saved default value | **yes** |
| `somika mono [an\|aus]` | Show or toggle mono audio (test M0-5) | with `an`/`aus` **yes** (current user's registry) |
| `somika ducking [stumm\|80\|50\|nichts\|standard]` | Show or change "Communications activity" (test M0-5) | with a value **yes** (current user's registry); `standard` deletes the value |
| `somika einstellungen` | Show location and contents of `somika.ini` (window position and monitor) | no |
| `somika einstellungen zuruecksetzen` | Delete `somika.ini` (factory defaults); close the window first, otherwise it rewrites the file on close | **yes** (only its own file) |
| `somika version`, `somika hilfe` | Version, help | no |

Control names for `kamera-standard`: `helligkeit`, `kontrast`, `farbton`, `saettigung`, `schaerfe`, `gamma`, `farbe`, `weissabgleich`, `gegenlicht`, `verstaerkung`, `netzfrequenz` (image controls) and `schwenken`, `neigen`, `drehen`, `zoom`, `belichtung`, `blende`, `fokus` (camera controls). German umlauts are also accepted (`sättigung`). Run `somika kamera-standard` without arguments to see the camera numbers.

**How saving works (M0-4):** somika loads the camera's stored defaults via `IMFCameraConfigurationManager::LoadDefaults`, creates an entry for the control via `GetOrAddControl` (`KSPROPERTY_VIDEOPROCAMP_S` or `KSPROPERTY_CAMERACONTROL_S`, "manual" flag), writes the value, and persists it with `SaveDefaults`. Windows Frame Server then applies the value to every app that opens the camera. Modeled on the Microsoft sample `Windows-Camera/Samples/CameraSettingsExternalSettingsApp`. No administrator privileges are required.

**What is modified when toggling (M0-5):** only the two values `AccessibilityMonoMixState` and `UserDuckingPreference` under `HKCU\Software\Microsoft\Multimedia\Audio`; the program rejects any other names. Whether Windows applies the change immediately is precisely the question of the preliminary experiment.

At startup, the program verifies that Windows 11 24H2 (Build 26100) or newer is running, and loads system libraries exclusively from `System32` (protection against DLL hijacking, risk assessment R-02).

## 9.3 What Is in the Report

| Section | Content | Source (Windows API) |
|---|---|---|
| **System** | Windows version and build, architecture (x64/ARM64), whether camera default values for all apps are available, whether `IPolicyConfig` works, privacy permissions for camera and microphone, registry values for ducking and mono audio | Registry `HKLM\…\Windows NT\CurrentVersion`, `IMFCameraConfigurationManager` (from 0.0.5 onward via `CoCreateInstance`; 0.0.4 mistakenly looked for a function in `mfsensorgroup.dll`), `IPolicyConfig`, registry `ConsentStore`, `HKCU\…\Multimedia\Audio` |
| **Audio › Output / Input** | per device: name, ID, state, whether default or communications default, volume, mute, channels with balance, dB range, format from settings, mix format, format via `IPolicyConfig`, audio enhancements on/off | `IMMDeviceEnumerator`, `IMMDevice`, Property Store, `IAudioEndpointVolume`, `IAudioClient`, `IPolicyConfig` |
| **Volume Mixer** (only for the default output device) | per application: process ID, name (display name, otherwise from 0.0.5 onward the `.exe` name), state, volume, mute | `IAudioSessionManager2`, `IAudioSessionControl2`, `ISimpleAudioVolume`, `OpenProcess` (read-only rights) + `QueryFullProcessImageNameW` |
| **Cameras** | per camera: name, device link, image controls (brightness, contrast, …) with min/max/step/default/current value/auto, camera controls (exposure, focus, zoom, …), extended controls (background, eye contact, auto-framing, HDR) with capabilities and current state as bitmasks, from 0.0.5 onward count of saved Frame Server defaults | `MFEnumDeviceSources`, `IMFMediaSource`, `IAMVideoProcAmp`, `IAMCameraControl`, `IMFExtendedCameraController`, `IMFCameraConfigurationManager::LoadDefaults` (read-only) |

**Reading guide for extended controls:** "Capabilities" is a bitmask of what the camera supports; "current" shows what is enabled. If an error such as "Element not found" appears there, the camera does not support that control (typical without an NPU). Values for background, eye contact, and auto-framing only exist on cameras with Windows Studio Effects (camera routed through the NPU of a Copilot+ PC). A USB camera such as the Logitech C920 on WOLFI-W1126 reports "Element not found" for all of these; that is expected.

**Power line frequency:** For USB cameras (UVC), the value means 1 = 50 Hz and 2 = 60 Hz (0 = off, 3 = automatic, if supported by the camera).

A value showing "–" with text in parentheses means it could not be read, along with the reason returned by Windows (e.g., "Device not active"). "not set" for registry values means Windows uses the default (e.g., ducking: attenuate other sounds by 80%; mono audio: off).

**`IPolicyConfig`** is reported in three states (from 0.0.4 onward): "present and functional" (format of the default device was read), "present (not tested: no default output device)", or "missing" with reason.

## 9.4 Code Structure

| File | Content |
|---|---|
| `src/main.rs` | Startup (window or command line), Windows version check, execution flow, timestamp |
| `src/einstellungen.rs` | `somika.ini`: reader and writer, saving and restoring window position (finding monitor again, converting coordinates, clamping into bounds); tested on Linux |
| `src/farben.rs` | Light, dark, or high-contrast themes; dark colors with contrast verification; tested on Linux |
| `src/win/testton.rs` | Test tone on the selected device (dedicated thread, `IAudioClient`, shared mode) |
| `src/win/melder.rs` | Notifications from Windows (devices, default device, volume) forwarded to the window |
| `src/win/monitor.rs` | Enumerating monitors (work area, scaling, identifier) |
| `src/layout.rs` | Layout calculation in DIP according to `docs/03` (columns, fields, DIP/pixel conversion); tested on Linux |
| `src/ausgabe.rs` | Percentage, balance, and test tone (sine wave, conversion to device format) for the Output section; tested on Linux |
| `src/win/fenster.rs` | The application window (Win32, Common Controls 6, per-monitor DPI); Output and Input as a shared audio section |
| `src/pegel.rs` | Level meter: segments, color thresholds, decay; tested on Linux (from 0.1.2 onward) |
| `src/win/pegelmesser.rs` | Capture stream for the level meter, discards samples immediately (from 0.1.2 onward) |
| `src/verstaerkung.rs` | Microphone boost: selecting node, slider ↔ dB, display; tested on Linux (from 0.1.4 onward) |
| `src/win/topologie.rs` | Reading audio topology (DeviceTopology API), finding and setting boost (from 0.1.4 onward) |
| `src/win/anhoeren.rs` | "Listen to microphone": play back captured audio immediately on the output device, dedicated thread (from 0.1.8 onward) |
| `src/info.rs` | Texts and allowed links of the "About somika" dialog; tested on Linux (from 0.1.11 onward) |
| `src/vorschau.rs` | Camera preview: format selection, fitting, height, row copying, error messages, status line; tested on Linux (from 0.2.1 onward) |
| `src/win/vorschau.rs` | Camera preview: dedicated thread using Media Foundation Source Reader (RGB32), latest frame for the window (from 0.2.1 onward) |
| `src/sprache.rs` | UI language (from 0.4.5 onward): selection based on `somika.ini` or Windows display language, `t` (text in both languages) and `f` (with formatted values); tested on Linux |
| `src/win/zugang.rs` | Accessibility (from 0.4.4 onward): screen reader names (dynamic annotation, `IAccPropServices`), live region for the status/hint line |
| `src/win/fenster/grossbild.rs` | Large camera window (from 0.4.2 onward): renders the preview image large, fullscreen, mirror, grid, always-on-top |
| `src/regler.rs` | Camera controls in the window: which ones (primary and additional controls), type (slider, toggle, dropdown), validation of driver values, slider ↔ value conversion, display with unit, pan/tilt lock; tested on Linux (from 0.2.3 onward, extended in 0.2.4) |
| `src/admin.rs` | Administrator invocation `somika --admin` (from 0.3.4 onward, R-03): fixed action list, parsing and validating arguments, building command line, interpreting result (pure logic, tested) |
| `src/eingabe.rs` | "Rename" input dialog (from 0.3.10 onward): template for `DialogBoxIndirectParamW` and name validation (pure logic, tested) |
| `src/protokoll.rs` | Log of actions that modify Windows for all users (from 0.4.0 onward, `cra/03` A-12): `somika-protokoll.txt`, can be disabled (tested) |
| `src/win/admin.rs` | Administrator invocation: launch from the window with UAC prompt (`ShellExecuteExW` with `runas`, own `.exe`), execute the single action in the elevated process |
| `src/mixer.rs` | Volume mixer: grouping sessions by app, naming, sorting; tested on Linux (from 0.1.9 onward) |
| `.github/workflows/release.yml`, `ci/sicherheitsbericht.sh` | Release with tag, `.exe`, `SHA256SUMS`, security report (from 0.0.19 onward) |
| `.github/workflows/rustsec.yml` | `cargo deny` weekly against the latest RustSec database (from 0.1.0 onward) |
| `sicherheit/audits/` | Security audit per milestone (from 0.1.0 onward) |
| `build.rs`, `res/somika.exe.manifest` | Embed manifest and version resource into the `.exe`; delay-load non-system DLLs (`/DELAYLOAD`, `/DEPENDENTLOADFLAG`, from 0.3.11 onward) |
| `ci/importe.py` | Verifies the import table of the `.exe` (DLL planting, audit M4-B1) |
| `src/versionsressource.rs` | Generates the version resource (`VS_VERSIONINFO`, `.res` file); tested on Linux |
| `src/steuerung.rs` | Names and values for write experiments (camera controls, ducking levels); no Windows code, tested on Linux |
| `src/bericht.rs` | Report data and Markdown output; no Windows code, hence also tested on Linux (percentage, balance, format string, escaping device names for tables) |
| `src/win/mod.rs` | Windows error messages |
| `src/win/com.rs` | Starting/shutting down COM and Media Foundation, taking ownership of and freeing Windows strings |
| `src/win/system.rs` | DLL search path, Windows version, registry (read; write only mono audio and ducking), privacy permissions |
| `src/win/audio.rs` | Audio endpoints, volume, formats, volume mixer (report; from 0.1.9 onward also `Mixer` for the window: reading and setting per app) |
| `src/win/policy_config.rs` | The undocumented `IPolicyConfig` interface (default device, format) |
| `src/win/kamera.rs` | Cameras and their controls; reading, setting, and removing defaults for all apps; camera list (name, symbolic link) for the window (from 0.2.1 onward); `Steuer`: reading and setting controls of an open camera (from 0.2.3 onward) |

Rules: `unsafe` appears only under `src/win/`, every occurrence accompanied by a `SICHER:` comment explaining why the call is sound. Values from drivers are never written unvalidated into tables (`bericht::zelle`). All Windows resources are held in Rust types with automatic release or freed immediately after use.
