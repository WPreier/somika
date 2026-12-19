#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Schreibt den Sicherheitsbericht einer Version als Markdown auf die Standardausgabe
# (CRA Anhang I Teil I Nr. 2 a, cra/03 A-01; Release-Workflow M1-6).
#
#   bash ci/sicherheitsbericht.sh [SHA256SUMS] [Ergebnis-cargo-deny]
#
# Inhalt: Version, Commit, Datum, Werkzeuge, Prüfsummen der exe, Abhängigkeiten aus Cargo.lock
# mit Lizenz-Hinweis, Ergebnis von cargo deny (RustSec, Lizenzen, Herkunft), Tests, Hinweise.
set -euo pipefail
cd "$(dirname "$0")/.."
summen="${1:-}"
deny="${2:-nicht ausgeführt}"
version=$(tr -d ' \r\n' < VERSION)
commit=$(git rev-parse HEAD 2>/dev/null || echo unbekannt)
datum=$(date -u '+%Y-%m-%d %H:%M UTC')
rustc_v=$(rustc --version 2>/dev/null || echo unbekannt)
tests=$(grep -rhoE '^\s*#\[test\]' src | wc -l | tr -d ' ')
unsafe_n=$(grep -rhoE '\bunsafe\b' src | wc -l | tr -d ' ')
sicher_n=$(grep -rhoE '// SICHER:' src | wc -l | tr -d ' ')

cat <<KOPF
# Sicherheitsbericht somika $version

| Angabe | Wert |
|---|---|
| Version | $version |
| Commit | \`$commit\` |
| Erstellt | $datum (automatisch im Release-Workflow) |
| Werkzeuge | $rustc_v |
| Hersteller | Wolfgang Preier, Penguin Power Communication (PPC); Mitautor: Claude (Anthropic) |
| Meldung von Schwachstellen | siehe \`SECURITY.md\` im Repository |

## Ergebnis

* **cargo deny check** (bekannte Schwachstellen nach RustSec, zurückgezogene Versionen, Lizenzen, Herkunft): **$deny**
* **Tests:** $tests Testfälle im Quelltext; im Release-Workflow unter Windows x64 ausgeführt.
* **Clippy** mit \`-D warnings\` für x64 und ARM64: bestanden (sonst gäbe es kein Release).
* **Netzwerk:** somika öffnet keine Netzwerkverbindung, hat keinen Update-Mechanismus und keine Telemetrie.
* **Rechte:** Start ohne Administratorrechte (\`asInvoker\`); Änderungen nur in den Einstellungen des angemeldeten Benutzers.
* **DLL-Suchpfad** beim Start gehärtet (nur System32), statische C-Laufzeit.
* \`unsafe\` kommt $unsafe_n-mal im Quelltext vor (Blöcke, \`unsafe fn\`, Rückruffunktionen), nur für Windows-Aufrufe; $sicher_n Begründungen \`// SICHER:\` nach der Regel in \`CONTRIBUTING.md\`.

KOPF

if [ -n "$summen" ] && [ -f "$summen" ]; then
  echo "## Prüfsummen (SHA-256)"
  echo
  echo '```'
  cat "$summen"
  echo '```'
  echo
  echo 'Prüfen unter Windows: `Get-FileHash -Algorithm SHA256 .\somika-'"$version"'-x64.exe`'
  echo
fi

echo "## Abhängigkeiten (aus Cargo.lock)"
echo
echo "| Baustein | Version | Herkunft |"
echo "|---|---|---|"
awk '
  /^\[\[package\]\]/ { if (n != "") print "| " n " | " v " | " q " |"; n=""; v=""; q="eigener Code" }
  /^name = / { gsub(/"/, "", $3); n=$3 }
  /^version = / { gsub(/"/, "", $3); v=$3 }
  /^source = / { q="crates.io" }
  END { if (n != "") print "| " n " | " v " | " q " |" }
' Cargo.lock
echo
echo "Zur Laufzeit gelinkt wird nur \`windows\` mit seinen Teilen (\`windows-core\`, \`windows-link\` …); \`proc-macro2\`, \`quote\`, \`syn\`, \`unicode-ident\` und \`windows-implement\`/\`windows-interface\` laufen nur beim Übersetzen. SBOM: \`somika-$version.cdx.json\` am Release."
