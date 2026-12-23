> **Deutsch** | [English](en/08-ppc-seal.md)

# 8 PPC-Seal: Unterlagen von somika versiegeln

Stand 0.0.5 (17.12.2026). Für den Hersteller geschrieben, Schritt für Schritt.

## 8.1 Wozu?

PPC-Seal (`seals.ppc.at`, Repository `WPreier/ppc-sealservice`) beweist später, dass eine Datei zu einem bestimmten Zeitpunkt **genau so** existiert hat. Für somika heißt das: Plan, Dokumentation, CRA-Unterlagen und später der Code jeder Version sind nachweislich unverändert. Übertragen werden **nur Prüfsummen (SHA-256-Hashes)**, nie die Dateien selbst. Aus einem Hash kann man die Datei nicht zurückrechnen.

## 8.2 Einmalig: Zugang als externer Benutzer

**Entscheidung vom 17.12.2026:** Für somika wird **kein eigener Mandant** angelegt. somika benutzt PPC-Seal so, wie es jeder externe Benutzer tut: mit einem **ganz normalen Zugang** über die öffentliche Schnittstelle `https://seals.ppc.at/v1/`. somika bekommt keine Sonderrechte, keinen Zugriff auf den Server und nichts, was andere Benutzer nicht auch haben.

### Was „externer Benutzer“ bei PPC-Seal technisch heißt

PPC-Seal 0.2.0 kennt **keine anonyme Einreichung** und **keine Selbstregistrierung**. Wer Hashes einreichen oder Nachweise abholen will, braucht immer einen Zugang aus **Kennung (`PPC-Client`) und geheimem Schlüssel** (ppc-sealservice `docs/api.md`, Abschnitt „Anmeldung“). Im Programm heißt so ein Zugang „Mandant“; es ist nur ein Eintrag mit Name und Schlüssel in der Datenbank. Alle Zugänge schreiben in **dasselbe öffentliche Jahres-Log**; es gibt keinen getrennten Speicher je Zugang.

Ohne Anmeldung und damit für **jeden** prüfbar sind: `/log/…` (Checkpoints, Kacheln), `/schluessel/` (öffentliche Prüfschlüssel) und `/siegel/`. Ein abgeholter Nachweis lässt sich also später von jedem ohne Zugang prüfen.

### Was auf PPC-Seal-Seite zu tun ist

| Nr. | Wer | Was | Pflicht? |
|---|---|---|---|
| S-1 | Betreiber von `seals.ppc.at` | **Zertifikat reparieren.** `seals.ppc.at` lieferte bei Tests aus der Cloud am 16. und 17.12.2026 ein **selbstsigniertes Zertifikat**. Externe Benutzer (und `ci/siegeln.ps1`) brechen dann zu Recht ab. Am Server: Eingang (nginx, Apache oder sedat) prüfen, Let's-Encrypt-Zertifikat holen bzw. den Eingang auf das Zertifikat zeigen lassen (ppc-sealservice `docs/installation.md`, Abschnitte zu certbot), danach von außen prüfen: `curl.exe -v https://seals.ppc.at/v1/gesund` muss ohne Zertifikatsfehler `200` liefern. | ja |
| S-2 | Betreiber | **Zugang für den Benutzer ausgeben**, wie für jeden anderen externen Kunden. Zwei Wege: **(a)** Ein vorhandener Zugang von Dir (PPC) wird weiterbenutzt, dann ist am Server **nichts** zu tun. **(b)** Ein Zugang auf den Namen des Benutzers („Wolfgang Preier“ bzw. „PPC“, nicht „somika“): einmal `sudo -u seal seal-api mandant anlegen "<Name>"`. Kennung und Schlüssel werden **nur einmal** angezeigt und gehören sofort in den Passwortmanager. | ja, (a) oder (b) |
| S-3 | Betreiber | Nichts weiter: keine Freischaltung, keine Sonderregel, kein eigener Speicher. Begrenzung: dieselbe Ratenbegrenzung wie für alle (bei `429` kurz warten; `ci/siegeln.ps1` schickt bis zu 1000 Hashes je Anfrage). | – |
| S-4 | Du als Benutzer | Kennung und Schlüssel nur im Passwortmanager halten und nur beim Versiegeln als Umgebungsvariable setzen (8.3). Nie ins Repository, in Chats oder E-Mails. | ja |

**Empfehlung:** Weg (a), falls Du schon einen Zugang hast, den Du für eigene Unterlagen benutzt. somika-Einträge sind trotzdem erkennbar, weil `ci/siegeln.ps1` jede Einreichung mit `bezug` = `somika-X.Y.Z` kennzeichnet.

**Wichtig zu wissen:** Ein Nachweis wird mit **demselben Zugang** abgeholt, mit dem der Hash eingereicht wurde (die Kennung steckt im Log-Eintrag). Wird der Zugang später gesperrt oder gewechselt, bleiben die schon abgeholten Nachweise gültig und prüfbar; neue Nachweise zu alten Einreichungen gibt es dann nur über den alten Zugang. Deshalb die Nachweise immer gleich abholen und committen (8.3, Schritte 4 und 5).

### Schlüssel verloren?

Nicht wiederherstellbar. Den Betreiber bitten, den alten Zugang zu sperren (`sudo -u seal seal-api mandant sperren KENNUNG`) und einen neuen auszugeben. Schon abgeholte Nachweise bleiben gültig.

## 8.3 Je Version: versiegeln

Auf Deinem Windows-Rechner, im Ordner des Repositories, PowerShell 7 (`pwsh`):

1. Neuesten Stand holen: `git pull`
2. Kennung und Schlüssel nur für diese Sitzung setzen (der Schlüssel wird beim Tippen nicht angezeigt):
   ```powershell
   $env:SOMIKA_SEAL_CLIENT = "<Kennung aus dem Passwortmanager>"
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
| 0.0.1 | `siegel/somika-0.0.1.json` | `somika-0.0.1.bundle` | offen (Zertifikat S-1, Zugang S-2) | – |
| 0.0.2 | `siegel/somika-0.0.2.json` | `somika-0.0.2.bundle` | offen | – |
| 0.0.3 | `siegel/somika-0.0.3.json` | `somika-0.0.3.bundle` | offen | – |
| 0.0.4 | `siegel/somika-0.0.4.json` | `somika-0.0.4.bundle` | offen | – |
| 0.0.5 | `siegel/somika-0.0.5.json` | `somika-0.0.5.bundle` | offen | – |

## 8.5 Fehlersuche

| Meldung | Ursache und Abhilfe |
|---|---|
| „SOMIKA_SEAL_CLIENT und SOMIKA_SEAL_SCHLUESSEL setzen“ | Schritt 2 fehlt |
| `401` | Kennung oder Schlüssel falsch, Uhr des PCs geht mehr als 2 Minuten falsch (`w32tm /resync`), oder Zugang gesperrt |
| `429` | zu viele Anfragen; kurz warten |
| `425` bei `-Nachweise` | noch kein Checkpoint; eine Minute warten |
| Zertifikatsfehler („SSL“, „certificate“) | Bei Tests aus der Cloud am 16. und 17.12.2026 lieferte `seals.ppc.at` ein **selbstsigniertes Zertifikat**. Bitte am Server prüfen, ob das Let's-Encrypt-Zertifikat eingerichtet ist (ppc-sealservice `docs/installation.md`, Eingang nginx/Apache/sedat). Prüfen von Windows aus: `curl.exe -v https://seals.ppc.at/v1/gesund`. Die Prüfung des Zertifikats wird **nicht** abgeschaltet. |
