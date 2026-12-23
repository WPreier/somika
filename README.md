> **Deutsch** | [English](README.en.md)

# somika

**Version 0.4.6 · portable Windows-App · Apache-2.0 (Code und Dokumentation)**

**So**und, **Mi**krofon, **Ka**mera: Ein kleines Programm, das Lautsprecher/Kopfhörer, Mikrofon und Kamera unter **Windows 11** (ab 24H2) **auf einer einzigen Seite** zeigt und die wichtigsten Einstellungen der Windows-Dialoge „Einstellungen › System › Sound“ und „Einstellungen › Bluetooth & Geräte › Kameras“ zusammenführt. Eine einzelne `somika.exe`, ohne Installation, ohne Laufzeit (.NET, VC++-Redistributable, WebView2), ohne Netzwerkzugriff.

Hersteller: **Wolfgang Preier**, Penguin Power Communication (PPC), Sportplatzgasse 3, 7441 Pilgersdorf, Österreich · <https://www.ppc.at> · [preier@ppc.at](mailto:preier@ppc.at) (siehe [NOTICE](NOTICE)). Mitautor: Claude (Anthropic).

## In English

See [README.en.md](README.en.md) for the full English README and complete English documentation (`docs/en/`, `cra/en/`, `sicherheit/en/audits/`, `CHANGELOG.en.md`, `SECURITY.en.md`, `CONTRIBUTING.en.md`). From version **0.4.6**, somika includes **34 Latin-script languages** built directly into `somika.exe` with automatic Windows display language detection, **English as fallback**, and an in-app language picker in the footer.

## Stand 0.4.6

