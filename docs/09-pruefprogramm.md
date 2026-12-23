> **Deutsch** | [English](en/09-pruefprogramm.md)

# 9 Das Prüfprogramm `somika probe` (Vorversuch M0)

Stand 0.0.4 (16.12.2026). Erklärt, was das Prüfprogramm tut, wie der Code aufgebaut ist und wie man den Bericht liest.

## 9.1 Wozu?

Bevor die Oberfläche gebaut wird (ab 0.1.0), prüfen wir auf echten Rechnern, was Windows und die angeschlossenen Geräte wirklich können. Treiber unterscheiden sich stark: Die eine Kamera hat 15 Regler, die andere 3; manche Mikrofone erlauben 24 Bit, manche nicht. Der Bericht zeigt das schwarz auf weiß und entscheidet, welche Felder die Oberfläche anbietet.

## 9.2 Befehle

Ab 0.0.13 ist somika ein **Fensterprogramm**: `somika.exe` ohne Angaben (oder Doppelklick) öffnet das Fenster. Die Befehle unten funktionieren weiter; in **PowerShell** bitte `| Out-Host` anhängen, sonst wartet PowerShell nicht auf das Ende und die Ausgabe erscheint erst nach der Eingabeaufforderung, z. B. `.\somika.exe probe --datei bericht.md | Out-Host`.

| Befehl | Wirkung | ändert etwas? |
|---|---|---|
| `somika` (ohne Angaben) | Fenster öffnen | nur, was man im Fenster einstellt |
| `somika probe` | Bericht auf dem Bildschirm (Markdown) | nein |
| `somika probe --datei bericht.md` | Bericht in eine Datei (UTF-8) | nein |
| `somika standard <ID> [alle\|standard\|kommunikation]` | Standard-Audiogerät setzen (Test M0-3) | **ja**, wie in den Windows-Einstellungen |
| `somika kamera-standard` | Kameras mit Nummer und ihre gespeicherten „Standardwerte für alle Apps“ (Frame Server) | nein |
| `somika kamera-standard <nr> <regler> <wert>` | Regler als Standard für alle Apps speichern (Test M0-4); der Wert wird vorher gegen den Bereich der Kamera geprüft | **ja**, wie „Standard“ in den Windows-Kameraeinstellungen; zurück mit `… entfernen` |
| `somika kamera-standard <nr> <regler> entfernen` | gespeicherten Standardwert löschen | **ja** |
| `somika mono [an\|aus]` | Monoaudio anzeigen bzw. umschalten (Test M0-5) | mit `an`/`aus` **ja** (Registry des Benutzers) |
| `somika ducking [stumm\|80\|50\|nichts\|standard]` | „Kommunikationsaktivität“ anzeigen bzw. ändern (Test M0-5) | mit Wert **ja** (Registry des Benutzers); `standard` löscht den Wert |
| `somika einstellungen` | Ort und Inhalt von `somika.ini` (Fensterlage und Monitor) | nein |
| `somika einstellungen zuruecksetzen` | `somika.ini` löschen (Werkseinstellungen); vorher das Fenster schließen, sonst schreibt es sie beim Schließen neu | **ja** (nur die eigene Datei) |
| `somika version`, `somika hilfe` | Version, Hilfe | nein |

Regler-Namen für `kamera-standard`: `helligkeit`, `kontrast`, `farbton`, `saettigung`, `schaerfe`, `gamma`, `farbe`, `weissabgleich`, `gegenlicht`, `verstaerkung`, `netzfrequenz` (Bildregler) und `schwenken`, `neigen`, `drehen`, `zoom`, `belichtung`, `blende`, `fokus` (Kamerasteuerung). Umlaute dürfen auch geschrieben werden (`sättigung`). Die Kamera-Nummer zeigt `somika kamera-standard` ohne weitere Angaben.

**Wie das Speichern funktioniert (M0-4):** somika lädt mit `IMFCameraConfigurationManager::LoadDefaults` die gespeicherten Werte der Kamera, legt mit `GetOrAddControl` einen Eintrag für den Regler an (`KSPROPERTY_VIDEOPROCAMP_S` bzw. `KSPROPERTY_CAMERACONTROL_S`, Flag „manuell“), schreibt den Wert und speichert mit `SaveDefaults`. Der Frame Server von Windows setzt den Wert dann bei jeder App, die die Kamera öffnet. Vorbild ist das Microsoft-Beispiel `Windows-Camera/Samples/CameraSettingsExternalSettingsApp`. Es werden keine Administratorrechte gebraucht.

