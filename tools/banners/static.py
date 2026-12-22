"""Static banners: python tools/banners/static.py [id ...] (all without ids) writes assets/banners/static/<id>/,
for the standard resonators, who have no animated set: art.webp, their see-through convene art, and backdrop.webp, one
of the game's convene backdrops to lay it over, both the whole 16:9 screen."""
import base64
import functools
import http.server
import io
import os
import sys
import threading
from pathlib import Path
from urllib.parse import urlencode

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
EXTRACT = ROOT.parent / "wuwa_extract"
BACKDROPS = "convene/raw/Client/Content/Aki/UI/UIResources/Common/Image/BgCgBig"
PAST_ENTRANCE = 6
# id: (the viewer's entry, the backdrop picked by hand to go with the art)
STANDARD = {
    1104: ("RoleLingyang", "T_LuckdrawBg53"), 1203: ("RoleAnke", "T_LuckdrawBg54"),
    1301: ("RoleKakaluo", "T_LuckdrawBg50"), 1405: ("RoleJianxin", "T_LuckdrawBg52"),
    1503: ("RoleWeilinai", "T_LuckdrawBg03"),
}


def viewer_server() -> http.server.ThreadingHTTPServer:
    sys.path.insert(0, str(EXTRACT / "src"))
    import provider

    class Viewer(http.server.SimpleHTTPRequestHandler):
        def translate_path(self, path):
            parts = path.split("/")
            if parts[1] == "vendor":
                return super().translate_path(path).replace(self.directory, provider.REPO, 1)
            if parts[1] in ("live", "beta"):
                inside = super().translate_path("/" + "/".join(parts[3:]))
                return provider.served_file(parts[1], parts[2], os.path.relpath(inside, self.directory))
            return super().translate_path(path)

        def log_message(self, *args):
            pass

    handler = functools.partial(Viewer, directory=str(EXTRACT / "src"))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def render(screens: list[dict[str, str]]) -> list[Image.Image]:
    """The convene screen at each of the viewer's options."""
    from playwright.sync_api import sync_playwright
    server, drawn = viewer_server(), []
    with sync_playwright() as p:
        browser = p.chromium.launch(channel="chrome", args=["--use-angle=d3d11", "--enable-gpu"])
        page = browser.new_page()
        for options in screens:
            query = urlencode({"still": 1, "side": 2160, **options})
            page.goto(f"http://127.0.0.1:{server.server_port}/convene/banners/index.html?{query}")
            page.wait_for_function("window.stillReady", timeout=30000)
            url = page.evaluate("document.getElementById('c').toDataURL('image/png')")
            screen = Image.open(io.BytesIO(base64.b64decode(url.split(",")[1]))).convert("RGB")
            drawn.append(screen.resize((1920, 1080), Image.LANCZOS))
        browser.close()
    server.shutdown()
    return drawn


def see_through(black: Image.Image, white: Image.Image) -> Image.Image:
    """A drawing's own colour and alpha, from it over black and over white."""
    over_black, over_white = (np.asarray(im, float) for im in (black, white))
    alpha = np.clip(1 - (over_white - over_black).mean(axis=2, keepdims=True) / 255, 0, 1)
    colour = np.clip(over_black / np.maximum(alpha, 1 / 255), 0, 255)
    return Image.fromarray(np.dstack([colour, alpha * 255]).round().astype(np.uint8), "RGBA")


def save_static(ids: list[int]) -> None:
    screens = []
    for id_ in ids:
        name, backdrop = STANDARD[id_]
        art = {"set": f"character/{name}", "back": "", "t": PAST_ENTRANCE}
        screens += [{**art, "ground": "#000000"}, {**art, "ground": "#ffffff"},
                    {**art, "t": 0, "back": f"/live/out/{BACKDROPS}/{backdrop}.png"}]
    drawn = render(screens)
    for k, id_ in enumerate(ids):
        black, white, backdrop = drawn[3 * k:3 * k + 3]
        folder = ROOT / "assets" / "banners" / "static" / str(id_)
        folder.mkdir(parents=True, exist_ok=True)
        see_through(black, white).save(folder / "art.webp", quality=90, method=6)
        backdrop.save(folder / "backdrop.webp", quality=90, method=6)
        print(id_, "static written")


if __name__ == "__main__":
    save_static([int(a) for a in sys.argv[1:]] or list(STANDARD))
