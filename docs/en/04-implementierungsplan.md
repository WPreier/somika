> [Deutsch](../04-implementierungsplan.md) | **English**

# 4 Implementation Plan

As of 0.0.1 (2026-12-16). Every milestone ends with a version, a tag, a security report, and a backup (Google Drive + PPC-Seal). Effort in person-days (PD) for one developer with AI assistance.

```mermaid
gantt
  dateFormat YYYY-MM-DD
  title somika to 1.0.0
  section Foundation
  M0 API Proof of Concept (0.0.x)         :m0, 2027-01-04, 5d
  M1 Skeleton + Output (0.1.0)            :m1, after m0, 8d
  section Features
  M2 Input + Mixer (0.2.0)                :m2, after m1, 6d
  M3 Camera Preview + Controls (0.3.0)    :m3, after m2, 8d
  M4 Camera Extended + Admin (0.4.0)      :m4, after m3, 6d
  section Completion
  M5 Polish, Accessibility (0.5.0)        :m5, after m4, 5d
  M6 Release Candidate, CRA Sign-off (1.0.0) :m6, after m5, 5d
```

## M0 Proof of Concept (0.0.3 to 0.0.x, 5 PD)

Goal: confirm on real devices all items marked "verify in M0" from [01-windows-analyse.md](01-windows-analyse.md).

**Status 0.0.3 (2026-12-16):** M0-1 and M0-2 implemented, M0-3 prepared as a command. The probe tool `somika probe` is ready and built by CI for x64 and ARM64; runs on real machines (especially **WOLFI-W1126**) are pending. **Status 0.0.5 (2026-12-17):** first run on WOLFI-W1126 evaluated ([m0/2026-12-17-wolfi-w1126.md](m0/2026-12-17-wolfi-w1126.md)); Frame Server check fixed, application names added in the volume mixer; **second run with 0.0.5 evaluated** ([m0/2026-12-17-wolfi-w1126-0.0.5.md](m0/2026-12-17-wolfi-w1126-0.0.5.md)): Frame Server present, application names work. M0-2 is thus complete. **Status 0.0.9 (2026-12-17):** commands for **M0-4** (`somika kamera-standard`) and **M0-5** (`somika mono`, `somika ducking`) built; **Status 0.0.11 (2026-12-17): M0 completed.** Camera defaults and ducking work, mono audio only takes effect after signing out and back in ([m0/2026-12-17-wolfi-w1126-m0-4-m0-5.md](m0/2026-12-17-wolfi-w1126-m0-4-m0-5.md)). Next up: M1 (0.1.0).

### How to run the proof of concept on a machine (e.g., WOLFI-W1126)

1. **Get the program:** On GitHub in the repository `WPreier/somika` → **Actions** tab → topmost green "CI" run → at the bottom under **Artifacts**, download and extract `somika-x86_64-pc-windows-msvc` (standard PCs) or `somika-aarch64-pc-windows-msvc` (PCs with Snapdragon/ARM processors, e.g., many Copilot+ PCs). To check which type WOLFI-W1126 has: Settings › System › About › "System type" ("ARM-based processor" = ARM64).
2. **Verify checksum** (optional): `Get-FileHash -Algorithm SHA256 .\somika.exe` must match `somika.exe.sha256`.
3. **Run:** Open PowerShell in the extracted folder and enter:
   ```powershell
   .\somika.exe probe --datei "probe-$env:COMPUTERNAME.md"
   ```
   Windows may display "Windows protected your PC" because the program is not yet signed ([07](07-code-signing.md)): "More info" → "Run anyway". The camera LED may blink briefly; no image is captured and nothing is modified.
4. **Best done beforehand:** Connect a headset and camera, and play audio in a second app (e.g., a browser playing music) so the volume mixer shows something. For Windows Studio Effects, briefly check Settings › Bluetooth & devices › Cameras to see whether they are offered.
5. **Result:** The file `probe-WOLFI-W1126.md` contains device names, formats, control ranges, and which interfaces are present (no personal data other than the computer name and device names). Please place it in the repository under `docs/m0/` (overview: [m0/README.md](m0/README.md)) (or paste it into the chat); I will evaluate it and record the findings in [01](01-windows-analyse.md).
6. **Test setting the default device (M0-3):** Copy a device ID from the report ("ID" line, e.g., `{0.0.0.00000000}.{…}`) and run:
   ```powershell
   .\somika.exe standard "{0.0.0.00000000}.{…}"
   ```
   Then check Settings › System › Sound to see whether the device is selected as output. Restore with the ID of the previous device.

### How to test M0-4 and M0-5 (as of somika 0.0.9)

These commands **modify settings**. Each command prints afterward how to revert the change. Download the program as above (step 1) and check the version with `.\somika.exe version` (at least 0.0.9).

**M0-4: Camera default value for all apps** (like "Default" in Windows Camera Settings)

1. Display cameras and stored values:
   ```powershell
   .\somika.exe kamera-standard
   ```
   Expected: "Kamera 1: HD Pro Webcam C920 – keine Standardwerte gespeichert" (no defaults stored).
2. Increase brightness significantly (C920 range: 0 to 255, default 128):
   ```powershell
   .\somika.exe kamera-standard 1 helligkeit 200
   ```
3. Open the **Windows Camera app** (Start › "Camera"). Is the image noticeably brighter?
4. **Settings › Bluetooth & devices › Cameras › HD Pro Webcam C920**: Is the "Brightness" slider around 200?
5. Cross-check: Move the brightness slider in Settings to another value, then run `.\somika.exe kamera-standard` again. Does somika show the new value? (If so, somika and Windows use the same store.)
6. Optional: Restart the computer and open the Camera app. Is the image still brighter?
7. Revert:
   ```powershell
   .\somika.exe kamera-standard 1 helligkeit entfernen
   ```
   Tip: With `.\somika.exe kamera-standard 1 netzfrequenz 1` you save 50 Hz permanently for all apps; this prevents flicker under artificial light (finding W-11).

**M0-5: Mono audio**

