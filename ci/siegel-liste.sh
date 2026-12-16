#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Erzeugt siegel/somika-<VERSION>.json: SHA-256 aller versionierten Dateien (git ls-files),
# ohne den Ordner siegel/ selbst (sonst enthielte die Liste ihren eigenen Hash).
# Die Liste wird mit der Version committet und mit ci/siegeln.ps1 bei PPC-Seal eingereicht.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(tr -d ' \r\n' < VERSION)
ziel="siegel/somika-$version.json"
mkdir -p siegel
{
  printf '{\n  "format": "somika-siegel/1",\n  "produkt": "somika",\n  "version": "%s",\n  "algorithmus": "SHA-256",\n  "dateien": [\n' "$version"
  erst=1
  git ls-files -co --exclude-standard | grep -v '^siegel/' | LC_ALL=C sort | while read -r f; do
    h=$(sha256sum "$f" | cut -d' ' -f1)
    [ $erst = 1 ] || printf ',\n'
    erst=0
    printf '    {"pfad": "%s", "sha256": "%s"}' "$f" "$h"
  done
  printf '\n  ]\n}\n'
} > "$ziel"
echo "$ziel: $(grep -c '"sha256"' "$ziel") Dateien"
