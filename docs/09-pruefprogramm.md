# 9 Das Prüfprogramm `somika probe` (Vorversuch M0)

Stand 0.0.4 (16.12.2026). Erklärt, was das Prüfprogramm tut, wie der Code aufgebaut ist und wie man den Bericht liest.

## 9.1 Wozu?

Bevor die Oberfläche gebaut wird (ab 0.1.0), prüfen wir auf echten Rechnern, was Windows und die angeschlossenen Geräte wirklich können. Treiber unterscheiden sich stark: Die eine Kamera hat 15 Regler, die andere 3; manche Mikrofone erlauben 24 Bit, manche nicht. Der Bericht zeigt das schwarz auf weiß und entscheidet, welche Felder die Oberfläche anbietet.

## 9.2 Befehle

| Befehl | Wirkung | ändert etwas? |
|---|---|---|
| `somika probe` | Bericht auf dem Bildschirm (Markdown) | nein |
| `somika probe --datei bericht.md` | Bericht in eine Datei (UTF-8) | nein |
| `somika standard <ID> [alle\|standard\|kommunikation]` | Standard-Audiogerät setzen (Test M0-3) | **ja**, wie in den Windows-Einstellungen |
| `somika version`, `somika hilfe` | Version, Hilfe | nein |

Das Programm prüft beim Start, dass Windows 11 24H2 (Build 26100) oder neuer läuft, und lädt Systembibliotheken nur aus `System32` (Schutz gegen untergeschobene DLLs, Risikobewertung R-02).

## 9.3 Was im Bericht steht

| Abschnitt | Inhalt | Woher (Windows-Schnittstelle) |
|---|---|---|
| **System** | Windows-Version und Build, Architektur (x64/ARM64), ob Kamera-Standardwerte für alle Apps möglich sind, ob `IPolicyConfig` funktioniert, Datenschutz-Freigaben für Kamera und Mikrofon, Registry-Werte für Ducking und Monoaudio | Registry `HKLM\…\Windows NT\CurrentVersion`, `IMFCameraConfigurationManager` (ab 0.0.5 über `CoCreateInstance`; 0.0.4 suchte fälschlich eine Funktion in `mfsensorgroup.dll`), `IPolicyConfig`, Registry `ConsentStore`, `HKCU\…\Multimedia\Audio` |
| **Audio › Ausgabe / Eingabe** | je Gerät: Name, ID, Zustand, ob Standard bzw. Kommunikation, Lautstärke, Stumm, Kanäle mit Balance, dB-Bereich, Format aus den Einstellungen, Mischformat, Format über `IPolicyConfig`, Audioverbesserungen an/aus | `IMMDeviceEnumerator`, `IMMDevice`, Property Store, `IAudioEndpointVolume`, `IAudioClient`, `IPolicyConfig` |
| **Lautstärkemixer** (nur beim Standard-Ausgabegerät) | je Programm: Prozess-Nr., Name (Anzeigename, sonst ab 0.0.5 Name der exe), Zustand, Lautstärke, Stumm | `IAudioSessionManager2`, `IAudioSessionControl2`, `ISimpleAudioVolume`, `OpenProcess` (nur Leserechte) + `QueryFullProcessImageNameW` |
| **Kameras** | je Kamera: Name, Geräte-Link, Bildregler (Helligkeit, Kontrast …) mit Min/Max/Schritt/Standard/aktuellem Wert/Auto, Kamerasteuerung (Belichtung, Fokus, Zoom …), erweiterte Steuerungen (Hintergrund, Blickkontakt, Auto-Rahmen, HDR) mit Fähigkeiten und aktuellem Zustand als Bitmaske, ab 0.0.5 Anzahl der gespeicherten Frame-Server-Standardwerte | `MFEnumDeviceSources`, `IMFMediaSource`, `IAMVideoProcAmp`, `IAMCameraControl`, `IMFExtendedCameraController`, `IMFCameraConfigurationManager::LoadDefaults` (nur lesen) |

**Lesehilfe für die erweiterten Steuerungen:** „Fähigkeiten“ ist eine Bitmaske dessen, was die Kamera kann; „aktuell“ was eingeschaltet ist. Steht dort ein Fehler wie „Element nicht gefunden“, kann die Kamera diese Steuerung nicht (typisch ohne NPU). Werte bei Hintergrund, Blickkontakt und Auto-Rahmen gibt es nur bei Kameras mit Windows Studio Effects (Kamera über die NPU eines Copilot+ PC). Eine USB-Kamera wie die Logitech C920 auf WOLFI-W1126 meldet hier überall „Element nicht gefunden“; das ist richtig so.

**Netzfrequenz:** Bei USB-Kameras (UVC) heißt der Wert 1 = 50 Hz und 2 = 60 Hz (0 = aus, 3 = automatisch, falls die Kamera es kann).

Ein Wert mit „–“ und Text in Klammern heißt: konnte nicht gelesen werden, mit dem Grund von Windows (z. B. „Gerät nicht aktiv“). „nicht gesetzt“ bei Registry-Werten heißt: Windows nutzt den Standard (z. B. Ducking: andere Töne um 80 % dämpfen; Monoaudio: aus).

**`IPolicyConfig`** wird in drei Stufen gemeldet (ab 0.0.4): „vorhanden und funktionsfähig“ (Format des Standardgeräts gelesen), „vorhanden (nicht geprüft: kein Standard-Ausgabegerät)“, oder „fehlt“ mit Grund.

## 9.4 Aufbau des Codes

| Datei | Inhalt |
|---|---|
| `src/main.rs` | Kommandozeile, Prüfung der Windows-Version, Ablauf, Zeitangabe |
| `src/bericht.rs` | Daten des Berichts und Ausgabe als Markdown; ohne Windows-Code, daher auch unter Linux getestet (Prozent, Balance, Formattext, Absichern von Gerätenamen für Tabellen) |
| `src/win/mod.rs` | Fehlertexte von Windows |
| `src/win/com.rs` | COM und Media Foundation starten/beenden, Zeichenketten von Windows übernehmen und freigeben |
| `src/win/system.rs` | DLL-Suchpfad, Windows-Version, Registry, Datenschutz-Freigaben |
| `src/win/audio.rs` | Audio-Endpunkte, Lautstärke, Formate, Lautstärkemixer |
| `src/win/policy_config.rs` | die nicht dokumentierte Schnittstelle `IPolicyConfig` (Standardgerät, Format) |
| `src/win/kamera.rs` | Kameras und ihre Regler |

Regeln: `unsafe` steht nur unter `src/win/`, jede Stelle mit einem Kommentar `SICHER:`, warum der Aufruf korrekt ist. Werte von Treibern werden nie ungeprüft in Tabellen geschrieben (`bericht::zelle`). Alle Ressourcen von Windows werden über Rust-Werte mit automatischer Freigabe gehalten oder direkt nach Gebrauch freigegeben.
