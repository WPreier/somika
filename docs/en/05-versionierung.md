> [Deutsch](../05-versionierung.md) | **English**

# 5 Versioning, Backup, Sealing

Applies as in ppc-sealservice and PPCShop (specified by Wolfgang Preier). Established for somika on 2026-12-16.

## Rules

* **Semantic versions** `MAJOR.MINOR.PATCH`, **starting at 0.0.1**. Before 1.0.0: MINOR for new features (milestones M1 through M5), PATCH for fixes, documentation, CI, and preliminary experiments. From 1.0.0 onward: MAJOR for breaking changes (e.g., new minimum Windows version), MINOR for features, PATCH for fixes and **security updates**.
* **One number everywhere:** `VERSION`, header line in `README.md`, top entry in `CHANGELOG.md` (with date), from 0.1.0 onward also `Cargo.toml`/`Cargo.lock` and the version resource of the `.exe` (implemented from 0.0.20 onward: `build.rs` writes it from the version in `Cargo.toml`; CI and the release workflow compare it against `VERSION`). `ci/version.sh` checks this on every push.
* **Every change** in `main` gets a new version and a CHANGELOG entry recording who, what, when, and the task.
* **Commit and push directly to `main`** (no pull-request branches in main development).
* **Author:** Commits carry the manufacturer as author and `Co-Authored-By: Claude` as co-author.

## Change Workflow

1. Change and documentation in the same commit.
2. Bump the version (`VERSION`, README, CHANGELOG; from 0.1.0 onward `Cargo.toml` + `cargo update -w`).
3. `bash ci/version.sh` (from 0.1.0 onward additionally `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`).
4. Commit and push to `main`.
5. **Release and tag** (from 0.0.19 onward): The workflow `.github/workflows/release.yml` detects the changed `VERSION`, runs checks and builds again, and creates the GitHub release `vX.Y.Z` along with its tag (`.exe` for x64 and ARM64, `SHA256SUMS`, security report, SBOM, seal list). Up to 0.0.18, annotated tags were created manually; they are stored in the Git bundles in Google Drive (uploading tags was blocked from Claude's working environment) and can be pushed later by the manufacturer using `git push origin --tags` from a bundle clone.
6. **Backup** in Google Drive (below).
7. **Sealing** with PPC-Seal (below).

## Backup in Google Drive

Folder **somika** in Google Drive. Per version:

* `somika-X.Y.Z.bundle`: Git bundle containing all branches and tags (`git bundle create somika-X.Y.Z.bundle --all`, `git bundle verify …`). Restore: `git clone .\somika-X.Y.Z.bundle somika`.
* `somika-X.Y.Z-siegel.json`: list of sealed hashes (see below).

Older files remain in place.

## Sealing with PPC-Seal (seals.ppc.at)

Step-by-step instructions with access as an external user: [08-ppc-seal.md](08-ppc-seal.md). Summary:

Goal: prove that the plan, documentation, CRA records, and code of a version existed in exactly this form at a specific point in time (CRA Art. 13(13): retention of technical documentation for 10 years). **Only SHA-256 hashes** leave the premises, never the files themselves.

1. `bash ci/siegel-liste.sh` generates `siegel/somika-X.Y.Z.json`: SHA-256 of every versioned file, sorted, excluding the `siegel/` folder itself. The list is committed with the version. The script in step 2 additionally seals the hash of the list and (with `-Bundle`) that of the Git bundle.
2. Use `ci/siegeln.ps1` (PowerShell 7) to send the hashes to `POST https://seals.ppc.at/v1/hashes` (`bezug` = `somika-X.Y.Z`), authenticating with a regular user account—no dedicated tenant for somika (HMAC, see ppc-sealservice `docs/api.md`). The script reads the key from the environment variable `SOMIKA_SEAL_SCHLUESSEL`, never from a file in the repository.
3. After the next checkpoint (≤ 60 s), retrieve the proof (`ppc-nachweis/1`) for each hash using `ci/siegeln.ps1 -Nachweise`; the proofs are stored under `siegel/nachweise/X.Y.Z/` and committed in the next commit.
4. Verify without PPC: using `seal-verify` (ppc-sealservice D2), once available.
