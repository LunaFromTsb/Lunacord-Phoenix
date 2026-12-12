#!/usr/bin/env bash
# Give the installers their release names. cargo-packager names the NSIS .exe and the .deb after the
# main binary (phoecord-installer_<version>_x64-setup.exe, phoecord-installer_<version>_amd64.deb)
# and cargo-generate-rpm writes phoecord-<version>-1.x86_64.rpm; users get Lunacord_<version>_...
# like the .dmg, which already uses the product name. The updater looks for exactly these names
# (`phoecord_installer::update::asset_name`). Run after packaging; idempotent.
# Usage: bash scripts/package/name-files.sh [dir]   (default: target/packages)
set -euo pipefail
cd "${1:-target/packages}"
shopt -s nullglob
for f in phoecord-installer_*.exe phoecord-installer_*.dmg phoecord-installer_*.deb; do
  mv -f -- "$f" "Lunacord_${f#phoecord-installer_}"
  echo "Lunacord_${f#phoecord-installer_}"
done
for f in phoecord-*-*.x86_64.rpm; do
  v=${f#phoecord-}
  v=${v%-*.x86_64.rpm}
  mv -f -- "$f" "Lunacord_${v}_x86_64.rpm"
  echo "Lunacord_${v}_x86_64.rpm"
done
