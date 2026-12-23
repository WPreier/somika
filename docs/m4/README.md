> **Deutsch** | [English](../en/m4/README.md)

# Testberichte M4 (Kamera erweitert und Administrator-Aktionen)

Hier stehen die Ergebnisse der Tests auf echter Hardware für Meilenstein M4 (Versionen 0.3.1 bis 0.4.0). Prüfnummern laufen weiter ab W-42. Anleitungen stehen in [docs/04](../04-implementierungsplan.md), Abschnitt M4.

| Datum | Rechner | Version | Was | Bericht |
|---|---|---|---|---|
| 21.12.2026 | **WOLFI-W1126** | 0.3.1 | Kamera-Standardwerte „Für alle Apps speichern“ und „↺“ (W-42): **Fehler beim Speichern**, sonst in Ordnung (Rückmeldung „Fehler: Frame Server nicht gespeichert 0x8007000D Sonst ist alles ok“) → W-42a | – |
| 21.12.2026 | **WOLFI-W1126** | 0.3.2 | Speichern Wert für Wert (W-42a): **Fehler** „Frame Server: nicht gespeichert (Zugriff verweigert (0x80070005))“ (Bildschirmfoto) → W-42b | – |
| 21.12.2026 | **WOLFI-W1126** | 0.3.3 | Speichern mit kurz angehaltener Vorschau (W-42b): **Zugriff verweigert**; `kamera-standard` als Benutzer: Zugriff verweigert, **als Administrator: gespeichert und entfernt** („Ja das funktioniert“) → Speichern braucht Administratorrechte | – |
| 21.12.2026 | **WOLFI-W1126** | 0.3.4 | Speichern und „↺“ mit UAC-Abfrage (W-42c): **bestanden** („Test ok weiter“) | – |
| 21.12.2026 | zweiter PC (OBSBOT Tiny 2 Lite) | 0.3.4 | Start von einer UNC-Freigabe (W-43): **keine Vorschau** „Element nicht gefunden. (0x80070490)“; auch über ein Netzlaufwerk; nicht unter „Letzte Aktivität“; Windows-Kamera-App geht; lokal gestartet geht → Windows sperrt die Kamera für Programme vom Netz | – |
| 21.12.2026 | zweiter PC | 0.3.5 | Hinweis beim Start vom Netz (W-43a): **bestanden** („Test ok weiter“) | – |
| 21.12.2026 | **WOLFI-W1126** | 0.3.6 | Erweiterte Steuerungen Video-HDR und Studio Effects (W-44): **bestanden** (C920 und Tiny 2 melden sie nicht; Studio Effects ohne Testgerät, F-11) | – |
| 21.12.2026 | **WOLFI-W1126** | 0.3.7 | Audiogerät deaktivieren und aktivieren (W-45): **bestanden** („Test ok weiter“) | – |
| 21.12.2026 | **WOLFI-W1126** | 0.3.8 | Audioverbesserungen ein/aus (W-46): **ohne Wirkung** in Windows (Ausgabe und Mikrofon), keine UAC-Abfrage; somika schrieb nur den Endpunkt-Speicher → W-46a | – |
| 21.12.2026 | **WOLFI-W1126** | 0.3.9 | Audioverbesserungen im Effekt-Speicher (W-46a): **bestanden** („Test ok weiter“) | – |
| 21.12.2026 | **WOLFI-W1126** | 0.3.10 | Audiogerät umbenennen (W-47): **bestanden** („Test ok weiter“) | – |
| 21.12.2026 | **WOLFI-W1126** | 0.3.11 | Keine fremden DLLs aus dem Ordner von somika (W-48): **bestanden** („Test ok weiter“) | – |
| 21.12.2026 | GitHub (Releases v0.3.10, v0.3.11) | 0.3.10, 0.3.11 | heruntergeladene exe x64 und ARM64: `SHA256SUMS` stimmt; `ci/importe.py`: 0.3.10 Verstoß (M4-B1), 0.3.11 in Ordnung (von Claude geprüft) | – |

**M4 abgeschlossen mit 0.4.0** (Audit [2026-12-21-m4](../../sicherheit/audits/2026-12-21-m4.md)). Offen mangels Gerät: Windows Studio Effects (F-11).
