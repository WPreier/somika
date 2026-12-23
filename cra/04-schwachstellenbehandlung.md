> **Deutsch** | [English](en/04-schwachstellenbehandlung.md)

# 04 Schwachstellenbehandlung und Meldepflichten

Gilt ab 0.0.1. Grundlage: Art. 13 Abs. 6–8, Art. 14, Anhang I Teil II.

## Ablauf

```mermaid
flowchart LR
  E["Eingang<br/>SECURITY.md, GitHub PVR,<br/>RustSec, eigene Tests"] --> B["Bestätigung ≤ 2 Werktage"]
  B --> W["Bewertung ≤ 7 Tage<br/>CVSS 4.0, betroffen?"]
  W -->|aktiv ausgenutzt| M["Meldung Art. 14<br/>24 h / 72 h / 14 Tage"]
  W --> K["Korrektur<br/>kritisch 7 d, hoch 30 d"]
  K --> R["PATCH-Release<br/>Advisory, CHANGELOG, VEX"]
  M --> K
```

## Quellen

* Meldungen an preier@ppc.at oder GitHub Private Vulnerability Reporting ([SECURITY.md](../SECURITY.md)).
* RustSec-Datenbank über `cargo deny` (CI bei jedem Push und wöchentlich).
* Microsoft-Sicherheitsupdates mit Bezug auf Core Audio, Media Foundation, Frame Server (monatlicher Patchday prüfen).
* Bewertungen gemeldeter Schwachstellen in `sicherheit/bewertungen.toml` (ab 0.1.0, Status `betroffen`, `nicht_betroffen`, `behoben`, `in_arbeit`; Grundlage für VEX).

## Fristen und Ampel

| Ampel | Bedeutung | Frist |
|---|---|---|
| GRÜN | nichts offen | – |
| ORANGE | unbewertete Hinweise, Lizenzfehler | bewerten binnen 7 Tagen |
| ROT | offene oder unbewertete Schwachstelle, Geheimnis im Repository | sofort; Korrektur kritisch 7 Tage, hoch 30 Tage |

## Meldungen an Behörden (Art. 14 und 15)

**Für somika freiwillig:** Weil der CRA nicht anwendbar ist ([01](01-einstufung-und-konformitaetsbewertung.md)), besteht keine Meldepflicht nach Art. 14. PPC meldet trotzdem **freiwillig nach Art. 15** über dieselbe Plattform und nach denselben Fristen, weil das Nutzern hilft und im Fall einer Geschäftstätigkeit ohnehin Pflicht wäre. Ablauf wie folgt.

Bei einer **aktiv ausgenutzten Schwachstelle** in somika oder einem **schwerwiegenden Sicherheitsvorfall**, der die Sicherheit von somika beeinträchtigt, meldet der Hersteller über die **zentrale Meldeplattform** (ENISA, Art. 16) an das zuständige CSIRT (Österreich: **CERT.at** als national benanntes CSIRT, Hauptniederlassung des Herstellers) und an ENISA:

| Frist | Inhalt |
|---|---|
| **24 Stunden** ab Kenntnis | Frühwarnung (bei Vorfällen: Verdacht auf rechtswidrige/böswillige Handlung; Mitgliedstaaten, in denen bereitgestellt) |
| **72 Stunden** | Meldung mit allgemeinen Angaben, Art der Ausnutzung, Abhilfemaßnahmen, Vertraulichkeit |
| **14 Tage** nach Verfügbarkeit der Korrektur (Schwachstelle) bzw. **1 Monat** nach der Meldung (Vorfall) | Abschlussbericht: Beschreibung, Schwere, Auswirkungen, Ursache, Korrekturen |

Zusätzlich werden die **Nutzer** unverzüglich über die Schwachstelle/den Vorfall und Abhilfen informiert (Art. 14 Abs. 8), bei somika über GitHub Security Advisory, Release-Hinweis und die Projektseite.

## Komponenten Dritter

Findet PPC eine Schwachstelle in `windows-rs`, in Windows oder einem Treiber, meldet PPC sie dem Verantwortlichen (Microsoft MSRC, Gerätehersteller) (Art. 13 Abs. 6).

## Aufzeichnung

Jede Meldung, Bewertung, Korrektur und Behördenmeldung wird in `sicherheit/` (Repository) dokumentiert und mit der nächsten Version versiegelt.
