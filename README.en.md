> [Deutsch](README.md) | **English**

# somika

**Version 0.4.6 · portable Windows app · Apache-2.0 (code and documentation)**

**So**und, **Mi**crophone, **Ca**mera: A small utility that displays speakers/headphones, microphone, volume mixer, and camera on **Windows 11** (24H2 or later) **on a single page**, bringing together the most important controls from Windows “Settings › System › Sound” and “Settings › Bluetooth & devices › Cameras”. A single `somika.exe`, no installation, no runtime (.NET, VC++ Redistributable, WebView2), and no network access.

Manufacturer: **Wolfgang Preier**, Penguin Power Communication (PPC), Sportplatzgasse 3, 7441 Pilgersdorf, Austria · <https://www.ppc.at> · [preier@ppc.at](mailto:preier@ppc.at) (see [NOTICE](NOTICE)). Co-author: Claude (Anthropic).

## Status 0.4.6

* **M0 Pre-study (completed 2026-12-17):** CLI probe `somika probe` inspects audio endpoints, cameras, and Windows APIs on Windows 11 and writes a Markdown report; `somika standard`, `somika kamera-standard`, `somika mono`, and `somika ducking` verified on **WOLFI-W1126** ([docs/en/m0](docs/en/m0/README.md)).
* **M1 Framework & Output (completed 2026-12-19, v0.1.0):** Portable Win32 window with **Output** section (device selection, Set as default, volume, mute, balance, format, stereo test tone), `somika.ini` window/monitor memory, live Windows notifications, keyboard navigation, dark mode, and high contrast ([docs/en/m1](docs/en/m1/README.md), audit [2026-12-19](sicherheit/en/audits/2026-12-19.md)).
* **M2 Input & Volume Mixer (completed 2026-12-20, v0.2.0):** **Input** section with live 20-segment level meter, microphone boost (DeviceTopology), “Listen to microphone” loopback with feedback warning, per-app **Volume Mixer**, mono audio, “During calls” (ducking), “About somika” (F1), “Reset”, and `cargo auditable` ([docs/en/m2](docs/en/m2/README.md), audit [2026-12-20](sicherheit/en/audits/2026-12-20.md)).
* **M3 Camera Preview & Controls (completed 2026-12-21, v0.3.0):** **Camera** section with live preview (Media Foundation → RGB32 → GDI, auto-released on minimize, rotation support, watchdog timeout), main controls (Brightness, Contrast, White balance, Exposure, Focus with Auto & double-click reset), and expandable “More controls” (Saturation, Sharpness, Backlight, Power line frequency 50/60 Hz, Zoom, Pan/Tilt/Roll, etc.) ([docs/en/m3](docs/en/m3/README.md), audit [2026-12-21](sicherheit/en/audits/2026-12-21.md)).
* **M4 Extended Camera & Admin Actions (completed 2026-12-21, v0.4.0–0.4.1):** “Apply to all apps” / “↺” via Windows Frame Server, Video HDR & Windows Studio Effects (shown only when reported by hardware; Studio Effects not tested on NPU hardware, R-11), audio device context menu (Disable/Enable, Audio enhancements via FxProperties, Rename), UAC only on demand (`somika --admin`), local audit log (`somika-protokoll.txt`), and DLL-planting hardening (`/DELAYLOAD`, `/DEPENDENTLOADFLAG:0x800`, `ci/importe.py`, [GHSA-gxph-9qw3-hvg2](https://github.com/WPreier/somika/security/advisories/GHSA-gxph-9qw3-hvg2)) ([docs/en/m4](docs/en/m4/README.md), audit [2026-12-21-m4](sicherheit/en/audits/2026-12-21-m4.md)).
* **M5 Polish (in progress, v0.4.2–0.4.6):**
  * **0.4.2:** Large second camera window (“⤢ Large”, F11, double-click) with full screen, mirror, rule-of-thirds grid, always on top, up to 1080p (W-49 passed).
  * **0.4.3:** Vertical scrolling for small windows and single-column volume mixer layout (W-50 passed).
  * **0.4.4:** Screen reader accessibility (`IAccPropServices` dynamic annotations, live-region notice bar) and high-contrast empty preview (W-51 passed).
  * **0.4.5:** Initial English UI with Windows language detection and English fallback (`src/sprache.rs`).
  * **0.4.6:** **34 built-in Latin-script languages** (major living languages with > 1M native speakers: `en, de, es, pt, fr, it, nl, pl, ro, cs, sk, hu, sv, da, nb, fi, hr, sl, bs, sq, lt, lv, et, ca, gl, tr, az, uz, vi, id, ms, fil, sw, af`) compiled directly into `somika.exe`, automatic Windows display language detection with **English fallback**, an interactive **language selector button in the footer** (instant live reload, saved to `somika.ini`), and **complete bilingual German/English documentation** across the entire repository.

**Downloads:** [GitHub Releases](https://github.com/WPreier/somika/releases) (`x64` and `ARM64` executables, `SHA256SUMS`, security report, SBOM). Note: the binary is not yet Authenticode-signed, so Windows SmartScreen may warn on first run. Copy `somika.exe` to a local drive or USB stick (Windows blocks camera access for programs started from a network share, finding W-43).

**New here? Start with:** [docs/en/00-einfuehrung.md](docs/en/00-einfuehrung.md) explains in plain language what somika does, how the documentation is organized, and what the technical terms mean.

## Documentation

All documentation is available in **English** and **[German](README.md)**:

| Document (English) | Deutsch | Contents |
|---|---|---|
| [docs/en/00-einfuehrung.md](docs/en/00-einfuehrung.md) | [DE](docs/00-einfuehrung.md) | **Introduction** in plain language, reading guide, glossary |
| [docs/en/01-windows-analyse.md](docs/en/01-windows-analyse.md) | [DE](docs/01-windows-analyse.md) | Capabilities of Windows Sound and Camera dialogs and their underlying Windows APIs |
| [docs/en/02-architektur.md](docs/en/02-architektur.md) | [DE](docs/02-architektur.md) | Technology (Rust + Win32, `windows-rs` only), structure, portable operation, ADRs |
| [docs/en/03-oberflaeche.md](docs/en/03-oberflaeche.md) | [DE](docs/03-oberflaeche.md) | Page layout, control sizes, DPI scaling, responsive resizing |
| [docs/en/04-implementierungsplan.md](docs/en/04-implementierungsplan.md) | [DE](docs/04-implementierungsplan.md) | Milestones M0 to M6, tasks, acceptance tests, versions |
| [docs/en/05-versionierung.md](docs/en/05-versionierung.md) | [DE](docs/05-versionierung.md) | Versioning, CHANGELOG, tags, Google Drive backup, PPC-Seal |
| [docs/en/06-fragen-und-vorschlaege.md](docs/en/06-fragen-und-vorschlaege.md) | [DE](docs/06-fragen-und-vorschlaege.md) | Questions to the manufacturer, decisions, change proposals |
| [docs/en/07-code-signing.md](docs/en/07-code-signing.md) | [DE](docs/07-code-signing.md) | **Code Signing**: why, providers, step-by-step setup |
| [docs/en/08-ppc-seal.md](docs/en/08-ppc-seal.md) | [DE](docs/08-ppc-seal.md) | **PPC-Seal**: external user access, sealing, verifying receipts |
| [docs/en/09-pruefprogramm.md](docs/en/09-pruefprogramm.md) | [DE](docs/09-pruefprogramm.md) | Diagnostic tool `somika probe` (M0): commands, report format, code structure |
| [cra/en/README.md](cra/en/README.md) | [DE](cra/README.md) | **CRA Documentation** (Regulation (EU) 2024/2847), maintained **voluntarily** as non-commercial open source: classification, risk assessment, Annex I, vulnerability handling, Annex II, Annex VII, SBOM, 5-year support period |
| [sicherheit/en/audits/2026-12-21-m4.md](sicherheit/en/audits/2026-12-21-m4.md) | [DE](sicherheit/audits/2026-12-21-m4.md) | Security audits (M1 through M4) |
| [CHANGELOG.en.md](CHANGELOG.en.md) | [DE](CHANGELOG.md) | Complete changelog with Who, What, When |
| [SECURITY.en.md](SECURITY.en.md) | [DE](SECURITY.md) | Reporting security vulnerabilities |
| [CONTRIBUTING.en.md](CONTRIBUTING.en.md) | [DE](CONTRIBUTING.md) | Contribution guidelines |

## Building and Testing

Requirement: Rust (stable, ≥ 1.88). On Windows:

```powershell
cargo build --release
.\target\release\somika.exe probe
```

Checks before every commit (also run in CI):

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
bash ci/version.sh
```

On Linux, formatting, platform-independent tests, and `cargo clippy --target x86_64-pc-windows-msvc` can be run (after `rustup target add x86_64-pc-windows-msvc`).

## Versioning and Backup

Semantic versioning `MAJOR.MINOR.PATCH`, starting at 0.0.1, commits in `main`, tag `vX.Y.Z` per version, Git bundle archived in Google Drive folder `somika`, SHA-256 file hash lists sealed via PPC-Seal (`seals.ppc.at`). Details: [docs/en/05-versionierung.md](docs/en/05-versionierung.md).

## License

Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Code and documentation licensed under the **Apache License 2.0** ([LICENSE](LICENSE), notices in [NOTICE](NOTICE)).
