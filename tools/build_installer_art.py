from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
ICON = Image.open(ROOT / "src-tauri/icons/icon.png").convert("RGBA")
OUT = ROOT / "src-tauri/icons"
RED, MID, BLACK = (255, 0, 51), (122, 0, 24), (10, 10, 10)


def gradient(size):
    w, h = size
    image = Image.new("RGB", size)
    px = image.load()
    for y in range(h):
        for x in range(w):
            t = (x / max(1, w - 1) * 0.62 + y / max(1, h - 1) * 0.38)
            if t < 0.52:
                u = t / 0.52
                a, b = RED, MID
            else:
                u = (t - 0.52) / 0.48
                a, b = MID, BLACK
            px[x, y] = tuple(round(a[c] * (1 - u) + b[c] * u) for c in range(3))
    return image


def font(size, bold=False):
    file = Path(r"C:\Windows\Fonts") / ("segoeuib.ttf" if bold else "segoeui.ttf")
    return ImageFont.truetype(str(file), size)


def save(image, name):
    image.convert("RGB").save(OUT / name, format="BMP")


header = gradient((150, 57))
draw = ImageDraw.Draw(header)
mark = ICON.resize((44, 44), Image.Resampling.LANCZOS)
header.paste(mark, (7, 6), mark)
draw.text((57, 15), "Zelux75", font=font(20, True), fill=(255, 255, 255))
draw.line((0, 56, 149, 56), fill=RED, width=2)
save(header, "installer-header.bmp")

sidebar = gradient((164, 314))
mark = ICON.resize((136, 136), Image.Resampling.LANCZOS)
sidebar.paste(mark, ((164 - 136) // 2, 36), mark)
draw = ImageDraw.Draw(sidebar)
draw.text((82, 194), "Zelux75", font=font(24, True), fill=(255, 255, 255), anchor="mm")
draw.text((82, 225), "RGB KEYBOARD STUDIO", font=font(9, True), fill=(255, 175, 190), anchor="mm")
draw.line((28, 250, 136, 250), fill=(255, 0, 51), width=2)
draw.text((82, 274), "Thai + English", font=font(12), fill=(245, 224, 230), anchor="mm")
save(sidebar, "installer-sidebar.bmp")

banner = gradient((493, 58))
mark = ICON.resize((46, 46), Image.Resampling.LANCZOS)
banner.paste(mark, (8, 6), mark)
draw = ImageDraw.Draw(banner)
draw.text((65, 15), "Zelux75", font=font(23, True), fill=(255, 255, 255))
save(banner, "wix-banner.bmp")

dialog = gradient((493, 312))
mark = ICON.resize((230, 230), Image.Resampling.LANCZOS)
dialog.paste(mark, ((493 - 230) // 2, 24), mark)
draw = ImageDraw.Draw(dialog)
draw.text((246, 272), "RGB LIGHTING  ·  STUDIO  ·  SCRIPTS", font=font(12, True), fill=(255, 205, 215), anchor="mm")
save(dialog, "wix-dialog.bmp")
