> **Deutsch** | [English](../en/m2/README.md)

# Testberichte M2 (Eingabe und Lautstärkemixer)

Hier stehen die Ergebnisse der Tests auf echter Hardware für Meilenstein M2 (Versionen 0.1.2 bis 0.2.0). Prüfnummern laufen weiter ab W-32. Anleitungen stehen in [docs/04](../04-implementierungsplan.md), Abschnitt M2.

| Datum | Rechner | Version | Was | Bericht |
|---|---|---|---|---|
| 20.12.2026 | **WOLFI-W1126** | 0.1.2 bis 0.1.8 | Bereich Eingabe, Pegelanzeige, Alt+A und Alt+E (W-32): **bestanden** (Rückmeldung „Test ok, alles perfekt“) | – |
| 20.12.2026 | **WOLFI-W1126** | 0.1.4 | `somika verstaerkung`: C920 ohne Verstärkung **richtig erkannt** (W-33); Umlaute in der Pipe kaputt (W-33a; 0.1.5 wirkte nicht; mit 0.1.6 **bestanden**, W-33b); Test mit einem Mikrofon mit Verstärkung offen | [2026-12-20-wolfi-w1126-0.1.4.md](2026-12-20-wolfi-w1126-0.1.4.md) |
| 20.12.2026 | **WOLFI-W1126** | 0.1.8 | Mikrofon anhören (W-34): **bestanden** (Rückmeldung „Test ok, alles perfekt“) | – |
| 20.12.2026 | **WOLFI-W1126** | 0.1.11 | Lautstärkemixer (W-35): **bestanden** (Rückmeldung „Test ok“) | – |
| 20.12.2026 | **WOLFI-W1126** | 0.1.11 | Monoaudio und „Bei Anrufen“ (W-36): **bestanden** (Rückmeldung „Test ok“) | – |
| 20.12.2026 | **WOLFI-W1126** | 0.1.11 | „Über somika“ und „Zurücksetzen“ (W-37): **bestanden** (Rückmeldung „Test ok“) | – |
| 20.12.2026 | GitHub (Release v0.1.11) | 0.1.11 | heruntergeladene exe x64 und ARM64: `SHA256SUMS` stimmt, Abhängigkeitsliste `.dep-v0` vorhanden, keine Netzwerk-Bibliothek (von Claude geprüft) | – |

**M2 abgeschlossen mit 0.2.0** (Audit [2026-12-20](../../sicherheit/audits/2026-12-20.md)). Offen mangels Gerät: Verstärkung setzen mit einem Mikrofon, das eine hat (M-6).
