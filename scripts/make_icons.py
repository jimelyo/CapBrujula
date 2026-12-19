"""Genera todos los iconos de la app a partir de assets/logo.png (1024x1024)."""
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets"

src = Image.open(OUT / "logo.png").convert("RGB")
if src.size != (1024, 1024):
    src = src.resize((1024, 1024), Image.LANCZOS)
logo = src

# Icono de ventana para escritorio (RGBA crudo 128x128)
logo.resize((256, 256), Image.LANCZOS).save(OUT / "logo_256.png")
logo.resize((128, 128), Image.LANCZOS).convert("RGBA").tobytes()
(OUT / "icon_128.rgba").write_bytes(logo.resize((128, 128), Image.LANCZOS).convert("RGBA").tobytes())

# .ico multi-resolución para Windows
ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
logo.save(OUT / "app.ico", format="ICO", sizes=ico_sizes)

# Iconos Android (mipmap por densidad)
res = ROOT / "android-res"
for folder, size in [("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)]:
    d = res / f"mipmap-{folder}"
    d.mkdir(parents=True, exist_ok=True)
    logo.resize((size, size), Image.LANCZOS).save(d / "ic_launcher.png")

print("OK: app.ico, icon_128.rgba, logo_256.png, android-res/*")
