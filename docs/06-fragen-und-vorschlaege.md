# 6 Fragen und Änderungsvorschläge an den Hersteller

Stand 0.0.1 (16.12.2026). Bitte je Punkt kurz antworten; die Antworten kommen ins CHANGELOG und in die betroffenen Dokumente.

## Fragen

| Nr. | Frage | Vorschlag bis zur Antwort |
|---|---|---|
| F-01 | **Kommerzielle Tätigkeit (CRA):** Wird somika verkauft, gegen Entgelt unterstützt oder im Rahmen der Geschäftstätigkeit von PPC bereitgestellt? Nur dann gilt der CRA zwingend (Erwägungsgründe 15–19). Bei kostenloser Open-Source-Veröffentlichung ohne Monetarisierung wäre er nicht anwendbar. | Wir behandeln somika **freiwillig wie ein Produkt mit vollen Herstellerpflichten** (so gewünscht: „ich bin der Hersteller“). Das schadet nicht und erleichtert einen späteren Verkauf. |
| F-02 | Name: Steht „somika“ fest (So-Mi-Ka)? Anzeigename in Windows „somika – Sound & Kamera“? | ja, so übernommen |
| F-03 | Kontakt für Sicherheitsmeldungen: eigene Adresse `security@ppc.at` mit PGP-Schlüssel, oder `preier@ppc.at`? | `preier@ppc.at` + GitHub Private Vulnerability Reporting (bitte in den Repository-Einstellungen einschalten) |
| F-04 | Support-Zeitraum: 5 Jahre ab 1.0.0 (Minimum nach Art. 13 Abs. 8) oder länger? | 5 Jahre |
| F-05 | Authenticode-Zertifikat: Gibt es ein Code-Signing-Zertifikat von PPC (OV/EV, z. B. über Azure Trusted Signing)? Ohne Signatur warnen SmartScreen und Virenscanner. | bis M5 klären |
| F-06 | Testgeräte: Gibt es einen Copilot+ PC (NPU) für Windows Studio Effects und einen Windows-10-Rechner? | sonst Studio Effects nur „ungetestet“ |
| F-07 | **Mandant bei PPC-Seal:** Für somika einen eigenen Mandanten anlegen (`seal-api mandant anlegen "somika"`)? Der HMAC-Schlüssel darf nicht in Chat oder Repository; das Versiegeln läuft deshalb mit `ci/siegeln.ps1` auf Deinem Rechner. | siehe [05-versionierung.md](05-versionierung.md) |
| F-08 | Repository öffentlich machen? Für Open Source und CRA (Sicherheitshinweise, SBOM) sinnvoll; derzeit privat. | privat bis 1.0.0 |

## Änderungsvorschläge

| Nr. | Vorschlag | Begründung |
|---|---|---|
| V-01 | **Rust + Win32 statt .NET/WinUI** (ADR-0001 in [02-architektur.md](02-architektur.md)) | eine einzige Abhängigkeit (Microsoft `windows-rs`), keine Laufzeit, < 2 MB, passt zur übrigen PPC-Linie |
| V-02 | Administrator-Aktionen nur als einzelne, erhöhte Aufrufe, nicht das ganze Programm als Administrator | kleinste Rechte (CRA Anhang I Teil I 2 d, j) |
| V-03 | Kein eingebauter Update-Mechanismus; Hinweis auf neue Version nur über GitHub-Releases (optional später: Prüfen auf Knopfdruck) | kein Netzwerkzugriff = kleinere Angriffsfläche; CRA Anhang I Teil I 2 c verlangt Updates, „möglichst automatisch“ ist für eine portable App ohne Netz nicht sinnvoll, aber der Nutzer muss über Updates informiert werden (siehe [cra/06-nutzerinformationen.md](../cra/06-nutzerinformationen.md)) |
| V-04 | Ausgabegerät je App (Windows-Lautstärkemixer) erst nach 1.0.0 | nur über nicht dokumentierte WinRT-Schnittstelle, hohes Bruchrisiko |
| V-05 | Zusätzlich zur Seite ein kleines **Infobereichs-Symbol** (Tray) mit Schnellwahl des Ausgabegeräts (ab 1.1.0) | häufigster Anwendungsfall, ohne das Fenster zu öffnen |
| V-06 | **Profile** („Besprechung“, „Musik“): Geräte, Lautstärken und Kamerawerte auf Knopfdruck (ab 1.1.0) | typischer Wunsch bei Videokonferenzen |
