> **Deutsch** | [English](en/09-support-zeitraum.md)

# 09 Support-Zeitraum (Art. 13 Abs. 8, 9, 19)

**Festgelegt (Hersteller, 16.12.2026):** 5 Jahre ab Veröffentlichung von Version 1.0.0 (entspricht dem Mindestwert nach Art. 13 Abs. 8). Das Ende wird als Monat und Jahr im Release, im Handbuch und im Programm (Hilfe › Über) angegeben (Art. 13 Abs. 19). Beispiel: 1.0.0 erscheint im März 2027 → Sicherheitsupdates bis **März 2032**. Freiwillige Zusage, da der CRA für somika nicht verpflichtend ist.

Voraussetzung beim Nutzer: ein von Microsoft unterstütztes Windows 11 (ab 24H2). Endet die Unterstützung einer Windows-Version durch Microsoft, endet auch die Unterstützung von somika auf dieser Version.

Begründung (Anhang VII Nr. 4):

* **Erwartete Nutzungsdauer:** Ein Einstellungsprogramm wird so lange genutzt wie die Windows-Version; Windows 11 wird von Microsoft absehbar über 2031 hinaus unterstützt. 5 Jahre decken das typische Gerätealter von Bürorechnern ab.
* **Abhängigkeit vom Betriebssystem:** Fällt eine von somika genutzte Windows-Schnittstelle weg, liefert PPC ein Update oder schaltet die Funktion ab und informiert die Nutzer.
* **Aufwand:** eine Abhängigkeit, kein Server; Sicherheitsupdates sind mit geringem Aufwand über 5 Jahre leistbar.

Weitere Regeln:

* Jedes Sicherheitsupdate bleibt mindestens **10 Jahre** nach seiner Veröffentlichung oder bis Ende des Support-Zeitraums abrufbar (Art. 13 Abs. 9): GitHub-Releases werden nie gelöscht, zusätzlich Sicherung in Google Drive.
* Sicherheitsupdates werden getrennt von Funktionsupdates als PATCH-Version bereitgestellt, soweit technisch möglich (Anhang I Teil II 2).
* Vor 1.0.0 (0.x): Entwicklungsstand, nur die neueste Version wird korrigiert.
