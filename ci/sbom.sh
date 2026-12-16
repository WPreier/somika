#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Erzeugt die SBOM (CycloneDX 1.6, JSON) für somika.exe unter sbom/somika-<VERSION>.cdx.json
# und ergänzt Hersteller, Autoren und den Hinweis, welche Bausteine nur beim Bauen gebraucht werden.
# Braucht: cargo-cyclonedx (cargo install cargo-cyclonedx --locked), python3.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(tr -d ' \r\n' < VERSION)
cargo cyclonedx -f json --spec-version 1.6 --target x86_64-pc-windows-msvc
mkdir -p sbom
python3 - "somika.cdx.json" "sbom/somika-$version.cdx.json" "$(pwd)" <<'PY'
import json, sys
quelle, ziel, ordner = sys.argv[1], sys.argv[2], sys.argv[3]
# Lokale Pfade des Bau-Rechners nicht veröffentlichen: durch die Paket-URL ersetzen.
text = open(quelle, encoding="utf-8").read().replace("path+file://" + ordner + "#", "pkg:github/WPreier/somika@")
d = json.loads(text)
m = d.setdefault("metadata", {})
m["manufacturer"] = {
    "name": "Wolfgang Preier, Penguin Power Communication (PPC)",
    "address": {"country": "AT", "postalCode": "7441", "locality": "Pilgersdorf", "streetAddress": "Sportplatzgasse 3"},
    "url": ["https://www.ppc.at"],
    "contact": [{"name": "Wolfgang Preier", "email": "preier@ppc.at"}],
}
m["authors"] = [{"name": "Wolfgang Preier"}, {"name": "Claude (Anthropic), Mitautor"}]
# Prozedurale Makros laufen nur beim Übersetzen und sind nicht in somika.exe enthalten.
nur_bau = {"proc-macro2", "quote", "syn", "unicode-ident", "windows-implement", "windows-interface"}
for c in d.get("components", []):
    if c.get("name") in nur_bau:
        c["scope"] = "excluded"
        c.setdefault("properties", []).append({"name": "somika:verwendung", "value": "nur beim Bauen (prozedurales Makro), nicht in somika.exe"})
json.dump(d, open(ziel, "w", encoding="utf-8"), ensure_ascii=False, indent=2)
open(ziel, "a", encoding="utf-8").write("\n")
print(f"{ziel}: {len(d.get('components', []))} Komponenten")
PY
rm -f somika.cdx.json