**Was beim Umschalten geändert wird (M0-5):** nur die zwei Werte `AccessibilityMonoMixState` und `UserDuckingPreference` unter `HKCU\Software\Microsoft\Multimedia\Audio`; andere Namen lehnt das Programm ab. Ob Windows die Änderung sofort übernimmt, ist genau die Frage des Vorversuchs.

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
| `src/main.rs` | Start (Fenster oder Kommandozeile), Prüfung der Windows-Version, Ablauf, Zeitangabe |
| `src/einstellungen.rs` | `somika.ini`: Leser und Schreiber, Fensterlage merken und wieder platzieren (Monitor wiederfinden, umrechnen, hineinschieben); unter Linux getestet |
| `src/farben.rs` | hell, dunkel oder Hochkontrast; dunkle Farben mit Kontrastprüfung; unter Linux getestet |
| `src/win/testton.rs` | Testton auf dem gewählten Gerät (eigener Thread, `IAudioClient`, gemeinsamer Modus) |
| `src/win/melder.rs` | Benachrichtigungen von Windows (Geräte, Standardgerät, Lautstärke) an das Fenster |
| `src/win/monitor.rs` | Monitore auflisten (Arbeitsfläche, Skalierung, Kennung) |
| `src/layout.rs` | Layout-Berechnung in DIP nach docs/03 (Spalten, Felder, Umrechnung DIP/Pixel); unter Linux getestet |
| `src/ausgabe.rs` | Prozent, Balance und Testton (Sinus, Umwandlung in das Geräteformat) für den Bereich Ausgabe; unter Linux getestet |
| `src/win/fenster.rs` | das Programmfenster (Win32, Common Controls 6, DPI je Monitor); Ausgabe und Eingabe als gemeinsamer Audio-Bereich |
| `src/pegel.rs` | Pegelanzeige: Segmente, Farbstufen, Abklingen; unter Linux getestet (ab 0.1.2) |
| `src/win/pegelmesser.rs` | Aufnahme-Strom für die Pegelanzeige, verwirft die Daten sofort (ab 0.1.2) |
| `src/verstaerkung.rs` | Mikrofonverstärkung: Knoten wählen, Regler ↔ dB, Anzeige; unter Linux getestet (ab 0.1.4) |
| `src/win/topologie.rs` | Audio-Topologie (DeviceTopology API) lesen, Verstärkung finden und setzen (ab 0.1.4) |
| `src/win/anhoeren.rs` | „Mikrofon anhören“: Aufnahme sofort auf dem Ausgabegerät wiedergeben, eigener Thread (ab 0.1.8) |
| `src/info.rs` | Texte und erlaubte Links des Dialogs „Über somika“; unter Linux getestet (ab 0.1.11) |
| `src/vorschau.rs` | Kamera-Vorschau: Format wählen, einpassen, Höhe, Zeilen kopieren, Fehlertexte, Statuszeile; unter Linux getestet (ab 0.2.1) |
| `src/win/vorschau.rs` | Kamera-Vorschau: eigener Thread mit Source Reader von Media Foundation (RGB32), neuestes Bild für das Fenster (ab 0.2.1) |
| `src/sprache.rs` | Sprache der Oberfläche (ab 0.4.5): Wahl nach somika.ini oder Anzeigesprache von Windows, `t` (Text in beiden Sprachen) und `f` (mit Werten); unter Linux getestet |
| `src/win/zugang.rs` | Bedienungshilfen (ab 0.4.4): Namen für Bildschirmleser (dynamische Annotation, `IAccPropServices`), Live-Region der Hinweiszeile |
| `src/win/fenster/grossbild.rs` | großes Kamerafenster (ab 0.4.2): malt das Bild der Vorschau groß, Vollbild, Spiegeln, Raster, Vordergrund |
| `src/regler.rs` | Kamera-Regler im Fenster: welche (Haupt- und weitere Regler), Art (Regler, Schalter, Auswahl), Prüfung der Treiberwerte, Schieberegler ↔ Wert, Anzeige mit Einheit, Sperre Schwenken/Neigen; unter Linux getestet (ab 0.2.3, erweitert 0.2.4) |
| `src/admin.rs` | Administrator-Aufruf `somika --admin` (ab 0.3.4, R-03): feste Aktionsliste, Angaben lesen und prüfen, Kommandozeile bauen, Ergebnis deuten (reine Rechnung, getestet) |
| `src/eingabe.rs` | Eingabefenster „Umbenennen“ (ab 0.3.10): Vorlage für `DialogBoxIndirectParamW` und Prüfung des Namens (reine Rechnung, getestet) |
| `src/protokoll.rs` | Protokoll der Aktionen, die Windows für alle Benutzer ändern (ab 0.4.0, cra/03 A-12): `somika-protokoll.txt`, abschaltbar (getestet) |
| `src/win/admin.rs` | Administrator-Aufruf: aus dem Fenster mit UAC-Abfrage starten (`ShellExecuteExW` mit `runas`, eigene exe), im erhöhten Prozess die eine Aktion ausführen |
| `src/mixer.rs` | Lautstärkemixer: Sitzungen zu Apps zusammenfassen, benennen, ordnen; unter Linux getestet (ab 0.1.9) |
| `.github/workflows/release.yml`, `ci/sicherheitsbericht.sh` | Release mit Tag, exe, `SHA256SUMS`, Sicherheitsbericht (ab 0.0.19) |
| `.github/workflows/rustsec.yml` | `cargo deny` wöchentlich gegen die aktuelle RustSec-Datenbank (ab 0.1.0) |
| `sicherheit/audits/` | Sicherheitsaudit je Meilenstein (ab 0.1.0) |
| `build.rs`, `res/somika.exe.manifest` | Manifest und Versionsressource in die exe einbetten; Nicht-System-DLLs verzögert laden (`/DELAYLOAD`, `/DEPENDENTLOADFLAG`, ab 0.3.11) |
| `ci/importe.py` | prüft die Import-Tabelle der exe (DLL-Planting, Audit M4-B1) |
| `src/versionsressource.rs` | Versionsressource (`VS_VERSIONINFO`, `.res`-Datei) erzeugen; unter Linux getestet |
| `src/steuerung.rs` | Namen und Werte der Schreibversuche (Kamera-Regler, Ducking-Stufen); ohne Windows-Code, unter Linux getestet |
| `src/bericht.rs` | Daten des Berichts und Ausgabe als Markdown; ohne Windows-Code, daher auch unter Linux getestet (Prozent, Balance, Formattext, Absichern von Gerätenamen für Tabellen) |
| `src/win/mod.rs` | Fehlertexte von Windows |
| `src/win/com.rs` | COM und Media Foundation starten/beenden, Zeichenketten von Windows übernehmen und freigeben |
| `src/win/system.rs` | DLL-Suchpfad, Windows-Version, Registry (lesen; schreiben nur Monoaudio und Ducking), Datenschutz-Freigaben |
| `src/win/audio.rs` | Audio-Endpunkte, Lautstärke, Formate, Lautstärkemixer (Bericht; ab 0.1.9 auch `Mixer` für das Fenster: lesen und setzen je App) |
| `src/win/policy_config.rs` | die nicht dokumentierte Schnittstelle `IPolicyConfig` (Standardgerät, Format) |
| `src/win/kamera.rs` | Kameras und ihre Regler; Standardwerte für alle Apps lesen, setzen, entfernen; Kameraliste (Name, symbolischer Link) für das Fenster (ab 0.2.1); `Steuer`: Regler einer geöffneten Kamera lesen und setzen (ab 0.2.3) |

Regeln: `unsafe` steht nur unter `src/win/`, jede Stelle mit einem Kommentar `SICHER:`, warum der Aufruf korrekt ist. Werte von Treibern werden nie ungeprüft in Tabellen geschrieben (`bericht::zelle`). Alle Ressourcen von Windows werden über Rust-Werte mit automatischer Freigabe gehalten oder direkt nach Gebrauch freigegeben.
