> **Deutsch** | [English](../en/m3/README.md)

# Testberichte M3 (Kamera: Vorschau und Regler)

Hier stehen die Ergebnisse der Tests auf echter Hardware für Meilenstein M3 (Versionen 0.2.1 bis 0.3.0). Prüfnummern laufen weiter ab W-38. Anleitungen stehen in [docs/04](../04-implementierungsplan.md), Abschnitt M3.

| Datum | Rechner | Version | Was | Bericht |
|---|---|---|---|---|
| 20.12.2026 | **WOLFI-W1126** | 0.2.1 | Kamera-Vorschau, Minimieren, Anhalten, belegt, abziehen, Datenschutz (W-38): **bestanden bis auf die Bildlage** (Rückmeldung „Das Kamerabild ist upside down. Alles andere passt.“) | – |
| 20.12.2026 | **WOLFI-W1126** | 0.2.2 | Bild richtig herum (W-38a): **bestanden** (Rückmeldung „Test ok weiter“) | – |
| 20.12.2026 | **WOLFI-W1126** | 0.2.3 | Kamera-Regler mit Auto und Doppelklick (W-39): **bestanden** (Rückmeldung „Test ok weiter“) | – |
| 21.12.2026 | **WOLFI-W1126** | 0.2.5 | Weitere Regler, Gegenlicht, Netzfrequenz, Zoom mit Schwenken/Neigen (W-40): **Regler bestanden, Darstellung beim Höhe-Ändern fehlerhaft** (Rückmeldung „Die Regler funktionieren alle, aber wenn ich die Höhe des Fensters ändere überschreiben sich regler und Buttons im Kamerateil gegenseitig …“) → W-40a | – |
| 21.12.2026 | **WOLFI-W1126** | 0.2.6 | Darstellung im Kamerabereich beim Ändern der Fensterhöhe (W-40a): **bestanden** (Rückmeldung „Test ok weiter“) | – |
| 21.12.2026 | **WOLFI-W1126** | 0.2.7 | Mit OBSBOT Tiny 2 (W-41): **Fehler** – Schwenken/Neigen bei Zoom ganz links gesperrt, obwohl die Kamera einen Motor hat; „Drehen“ ohne Wirkung (Rückmeldung „Wenn ich den Zoomregler nach links ziehe kann ich Schwenken und Drehen nicht mehr bedienen … Drehen hat gar keine Funktion“) → W-41a | – |
| 21.12.2026 | **WOLFI-W1126** | 0.2.8 | Schwenken und Neigen ohne Zoom, Hinweise im Tooltip (W-41a); Drehung und Zeitlimit mit der C920 (Schritte W-41): **bestanden** (Rückmeldung „Test ok weiter“) | – |
| 21.12.2026 | GitHub (Release v0.2.8) | 0.2.8 | heruntergeladene exe x64 und ARM64: `SHA256SUMS` stimmt, `.dep-v0` vorhanden, keine Netzwerk-Bibliothek (von Claude geprüft) | – |

**M3 abgeschlossen mit 0.3.0** (Audit [2026-12-21](../../sicherheit/audits/2026-12-21.md)). Offen mangels Gerät: Richtung der Drehung bei einer Kamera, die eine meldet (M-8).
