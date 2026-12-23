> [Deutsch](../04-schwachstellenbehandlung.md) | **English**

# 04 Vulnerability Handling and Reporting Obligations

Applies from 0.0.1. Legal basis: Art. 13(6)–(8), Art. 14, Annex I Part II.

## Process

```mermaid
flowchart LR
  E["Intake<br/>SECURITY.md, GitHub PVR,<br/>RustSec, internal tests"] --> B["Acknowledgement ≤ 2 business days"]
  B --> W["Assessment ≤ 7 days<br/>CVSS 4.0, affected?"]
  W -->|actively exploited| M["Reporting Art. 14<br/>24 h / 72 h / 14 days"]
  W --> K["Remediation<br/>critical 7 d, high 30 d"]
  K --> R["PATCH release<br/>Advisory, CHANGELOG, VEX"]
  M --> K
```

## Sources

* Reports sent to preier@ppc.at or GitHub Private Vulnerability Reporting ([SECURITY.md](../../SECURITY.en.md)).
* RustSec database via `cargo deny` (CI on every push and weekly).
* Microsoft security updates relating to Core Audio, Media Foundation, and Frame Server (checked on monthly Patch Tuesday).
* Assessments of reported vulnerabilities in `sicherheit/bewertungen.toml` (from 0.1.0, status `betroffen`, `nicht_betroffen`, `behoben`, `in_arbeit`; basis for VEX).

## Deadlines and Status Indicator

| Status | Meaning | Deadline |
|---|---|---|
| GREEN | nothing open | – |
| ORANGE | unassessed advisories, licence errors | assess within 7 days |
| RED | open or unassessed vulnerability, secret in repository | immediate; remediation critical 7 days, high 30 days |

## Reporting to Authorities (Art. 14 and Art. 15)

**Voluntary for somika:** Because the CRA does not apply ([01](01-einstufung-und-konformitaetsbewertung.md)), there is no mandatory reporting obligation under Art. 14. PPC nevertheless reports **voluntarily under Art. 15** via the same platform and following the same timelines, because this helps users and would be mandatory anyway in the event of a commercial activity. Procedure as follows.

In the event of an **actively exploited vulnerability** contained in somika or a **severe incident having an impact on the security** of somika, the manufacturer submits notifications via the **single reporting platform** (ENISA, Art. 16) to the CSIRT designated as coordinator (Austria: **CERT.at** as the nationally designated CSIRT for the manufacturer's main establishment) and to ENISA:

| Deadline | Content |
|---|---|
| **24 hours** of becoming aware | Early warning (for incidents: suspected unlawful or malicious act; Member States in which the product has been made available) |
| **72 hours** | Notification with general information, nature of exploitation, corrective/mitigating measures, sensitivity/confidentiality |
| **14 days** after a corrective measure is available (vulnerability) or **1 month** after the notification (incident) | Final report: description, severity, impact, root cause, corrective measures |

In addition, **users** are informed without undue delay about the vulnerability/incident and risk-mitigation measures (Art. 14(8)), for somika via GitHub Security Advisory, release notes, and the project page.

## Third-Party Components

If PPC identifies a vulnerability in `windows-rs`, in Windows, or in a driver, PPC reports it to the responsible maintainer/vendor (Microsoft MSRC, hardware manufacturer) (Art. 13(6)).

## Record-Keeping

Every report, assessment, remediation, and authority notification is documented in `sicherheit/` (repository) and sealed with the next release.
