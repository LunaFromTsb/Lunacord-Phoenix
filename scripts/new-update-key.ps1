# Makes the owner's minisign key for signing releases (audit finding A1 of 2.4.6). Run once, by the
# owner, on the owner's own computer. The secret key never goes into the repository, GitHub or CI.
#
# Usage: powershell -File scripts/new-update-key.ps1 [-SecretKey <path>]
#
# Writes the public key to crates/phoecord-installer/update-key.pub (commit it) and the secret key,
# encrypted with the password minisign asks for, to -SecretKey (default
# %USERPROFILE%\.minisign\lunacord-phoenix-update.key). Back the secret key and its password up offline: a
# lost key means installed copies cannot be updated automatically until they are reinstalled by hand.
# Needs minisign (winget install jedisct1.minisign).
param(
    [string]$SecretKey = (Join-Path $env:USERPROFILE '.minisign\lunacord-phoenix-update.key'),
    [switch]$Rotate
)
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')

# minisign from PATH, or the x64 build winget unpacks (its alias is not always on PATH).
function Find-Minisign {
    $c = Get-Command minisign -ErrorAction SilentlyContinue
    if ($c) { return $c.Source }
    $w = Join-Path $env:LOCALAPPDATA 'Microsoft\WinGet\Packages\jedisct1.minisign_Microsoft.Winget.Source_8wekyb3d8bbwe\minisign-win64\x86_64\minisign.exe'
    if (Test-Path $w) { return $w }
    throw 'minisign not found: winget install jedisct1.minisign'
}
$minisign = Find-Minisign
if (Test-Path $SecretKey) {
    throw "$SecretKey already exists; refusing to replace a release key"
}
$pub = 'crates/phoecord-installer/update-key.pub'
if ((Get-Content $pub | Where-Object { $_.Trim() }).Count -gt 1 -and -not $Rotate) {
    throw "$pub already holds a key; replacing it cuts every installed copy off automatic updates"
}

New-Item -ItemType Directory -Force (Split-Path $SecretKey) | Out-Null
# Generate to a temporary public file so a cancelled prompt preserves the old public key.
$pendingPublic = Join-Path (Split-Path $SecretKey) 'lunacord-update-pending.pub'
if (Test-Path $pendingPublic) { throw "pending public key already exists: $pendingPublic" }
if ($Rotate) {
    Write-Host 'Replacing the release key. Rebuild Windows before signing; existing installs need a manual reinstall.'
}
& $minisign -G -E -p $pendingPublic -s $SecretKey
if ($LASTEXITCODE -ne 0) { throw 'minisign -G failed; the committed public key was preserved' }
if ((Get-Content $pendingPublic | Where-Object { $_.Trim() }).Count -lt 2) { throw 'minisign did not produce a public key' }
$keyLine = @(Get-Content $pendingPublic | Where-Object { $_.Trim() -and -not $_.StartsWith('untrusted comment:') })[0]
$keyBytes = [Convert]::FromBase64String($keyLine)
if ($keyBytes.Length -ne 42 -or $keyBytes[0] -ne 69 -or $keyBytes[1] -ne 100) {
    throw 'Generated public key is not Ed25519; committed public key was preserved'
}
Copy-Item -LiteralPath $pendingPublic -Destination $pub -Force
Remove-Item -LiteralPath $pendingPublic

Write-Host ""
Write-Host "public key: $pub (commit it)"
Write-Host "secret key: $SecretKey (back it up offline with its password; never commit or upload it)"
