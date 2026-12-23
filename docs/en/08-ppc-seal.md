> [Deutsch](../08-ppc-seal.md) | **English**

# 8 PPC-Seal: Sealing somika Documents

As of 0.0.5 (2026-12-17). Written for the manufacturer, step by step.

## 8.1 Why?

PPC-Seal (`seals.ppc.at`, repository `WPreier/ppc-sealservice`) proves later that a file existed in **that exact form** at a specific point in time. For somika, this means the plan, documentation, CRA records, and later the code of every version are demonstrably unaltered. **Only checksums (SHA-256 hashes)** are transmitted, never the files themselves. A file cannot be reconstructed from its hash.

## 8.2 One-Time Setup: Access as an External User

**Decision of 2026-12-17:** **No dedicated tenant** will be created for somika. somika uses PPC-Seal the same way any external user does: with a **completely regular account** via the public interface `https://seals.ppc.at/v1/`. somika receives no special privileges, no server access, and nothing that other users do not also have.

### What "External User" Means Technically in PPC-Seal

PPC-Seal 0.2.0 supports **no anonymous submission** and **no self-registration**. Anyone who wants to submit hashes or retrieve proofs always needs an account consisting of an **identifier (`PPC-Client`) and a secret key** (ppc-sealservice `docs/api.md`, section "Anmeldung"). Internally, the program calls such an account "Mandant" (tenant); it is merely an entry with a name and key in the database. All accounts write into **the same public annual log**; there is no separate storage per account.

Publicly verifiable without authentication—and therefore by **anyone**—are: `/log/…` (checkpoints, tiles), `/schluessel/` (public verification keys), and `/siegel/`. A retrieved proof can thus later be verified by anyone without an account.

### What Needs to Be Done on the PPC-Seal Side

| No. | Who | What | Mandatory? |
|---|---|---|---|
| S-1 | Operator of `seals.ppc.at` | **Fix the certificate.** During tests from the cloud on 2026-12-16 and 2026-12-17, `seals.ppc.at` served a **self-signed certificate**. External users (and `ci/siegeln.ps1`) rightly abort in that case. On the server: check the frontend (nginx, Apache, or sedat), obtain a Let's Encrypt certificate or point the frontend to the certificate (ppc-sealservice `docs/installation.md`, sections on certbot), then verify from outside: `curl.exe -v https://seals.ppc.at/v1/gesund` must return `200` without certificate errors. | yes |
| S-2 | Operator | **Issue an account for the user**, just like for any other external customer. Two options: **(a)** Continue using an existing account of yours (PPC), in which case **nothing** needs to be done on the server. **(b)** Create an account in the user's name ("Wolfgang Preier" or "PPC", not "somika"): run once `sudo -u seal seal-api mandant anlegen "<Name>"`. The identifier and key are shown **only once** and must go straight into the password manager. | yes, (a) or (b) |
| S-3 | Operator | Nothing else: no special activation, no custom rule, no separate storage. Limits: the same rate limiting as for everyone else (on `429`, wait briefly; `ci/siegeln.ps1` sends up to 1,000 hashes per request). | – |
| S-4 | You as user | Keep the identifier and key only in the password manager and set them as environment variables only when sealing (8.3). Never put them in the repository, chats, or emails. | yes |

**Recommendation:** Option (a), if you already have an account that you use for your own documents. somika entries remain clearly identifiable because `ci/siegeln.ps1` tags every submission with `bezug` = `somika-X.Y.Z`.

**Important to know:** A proof is retrieved with **the same account** that submitted the hash (the identifier is embedded in the log entry). If the account is later revoked or replaced, proofs that were already retrieved remain valid and verifiable; new proofs for old submissions can only be retrieved via the old account. Therefore, always retrieve and commit the proofs immediately (8.3, steps 4 and 5).

### Lost Key?

Not recoverable. Ask the operator to disable the old account (`sudo -u seal seal-api mandant sperren KENNUNG`) and issue a new one. Proofs already retrieved remain valid.

## 8.3 Per Version: Sealing

On your Windows machine, in the repository folder, using PowerShell 7 (`pwsh`):

1. Pull the latest state: `git pull`
2. Set the identifier and key for this session only (the key is not shown while typing):
   ```powershell
   $env:SOMIKA_SEAL_CLIENT = "<Kennung aus dem Passwortmanager>"
   $env:SOMIKA_SEAL_SCHLUESSEL = Read-Host "PPC-Seal-Schlüssel" -MaskInput
   ```
3. Seal every version that has not yet been sealed (the list `siegel/somika-X.Y.Z.json` is in the repository, the bundle is in the Drive folder `somika`):
   ```powershell
   pwsh ci/siegeln.ps1 -Version 0.0.1 -Bundle "$HOME\Google Drive\somika\somika-0.0.1.bundle"
   ```
   Output e.g.: "31 Hashes angenommen, nächster Checkpoint …" ("31 hashes accepted, next checkpoint …").
4. Wait one minute, then retrieve the proofs:
   ```powershell
   pwsh ci/siegeln.ps1 -Version 0.0.1 -Bundle "$HOME\Google Drive\somika\somika-0.0.1.bundle" -Nachweise
   ```
   The proofs are saved in `siegel/nachweise/0.0.1/`, one file per hash.
5. Commit the proofs (`git add siegel/nachweise; git commit -m "Siegel 0.0.1"; git push`) or let me know so I can include them in the next version.
6. At the end, clear the variables: `Remove-Item Env:SOMIKA_SEAL_SCHLUESSEL, Env:SOMIKA_SEAL_CLIENT`

## 8.4 Sealing Status

| Version | List | Bundle in Drive | Sealed | Proofs |
|---|---|---|---|---|
| 0.0.1 | `siegel/somika-0.0.1.json` | `somika-0.0.1.bundle` | open (certificate S-1, account S-2) | – |
| 0.0.2 | `siegel/somika-0.0.2.json` | `somika-0.0.2.bundle` | open | – |
| 0.0.3 | `siegel/somika-0.0.3.json` | `somika-0.0.3.bundle` | open | – |
| 0.0.4 | `siegel/somika-0.0.4.json` | `somika-0.0.4.bundle` | open | – |
| 0.0.5 | `siegel/somika-0.0.5.json` | `somika-0.0.5.bundle` | open | – |

## 8.5 Troubleshooting

| Message | Cause and Remedy |
|---|---|
| "SOMIKA_SEAL_CLIENT und SOMIKA_SEAL_SCHLUESSEL setzen" | Step 2 is missing |
| `401` | Identifier or key is wrong, PC clock is off by more than 2 minutes (`w32tm /resync`), or account is disabled |
| `429` | too many requests; wait briefly |
| `425` on `-Nachweise` | no checkpoint yet; wait one minute |
| Certificate error ("SSL", "certificate") | During tests from the cloud on 2026-12-16 and 2026-12-17, `seals.ppc.at` served a **self-signed certificate**. Please check on the server whether the Let's Encrypt certificate is configured (ppc-sealservice `docs/installation.md`, frontend nginx/Apache/sedat). Verify from Windows: `curl.exe -v https://seals.ppc.at/v1/gesund`. Certificate verification will **not** be disabled. |
