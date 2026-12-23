> [Deutsch](../00-einfuehrung.md) | **English**

# 0 Introduction: somika in Plain Words

As of 0.4.5 (2026-12-23). This document is the starting point. It assumes no specialist knowledge; technical terms are explained in the "Glossary" section below.

## What is somika?

Anyone who joins video conferences knows the problem: sound comes out of the wrong speaker, the microphone is too quiet, the camera is too dark. On Windows 11, these settings are spread across several pages: "Settings › System › Sound" for speakers and microphones, "Settings › Bluetooth & devices › Cameras" for the camera, and some options only remain in the legacy Control Panel.

**somika** (from German **So**und, **Mi**krofon, **Ka**mera — Sound, Microphone, Camera) puts everything **on a single page**:

* on the left, **Output**: which speaker or headphones, volume, balance, test tone, and the volume of each individual application,
* in the middle, **Input**: which microphone, sensitivity, and a level meter for testing,
* on the right, **Camera**: a live preview image, brightness, contrast, rotation, and—on newer devices—Windows Studio Effects (background blur, eye contact, automatic framing).

Changes take effect immediately and across all applications, just like in Windows Settings. somika is a single file that can be launched without installation, even from a USB flash drive.

## What somika Does Not Do

* It **never records audio or video** and stores none of it.
* It has **no internet access**, sends no data, and shows no ads.
* It installs **no drivers** and does not run in the background.
* It only changes what you explicitly change.

## Who Makes somika?

The manufacturer is **Wolfgang Preier, Penguin Power Communication (PPC)** in Pilgersdorf, Austria. Co-author of code and documentation is **Claude** (an AI assistant by Anthropic). somika is **open source** under the Apache License 2.0: anyone may use, inspect, modify, and redistribute it free of charge, provided the license and notices (file `NOTICE`) are included.

## How Far Along is somika?