Vorversuch **M0** abgeschlossen (17.12.2026): Das Prüfprogramm `somika probe` liest unter Windows 11 alle Audio-Geräte, Kameras und die verfügbaren Windows-Schnittstellen und schreibt einen Bericht; `somika standard <id>` testet das Setzen des Standardgeräts, `somika kamera-standard`, `somika mono` und `somika ducking` die Schreibversuche M0-4 und M0-5. **M1 abgeschlossen (19.12.2026, Version 0.1.0):** `somika.exe` ohne Angaben öffnet ein Fenster mit dem Bereich **Ausgabe**: Gerät wählen und als Standard setzen, Lautstärke, Stumm, Balance, Format, Testton. Das Fenster merkt sich Lage, Größe und Monitor (`somika.ini`), folgt Änderungen in Windows sofort, ist mit der Tastatur bedienbar und folgt Dunkelmodus und Hochkontrast. Alles auf WOLFI-W1126 geprüft ([docs/m1](docs/m1/README.md)); Sicherheitsaudit unter [sicherheit/audits](sicherheit/audits/2026-12-19.md). **Herunterladen:** [Releases](https://github.com/WPreier/somika/releases) (exe für x64 und ARM64, `SHA256SUMS`, Sicherheitsbericht; ohne Anmeldung, das Repository ist öffentlich). Die exe ist noch nicht signiert; Windows SmartScreen warnt deshalb beim ersten Start. **M2 begonnen (0.1.2):** Bereich **Eingabe** mit Mikrofon-Auswahl, Lautstärke, Stumm, Pegelanzeige, Mikrofonverstärkung (0.1.4) und „Mikrofon anhören“ (0.1.8), dazu der **Lautstärkemixer** je App (0.1.9), **Monoaudio** und **Bei Anrufen** (Ducking, 0.1.10), **Über somika** (F1) und **Zurücksetzen** (0.1.11) (Testanleitung in [docs/04](docs/04-implementierungsplan.md)). **M2 abgeschlossen (20.12.2026, Version 0.2.0):** alles auf WOLFI-W1126 geprüft ([docs/m2](docs/m2/README.md)), Sicherheitsaudit unter [sicherheit/audits](sicherheit/audits/2026-12-20.md). **M3 begonnen (0.2.1):** Bereich **Kamera** mit Auswahl und Live-Vorschau; die Vorschau endet beim Minimieren und gibt die Kamera frei (Testanleitung W-38 in [docs/04](docs/04-implementierungsplan.md); 0.2.2 dreht das Bild richtig herum, auf WOLFI-W1126 bestanden), dazu ab 0.2.3 die **Kamera-Regler** Helligkeit, Kontrast, Weißabgleich, Belichtung und Fokus mit „Auto“ (0.2.3, auf WOLFI-W1126 bestanden) und ab 0.2.5 **Weitere Regler** zum Aufklappen: Sättigung, Schärfe, Gegenlicht, Netzfrequenz, Zoom und mehr (0.2.5, Regler auf WOLFI-W1126 bestanden; 0.2.6 behebt die zerstörte Darstellung beim Ändern der Fensterhöhe, auf WOLFI-W1126 bestanden); ab 0.2.7 dreht die Vorschau Bilder gedrehter Kameras aufrecht und gibt eine Kamera, die keine Bilder liefert, nach 10 s (beim Start) bzw. 5 s frei (Test W-41); 0.2.8 gibt Schwenken und Neigen auch ohne Zoom frei (Kameras mit Motor wie die OBSBOT Tiny 2, auf WOLFI-W1126 bestanden). **M3 abgeschlossen (21.12.2026, Version 0.3.0):** alles auf WOLFI-W1126 mit C920 und OBSBOT Tiny 2 geprüft ([docs/m3](docs/m3/README.md)), Sicherheitsaudit unter [sicherheit/audits](sicherheit/audits/2026-12-21.md). **M4 begonnen (0.3.1):** Knopf **„Für alle Apps speichern“** speichert die Kamerawerte wie die Windows-Einstellungen für jede App, **„↺“** entfernt sie wieder; ab 0.3.2 speichert somika jeden Wert einzeln und nennt die, die Windows nicht annimmt; Windows speichert diese Werte nur mit Administratorrechten (Befund W-42b); ab 0.3.4 fragen beide Knöpfe (mit Schild-Symbol) per UAC nach und starten nur diese eine Aktion erhöht (`somika --admin`, Test W-42c). **Wichtig:** Von einer Netzwerkfreigabe oder einem Netzlaufwerk gestartet, öffnet Windows für somika keine Kamera (Befund W-43); ab 0.3.5 sagt somika das in der Hinweiszeile. somika deshalb auf den PC kopieren (USB-Stick geht). Ab 0.3.6 zeigt somika unter „Weitere Regler“ auch **Video-HDR** und die **Windows Studio Effects** Auto-Rahmen, Hintergrund und Blickkontakt, aber nur, wenn die Kamera sie meldet (Studio Effects nicht auf echter Hardware geprüft, R-11). Ab 0.3.7 lässt sich ein **Audiogerät deaktivieren und wieder aktivieren**: Rechtsklick auf die Geräteauswahl von Ausgabe oder Eingabe (UAC-Abfrage nur, wenn Windows Administratorrechte verlangt); ab 0.3.8 im selben Menü auch **Audioverbesserungen** ein/aus (ab 0.3.9 so gespeichert, dass Windows es übernimmt, W-46) und ab 0.3.10 **Umbenennen …** (W-47 bestanden). 0.3.11 schließt eine Lücke aus dem Sicherheitsaudit M4: Windows lädt keine fremden DLLs mehr aus dem Ordner von somika (M4-B1, W-48 bestanden, Security Advisory [GHSA-gxph-9qw3-hvg2](https://github.com/WPreier/somika/security/advisories/GHSA-gxph-9qw3-hvg2); **wer 0.3.10 oder älter nutzt, bitte auf die neueste Version wechseln**). **M4 abgeschlossen (21.12.2026, Version 0.4.0):** alles auf WOLFI-W1126 geprüft ([docs/m4](docs/m4/README.md)), Sicherheitsaudit unter [sicherheit/audits](sicherheit/audits/2026-12-21-m4.md); neu in 0.4.0: jede Aktion, die Windows für alle Benutzer ändert, steht in `somika-protokoll.txt` neben `somika.ini` (abschaltbar mit `[protokoll] an=0`). **M5 begonnen (0.4.2):** Knopf **„⤢ Groß“** (oder F11, oder Doppelklick auf die Vorschau) zeigt das Kamerabild groß in einem eigenen Fenster, auch auf einem zweiten Monitor, mit Vollbild (F11, Doppelklick), Spiegeln, Drittel-Raster und „Immer im Vordergrund“ (Rechtsklick); die Kamera ist dabei nur einmal offen (W-49 bestanden). Ab 0.4.3 **blättert** das Fenster, wenn es zu niedrig für alles ist: rechts erscheint eine Bildlaufleiste, Mausrad und Tab führen zu jedem Feld; auch bei einer Spalte steht dann der Lautstärkemixer unter der Eingabe (W-50 bestanden). Ab 0.4.4 nennt somika dem **Bildschirmleser** (Sprachausgabe von Windows) jeden Regler eindeutig, z. B. „Lautstärke Firefox“ oder „Ausgabe: Stumm“, und liest Meldungen der Hinweiszeile von selbst vor; im **Hochkontrast** zeigt die leere Vorschau die Farben von Windows (W-51 bestanden). Ab 0.4.5 gab es die Oberfläche auf Deutsch und Englisch; ab **0.4.6** sind **34 Sprachen** (wichtigste lebendige Sprachen mit > 1 Mio. Muttersprachlern und lateinischer Schrift: `en, de, es, pt, fr, it, nl, pl, ro, cs, sk, hu, sv, da, nb, fi, hr, sl, bs, sq, lt, lv, et, ca, gl, tr, az, uz, vi, id, ms, fil, sw, af`) fest in `somika.exe` eingebunden, mit automatischer Erkennung der Windows-Anzeigesprache, **Englisch als Rückfallsprache**, direkter **Sprachauswahl-Schaltfläche in der Fußzeile** (sofortige Umschaltung, gespeichert in `somika.ini`) sowie **vollständiger zweisprachiger Dokumentation (Deutsch und Englisch)** für alle Unterlagen (`README.en.md`, `docs/en/`, `cra/en/`, `sicherheit/en/audits/`, `CHANGELOG.en.md`, `SECURITY.en.md`, `CONTRIBUTING.en.md`). Läufe auf dem GitHub-Runner und auf **WOLFI-W1126** (Windows 11 26H2, echte Geräte) sind ausgewertet; Ergebnisse unter [docs/m0/](docs/m0/README.md). Wie man den Vorversuch ausführt: [Implementierungsplan, Abschnitt M0](docs/04-implementierungsplan.md). Grundlagen: Analyse, Architektur, Oberfläche, CRA-Unterlagen (freiwillig, da Open Source ohne Geschäftstätigkeit), Anleitungen für Code-Signing und PPC-Seal.

**Neu hier? Zuerst lesen:** [docs/00-einfuehrung.md](docs/00-einfuehrung.md) erklärt in einfachen Worten, was somika ist, wie die Unterlagen aufgebaut sind und was die Fachbegriffe bedeuten.

## Dokumentation

Alle Dokumente liegen auf **Deutsch** und auf **[Englisch](README.en.md)** vor:

| Dokument (Deutsch) | English | Inhalt |
|---|---|---|
| [docs/00-einfuehrung.md](docs/00-einfuehrung.md) | [EN](docs/en/00-einfuehrung.md) | **Einführung** in einfachen Worten, Leseplan, Begriffe |
| [docs/01-windows-analyse.md](docs/01-windows-analyse.md) | [EN](docs/en/01-windows-analyse.md) | Was die Windows-Dialoge Sound und Kamera können und über welche Windows-Schnittstellen sie arbeiten |
| [docs/02-architektur.md](docs/02-architektur.md) | [EN](docs/en/02-architektur.md) | Technik (Rust + Win32, nur `windows-rs`), Aufbau, portabler Betrieb, Entscheidungen |
| [docs/03-oberflaeche.md](docs/03-oberflaeche.md) | [EN](docs/en/03-oberflaeche.md) | Seitenaufbau, Feldgrößen, DPI, Anpassung an Fenstergröße |
| [docs/04-implementierungsplan.md](docs/04-implementierungsplan.md) | [EN](docs/en/04-implementierungsplan.md) | Meilensteine M0 bis M6, Aufgaben, Abnahme, Versionen |
| [docs/05-versionierung.md](docs/05-versionierung.md) | [EN](docs/en/05-versionierung.md) | Versionen, CHANGELOG, Tags, Sicherung in Google Drive, Versiegelung |
| [docs/06-fragen-und-vorschlaege.md](docs/06-fragen-und-vorschlaege.md) | [EN](docs/en/06-fragen-und-vorschlaege.md) | Fragen an den Hersteller, Antworten, Änderungsvorschläge |
| [docs/07-code-signing.md](docs/07-code-signing.md) | [EN](docs/en/07-code-signing.md) | **Code-Signing**: warum, welche Anbieter, Schritt für Schritt einrichten |
| [docs/08-ppc-seal.md](docs/08-ppc-seal.md) | [EN](docs/en/08-ppc-seal.md) | **PPC-Seal**: Zugang als externer Benutzer, versiegeln, Nachweise prüfen, Schritt für Schritt |
| [docs/09-pruefprogramm.md](docs/09-pruefprogramm.md) | [EN](docs/en/09-pruefprogramm.md) | Prüfprogramm `somika probe` (M0): Befehle, Bericht lesen, Aufbau des Codes |
| [cra/README.md](cra/README.md) | [EN](cra/en/README.md) | **CRA-Dokumentation** (Verordnung (EU) 2024/2847), **freiwillig** geführt, da Open Source ohne Geschäftstätigkeit: Einstufung, Risikobewertung, Anhang I, Schwachstellenbehandlung, Anhang II, Anhang VII, SBOM, Support-Zeitraum 5 Jahre; Konformitätserklärung nur als Vorlage |
| [sicherheit/audits/2026-12-21-m4.md](sicherheit/audits/2026-12-21-m4.md) | [EN](sicherheit/en/audits/2026-12-21-m4.md) | Sicherheitsaudits (M1 bis M4) |
| [CHANGELOG.md](CHANGELOG.md) | [EN](CHANGELOG.en.md) | alle Änderungen mit Wer, Was, Wann |
| [SECURITY.md](SECURITY.md) | [EN](SECURITY.en.md) | Schwachstellen melden |
| [CONTRIBUTING.md](CONTRIBUTING.md) | [EN](CONTRIBUTING.en.md) | Regeln für Beiträge |

## Bauen und prüfen

Voraussetzung: Rust (stabil, ab 1.88). Unter Windows:

```powershell
cargo build --release
.\target\release\somika.exe probe
```

Prüfungen vor jedem Commit (laufen auch in der CI):

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
bash ci/version.sh
```

Unter Linux lassen sich Format, Tests der plattformunabhängigen Teile und `cargo clippy --target x86_64-pc-windows-msvc` ausführen (Ziel vorher mit `rustup target add x86_64-pc-windows-msvc` hinzufügen).

## Versionen und Sicherung

Semantische Versionen `MAJOR.MINOR.PATCH`, begonnen mit 0.0.1, alles direkt in `main`, Tag `vX.Y.Z` je Version, Git-Bundle im Google-Drive-Ordner `somika`, Hashes aller Dateien versiegelt bei PPC-Seal (`seals.ppc.at`). Einzelheiten: [docs/05-versionierung.md](docs/05-versionierung.md).

## Lizenz

Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Code und Dokumentation unter der **Apache License 2.0** ([LICENSE](LICENSE), Hinweise in [NOTICE](NOTICE)).
