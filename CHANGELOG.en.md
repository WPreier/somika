> [Deutsch](CHANGELOG.md) | **English**

# Changelog

Every change receives a new version number (see [docs/en/05-versionierung.md](docs/en/05-versionierung.md)) and an entry here recording Who, What, and When.

## [0.4.6] (23.12.2026)

Who: Antigravity (Gemini) on behalf of Wolfgang Preier. Request 2026-12-23: clean up and back up, English as fallback language, all documentation in English and German, translate and embed the app in the 34 major living Latin-script languages (> 1M native speakers) with Windows auto-detection, in-app selector, and English fallback. What: Program, Docs, CRA, Git.

* **34 built-in UI languages:** `en, de, es, pt, fr, it, nl, pl, ro, cs, sk, hu, sv, da, nb, fi, hr, sl, bs, sq, lt, lv, et, ca, gl, tr, az, uz, vi, id, ms, fil, sw, af` in `src/sprache.rs` and new translation catalog `src/sprache/katalog.rs` (266 UI strings, zero new dependencies, automatic **English fallback** for unsupported or non-Latin languages; locale-appropriate decimal separator).
* **Auto-detection & footer language selector:** Detects all 34 languages via Windows `LANGID` (`GetUserDefaultUILanguage`, including Croatian/Bosnian sublanguage distinction and Latin/Cyrillic checks for Azerbaijani/Uzbek). New compact footer button (`DE ▾`, `EN ▾`, …) with popup menu “Auto (Windows: …)” and all 34 languages in their native names; persists `[sprache] wahl=` in `somika.ini` and immediately reopens the window in the chosen language (`layout::Fuss`, `win::fenster::sprache_menue`).
* **Complete bilingual documentation (German & English):** All 44 Markdown documents mirrored completely into English (`README.en.md`, `CHANGELOG.en.md`, `SECURITY.en.md`, `CONTRIBUTING.en.md`, `docs/en/` including `m0`–`m5`, `cra/en/`, `sicherheit/en/audits/`) with mutual language switcher banners at the top of every file.
* **Cleanup & tests:** Removed stale local git lock, added local Google Drive backup bundles (`somika-*.bundle*`, `somika-*-siegel.json`) to `.gitignore`; added unit tests covering all 34 languages, Windows `LANGID` detection, catalog sort order, and `{}` placeholder consistency.

## [0.4.5] (23.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 22.12.2026: "Test ok, continue" (W-51 passed with 0.4.4), next step M5-4. What: Program, documentation.

* **English interface** (M5-4): follows the Windows display language (German if Windows is set to German, otherwise English) or fixed via `[sprache] wahl=de|en` in `somika.ini`; new module `src/sprache.rs`.
* Translated: windows, tooltips, messages, confirmations, menus, large camera window, "About somika", screen reader names; dedicated English access keys. Diagnostic report, command line, log, and documentation remain in German.
* README updated with a short "In English" section; W-51 recorded as passed; 100 tests.

## [0.4.4] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "Test ok, continue" (W-50 passed with 0.4.3), next step M5-3. What: Program, documentation.

* **Accessibility** (M5-3): unambiguous names for screen readers ("Output: Volume", "Mute ‹App›", camera toggles and selectors), new module `src/win/zugang.rs` (Windows Dynamic Annotation).
* The status/hint line is read aloud when its text changes (live region).
* High Contrast: empty preview uses Windows system colors.
* W-50 recorded as passed, audit action item M-7 completed.

## [0.4.3] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "Test ok, continue" (W-49 passed with 0.4.2), next step M5-2. What: Program, documentation.

* **Scrolling** (M5-2, Audit M-7): if the window is shorter than the content requires, a scrollbar appears on the right; mouse wheel, scrollbar, and Tab (scrolls to the focused control) reach every field.
* In single-column layout (narrow window), the volume mixer now appears below Input instead of being omitted.
* W-49 (large camera window) recorded as passed; 98 tests.

## [0.4.2] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "Please think of a good way to display the camera in a second, larger window", proposal accepted ("Yes, please do it like that"). What: Program, documentation, CRA.

* **Large camera window** (M5-1): button "⤢ Large", F11, or double-click on the preview; separate window with taskbar entry, fullscreen (F11, double-click, Esc), right-click menu: Mirror, Always on top, Rule-of-thirds grid; position and toggles stored in `somika.ini` (`[kamerafenster]`).
* The camera is opened only once; the preview runs as long as either window is visible; up to 1920 × 1080 with the large window open.
* New module `src/win/fenster/grossbild.rs`; 96 tests.

## [0.4.1] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "The advisory is now online and private vulnerability reporting is enabled". What: Documentation, CRA (program unchanged).