| Version | Contents | Status |
|---|---|---|
| 0.0.1 | Plan, documentation, CRA records | done (2026-12-16) |
| 0.0.2 | Manufacturer's answers incorporated, code-signing and PPC-Seal guides, this introduction | done (2026-12-16) |
| 0.0.3 | **M0 pre-study** started: diagnostic tool `somika probe` that checks on real PCs what Windows and the devices support | done (2026-12-16) |
| 0.0.4 | Fixes in the diagnostic report, first run on Windows (GitHub runner) | done (2026-12-16) |
| 0.0.5 | Run on WOLFI-W1126 evaluated, diagnostic tool improved, PPC-Seal without a dedicated tenant | done (2026-12-17) |
| 0.0.6 | Result recorded: WOLFI-W1126 has no Studio Effects | done (2026-12-17) |
| 0.0.7 | No test device for Studio Effects: consequences and risk R-11 recorded | done (2026-12-17) |
| 0.0.8 | Second run on WOLFI-W1126 evaluated, M0-2 completed | done (2026-12-17) |
| 0.0.9 | Commands for write tests M0-4 (camera defaults) and M0-5 (mono audio, ducking) | done (2026-12-17) |
| 0.0.10 | Camera default and ducking confirmed on WOLFI-W1126 | done (2026-12-17) |
| 0.0.11 | Mono audio tested (takes effect after signing out and back in), **M0 completed** | done (2026-12-17) |
| 0.0.12 | Decision on how somika offers mono audio | done (2026-12-17) |
| 0.0.13 | **M1 started:** first window with the Output section | done (2026-12-17), passed on WOLFI-W1126 |
| 0.0.14 | `somika.ini`: window remembers position, size, and monitor | done (2026-12-17), passed on WOLFI-W1126 |
| 0.0.15 | Windows notifications instead of polling | done (2026-12-17), passed on WOLFI-W1126 |
| 0.0.16 | Access keys and tooltips | done (2026-12-17), passed on WOLFI-W1126 |
| 0.0.17 | Test tone | done (2026-12-17), passed on WOLFI-W1126 |
| 0.0.18 | Dark mode and high contrast | done (2026-12-17), passed on WOLFI-W1126 |
| 0.0.19 | Release workflow: download via GitHub Releases with checksums and security report | done (2026-12-19), first release verified |
| 0.0.20 | Version metadata embedded in the exe | done (2026-12-19), passed on WOLFI-W1126 |
| **0.1.0** | **M1 completed:** window with Output section, security audit | done (2026-12-19), without code signature |
| 0.1.1 | Repository made public: docs, SECURITY.md, release notes updated | done (2026-12-20) |
| 0.1.2 | M2-1: Input section with level meter, Alt+A/Alt+E | done (2026-12-20), test on WOLFI-W1126 pending |
| 0.1.3 | Decision F-14 (automatic level metering) documented | done (2026-12-20) |
| 0.1.4 | M2-2: Microphone boost, command `somika verstaerkung` | done (2026-12-20), C920 correctly detected on WOLFI-W1126 (W-33) |
| 0.1.5 | Command-line umlauts in pipes (W-33a) | done (2026-12-20), did not take effect on WOLFI-W1126 (W-33b) |
| 0.1.6 | Umlauts: attach to console, OEM instead of UTF-8; command `somika konsole` | done (2026-12-20), passed on WOLFI-W1126 (W-33b) |
| 0.1.7 | Test result W-33b recorded | done (2026-12-20) |
| 0.1.8 | M2-3: Listen to microphone with confirmation prompt when using speakers | done (2026-12-20), passed on WOLFI-W1126 (W-34) |
| 0.1.9 | M2-4: Per-app volume mixer | done (2026-12-20), passed on WOLFI-W1126 (W-35) |
| 0.1.10 | M2-5: Mono audio and "During calls" (ducking) in the window | done (2026-12-20), passed on WOLFI-W1126 (W-36) |
| 0.1.11 | M2-6: "About somika", "Reset", embedded dependency list in the exe (`cargo auditable`) | done (2026-12-20), passed on WOLFI-W1126 (W-37) |
| **0.2.0** | **M2 completed:** Input, volume mixer, mono audio, during calls, About dialog; security audit | done (2026-12-20), without code signature |
| 0.2.1 | M3-1: Camera section with selection, live preview, status bar; preview only while window is visible | done (2026-12-20), W-38: image was upside down (W-38a) |
| 0.2.2 | Camera preview right-side up (row stride read from frame buffer) | done (2026-12-20), passed on WOLFI-W1126 (W-38a) |
| 0.2.3 | M3-2: Camera controls Brightness, Contrast, White Balance, Exposure, Focus with "Auto", double-click for default | done (2026-12-20), passed on WOLFI-W1126 (W-39) |
| 0.2.4 | M3-3: More controls (collapsible), backlight and color as checkboxes, power line frequency as dropdown, pan/tilt only with zoom | not released (CI build failed due to a new Clippy lint) |
| 0.2.5 | Same as 0.2.4, build fixed for Rust 1.100 | done (2026-12-21), W-40: controls passed, layout corrupted when resizing height (W-40a) |
| 0.2.6 | Camera section: rendering fixed when changing window height | done (2026-12-21), passed on WOLFI-W1126 (W-40a) |
| 0.2.7 | M3-4: Rotation for rotated cameras, timeout for cameras delivering no frames | done (2026-12-21), W-41 with OBSBOT Tiny 2: pan/tilt locked without zoom, roll had no effect (W-41a) |
| 0.2.8 | Pan and tilt always operable, notes in tooltip | done (2026-12-21), passed on WOLFI-W1126 (W-41a) |
| **0.3.0** | **M3 completed:** Camera with preview, rotation, timeout, main controls, and more controls; security audit | done (2026-12-21), without code signature |
| 0.3.1 | M4-1: Camera values "Save for all apps" and "↺" (Frame Server) | done (2026-12-21), W-42: saving failed with 0x8007000D, otherwise OK (W-42a) |
| 0.3.2 | Save for all apps: each value individually, rejected values are reported | done (2026-12-21), W-42a: "Access denied" (W-42b) |
| 0.3.3 | Save for all apps: preview briefly paused during save, result shown in status bar | done (2026-12-21), W-42b: requires administrator rights |
| 0.3.4 | Save for all apps and "↺" with UAC elevation (`somika --admin`) | done (2026-12-21), W-42c passed |
| 0.3.5 | Notice when the camera fails to open because somika was launched from a network path (W-43) | done (2026-12-21), W-43a passed |
| 0.3.6 | M4-2: Video HDR and Studio Effects (Auto Framing, Background, Eye Contact), only when reported by the camera | done (2026-12-21), W-44 passed |
| 0.3.7 | M4-3: Disable and enable audio devices (right-click on device selector, `somika audiogeraet`) | done (2026-12-21), W-45 passed |
| 0.3.8 | M4-4: Audio enhancements on/off in device selector menu (`somika audioverbesserungen`) | done (2026-12-21), W-46: no effect in Windows |
| 0.3.9 | Audio enhancements written to the effects store just like Windows Settings (W-46) | done (2026-12-21), W-46a passed |
| 0.3.10 | M4-4: Rename audio device (device selector menu, dedicated input dialog) | done (2026-12-21), W-47 passed |
| 0.3.11 | M4 security audit: DLLs placed next to `somika.exe` are no longer loaded (M4-B1) | done (2026-12-21), W-48 passed |
| 0.4.0 | **M4 completed**: M4 security audit, log of administrator actions (`somika-protokoll.txt`) | done (2026-12-21) |
| 0.4.1 | Security Advisory GHSA-gxph-9qw3-hvg2 and Private Vulnerability Reporting documented | done (2026-12-21) |
| 0.4.2 | M5: Large camera window (fullscreen, mirror, grid, always on top), up to 1080p | done (2026-12-21), W-49 passed |
| 0.4.3 | M5: Scrolling when the window is too small (mixer and all controls reachable) | done (2026-12-21), W-50 passed |
| 0.4.4 | M5: Accessibility: unique screen reader names, status bar announcements, high contrast in preview | done (2026-12-21), W-51 passed |
| 0.4.5 | M5: English UI (based on Windows display language or `[sprache] wahl=` in `somika.ini`) | done (2026-12-23), test W-52 open |
| 0.4.x to 0.5.0 | Polish (M5) | planned |
| 1.0.0 | First finished release, followed by 5 years of security updates | planned (Spring 2027) |

