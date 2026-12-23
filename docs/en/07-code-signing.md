> [Deutsch](../07-code-signing.md) | **English**

# 7 Code Signing: Digitally Signing somika.exe

As of 0.0.2 (2026-12-16). Written for the manufacturer, step by step. Prices are approximate values taken from the providers' websites in December 2026, without guarantee; please check the provider's website before purchasing.

## 7.1 What Is This About?

A **code signature** ("Authenticode" on Windows) is a digital signature embedded in `somika.exe`. It proves two things:

1. **Who** published the program (e.g., "Penguin Power Communication" or "Wolfgang Preier"), verified by a certificate authority that checked your identity.
2. That the file has **not been altered since signing**. Even a single modified byte invalidates the signature.

Without a signature, Windows displays "Windows protected your PC" (SmartScreen) with "Unknown publisher" on launch, and antivirus scanners are more suspicious. With a signature, the publisher is displayed; the warning disappears once the signature has built enough reputation with Microsoft, i.e., after a number of downloads. Since 2024, even an expensive EV certificate no longer bypasses this learning phase.

For the CRA documentation, the signature serves as evidence for Annex I Part I 2(f) (integrity) and Part II 7 (secure distribution of updates).

## 7.2 Does Let's Encrypt Work?

**No.** Let's Encrypt only issues certificates for web servers (TLS). Those only verify that you control a domain. For code signing, the certificate authority rules (CA/Browser Forum, "Baseline Requirements for Code Signing") require **verification of the individual or company**. In addition, a Let's Encrypt certificate does not have the "Code Signing" extended key usage; Windows rejects it during signing ("The specified certificate is not suitable for code signing").

## 7.3 What Changed Between 2023 and 2026

* **Keys on hardware only** (since 2023-06-01): The private key must reside on a USB token, a smartcard, or a cloud HSM. Plain `.pfx` files are no longer issued.
* **Shorter validity period** (since late February 2026): Code-signing certificates are valid for at most roughly 15 months (459/460 days) and must be renewed afterward (with fresh validation).
* A **timestamp** added during signing ensures that the signature remains valid even after the certificate later expires. somika is always signed with a timestamp.

## 7.4 Comparing the Options

| Option | Publisher in Windows | Cost (Approx.) | Key Storage | Automatic in GitHub Actions | Suitability for somika |
|---|---|---|---|---|---|
| **A Azure Artifact Signing** (Microsoft, formerly "Trusted Signing") | Name of the **organization** (PPC) | from 9.99 USD/month (up to 5,000 signatures) + Azure subscription | at Microsoft (cloud HSM), nothing to manage | **yes**, official Action | **Recommended** if Microsoft approves PPC as an organization |
| **B InterSSL** (reseller for **Sectigo**): Code Signing OV, EV, or "Indie Developer" | Company (OV/EV) or **individual** (Indie Developer) | roughly €37 to €183 net/year depending on product, per shop; check before buying | USB token (shipped) | only with token on your own PC | **good**, especially "Indie Developer" if Option A does not work |
| **C Certum Open Source Code Signing** (Poland) | Individual with suffix "Open Source Developer" | from approx. €69 net (with card and reader) | smartcard or cloud (SimplySign app) | limited (SimplySign requires a one-time code) | **affordable**, fits open source |
| **D SignPath Foundation** | "SignPath Foundation", **not** PPC | free | at SignPath | yes | **not recommended**: you would not appear as publisher; repository would have to be public |
| E Let's Encrypt | – | – | – | – | **not possible** (see 7.2) |
| F self-signed certificate | "unknown" | €0 | file | yes | for internal testing only |

**Recommendation:** Try **A** first (no token, no renewal verification by mail every 15 months, automatic signing on release). If Microsoft does not accept PPC as an organization (in the EU, Microsoft currently accepts organizations only, not individuals): use **B with "Indie Developer"** or **OV** via InterSSL, and sign releases on your Windows machine with the token (instructions in 7.6).

## 7.5 Option A: Setting Up Azure Artifact Signing

