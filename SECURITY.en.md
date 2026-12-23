> [Deutsch](SECURITY.md) | **English**

# Security

Manufacturer (CRA Art. 13): Wolfgang Preier, Penguin Power Communication (PPC), Sportplatzgasse 3, 7441 Pilgersdorf, Austria · https://www.ppc.at · preier@ppc.at.

## Reporting Vulnerabilities

Please report confidentially to **preier@ppc.at** (later `security@ppc.at`, see [Questions](docs/en/06-fragen-und-vorschlaege.md)) or via GitHub: tab **Security** › **"Report a vulnerability"** (Private Vulnerability Reporting, https://github.com/WPreier/somika/security/advisories/new; enabled since 21.12.2026). Please **do not** open a public issue: the repository is public and anyone can see an issue.

* Acknowledgment of receipt within 2 business days, initial assessment within 7 days.
* Remediation depending on severity (CVSS 4.0): critical 7 days, high 30 days, medium/low with the next release.
* Coordinated disclosure after the fix is available; reporters credited on request.
* PPC reports actively exploited vulnerabilities and severe incidents **voluntarily under CRA Art. 15** (somika is open source outside commercial activity; Art. 14 is not mandatory) via the single reporting platform (ENISA, CSIRT: CERT.at): early warning within 24 hours, notification within 72 hours, final report within 14 days after the fix becomes available.

## Published Vulnerabilities

| ID | Description | Affected | Fixed |
|---|---|---|---|
| [GHSA-gxph-9qw3-hvg2](https://github.com/WPreier/somika/security/advisories/GHSA-gxph-9qw3-hvg2) (Finding M4-B1) | DLL planting: DLLs loaded from the folder of somika.exe, from 0.3.4 also with administrator privileges (CWE-427, high) | up to 0.3.10 | 0.3.11 |

All advisories: https://github.com/WPreier/somika/security/advisories

## Supported Versions

| Version | Security updates |
|---|---|
| 0.x (Development) | only the latest version |
| 1.x | 5 years from the release of 1.0.0 (support period, see [cra/en/09-support-zeitraum.md](cra/en/09-support-zeitraum.md)) |

Only **Windows 11 24H2 and later** is supported, for as long as Microsoft supports the respective version.

Detailed procedure: [cra/en/04-schwachstellenbehandlung.md](cra/en/04-schwachstellenbehandlung.md).
