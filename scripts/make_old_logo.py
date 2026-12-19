"""Dibuja el logo anterior de la app (birrete verde sobre fondo verde claro)
como PNG cuadrado 1024x1024 full-bleed, listo para usarse como icono."""
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets"
S = 4  # supersampling
N = 1024

BG = (242, 250, 245)     # #F2FAF5 (fondo del antiguo recuadro)
BORDER = (214, 238, 223)  # #D6EEDF
GREEN = (22, 150, 84)     # #169654
WHITE = (255, 255, 255)

img = Image.new("RGB", (N * S, N * S), BORDER)
d = ImageDraw.Draw(img)
# Fondo completo con marco fino
d.rectangle([0, 0, N * S - 1, N * S - 1], fill=BG)


def sc(v):
    return v * S


# Birrete (misma geometría que el icono pintado antiguo, size = 560)
size = 560.0
w = size * 0.5
cx = N / 2.0
cy = N / 2.0 + 8.0

# Base del birrete (rectángulo redondeado: arriba poco, abajo mucho)
bx0, bx1 = cx - w * 0.42, cx + w * 0.42
by0, by1 = cy + w * 0.16, cy + w * 0.62
r_bot = min(10.0 * (size / 30.0), (by1 - by0) / 2.0)
r_top = 2.0 * (size / 30.0)
d.rounded_rectangle([sc(bx0), sc(by0), sc(bx1), sc(by1)], radius=sc(min(r_bot, r_top)), fill=GREEN)
# Suavizar esquinas inferiores más redondas: tapar con dos rectángulos + óvalos
# (la base queda como en el icono original: arriba recta, abajo redondeada)
d.rectangle([sc(bx0 + r_bot), sc(by1 - r_bot), sc(bx1 - r_bot), sc(by1)], fill=GREEN)

# Rombo superior
pts = [
    (sc(cx), sc(cy - w * 0.55)),
    (sc(cx + w * 1.05), sc(cy - w * 0.08)),
    (sc(cx), sc(cy + w * 0.40)),
    (sc(cx - w * 1.05), sc(cy - w * 0.08)),
]
d.polygon(pts, fill=GREEN)

# Cuerda y borla
tx = cx + w * 0.98
d.line([(sc(tx), sc(cy - w * 0.08)), (sc(tx), sc(cy + w * 0.42))], fill=GREEN, width=int(sc(2.0 * (size / 30.0))))
r = 2.6 * (size / 30.0)
d.ellipse([sc(tx - r), sc(cy + w * 0.45 - r), sc(tx + r), sc(cy + w * 0.45 + r)], fill=GREEN)

out = img.resize((N, N), Image.LANCZOS)
out.save(OUT / "logo_birrete.png")
out.resize((256, 256), Image.LANCZOS).save(OUT / "logo_birrete_256.png")
print("OK logo anterior -> assets/logo_birrete.png")
