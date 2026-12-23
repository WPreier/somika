> **Deutsch** | [English](en/02-architektur.md)

# 2 Architektur

Stand 0.0.1 (16.12.2026).

## 2.1 Ziele

| Ziel | Umsetzung |
|---|---|
| **portabel** | eine Datei `somika.exe` (x64 und ARM64), läuft vom USB-Stick, keine Installation, keine Registry-Einträge für sich selbst |
| **möglichst wenig Abhängigkeiten** | eine einzige Bibliothek: **`windows-rs`** von Microsoft, Version 0.101 (Crates `windows`, `windows-core`, `windows-link`, `windows-result`, `windows-strings`, `windows-collections`, `windows-future`, `windows-numerics`, `windows-reference`, `windows-threading`, `windows-time`; alle MIT OR Apache-2.0). Nur beim Bauen zusätzlich die Makro-Bausteine `windows-implement`, `windows-interface`, `proc-macro2`, `quote`, `syn`, `unicode-ident` (nicht in der exe). Aktuelle Liste: SBOM unter `sbom/` |
| **keine Laufzeit** | kein .NET, kein WebView2, kein VC++-Redistributable (CRT statisch: `-C target-feature=+crt-static`), nur Systembibliotheken von Windows (`user32`, `comctl32`, `ole32`, `mfplat`, `mfreadwrite`, `mf`, `gdi32`, `shell32`, `setupapi`) |
| **klein und schnell** | Ziel < 2 MB, Start < 300 ms, Leerlauf < 1 % CPU (ohne Vorschau) |
| **sicher** | kein Netzwerk, keine Telemetrie, keine Updates im Programm, Benutzerrechte (`asInvoker`), signiert (Authenticode) |

## 2.2 Technik und Begründung (ADR-0001)

**Entscheidung:** Rust (Edition 2024, stabil, ≥ 1.88) mit `windows-rs` und **nativer Win32-Oberfläche** (Common Controls 6: Trackbar, ComboBox, Button, Static, Tooltip; eigene Pegelanzeige und Vorschau als selbst gezeichnete Fenster).

| Alternative | warum nicht |
|---|---|
| C# / WinUI 3 oder WPF | braucht .NET-Laufzeit bzw. Windows App SDK; „self-contained“ ergibt 60–150 MB |
| C++ / Win32 | gleich klein, aber ohne Speichersicherheit; CRA Anhang I Teil I 2 j (Angriffsfläche) spricht für Rust |
| Electron / Tauri | Chromium bzw. WebView2 als Abhängigkeit, hunderte Pakete |
| Rust + egui/iced | 100+ Crates, eigene Render-Pipeline (wgpu), fremd wirkende Oberfläche, schlechtere Bedienungshilfen |
| Rust + `windows-rs` + Win32 | **gewählt:** 1 Abhängigkeit, native Bedienungshilfen (UI Automation, Sprachausgabe), hoher Kontrast und Dunkelmodus vom System, passt zur Rust-Linie der übrigen PPC-Projekte (CRADiPa ADR-0001) |

## 2.3 Aufbau

```mermaid
flowchart TB
  subgraph exe["somika.exe"]
    UI["oberflaeche/<br/>Fenster, Layout, DPI, Steuerelemente"]
    ZU["zustand.rs<br/>Modell aller Geräte und Werte"]
    subgraph win["win/ (einziger Ort mit unsafe)"]
      AU["audio/<br/>geraete, lautstaerke, pegel, sitzungen,<br/>topologie (Boost), policy_config"]
      KA["kamera/<br/>geraete, vorschau, procamp, camctrl,<br/>erweitert (Studio Effects), standardwerte"]
      SY["system/<br/>com, dpi, ms_settings, admin (UAC), registry"]
    end
    EI["einstellungen.rs<br/>somika.ini neben der exe oder %APPDATA%\\somika"]
  end
  UI <--> ZU
  ZU <--> AU & KA
  UI --> SY
  ZU --> EI
```

* **Ein Fenster, ein UI-Thread** (STA, `CoInitializeEx(COINIT_APARTMENTTHREADED)`), Nachrichten-Schleife Win32.
* **Rückrufe von Windows** (`IMMNotificationClient`, `IAudioEndpointVolumeCallback`, `IAudioSessionNotification`, Geräteänderungen Kamera) kommen auf fremden Threads an und werden nur per `PostMessageW` an den UI-Thread weitergereicht (keine Sperren im UI).
* **Pegelanzeige** per Zeitgeber 30 Hz (`SetTimer`), nur wenn das Fenster sichtbar ist.
* **Vorschau** in eigenem Thread (MTA): `IMFSourceReader::ReadSample` synchron, letztes Bild in Doppelpuffer, UI zeichnet per `WM_PAINT`; Vorschau stoppt bei minimiertem Fenster und gibt die Kamera frei (Kamera-LED aus).
* **Fehler**: jeder Windows-Aufruf liefert `windows::core::Result`; Fehler erscheinen als Hinweiszeile im betroffenen Bereich, nie als Absturz.

## 2.4 Portabler Betrieb

