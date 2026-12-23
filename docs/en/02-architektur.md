> [Deutsch](../02-architektur.md) | **English**

# 2 Architecture

As of 0.0.1 (2026-12-16).

## 2.1 Goals

| Goal | Implementation |
|---|---|
| **Portable** | A single file `somika.exe` (x64 and ARM64), runs from a USB flash drive, no installation, no Registry entries for itself |
| **Minimal dependencies** | A single library: **`windows-rs`** by Microsoft, version 0.101 (crates `windows`, `windows-core`, `windows-link`, `windows-result`, `windows-strings`, `windows-collections`, `windows-future`, `windows-numerics`, `windows-reference`, `windows-threading`, `windows-time`; all MIT OR Apache-2.0). Build-time only: macro crates `windows-implement`, `windows-interface`, `proc-macro2`, `quote`, `syn`, `unicode-ident` (not included in the exe). Current list: SBOM under `sbom/` |
| **No runtime** | No .NET, no WebView2, no VC++ Redistributable (static CRT: `-C target-feature=+crt-static`), only Windows system libraries (`user32`, `comctl32`, `ole32`, `mfplat`, `mfreadwrite`, `mf`, `gdi32`, `shell32`, `setupapi`) |
| **Small and fast** | Target < 2 MB, startup < 300 ms, idle < 1% CPU (without preview) |
| **Secure** | No networking, no telemetry, no in-app updater, standard user privileges (`asInvoker`), signed (Authenticode) |

## 2.2 Technology and Rationale (ADR-0001)

**Decision:** Rust (Edition 2024, stable, ≥ 1.88) with `windows-rs` and a **native Win32 interface** (Common Controls 6: Trackbar, ComboBox, Button, Static, Tooltip; custom owner-drawn windows for the level meter and camera preview).

| Alternative | Why not |
|---|---|
| C# / WinUI 3 or WPF | Requires .NET runtime or Windows App SDK; "self-contained" builds are 60–150 MB |
| C++ / Win32 | Equally small, but lacks memory safety; CRA Annex I Part I 2(j) (attack surface) favors Rust |
| Electron / Tauri | Chromium or WebView2 dependency, hundreds of packages |
| Rust + egui/iced | 100+ crates, custom render pipeline (wgpu), non-native look and feel, weaker accessibility support |
| Rust + `windows-rs` + Win32 | **Chosen:** 1 dependency, native accessibility (UI Automation, Narrator), system high contrast and dark mode, aligns with the Rust stack of other PPC projects (CRADiPa ADR-0001) |

## 2.3 Structure

```mermaid
flowchart TB
  subgraph exe["somika.exe"]
    UI["oberflaeche/<br/>Window, layout, DPI, controls"]
    ZU["zustand.rs<br/>Model of all devices and values"]
    subgraph win["win/ (sole location of unsafe)"]
      AU["audio/<br/>devices, volume, level, sessions,<br/>topology (Boost), policy_config"]
      KA["kamera/<br/>devices, preview, procamp, camctrl,<br/>extended (Studio Effects), defaults"]
      SY["system/<br/>com, dpi, ms_settings, admin (UAC), registry"]
    end
    EI["einstellungen.rs<br/>somika.ini next to the exe or %APPDATA%\\somika"]
  end
  UI <--> ZU
  ZU <--> AU & KA
  UI --> SY
  ZU --> EI
```

* **One window, one UI thread** (STA, `CoInitializeEx(COINIT_APARTMENTTHREADED)`), Win32 message loop.
* **Callbacks from Windows** (`IMMNotificationClient`, `IAudioEndpointVolumeCallback`, `IAudioSessionNotification`, camera device changes) arrive on foreign threads and are only forwarded to the UI thread via `PostMessageW` (no locks in the UI).
* **Level meter** driven by a 30 Hz timer (`SetTimer`), active only while the window is visible.
* **Preview** runs on a dedicated thread (MTA): synchronous `IMFSourceReader::ReadSample`, latest frame stored in a double buffer, UI paints on `WM_PAINT`; preview stops when the window is minimized and releases the camera (camera LED turns off).
* **Errors**: every Windows call returns `windows::core::Result`; errors are displayed in the status bar of the affected section, never as a crash.

