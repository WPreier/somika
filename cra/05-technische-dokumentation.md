> **Deutsch** | [English](en/05-technische-dokumentation.md)

# 05 Technische Dokumentation (Art. 31, Anhang VII)

Inhaltsverzeichnis mit Verweis auf die Fundstellen. Freiwillig geführt (CRA für somika nicht verpflichtend, [01](01-einstufung-und-konformitaetsbewertung.md)), damit bei einer späteren Geschäftstätigkeit nichts nachgeholt werden muss. Die technische Dokumentation wird **vor dem Inverkehrbringen** (1.0.0) vervollständigt und während des Support-Zeitraums laufend aktualisiert. Sprache: Deutsch (Amtssprache in Österreich); auf begründetes Verlangen einer Marktüberwachungsbehörde in einer für sie verständlichen Sprache (Art. 31 Abs. 4).

| Anhang VII Nr. | Inhalt | Fundstelle | Stand |
|---|---|---|---|
| 1 a | allgemeine Beschreibung: Zweck | [01 Einstufung](01-einstufung-und-konformitaetsbewertung.md), [README](../README.md) | Entwurf |
| 1 b | Softwareversionen mit Einfluss auf die Konformität | [CHANGELOG](../CHANGELOG.md), Tags `vX.Y.Z` | laufend |
| 1 c | Fotos/Abbildungen (bei Hardware) | entfällt (Software); Bildschirmfotos der Oberfläche ab 0.5.0 in `docs/bilder/` | offen |
| 1 d | Nutzerinformationen nach Anhang II | [06 Nutzerinformationen](06-nutzerinformationen.md) | Entwurf |
| 2 a | Entwurf und Entwicklung, Systemarchitektur, Zusammenwirken der Komponenten | [docs/01 Analyse](../docs/01-windows-analyse.md), [docs/02 Architektur](../docs/02-architektur.md), [docs/03 Oberfläche](../docs/03-oberflaeche.md) | Entwurf |
| 2 b | Schwachstellenbehandlung inkl. SBOM, Offenlegungsregeln, Kontakt, sichere Verteilung von Updates | [04](04-schwachstellenbehandlung.md), [08 SBOM](08-sbom.md), [SECURITY.md](../SECURITY.md), [docs/05 Versionierung](../docs/05-versionierung.md) | gilt |
| 2 c | Herstellungs- und Überwachungsprozesse und deren Validierung | Build-Prozess: [docs/02 Abschnitt 2.6](../docs/02-architektur.md), CI (`.github/workflows/`), Release-Workflow (ab 0.1.0), reproduzierbarer Bau | Plan |
| 3 | Cybersicherheits-Risikobewertung (Art. 13) | [02 Risikobewertung](02-risikobewertung.md) | Entwurf |
| 4 | Informationen zur Festlegung des Support-Zeitraums | [09 Support-Zeitraum](09-support-zeitraum.md) | Vorschlag |
| 5 | angewandte harmonisierte Normen, gemeinsame Spezifikationen, Zertifizierungen | [01, letzter Abschnitt](01-einstufung-und-konformitaetsbewertung.md); Stand der Technik bis zur Zitierung im Amtsblatt | offen |
| 6 | Prüfberichte (Tests zur Konformität mit Anhang I) | `sicherheit/audits/JJJJ-MM-TT.md`, Sicherheitsberichte (ab 0.0.19 an jedem Release, erzeugt von `ci/sicherheitsbericht.sh`), CI-Läufe, Testberichte `docs/m0/`, `docs/m1/` | ab 0.1.0; erstes Audit `sicherheit/audits/2026-12-19.md` |
| 7 | Kopie der EU-Konformitätserklärung | entfällt, solange keine Geschäftstätigkeit; Vorlage [07](07-eu-konformitaetserklaerung.md) | nicht anwendbar |
| 8 | SBOM auf begründetes Verlangen der Marktüberwachung | `sbom/` und am Release ([08](08-sbom.md)) | ab 0.1.0; erstes Audit `sicherheit/audits/2026-12-19.md` |

Nachweis der Unveränderlichkeit: Jede Fassung der technischen Dokumentation ist im Git-Verlauf, als Bundle in Google Drive (`somika`) und mit SHA-256-Hashes bei PPC-Seal (`siegel/`) abgelegt.
