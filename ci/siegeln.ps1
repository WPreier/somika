# SPDX-License-Identifier: Apache-2.0
# Versiegelt die Hashes einer somika-Version bei PPC-Seal (https://seals.ppc.at, API v1)
# und holt die Nachweise ab. PowerShell 7 oder neuer.
#
#   $env:SOMIKA_SEAL_CLIENT = "<Mandanten-Kennung>"        # PPC-Client (UUID)
#   $env:SOMIKA_SEAL_SCHLUESSEL = "<64 hex>"                # HMAC-Schlüssel, nie in Dateien ablegen
#   pwsh ci/siegeln.ps1                                     # Hashes der aktuellen VERSION einreichen
#   pwsh ci/siegeln.ps1 -Bundle ..\somika-0.0.1.bundle      # zusätzlich den Hash des Git-Bundles
#   pwsh ci/siegeln.ps1 -Nachweise                          # Nachweise nach siegel/nachweise/<VERSION>/
param(
  [string]$Version = (Get-Content (Join-Path $PSScriptRoot '..' 'VERSION') -Raw).Trim(),
  [string]$Bundle,
  [switch]$Nachweise,
  [string]$Basis = 'https://seals.ppc.at'
)
$ErrorActionPreference = 'Stop'
$client = $env:SOMIKA_SEAL_CLIENT
$schluessel = $env:SOMIKA_SEAL_SCHLUESSEL
if (-not $client -or -not $schluessel) { throw 'SOMIKA_SEAL_CLIENT und SOMIKA_SEAL_SCHLUESSEL setzen (siehe docs/05-versionierung.md).' }

$wurzel = Join-Path $PSScriptRoot '..'
$liste = Join-Path $wurzel "siegel/somika-$Version.json"
if (-not (Test-Path $liste)) { throw "$liste fehlt: zuerst bash ci/siegel-liste.sh" }
$daten = Get-Content $liste -Raw | ConvertFrom-Json
$hashes = @($daten.dateien | ForEach-Object { $_.sha256 })
$hashes += (Get-FileHash -Algorithm SHA256 $liste).Hash.ToLower()          # die Liste selbst
if ($Bundle) { $hashes += (Get-FileHash -Algorithm SHA256 $Bundle).Hash.ToLower() }
$hashes = $hashes | Sort-Object -Unique

function Hex([byte[]]$b) { -join ($b | ForEach-Object { $_.ToString('x2') }) }
function Anfrage([string]$methode, [string]$pfad, [string]$rumpf) {
  $zeit = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds().ToString()
  $nonce = [guid]::NewGuid().ToString('N')
  $rumpfHash = Hex ([System.Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($rumpf)))
  $text = "$methode`n$pfad`n$zeit`n$nonce`n$rumpfHash"
  $hmac = [System.Security.Cryptography.HMACSHA256]::new([Convert]::FromHexString($schluessel))
  $signatur = Hex ($hmac.ComputeHash([Text.Encoding]::UTF8.GetBytes($text)))
  $koepfe = @{ 'PPC-Client' = $client; 'PPC-Zeit' = $zeit; 'PPC-Nonce' = $nonce; 'PPC-Signatur' = $signatur }
  if ($methode -eq 'POST') {
    Invoke-RestMethod -Method Post -Uri "$Basis$pfad" -Headers $koepfe -ContentType 'application/json' -Body $rumpf
  } else {
    Invoke-RestMethod -Method Get -Uri "$Basis$pfad" -Headers $koepfe
  }
}

if (-not $Nachweise) {
  for ($i = 0; $i -lt $hashes.Count; $i += 1000) {
    $teil = $hashes[$i..([Math]::Min($i + 999, $hashes.Count - 1))]
    $rumpf = @{ hashes = $teil; bezug = "somika-$Version" } | ConvertTo-Json -Compress
    $antwort = Anfrage 'POST' '/v1/hashes' $rumpf
    "{0} Hashes angenommen, nächster Checkpoint {1}" -f $antwort.angenommen.Count, $antwort.naechster_checkpoint
  }
} else {
  $ordner = Join-Path $wurzel "siegel/nachweise/$Version"
  New-Item -ItemType Directory -Force $ordner | Out-Null
  foreach ($h in $hashes) {
    $n = Anfrage 'GET' "/v1/nachweis/$h" ''
    $n | ConvertTo-Json -Depth 10 | Set-Content -Encoding utf8NoBOM (Join-Path $ordner "$h.json")
  }
  "$($hashes.Count) Nachweise in $ordner"
}
