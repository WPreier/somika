> **Deutsch** | [English](../en/m1/2026-12-17-wolfi-w1126-fenster.md)

# WOLFI-W1126: erstes Fenster (somika 0.0.13)

* **Datum:** 17.12.2026
* **Rechner:** WOLFI-W1126, Windows 11 26H2 (Build 26300), x64, Teufel CINEBAR ONE, mehrere Monitore
* **Getestet von:** Wolfgang Preier (Hersteller)
* **Programm:** somika 0.0.13, Artefakt `somika-x86_64-pc-windows-msvc` aus CI-Lauf 50095292764
* **Anleitung:** [04-implementierungsplan.md](../04-implementierungsplan.md), „So testest Du das Fenster“

## Ergebnis

Rückmeldung des Herstellers: „Danke, funktioniert alles.“

| Nr. | Prüfpunkt | Ergebnis |
|---|---|---|
| W-24.1 | Doppelklick öffnet das Fenster ohne Konsole | ja |
| W-24.2 | Geräteliste nur mit aktiven Geräten, Standardgerät gewählt | ja |
| W-24.3 | Lautstärke-Regler und Taskleiste folgen einander | ja |
| W-24.4 | Stumm | ja |
| W-24.5 | Balance | ja |
| W-24.6 | „Als Standard“ wechselt das Standardgerät | ja |
| W-24.7 | „In Windows öffnen“ | ja |
| W-24.8 | Umordnen bei schmalem Fenster, anderer Skalierung | ja |
| W-24.9 | Bedienung mit Tab und Pfeiltasten | ja |

## Wunsch (W-25)

„Zusätzlich zur Fensterposition und Größe auch den Monitor merken.“

**Umsetzung in 0.0.14:** somika schreibt beim Schließen Lage, Größe, „maximiert“ und den Monitor in `somika.ini` und öffnet sich beim nächsten Start wieder dort. Den Monitor erkennt somika an seiner Geräteschnittstelle (bleibt beim Umstecken gleich), ersatzweise am Anzeige-Namen (`\\.\DISPLAY2`). Fehlt der Monitor, öffnet sich das Fenster mittig auf dem Hauptmonitor. Hat sich die Skalierung des Monitors geändert, wird die Größe umgerechnet; ist die Arbeitsfläche kleiner geworden, wird das Fenster ganz hineingeschoben.
