# 4 Implementierungsplan

Stand 0.0.1 (16.12.2026). Jeder Meilenstein endet mit einer Version, einem Tag, einem Sicherheitsbericht und einer Sicherung (Google Drive + PPC-Seal). Aufwand in Personentagen (PT) für einen Entwickler mit KI-Unterstützung.

```mermaid
gantt
  dateFormat YYYY-MM-DD
  title somika bis 1.0.0
  section Grundlage
  M0 Vorversuch APIs (0.0.x)        :m0, 2027-01-04, 5d
  M1 Gerüst + Ausgabe (0.1.0)        :m1, after m0, 8d
  section Funktionen
  M2 Eingabe + Mixer (0.2.0)         :m2, after m1, 6d
  M3 Kamera Vorschau + Regler (0.3.0):m3, after m2, 8d
  M4 Kamera erweitert + Admin (0.4.0):m4, after m3, 6d
  section Abschluss
  M5 Feinschliff, Bedienungshilfen (0.5.0) :m5, after m4, 5d
  M6 Release-Kandidat, CRA-Abnahme (1.0.0) :m6, after m5, 5d
```

## M0 Vorversuch (0.0.2 bis 0.0.x, 5 PT)

Ziel: alle mit „prüfen in M0“ markierten Punkte aus [01-windows-analyse.md](01-windows-analyse.md) auf echten Geräten bestätigen.

| Nr. | Aufgabe | Abnahme |
|---|---|---|
| M0-1 | Rust-Projekt, `windows`-Features festlegen, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, CI `windows-2025` | CI grün, exe < 500 kB |
| M0-2 | Kommandozeilen-Probe `somika --probe`: listet Audio-Endpunkte, Standardgeräte, Lautstärken, Formate, Kameras, ProcAmp-Bereiche, erweiterte Steuerungen | Ausgabe auf 2 Rechnern: Windows 11 x64 ohne NPU und **WOLFI-W1226** (Copilot+ PC mit Windows Studio Effects) |
| M0-3 | `IPolicyConfig::SetDefaultEndpoint` und `SetDeviceFormat` auf Windows 11 24H2/25H2 | Standardgerät wechselt, Windows-Einstellungen zeigen es |
| M0-4 | `IMFCameraConfigurationManager`: Helligkeit als Standard speichern, Windows-Kamera-App übernimmt den Wert | Wert bleibt nach Neustart |
| M0-5 | Monoaudio und Ducking über Registry; nötiger Neustart des Audiomoduls? | dokumentiert |
| M0-6 | Ergebnis: Analyse aktualisiert, Entscheidungen eingetragen | Doku-Commit |

## M1 Gerüst und Ausgabe (0.1.0, 8 PT)

| Nr. | Aufgabe |
|---|---|
| M1-1 | Fenster, Manifest, DPI (`PerMonitorV2`), Layout-Engine nach [03-oberflaeche.md](03-oberflaeche.md), Systemschrift, Dunkelmodus, Hinweiszeile |
| M1-2 | `win/system`: COM-Hilfen (RAII), `ms-settings`-Sprünge, `somika.ini` |
| M1-3 | Ausgabe: Geräteliste, Standard setzen (Console/Communications), Lautstärke, Stumm, Balance, Format anzeigen, Testton |
| M1-4 | Änderungen von außen live übernehmen (`IMMNotificationClient`, `IAudioEndpointVolumeCallback`) |
| M1-5 | Tests: Layout-Berechnung (reine Funktionen, unter Linux und Windows testbar), INI-Leser, Wertumrechnung dB/Skalar |
| M1-6 | SBOM, Sicherheitsbericht, Release-Workflow mit `SHA256SUMS` |

## M2 Eingabe und Lautstärkemixer (0.2.0, 6 PT)

Eingabegerät, Eingangslautstärke, Pegelanzeige (eigener Capture-Strom, nur solange sichtbar), Mikrofonverstärkung (DeviceTopology), Format, „Mikrofon anhören“ (Loopback in eigenem Strom, mit Rückkopplungswarnung), Lautstärkemixer je App mit Programmsymbol, Ducking-Einstellung, Monoaudio.

## M3 Kamera: Vorschau und Regler (0.3.0, 8 PT)

Kameraliste mit Hot-Plug, Vorschau (Source Reader → RGB32 → GDI), Seitenverhältnis und Drehung, ProcAmp- und CameraControl-Regler mit Auto, „Weitere Regler“, Standardwert per Doppelklick, Freigabe der Kamera beim Minimieren, Fehlermeldungen (belegt, kein Zugriff → Link zu `ms-settings:privacy-webcam`).

## M4 Kamera erweitert und Administrator-Aktionen (0.4.0, 6 PT)

Windows Studio Effects (Hintergrund, Blickkontakt, Auto-Rahmen), Video-HDR, „Als Standard für alle Apps“ und „Zurücksetzen“ (Frame Server), Administrator-Aktionen per eigenem UAC-Aufruf (`--admin`): Gerät deaktivieren/aktivieren, Audioverbesserungen umschalten, Gerät umbenennen. Prüfung der Parameter im erhöhten Prozess (nur bekannte Aktionen, nur vorhandene Geräte-IDs).

## M5 Feinschliff (0.5.0, 5 PT)

Bedienungshilfen (UI Automation prüfen mit Accessibility Insights, Sprachausgabe), Hochkontrast, Tastatur, Englisch, Größen bei 100/150/200/300 %, Leistung (Start, CPU, Speicher), ARM64-Build, Authenticode-Signatur, Benutzerhandbuch.

## M6 Release-Kandidat und Abnahme (1.0.0, 5 PT)

Sicherheitsaudit nach [cra/03-grundlegende-anforderungen.md](../cra/03-grundlegende-anforderungen.md) mit Selbstangriff (bösartige Gerätenamen, fehlerhafte Treiberwerte, `--admin` mit manipulierten Argumenten, DLL-Suchpfad), Risikobewertung aktualisieren, technische Dokumentation (Anhang VII, freiwillig) vervollständigen, Einstufung „keine Geschäftstätigkeit“ bestätigen (sonst Konformitätserklärung und CE), Support-Zeitraum (5 Jahre) beginnt, Release mit SBOM und Prüfsummen, alles versiegelt.

## Risiken

| Risiko | Gegenmaßnahme |
|---|---|
| `IPolicyConfig` ändert sich in einem Windows-Update | Prüfung beim Start, sonst Funktion aus + Link zu Windows; Test in CI-Matrix mit aktuellen Windows-Images |
| Kameratreiber liefern falsche Bereiche oder hängen | Zeitlimit 2 s je Aufruf im Vorschau-Thread, Werte auf Bereich begrenzen |
| Virenscanner melden unsignierte portable exe | Authenticode-Signatur, Einreichung bei Microsoft Defender |
| Windows Studio Effects nur auf NPU-Geräten testbar | Testgerät **WOLFI-W1226** (Copilot+ PC) im Netz des Herstellers; Probe dort ausführen und Ausgabe ins Repository (`docs/m0/`) |