1. Show current state: `.\somika.exe mono` (expected: off).
2. Turn on: `.\somika.exe mono an`
3. Listening test (details: [m0, "How to hear mono audio"](m0/2026-12-17-wolfi-w1126-m0-4-m0-5.md#how-to-hear-mono-audio)): `mmsys.cpl` › Playback › Device › Configure › Test plays the tone first on the left, then on the right; with mono audio it comes from both sides both times. Best tested with headphones. Does the sound immediately come equally from both sides? If not: restart the music app. If still not: sign out and sign back in.
4. Settings › Accessibility › Audio (reopen the page): Is "Mono audio" set to **On**?
5. Revert: `.\somika.exe mono aus`

**M0-5: Communications activity (Ducking)**

1. Show current state: `.\somika.exe ducking` (expected: "reduce volume of other sounds by 80%", registry not set).
2. Change: `.\somika.exe ducking nichts`
3. Launch `mmsys.cpl` (Win + R) › **Communications** tab: Is "Do nothing" selected?
4. Revert: `.\somika.exe ducking standard`

**Please report back afterward** (text in chat is sufficient), yes/no for each point: M0-4 steps 3, 4, 5, 6 · Mono audio step 3 (immediately / after app restart / only after sign-in / not at all), step 4 · Ducking step 3. Plus the command outputs if any error message occurred.

For Claude to run the proof of concept itself, WOLFI-W1126 would need to be connected to a Claude session (Claude Desktop App on the machine, or `claude remote-control` in the project folder); your network is not reachable from the cloud session (question F-10).

| No. | Task | Acceptance |
|---|---|---|
| M0-1 | Rust project, define `windows` features, `Cargo.lock`, `deny.toml`, static C runtime, CI `windows-2025` (x64, ARM64), SBOM | CI green, exe < 500 kB · **done 0.0.3**: CI green, `somika.exe` x64 = 281 kB |
| M0-2 | Command-line probe `somika probe` (**implemented 0.0.3**, runs pending): lists audio endpoints, default devices, volumes, formats, cameras, ProcAmp ranges, extended controls | Output on **WOLFI-W1126** (Windows 11 26H2, x64, USB camera, **without** Studio Effects; run 2026-12-17). No machine with Studio Effects is available (F-11). |
| M0-3 | `IPolicyConfig::SetDefaultEndpoint` and `SetDeviceFormat` on Windows 11 24H2/25H2 | Default device switches, Windows Settings reflects it |
| M0-4 | `IMFCameraConfigurationManager`: save brightness as default, Windows Camera app adopts the value (`kamera-standard` command as of 0.0.9) | Value persists across reboot · **passed 2026-12-17** on WOLFI-W1126 (W-21; reboot not separately reported) |
| M0-5 | Mono audio and ducking via Registry; is an audio service restart required? (`mono`, `ducking` commands as of 0.0.9) | documented · Ducking **passed** 2026-12-17 (W-22); mono audio **only takes effect after signing out and back in** (W-23, proposal V-07) |
| M0-6 | Result: analysis updated, decisions recorded | Doc commit · **done 0.0.11** (only decision F-12 on mono audio remained open) |

## M1 Skeleton and Output (0.1.0, 8 PD) – completed 2026-12-19

**Status 0.0.13 (2026-12-17):** first step built. Started without arguments, `somika.exe` now opens a window with the **Output** section: device (active devices only), role with "Set as default" button, volume with numeric display and mute, balance, format, "Open in Windows", and status/hint bar. Input and Camera are placeholders. Layout per [03](03-oberflaeche.md) with three, two, or one column depending on width, system font, per-monitor DPI. External changes (e.g., volume keys) are polled every 0.4 s. **Test on WOLFI-W1126 passed** (all 9 points, [docs/m1](m1/2026-12-17-wolfi-w1126-fenster.md)).

**Status 0.0.14 (2026-12-17):** `somika.ini` (M1-2, partial): The window remembers its position, size, "maximized" state, **and the monitor** (request W-25) and reopens there on the next start. New commands `somika einstellungen` and `somika einstellungen zuruecksetzen`.

**Status 0.0.15 (2026-12-17):** Windows notifications (M1-4): Windows immediately reports plugged-in or unplugged devices, default device changes, format changes, and every change to volume, mute, and balance to somika. Polling every 0.4 s is removed; a fallback interval every 5 s remains (and 0.4 s if Windows rejects registration). **0.0.14 and 0.0.15 passed on WOLFI-W1126** ([docs/m1](m1/2026-12-17-wolfi-w1126-0.0.15.md)).

**Status 0.0.16 (2026-12-17):** **Access keys** (Alt + underlined letter; German UI at this stage): **G**erät (Device), Als **S**tandard (Set as default), **L**autstärke (Volume), St**u**mm (Mute), **B**alance, In **W**indows öffnen (Open in Windows). **Tooltips** showing the full device name (over the dropdown) and full format when text is truncated. Device names and messages containing "&" are rendered properly.

**Status 0.0.17 (2026-12-17):** **Test tone** (M1-3) via the "▶ Testton" ("▶ Test tone") button (Alt + T): 440 Hz sine wave, 1 second, quiet (−12 dBFS), in stereo first 0.5 s left then 0.5 s right, on the device selected in somika (not necessarily the default device). Dedicated thread, shared mode using the device's mix format. **0.0.16 and 0.0.17 passed on WOLFI-W1126** ([docs/m1](m1/2026-12-17-wolfi-w1126-0.0.17.md)).

**Status 0.0.18 (2026-12-17):** **Dark mode and High Contrast** (M1-1): somika follows "Default app mode" (Settings › Personalization › Colors) and switches immediately when changed in Windows, without restarting. Dark title bar (`DWMWA_USE_IMMERSIVE_DARK_MODE`), dark buttons, dropdown, and tooltips (Windows themes `DarkMode_Explorer`, `DarkMode_CFD`), text and background in Windows 11 colors (#202020, white, disabled #9D9D9D; contrast verified). In **High Contrast**, somika paints nothing itself; all colors come from Windows. **Passed on WOLFI-W1126** ([docs/m1](m1/2026-12-19-wolfi-w1126-0.0.18.md)).

**Status 0.0.19 (2026-12-19):** **Release workflow** (M1-6, `.github/workflows/release.yml`): Every new version on `main` automatically creates a GitHub Release `vX.Y.Z` with tag: `somika-X.Y.Z-x64.exe`, `somika-X.Y.Z-arm64.exe`, `SHA256SUMS`, security report (`ci/sicherheitsbericht.sh`), SBOM, seal list, license. Beforehand, Clippy, tests, `cargo deny`, and the manifest are checked again. 0.0.x appears as a pre-release. Downloadable via https://github.com/WPreier/somika/releases (**public without sign-in since 2026-12-20**; previously restricted to authorized users, corrected in 0.1.0). All parts of M1 are now built; next step: version 0.1.0. First release [v0.0.19](https://github.com/WPreier/somika/releases/tag/v0.0.19) created and verified (x64 exe checksum matches).

**Status 0.0.20 (2026-12-19):** **Version info in the exe** (`VS_VERSIONINFO`): file version, product version, product name, company, copyright, description; visible under Properties › Details. Generated by `build.rs` using `src/versionsressource.rs` (no resource compiler needed, tested on Linux); CI and the release workflow verify that the values match the `VERSION` file.

**M1 completed with 0.1.0 (2026-12-19):** all tasks M1-1 through M1-6 built and tested on WOLFI-W1126 (W-24 through W-31, [docs/m1](m1/README.md)); security audit [sicherheit/en/audits/2026-12-19.md](../../sicherheit/en/audits/2026-12-19.md). Intentionally without code signing (manufacturer decision 2026-12-19; F-09 open). New in 0.1.0: CI verifies that no networking library is linked; weekly RustSec check. Next up: **M2** (0.2.0).

### How to test the window (as of somika 0.0.13)

1. Download the exe as in M0 (GitHub › Actions › latest run › Artifacts) and **double-click** it. A window titled "somika 0.0.13" opens, without a black console window.
2. **Device:** The list shows only active output devices (e.g., Teufel CINEBAR ONE, BenQ, PL3482WQ), with the default device selected. Role: "Default and Communications".
3. **Volume:** Move the slider. Does the volume audibly change, and does the taskbar volume icon show the same value? Conversely: change volume via the taskbar or keyboard keys. Does the slider in somika follow within half a second?
4. Click **Mute** and uncheck it again.
5. Slide **Balance** to the left: sound only on the left (headphones). Return to center.
6. **Set as default:** Select another device (e.g., BenQ), click "Set as default". Does audio switch there, and does Settings › System › Sound show the new device? Afterward set Teufel back as default.
7. **Open in Windows** opens Windows Sound Settings.
8. **Window size:** Drag the window narrower (below about 960 and below 640 points width): sections rearrange, nothing overlaps. Drag the window to a monitor with different scaling: font and controls adapt.
9. **Keyboard:** Tab through controls, move sliders with arrow keys.

Please report yes/no for each point and anything you notice (screenshots welcome: Win + Shift + S).

### How to test remembering position and monitor (as of somika 0.0.14)

1. Launch somika 0.0.14. On the very first launch, the window appears centered on the **primary monitor**.
2. Drag the window to **another monitor** (preferably one with different scaling), resize it, and close it.
3. Relaunch: Does the window appear on the **same monitor**, at the same position, and with the same size?
4. **Maximize** on that monitor, close, relaunch: Does it appear maximized there? "Restore Down" (middle button at top right) brings back the previous size.
5. Command Prompt or PowerShell in the exe folder: `.\somika.exe einstellungen | Out-Host` shows where `somika.ini` is stored (next to the exe, otherwise under `%APPDATA%\somika`) and what is inside it.
6. **Missing monitor:** Close the window on a secondary monitor, disconnect that monitor (or in Settings › System › Display choose "Show only on 1"), launch somika: the window appears centered on the primary monitor, not off-screen. Then reconnect the monitor.
7. **Reset:** Close the window, run `.\somika.exe einstellungen zuruecksetzen | Out-Host`, launch somika: centered on the primary monitor again.

### How to verify the version info (as of somika 0.0.20)

1. Download `somika-0.0.20-x64.exe` and `SHA256SUMS` from https://github.com/WPreier/somika/releases and compare the checksum as below.
2. In File Explorer right-click the exe › **Properties** › **Details** tab: File description "somika – Sound, Mikrofon und Kamera auf einer Seite", File version and Product version **0.0.20**, Product name "somika", Copyright "© 2026 Wolfgang Preier (PPC) …", Original filename "somika.exe", Language German (Germany).
3. Task Manager › Details: the "Description" column shows the text above instead of just "somika.exe".
4. Launch the program: everything works as in 0.0.18.

### How to download and verify somika as of 0.0.19 (Releases page)

1. Open https://github.com/WPreier/somika/releases (no sign-in required; the repository has been public since 2026-12-20). At the top it shows "somika 0.0.19" labeled **Pre-release**.
2. Under **Assets**, download `somika-0.0.19-x64.exe` (for WOLFI-W1126), along with `SHA256SUMS`.
3. In PowerShell in the Downloads folder: `Get-FileHash -Algorithm SHA256 .\somika-0.0.19-x64.exe`. The value (case-insensitive) must match the line for `somika-0.0.19-x64.exe` in `SHA256SUMS`.
4. Launch the exe (SmartScreen: "More info" › "Run anyway"), title "somika 0.0.19", everything as in 0.0.18.
5. Open `SICHERHEITSBERICHT-0.0.19.md`: version, commit, `cargo deny` result, checksums, and component list are readable.

### How to test Dark Mode and High Contrast (as of somika 0.0.18)

1. Launch somika 0.0.18, and open Settings › Personalization › Colors alongside it.
2. Set "Default app mode" to **Dark**: somika immediately turns dark: title bar, background, light text, dark buttons and device list. Is everything clearly readable? Are there any white patches or black text on a dark background?
3. Open the device dropdown: dark list with light text? Hover over a truncated name: dark tooltip?
4. Toggle "Mute" on and off: checkmark and label clearly visible? Device without volume control (if present): disabled controls grayed out, yet readable.
5. Restart the window (close, reopen): does it start dark immediately without a white flash?
6. Switch "Default app mode" back to **Light**: somika immediately turns light again, as in 0.0.17.
7. **High Contrast:** Settings › Accessibility › Contrast themes, e.g., apply "Desert" or "Night sky": somika adopts the theme's colors (yellow/green text, etc.). Afterward select "None".

### How to test the test tone (as of somika 0.0.17)

1. Launch somika 0.0.17, select **Teufel CINEBAR ONE**, click "▶ Testton" (or Alt + T).
2. A short tone plays, **first left, then right**; while playing, the button is disabled. Afterward the hint bar reads "Testton beendet." ("Test tone finished.")
3. Select **another device** that is not the default (e.g., a monitor with speakers or the Urbanista headphones): the tone plays there, not on the default device.
4. Slide **Balance** all the way left, play test tone: only the left half is audible. Return balance to center.
5. Check **Mute**, play test tone: nothing audible, and no error message.
6. Comparison: Settings › System › Sound › Device › "Test" sounds different (Windows chime), but the volume should be similar.

### How to test access keys and tooltips (as of somika 0.0.16)

1. Launch somika 0.0.16, press and hold **Alt**: in "Gerät", "Als Standard", "Lautstärke", "Stumm", "Balance", and "In Windows öffnen", one letter each is underlined.
2. **Alt + L**, then arrow keys: the volume slider has focus and moves. **Alt + B** does the same for balance.
3. **Alt + U** toggles Mute on and off. **Alt + G** focuses the device dropdown (Alt + Down Arrow opens it).
4. **Alt + W** opens Sound Settings. **Alt + S** sets the selected device as default (only when it is not already default).
5. Drag the window narrow until the device name is truncated ("…"), hover the mouse over the device dropdown: the **tooltip** displays the full name. Same for the format.

### How to test notifications (as of somika 0.0.15)

1. Launch somika 0.0.15 alongside the taskbar volume icon.
2. Change **volume** with keyboard keys or the taskbar: do the slider and number in somika follow **immediately** (with no noticeable delay)?
3. Toggle **Mute** via the taskbar: is the checkbox in somika updated immediately?
4. **Plug in a device:** Connect Bluetooth headphones (e.g., Urbanista): do they appear in the device list within 1 to 2 seconds? Disconnect: do they disappear?
5. **Switch default device in Windows** (Settings › System › Sound): does the role in somika immediately show whether the selected device is still default?
6. **Idle check without errors:** Leave somika open for 2 minutes, check Task Manager › somika: CPU usage near 0%.

| No. | Task |
|---|---|
| M1-1 | Window, manifest, DPI (`PerMonitorV2`), layout engine per [03-oberflaeche.md](03-oberflaeche.md), system font, dark mode, hint bar (**0.0.13:** everything except dark mode) (**0.0.16:** access keys, tooltips) (**0.0.18:** dark mode, high contrast) |
| M1-2 | `win/system`: COM helpers (RAII), `ms-settings` launches, `somika.ini` (**0.0.14:** `somika.ini` with window position and monitor) |
| M1-3 | Output: device list, set default (Console/Communications), volume, mute, balance, display format, test tone (**0.0.13:** everything except test tone) (**0.0.17:** test tone) |
| M1-4 | Pick up external changes live (`IMMNotificationClient`, `IAudioEndpointVolumeCallback`) (**0.0.15:** implemented) |
| M1-5 | Tests: layout calculation (pure functions, testable on Linux and Windows), INI reader, dB/scalar value conversion (**0.0.13:** layout and percent/balance tested) |
| M1-6 | SBOM, security report, release workflow with `SHA256SUMS` (**0.0.19:** implemented) |

## M2 Input and Volume Mixer (0.2.0, 6 PD) – completed 2026-12-20

Input device, input volume, level meter (dedicated capture stream, active only while visible), microphone boost (DeviceTopology), format, "Listen to microphone" (loopback in a dedicated stream, with feedback warning), per-app volume mixer with app icon, ducking setting, mono audio. Mono audio per F-12 option a: checkbox writes the Registry, hint "Takes effect after signing out and back in", link "Switch in Windows immediately".

Tasks: **M2-1** Input section with level meter (0.1.2) · **M2-2** Microphone boost (0.1.4) · **M2-3** "Listen to microphone" (0.1.8) · **M2-4** Volume mixer (0.1.9) · **M2-5** Ducking and mono audio (0.1.10) · **M2-6** About dialog and "Reset" button (from the 2026-12-19 audit, M-5) and `cargo auditable` (M-4) (0.1.11). Test reports: [docs/m2](m2/README.md).

**Status 0.1.2 (2026-12-20):** **Input section** (M2-1) in the middle column, structured identically to Output: device (active microphones only), role with "Set as default", volume with numeric display and mute, **Level**, format, "Open in Windows". The Output code was refactored into a shared audio section for this purpose (Output and Input share layout, notifications, tooltips, and colors).

* **Level meter:** 20 segments, green up to 70%, yellow up to 90%, red above (colors verified for light and dark mode with contrast ≥ 3:1; system colors in High Contrast). Rises instantly, decays over one second. Windows only measures a microphone's level while an application is capturing; somika opens its own capture stream for this, **only while the window is not minimized**, and immediately discards the audio data unread. Meanwhile, Windows shows the microphone icon in the taskbar ("somika is using your microphone"). Automatic, without a separate toggle button (decision F-14, 2026-12-20). If microphone access for desktop apps is blocked (Settings › Privacy & security › Microphone), this is shown once in the hint bar.
* **Access keys (German UI):** Alt+**A** jumps to Output device, Alt+**E** jumps to Input device (docs/03). Input: Als Standar**d**, Lautstä**r**ke, Stu**m**m, In Windows ö**f**fnen.
* Known issue: in very narrow windows (under 640 points), Input no longer fits completely; scrolling follows in M5.

**Status 0.1.4 (2026-12-20):** **Microphone boost** (M2-2) as a new "Gain" ("Verstärkung") row in Input, matching More sound settings › Recording › Properties › Levels › "Microphone Boost". For this, somika reads the driver's audio topology (DeviceTopology API, `src/win/topologie.rs`): tracing backward from the endpoint to the microphone across all volume nodes. A node is treated as boost if its name indicates boost ("Boost", "Verstärkung"), or otherwise if it only amplifies (starting at 0 dB) and is not the regular volume control (`src/verstaerkung.rs`, tested). If the microphone has no boost (e.g., many USB microphones and webcams), the slider is disabled and displays "–". The tooltip over the slider shows the driver's node name. External changes (e.g., in Windows Properties) appear in somika on the next Windows notification, or after 5 s at the latest. New command **`somika verstaerkung`** lists all topology parts and the selection for each microphone, making it easy to verify whether somika picks the right node. Access key Alt+**V**.

**Status 0.1.5 (2026-12-20):** First test (W-33): The Logitech C920 has no boost, and somika detects this correctly. Found during testing (W-33a): umlauts arrived garbled over `| Out-Host` ("Lautst├ñrke"). As of 0.1.5, when writing to a pipe or file, somika outputs in the console's codepage; when writing directly to the console, it continues to use Unicode. CI displays `somika verstaerkung` and one help line through a pipe.

**Status 0.1.6 (2026-12-20):** The fix from 0.1.5 did not take effect on WOLFI-W1126 (W-33b, PowerShell 5.1, codepage 850): without an attached console, somika fell back to UTF-8. Now somika always attaches to the caller's console (preserving pipe and file handles) and converts to its codepage, or to the OEM codepage if there is no console. New command `somika konsole` shows output type and codepages. **Passed on WOLFI-W1126** (W-33b): console 850, OEM and ANSI 65001 (UTF-8 beta enabled), umlauts correct.

**Status 0.1.8 (2026-12-20):** **Listen to microphone** (M2-3): "Listen to microphone" ("Mikrofon anhören") button (Alt+H) at the bottom left of Input. somika immediately plays back the selected microphone through the **output device** selected in somika (dedicated thread, `src/win/anhoeren.rs`); Windows handles sample rate and channel conversion. The Windows setting "Listen to this device" remains untouched. Latency is about 20 to 70 ms (at most 60 ms buffered; excess is dropped). **Feedback protection:** If the output device is not headphones or a headset (form factor reported by Windows), somika asks first ("Listen anyway?", default No). Listening stops on a second click, when minimizing, and whenever the microphone or output device changes (R-04). Nothing is recorded or saved.

**Status 0.1.9 (2026-12-20):** Tests W-34 ("Listen to microphone") and W-32 (Input section) passed on WOLFI-W1126. **Volume mixer** (M2-4): "VOLUME MIXER" ("LAUTSTÄRKEMIXER") group with one row per app using the output device selected in somika: name, volume (0 to 100, relative to the device volume just like in Windows), numeric value, mute. With three columns it sits below Output, with two columns below Input; in very narrow windows it is still omitted (scrolling in M5). Multiple sessions of one program are combined into a single row. Names match the probe tool (W-07), but without ".exe"; identical names receive the process ID. somika polls sessions every second (paused while minimized) and updates only what changed (`src/mixer.rs` tested, `src/win/audio.rs` `Mixer`). If not all apps fit, "+ N more apps (make window taller)" appears below. App icons and per-app output device selection follow later.

**Status 0.1.10 (2026-12-20):** **Mono audio and "During calls"** (M2-5), implemented according to the M0-5 write experiments (W-22, W-23) and decision F-12 option a. Under "Format" in Output: the **Mono audio** checkbox (Alt+O) and the **Switch in Windows** button (Alt+I). somika writes the value to the user's Registry; Windows only applies it after signing out and back in, which is noted in the hint bar after toggling. Switching via the button in Windows Settings takes effect immediately. Under "Format" in Input: the **During calls** ("Bei Anrufen") dropdown (Alt+N) with the four options from Control Panel (Sound › Communications); it takes effect immediately. Both controls reflect changes made in Windows within 5 s at most. New risk R-12 (only these two values, only on user click). Both sections are one row taller; the mixer shifts downward.

**Status 0.1.11 (2026-12-20):** **M2-6**, the final task of M2. At the bottom right next to the hint bar: **Reset …** (Alt+Z) and **About somika** (Alt+Ü or F1). "About somika" shows version, manufacturer, license, and links to new releases and security reporting; links open the browser only on click, and only to these fixed URLs (`src/info.rs`). "Reset" deletes `somika.ini` after confirmation and centers the window. The release workflow now builds the exe with **`cargo auditable`** (0.7.8): the list of dependencies and versions is embedded in the exe (`.dep-v0` section) so audit tools like `cargo audit bin` can inspect a downloaded binary; the workflow aborts if it is missing. This closes audit measures M-4 and M-5. **Next step:** tests W-35 through W-37 on WOLFI-W1126, then M2 security audit and version **0.2.0**.

**M2 completed with 0.2.0 (2026-12-20):** all tasks M2-1 through M2-6 built and verified on WOLFI-W1126 (W-32 through W-37, [docs/m2](m2/README.md)); security audit [sicherheit/en/audits/2026-12-20.md](../../sicherheit/en/audits/2026-12-20.md). Found and fixed: one `unsafe` call outside `src/win/` (finding M2-B1); CI now checks for this. Feature scope otherwise identical to 0.1.11, still without code signing (F-09). Not testable due to lack of hardware: setting microphone boost (measure M-6). Next up: **M3** (Camera, 0.3.0).

### How to test "About somika" and "Reset" (as of somika 0.1.11)

1. Press **F1** (or click "Über somika"): does the dialog display "somika 0.1.11", "für x64", manufacturer, license, and the location of `somika.ini`?
2. Click "GitHub › Releases": does the browser open the Releases page? "Vertraulich melden" ("Report confidentially"): does the security policy page open? Close with "OK" or Esc.
3. Move the window, close, and relaunch: is position remembered (as before)?
4. **Reset …** ("Zurücksetzen …", Alt+Z): confirmation prompt with "No" preselected? "No": nothing happens. Again, "Yes": window jumps to the center of the primary monitor, hint bar says "Zurückgesetzt: somika.ini gelöscht …"?
5. Move the window, close, relaunch: does somika start centered (position was not saved after reset)? Then move, close, relaunch: remembered again?
6. Optional (PowerShell): `Select-String -Path .\somika-0.1.11-x64.exe -Pattern '.dep-v0' -SimpleMatch -Quiet` prints `True`.

### How to test Mono audio and "During calls" (as of somika 0.1.10)

1. Launch somika. Does **Mono audio** show the same state as Windows (Settings › Accessibility › Audio)? Does **During calls** show the same as `mmsys.cpl` › Communications tab (without prior change: "Reduce the volume of other sounds by 80%")?
2. Set **During calls** to "Do nothing". Reopen `mmsys.cpl` › Communications: is "Do nothing" selected? Hint bar says "… (takes effect immediately)"?
3. Conversely, select a different option in `mmsys.cpl` and click "OK": does somika follow within 5 s? Afterward set back to "Reduce the volume of other sounds by 80%".
4. Click **Mono audio**: hint bar says "Mono audio on saved. Takes effect after signing out and back in …"? Windows Settings › Accessibility › Audio (reopen page): is Mono audio set to On?
5. **Switch in Windows** (Alt+I): does Accessibility › Audio open? Toggle off and on there: does somika follow within 5 s? Does it take audible effect immediately (test tone in somika: left and right both play from both sides)?
6. Turn Mono audio **off** again (in somika or Windows).
7. Keyboard: test Alt+O, Alt+I, and Alt+N; is text clearly readable in dark mode?

### How to test the volume mixer (as of somika 0.1.9)

1. Play audio in two applications beforehand, e.g., a browser with music and a video in another program. Drag somika wide enough (three columns) and select the device playing audio under **Output**.
2. Under **VOLUME MIXER**, are System Sounds and both applications listed with readable names? For comparison: Windows Settings › System › Sound › Volume mixer.
3. Move an app's slider: does only that app get quieter? Does the slider in the Windows mixer move with it? Conversely, change it in the Windows mixer: does somika follow within one second?
4. Click **Mute** for an app: is the app silent and shown as muted in Windows? Unmute again.
5. Close one application: does its row disappear within a few seconds at most? Start a new one: does it appear?
6. Select another device under **Output**: does the mixer show that device's apps (often only System Sounds or "No app …")?
7. Drag the window narrower (two columns): does the mixer appear below Input? Drag the window shorter: does "+ N more apps" appear?
8. Keyboard: **Alt+X** jumps to the first slider, arrow keys adjust volume, Tab moves to "Mute" and to the next row.
9. Dark mode: are names and "Mute" clearly readable?

### How to test "Listen to microphone" (as of somika 0.1.8)

1. Connect headphones or a headset and select them under **Output** in somika. Select the C920 under **Input**.
2. Click **Listen to microphone** ("Mikrofon anhören"). Do you hear yourself in the headphones with a short delay? The button now reads "■ Stop listening" ("■ Anhören beenden"). Does the microphone icon appear in the taskbar?
3. Click again: sound stops, hint "Listening stopped." ("Anhören beendet.")
4. Start again, then **minimize** somika: sound stops? Restore: hint "Listening stopped (window minimized)."
5. Start again, then select another device under **Output**: listening stops ("Device changed").
6. **Confirmation prompt:** Select speakers (Teufel) under Output, turn volume **low**, click "Listen to microphone": does the prompt "… is not headphones … Listen anyway?" appear with "No" preselected? "No": nothing happens. Optional "Yes" at low volume, then stop immediately.
7. Does playback hold steady for 2 to 3 minutes without crackling or growing latency?
8. Are the headphones recognized as headphones under "Output" (no confirmation prompt)? If a prompt does appear, please report the Windows form factor (Sound › Device › Properties).

### How to check umlauts (as of somika 0.1.6)

```
.\somika-0.1.6-x64.exe konsole | Out-Host
```

Expected: "Ausgabe: umgeleitet (Pipe oder Datei)", "Codepage der Konsole: 850", "somika wandelt um in Codepage: 850", and the sample line with proper umlauts (`„“` may appear as `"` because they do not exist in codepage 850). Afterward run `.\somika-0.1.6-x64.exe verstaerkung | Out-Host` again.

### How to test microphone boost (as of somika 0.1.4)

1. In PowerShell in the exe folder: `.\somika-0.1.4-x64.exe verstaerkung | Out-Host`. Please send me the full output (it only contains device names and dB values).
2. Open Windows: More sound settings (`mmsys.cpl`) › Recording › Microphone › Properties › **Levels**. Is "Microphone Boost" present there? Range (e.g., 0 to +30 dB)?
3. Launch somika. Does the **Gain** ("Verstärkung") row show the same value as Windows? If there is no boost in Windows: slider disabled, "–".
4. Move the slider in somika by one step (mouse or Alt+V and arrow keys). Close and reopen the "Levels" window in Windows: same value? Does the level meter in somika get louder?
5. Conversely, change it in Windows and click "Apply": does somika follow (within 5 s at most)?
6. Return boost to its previous value.

### How to test the Input section (as of somika 0.1.2)

1. Download and launch somika 0.1.2 from the [Releases page](https://github.com/WPreier/somika/releases). **INPUT** ("EINGABE") now appears in the middle.
2. **Device:** The list shows active microphones, the default microphone is selected; role matches Settings › System › Sound › Input.
3. **Level:** Speak into the microphone. Do the segments move like the "Input volume" meter in Windows Settings? Clap loudly: yellow/red? Does the microphone icon appear in the taskbar and name somika?
4. **Minimize:** Minimize somika. Does the microphone icon (or somika within it) disappear after a few seconds? Restore: level meter runs again.
5. **Volume and Mute:** Move the slider and toggle Mute; does Windows Settings follow? Conversely, change in Windows: does somika follow immediately?
6. **Set as default:** Select another microphone, click "Set as default"; afterward switch back to the previous one.
7. **Unplug:** Unplug and replug a USB headset: list updates, no crash.
8. **Keyboard:** Try Alt+A, Alt+E, Alt+R, Alt+M.
9. Turn on **Dark mode**: is the level meter clearly readable? Optional High Contrast.
10. Optional: Settings › Privacy & security › Microphone › turn **off** "Let desktop apps access your microphone", restart somika: clear message instead of level meter? Turn back on afterward.

Please report yes/no for each point and anything you notice.

## M3 Camera: Preview and Controls (0.3.0, 8 PD)

Camera list with hot-plug, preview (Source Reader → RGB32 → GDI), aspect ratio and rotation, ProcAmp and CameraControl sliders with Auto, "More controls", reset to default via double-click, camera release when minimized, error messages (in use, no access → link to `ms-settings:privacy-webcam`).

Started on 2026-12-20 (instruction "M3 starten"). Breakdown:

| Task | Scope | Version | Status |
|---|---|---|---|
| M3-1 | **Camera** section: selection, hot-plug, live preview, status line, release on minimize, clear errors, "Open in Windows" | 0.2.1, 0.2.2 | **done**, passed on WOLFI-W1126 (W-38, W-38a) |
| M3-2 | Sliders for Brightness, Contrast, White Balance (ProcAmp) and Exposure, Focus (CameraControl) with "Auto"; default value via double-click | 0.2.3 | **done**, passed on WOLFI-W1126 (W-39) |
| M3-3 | "More controls" (collapsible), Powerline frequency as 50/60 Hz dropdown, Backlight compensation as checkbox, Exposure as shutter speed (already in 0.2.3) | 0.2.4 to 0.2.6 | **done**, passed on WOLFI-W1126 (W-40, W-40a) |
| M3-4 | Rotation (`MF_MT_VIDEO_ROTATION`), timeout for cameras delivering no frames; Pan/Tilt unlocked | 0.2.7, 0.2.8 | **done**, passed on WOLFI-W1126 (W-41, W-41a) |
| M3-5 | M3 security audit and **0.3.0** | 0.3.0 | **done** |

**Status 0.2.1 (2026-12-20):** **M3-1.** The right column now shows the **CAMERA** ("KAMERA") section (Alt+K jumps to the dropdown): device, **live preview** below, status line, and the buttons **Pause preview** ("Vorschau anhalten", Alt+C) and **Open in Windows** ("In Windows öffnen", Alt+Ö). The preview starts automatically whenever the window is visible (like the level meter, F-14; follow-up question F-15) and stops when minimized (R-04): the camera is then free for other apps and the camera LED turns off. somika selects the largest format up to 1280 × 720 with at least 15 fps, has Windows convert it to RGB32, and paints it using GDI, preserving the camera's aspect ratio at up to 55% of window height (`src/vorschau.rs`, `src/win/vorschau.rs`, `layout::kamera`; everything except the Windows layer is tested on Linux). The status line shows format and frame rate ("Preview 1280 × 720, 30 fps") or a clear error: camera in use by another app, disconnected, or blocked by Windows Privacy (in which case "Open in Windows" opens Privacy › Camera). Newly connected or disconnected cameras are detected without restarting (`WM_DEVICECHANGE`, re-queried after 500 ms). No frame is saved, nothing leaves the computer. **Next step:** test W-38 on WOLFI-W1126, then M3-2 (controls).

**Status 0.2.2 (2026-12-20):** Test W-38 on WOLFI-W1126 with 0.2.1: everything passed except one bug — **the image was upside down** (W-38a). Cause: Windows delivers RGB32 frames stored bottom-up; the C920 / Windows color converter omits row stride in the media type (`MF_MT_DEFAULT_STRIDE` missing), and somika assumed top-down. Now somika reads the top scanline pointer and actual stride directly from the frame buffer (`IMF2DBuffer2::Lock2DSize`, verifying everything lies within the reported buffer bounds, `vorschau::zeilen_ab` tested); only if the buffer does not support this does Microsoft's "Image Stride" rule apply: when unspecified, RGB is bottom-up. **Test W-38a:** launch somika 0.2.2; is the image right-side up (right hand on the right as in the mirror view of the Windows Camera app, top is top)? **Passed** on 2026-12-20 ("Test ok weiter").

**Status 0.2.3 (2026-12-20):** **M3-2, Camera controls.** Below the status line, one row each for **Brightness, Contrast, White balance, Exposure, and Focus**, showing only those reported by the camera (all five on the C920): name, slider, value with unit ("4000 K", exposure as shutter time "1/64 s"), and the **Auto** checkbox where the camera supports automatic mode. When "Auto" is checked, the slider is disabled and displays the camera's current value. **Double-clicking** a slider restores the camera's default value; range and default appear in the tooltip. Controls are applied via the preview thread, which already has the camera open (no second open handle); it executes changes between frames and re-reads values every second so changes made by other programs appear. When the preview is not running (paused, error), controls are disabled. Driver-reported values are validated (R-05): no control without a valid range, at most 10,000 steps, values clamped to the driver's range and step grid (`src/regler.rs`, 7 tests; `layout::kamera` with control rows, tested). The preview shrinks to make room for the controls. The camera retains values until unplugged; "Apply to all apps" follows in M4. **Next step:** test W-39, then M3-3.

### How to test the camera controls (as of somika 0.2.3, Test W-39)

1. Launch somika. Below the preview, are Brightness, Contrast, White balance, Exposure, and Focus shown with values (White balance in K, Exposure e.g., "1/32 s")?
2. Drag **Brightness**: does the image immediately become brighter or darker? Does the Windows Camera settings page (Settings › Bluetooth & devices › Cameras › C920) then show the same value?
3. **Double-click** the Brightness slider: does it jump to the default value (128 on the C920)?
4. **White balance:** uncheck "Auto", move slider to 2800 K: does the image turn bluish? Re-check "Auto": is the slider disabled and does the image return to normal?
5. **Exposure:** uncheck "Auto", drag slider all the way left and right: does the image become darker and brighter (longer exposure on the right, choppy in low light)? Afterward re-check "Auto".
6. **Focus:** uncheck "Auto", drag slider: does the image go out of focus and back into focus? Re-check "Auto".
7. "■ Pause preview": are the controls disabled? Start again: re-enabled with the same values?
8. Keyboard: Tab to a slider, use arrow keys and Page Up/Down: does the value change?

Feedback: "Test ok" or what differed.

**W-39 passed** on 2026-12-20 with 0.2.3 ("Test ok weiter").

**Status 0.2.4 (2026-12-20):** **M3-3, More controls.** Below the five primary controls sits the button **"▸ More controls (N)"** ("▸ Weitere Regler (N)"); it expands the remaining controls reported by the camera in this order: Saturation, Sharpness, Gamma, Hue, Gain, Backlight, Powerline frequency, Color enable, Zoom, Pan, Tilt, Roll, Iris (`regler::WEITERE`). Controls with range 0–1 (on the C920: **Backlight**) are rendered as an **"On" checkbox** instead of a slider (finding W-10). **Powerline frequency** is a **dropdown** "50 Hz (Europe)" / "60 Hz (Americas)" (UVC: 1 and 2; plus "Off" and "Auto" if reported by the camera); in Europe, 50 Hz avoids flicker under artificial lights. **Pan and Tilt** are disabled while Zoom is all the way out (finding W-12) and unlock as soon as you zoom in. When expanded, the preview stays at least 90 DIP tall; if not all controls fit, the button's tooltip states so ("make window taller"; scrolling follows in M5). Collapse with "▾ Fewer controls" ("▾ Weniger Regler"). Tested: `regler::alle`, `Art`, `auswahl`, `gesperrt` (4 new tests), `layout::kamera` with more controls (1 new test); 75 tests. Known issue: in Tab order, the "More controls" button currently comes after the expanded controls (Tab order will be reviewed in M5). **Next step:** test W-40, then M3-4 (rotation, timeout), M3 audit, and 0.3.0.

**Status 0.2.5 (2026-12-21):** 0.2.4 was **not published**: CI builds with the latest Rust (1.100), whose Clippy added a new lint (`map_or_identity`); one line in `src/win/fenster.rs` violated it, and the release workflow aborted before publishing (as intended: no green checks, no exe). Fixed in 0.2.5, otherwise identical to 0.2.4. Claude now checks locally with the same Rust version as CI. **Test W-40 with 0.2.5.**

**W-40 on 2026-12-21 with 0.2.5:** All controls work. **Bug:** When resizing the window height, controls and buttons in the Camera section overwrite each other and corrupt the rendering; the other sections are fine.

**Status 0.2.6 (2026-12-21):** **Camera section rendering fixed (W-40a).** Cause: In the Camera section, resizing height shifts everything (the preview grows or shrinks and every row below moves with it). When moving a control, Windows copied the old bitmap contents to the new location instead of repainting it; simultaneously, the preview painted up to 30 times per second and was allowed to paint over sibling controls before they were moved. As a result, artifacts of the video frame, sliders, and buttons smeared along. Fixed: (1) controls are moved with `SWP_NOCOPYBITS` so they repaint completely at their new position; (2) all controls have `WS_CLIPSIBLINGS`, so none paints into another; (3) after every layout pass, the Camera section is fully invalidated and repainted. Also improved layout itself: in very short windows with large fonts, buttons protruded into the footer; now "More controls" drops first, followed by the last primary controls. New test `layout::kamera_ueberlappt_nie` checks 7 widths × 143 heights × 3 states × 2 font sizes: no control overlaps another or the footer; 76 tests. **Test W-40a with 0.2.6.**

**W-40a passed** on 2026-12-21 with 0.2.6 ("Test ok weiter").

**Status 0.2.7 (2026-12-21):** **M3-4, Rotation and timeout.** (1) **Rotation:** If a camera reports a rotation in its video format (`MF_MT_VIDEO_ROTATION`, 90°, 180°, or 270°; common for built-in cameras in tablets and 2-in-1 devices), somika rotates each frame upright (`vorschau::drehen`, clockwise by the reported angle; Microsoft specifies the value as counter-clockwise image rotation). At 90° and 270° the preview becomes portrait; the status line states "rotated 90°". The C920 reports no rotation; whether the direction is right on a rotated camera is **not yet hardware-verified** due to lack of a device. (2) **Timeout:** Previously, the preview waited indefinitely for the next frame; if a driver stopped delivering frames, the camera stayed locked even after "Pause" or minimizing. Now a second lightweight watchdog thread (`wache_starten`, every 200 ms) monitors frames: if no frame arrives for 10 s at startup, or 5 s later, it shuts down the camera source; the status line says "The camera is not delivering frames. Unplug and replug the camera, then click 'Start preview'." When the preview is paused, minimized, or closed, the watchdog shuts down the source immediately even if the thread is blocked waiting for a frame (R-04). Tested: `vorschau::drehen` for all angles and four 90° turns, size validation, status text with rotation (2 new tests); 78 tests. **Test W-41 with 0.2.7**, followed by M3 security audit and 0.3.0.

### How to test rotation and timeout (as of somika 0.2.7, Test W-41)

1. Launch somika: does the C920 image appear upright as before, with **no** "rotated" notice in the status line?
2. "■ Pause preview" and Minimize: does the camera LED turn off within 1 s as before? Start again: does the image return?
3. Leave the preview running for 2 minutes, including in low light (hand in front of lens): does it keep running without "not delivering frames" appearing?
4. Unplug the camera: does it show "The camera was disconnected." as before?
5. If you have a tablet or 2-in-1 PC with a built-in camera (optional): is the image upright there, including in portrait orientation?

Feedback: "Test ok" or what differed.

**W-41 on 2026-12-21 with 0.2.7, tested with the OBSBOT Tiny 2:** "When I drag the Zoom slider all the way left, I can no longer use Pan and Roll. Just one millimeter to the right and it works again. Roll has no effect at all." Finding: (1) Locking Pan and Tilt when Zoom is at minimum (since 0.2.4) came from the C920, which only pans digitally (finding W-12). The Tiny 2 has a motorized gimbal and pans and tilts at any zoom level; somika cannot determine through the Windows API whether a camera has a motor. (2) The Tiny 2 reports "Roll" (`CameraControl_Roll`) with a range, yet it only has two motorized axes (Pan, Tilt) and does not rotate the image. somika cannot detect this either: the driver accepts the value.

**Status 0.2.8 (2026-12-21):** Pan and Tilt are **never locked anymore**. Their tooltip explains: "On cameras without a motor, this only takes effect when zoomed in." "Roll" stays visible because other cameras genuinely support it; its tooltip explains: "Some cameras report this control without actually rotating the image." `regler::gesperrt` is removed and replaced by `regler::hinweis` (its test replaces the old one); 78 tests. **Test W-41a with 0.2.8** (plus the W-41 steps with the C920 if not yet completed).

**W-41a passed** on 2026-12-21 with 0.2.8 ("Test ok weiter").

**M3 completed with 0.3.0 (2026-12-21):** all tasks M3-1 through M3-5 built and verified on WOLFI-W1126 with Logitech C920 and OBSBOT Tiny 2 (W-38 through W-41a, [docs/m3](m3/README.md)); security audit [sicherheit/en/audits/2026-12-21.md](../../sicherheit/en/audits/2026-12-21.md). Hardened: driver-reported frame dimensions capped at 16,384 per side (finding M3-B1, `vorschau::groesse_ok`, 1 new test, 79 tests). Feature scope otherwise identical to 0.2.8, still without code signing (F-09). Not testable due to lack of hardware: rotation direction (M-8). Still open: F-15 (preview automatic vs. click-to-start; built as automatic). **Next milestone:** M4 (Studio Effects are not available on WOLFI-W1126, F-11; administrator actions), on command "M4 starten".

### How to test Pan and Tilt without zoom (as of somika 0.2.8, Test W-41a)

1. Select OBSBOT Tiny 2, expand "▸ More controls", move Zoom all the way left (double-click).
2. Drag Pan and Tilt: does the camera head move?
3. Hover over Pan and over Roll: do the hints appear in the tooltips?
4. With the C920: can Pan and Tilt be moved with Zoom all the way left (without visible effect), and do they work once zoomed in?

Feedback: "Test ok" or what differed.

### How to test rendering during height resize (as of somika 0.2.6, Test W-40a)

1. Launch somika, preview running, expand "▸ More controls".
2. Drag the bottom edge of the window slowly and quickly **shorter and taller**, including down to minimum size and maximized: do preview, status line, controls, and buttons remain cleanly separated with no artifacts or overlaps?
3. Repeat with controls collapsed and in dark mode.
4. Drag a control afterward: does it still work?

Feedback: "Test ok" or what differed (screenshots preferred).

### How to test "More controls" (as of somika 0.2.5, Test W-40)

1. Is the button "▸ More controls (N)" shown below Focus? Click it: do Saturation, Sharpness, Gain, Backlight, Powerline frequency, Zoom, Pan, Tilt appear (on the C920; anything absent is not reported by the camera)? Does the preview become smaller?
2. **Backlight:** Is it an "On" checkbox? Toggle it: does the backlit image get brighter?
3. **Powerline frequency:** Dropdown with 50 Hz and 60 Hz? Switch to 60 Hz and look under a ceiling lamp: do flicker bands appear? Switch back to **50 Hz**.
4. **Zoom:** With Zoom all the way left, are Pan and Tilt disabled? Move Zoom slightly right: do they unlock, and does Pan shift the crop? Return Zoom all the way left (double-click).
5. Drag Saturation and Sharpness and reset via double-click: do they take effect?
6. Drag the window shorter: does the preview remain visible, do controls disappear at the bottom, and does the tooltip of "▾ Fewer controls" report how many are hidden?
7. "▾ Fewer controls": are only the five primary controls shown again?

Feedback: "Test ok" or what differed.

### How to test the camera preview (as of somika 0.2.1, Test W-38)

1. Launch somika. Does "CAMERA" ("KAMERA") appear on the right with "HD Pro Webcam C920" (or whatever Windows calls the camera) and the live image within at most 2 s? Does the camera LED turn on, and does the status line say e.g., "Vorschau 1280 × 720, 30 Bilder/s"?
2. Drag the window wider, narrower, and taller: does the image stay undistorted (black bars rather than stretched)? Does it stutter or flicker?
3. **Minimize:** Does the camera LED turn off within 1 s? Restore: does the image return?
4. "■ Pause preview" (Alt+C): LED off, text "Preview paused" in the image area, button changes to "▶ Start preview". Click again: image returns.
5. **In use:** Open the Windows Camera app (while somika is running), then pause and restart in somika. What appears in the status line? (Expected: "The camera is currently being used by another app." or an image if Windows shares the camera.)
6. **Unplug:** Unplug the C920 during preview: does it show "The camera was disconnected." and after about 1 s "No camera found."? Plug back in: does the preview start automatically?
7. **Privacy:** Settings › Privacy & security › Camera › turn off "Let desktop apps access your camera", pause and start in somika: does the block appear in the status line? Does "Open in Windows" now open this Privacy page? Turn back on afterward.
8. Dark mode: are the camera dropdown and buttons dark?

Feedback: "Test ok" or what differed (screenshots preferred).


## M4 Extended Camera Controls and Administrator Actions (0.4.0, 6 PD)

Windows Studio Effects (Background, Eye contact, Automatic framing), Video HDR, "Apply to all apps" and "Reset" (Frame Server), administrator actions via a dedicated UAC invocation (`--admin`): disable/enable device, toggle audio enhancements, rename device. Parameter validation in the elevated process (only known actions, only existing device IDs).

Started on 2026-12-21 (instruction "M4 starten"). Breakdown:

| Task | Scope | Version | Status |
|---|---|---|---|
| M4-1 | Camera: **"Apply to all apps"** ("Für alle Apps speichern") and **"↺"** (Frame Server defaults, like Settings › Cameras) | 0.3.1 to 0.3.4 | **done**, W-42c passed |
| M4-2 | Extended controls: **Video HDR**, Windows Studio Effects (Background, Eye contact, Automatic framing) only when reported by the camera (not present on WOLFI-W1126, F-11, R-11) | 0.3.6 | **done**, W-44 passed (Studio Effects without test device, F-11) |
| M4-3 | Administrator invocation `somika --admin <aktion> …` with UAC: fixed action list, validation in the elevated process (R-03) (**pulled forward into 0.3.4** for camera defaults); additional action: disable/enable audio device | 0.3.4, 0.3.7 | **done**, W-45 passed |
| M4-4 | Further administrator actions: audio enhancements on/off (0.3.8), rename device (0.3.10); UAC triggered only if Windows denies user-level access | 0.3.8 to 0.3.10 | **done**, W-46a and W-47 passed |
| M4-5 | M4 security audit and **0.4.0**; finding M4-B1 (DLL planting) fixed in 0.3.11; audit log (A-12) in 0.4.0 | 0.3.11, 0.4.0 | **done**, W-48 passed |

**Status 0.3.1 (2026-12-21):** **M4-1.** Below "Pause preview" and "Open in Windows" sits a second button row: **"Apply to all apps"** ("Für alle A&pps speichern", Alt+P) saves the current values of all camera controls to the Windows **Frame Server** as defaults for all apps, just like Windows Settings (Bluetooth & devices › Cameras) does for brightness and contrast. Controls set to "Auto" are saved as automatic; all others are saved with their value clamped to the driver's range (R-05). The values apply whenever an app opens the camera (Teams, Zoom, Windows Camera …). Previously, values set in somika only persisted while the camera stayed open. The **"↺"** button removes **all** stored defaults for this camera after confirmation (default "No"), including those set via Windows Settings; the camera then reverts to its own defaults. Both run in a short-lived background thread (the UI does not freeze); the result appears in the status line. Uses the same write path as the CLI command `somika kamera-standard` (passed in M0-4 on WOLFI-W1126, findings W-21 through W-23). Pan, Tilt, and Zoom are saved too (on the OBSBOT Tiny 2, every app starts with that head position). Tested: `regler::vorgaben` (1 new test), `layout::kamera` with second button row (tests updated, overlap test includes the new buttons); 80 tests. **Test W-42 with 0.3.1.**

### How to test "Apply to all apps" (as of somika 0.3.1, Test W-42)

1. Launch somika, C920 running. Do "Apply to all apps" and "↺" appear below the buttons? Is "Apply to all apps" only enabled once the controls have loaded?
2. Raise brightness significantly, leave White balance on Auto, click "Apply to all apps" (Alt+P): does the status line show "HD Pro Webcam C920: N values saved as default for all apps."?
3. Close somika, open the **Windows Camera app**: is the image equally bright? Settings › Bluetooth & devices › Cameras › C920: is Brightness at the saved value?
4. With the OBSBOT Tiny 2: pan head to the left, save, close somika, open the Camera app: does the camera look left?
5. In somika click "↺": does confirmation appear with "No" preselected? "Yes": does it report "saved defaults removed"? Reopen Camera app: back to camera's own values?
6. Dark mode: are the two new buttons dark? Tooltips present?

Feedback: "Test ok" or what differed.

**W-42 on 2026-12-21 with 0.3.1:** "Error: Frame Server not saved 0x8007000D. Everything else is ok." `0x8007000D` means "Invalid data" (`ERROR_INVALID_DATA`): the Frame Server rejected at least one of the values, and because somika saved all of them in a single batch, the whole call failed. In M0-4, only a single value had been saved.

**Status 0.3.2 (2026-12-21):** somika now saves **each value individually** (write entry, `SaveDefaults`); if the Frame Server rejects one, somika removes that entry again and continues with the next. The status line lists anything rejected along with its error code and "(Auto)" for automatic mode, e.g., "HD Pro Webcam C920: 12 values saved as default for all apps. Rejected: Zoom 0x8007000D." (`regler::speicher_text`, 1 new test; 81 tests). The next test will reveal which controls Windows refuses to store as defaults, after which we will decide whether somika should omit them altogether. **Test W-42a with 0.3.2.**

### How to test "Apply to all apps" again (as of somika 0.3.2, Test W-42a)

1. Same as W-42, steps 2 through 5, with both the C920 and the OBSBOT Tiny 2.
2. Please report the **entire text of the status line** after saving (hovering shows it as a tooltip if truncated), for each camera.

Feedback: "Test ok" and the two status lines.

**W-42a on 2026-12-21 with 0.3.2:** Status line "Frame Server: not saved (Access denied (0x80070005))": even the very first value was rejected. Difference from M0-4, where this path worked (W-21): back then the camera was closed, whereas now somika's preview held it open. Hypothesis: the Frame Server refuses default values while an app is using the camera.

**Status 0.3.3 (2026-12-21):** "Apply to all apps" and "↺" now **briefly pause the preview** (releasing the camera; status line "Preview briefly paused: saving for all apps …"), wait 1 s until it is released, save or clear the defaults, and restart the preview. The result then appears in the **hint bar** at the bottom of the window (while the status line shows the preview again). If another app is currently using the camera (Teams …), "Access denied" can still occur. **Test W-42b with 0.3.3.**

### How to test "Apply to all apps" with paused preview (as of somika 0.3.3, Test W-42b)

1. No other camera app open. somika, C920: raise brightness, click "Apply to all apps": does the preview briefly turn off and back on? What appears in the **hint bar** at the bottom?
2. Close somika, open Windows Camera app: is the image brighter? Click "↺" in somika, reopen Camera app: back to normal?
3. Repeat with the OBSBOT Tiny 2.
4. **Only if it reports "Access denied" again:** close somika, open a normal Command Prompt (not "Run as administrator") in the exe folder, run `somika-0.3.3-x64.exe kamera-standard` and then `somika-0.3.3-x64.exe kamera-standard 1 helligkeit 150`, and send the output (then revert with `… kamera-standard 1 helligkeit entfernen`). That is the path that worked in M0-4.

Feedback: "Test ok" and the hint bar text for each camera, or the output from step 4.

**W-42b on 2026-12-21 with 0.3.3:** Still "Access denied" even with the preview paused. Step 4: `kamera-standard` lists stored values for the C920 (Brightness = 200 from M0-4, White balance = 3000), `kamera-standard 1 helligkeit 150` in a **normal** Command Prompt: "Fehler: Zugriff verweigert (0x80070005)" ("Access denied"); in an **Administrator** Command Prompt it saved and removed cleanly ("Ja das funktioniert"). **Finding:** Windows only saves camera defaults (`SaveDefaults`) with administrator privileges; the M0-4 test (W-21) had apparently been run elevated, so the claim "without administrator privileges" in docs/01 and docs/m0 was wrong and has been corrected. Windows Settings can still do it, presumably because it goes through a system service (not verified).

**Status 0.3.4 (2026-12-21):** The **administrator invocation** from M4-3 is pulled forward. "Apply to all apps" and "↺" now display the Windows **UAC shield icon**. Clicking pauses the preview briefly and launches `somika.exe --admin kamera-vorgaben "<Kamera>" helligkeit=150 fokus=auto …` (or `kamera-vorgaben-entfernen "<Kamera>"`) with a **UAC prompt**; only this single action runs elevated, with no window, and returns its result as an exit code. The elevated process trusts nothing from the caller: it validates the action, the camera (must exist in the current enumeration), the controls (known controls only, each at most once, maximum 32), and the values (against the ranges it reads directly from the camera itself); see R-03. Result in the hint bar, e.g., "HD Pro Webcam C920: 12 values saved as default for all apps.", "… 11 of 12 values …; Windows rejected 1.", or "Cancelled: without administrator privileges, Windows does not save camera defaults.". The CLI command `kamera-standard` now also explains on "Access denied" that administrator privileges are required. Tested: `admin` (5 new tests: parsing and building, rejection, validation against camera, messages); 85 tests. **Test W-42c with 0.3.4.**

### How to test "Apply to all apps" with UAC (as of somika 0.3.4, Test W-42c)

1. Launch somika normally (not as administrator), C920. Do "Apply to all apps" and "↺" show the blue-and-yellow UAC shield?
2. Raise brightness, click "Apply to all apps": does the UAC prompt appear (program somika, unknown publisher while the exe is unsigned)? **Yes**: what appears in the hint bar at the bottom? Does the preview come back?
3. Try again, click **No** in the UAC prompt: does it show "Cancelled: …"?
4. Close somika, open Windows Camera app: is the image brighter? Settings › Cameras › C920: brightness as saved?
5. Click "↺": first somika's confirmation prompt, then UAC; afterward Camera app: back to normal?
6. Repeat with the OBSBOT Tiny 2 (pan head left, save, open Camera app).

Feedback: "Test ok" and the hint bar text for each camera.

**Finding W-43 (2026-12-21, second PC with OBSBOT Tiny 2 Lite):** When launched from a UNC network share, somika lists the camera, but the preview fails with "Element not found. (0x80070490)"; when launched locally, it works. Answers to follow-up questions: 0.3.3 over the network behaves the same; mapped network drive behaves the same; nothing appears under "Recent activity"; the Windows Camera app works. Conclusion: Windows does not grant camera access to executables launched from a network location; this cannot be worked around in somika (docs/02, 2.4).

**Status 0.3.5 (2026-12-21):** somika detects launch from a network location (UNC path, `\\?\UNC\…`, or a drive of type "network drive") and on `0x80070490` displays instead of "Element not found": "Started from network: no camera. Copy somika to this PC." (full message in tooltip). Tested: `vorschau::ort` (1 new test); 86 tests.

### How to test the network launch notice (as of somika 0.3.5, Test W-43a)

1. On the second PC, launch somika 0.3.5 from the UNC share: does "Started from network: no camera. Copy somika to this PC." appear below the preview? Does the tooltip show the full text?
2. Repeat via the mapped network drive (e.g., `Z:`).
3. Copy the exe to the local PC and launch from there: preview works as usual?

Feedback: "Test ok" or what differed.

**Result W-42c (2026-12-21):** passed ("Test ok weiter", together with W-44).

**Result W-43a (2026-12-21):** passed ("Test ok weiter").

**Status 0.3.6 (2026-12-21):** **M4-2.** Under "More controls", after the existing controls, up to four **extended controls** appear, each as a dropdown, and only if the camera reports them via `IMFExtendedCameraController`:

| Row | Control (`KSPROPERTY_CAMERACONTROL_EXTENDED_…`) | Options (`KSCAMERA_EXTENDEDPROP_…`) |
|---|---|---|
| Video HDR | `VIDEOHDR` (30) | Off, On, Auto |
| Automatic framing | `DIGITALWINDOW` (43) | Off, On (`AUTOFACEFRAMING`) |
| Background | `BACKGROUNDSEGMENTATION` (41) | Off, Standard blur (`BLUR`), Portrait blur (`BLUR` + `SHALLOWFOCUS`) |
| Eye contact | `EYEGAZECORRECTION` (40) | Off, On, Teleprompter / Enhanced (`ON` + `STARE`) |

Only capabilities reported in `GetCapabilities` are offered; bits unknown to somika (e.g., `MASK`, raw app data only) are ignored (R-05, R-11). Applying uses `SetFlags` and `CommitSettings` on the preview thread, followed by reading back and displaying the actual state. Like the other controls, these apply only while the camera is open; "Apply to all apps" skips them (Frame Server stores them differently). The CLI does not expose them. On WOLFI-W1126, no camera reports these controls (M0, W-19), so the rows remain hidden there. Studio Effects are **not tested on real hardware** (F-11, R-11). Tested: `regler::erweitert_info`, `optionen`, `auswahl` (1 new test); 87 tests. **Test W-44 with 0.3.6.**

### How to test extended controls (as of somika 0.3.6, Test W-44)

1. C920 and OBSBOT Tiny 2 (Lite): expand "More controls". Are the rows identical to before, without Video HDR, Automatic framing, Background, Eye contact (since the cameras do not report them)? Nothing overlapping, even when resizing height?
2. If a camera does show one of the four rows: switch the setting. Does the image change? Does the selection stick (or snap back if the camera rejected it)?
3. If you have access to a Copilot+ PC with Studio Effects (NPU): test the same there; otherwise this remains open (F-11).

Feedback: "Test ok" or what differed.

**Result W-44 (2026-12-21):** passed ("Test ok weiter").

**Status 0.3.7 (2026-12-21):** **M4-3, Disable and enable audio device.** Right-clicking (or Shift+F10) on the Output or Input **device dropdown** opens a context menu: "Disable '<Device>' …" for the selected device (with confirmation, default "No"), followed by "Enable '<Device>'" for each disabled device of that direction (or grayed-out "No disabled devices"). This matches "Allow" / "Don't allow" in Windows Settings (Sound › Device properties) and "Disable" in Control Panel › Sound (`IPolicyConfig::SetEndpointVisibility`). somika tries as a standard user first; **only if Windows denies access ("Access denied")** does it launch `somika --admin audio-deaktivieren|audio-aktivieren "<Device-ID>"` with a UAC prompt. The elevated process accepts only IDs matching Windows' format (`{0.0.…}.{…}`, hex digits, dot, hyphen, braces only, max 128 characters) and toggles only if the device exists and is in the matching state (active to disable, disabled to enable); R-03. The result appears in the hint bar and the device lists update automatically. New on the CLI: `somika audiogeraet <id> an|aus` (no UAC; reports that administrator privileges are needed on "Access denied"). Test W-45 will reveal whether Windows 11 requires administrator privileges for this (docs/01 assumed so, not yet tested). Tested: `admin::id_ok`, parsing and building the new actions, `audio_text` (1 new test), CLI; 88 tests. **Test W-45 with 0.3.7.**

### How to test disabling and enabling an audio device (as of somika 0.3.7, Test W-45)

1. Command Prompt **as a standard user**: `somika-0.3.7-x64.exe probe | more`, pick a device ID you are not currently using (e.g., a second output), then run `somika-0.3.7-x64.exe audiogeraet "<id>" aus`. Does it print "deaktiviert" ("disabled") or "braucht Administratorrechte" ("requires administrator privileges")? Afterward run `… audiogeraet "<id>" an`.
2. Launch somika normally, **right-click the Output device dropdown**: does the menu appear with "Disable '<Device>' …" and "No disabled devices"? Keyboard check: focus the device dropdown and press Shift+F10.
3. Disable a device: confirm "Yes"; does a UAC prompt appear or not? What appears in the hint bar? Does the device disappear from the list (and from Windows › Sound)?
4. Right-click again: is the device listed under "Enable …"? Enable it: is it back in the list?
5. Repeat in Input with a microphone.

Feedback: "Test ok", and whether a UAC prompt appeared.

**Result W-45 (2026-12-21):** passed ("Test ok weiter").

**Status 0.3.8 (2026-12-21):** **M4-4, Audio enhancements.** In the device dropdown context menu (right-click or Shift+F10), below "Disable …" appears **"Audio enhancements"** ("Audioverbesserungen") with a checkmark when enabled. Clicking toggles it, matching the "Audio enhancements" setting in Windows Settings (Sound › Device properties): somika writes `PKEY_AudioEndpoint_Disable_SysFx` (1 = off) via `IPolicyConfig::SetPropertyValue`. As with disabling, it tries as a standard user first and prompts for UAC (`somika --admin audio-verbesserungen-an|aus "<Device-ID>"`) only on "Access denied"; the elevated process only modifies active devices (R-03). The change takes effect as soon as an app reopens the device (ongoing playback keeps the old state), which is also noted in the hint bar. New on the CLI: `somika audioverbesserungen <id> an|aus`. Tested: parsing and building the new actions, texts, CLI (tests expanded); 88 tests. **Test W-46 with 0.3.8.**

### How to test audio enhancements (as of somika 0.3.8, Test W-46)

1. Right-click the Output device dropdown: does "Audio enhancements" match the state in Windows › Sound › <Device> › Audio enhancements?
2. Click it: does a UAC prompt appear? What appears in the hint bar? Does Windows (reopen the Settings page) show the new state? Did the checkmark flip on the next right-click?
3. Toggle back. Repeat in Input with the microphone.

Feedback: "Test ok", and whether a UAC prompt appeared.

**Finding W-46 (2026-12-21, WOLFI-W1126, "Digitale Ausgabe (2- AMD High Definition Audio Device)" and microphone):** Hint bar read "… Audio enhancements turned off. Takes effect when an app reopens the device.", **no UAC prompt**, yet Windows › Sound › Properties still showed "Device Default Effects". Cause: somika only wrote `Disable_SysFx` to the **endpoint property store** (`IPolicyConfig::SetPropertyValue` with `fx = FALSE`). Windows Settings and the audio engine read the **effects property store** (FxProperties, `fx = TRUE`); both stores are independent. Lead came from the open-source project peilinok/winaudio (Pull Request 191, same interface), to be verified on WOLFI-W1126.

**Status 0.3.9 (2026-12-21):** somika now writes the value **first to the effects store, then to the endpoint store**, and reads the menu checkmark from the effects store (absent entry = on, matching Windows). If Windows requires administrator privileges for the effects store, the UAC prompt now triggers (the `somika --admin audio-verbesserungen-an|aus` path has been in place since 0.3.8). 88 tests. **Test W-46a with 0.3.9.**

### How to test audio enhancements again (as of somika 0.3.9, Test W-46a)

1. Keep Windows › Sound › "Digitale Ausgabe" › Properties open. In somika, right-click the Output device dropdown: does the checkmark match "Device Default Effects" (checked) or "Off" (unchecked)?
2. Click "Audio enhancements": does a UAC prompt appear? What appears in the hint bar? After reopening Properties in Windows, does it show "Off"?
3. Turn back on: does Windows show "Device Default Effects"?
4. Repeat with the microphone.

Feedback: "Test ok", and whether a UAC prompt appeared.

**Result W-46a (2026-12-21):** passed ("Test ok weiter"); the effects property store was the right location.

**Status 0.3.10 (2026-12-21):** **M4-4, Rename.** The device dropdown context menu now includes **"Rename …"** ("Umbenennen …"). It opens a compact input dialog ("New name for 'Digitale Ausgabe':", text box with current name selected, OK and Cancel). Just like in Windows Settings, only the **first part** of the name (`PKEY_Device_DeviceDesc`) is changed; the parenthesized part ("2- AMD High Definition Audio Device") comes from the driver and stays intact. The name must be 1 to 64 characters long, with no quotation marks, control characters, or trailing `\` (it is also passed to `somika --admin audio-umbenennen "<Device-ID>" "<Name>"` if Windows requires administrator privileges); otherwise the dialog explains the rule and stays open. The dialog uses an in-memory template (`DialogBoxIndirectParamW`) computed in `src/eingabe.rs`, with no resource file. Tested: `eingabe::name_ok`, `eingabe::vorlage` (structure, 4-byte alignment, IDs; 2 new tests), new admin action; 90 tests. **Test W-47 with 0.3.10.**

### How to test renaming (as of somika 0.3.10, Test W-47)

1. Right-click the Output device dropdown › "Rename …": does the input dialog open with the current name selected? Does everything fit cleanly at 100% and at your usual scaling?
2. Try a name containing quotes (e.g., `Büro "links"`): does the dialog say "1 to 64 characters, no quotation marks:" and stay open?
3. Enter `Büro`, click OK: does a UAC prompt appear? What appears in the hint bar? Is the device now named "Büro (2- AMD …)" in both somika and Windows › Sound?
4. Rename back to the original name. Cancel makes no changes.
5. Repeat in Input with the microphone.

Feedback: "Test ok", and whether a UAC prompt appeared.

**Result W-47 (2026-12-21):** passed ("Test ok weiter").

**Status 0.3.11 (2026-12-21):** **M4-5, Finding M4-B1 from the security audit.** At startup, `somika.exe` loaded Media Foundation (`mf.dll`, `mfplat.dll`, `mfreadwrite.dll`), `propsys.dll`, `dwmapi.dll`, `uxtheme.dll`, and `bcryptprimitives.dll` via its import table. These DLLs are not on Windows' fixed system list (KnownDLLs); Windows therefore searches for them **in the executable's directory first**, before somika can restrict DLL search to System32. Anyone placing a DLL of the same name next to `somika.exe` (Downloads folder, USB stick) would execute code inside somika, including in the elevated `somika --admin` process (R-02, R-03). The linker flag `/DEPENDENTLOADFLAG:0x800` cited in R-02 had never been set. Fixed: these DLLs are now **delay-loaded** (`/DELAYLOAD`, `build.rs`), meaning they are loaded only after `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)`, which is now the **very first step** in `main`; plus `/DEPENDENTLOADFLAG:0x800`. New check script `ci/importe.py` (Python standard library only) inspects the import table of every exe in CI and Release and aborts if anything outside KnownDLLs would load at startup, if any of the listed DLLs is not delay-loaded, or if `DependentLoadFlags` is missing; run against the 0.3.10 exe, it flags the vulnerability. **Test W-48 with 0.3.11.**

### How to test protection against planted DLLs (as of somika 0.3.11, Test W-48)

1. Place somika 0.3.11 in its own folder, e.g., `C:\somika-test`. Launch it: does everything work as before (Output, Input, Camera with preview, right-click menu)? This confirms delay-loading works.
2. Place a harmless Windows DLL next to it under a spoofed name (PowerShell): `Copy-Item C:\Windows\System32\version.dll C:\somika-test\dwmapi.dll`
3. Launch somika 0.3.11 from `C:\somika-test`: does it start normally? (It must load the genuine `dwmapi.dll` from System32.)
4. For comparison, put somika 0.3.10 in the same folder and launch it: Windows will likely report "The procedure entry point … could not be located" or somika will fail to start. That was the vulnerability.
5. Delete `C:\somika-test\dwmapi.dll` afterward.

Feedback: "Test ok", and what 0.3.10 did in step 4.

**Result W-48 (2026-12-21):** passed ("Test ok weiter").

**M4 completed with 0.4.0 (2026-12-21):** all tasks M4-1 through M4-5 built and verified on WOLFI-W1126 (C920, OBSBOT Tiny 2) and a second PC (W-42c through W-48, [docs/m4](m4/README.md)); security audit [sicherheit/en/audits/2026-12-21-m4.md](../../sicherheit/en/audits/2026-12-21-m4.md). New in 0.4.0: **Audit log** (cra/03 A-12): every action that modifies Windows for all users (saving or clearing camera defaults, disabling or enabling an audio device, audio enhancements, renaming) appends one line to `somika-protokoll.txt` alongside `somika.ini`: timestamp (UTC), path (user or UAC), action, device, values or name, result — including declined UAC prompts and errors. Written only by the main window, never by the elevated process; max 256 KiB, rotating to `somika-protokoll.alt.txt`; disable via `[protokoll]` `an=0` in `somika.ini` (`src/protokoll.rs`, 4 tests; 94 tests). No separate test required; if curious, inspect `somika-protokoll.txt` after renaming a device.

## M5 Polish (0.5.0, 5 PD)

Accessibility (verify UI Automation with Accessibility Insights, Narrator), High Contrast, keyboard navigation, English UI, scaling at 100/150/200/300%, performance (startup, CPU, memory), ARM64 build, Authenticode signing, user manual.

Started on 2026-12-21 with a manufacturer request: "Please think of a good way to display the camera in a 2nd window and larger", proposal accepted ("Ja bitte mach das so").

| Task | Scope | Version | Status |
|---|---|---|---|
| M5-1 | **Large camera window**: separate window with taskbar entry, fullscreen, mirror, rule-of-thirds grid, always on top; up to 1920 × 1080 while open and large | 0.4.2 | **done**, W-49 passed |
| M5-2 | Scrolling for very small windows (Audit M-7), scaling at 100/150/200/300% | 0.4.3 | **done**, W-50 passed |
| M5-3 | Accessibility, High Contrast, keyboard, Narrator | 0.4.4 | **done**, W-51 passed |
| M5-4 | English UI | 0.4.5 | built, Test W-52 pending |
| M5-5 | Measure performance (startup, CPU, memory; including large window at 4K), ARM64 | – | open |
| M5-6 | User manual (A-13), signing (F-09), M5 security audit, and **0.5.0** | 0.5.0 | open |

**Status 0.4.2 (2026-12-21):** **M5-1, Large camera window.** Next to "↺" sits the button **"⤢ Large"** ("⤢ Groß"); **F11** in the main window and **double-clicking the preview** do the same. It opens a separate window "somika – <Camera>" with its own taskbar entry: image only, letterboxed, black bars, freely resizable and movable, including onto a second monitor. Inside the window: **F11** or **double-click** toggles fullscreen on that monitor; **Esc** exits fullscreen first, then closes the window; **right-click**: Mirror (display only, like self-view in Teams; off by default), Always on top, Rule-of-thirds grid, Fullscreen, Close. Position, size, monitor, and the three toggles are saved in `somika.ini` (`[kamerafenster]` section); fullscreen is not. Architecture: the camera is **opened only once**; the large window paints the same latest frame as the small preview (shared `bild_malen` routine, GDI). The preview runs as long as **either** window is visible and not minimized (R-04, F-14, F-15): thus the main window may be minimized. While the large window is open and larger than 1280 × 720 pixels, somika picks the best format up to **1920 × 1080** at ≥ 15 fps, otherwise up to 1280 × 720 as before; the switch decision runs only after resizing finishes. Switching restarts the preview (roughly half a second without image). New module `src/win/fenster/grossbild.rs`. Tested: format selection with 1080p (`vorschau::typ_waehlen`, `gross_noetig`), rule-of-thirds grid, `[kamerafenster]` in `somika.ini`, layout with the new button (overlap test); 96 tests. **Test W-49 with 0.4.2.**

### How to test the large camera window (as of somika 0.4.2, Test W-49)

1. Launch somika, C920 running. Click "⤢ Large" ("⤢ Groß"): does a second window open with the image, its own taskbar entry, and the camera name in the title? Is the video smooth? What appears in the status line under the small preview (format, e.g., 1920 × 1080)?
2. Resize the large window smaller and larger, and drag it to the second monitor: does the image stay undistorted? After releasing the mouse at a small size (under 1280 × 720), does it briefly go black and return (switching to 720p)?
3. F11 or double-click inside the image: fullscreen on that monitor? Esc: exits fullscreen. Esc again: closes the window.
4. Right-click: Mirror (raise hand: right is on the right), Rule-of-thirds grid, Always on top. Does everything work? Are the checkmarks retained on next open?
5. Minimize the main window: does the large image keep running? Minimize both: does the camera LED turn off? Restore: does the image return?
6. In the main window, switch cameras (OBSBOT Tiny 2) and move a control: does the large image follow? "Pause preview": does it show "Preview paused"?
7. F11 in the main window and double-clicking the small preview: do both open or bring the large window to the front?
8. Close and relaunch somika, click "⤢ Large": does the window reappear at the same position and size?
9. Optional: Task Manager › CPU usage of somika in fullscreen at 1080p (just the number).

Feedback: "Test ok", and the CPU figure from step 9.

**Result W-49:** passed on 2026-12-21 ("Test ok weiter").

**Status 0.4.3 (2026-12-21):** **M5-2, Scrolling (Audit M-7).** Previously, in short windows somika clipped whatever did not fit: in single-column mode (under 640 DIP wide) the volume mixer was omitted completely, the camera received only whatever space remained above the footer, and extra controls vanished. Now somika calculates the required height at the current width so everything fits completely (`layout::bedarf`: both audio sections, mixer with all apps, camera with all visible controls and a preview of at least 90 DIP, footer). If the window is shorter, somika lays everything out at that required height and displays a **scrollbar** on the right; the **mouse wheel** scrolls three lines per notch (over a slider or dropdown, the wheel still adjusts that control as before), and **Tab** / arrow keys automatically scroll the focused control into view. In single-column mode, the mixer now sits below Input. Whether the scrollbar is needed is decided using the width *with* scrollbar so it never oscillates at the threshold. When the window is large enough, nothing changes. Tested: across 9 widths from 480 to 1600 DIP, two line heights (100% and large text), and three cases (no apps, 3 apps, 12 apps with 13 extra controls), everything fits in the computed height with zero overlaps and nothing touching the footer (`bedarf_passt_alles`); scrolling to focused control (`bildlauf_zum_feld`); 98 tests. **Test W-50 with 0.4.3.**

### How to test scrolling (as of somika 0.4.3, Test W-50)

1. Launch somika, play audio in a couple of apps (browser with video, music). Drag the window large: does everything look like 0.4.2, with no scrollbar?
2. Drag the window short (about 500 px tall, keep wide): does a scrollbar appear on the right? Using mouse wheel (on empty background), dragging the thumb, and clicking the track downward: do the mixer, all camera controls, and buttons come fully into view? Does the footer with "Reset" and "About somika" stay at the bottom of the content?
3. Drag the window very narrow (single column): is the volume mixer now below Input, with Camera and preview below that? Scroll all the way down: is everything reachable?
4. Expand "More controls": does the scroll range grow and are all controls reachable? Collapse: shorter again?
5. Press **Tab** through all controls: does the window scroll along so the focused control is always visible?
6. While scrolling: does the camera image stay clean (no stripes or artifacts in the wrong place)? Does the level meter keep updating?
7. Windows Settings › Display › Scale sequentially to **100%, 150%, 200%** (and 300% if supported by the monitor), resizing somika large and small each time: do all labels fit cleanly without clipping or overlapping? Drag the window to the other monitor (different scaling): does it adapt?
8. Make the window large again: does the scrollbar disappear and everything return to normal?

Feedback: "Test ok", or what looks wrong at which scaling and window size (screenshots help).

**Result W-50:** passed on 2026-12-21 ("Test ok weiter"). This closes audit measure M-7.

**Status 0.4.4 (2026-12-21):** **M5-3, Accessibility.** somika uses native Windows controls; keyboard navigation (Tab, Alt access keys), High Contrast, and screen readers have therefore worked in principle since M1. However, Windows derives the name a screen reader speaks from the label *preceding* the control, which fell short in several places: in the mixer every checkbox was just named "Mute", camera checkboxes and dropdowns (e.g., Powerline frequency) had no name at all, and Output and Input could not be distinguished ("Device", "Volume", "Mute" duplicated). New (module `src/win/zugang.rs`): somika sets accessible names explicitly via Windows *Dynamic Annotation* (`IAccPropServices` from `oleacc`, loaded via COM using full path, no new dependency): "Output: Device", "Output: Volume", "Output: Mute", "Input: …", "Input: Level", in the mixer "Volume ‹App›" and "Mute ‹App›", in Camera "‹Control›", "‹Control› on", "‹Control› auto", plus "Camera image (double-click: large)". The **hint bar** is a *Live Region*: whenever its text changes, the screen reader announces it without moving focus (e.g., "Saved" or an error message). In **High Contrast**, an empty preview uses Windows system colors instead of gray on black. Not automatically testable (requires Windows and a screen reader); 98 tests remain green. **Test W-51 with 0.4.4.**

### How to test accessibility (as of somika 0.4.4, Test W-51)

Narrator on/off: **Win + Ctrl + Enter**. High Contrast on/off: **Left Alt + Left Shift + Print Screen**.

1. Launch somika and turn on Narrator. Press **Tab** through Output: does it announce "Ausgabe: Gerät" ("Output: Device"), "Ausgabe: Lautstärke" with value, "Ausgabe: Stumm, Kontrollkästchen"? Same in Input ("Eingabe: …")?
2. In the volume mixer (Alt+X jumps there): does it announce "Lautstärke ‹App›" for each slider and "Stumm ‹App›" for each checkbox?
3. Camera, expand "More controls": do all sliders, Auto checkboxes ("Helligkeit automatisch"), toggles, and dropdowns (Powerline frequency) have spoken names?
4. Trigger something that updates the hint bar (e.g., "Set as default" or "Apply to all apps" on Camera and then cancel): does Narrator announce the message automatically without moving focus there?
5. Keyboard only: do all access keys (Alt + underlined letter) reach their controls? Does F11 open the large window, Shift+F10 open its context menu, and Esc close it?
6. Turn on High Contrast (also with preview paused): is everything legible, borders and focus clear, and the empty preview using High Contrast colors? Turn off again: everything back to normal?
7. Optional: Settings › Accessibility › Text size to 150% and restart somika: does everything fit (including in small windows thanks to scrolling)?

Feedback: "Test ok", or whichever control is announced incorrectly or not at all.

**Result W-51:** passed on 2026-12-22 ("Test ok weiter").

**Status 0.4.5 (2026-12-23):** **M5-4, English UI.** New module `src/sprache.rs`: every visible string lives right where it is used in both languages (`t("Stumm", "Mute")`, with placeholders `f("Lautstärke: {}", "Volume: {}", …)`). This keeps each translation right beside the German text so no separate table can drift out of sync. **Language selection:** determined once at startup from `[sprache] wahl=` in `somika.ini` (`de`, `en`, or `auto`); when `auto` or omitted, follows the Windows display language: German if it is German (Germany, Austria, Switzerland …), otherwise English. **Translated:** all labels, buttons, tooltips, hint and status bar messages, confirmation prompts, menus, the large camera window, "About somika", screen reader names, camera controls (display names; CLI keeps German names), and "During calls" (matching English Windows Control Panel); English uses decimal point instead of comma. **Remaining German:** probe report (`probe`), CLI, audit log (`somika-protokoll.txt`), and documentation. **Access keys (Alt+…) in English:** Output O, Device D, Set as default S, Volume V, Mute M, Balance B, Mono audio U, Switch in Windows W, Open in Windows I, Test tone T; Input N, Set as default F, Volume L, Mute E, Gain G, During calls A, Listen to microphone H, Open in Windows P; Volume mixer X; Camera C, Preview R, Apply to all apps Y; About somika K; without access key: Camera's "Open in Windows" and "Reset …" (verified unique). Tested: language selection (`sprache::wahl`, including Austria 0x0C07 and Switzerland 0x0807), placeholder substitution (`werte_einsetzen`); 100 tests. **Test W-52 with 0.4.5.**

### How to test the English UI (as of somika 0.4.5, Test W-52)

1. Launch somika 0.4.5 (German Windows): everything still German as before? Close somika.
2. "About somika" shows where `somika.ini` is stored. Open that file in Notepad and append two lines at the end: `[sprache]` and below it `wahl=en`. Save and launch somika.
3. Is everything in English: sections OUTPUT, INPUT, CAMERA, VOLUME MIXER, buttons, tooltips (hover over controls), hint bar ("Changes take effect in Windows immediately."), camera controls (Brightness, White balance …), "During calls" list, device dropdown context menu, "About somika" (F1), large camera window including its right-click menu?
4. Do the English strings fit everywhere (nothing clipped), including in a narrow window and at 150% scaling?
5. Access keys: Alt+O, Alt+V, Alt+N, Alt+X, Alt+C, Alt+R: does each jump to the right control or trigger the button?
6. Optional: Narrator (Win + Ctrl + Enter): does it announce "Output: Volume", "Volume ‹App›", etc.?
7. Set `wahl=de` in `somika.ini` (or delete the two lines) and restart: back to German?

Feedback: "Test ok", or any text that is wrong, awkward, or clipped (screenshots help).

**Status 0.4.6 (2026-12-23):** **M5-4 expanded: 34 languages, footer language selector & complete bilingual documentation (DE/EN).** Building on `0.4.5`, the 34 major living Latin-script languages with > 1 million native speakers are embedded directly in `somika.exe` (`src/sprache.rs`, `src/sprache/katalog.rs`; 266 UI strings, zero new dependencies): `en, de, es, pt, fr, it, nl, pl, ro, cs, sk, hu, sv, da, nb, fi, hr, sl, bs, sq, lt, lv, et, ca, gl, tr, az, uz, vi, id, ms, fil, sw, af`. Automatic detection reads `GetUserDefaultUILanguage()` for all 34 languages with **English as fallback**. New in the footer: a compact **language button** (`DE ▾`, `EN ▾`, …) next to “Reset …” and “About somika” opening a popup menu with “Auto (Windows: …)” and all 34 languages in their native names; picking a language saves `[sprache] wahl=` to `somika.ini` and immediately reopens the window in the selected language. In addition, **all 44 Markdown documents** are mirrored completely into English (`README.en.md`, `CHANGELOG.en.md`, `SECURITY.en.md`, `CONTRIBUTING.en.md`, `docs/en/`, `cra/en/`, `sicherheit/en/audits/`). **Test W-53 with 0.4.6.**

### How to test the 34 languages and language selector (as of somika 0.4.6, Test W-53)

1. Launch somika 0.4.6: does the footer show the language button (`DE ▾` on German Windows, `EN ▾` on English Windows) to the left of “Reset …”?
2. Click the button: does the popup menu list “Auto (Windows: …)” (checked) and all 34 languages alphabetically in their native names?
3. Select e.g. **English (en)**, **Español (es)**, **Français (fr)**, or **Türkçe (tr)**: does the window immediately reopen in place in the new language? Do all labels fit cleanly?
4. Close and relaunch somika: is the chosen language persisted (`somika.ini` → `[sprache] wahl=...`)?
5. Switch back to **Auto (Windows: …)**: does it immediately switch back to the Windows display language?

## M6 Release Candidate and Sign-Off (1.0.0, 5 PD)

Security audit per [cra/en/03-grundlegende-anforderungen.md](../../cra/en/03-grundlegende-anforderungen.md) including self-attack (malicious device names, malformed driver values, `--admin` with tampered arguments, DLL search path), update risk assessment, complete technical documentation (Annex VII, voluntary), confirm "non-commercial activity" classification (otherwise Declaration of Conformity and CE marking), support period (5 years) begins, release with SBOM and checksums, everything sealed.

## Risks

| Risk | Mitigation |
|---|---|
| `IPolicyConfig` changes in a Windows update | Check at startup; otherwise disable feature + link to Windows; test in CI matrix with current Windows images |
| Camera drivers report invalid ranges or hang | 2 s timeout per call in preview thread, clamp values to valid range |
| Antivirus flags unsigned portable exe | Authenticode signature, submission to Microsoft Defender |
| Windows Studio Effects only testable on NPU devices | **WOLFI-W1126 has no Studio Effects** (confirmed 2026-12-17), **no other device is available** (F-11, 2026-12-17). Therefore: build Studio Effects code strictly against Microsoft documentation, hide the section when the camera does not report it (tested this way on WOLFI-W1126), and mark it in the release notes as "not tested on real hardware" |
