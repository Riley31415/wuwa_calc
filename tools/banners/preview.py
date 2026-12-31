"""The resonators page's previews: python tools/banners/preview.py [id ...] (all without ids) writes assets/webp/banners/preview/<id>@<scale>x.webp."""
import sys
from pathlib import Path

from PIL import Image, ImageFilter

ROOT = Path(__file__).resolve().parents[2]
WIDTH, HEIGHT = 270, 90
SCALES = (1, 1.5, 2)
UPPER, LOWER = 1 / 3, 2 / 3
ACROSS = .64
ZOOMED = .75

# id: (the face across and down the art, where its eyes go down the ad, the share of the art's width that 360 px would show)
FACES = {
    1104: (.545, .345, UPPER, ZOOMED), 1105: (.545, .34, UPPER, ZOOMED), 1107: (.645, .365, UPPER, ZOOMED),
    1108: (.585, .51, UPPER, ZOOMED), 1109: (.61, .245, UPPER, ZOOMED), 1110: (.625, .285, UPPER, ZOOMED),
    1203: (.695, .36, UPPER, ZOOMED), 1205: (.45, .235, UPPER, ZOOMED), 1206: (.625, .255, UPPER, ZOOMED),
    1207: (.58, .505, UPPER, ZOOMED), 1208: (.59, .30, UPPER, ZOOMED), 1209: (.69, .28, UPPER, ZOOMED),
    1210: (.685, .42, LOWER, ZOOMED), 1211: (.57, .30, UPPER, ZOOMED), 1212: (.60, .27, UPPER, ZOOMED),
    1213: (.685, .33, UPPER, ZOOMED), 1301: (.455, .33, UPPER, ZOOMED), 1302: (.48, .365, UPPER, ZOOMED),
    1304: (.50, .435, UPPER, ZOOMED), 1305: (.573, .205, UPPER, ZOOMED), 1306: (.585, .33, UPPER, ZOOMED),
    1308: (.585, .395, UPPER, ZOOMED), 1309: (.5, .31, UPPER, 1), 1311: (.586, .475, UPPER, ZOOMED),
    1312: (.62, .345, UPPER, ZOOMED), 1404: (.62, .285, UPPER, ZOOMED),
    1405: (.65, .235, UPPER, ZOOMED),
    1406: (.5, .31, UPPER, 1), 1407: (.575, .36, UPPER, ZOOMED), 1409: (.62, .345, UPPER, ZOOMED),
    1410: (.645, .28, UPPER, ZOOMED), 1411: (.54, .235, UPPER, ZOOMED), 1412: (.60, .285, UPPER, ZOOMED),
    1413: (.58, .365, UPPER, ZOOMED), 1501: (.5, .31, UPPER, 1), 1503: (.605, .41, UPPER, ZOOMED),
    1505: (.455, .235, UPPER, ZOOMED), 1506: (.56, .425, UPPER, ZOOMED), 1507: (.51, .39, UPPER, ZOOMED),
    1508: (.63, .25, UPPER, ZOOMED), 1509: (.58, .265, UPPER, ZOOMED), 1510: (.605, .445, UPPER, ZOOMED),
    1511: (.69, .305, UPPER, ZOOMED), 1512: (.655, .54, UPPER, ZOOMED), 1513: (.69, .42, UPPER, .6),
    1603: (.50, .705, LOWER, ZOOMED), 1604: (.5, .31, UPPER, 1), 1606: (.625, .40, UPPER, ZOOMED),
    1607: (.585, .335, UPPER, ZOOMED), 1608: (.52, .46, LOWER, 1), 1610: (.595, .31, UPPER, ZOOMED),
    1102: (.54, .215, LOWER, 1), 1103: (.61, .178, LOWER, 1), 1106: (.41, .275, LOWER, 1),
    1202: (.60, .205, LOWER, 1), 1204: (.50, .20, LOWER, 1), 1303: (.60, .165, LOWER, 1),
    1307: (.39, .255, LOWER, 1), 1402: (.55, .21, LOWER, 1), 1403: (.44, .19, LOWER, 1),
    1504: (.49, .285, LOWER, 1), 1601: (.37, .19, LOWER, 1), 1602: (.47, .187, LOWER, 1),
    7101: (.49, .112, UPPER, .57),
    "amethyst": (.721, .329, UPPER, .65), "april": (.461, .232, UPPER, .7), "cairn": (.599, .344, UPPER, .6),
    "gordia": (.515, .207, UPPER, ZOOMED), "iya": (.5125, .266, UPPER, ZOOMED), "simulsys": (.495, .308, UPPER, .7),
}
# the left edge of an art whose drip has its name printed on, past the lettering
PAST_NAME = {1213: .2, 1513: .37, "amethyst": .31, "cairn": .25}
ROVERS = {1309, 1406, 1501, 1604}


def art_of(id_: int | str) -> Image.Image:
    source, static = ROOT / "assets" / "raw" / "banners", ROOT / "assets" / "webp" / "banners" / "static" / str(id_)
    drip = source / "drip" / f"{1501 if id_ in ROVERS else id_}.webp"
    for art in (drip, source / "drip" / f"{id_}_alt.webp"):
        if art.exists():
            return Image.open(art).convert("RGB")
    if not static.exists():
        return Image.open(source / "posters" / f"{id_}.webp").convert("RGB")
    backdrop, art = (Image.open(static / f"{layer}.webp") for layer in ("backdrop", "art"))
    return Image.alpha_composite(backdrop.convert("RGBA"), art).convert("RGB")


def save_preview(id_: int | str) -> None:
    art, (x, y, place, share) = art_of(id_), FACES[id_]
    width = art.width * share * WIDTH / 360
    height = width * HEIGHT / WIDTH
    left = min(max(x * art.width - ACROSS * width, PAST_NAME.get(id_, 0) * art.width), art.width - width)
    top = min(max(y * art.height - place * height, 0), art.height - height)
    for scale in SCALES:
        size = round(WIDTH * scale), round(HEIGHT * scale)
        preview = art.resize(size, Image.LANCZOS, (left, top, left + width, top + height))
        preview.filter(ImageFilter.UnsharpMask(.6, 50, 0)).save(
            ROOT / "assets" / "webp" / "banners" / "preview" / f"{id_}@{scale}x.webp", quality=95, method=6)
    print(id_, f"eyes at {(y * art.height - top) / height:.2f}")


(ROOT / "assets" / "webp" / "banners" / "preview").mkdir(exist_ok=True)
for resonator in [int(a) if a.isdigit() else a for a in sys.argv[1:]] or FACES:
    save_preview(resonator)