## 2.4 Portable Operation

* somika's own settings (window size, selected camera, language, preview on/off): `somika.ini` **next to the exe** if that directory is writable (USB flash drive), otherwise `%APPDATA%\somika\somika.ini`. INI format, custom parser (~100 lines), no library. **Implementation (0.0.14):** `src/einstellungen.rs`; section `[fenster]` with `monitor` (monitor device interface), `anzeige` (`\\.\DISPLAYn`), `x`, `y` (relative to that monitor's work area), `breite`, `hoehe` (pixels), `dpi` (scaling at save time), `maximiert`. Written on close via a temporary file (`somika.ini.neu`, then renamed) so a half-written file can never occur. Out-of-range numbers, control characters, and files over 64 KiB are ignored. `somika einstellungen` prints path and contents; `somika einstellungen zuruecksetzen` deletes the file.
* **Local drive only** (hard drive, USB flash drive). When launched from a network share (`\\server\…`) or a mapped network drive, Windows will not open any camera for somika: opening fails with `0x80070490` (element not found), and somika does not even appear under Settings › Privacy & security › Camera › Recent activity, while the Windows Camera app works (finding W-43 on the second PC, 2026-12-21). Audio still works from a network path. From 0.3.5 onwards, somika detects network launches (`vorschau::ort`, `system::vom_netz` using `GetDriveTypeW`) and displays "Launched from network: no camera. Copy somika to this PC." in the status bar upon this error (full text in the tooltip). somika deliberately does not implement a workaround (such as copying itself to `%LOCALAPPDATA%`): doing so would leave files behind on the PC and launch a copy of unknown origin.
* No entries in Startup, Uninstall, or file associations. Deleting the exe (and `%APPDATA%\somika`, if present) removes everything (CRA Annex II 8(d)).
* Embedded manifest: `asInvoker`, `PerMonitorV2`, Common Controls 6, `longPathAware`, UTF-8 code page, `supportedOS` Windows 10/11 (same GUID; Windows 11 has no separate one), plus a startup check: Build < 26100 → message "somika requires Windows 11 24H2 or newer" and exit. **Implementation (0.0.13):** file `res/somika.exe.manifest`; `build.rs` passes it to the Microsoft linker (`/MANIFEST:EMBED /MANIFESTINPUT:`), requiring neither a resource compiler nor an extra crate. CI verifies that the manifest is embedded in the exe. **Version resource (0.0.20):** `build.rs` uses `src/versionsressource.rs` to generate a `.res` file (`VS_VERSIONINFO`, German language) and passes it to the linker as well; no resource compiler needed.
* **Windowed application** (`windows_subsystem = "windows"`, from 0.0.13): double-clicking opens only the window, with no console. Command-line subcommands (`probe`, `standard`, …) attach to the caller's console (`AttachConsole`); in PowerShell, append `| Out-Host` so PowerShell waits for completion.
* **Threads:** the window runs on the main thread with COM in a Single-Threaded Apartment; the command-line mode uses a Multi-Threaded Apartment as before.
* Languages: German and English as string tables in the binary; selected via `GetUserDefaultUILanguage`.

## 2.5 Minimum Requirements

**Windows 11 24H2 (Build 26100) or newer**, x64 or ARM64 (manufacturer requirement, 2026-12-16: no software is provided for Windows 10). This ensures all used interfaces are available (defaults for all apps via Frame Server, extended camera controls, per-stream audio effects). Windows Studio Effects are only available on devices with an NPU (Copilot+ PCs); without an NPU, somika hides this section.

## 2.6 Build and Supply Chain

* `cargo build --release --target x86_64-pc-windows-msvc` or `aarch64-pc-windows-msvc`, profile: `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.
* Reproducible: `Cargo.lock` committed, `--locked`, pinned Rust version in `rust-toolchain.toml`, `SOURCE_DATE_EPOCH`.
* CI on GitHub Actions (`windows-2025`): formatting, Clippy, tests, `cargo deny` (licenses, RustSec), SBOM (CycloneDX 1.6 via `cargo-cyclonedx`), embedded dependency list (`cargo auditable`), `SHA256SUMS`.
* Signature: Authenticode with a PPC certificate (question F-05), RFC 3161 timestamp.
