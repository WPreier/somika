# somika

**Version 0.0.1 · portable Windows-App · Apache-2.0 (Code und Dokumentation)**

**So**und, **Mi**krofon, **Ka**mera: Ein kleines Programm, das Lautsprecher/Kopfhörer, Mikrofon und Kamera unter Windows 10/11 **auf einer einzigen Seite** zeigt und die wichtigsten Einstellungen der Windows-Dialoge „Einstellungen › System › Sound“ und „Einstellungen › Bluetooth & Geräte › Kameras“ zusammenführt. Eine einzelne `somika.exe`, ohne Installation, ohne Laufzeit (.NET, VC++-Redistributable, WebView2), ohne Netzwerkzugriff.

Hersteller: **Wolfgang Preier**, Penguin Power Communication (PPC), Sportplatzgasse 3, 7441 Pilgersdorf, Österreich · <https://www.ppc.at> · [preier@ppc.at](mailto:preier@ppc.at) (siehe [NOTICE](NOTICE)). Mitautor: Claude (Anthropic).

## Stand 0.0.1

Planungsstand: Analyse, Architektur, Oberfläche, Implementierungsplan und CRA-Unterlagen. Noch kein lauffähiges Programm; der erste Code kommt mit **0.1.0** (Meilenstein M1, siehe [Implementierungsplan](docs/04-implementierungsplan.md)).

## Dokumentation

| Dokument | Inhalt |
|---|---|
| [docs/01-windows-analyse.md](docs/01-windows-analyse.md) | Was die Windows-Dialoge Sound und Kamera können und über welche Windows-Schnittstellen sie arbeiten |
| [docs/02-architektur.md](docs/02-architektur.md) | Technik (Rust + Win32, nur `windows-rs`), Aufbau, portabler Betrieb, Entscheidungen |
| [docs/03-oberflaeche.md](docs/03-oberflaeche.md) | Seitenaufbau, Feldgrößen, DPI, Anpassung an Fenstergröße |
| [docs/04-implementierungsplan.md](docs/04-implementierungsplan.md) | Meilensteine M0 bis M6, Aufgaben, Abnahme, Versionen |
| [docs/05-versionierung.md](docs/05-versionierung.md) | Versionen, CHANGELOG, Tags, Sicherung in Google Drive, Versiegelung |
| [docs/06-fragen-und-vorschlaege.md](docs/06-fragen-und-vorschlaege.md) | offene Fragen und Änderungsvorschläge an den Hersteller |
| [cra/README.md](cra/README.md) | **CRA-Dokumentation** (Verordnung (EU) 2024/2847): Einstufung, Risikobewertung, Anhang I, Schwachstellenbehandlung, Anhang II, Anhang VII, Konformitätserklärung, SBOM, Support-Zeitraum |
| [CHANGELOG.md](CHANGELOG.md) | alle Änderungen mit Wer, Was, Wann |
| [SECURITY.md](SECURITY.md) | Schwachstellen melden |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Regeln für Beiträge |

## Versionen und Sicherung

Semantische Versionen `MAJOR.MINOR.PATCH`, begonnen mit 0.0.1, alles direkt in `main`, Tag `vX.Y.Z` je Version, Git-Bundle im Google-Drive-Ordner `somika`, Hashes aller Dateien versiegelt bei PPC-Seal (`seals.ppc.at`). Einzelheiten: [docs/05-versionierung.md](docs/05-versionierung.md).

## Lizenz

Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Code und Dokumentation unter der **Apache License 2.0** ([LICENSE](LICENSE), Hinweise in [NOTICE](NOTICE)).
