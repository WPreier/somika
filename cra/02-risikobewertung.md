# 02 Cybersicherheits-Risikobewertung (Art. 13 Abs. 2)

Stand 0.0.1 (Planung). Wird mit jedem Meilenstein fortgeschrieben und vor 1.0.0 vollständig geprüft. Methode: Bestandsaufnahme der Werte, Angriffsflächen nach STRIDE, Bewertung Eintritt × Auswirkung (je 1–3), Maßnahmen mit Bezug auf Anhang I.

## Zweck und Einsatzumgebung

Einzelplatz-PC (privat, Büro), Benutzer ohne Administratorrechte, Windows 11 24H2 oder neuer, angeschlossene Lautsprecher/Headsets/Mikrofone/Kameras. Vorhersehbare Fehlanwendung: Start aus unsicherem Download-Ordner, Start als Administrator, Einsatz in Mehrbenutzerumgebung (Terminalserver).

## Werte

| Wert | Schutzziel |
|---|---|
| Kamerabild, Mikrofonsignal | Vertraulichkeit (Privatsphäre) |
| Geräteeinstellungen (Standardgerät, Lautstärke, Kamerawerte) | Integrität, Verfügbarkeit (Besprechung funktioniert) |
| Integrität des Systems (Administrator-Aktionen) | Integrität |
| somika.exe selbst | Integrität, Echtheit |

## Bedrohungen und Maßnahmen

