# Windows release packages

Lunacord Phoenix releases are Windows 10/11 x64 only. The setup is an NSIS executable built
by `cargo-packager` from `crates/lunacord-installer-gui/Cargo.toml`; the portable Windows ZIP is
built by `scripts/package/windows-zip.sh`. GitHub Releases contains only these Windows assets plus
their checksums.

## Build locally

From the repository root, install cargo-packager if needed and build the installer:

```powershell
cargo install cargo-packager --locked --version 0.11.8
Set-Location crates/lunacord-installer-gui
cargo packager --release -f nsis
Set-Location ../..
```

The setup and portable ZIP include `lunacord-phoenix.exe`, `lunacord-phoenix-installer.exe`, and
`loader/version.dll`. The CI release workflow runs on Windows and verifies the installer and ZIP
before creating a draft release. The owner signs `SHA256SUMS` locally with the minisign key before
publishing.

## Artwork

`python scripts/package/make_art.py` creates `phoenix-icon.ico` from
`crates/lunacord-installer-gui/assets/icon/lunacord-phoenix.png` for the Discord Phoenix client.
The installer GUI keeps the original flame icon in `icon.ico` and uses the matching flame artwork
for its NSIS pages.
