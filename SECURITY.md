> **Deutsch** | [English](SECURITY.en.md)

# Sicherheit

Hersteller (CRA Art. 13): Wolfgang Preier, Penguin Power Communication (PPC), Sportplatzgasse 3, 7441 Pilgersdorf, Österreich · https://www.ppc.at · preier@ppc.at.

## Schwachstellen melden

Bitte vertraulich an **preier@ppc.at** (später `security@ppc.at`, siehe [Fragen](docs/06-fragen-und-vorschlaege.md)) oder über GitHub: Reiter **Security** › **„Report a vulnerability“** (Private Vulnerability Reporting, https://github.com/WPreier/somika/security/advisories/new; eingeschaltet seit 21.12.2026). Bitte **nicht** als öffentliches Issue: Das Repository ist öffentlich, ein Issue sieht jeder.

* Eingangsbestätigung binnen 2 Werktagen, erste Bewertung binnen 7 Tagen.
* Korrektur je nach Schwere (CVSS 4.0): kritisch 7 Tage, hoch 30 Tage, mittel/niedrig mit dem nächsten Release.
* Koordinierte Offenlegung nach Bereitstellung der Korrektur, Nennung der Meldenden auf Wunsch.
* Aktiv ausgenutzte Schwachstellen und schwerwiegende Vorfälle meldet PPC **freiwillig nach CRA Art. 15** (somika ist Open Source ohne Geschäftstätigkeit, Art. 14 ist nicht verpflichtend) über die zentrale Meldeplattform (ENISA, CSIRT: CERT.at): Frühwarnung binnen 24 Stunden, Meldung binnen 72 Stunden, Abschlussbericht binnen 14 Tagen nach Verfügbarkeit der Korrektur.

## Veröffentlichte Schwachstellen

| Kennung | Was | Betroffen | Behoben |
|---|---|---|---|
| [GHSA-gxph-9qw3-hvg2](https://github.com/WPreier/somika/security/advisories/GHSA-gxph-9qw3-hvg2) (Befund M4-B1) | DLL-Planting: DLLs aus dem Ordner von somika.exe, ab 0.3.4 auch mit Administratorrechten (CWE-427, hoch) | bis 0.3.10 | 0.3.11 |

Alle Hinweise: https://github.com/WPreier/somika/security/advisories

## Unterstützte Versionen

| Version | Sicherheitsupdates |
|---|---|
| 0.x (Entwicklung) | nur die jeweils neueste Version |
| 1.x | 5 Jahre ab Erscheinen von 1.0.0 (Support-Zeitraum, siehe [cra/09-support-zeitraum.md](cra/09-support-zeitraum.md)) |

Unterstützt wird nur **Windows 11 ab 24H2**, solange Microsoft die jeweilige Version unterstützt.

Verfahren im Einzelnen: [cra/04-schwachstellenbehandlung.md](cra/04-schwachstellenbehandlung.md).
