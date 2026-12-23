> [Deutsch](../03-grundlegende-anforderungen.md) | **English**

# 03 Essential Requirements (Annex I) with Evidence

Checklist following the same structure as ppc-sealservice (`docs/sicherheitsaudit.md`). Result per item in every audit: fulfilled / partial / open, with evidence (commit, test, report). As of 0.0.1: all **planned**. **As of 0.1.0:** result per item in audit [sicherheit/en/audits/2026-12-19.md](../../sicherheit/en/audits/2026-12-19.md).

## Part I: Security Requirements Relating to the Properties of Products with Digital Elements

| No. | Requirement | Implementation in somika | Evidence | From |
|---|---|---|---|---|
| A-00 | Part I point 1: appropriate level of cybersecurity based on risks | Risk assessment [02](02-risikobewertung.md) | Risk assessment per milestone | 0.0.1 |
| A-01 | 2(a): no known exploitable vulnerabilities at delivery | `cargo deny` (RustSec) GREEN on release commit, Audit M6 | Security report in release (**automatic from 0.0.19**: `SICHERHEITSBERICHT-X.Y.Z.md`, no release without green `cargo deny`) | 0.1.0 |
| A-02 | 2(b): secure by default configuration, reset to factory/original state | No settings required, no network; "Reset" deletes `somika.ini` (**button in window from 0.1.11**); camera default "↺" resets Windows default values | Test, manual | 0.1.0 |
| A-03 | 2(c): security updates, notification of users, option to postpone | Releases on GitHub, About dialog with version and link (**from 0.1.11:** "About somika", F1), security advisories (GitHub Advisories/CSAF); no forced updates (portable) | Release workflow, instructions [06](06-nutzerinformationen.md) | 0.1.0 |
| A-04 | 2(d): protection from unauthorised access | Runs with standard user privileges (`asInvoker`), administrator actions invoked individually via UAC with parameter validation | Manifest, `--admin` tests | 0.4.0 |
| A-05 | 2(e): confidentiality | No storage/transmission of images or audio, no network | Code review, import table free of `ws2_32`/`winhttp` (CI check) | 0.1.0 |
| A-06 | 2(f): integrity of executable and data | Authenticode, `SHA256SUMS`, PPC-Seal; strict validation of `somika.ini` | Release, tests (**0.0.19:** `SHA256SUMS` on release; **0.0.14:** INI validation; Authenticode open, F-09) | 0.1.0 |
| A-07 | 2(g): data minimisation | UI display settings only in `somika.ini`; no personal data | Data list in [06](06-nutzerinformationen.md) | 0.1.0 |
| A-08 | 2(h): availability of essential functions, including under attack | Display errors inside the affected panel instead of crashing, driver timeouts, no UI deadlocks | Error tests with missing/faulty devices | 0.3.0 |
| A-09 | 2(i): no negative impact on other devices/networks | Modifies only what the user modifies; releases camera as soon as not visible | Test | 0.3.0 |
| A-10 | 2(j): minimal attack surface | Single dependency, no network interface, no services, DLL search path restricted to System32 | SBOM, import table | 0.1.0 |
| A-11 | 2(k): reduce impact of incidents | Rust, `unsafe` restricted to `win/`, elevated process limited to a single action | Code review | 0.4.0 |
| A-12 | 2(l): recording and monitoring of relevant internal activity, with opt-out | Administrator actions logged to the Windows Event Log (Application, source "somika", only if registered; otherwise `%APPDATA%\somika\protokoll.txt`), opt-out available. **Implemented 0.4.0** as file `somika-protokoll.txt` alongside `somika.ini` (`src/protokoll.rs`; registering an event source would itself require administrator privileges), can be disabled with `[protokoll] an=0` | Test | 0.4.0 |
| A-13 | 2(m): secure and permanent removal of data | Delete `.exe` and `%APPDATA%\somika`; instructions provided | Manual | 0.5.0 |

## Part II: Vulnerability Handling Requirements

| No. | Requirement | Implementation | From |
|---|---|---|---|
| B-01 | 1: identify and document components, SBOM in machine-readable format | CycloneDX 1.6 per release, `cargo auditable` embedded in `.exe` (**from 0.1.11**, workflow checks `.dep-v0` section) ([08](08-sbom.md)) | 0.1.0 |
| B-02 | 2: address and remediate vulnerabilities without delay, security updates separate from functionality updates where feasible | Timelines in [04](04-schwachstellenbehandlung.md), PATCH versions | 0.0.1 |
| B-03 | 3: effective and regular tests and reviews | CI on every push, RustSec weekly, audit per milestone | 0.1.0 |
| B-04 | 4: publicly disclose fixed vulnerabilities | GitHub Security Advisories, CHANGELOG, CSAF/VEX from 1.0.0 | 0.1.0 |
| B-05 | 5: coordinated vulnerability disclosure policy | [SECURITY.md](../../SECURITY.en.md) | 0.0.1 |
| B-06 | 6: contact address, information sharing | SECURITY.md, Private Vulnerability Reporting | 0.0.1 |
| B-07 | 7: secure distribution of updates | Signed `.exe`, `SHA256SUMS`, releases built exclusively in CI, signed tags (**0.0.19:** release and tag from CI only, `SHA256SUMS`; `.exe` signing open, F-09; tags created by workflow, unsigned) | 0.1.0 |
| B-08 | 8: security updates free of charge and accompanied by advisory messages | All releases free of charge, notices in CHANGELOG and Advisory | 0.1.0 |
