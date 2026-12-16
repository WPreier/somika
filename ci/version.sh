#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Prüft, dass die Versionsnummer überall gleich ist (docs/05-versionierung.md):
#   VERSION, oberster CHANGELOG-Eintrag („## [X.Y.Z] (TT.MM.JJJJ)“), README-Kopfzeile („Version X.Y.Z“),
#   ab 0.1.0 zusätzlich Cargo.toml ([package] version).
# Mit --tag zusätzlich: Tag vX.Y.Z zeigt auf HEAD.
set -euo pipefail
cd "$(dirname "$0")/.."
fehler=0
melde() { echo "FEHLER: $*" >&2; fehler=1; }

version=$(tr -d ' \r\n' < VERSION)
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]] || melde "VERSION: keine semantische Version: '$version'"

kopf=$(grep -m1 -E '^## \[?[0-9]' CHANGELOG.md)
changelog=$(sed -E 's/^## \[?([^] ]+)\]?.*/\1/' <<<"$kopf")
[ "$changelog" = "$version" ] || melde "CHANGELOG.md: oberster Eintrag $changelog, VERSION $version"
grep -qE '\([0-9]{1,2}\.[0-9]{1,2}\.[0-9]{4}\)' <<<"$kopf" || melde "CHANGELOG.md: oberster Eintrag ohne Datum (TT.MM.JJJJ)"
grep -q "Version $version" README.md || melde "README.md: „Version $version“ fehlt in der Kopfzeile"

if [ -f Cargo.toml ]; then
  cargo=$(sed -n '/^\[package\]/,/^\[/{s/^version *= *"\(.*\)"/\1/p}' Cargo.toml)
  [ "$cargo" = "$version" ] || melde "Cargo.toml: $cargo statt $version"
fi

if [ "${1:-}" = "--tag" ]; then
  ziel=$(git rev-parse -q --verify "refs/tags/v$version^{commit}" || true)
  [ "$ziel" = "$(git rev-parse HEAD)" ] || melde "Tag v$version fehlt oder zeigt nicht auf HEAD"
fi

[ "$fehler" = 0 ] && echo "Version $version einheitlich."
exit "$fehler"