| Nr. | Bedrohung (STRIDE) | E × A | Maßnahme | Anhang I |
|---|---|---|---|---|
| R-01 | Manipulierte exe beim Download (Spoofing/Tampering) | 2 × 3 | Authenticode-Signatur, `SHA256SUMS` am Release, Hashes versiegelt bei PPC-Seal, Bezug nur über GitHub-Releases | I 2 f, II 7 |
| R-02 | DLL-Planting im Programmordner (portable!) | 2 × 3 | `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` als erster Aufruf, Linker `/DEPENDENTLOADFLAG:0x800`, nur Systembibliotheken, Delay-Load nur aus System32 | I 2 j |
| R-03 | Rechteausweitung über `--admin`-Aufruf (Elevation of Privilege) | 1 × 3 | erhöhter Prozess akzeptiert nur feste Aktionsliste, prüft Geräte-ID gegen aktuelle Enumeration, keine Pfade/Befehle als Parameter, keine Ausführung fremder Programme, beendet sich nach der Aktion | I 2 d, j |
| R-04 | Heimliches Einschalten von Kamera/Mikrofon (Information Disclosure) | 1 × 3 | Vorschau und Pegel nur bei sichtbarem Fenster und auf Nutzeraktion, Kamera-LED/Windows-Datenschutzanzeige bleiben unberührt, keine Aufzeichnung, kein Speichern von Bildern/Ton, kein Netzwerk. **Umgesetzt 0.1.2 (Pegel):** Aufnahme-Strom nur, solange das Fenster nicht minimiert ist; als Nutzeraktion gilt das Öffnen des Fensters (wie in den Windows-Einstellungen), so entschieden vom Hersteller am 20.12.2026 (F-14); Daten werden ungelesen verworfen (`src/win/pegelmesser.rs`); die Datenschutzanzeige von Windows zeigt somika; Sperre „Desktop-Apps“ wird beachtet und gemeldet. **Umgesetzt 0.1.8 (Mikrofon anhören):** nur auf Klick, endet beim Minimieren und bei Gerätewechsel, Ton geht nur vom Mikrofon zum gewählten Ausgabegerät, nichts wird gespeichert; Rückfrage vor Lautsprechern wegen Rückkopplung (Schutz des Gehörs und der Geräte). **Umgesetzt 0.2.1 (Kamera-Vorschau):** Bilder nur, solange das Fenster nicht minimiert ist (wie der Pegel, F-14; Rückfrage F-15), anhalten jederzeit mit einem Knopf; beim Minimieren, Anhalten, Kamerawechsel und Schließen wird die Kamera freigegeben; Bilder liegen nur im Arbeitsspeicher (immer nur das neueste) und werden nie gespeichert oder weitergegeben; Kamera-LED und Datenschutzanzeige von Windows bleiben unberührt; Sperre „Desktop-Apps“ wird beachtet und gemeldet (`src/win/vorschau.rs`). **Ergänzt 0.2.7:** Eine Wache beendet die Kamera-Quelle sofort beim Anhalten, Minimieren oder Schließen, auch wenn der Treiber gerade kein Bild liefert, und nach 10 s (Start) bzw. 5 s ohne Bild; die Kamera bleibt so nie unbemerkt belegt | I 2 e, g |
| R-05 | Absturz/Speicherfehler durch bösartige oder fehlerhafte Treiberwerte, Gerätenamen (Tampering/DoS) | 2 × 2 | Rust (Speichersicherheit), `unsafe` nur in `win/`, Werte auf `GetRange` begrenzen, Längen prüfen, Fuzz-Tests der Umrechnungen, Zeitlimits. **Umgesetzt 0.2.1/0.2.2 (Vorschau):** Bildgröße und Zeilenabstand werden gegen den gemeldeten Speicher geprüft, bevor kopiert wird (`vorschau::zeilen_kopieren`, `zeilen_ab`, getestet). **Umgesetzt 0.2.3 (Regler):** ohne sinnvollen Bereich kein Regler, höchstens 10 000 Stellungen, Werte immer in den Bereich gezwungen, Rechnung ohne Überlauf (`src/regler.rs`, getestet). Offen: Zeitlimit, wenn ein Kameratreiber gar keine Bilder mehr liefert (die Kamera bleibt dann bis zum Schließen belegt; M3-4) | I 2 h, i |
| R-06 | Nicht dokumentierte Schnittstelle `IPolicyConfig` verhält sich nach Windows-Update anders (DoS/Integrität) | 2 × 2 | Prüfung beim Start, Funktion sonst aus, Fehler verständlich melden | I 2 h |
| R-07 | Manipulierte `somika.ini` (Tampering) | 2 × 1 | nur Darstellungswerte, strenge Prüfung, unbekannte Schlüssel ignorieren, kein Pfad/Befehl aus der INI. **Umgesetzt 0.0.14:** höchstens 64 KiB, Zahlen nur in festen Bereichen, Namen nur Buchstaben/Ziffern, Werte ohne Steuerzeichen, höchstens 512 Zeichen; schlimmstenfalls öffnet sich das Fenster an anderer Stelle (immer ganz auf einem vorhandenen Monitor); Tests in `src/einstellungen.rs` | I 2 f |
| R-08 | Verwundbare Abhängigkeit (`windows-rs`) oder Rust-Toolchain | 1 × 2 | nur eine Abhängigkeit, `cargo deny`/RustSec in CI und wöchentlich, SBOM | II 1, 2 |
| R-09 | Fehlende Updates beim Nutzer (portable ohne Updater) | 2 × 2 | Versionsangabe im Programm mit Link zu Releases, Sicherheitshinweise auf GitHub (Advisories, CSAF), Nutzerinformation | I 2 c, II 8 |
| R-10 | Repository- oder CI-Kompromittierung (Lieferkette) | 1 × 3 | Zwei-Faktor, geschützter `main` (nur Hersteller), Actions mit fester Commit-ID, Geheimnissuche, reproduzierbarer Bau | II 7 |
| R-11 | Funktion **Windows Studio Effects** nie auf echter Hardware geprüft (kein Testgerät, F-11, 17.12.2026): falsche Werte könnten Effekte unerwartet ein- oder ausschalten (Integrität, Datenschutz bei Hintergrund-Weichzeichnen) | 2 × 1 | Bereich nur anzeigen, wenn die Kamera die Steuerung meldet (`GetCapabilities`); nur Werte setzen, die die Fähigkeiten erlauben; Zustand nach dem Setzen erneut lesen und anzeigen; Kennzeichnung „nicht auf echter Hardware geprüft“ in Release-Notes und Handbuch; Rückmeldungen über Issues | I 2 (a), I 2 (f) |
| R-12 | Ungewollte Änderung von Windows-Einstellungen anderer Bereiche (Tampering): Monoaudio und „Bei Anrufen“ (Ducking) liegen in der Registry des Benutzers | 1 × 1 | nur zwei feste Werte unter `HKCU\Software\Microsoft\Multimedia\Audio` (`AccessibilityMonoMixState`, `UserDuckingPreference`), andere Namen lehnt `audio_zahl_setzen` ab; nur auf Nutzeraktion; keine Administratorrechte; der Wert steht sichtbar im Fenster und lässt sich dort oder in Windows zurückstellen; Ducking nur mit den vier Werten der Systemsteuerung (0 bis 3). **Umgesetzt 0.1.10** (Fenster; Befehle `mono` und `ducking` seit 0.0.9). **Ergänzt 0.3.1 (Kamera-Standardwerte für alle Apps):** nur auf Klick, nur für die gewählte Kamera, nur die Regler, die sie meldet, Werte im Bereich des Treibers; über die dokumentierte Schnittstelle des Frame Servers (`IMFCameraConfigurationManager`), ohne Administratorrechte; „↺“ mit Rückfrage stellt alles zurück | I 2 f |

## Restrisiko

Nach Maßnahmen: alle Risiken ≤ 2 (niedrig). Nicht von somika beherrschbar: Schwachstellen in Windows, Treibern, Kamera-Firmware; der Hersteller meldet erkannte Probleme an den jeweiligen Hersteller (Art. 13 Abs. 6).
