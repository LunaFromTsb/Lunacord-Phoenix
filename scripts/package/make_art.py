"""Render the app icon and installer artwork from the supplied Lunacord Phoenix logo PNG.

Needs Pillow. Run it after the logo changes and commit the Windows assets it writes.

    python scripts/package/make_art.py
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[2]
GUI = ROOT / "crates/phoecord-installer-gui/assets"
LOGO = GUI / "icon/lunacord-phoenix.png"
FONT = GUI / "fonts/Onest-SemiBold.ttf"
FONT_REGULAR = GUI / "fonts/Onest-Regular.ttf"
OUT = GUI / "installer"

# The window's palette (src/theme.rs).
BG = (0x0E, 0x0A, 0x0B)
TEXT = (0xF6, 0xED, 0xEE)
MUTED = (0xA8, 0x94, 0x9A)
ACCENT = (0xA3, 0x18, 0x2F)


def render(size: int) -> Image.Image:
    return Image.open(LOGO).convert("RGBA").resize((size, size), Image.Resampling.LANCZOS)


def glow(size: tuple[int, int], center: tuple[int, int], radius: int, alpha: int) -> Image.Image:
    layer = Image.new("RGBA", size, (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    x, y = center
    d.ellipse((x - radius, y - radius, x + radius, y + radius), fill=(*ACCENT, alpha))
    return layer.filter(ImageFilter.GaussianBlur(radius / 2))


def canvas(w: int, h: int, mark_at: tuple[int, int], mark: int) -> Image.Image:
    im = Image.new("RGBA", (w, h), (*BG, 255))
    im = Image.alpha_composite(im, glow((w, h), mark_at, int(mark * 1.1), 150))
    icon = render(mark)
    im.alpha_composite(icon, (mark_at[0] - mark // 2, mark_at[1] - mark // 2))
    return im


def text(im: Image.Image, xy, s: str, size: int, fill, font=FONT, anchor="la") -> None:
    ImageDraw.Draw(im).text(xy, s, font=ImageFont.truetype(str(font), size), fill=fill, anchor=anchor)


def bmp(im: Image.Image, name: str) -> None:
    im.convert("RGB").save(OUT / name, "BMP")


def main() -> int:
    if not LOGO.is_file():
        print(f"logo source is missing: {LOGO}")
        return 1
    OUT.mkdir(parents=True, exist_ok=True)
    # Windows app icon.
    render(256).save(GUI / "icon/icon-256.png")
    render(1024).save(GUI / "icon/icon-1024.png")
    render(1024).save(
        GUI / "icon/icon.ico",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )

    # NSIS: welcome / finish sidebar (164x314) and page header (150x57).
    side = canvas(164, 314, (82, 120), 72)
    text(side, (82, 186), "Lunacord Phoenix", 20, TEXT, anchor="ma")
    text(side, (82, 214), "Discord, your way", 11, MUTED, FONT_REGULAR, anchor="ma")
    bmp(side, "nsis-sidebar.bmp")
    head = canvas(150, 57, (124, 28), 34)
    bmp(head, "nsis-header.bmp")
    print("written:", ", ".join(sorted(p.name for p in OUT.iterdir())))
    return 0


if __name__ == "__main__":
    sys.exit(main())
