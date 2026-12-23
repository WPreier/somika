> **Deutsch** | [English](en/07-code-signing.md)

# 7 Code-Signing: somika.exe digital unterschreiben

Stand 0.0.2 (16.12.2026). Für den Hersteller geschrieben, Schritt für Schritt. Preise sind Richtwerte aus den Webseiten der Anbieter im Dezember 2026, ohne Gewähr; vor dem Kauf bitte auf der Seite des Anbieters nachsehen.

## 7.1 Worum geht es?

Eine **Code-Signatur** (bei Windows „Authenticode“) ist eine digitale Unterschrift in der `somika.exe`. Sie beweist zwei Dinge:

1. **Wer** das Programm veröffentlicht hat (z. B. „Penguin Power Communication“ oder „Wolfgang Preier“), bestätigt von einer Zertifizierungsstelle, die Deine Identität geprüft hat.
2. Dass die Datei **seit dem Unterschreiben nicht verändert** wurde. Schon ein geändertes Byte macht die Unterschrift ungültig.

Ohne Signatur zeigt Windows beim Start „Der Computer wurde durch Windows geschützt“ (SmartScreen) mit „Unbekannter Herausgeber“, und Virenscanner sind misstrauischer. Mit Signatur steht dort der Herausgeber; die Warnung verschwindet, sobald die Signatur bei Microsoft genug „Ruf“ (Reputation) gesammelt hat, also nach einigen Downloads. Seit 2024 überspringt auch ein teures EV-Zertifikat diese Lernphase nicht mehr.

Für die CRA-Unterlagen ist die Signatur ein Nachweis zu Anhang I Teil I 2 f (Integrität) und Teil II 7 (sichere Verteilung von Updates).

## 7.2 Geht das mit Let's Encrypt?

**Nein.** Let's Encrypt stellt nur Zertifikate für Webserver (TLS) aus. Die prüfen nur, dass man eine Domain kontrolliert. Für Code-Signing verlangen die Regeln der Zertifizierungsstellen (CA/Browser Forum, „Baseline Requirements for Code Signing“) eine **Prüfung der Person oder Firma**. Ein Let's-Encrypt-Zertifikat hat außerdem gar nicht den Verwendungszweck „Codesignatur“; Windows lehnt es beim Signieren ab („The specified certificate is not suitable for code signing“).

## 7.3 Was sich 2023 bis 2026 geändert hat

* **Schlüssel nur noch auf Hardware** (seit 1.6.2023): Der geheime Schlüssel muss auf einem USB-Token, einer Smartcard oder in einem Cloud-HSM liegen. Eine einfache `.pfx`-Datei gibt es nicht mehr.
* **Kürzere Laufzeit** (seit Ende Februar 2026): Code-Signing-Zertifikate gelten höchstens rund 15 Monate (459/460 Tage) und müssen danach erneuert werden (mit neuer Prüfung).
* Ein **Zeitstempel** beim Signieren sorgt dafür, dass die Signatur gültig bleibt, auch wenn das Zertifikat später abläuft. somika wird immer mit Zeitstempel signiert.

## 7.4 Die Möglichkeiten im Vergleich

| Weg | Herausgeber in Windows | Kosten (Richtwert) | Schlüssel | Automatisch in GitHub Actions | Eignung für somika |
|---|---|---|---|---|---|
| **A Azure Artifact Signing** (Microsoft, früher „Trusted Signing“) | Name der **Organisation** (PPC) | ab 9,99 USD/Monat (bis 5000 Signaturen) + Azure-Abo | bei Microsoft (Cloud-HSM), nichts zu verwalten | **ja**, offizielle Action | **Empfehlung**, wenn Microsoft PPC als Organisation bestätigt |
| **B InterSSL** (Händler für **Sectigo**): Code Signing OV, EV oder „Indie Developer“ | Firma (OV/EV) bzw. **Person** (Indie Developer) | grob 37 bis 183 € netto/Jahr je nach Produkt, laut Shop; vor Kauf prüfen | USB-Token (Versand) | nur mit Token am eigenen Rechner | **gut**, besonders „Indie Developer“, wenn A nicht geht |
| **C Certum Open Source Code Signing** (Polen) | Person mit Zusatz „Open Source Developer“ | ab ca. 69 € netto (mit Karte und Lesegerät) | Smartcard oder Cloud (SimplySign-App) | eingeschränkt (SimplySign braucht Einmalcode) | **günstig**, passt zu Open Source |
| **D SignPath Foundation** | „SignPath Foundation“, **nicht** PPC | kostenlos | bei SignPath | ja | **nicht empfohlen**: Du wärst nicht als Herausgeber sichtbar; Repository müsste öffentlich sein |
| E Let's Encrypt | – | – | – | – | **geht nicht** (siehe 7.2) |
| F selbst erstelltes Zertifikat | „unbekannt“ | 0 € | Datei | ja | nur für eigene Tests |

**Empfehlung:** Zuerst **A** versuchen (kein Token, keine Erneuerungsprüfung alle 15 Monate per Post, Signieren automatisch beim Release). Wenn Microsoft PPC nicht als Organisation annimmt (Microsoft nimmt in der EU derzeit nur Organisationen, keine Einzelpersonen): **B mit „Indie Developer“** oder **OV** über InterSSL, dann signierst Du die Releases auf Deinem Windows-Rechner mit dem Token (Anleitung 7.6).

## 7.5 Weg A: Azure Artifact Signing einrichten