* Einstellungen von somika selbst (Fenstergröße, gewählte Kamera, Sprache, Vorschau an/aus): `somika.ini` **neben der exe**, wenn das Verzeichnis beschreibbar ist (USB-Stick), sonst `%APPDATA%\somika\somika.ini`. Format INI, eigener Leser (~100 Zeilen), keine Bibliothek. **Umsetzung (0.0.14):** `src/einstellungen.rs`; Abschnitt `[fenster]` mit `monitor` (Geräteschnittstelle des Monitors), `anzeige` (`\\.\DISPLAYn`), `x`, `y` (relativ zur Arbeitsfläche dieses Monitors), `breite`, `hoehe` (Pixel), `dpi` (Skalierung beim Speichern), `maximiert`. Geschrieben beim Schließen über eine Zwischendatei (`somika.ini.neu`, dann umbenennen), damit nie eine halbe Datei entsteht. Zahlen außerhalb fester Bereiche, Steuerzeichen, Dateien über 64 KiB werden ignoriert. `somika einstellungen` zeigt Ort und Inhalt, `somika einstellungen zuruecksetzen` löscht die Datei.
* **Nur von einem lokalen Laufwerk** (Festplatte, USB-Stick). Von einer Netzwerkfreigabe (`\\server\…`) oder einem verbundenen Netzlaufwerk gestartet, öffnet Windows für somika keine Kamera: Das Öffnen scheitert mit `0x80070490` (Element nicht gefunden), somika erscheint nicht einmal unter Einstellungen › Datenschutz und Sicherheit › Kamera › Letzte Aktivität; die Windows-Kamera-App funktioniert dabei (Befund W-43 auf dem zweiten PC, 21.12.2026). Audio funktioniert auch vom Netz. Ab 0.3.5 erkennt somika den Start vom Netz (`vorschau::ort`, `system::vom_netz` mit `GetDriveTypeW`) und schreibt bei diesem Fehler „Vom Netz gestartet: keine Kamera. somika auf diesen PC kopieren.“ in die Hinweiszeile (ganzer Text im Tooltip). Eine Umgehung (z. B. sich selbst nach `%LOCALAPPDATA%` kopieren) baut somika bewusst nicht: Sie würde Dateien auf dem PC hinterlassen und eine Kopie unbekannter Herkunft starten.
* Kein Eintrag in Autostart, Uninstall, Dateizuordnungen. Löschen der exe (und ggf. `%APPDATA%\somika`) entfernt alles (CRA Anhang II 8 d).
* Manifest eingebettet: `asInvoker`, `PerMonitorV2`, Common Controls 6, `longPathAware`, UTF-8-Codepage, `supportedOS` Windows 10/11 (gleiche GUID; Windows 11 hat keine eigene), dazu Prüfung beim Start: Build < 26100 → Hinweis „somika braucht Windows 11 24H2 oder neuer“ und Ende. **Umsetzung (0.0.13):** Datei `res/somika.exe.manifest`; `build.rs` übergibt sie dem Microsoft-Linker (`/MANIFEST:EMBED /MANIFESTINPUT:`), also ohne Ressourcen-Compiler und ohne zusätzliche Bibliothek. Die CI prüft, dass das Manifest in der exe steckt. **Versionsressource (0.0.20):** `build.rs` erzeugt mit `src/versionsressource.rs` eine `.res`-Datei (`VS_VERSIONINFO`, Sprache Deutsch) und übergibt sie ebenfalls dem Linker; kein Ressourcen-Compiler nötig.
* **Fensterprogramm** (`windows_subsystem = "windows"`, ab 0.0.13): Doppelklick öffnet nur das Fenster, keine Konsole. Die Befehle der Kommandozeile (`probe`, `standard` …) hängen sich an die Konsole des Aufrufers an (`AttachConsole`); in PowerShell `| Out-Host` anhängen, damit PowerShell auf das Ende wartet.
* **Threads:** Das Fenster läuft im Haupt-Thread mit COM im Single-Thread-Apartment; die Kommandozeile im Multi-Thread-Apartment wie bisher.
* Sprachen: Deutsch und Englisch als Zeichenketten-Tabellen im Programm; Auswahl nach `GetUserDefaultUILanguage`.

## 2.5 Mindestanforderungen

**Windows 11 24H2 (Build 26100) oder neuer**, x64 oder ARM64 (Vorgabe Hersteller, 16.12.2026: für Windows 10 wird keine Software bereitgestellt). Damit sind alle genutzten Schnittstellen vorhanden (Standard für alle Apps über den Frame Server, erweiterte Kamerasteuerungen, Audioeffekte je Strom). Windows Studio Effects gibt es nur auf Geräten mit NPU (Copilot+ PCs); ohne NPU blendet somika diesen Bereich aus.

## 2.6 Bau und Lieferkette

* `cargo build --release --target x86_64-pc-windows-msvc` bzw. `aarch64-pc-windows-msvc`, Profil: `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.
* Reproduzierbar: `Cargo.lock` eingecheckt, `--locked`, feste Rust-Version in `rust-toolchain.toml`, `SOURCE_DATE_EPOCH`.
* CI auf GitHub Actions (`windows-2025`): Format, Clippy, Tests, `cargo deny` (Lizenzen, RustSec), SBOM (CycloneDX 1.6 mit `cargo-cyclonedx`), eingebettete Abhängigkeitsliste (`cargo auditable`), `SHA256SUMS`.
* Signatur: Authenticode mit Zertifikat von PPC (Frage F-05), Zeitstempel RFC 3161.
