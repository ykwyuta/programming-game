"""ピコのイラストからアプリアイコンを作る。実行: python tools/make-icons.py (Pillow が必要)"""
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "icons"
SIZE = 1024
TOP, BOTTOM = (64, 178, 166), (24, 104, 110)


def cut_out():
    """外側の白背景だけを透明にする（体の白は輪郭線で守られる）"""
    art = Image.open(ROOT / "assets/images/pico_normal.jpg").convert("RGB")
    filled = art.copy()
    key = (255, 0, 255)
    ImageDraw.floodfill(filled, (0, 0), key, thresh=60)
    r, g, b = ImageChops.difference(filled, Image.new("RGB", art.size, key)).split()
    mask = ImageChops.lighter(ImageChops.lighter(r, g), b).point(lambda v: 255 if v else 0)
    mask = mask.filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(0.8))
    art.putalpha(mask)
    return art


def compose(pico, box):
    ramp = Image.linear_gradient("L").resize((SIZE, SIZE))
    icon = Image.composite(Image.new("RGB", ramp.size, BOTTOM), Image.new("RGB", ramp.size, TOP), ramp)
    bust = pico.crop(box).resize((SIZE, SIZE), Image.LANCZOS)
    icon.paste(bust, (0, 0), bust)
    return icon


def rounded(icon):
    mask = Image.new("L", (SIZE * 2, SIZE * 2))
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, SIZE * 2 - 1, SIZE * 2 - 1), SIZE * 0.44, fill=255)
    icon = icon.convert("RGBA")
    icon.putalpha(mask.resize(icon.size, Image.LANCZOS))
    return icon


def save(icon, name, size):
    icon.resize((size, size), Image.LANCZOS).save(OUT / name, optimize=True)


pico = cut_out()
full = compose(pico, (190, 60, 880, 750))
app = rounded(full)
save(app, "icon-192.png", 192)
save(app, "icon-512.png", 512)
save(full, "apple-touch-icon.png", 180)
# 円などに切り抜かれても顔が欠けないよう、余白を多めにとる
save(compose(pico, (135, -50, 935, 750)), "icon-maskable-512.png", 512)
# 小さい表示では顔だけを大きく見せる
rounded(compose(pico, (270, 80, 800, 610))).save(OUT / "favicon.ico", sizes=[(16, 16), (32, 32), (48, 48)])