## Reading Guide

| If you are … | read |
|---|---|
| **Manufacturer** (decisions) | this introduction → [06 Questions](06-fragen-und-vorschlaege.md) → [04 Plan](04-implementierungsplan.md) → [07 Code Signing](07-code-signing.md) → [08 PPC-Seal](08-ppc-seal.md) → [cra/README](../../cra/en/README.md) |
| **Developer** | [01 Windows Analysis](01-windows-analyse.md) → [02 Architecture](02-architektur.md) → [03 Interface](03-oberflaeche.md) → [04 Plan](04-implementierungsplan.md) → [05 Versioning](05-versionierung.md) → [CONTRIBUTING](../../CONTRIBUTING.en.md) |
| **Auditor / Security** | [cra/README](../../cra/en/README.md) → [cra/02 Risk Assessment](../../cra/en/02-risikobewertung.md) → [cra/03 Requirements](../../cra/en/03-grundlegende-anforderungen.md) → [SECURITY](../../SECURITY.en.md) |
| **User** | from 1.0.0 onwards, the user manual (draft: [cra/06](../../cra/en/06-nutzerinformationen.md)) |

## How Changes Work

Every change receives a new **version number** (e.g., 0.0.2 → 0.0.3) and an entry in [CHANGELOG](../../CHANGELOG.en.md): who, what, when, and on whose behalf. Afterwards, it is backed up in three places:

1. **GitHub** (repository `WPreier/somika`, branch `main`): the working tree with full history.
2. **Google Drive** (folder `somika`): a copy of the entire repository as a single file (`somika-X.Y.Z.bundle`), in case GitHub goes down.
3. **PPC-Seal**: the checksums of all files are sealed so it can be proven later that nothing was modified retroactively.

## Glossary

| Term | Meaning |
|---|---|
| **Endpoint** (audio) | An input or output that Windows shows as a "device", e.g., "Speakers (Realtek)" or "Microphone (USB Headset)". A headset usually has two endpoints. |
| **Default device** | The device that programs use when they do not choose a specific one. Windows distinguishes between "Default" and "Default Communication Device" (for telephony applications). |
| **API / interface** | A function provided by Windows that programs can call, e.g., "set volume". |
| **COM** | The technology Windows uses to expose many of these interfaces (names usually start with `I`, e.g., `IAudioEndpointVolume`). |
| **Documented / undocumented** | Microsoft publicly documents most interfaces and keeps them stable. A few that Windows uses internally (e.g., "set default device") are undocumented and can change with updates; somika therefore checks them at startup. |
| **Frame Server** | A Windows service through which all applications access the camera. Windows 11 also stores camera default values such as brightness there. |
| **Windows Studio Effects** | AI camera effects running on the NPU chip of newer PCs (Copilot+ PCs). |
| **NPU** | "Neural Processing Unit", a chip dedicated to AI computations. |
| **DPI / scaling** | How large Windows renders fonts and windows (100%, 150%, 200%, …). somika scales all controls accordingly. |
| **UAC** | The Windows prompt "Do you want to allow this app to make changes to your device?" shown when a program needs administrator privileges. |
| **Portable** | Runs without installation; deleting the file is enough to remove it. |
| **Rust** | The programming language used for somika; prevents many typical programming errors that lead to security vulnerabilities. |
| **CRA** | Cyber Resilience Act, EU Regulation 2024/2847 on cybersecurity of products with digital elements. Not mandatory for somika as a non-commercial open-source project, but voluntarily followed. |
| **SBOM** | "Software Bill of Materials", a list of all third-party components included in the program. |
| **Code signing** | Digital signature of the manufacturer embedded in the `.exe` (see [07](07-code-signing.md)). |
| **Hash / checksum (SHA-256)** | A "fingerprint" of a file: 64 characters that change completely if even a single bit of the file is altered. |
| **Git bundle** | A single file containing an entire Git repository along with its history. |
| **Semantic version** | Version number `MAJOR.MINOR.PATCH`: PATCH for fixes, MINOR for new features, MAJOR for large, non-backward-compatible changes. |
