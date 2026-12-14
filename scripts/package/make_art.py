"""Build the Phoenix client icon without changing Lunacord's original flame branding.

Needs Pillow. Run after changing the supplied Discord/Phoenix logo:

    python scripts/package/make_art.py

The installer/app GUI continue to use icon.ico (the original fire mark). Only the Phoenix
client executable uses phoenix-icon.ico.
"""

import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
ICON_DIR = ROOT / "crates/phoecord-installer-gui/assets/icon"
SOURCE = ICON_DIR / "lunacord-phoenix.png"
OUTPUT = ICON_DIR / "phoenix-icon.ico"


def main() -> int:
    if not SOURCE.is_file():
        print(f"Phoenix logo source is missing: {SOURCE}")
        return 1
    with Image.open(SOURCE) as source:
        source.convert("RGBA").resize((256, 256), Image.Resampling.LANCZOS).save(
            OUTPUT,
            sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
        )
    print(f"written: {OUTPUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
