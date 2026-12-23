> [Deutsch](../08-sbom.md) | **English**

# 08 SBOM and Supply Chain

* **Format:** CycloneDX 1.6 (JSON), conforms to BSI TR-03183-2 (components with name, version, licence, manufacturer/supplier, SHA-512 hash, dependency relationships).
* **Generation:** from 0.1.0 automatically in CI using `cargo cyclonedx --format json --spec-version 1.6`, enriched with manufacturer information; `cargo auditable build` additionally embeds the dependency list inside the `.exe`.
* **Storage:** `sbom/somika-X.Y.Z.cdx.json` in the repository and attached to the release, sealed via PPC-Seal.
* **Build script:** `bash ci/sbom.sh` (since 0.0.3) invokes `cargo cyclonedx` and adds manufacturer, authors, and the marker indicating which crates are used only at build time (`scope: excluded`). Local paths of the build machine are replaced by the package URL.
* **As of 0.0.3:** [sbom/somika-0.0.3.cdx.json](../../sbom/somika-0.0.3.cdx.json) with 17 components, all MIT OR Apache-2.0 (`unicode-ident` additionally Unicode-3.0):
  * **in `somika.exe`:** `windows`, `windows-core`, `windows-link`, `windows-result`, `windows-strings`, `windows-collections`, `windows-future`, `windows-numerics`, `windows-reference`, `windows-threading`, `windows-time` (all Microsoft, 0.101.0),
  * **build-time only:** `windows-implement`, `windows-interface` (Microsoft), `proc-macro2`, `quote`, `syn`, `unicode-ident` (David Tolnay et al.).
* 0.0.1 and 0.0.2 did not yet contain an executable: [sbom/somika-0.0.1.cdx.json](../../sbom/somika-0.0.1.cdx.json) with no components.
* Build tools (not in the `.exe`): Rust toolchain, `cargo-deny`, `cargo-cyclonedx`, `cargo-auditable` 0.7.8 (from 0.1.11).
* **Due diligence for components (Art. 13(5)):** provenance from crates.io with checksum in `Cargo.lock`, licence check (`deny.toml`: MIT, Apache-2.0, Unicode-3.0 only), RustSec check, maintenance verification (Microsoft, regular releases).
