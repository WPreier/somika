# 09 Support-Zeitraum (Art. 13 Abs. 8, 9, 19)

**Vorschlag:** 5 Jahre ab Inverkehrbringen von Version 1.0.0 (Mindestwert nach Art. 13 Abs. 8), Ende als Monat und Jahr in Release, Handbuch und Konformitätserklärung (Art. 13 Abs. 19).

Begründung (Anhang VII Nr. 4):

* **Erwartete Nutzungsdauer:** Ein Einstellungsprogramm wird so lange genutzt wie die Windows-Version; Windows 11 wird von Microsoft absehbar über 2031 hinaus unterstützt. 5 Jahre decken das typische Gerätealter von Bürorechnern ab.
* **Abhängigkeit vom Betriebssystem:** Fällt eine von somika genutzte Windows-Schnittstelle weg, liefert PPC ein Update oder schaltet die Funktion ab und informiert die Nutzer.
* **Aufwand:** eine Abhängigkeit, kein Server; Sicherheitsupdates sind mit geringem Aufwand über 5 Jahre leistbar.

Weitere Regeln:

* Jedes Sicherheitsupdate bleibt mindestens **10 Jahre** nach seiner Veröffentlichung oder bis Ende des Support-Zeitraums abrufbar (Art. 13 Abs. 9): GitHub-Releases werden nie gelöscht, zusätzlich Sicherung in Google Drive.
* Sicherheitsupdates werden getrennt von Funktionsupdates als PATCH-Version bereitgestellt, soweit technisch möglich (Anhang I Teil II 2).
* Vor 1.0.0 (0.x): Entwicklungsstand, nur die neueste Version wird korrigiert.