1. Create an **Azure account** with a paid subscription (Pay-As-You-Go): <https://portal.azure.com>. Trial subscriptions are not accepted.
2. In the portal, search for **"Artifact Signing"** (or "Trusted Signing") → **Create account** (region "West Europe" or "North Europe", tier **Basic**).
3. Inside the account, select **"Identity validation"** → **Public Trust** → **Organization**. Details: company name as registered in the commercial/trade register ("Penguin Power Communication" or registered name), address, commercial register or GISA number, email with company domain (`@ppc.at`). Microsoft reviews this (several days, possibly follow-up requests for documents).
4. After approval: create a **"Certificate profile"**, type **Public Trust**.
5. Assign the role **"Artifact Signing Certificate Profile Signer"** to a service principal (app registration in Entra ID with a federated credential for GitHub, repository `WPreier/somika`, branch `main` or tags `v*`). This way GitHub needs **no password**.
6. Give me the values (not secrets!): endpoint URL, account name, profile name, tenant ID, client ID. I will enter them into the release workflow (`.github/workflows/release.yml`, from M5 onward).
7. Result: Every release tag `vX.Y.Z` automatically builds, signs (with a Microsoft timestamp), and publishes `somika.exe`.

## 7.6 Option B: Sectigo Certificate via InterSSL

1. On <https://www.interssl.com> under **Code Signing**, choose the product:
   * **Sectigo Code Signing "Indie Developer"** (in your name as an individual; identity verification with ID document, described by InterSSL as "Face to Face Verification") or
   * **Sectigo Code Signing OV** (in the company's name; verification via commercial/trade register and callback phone call).
   * EV is not needed for somika (no longer provides a SmartScreen advantage since 2024).
2. Choose delivery of the key on a **USB token** (Sectigo ships the token; the key is generated on it and never leaves it).
3. Complete validation (ID or company records, phone call). Duration: a few days.
4. Install the token driver (SafeNet Authentication Client), plug in the token, and verify the certificate in the certificate store: `certmgr.msc` → Personal.
5. **Sign** (PowerShell, Windows SDK installed, `signtool.exe` in `PATH`):
   ```powershell
   signtool sign /fd SHA256 /tr http://timestamp.sectigo.com /td SHA256 /n "Penguin Power Communication" .\somika.exe
   ```
   (`/n` = name in the certificate; for Indie Developer, your name.) The token will prompt for its PIN.
6. **Verify:**
   ```powershell
   signtool verify /pa /v .\somika.exe
   Get-AuthenticodeSignature .\somika.exe | Format-List
   ```
7. Afterward, regenerate `SHA256SUMS` and upload it along with the binary (signing modifies the file).

## 7.7 Option C: Certum Open Source Code Signing

1. Purchase "Open Source Code Signing" (set with card and reader, or cloud variant with the SimplySign app) in the shop at <https://shop.certum.eu>.
2. Verify your identity with an ID document and provide the link to the open-source project (the repository has been public since 2026-12-20, question F-08).
3. Sign as in Option B, using the timestamp server `http://time.certum.pl`.

## 7.8 What I (Claude) Will Prepare for This

* From 0.1.0 onward, CI produces unsigned test builds (artifact in the Actions run).
* From M5 onward, a release workflow with a signing step for Option A, or a PowerShell script/guide `ci/signieren.ps1` for Option B/C (signing on your PC, then uploading).
* Inside the application (Help › About), the publisher from the signature is displayed so users can verify it.

## Sources

* Let's Encrypt Community: [Do you support Code Signing](https://community.letsencrypt.org/t/do-you-support-code-signing/370), SignPath: [Code signing theory](https://signpath.io/knowledge-base/theory)
* Microsoft Learn: [Code signing options for Windows app developers](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options), Microsoft Q&A: [Artifact Signing for individuals](https://learn.microsoft.com/en-us/answers/questions/6095619/artifact-signing-public-trust-for-an-individual-de), [devclass on Azure Artifact Signing](https://www.devclass.com/security/2026/01/14/code-signing-windows-apps-may-be-easier-and-more-secure-with-new-azure-artifact-service/4079554)
* InterSSL: [Indie Developer Face to Face Verification](https://www.interssl.com/en/index.php?rp=/knowledgebase/1277), [Shop](https://www.interssl.com/de/cart.php?gid=13)
* Certum: [Open Source Code Signing](https://shop.certum.eu/open-source-code-signing.html), [Code Signing](https://shop.certum.eu/code-signing.html)
* SignPath Foundation: [signpath.org](https://signpath.org/), [Terms](https://signpath.org/terms)
