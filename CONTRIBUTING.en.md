> [Deutsch](CONTRIBUTING.md) | **English**

# Contributing

* **Language:** Documentation and comments in German; code identifiers in German, Windows names (COM interfaces, constants) remain in their original form.
* **Quality:** `cargo fmt`, Clippy without warnings (`-D warnings`). `unsafe` only in the modules under `src/win/` (Windows calls), each site with a `// SICHER:` comment (explaining why the call is sound). Starting with 0.2.0, CI verifies that `unsafe` does not appear anywhere else. No `unwrap`/`expect`/`panic` outside tests.
* **Dependencies:** Only `windows`/`windows-core` (Microsoft). Any additional dependency requires a justification in the CHANGELOG, a license allowed in `deny.toml`, and an assessment according to [cra/en/04-schwachstellenbehandlung.md](cra/en/04-schwachstellenbehandlung.md).
* **Version and CHANGELOG:** Every change to `main` increments the version and gets a CHANGELOG entry (Who, What, When). `ci/version.sh` enforces this.
* **Security vulnerabilities:** Never report as a public issue; instead follow [SECURITY.en.md](SECURITY.en.md).
* **License:** Contributions are licensed under Apache-2.0 (Section 5 of the license). New files carry the header `SPDX-License-Identifier: Apache-2.0`.

Main development commits directly to `main` (manufacturer's policy). External contributions please via Pull Request.
