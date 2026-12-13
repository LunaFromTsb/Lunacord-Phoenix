#!/usr/bin/env bash
# Rename cargo-packager outputs to the public Lunacord Phoenix release names.
# Windows NSIS keeps the versioned binary-derived name; other installers retain version and arch.
set -euo pipefail
cd "${1:-target/packages}"
shopt -s nullglob
for f in lunacord-phoenix-installer_*.dmg lunacord-phoenix-installer_*.deb; do
  mv -f -- "$f" "Lunacord_${f#lunacord-phoenix-installer_}"
  echo "Lunacord_${f#lunacord-phoenix-installer_}"
done
for f in phoecord-*-*.x86_64.rpm; do
  v=${f#phoecord-}
  v=${v%-*.x86_64.rpm}
  mv -f -- "$f" "Lunacord_${v}_x86_64.rpm"
  echo "Lunacord_${v}_x86_64.rpm"
done
