# 8 PPC-Seal: Unterlagen von somika versiegeln

Stand 0.0.2 (16.12.2026). Für den Hersteller geschrieben, Schritt für Schritt.

## 8.1 Wozu?

PPC-Seal (`seals.ppc.at`, Repository `WPreier/ppc-sealservice`) beweist später, dass eine Datei zu einem bestimmten Zeitpunkt **genau so** existiert hat. Für somika heißt das: Plan, Dokumentation, CRA-Unterlagen und später der Code jeder Version sind nachweislich unverändert. Übertragen werden **nur Prüfsummen (SHA-256-Hashes)**, nie die Dateien selbst. Aus einem Hash kann man die Datei nicht zurückrechnen.

## 8.2 Einmalig: Mandant „somika“ anlegen

Ein **Mandant** ist ein Kundenkonto bei PPC-Seal mit einer Kennung und einem geheimen Schlüssel. Anlegen kann ihn nur, wer auf dem Server angemeldet ist (das kann Claude aus der Cloud nicht):

1. Am Server anmelden: `ssh sealsadmin@seals.ppc.at`
2. Mandant anlegen:
   ```bash
   sudo -u seal seal-api mandant anlegen "somika"
   ```
3. Ausgegeben werden **`PPC-Client`** (Kennung, eine UUID) und **`Schlüssel`** (64 Zeichen). **Der Schlüssel wird nur dieses eine Mal angezeigt.** Sofort im Passwortmanager speichern (Eintrag „PPC-Seal somika“). Nicht in Dateien im Repository, nicht in Chats, nicht in E-Mails.
4. Prüfen: `sudo -u seal seal-api mandant liste` zeigt „somika“.
5. Schlüssel verloren? Nicht wiederherstellbar. Dann `sudo -u seal seal-api mandant sperren KENNUNG` und einen neuen anlegen.

## 8.3 Je Version: versiegeln

Auf Deinem Windows-Rechner, im Ordner des Repositories, PowerShell 7 (`pwsh`):

1. Neuesten Stand holen: `git pull`
2. Kennung und Schlüssel nur für diese Sitzung setzen (der Schlüssel wird beim Tippen nicht angezeigt):
   ```powershell
   $env:SOMIKA_SEAL_CLIENT = "<PPC-Client aus dem Passwortmanager>"
   $env:SOMIKA_SEAL_SCHLUESSEL = Read-Host "PPC-Seal-Schlüssel" -MaskInput
   ```
3. Versiegeln, für jede Version, die noch nicht versiegelt ist (die Liste `siegel/somika-X.Y.Z.json` liegt im Repository, das Bundle im Drive-Ordner `somika`):
   ```powershell
   pwsh ci/siegeln.ps1 -Version 0.0.1 -Bundle "$HOME\Google Drive\somika\somika-0.0.1.bundle"
   ```
   Ausgabe z. B. „31 Hashes angenommen, nächster Checkpoint …“.
4. Eine Minute warten, dann Nachweise abholen:
   ```powershell
   pwsh ci/siegeln.ps1 -Version 0.0.1 -Bundle "$HOME\Google Drive\somika\somika-0.0.1.bundle" -Nachweise
   ```
   Die Nachweise landen in `siegel/nachweise/0.0.1/`, je Hash eine Datei.
5. Nachweise committen (`git add siegel/nachweise; git commit -m "Siegel 0.0.1"; git push`) oder mir Bescheid geben, dann nehme ich sie mit der nächsten Version auf.
6. Am Ende die Variablen löschen: `Remove-Item Env:SOMIKA_SEAL_SCHLUESSEL, Env:SOMIKA_SEAL_CLIENT`

## 8.4 Stand der Versiegelung

| Version | Liste | Bundle in Drive | versiegelt | Nachweise |
|---|---|---|---|---|
| 0.0.1 | `siegel/somika-0.0.1.json` | `somika-0.0.1.bundle` | offen (Mandant fehlt) | – |
| 0.0.2 | `siegel/somika-0.0.2.json` | `somika-0.0.2.bundle` | offen | – |

## 8.5 Fehlersuche

| Meldung | Ursache und Abhilfe |
|---|---|
| „SOMIKA_SEAL_CLIENT und SOMIKA_SEAL_SCHLUESSEL setzen“ | Schritt 2 fehlt |
| `401` | Kennung oder Schlüssel falsch, Uhr des PCs geht mehr als 2 Minuten falsch (`w32tm /resync`), oder Mandant gesperrt |
| `429` | zu viele Anfragen; kurz warten |
| `425` bei `-Nachweise` | noch kein Checkpoint; eine Minute warten |
| Zertifikatsfehler („SSL“, „certificate“) | Bei einem Test aus der Cloud am 16.12.2026 lieferte `seals.ppc.at` ein **selbstsigniertes Zertifikat**. Bitte am Server prüfen, ob das Let's-Encrypt-Zertifikat eingerichtet ist (ppc-sealservice `docs/installation.md`, Eingang nginx/Apache/sedat). Prüfen von Windows aus: `curl.exe -v https://seals.ppc.at/v1/gesund`. Die Prüfung des Zertifikats wird **nicht** abgeschaltet. |
