# somika

**Version 0.0.2 · portable Windows-App · Apache-2.0 (Code und Dokumentation)**

**So**und, **Mi**krofon, **Ka**mera: Ein kleines Programm, das Lautsprecher/Kopfhörer, Mikrofon und Kamera unter **Windows 11** (ab 24H2) **auf einer einzigen Seite** zeigt und die wichtigsten Einstellungen der Windows-Dialoge „Einstellungen › System › Sound“ und „Einstellungen › Bluetooth & Geräte › Kameras“ zusammenführt. Eine einzelne `somika.exe`, ohne Installation, ohne Laufzeit (.NET, VC++-Redistributable, WebView2), ohne Netzwerkzugriff.

Hersteller: **Wolfgang Preier**, Penguin Power Communication (PPC), Sportplatzgasse 3, 7441 Pilgersdorf, Österreich · <https://www.ppc.at> · [preier@ppc.at](mailto:preier@ppc.at) (siehe [NOTICE](NOTICE)). Mitautor: Claude (Anthropic).

## Stand 0.0.2

Planungsstand mit den Antworten des Herstellers vom 16.12.2026: Analyse, Architektur, Oberfläche, Implementierungsplan, CRA-Unterlagen (freiwillig, da Open Source ohne Geschäftstätigkeit), Anleitungen für Code-Signing und PPC-Seal. Noch kein lauffähiges Programm mit Oberfläche; als Nächstes kommt der Vorversuch M0 (Kommandozeilen-Probe), die Oberfläche mit **0.1.0** (siehe [Implementierungsplan](docs/04-implementierungsplan.md)).

**Neu hier? Zuerst lesen:** [docs/00-einfuehrung.md](docs/00-einfuehrung.md) erklärt in einfachen Worten, was somika ist, wie die Unterlagen aufgebaut sind und was die Fachbegriffe bedeuten.

## Dokumentation

| Dokument | Inhalt |
|---|---|
| [docs/01-windows-analyse.md](docs/01-windows-analyse.md) | Was die Windows-Dialoge Sound und Kamera können und über welche Windows-Schnittstellen sie arbeiten |
| [docs/02-architektur.md](docs/02-architektur.md) | Technik (Rust + Win32, nur `windows-rs`), Aufbau, portabler Betrieb, Entscheidungen |
| [docs/03-oberflaeche.md](docs/03-oberflaeche.md) | Seitenaufbau, Feldgrößen, DPI, Anpassung an Fenstergröße |
| [docs/04-implementierungsplan.md](docs/04-implementierungsplan.md) | Meilensteine M0 bis M6, Aufgaben, Abnahme, Versionen |
| [docs/05-versionierung.md](docs/05-versionierung.md) | Versionen, CHANGELOG, Tags, Sicherung in Google Drive, Versiegelung |
| [docs/00-einfuehrung.md](docs/00-einfuehrung.md) | **Einführung** in einfachen Worten, Leseplan, Begriffe |
| [docs/06-fragen-und-vorschlaege.md](docs/06-fragen-und-vorschlaege.md) | Fragen an den Hersteller, Antworten, Änderungsvorschläge |
| [docs/07-code-signing.md](docs/07-code-signing.md) | **Code-Signing**: warum, welche Anbieter, Schritt für Schritt einrichten |
| [docs/08-ppc-seal.md](docs/08-ppc-seal.md) | **PPC-Seal**: Mandant anlegen, versiegeln, Nachweise prüfen, Schritt für Schritt |
| [cra/README.md](cra/README.md) | **CRA-Dokumentation** (Verordnung (EU) 2024/2847), **freiwillig** geführt, da Open Source ohne Geschäftstätigkeit: Einstufung, Risikobewertung, Anhang I, Schwachstellenbehandlung, Anhang II, Anhang VII, SBOM, Support-Zeitraum 5 Jahre; Konformitätserklärung nur als Vorlage |
| [CHANGELOG.md](CHANGELOG.md) | alle Änderungen mit Wer, Was, Wann |
| [SECURITY.md](SECURITY.md) | Schwachstellen melden |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Regeln für Beiträge |

## Versionen und Sicherung

Semantische Versionen `MAJOR.MINOR.PATCH`, begonnen mit 0.0.1, alles direkt in `main`, Tag `vX.Y.Z` je Version, Git-Bundle im Google-Drive-Ordner `somika`, Hashes aller Dateien versiegelt bei PPC-Seal (`seals.ppc.at`). Einzelheiten: [docs/05-versionierung.md](docs/05-versionierung.md).

## Lizenz

Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC). Code und Dokumentation unter der **Apache License 2.0** ([LICENSE](LICENSE), Hinweise in [NOTICE](NOTICE)).