* Security Advisory [GHSA-gxph-9qw3-hvg2](https://github.com/WPreier/somika/security/advisories/GHSA-gxph-9qw3-hvg2) for M4-B1 recorded in [SECURITY.en.md](SECURITY.en.md) (`SECURITY.md`), [README.en.md](README.en.md), R-02, and the M4 audit.
* Private Vulnerability Reporting is enabled (verified via the GitHub API); M4 audit: B-04 and B-06 fulfilled, M-3 and M-9 completed.

## [0.4.0] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "Test ok, continue" (W-48 passed with 0.3.11). What: Program, documentation, CRA.

* **M4 completed:** Camera default values for all apps, Video HDR and Studio Effects, disabling/enabling audio devices, audio enhancements, renaming, each with UAC only when needed; verified on WOLFI-W1126 (W-42c through W-48).
* **Security audit M4** ([sicherheit/en/audits/2026-12-21-m4.md](sicherheit/en/audits/2026-12-21-m4.md)): one serious vulnerability found and fixed in 0.3.11 (**M4-B1**, DLL planting next to the exe, affecting all versions up to 0.3.10, with administrator privileges from 0.3.4). **Anyone using 0.3.4 through 0.3.10 should upgrade to 0.4.0.**
* **Log** of actions that change Windows for all users: `somika-protokoll.txt` next to `somika.ini`, can be disabled (`[protokoll] an=0`); new module `src/protokoll.rs` (4 tests); 94 tests.

## [0.3.11] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "Test ok, continue" (W-47 passed), continue with M4-5 (security audit). What: Program, build, CI, documentation, CRA.

* **Security (Finding M4-B1):** DLLs that are not Windows KnownDLLs (Media Foundation, `propsys`, `dwmapi`, `uxtheme`, `bcryptprimitives`) are now loaded only on demand and only from System32 (`/DELAYLOAD`, `/DEPENDENTLOADFLAG:0x800`); previously, an identically named DLL placed next to `somika.exe` could be loaded, including in the elevated process.
* Restricting DLL search to System32 is now the very first step in `main`, on every code path.
* New verification script `ci/importe.py` in CI and Release.
* M4-4 renaming passed (W-47).

## [0.3.10] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "Test ok, continue" (W-46a passed), continue with M4-4. What: Program, documentation, CRA.

* **Rename audio device** in the device dropdown context menu: input dialog that changes the first part of the name just like Windows; UAC (`somika --admin audio-umbenennen`) only after "Access denied".
* New module `src/eingabe.rs` (input dialog template, name validation; 2 tests); 90 tests.
* M4-4 audio enhancements passed (W-46a).

## [0.3.9] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: screenshots showing "Audio enhancements turned off" in somika while Windows still showed "Device Default Effects"; no UAC prompt, same for microphone (W-46). What: Program, documentation.

* **Audio enhancements** are now written first to the effects property store (FxProperties) that Windows Settings reads, and then to the endpoint property store; the menu checkmark is read from the effects store.
* Device renaming follows in 0.3.10.

## [0.3.8] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "Test ok, continue" (W-45 passed), continue with M4-4. What: Program, documentation, CRA.

* **Audio enhancements on/off** (M4-4) in the device dropdown context menu (right-click), with checkmark; tried as regular user first, UAC (`somika --admin audio-verbesserungen-an|aus`) only after "Access denied". Takes effect the next time an app opens the device.
* New command `somika audioverbesserungen <id> an|aus`.
* M4-3 (W-45) passed. Device renaming follows in 0.3.9.

## [0.3.7] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "Test ok, continue" (W-42c and W-44 passed), continue with M4-3. What: Program, documentation, CRA.

* **Disable and enable audio device** (M4-3): right-click (or Shift+F10) on the Output or Input device selector; equivalent to "Allow" / "Don't allow" in Windows. Tried as regular user first, with UAC prompt (`somika --admin audio-deaktivieren|audio-aktivieren`) only after "Access denied"; the elevated process validates the ID format, device, and state (R-03).
* New command `somika audiogeraet <id> an|aus`.
* M4-1 (W-42c) and M4-2 (W-44) passed.
* `admin::id_ok`, `audio_text` (1 test), `audio::deaktivierte_geraete`, `policy_config::sichtbar_setzen`; 88 tests.

## [0.3.6] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "Test ok, continue" (W-43a passed), continue with M4-2. What: Program, documentation, CRA.

* **M4-2: Extended controls** under "More controls": Video HDR (Off, On, Auto) and the Windows Studio Effects Automatic framing, Background effects (Standard blur, Portrait blur), and Eye contact (Standard, Teleprompter). Shown only if the camera reports them, and only for options it supports. Studio Effects have not been tested on real hardware (F-11, R-11).
* Extended controls are not saved as defaults for all apps and are not exposed on the command line.
* `regler::ERWEITERT`, `erweitert_info`, `optionen`, `zeilen` (1 test); `steuerung::Gruppe::Erweitert`; 87 tests.
* Target versions for M4-3 (audio device) and M4-4 shifted to 0.3.7 and 0.3.8.

## [0.3.5] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: screenshot "Preview not possible: Element not found. (0x80070490)" when launched from a UNC share, answers to four follow-up questions (W-43). What: Program, documentation.

* Finding W-43: when launched from a network share or mapped network drive, Windows does not open a camera for somika. somika must reside on local storage (hard drive or USB stick); `docs/02` section 2.4 updated.
* On this error, the hint line now shows "Started from network: no camera. Copy somika to this PC." (full text in tooltip).
* `vorschau::ort` (1 test), `system::vom_netz`; `windows` feature `Win32_Storage_FileSystem` for `GetDriveTypeW` (same crate); 86 tests.

## [0.3.4] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: output of `kamera-standard` as regular user ("Access denied") and as administrator ("Yes, that works"), W-42b. What: Program, documentation, CRA.

* **Administrator invocation** `somika --admin` (brought forward from M4-3, R-03): "Save for all apps" and "↺" with shield icon run only that single action with a UAC prompt; the elevated process independently validates the action, camera, controls, and values (against the camera's ranges), opens no window, and reports the result as an exit code.
* Finding W-42b: writing camera defaults requires administrator privileges; statement from M0-4 in `docs/01` and `docs/m0` corrected.
* `kamera-standard` states the reason on "Access denied".
* New module `src/admin.rs` (5 tests), `src/win/admin.rs`; 85 tests.

## [0.3.3] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: screenshot "Frame Server: not saved (Access denied (0x80070005))" (W-42a). What: Program, documentation.

* **Save for all apps** and **↺** briefly pause the preview so the camera is free (Frame Server rejected with "Access denied" while the camera was open) and restart it afterward. Result shown in the hint line.
* Target versions of the remaining M4 tasks shifted by one (M4-2 now 0.3.4).

## [0.3.2] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "Error: Frame Server not saved 0x8007000D. Everything else is ok." What: Program, documentation.

* **Save for all apps:** each value is saved individually; if Frame Server rejects one (`0x8007000D`, invalid data), only that one is skipped and named with its error code in the status line. Previously the entire save failed.
* `regler::speicher_text`, 1 new test; 81 tests.
* Target versions of the remaining M4 tasks shifted by one (M4-2 now 0.3.3).

## [0.3.1] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "Start M4". What: Program, documentation, CRA.

* **M4 started**, breakdown M4-1 through M4-5 in `docs/04`.
* **Save for all apps** (M4-1): saves the current camera values in Frame Server as defaults for all apps (just like Settings › Cameras), "Auto" as automatic; **↺** deletes all saved defaults for the camera after confirmation. Runs in its own thread, result in the status line.
* Tests: `regler::vorgaben`, camera layout with second button row; 80 tests.
* W-41a (OBSBOT Tiny 2) passed on WOLFI-W1126; M3 completed with 0.3.0.

## [0.3.0] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "Test ok, continue" (W-41a passed with 0.2.8). What: Program, documentation, CRA.

* **M3 completed:** Camera section with selection, hot-plug, live preview, rotation, timeout, controls with "Auto", and "More controls"; verified on WOLFI-W1126 with C920 and OBSBOT Tiny 2 (W-38 through W-41a).
* **Security audit M3** ([sicherheit/en/audits/2026-12-21.md](sicherheit/en/audits/2026-12-21.md)): no known exploitable vulnerability; v0.2.8 exe verified (hashes, no networking library).
* **Hardened (M3-B1):** frames larger than 16,384 pixels on either side are treated as invalid (`vorschau::groesse_ok`); 79 tests.

## [0.2.8] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "I tested with Obsbot Tiny 2. When I drag the zoom slider all the way left, I can no longer use Pan and Roll. Just one millimeter to the right and it works again. Roll has no effect at all." What: Program, documentation.

* **Pan and Tilt** are no longer disabled when zoom is fully zoomed out: motorized cameras (OBSBOT Tiny 2) pan at any zoom level. The tooltip explains that cameras without a motor (C920) only pan when zoomed in.
* **Roll:** tooltip notes that some cameras report the control without actually rotating the image (the Tiny 2 has no roll axis).
* `regler::gesperrt` removed, new `regler::hinweis`; 78 tests.

## [0.2.7] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "Test ok, continue" (W-40a passed with 0.2.6). What: Program, documentation, CRA.

* **Rotation** (M3-4): if the camera reports `MF_MT_VIDEO_ROTATION` (90°, 180°, 270°), the preview rotates the image upright; in portrait orientation the preview becomes taller, and the status line states the rotation. Not yet tested with a rotated camera.
* **Timeout:** a watchdog stops the camera source after 10 s without a first frame or 5 s without another frame ("The camera is not delivering frames.") and immediately on stop, minimize, or close, even while the thread is blocked waiting for a frame (R-04).
* Tests: `vorschau::drehen`, `gedreht`, `aufrichten`, status line with rotation; 78 tests.
* W-40a (rendering while resizing window height) passed on WOLFI-W1126.

## [0.2.6] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 21.12.2026: "All sliders work, but when I change the height of the window, sliders and buttons in the camera section overwrite each other and destroy the whole picture. … Please check this again." What: Program, documentation.

* **Camera section rendering** when resizing window height fixed (W-40a): controls are moved with `SWP_NOCOPYBITS` (no copying stale pixel remnants), carry `WS_CLIPSIBLINGS` (the running preview never paints over siblings), and the camera section is repainted completely after every layout pass.
* Layout: with a very short window and large font, "More controls" drops off first, then the last main sliders, rather than overflowing into the footer.
* New test `layout::kamera_ueberlappt_nie` (no overlap across many window sizes and two font sizes); 76 tests.
* W-40 (more controls) on WOLFI-W1126: controls passed.

## [0.2.5] (21.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "Test ok, continue" (continuation of 0.2.4). What: Program, documentation.

* **0.2.4 not published:** the CI build (Rust 1.100) failed on the new Clippy lint `map_or_identity` in `src/win/fenster.rs`; the release workflow therefore aborted before publishing the release. Line fixed; otherwise identical to 0.2.4.
* Local checks now use the same Rust version as CI (1.100.1).

## [0.2.4] (20.12.2026) – not published

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "Test ok, continue" (W-39 passed with 0.2.3). What: Program, documentation, CRA.

* **More controls** (M3-3): button "▸ More controls (N)" expands Saturation, Sharpness, Gamma, Hue, Gain, Backlight compensation, Powerline frequency, Color enable, Zoom, Pan, Tilt, Roll, and Iris, to the extent supported by the camera. The preview remains at least 90 DIP tall.
* **Backlight compensation** and **Color enable** (range 0–1) shown as checkboxes, **Powerline frequency** as a 50 Hz / 60 Hz selector (UVC), **Pan/Tilt** disabled while zoom is fully zoomed out.
* Tests: `regler::alle`, `Art`, `auswahl`, `gesperrt`, `layout::kamera` with more controls; 75 tests.
* Test W-39 (camera controls) passed on WOLFI-W1126. More controls not yet tested on real hardware (W-40).

## [0.2.3] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "Test ok, continue" (W-38a passed with 0.2.2). What: Program, documentation, CRA.

* **Camera controls** (M3-2): Brightness, Contrast, White balance (in K), Exposure (as time), and Focus below the preview, only those supported by the camera; "Auto" checkbox; double-clicking a slider resets to its default value; range and default in tooltip.
* Adjusted via the preview thread (the camera is never opened twice); values are re-read every second. When the preview is not running, the controls are disabled.
* Driver values validated (R-05): `src/regler.rs` (7 tests), `kamera::Steuer`, `layout::kamera` with slider rows (1 test). 71 tests.
* Test W-38a (image right-side up) passed on WOLFI-W1126. Controls not yet tested on real hardware (W-39).

## [0.2.2] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "Not quite ok, the camera image is upside down. Everything else fits." (Test W-38 with 0.2.1). What: Program, documentation.

* **Camera preview was upside down** (W-38a): Windows stores RGB32 frames bottom-up but did not advertise this in the media type. somika now reads the top scanline and stride directly from the buffer (`IMF2DBuffer2`); otherwise "RGB without stride specification = bottom-up" applies. New function `vorschau::zeilen_ab` with test (65 tests).
* Test W-38 otherwise passed (preview, minimize, stop, busy, unplug, privacy, dark mode).

## [0.2.1] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "Start M3". What: Program, documentation, CRA.

* **Camera section** (M3-1) replacing the placeholder: camera selector (Alt+K), **live preview** preserving the camera's aspect ratio, status line with format and frame rate, buttons "■ Stop preview" (Alt+C) and "Open in Windows" (Alt+Ö).
* The preview runs only while the window is not minimized and releases the camera on minimize, stop, switch, and close (R-04). Frames exist only in RAM and are never saved.
* Clear error messages: camera busy, disconnected, blocked by Windows privacy settings (in which case "Open in Windows" opens Privacy › Camera). somika detects plugged-in and unplugged cameras without a restart.
* New modules `src/vorschau.rs` (5 tests) and `src/win/vorschau.rs` (dedicated thread, Media Foundation Source Reader), `layout::kamera` (2 tests), `kamera::liste`. 64 tests.
* New question F-15 (start preview automatically or only on click). Not yet tested on real hardware (W-38).

## [0.2.0] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "Test ok, continue" (tests W-35 through W-37 passed with 0.1.11 on WOLFI-W1126). What: Program, CI, documentation, audit.

* **M2 completed:** Input with level meter, boost, and "Listen to microphone", Volume Mixer, Mono audio, "During calls", "About somika", and "Reset", all verified on WOLFI-W1126 (W-32 through W-37).
* **Security audit M2** in `sicherheit/audits/2026-12-20.md` ([English](sicherheit/en/audits/2026-12-20.md)): no known exploitable vulnerability; open on the manufacturer's side: code signing, PPC-Seal, and Private Vulnerability Reporting.
* **Finding M2-B1 fixed:** one `unsafe` call had been in `src/main.rs` since 0.1.4 instead of `src/win/` (against our own rule, not a security flaw). Moved to `src/win/topologie.rs`; CI now fails if `unsafe` appears outside `src/win/`.
* Otherwise unchanged from 0.1.11.

## [0.1.11] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "Build M2-6 now". What: Program, CI, documentation, CRA, audit.

* **About somika** (Alt+Ü or F1, Audit M-5): task dialog with version, architecture, manufacturer, license, location of `somika.ini`, and links to releases, security reporting, source code, and license. Only these four URLs are opened, and only on click (`src/info.rs`, 3 tests).
* **Reset …** (Alt+Z, Audit M-5): after confirmation (default "No"), deletes `somika.ini`, centers the window, and refrains from saving its position until the next start. Windows settings remain untouched.
* Footer: hint line on the left, the two buttons on the right (`layout::fuss`, tested).
* **`cargo auditable`** in the release workflow (Audit M-4): embeds dependency metadata in the exe; the workflow verifies that it is present.
* M2 is now implemented. Not yet tested on real hardware (W-35 through W-37); after that, Audit M2 and 0.2.0.

## [0.1.10] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "Build M2-5 now". What: Program, documentation, CRA.

* **Mono audio** (M2-5, F-12 option a): checkbox in Output (Alt+O) and button "Toggle in Windows" (Alt+I, opens Accessibility › Audio). After toggling, the hint line displays "Takes effect after signing out and back in".
* **During calls** (Ducking): selector in Input (Alt+N) with the four Control Panel levels; takes effect immediately.
* Both reflect external changes in Windows within 5 s at most. Output 8 rows, Input 9 rows; new tests in `src/layout.rs` and `src/steuerung.rs` (`DUCKING_STUFEN`, `ducking_index`).
* New risk R-12 (registry values belonging to other areas) added to the risk assessment; user information updated. Not yet tested on real hardware (W-36).

## [0.1.9] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "Test ok, everything perfect, please continue." What: Program, documentation, CRA.

* **Volume Mixer** (M2-4): group "VOLUME MIXER" (Alt+X) with one row per app for the output device selected in somika: name, slider, value, mute. Placed below Output in three-column layout, below Input in two-column layout. Polled every second, paused when minimized.
* New module `src/mixer.rs` (merges sessions per process, strips ".exe", System Sounds first, duplicate names tagged with PID; 6 tests), `Mixer` in `src/win/audio.rs`, `layout::mixer_platz` and `layout::mixer` (2 tests).
* Tests W-32 (Input) and W-34 (Listen to microphone) passed on WOLFI-W1126. Mixer not yet tested on real hardware (W-35).

## [0.1.8] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "Build M2-3 now". What: Program, documentation, CRA.

* **Listen to microphone** (M2-3): button in Input (Alt+H). The selected microphone is heard immediately over the output device selected in somika; dedicated thread `src/win/anhoeren.rs`, Windows handles format conversion, at most 60 ms buffer. The Windows setting "Listen to this device" remains untouched.
* **Feedback warning:** if the output device is not headphones or a headset (form factor from `PKEY_AudioEndpoint_FormFactor`), somika asks first, defaulting to "No".
* Listening stops on a second click, on minimize, and when switching microphone or output device (R-04). Errors are shown in the hint line.
* Layout: Input now also has a button at the bottom left; button width is measured from the longest label. New tests in `src/ausgabe.rs` and `src/layout.rs`.
* Risk assessment R-04 and user information updated. Not yet tested on real hardware (W-34).

## [0.1.7] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: output of `somika konsole` with 0.1.6 on WOLFI-W1126. What: Documentation.

* Test W-33b passed: umlauts via `| Out-Host` display correctly (console codepage 850). Finding: WOLFI-W1126 has the Windows UTF-8 beta enabled (OEM and ANSI 65001), which explains why 0.1.5 still wrote UTF-8.
* Program unchanged from 0.1.6 (version number only).

## [0.1.6] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: retest of 0.1.5 on WOLFI-W1126 (umlauts still garbled; PowerShell 5.1, codepage 850). What: Program, CI, documentation.

* **Bug fixed (W-33b):** the fix from 0.1.5 did not take effect. With `| Out-Host`, somika was not attached to any console; Windows returned no usable codepage and somika fell back to UTF-8. Now somika always attaches to the caller's console and restores redirected handles afterward; text is converted to that console's codepage, or to the OEM codepage if there is no console, and never again to UTF-8.
* New command `somika konsole`: displays output type, codepages, and a test line with umlauts. Executed by CI.

## [0.1.5] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: test result of `somika verstaerkung` on WOLFI-W1126 (W-33). What: Program, CI, documentation.

* **Bug fixed (W-33a):** through `| Out-Host` (and any other pipe or redirection), umlauts and quotation marks arrived garbled, e.g. "Lautst├ñrke". All commands now write through `win::system::schreiben`: Unicode directly to a console as before, or converted to the console's codepage (without console: OEM codepage) when writing to a pipe or file. New Windows feature `Win32_Globalization` (only `WideCharToMultiByte`, `GetOEMCP` from kernel32).
* Test W-33: the Logitech C920 has no microphone boost; somika detects this correctly (report in `docs/m2/`).
* CI runs `somika verstaerkung` and displays a line of help output through a pipe.

## [0.1.4] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "Build M2-2 now". What: Program, documentation.

* **Microphone boost** (M2-2): new "Boost" row in Input with slider and value in dB (Alt+V), matching "Microphone Boost" under Properties › Levels in Windows. Read from the driver's audio topology (`src/win/topologie.rs`); `src/verstaerkung.rs` decides which node is the boost control (7 tests, including Logitech C920 without boost, W-08). Without boost: slider disabled, "–".
* New command `somika verstaerkung`: lists all topology parts with range and value per microphone, plus somika's selection. Makes no changes.
* Layout: Input has 8 rows (`layout::audio_hoehe`).
* Not yet tested on real hardware (test W-33 in `docs/04`).

## [0.1.3] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "Leave it automatic" (answer to F-14). What: Documentation, CRA.

* Decision F-14: the level meter continues to measure automatically while the window is visible; no "Measure level" button. Recorded in `docs/03`, `docs/04`, `docs/06`, and risk assessment R-04.
* Program unchanged from 0.1.2 (version number only).

## [0.1.2] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "then keep going" (M2). What: Program, documentation, CRA.

* **Input section** (M2-1): select microphone and set as default, volume, mute, format, "Open in Windows". Windows notifies of changes immediately, just like Output.
* **Level meter** with 20 segments (green, yellow, red; light, dark, High Contrast). Uses a dedicated capture stream only while the window is not minimized; audio data is discarded unread immediately. A microphone blocked by Windows privacy settings is reported once. New `src/pegel.rs` (tested), `src/win/pegelmesser.rs`.
* Access keys Alt+A (Output) and Alt+E (Input); Input: D, R, M, F.
* Refactoring: Output and Input share one audio panel abstraction in the window (`Bereich`, `layout::audio`).
* Risk assessment R-04 and user information updated regarding capture; new question F-14 (automatic level meter or only after click).
* Test reports for M2 in `docs/m2/`.

## [0.1.1] (20.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 20.12.2026: "somika is now public, please adjust everything accordingly". What: Documentation, `SECURITY.md`, release notes.

* The repository has been **public** since 20.12.2026. Releases can now be downloaded **without signing in**; README, `docs/04`, and the release notes reflect this.
* Verified before publishing: no keys or credentials in files or Git history.
* `SECURITY.md`: instructions and link for "Report a vulnerability"; note that anyone can now see public issues.
* Questions F-08 and F-13 resolved. Open on the manufacturer's side: enable "Private vulnerability reporting" under Settings › Security.
* Addendum added to security audit 2026-12-19.
* Program unchanged from 0.1.0 (version number only).

## [0.1.0] (19.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 19.12.2026: "0.1.0 now". What: CI, documentation, CRA, audit.

**Milestone M1 completed:** Window with the **Output** section (device, Set as default, volume, mute, balance, format, test tone), saving position/size/monitor, Windows notifications, keyboard navigation, tooltips, dark mode, High Contrast, release workflow, version metadata. Functionally identical to 0.0.13 through 0.0.20 (see those entries), all verified on WOLFI-W1126.

* **Test 0.0.20 passed** (W-31): report in `docs/m1/`. Known: Windows SmartScreen warns because the exe is not yet signed; 0.1.0 is released anyway at the manufacturer's request (F-09 open).
* **Security audit** concluding M1: `sicherheit/audits/2026-12-19.md` ([English](sicherheit/en/audits/2026-12-19.md)) (result per requirement from `cra/03`, action items M-1 through M-5).
* CI and release workflow verify that no networking library is imported by the exe (`ws2_32`, `winhttp`, `wininet`, `webio`; `cra/03` A-05).
* New `.github/workflows/rustsec.yml`: runs `cargo deny` weekly against the current RustSec advisory database (`cra/03` B-03).
* **Correction:** 0.0.19 stated that the release page worked "without signing in". That was untrue while the repository was private; new question F-13 (make repository public).
* First regular release (no longer marked "Pre-release"). Help text no longer mentions "M0 prototype".

## [0.0.20] (19.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 19.12.2026: "please continue". What: Code (build), CI, documentation.

* **First automatic release** [v0.0.19](https://github.com/WPreier/somika/releases/tag/v0.0.19) produced and verified: all jobs green, checksum of the x64 exe matches.
* **Version resource** of the exe (`VS_VERSIONINFO`, `docs/05`): file version, product version, product name, company/manufacturer, copyright, description, original filename; language German. `build.rs` generates the `.res` file via `src/versionsressource.rs` (2 tests, now 31) and passes it to the linker; no resource compiler, no extra crate.
* CI and release workflow verify that the exe metadata matches `VERSION`.
* Documentation: `docs/02`, `docs/04` (status, guide "Version info"), `docs/05`, `docs/09`, `docs/m1`.

## [0.0.19] (19.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 19.12.2026: "Thanks, everything fits, please continue". What: CI, script, documentation, CRA.

* **Test 0.0.18 passed on WOLFI-W1126** (W-30): report in `docs/m1/`.
* **Release workflow** (M1-6, `.github/workflows/release.yml`): on every new `VERSION` in `main`, checks version consistency, Clippy, tests, `cargo deny`, and manifest, builds the exe for x64 and ARM64, and creates the GitHub release `vX.Y.Z` with tag. Attached to the release: `somika-X.Y.Z-x64.exe`, `somika-X.Y.Z-arm64.exe`, `SHA256SUMS`, `SICHERHEITSBERICHT-X.Y.Z.md`, SBOM, seal list, `LICENSE`, `NOTICE`; release notes extracted from this CHANGELOG. 0.0.x marked as pre-release.
* **Security report** `ci/sicherheitsbericht.sh`: version, commit, toolchain, `cargo deny` result, tests, checksums, dependencies.
* Download without GitHub login via the releases page. Tags are created by the workflow from now on.
* Documentation: `docs/04` (status, guide "download and verify"), `docs/05` (process), `docs/09`, README; CRA: `cra/03` A-01, A-06, B-07, `cra/05` no. 6.

## [0.0.18] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: "Yes, test is ok, please continue". What: Code, documentation.

* **Tests 0.0.16 and 0.0.17 passed on WOLFI-W1126** (W-28, W-29): report in `docs/m1/`.
* **Dark mode** (M1-1): follows Windows "Default app mode", switches without restart. Dark title bar (`DwmSetWindowAttribute`), buttons, combo boxes, and tooltips styled with Windows themes, custom colors for text and background (Windows 11 values, contrast tested against WCAG).
* **High Contrast:** takes precedence; somika does no custom painting in that mode.
* New: `src/farben.rs` (2 tests, now 29), `system::farbmodus`. New `windows-rs` feature groups: `Win32_Graphics_Dwm`, `Win32_UI_Accessibility`; no new crate.
* Documentation: `docs/03` (implementation, known limitation), `docs/04` (status, test guide "Dark mode and High Contrast"), `docs/09`.

## [0.0.17] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: "Please continue" (M1). What: Code, documentation.

* **Test tone** (M1-3): button "▶ Test tone" (Alt + T) next to "Open in Windows". 440 Hz sine wave, 1 s, −12 dBFS, 10 ms fade-in and fade-out; in stereo left channel first, then right; played on the device selected in somika. Dedicated thread with its own COM initialization, `IAudioClient` in shared mode using the mix format (32-bit float, 16/24/32-bit integer). While playing, the button is disabled; result shown in the hint line.
* New: `src/win/testton.rs`; tone generation and conversion in `src/ausgabe.rs` with 2 tests (now 27). Layout: last row of Output with two buttons (test in `src/layout.rs` expanded).
* Documentation: `docs/04` (status, test guide "Test tone"), `docs/09`.

## [0.0.16] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: "Test shows everything ok. Please continue". What: Code, documentation.

* **Tests 0.0.14 and 0.0.15 passed on WOLFI-W1126** (W-26, W-27): report in `docs/m1/`.
* **Access keys** (M1-1, usability): Alt + G (Device), S (Set as default), L (Volume), U (Mute), B (Balance), W (Open in Windows).
* **Tooltips** showing the full device name and full format (for truncated text).
* Value labels (role, format, numeric value, hint line) display "&" literally (`SS_NOPREFIX`), so device names like "Bang & Olufsen" render properly.
* Documentation: `docs/04` (status, test guide "Access keys and tooltips"), `docs/m1`.

## [0.0.15] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: "continue with M1". What: Code, documentation.

* **Windows notifications** (M1-4): `IMMNotificationClient` (device plugged in, unplugged, state, default device, properties such as format) and `IAudioEndpointVolumeCallback` (volume, mute, channels of the selected device). Callbacks only post a message to the window; identical notifications are coalesced. New: `src/win/melder.rs`.
* 0.4 s polling removed; fallback timer every 5 s (0.4 s if registration fails). Lower CPU usage, immediate updates.
* No new crate: the `implement` macro comes from `windows-core`, which is already in use.
* Documentation: `docs/04` (status, test guide "Notifications"), `docs/09`, `docs/m1`.

## [0.0.14] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: "In addition to window position and size, also remember the monitor. […] continue with M1". What: Code, CI, documentation, CRA.

* **Test 0.0.13 passed on WOLFI-W1126** (all 9 check items, W-24): new folder `docs/m1/` with report.
* **`somika.ini`** (M1-2, partial; request W-25): on close, the window remembers position, size, "maximized", and the **monitor**, reopening there on next launch. Monitor is identified by its device interface, falling back to display name; if missing, centered on the primary monitor. Different scaling: size rescaled; smaller work area: window shifted fully inside. The window is created directly at the target position so it gets the right DPI scaling from the start.
* Location: next to the exe (portable), otherwise `%APPDATA%\somika\somika.ini`. Written via a temporary file. Strict validation per R-07 (64 KiB, numeric ranges, no control characters); unknown keys are preserved.
* New commands `somika einstellungen` (path and contents) and `somika einstellungen zuruecksetzen` (factory defaults, CRA A-02). CI runs `einstellungen`.
* New: `src/einstellungen.rs` (7 tests, now 25), `src/win/monitor.rs`.
* Documentation: `docs/02`, `docs/03`, `docs/04` (status, test guide "Position and monitor"), `docs/09`; CRA: `cra/02` R-07 implemented, `cra/06` data list.

## [0.0.13] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: "Start M1". What: Code (first window), CI, documentation.

* **First application window** (M1-1, M1-3 partial): launching `somika.exe` without arguments opens a window with the **Output** section: active devices only, role and "Set as default" (`IPolicyConfig`), volume with numeric value, mute, balance (two channels), format, "Open in Windows" (`ms-settings:sound`), hint line. Input and Camera as placeholders. External changes polled every 0.4 s.
* Layout per `docs/03` in `src/layout.rs` (three/two/one columns, control rules, DIP↔pixel) with tests; system font per DPI, recalculation on `WM_DPICHANGED`, minimum size 480 × 400 DIP, initial size 1180 × 720 DIP (at most 80% of the work area), Tab key between controls.
* **Manifest** (`res/somika.exe.manifest`: `asInvoker`, `PerMonitorV2`, Common Controls 6, UTF-8, `longPathAware`), embedded by `build.rs` via the Microsoft linker, without extra crates. Verified by CI.
* **GUI subsystem:** no console window on double-click; command-line subcommands attach to the caller's console (in PowerShell `| Out-Host`). CI updated accordingly.
* `src/ausgabe.rs` (percentage, balance) with tests; now 18 tests. New `windows-rs` feature groups (Gdi, Controls, HiDpi, Shell, WindowsAndMessaging, Console); no new crate.
* Documentation: `docs/04` (M1 status, test guide for the window), `docs/02` (manifest, GUI app, threads), `docs/09` (`| Out-Host` note, code layout).

## [0.0.12] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: answer to F-12 "Take option a". What: Documentation.

* Decision on Mono audio (F-12, option a): somika writes the value, shows "Takes effect after signing out and back in", and places "Toggle immediately in Windows" beside it. Recorded in `docs/06`, `docs/03`, `docs/04` (M2), and the M0 report.

## [0.0.11] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: feedback "Mono audio works, tested with Urbanista headset, but only after signing out and back in. Yes, the Settings page displayed it correctly." What: Documentation, M0 completion.

* W-23: Mono audio via the registry is displayed immediately by Settings, but only takes effect after signing out and back in. Recorded in `docs/m0/2026-12-17-wolfi-w1126-m0-4-m0-5.md` (with M0 conclusion), `docs/m0/README.md`, `docs/01` (API table and results), `docs/03` (Mono audio in the UI).
* **M0 completed** (`docs/04`: M0-4 passed, M0-5 with limitation, M0-6 completed).
* `docs/06`: new question F-12 (how to offer Mono audio) and proposal V-07.

## [0.0.10] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: feedback "Camera: Yes, Ducking: Yes. How can I test Mono audio?". What: Documentation.

* Results of M0-4 and M0-5 on WOLFI-W1126: `docs/m0/2026-12-17-wolfi-w1126-m0-4-m0-5.md` (W-21 camera default passed, W-22 ducking passed, W-23 mono audio pending) with guide "How to hear Mono audio".
* `docs/04` (M0-4, M0-5, listening test) and `docs/m0/README.md` updated.

## [0.0.9] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: "Build M0-4 and M0-5". What: Code, CI, documentation.

* **M0-4 `somika kamera-standard`:** lists cameras with numbers and saved defaults for all apps; `kamera-standard <nr> <regler> <wert>` saves a control via Frame Server (`IMFCameraConfigurationManager`, `GetOrAddControl`, `SaveDefaults`, as in Microsoft's CameraSettingsExternalSettingsApp sample), validated against the camera's range beforehand; `… entfernen` deletes it again. 18 controls (video processing and camera control).
* **M0-5 `somika mono [an|aus]`** and **`somika ducking [stumm|80|50|nichts|standard]`:** read or write only `AccessibilityMonoMixState` and `UserDuckingPreference` under `HKCU\Software\Microsoft\Multimedia\Audio`; every change displays before/after values and the command to revert it.
* New `src/steuerung.rs` (control names, ducking levels) with tests; tests for the new commands; now 9 tests.
* CI runs the new commands read-only (the runner has no camera).
* Documentation: test guide "How to test M0-4 and M0-5" in `docs/04`, commands and operation in `docs/09`, `docs/m0/README.md`.

## [0.0.8] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: second report from `somika probe` (0.0.5) on WOLFI-W1126 provided. What: Documentation.

* Second M0 run evaluated: `docs/m0/2026-12-17-wolfi-w1126-0.0.5.md` (findings W-15 through W-20). Frame Server defaults **present** (confirms the fix from 0.0.5), C920 has no saved defaults, app names in the mixer ("chrome.exe"), auto controls change their values on their own, missing extended controls return `0x80070490` or `0x80070492`.
* M0-2 completed; `docs/01`, `docs/04`, `docs/m0/README.md` updated.

## [0.0.7] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: answer to F-11 "No such device". What: Documentation.

* There is **no test device with Windows Studio Effects**. Consequences recorded in `docs/06` (F-11 answered), `docs/04` (M0-2 and risk), `docs/m0/README.md` (run omitted), `docs/01`.
* CRA (voluntary): new risk **R-11** "Studio Effects never tested on real hardware" with mitigations in `cra/02`; user notice in `cra/06` (Annex II no. 5).

## [0.0.6] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: answer "Studio Effects are missing" (Settings checked on WOLFI-W1126); "please always merge everything into the main branch, commit to GitHub, and back up to Google Drive". What: Documentation.

* WOLFI-W1126 is **not a test device for Windows Studio Effects** (USB camera C920, confirmed in Settings). Recorded in `docs/m0/2026-12-17-wolfi-w1126.md` (W-13, open questions), `docs/m0/README.md`, `docs/01`, `docs/04` (M0-2, Studio Effects risk and approach without a device), `docs/06` (F-06 addendum, new question F-11: device with Studio Effects).
* Correction: in 0.0.5, `docs/m0/README.md` still had the old row "WOLFI-W1226, pending"; now updated with the evaluated run.

## [0.0.5] (17.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 17.12.2026: report from `somika probe` on WOLFI-W1126 provided (evaluation and filing under `docs/m0/`); "please do not create a tenant in PPC-Seal, just use PPC-Seal like an external user". What: M0 evaluation, fixes in the diagnostic tool, documentation.

* **M0 on WOLFI-W1126** evaluated: `docs/m0/2026-12-17-wolfi-w1126.md` (findings W-01 through W-14, open questions, original report preserved verbatim). Results incorporated into `docs/01`, UI consequences into `docs/03` (active audio devices only, powerline frequency as 50/60 Hz, backlight compensation as checkbox, white balance in Kelvin, app names in mixer).
* Diagnostic tool fix: the Frame Server check looked up a non-existent function in `mfsensorgroup.dll` and therefore always reported "missing". Now uses `CoCreateInstance(CLSID_CameraConfigurationManager)`; additionally counts saved defaults per camera (`LoadDefaults`, read-only).
* New: Volume Mixer displays the exe name when a session has no display name (`OpenProcess` with read-only access, `QueryFullProcessImageNameW`). New `windows-rs` feature group `Win32_System_Threading` (no new crate).
* Correction: the test PC is named **WOLFI-W1126** (up to 0.0.4 it was written "WOLFI-W1226").
* **PPC-Seal without a dedicated tenant:** `docs/08` section 8.2 rewritten: somika uses PPC-Seal like an external user; what needs to be done on the PPC-Seal side (fix certificate of `seals.ppc.at`, issue a regular account or reuse an existing one). `docs/05`, `docs/06` (F-07 updated), README, `ci/siegeln.ps1` (comment) updated.

## [0.0.4] (16.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier (M0 continuation). What: Diagnostic report fix, first M0 run documented.

* First automated run of `somika probe` on Windows (GitHub runner, Windows Server 2025, Build 26100, no hardware devices) succeeded; CI green for x64 and ARM64; `somika.exe` x64 = 281 kB. Documented in `docs/m0/` (new, with overview of pending runs).
* Fix: `IPolicyConfig` falsely reported "missing" when no default output device existed; now three states (working / present, not tested / missing).
* Missing registry values now appear as "not set" instead of "Registry error 2".
* Documentation: `docs/04` (M0-1 completed), `docs/09` (reading guide), README.

## [0.0.3] (16.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 16.12.2026: "then you can already start with M0". What: First code (M0 prototype), CI, SBOM, documentation.

* **Rust project** `somika` (Edition 2024, Rust 1.88+), single dependency `windows-rs` 0.101 (Microsoft); static C runtime (`.cargo/config.toml`), release profile optimized for size.
* **Diagnostic tool `somika probe [--datei <pfad>]`** (M0-2): reads Windows version, privacy permissions, ducking/mono audio from the registry, all audio endpoints (name, ID, state, default/communications, volume, mute, channels and balance, dB range, device and mix format, audio enhancements, volume mixer per app), checks `IPolicyConfig` and Frame Server camera defaults, reads all cameras with video processing controls, camera controls, and extended controls (Windows Studio Effects, HDR). Makes no changes.
* **`somika standard <ID> [alle|standard|kommunikation]`** (M0-3): sets the default device via `IPolicyConfig`.
* Safeguards: checks Windows version ≥ Build 26100, loads DLLs only from System32, `unsafe` restricted to `src/win/` with justification, device names sanitized for tables.
* Unit tests for platform-independent logic (commands, time, percentages, balance, formats, tables).
* **CI** expanded: formatting, Clippy, tests (Linux), `cargo deny`, build and Clippy for Windows x64 and ARM64 with test run; `somika.exe` with checksum uploaded as run artifact. New `deny.toml`.
* **SBOM** via `ci/sbom.sh` (CycloneDX 1.6, manufacturer added, build-time dependencies tagged, local paths stripped): `sbom/somika-0.0.3.cdx.json`.
* Documentation: new `docs/09-pruefprogramm.md`; guide "How to run the prototype" in `docs/04` (section M0, for WOLFI-W1226); `docs/02`, `cra/08`, `NOTICE`, README (Building and testing), `docs/00` updated; `/target/` added to `.gitignore`.
* Open in M0: runs on real PCs (WOLFI-W1226), M0-4 saving camera defaults, M0-5 changing mono audio/ducking (0.0.4).

## [0.0.2] (16.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier. Request 16.12.2026 (answers to the questions from 0.0.1): somika will be open source, neither sold nor provided in a commercial activity; own tenant in PPC-Seal; guide for code signing (Let's Encrypt? InterSSL?); no Windows 10, test device WOLFI-W1226 (Copilot+ PC); 5-year support period; thorough, human-readable documentation. What: Documentation.

* **CRA voluntary:** classified as "not in the course of a commercial activity" → CRA not mandatory, documentation maintained completely on a voluntary basis; no CE marking, no Declaration of Conformity (template only), reporting voluntary under Art. 15; new checklist "When the CRA would apply after all" (`cra/01`). Updated: `cra/README`, `cra/04`, `cra/05`, `cra/06`, `cra/07`, `SECURITY.md`.
* **Support period** set to 5 years from 1.0.0 (`cra/09`).
* **Windows 11 24H2 and later only** (Build 26100), Windows 10 dropped (`docs/01`, `docs/02`, `docs/04`, `cra/02`, `cra/06`); test device for Windows Studio Effects: WOLFI-W1226.
* New: `docs/00-einfuehrung.md` (plain-language introduction, reading plan, glossary), `docs/07-code-signing.md` (why sign, why Let's Encrypt won't work, comparison of Azure Artifact Signing, InterSSL/Sectigo, Certum, SignPath, step-by-step), `docs/08-ppc-seal.md` (setting up the "somika" tenant, sealing, troubleshooting).
* `docs/06`: answers recorded, new questions F-09 (signing method) and F-10 (access to WOLFI-W1226).
* Note: tag `v0.0.1` could not be pushed from the cloud session (rejected by the Git proxy); it is stored in the bundle `somika-0.0.1.bundle`.

## [0.0.1] (16.12.2026)

Who: Claude (Anthropic) as co-author on behalf of Wolfgang Preier (manufacturer). Request 16.12.2026: plan for a portable Windows app with as few dependencies as possible that brings sound settings and camera together on one page; Apache-2.0; versioning starting at 0.0.1; implementation plan, documentation, and CRA documentation; backup to GitHub (`main`) and Google Drive (`somika`); sealing with PPC-Seal. What: Planning baseline, no program yet.

* Apache-2.0 license (`LICENSE`), `NOTICE` naming manufacturer and co-author, `VERSION`.
* Documentation: analysis of Windows Sound and Camera dialogs with all APIs (`docs/01`), Rust + Win32 architecture using only `windows-rs` (`docs/02`), UI design with control sizes and DPI rules (`docs/03`), implementation plan M0 through M6 to 1.0.0 (`docs/04`), versioning, backup, sealing (`docs/05`), questions and proposals for the manufacturer (`docs/06`).
* CRA documentation (`cra/`): classification (default category, Module A), risk assessment, Annex I with evidence checklist, vulnerability handling and reporting obligations under Art. 14, table of contents for technical documentation (Annex VII), user information (Annex II), draft EU Declaration of Conformity (Annex V/VI), SBOM (CycloneDX 1.6, `sbom/`), support period.
* `SECURITY.md`, `CONTRIBUTING.md`.
* Tooling: `ci/version.sh` (consistent version numbers), `ci/siegel-liste.sh` (SHA-256 of all files into `siegel/`), `ci/siegeln.ps1` (submit to PPC-Seal and fetch receipts); CI `.github/workflows/ci.yml`.

[0.4.6]: https://github.com/WPreier/somika/compare/v0.4.5...v0.4.6
[0.4.5]: https://github.com/WPreier/somika/compare/v0.4.4...v0.4.5
[0.4.4]: https://github.com/WPreier/somika/compare/v0.4.3...v0.4.4
[0.4.3]: https://github.com/WPreier/somika/compare/v0.4.2...v0.4.3
[0.4.2]: https://github.com/WPreier/somika/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/WPreier/somika/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/WPreier/somika/compare/v0.3.11...v0.4.0
[0.3.11]: https://github.com/WPreier/somika/compare/v0.3.10...v0.3.11
[0.3.10]: https://github.com/WPreier/somika/compare/v0.3.9...v0.3.10
[0.3.9]: https://github.com/WPreier/somika/compare/v0.3.8...v0.3.9
[0.3.8]: https://github.com/WPreier/somika/compare/v0.3.7...v0.3.8
[0.3.7]: https://github.com/WPreier/somika/compare/v0.3.6...v0.3.7
[0.3.6]: https://github.com/WPreier/somika/compare/v0.3.5...v0.3.6
[0.3.5]: https://github.com/WPreier/somika/compare/v0.3.4...v0.3.5
[0.3.4]: https://github.com/WPreier/somika/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/WPreier/somika/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/WPreier/somika/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/WPreier/somika/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/WPreier/somika/compare/v0.2.8...v0.3.0
[0.2.8]: https://github.com/WPreier/somika/compare/v0.2.7...v0.2.8
[0.2.7]: https://github.com/WPreier/somika/compare/v0.2.6...v0.2.7
[0.2.6]: https://github.com/WPreier/somika/compare/v0.2.5...v0.2.6
[0.2.5]: https://github.com/WPreier/somika/compare/v0.2.3...v0.2.5
[0.2.4]: https://github.com/WPreier/somika/commit/2b4c813
[0.2.3]: https://github.com/WPreier/somika/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/WPreier/somika/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/WPreier/somika/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/WPreier/somika/compare/v0.1.11...v0.2.0
[0.1.11]: https://github.com/WPreier/somika/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/WPreier/somika/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/WPreier/somika/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/WPreier/somika/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/WPreier/somika/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/WPreier/somika/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/WPreier/somika/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/WPreier/somika/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/WPreier/somika/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/WPreier/somika/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/WPreier/somika/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/WPreier/somika/compare/v0.0.20...v0.1.0
[0.0.20]: https://github.com/WPreier/somika/compare/v0.0.19...v0.0.20
[0.0.19]: https://github.com/WPreier/somika/compare/v0.0.18...v0.0.19
[0.0.18]: https://github.com/WPreier/somika/compare/v0.0.17...v0.0.18
[0.0.17]: https://github.com/WPreier/somika/compare/v0.0.16...v0.0.17
[0.0.16]: https://github.com/WPreier/somika/compare/v0.0.15...v0.0.16
[0.0.15]: https://github.com/WPreier/somika/compare/v0.0.14...v0.0.15
[0.0.14]: https://github.com/WPreier/somika/compare/v0.0.13...v0.0.14
[0.0.13]: https://github.com/WPreier/somika/compare/v0.0.12...v0.0.13
[0.0.12]: https://github.com/WPreier/somika/compare/v0.0.11...v0.0.12
[0.0.11]: https://github.com/WPreier/somika/compare/v0.0.10...v0.0.11
[0.0.10]: https://github.com/WPreier/somika/compare/v0.0.9...v0.0.10
[0.0.9]: https://github.com/WPreier/somika/compare/v0.0.8...v0.0.9
[0.0.8]: https://github.com/WPreier/somika/compare/v0.0.7...v0.0.8
[0.0.7]: https://github.com/WPreier/somika/compare/v0.0.6...v0.0.7
[0.0.6]: https://github.com/WPreier/somika/compare/v0.0.5...v0.0.6
[0.0.5]: https://github.com/WPreier/somika/compare/v0.0.4...v0.0.5
[0.0.4]: https://github.com/WPreier/somika/compare/v0.0.3...v0.0.4
[0.0.3]: https://github.com/WPreier/somika/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/WPreier/somika/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/WPreier/somika/releases/tag/v0.0.1