1. **Azure-Konto** mit kostenpflichtigem Abo (Pay-As-You-Go) anlegen: <https://portal.azure.com>. Testabos werden nicht angenommen.
2. Im Portal **„Artifact Signing“** (bzw. „Trusted Signing“) suchen → **Konto erstellen** (Region „West Europe“ oder „North Europe“, Tarif **Basic**).
3. Im Konto **„Identity validation“** → **Public Trust** → **Organization** wählen. Angaben: Firmenname wie im Firmenbuch/Gewerberegister („Penguin Power Communication“ bzw. eingetragener Name), Adresse, Firmenbuch- oder GISA-Nummer, E-Mail mit Firmendomain (`@ppc.at`). Microsoft prüft das (einige Tage, ggf. Rückfragen mit Unterlagen).
4. Nach der Bestätigung: **„Certificate profile“** anlegen, Typ **Public Trust**.
5. Rolle **„Artifact Signing Certificate Profile Signer“** einem Dienstkonto (App-Registrierung in Entra ID mit Verbundanmeldeinformation für GitHub, „federated credential“, Repository `WPreier/somika`, Zweig `main` bzw. Tags `v*`) geben. So braucht GitHub **kein Passwort**.
6. Mir die Werte geben (keine Geheimnisse!): Endpunkt-Adresse, Kontoname, Profilname, Tenant-ID, Client-ID. Ich trage sie in den Release-Workflow ein (`.github/workflows/release.yml`, ab M5).
7. Ergebnis: Jeder Release-Tag `vX.Y.Z` baut, signiert (mit Zeitstempel von Microsoft) und veröffentlicht `somika.exe` automatisch.

## 7.6 Weg B: Sectigo-Zertifikat über InterSSL

1. Auf <https://www.interssl.com> unter **Code Signing** das Produkt wählen:
   * **Sectigo Code Signing „Indie Developer“** (auf Dich als Person; Identitätsprüfung mit Ausweis, bei InterSSL als „Face to Face Verification“ beschrieben) oder
   * **Sectigo Code Signing OV** (auf die Firma; Prüfung über Firmenbuch/Gewerberegister, Telefonrückruf).
   * EV ist für somika nicht nötig (bringt seit 2024 keinen SmartScreen-Vorteil mehr).
2. Lieferung des Schlüssels auf **USB-Token** wählen (Sectigo verschickt den Token; der Schlüssel wird darauf erzeugt und verlässt ihn nie).
3. Validierung abschließen (Ausweis bzw. Firmendaten, Telefonat). Dauer: wenige Tage.
4. Token-Treiber (SafeNet Authentication Client) installieren, Token einstecken, Zertifikat im Zertifikatsspeicher prüfen: `certmgr.msc` → Eigene Zertifikate.
5. **Signieren** (PowerShell, Windows SDK installiert, `signtool.exe` im Pfad):
   ```powershell
   signtool sign /fd SHA256 /tr http://timestamp.sectigo.com /td SHA256 /n "Penguin Power Communication" .\somika.exe
   ```
   (`/n` = Name im Zertifikat; bei Indie Developer Dein Name.) Der Token fragt nach der PIN.
6. **Prüfen:**
   ```powershell
   signtool verify /pa /v .\somika.exe
   Get-AuthenticodeSignature .\somika.exe | Format-List
   ```
7. Danach `SHA256SUMS` neu erzeugen und mit hochladen (die Signatur verändert die Datei).

## 7.7 Weg C: Certum Open Source Code Signing

1. Im Shop <https://shop.certum.eu> „Open Source Code Signing“ (Set mit Karte und Lesegerät, oder Cloud-Variante mit der App SimplySign) kaufen.
2. Identität mit Ausweis bestätigen, Link auf das Open-Source-Projekt angeben (das Repository ist seit 20.12.2026 öffentlich, Frage F-08).
3. Signieren wie bei B, Zeitstempel `http://time.certum.pl`.

## 7.8 Was ich (Claude) dafür vorbereite

* Ab 0.1.0 erzeugt die CI unsignierte Testbauten (Artefakt im Actions-Lauf).
* Ab M5 einen Release-Workflow mit Signaturschritt für Weg A, oder eine PowerShell-Anleitung `ci/signieren.ps1` für Weg B/C (Signieren auf Deinem Rechner, dann Upload).
* Im Programm (Hilfe › Über) wird der Herausgeber aus der Signatur angezeigt, damit Nutzer ihn prüfen können.

## Quellen

* Let's Encrypt Community: [Do you support Code Signing](https://community.letsencrypt.org/t/do-you-support-code-signing/370), SignPath: [Code signing theory](https://signpath.io/knowledge-base/theory)
* Microsoft Learn: [Code signing options for Windows app developers](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options), Microsoft Q&A: [Artifact Signing für Einzelpersonen](https://learn.microsoft.com/en-us/answers/questions/6095619/artifact-signing-public-trust-for-an-individual-de), [devclass zu Azure Artifact Signing](https://www.devclass.com/security/2026/01/14/code-signing-windows-apps-may-be-easier-and-more-secure-with-new-azure-artifact-service/4079554)
* InterSSL: [Indie Developer Face to Face Verification](https://www.interssl.com/en/index.php?rp=/knowledgebase/1277), [Shop](https://www.interssl.com/de/cart.php?gid=13)
* Certum: [Open Source Code Signing](https://shop.certum.eu/open-source-code-signing.html), [Code Signing](https://shop.certum.eu/code-signing.html)
* SignPath Foundation: [signpath.org](https://signpath.org/), [Bedingungen](https://signpath.org/terms)
