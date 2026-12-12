"""A resonator's banner art, static and animated, from download to what the page ships (docs/banners.md).

    python tools/banners/setup.py all 1213:C_AnNa_01  # every step below, in order, for Anna off her client set
    python tools/banners/setup.py banner 1104 1302    # one step; measure/shrink/still/fit/frame take every set when
                                                      # no id given
    python tools/banners/setup.py frame --dry 1108    # print the ground it would pick, write nothing

banner   res/banners/<id>.webp off wuwalab: its uncredited hero art, else its uncredited splash art
set      the game client's luckdraw Spine set (<id>:<folder>, a folder of CLIENT; a plain <id> takes the folder kept
         in sets.json) into res/animated/<id>/, the full-size page kept in tools/banners/full/<id>.webp
measure  tools/banners/sets.json: each set's measurements (node measure.cjs), for shrink and animtest.html
shrink   res/animated/<id>/texture.webp, cut from full/<id>.webp to what the player's 640 canvas draws
still    tools/banners/still/<id>.webp: the set's setup pose as the player draws it, at 1280 off the full page, over
         black and over white (alpha from the two), through animtest.html: needs dev.py's server
fit      the set placed on its banner (tools/banners/fit/fit.json) and res/animated/<id>/plate.webp, the banner
         with the set painted out by LaMa (models/lama.onnx, fetched on first use; needs opencv-python-headless)
frame    the set's firstframe.webp (its first frame over its plate, off the shipped player: needs dev.py's server)
         and its ground colour for animtest.html (its still's mean, into sets.json)

Then add what it prints to src/page/ui/banners.ts: the id to BANNER_ART, and [id, [x, y, w, a]] to ANIMATED_ART.
A set with no banner has no plate, and the page doesn't play it.
"""
import base64
import io
import json
import os
import shutil
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
FULL, FIT, SETS = os.path.join(HERE, "full"), os.path.join(HERE, "fit"), os.path.join(HERE, "sets.json")
STILL = os.path.join(HERE, "still")
ANIMATED, BANNERS = os.path.join(ROOT, "res", "animated"), os.path.join(ROOT, "res", "banners")
WUWALAB = "https://api.wuwalab.com/api/app/characters"
# the client's luckdraw Spine sets as ../wuwa_extract exports them (its scripts/spine_from_json.py): <folder>/ with
# one .skel, one .atlas and its one .png page
CLIENT = os.environ.get("WW_SPINE") or os.path.join(os.path.dirname(ROOT), "wuwa_extract", "out", "spine")
SERVER = "http://127.0.0.1:8731/"
# the Rovers by slug: wuwalab's ids for them are the other gender's
ROVERS = {1309: "roverelectro", 1406: "roveraero", 1501: "roverspectro", 1604: "roverhavoc"}
LAMA = os.path.join(HERE, "models", "lama.onnx")
# LaMa (Apache-2.0) as the OpenCV model zoo exports it: fixed 512x512, RGB in 0..1, RGB out in 0..255
LAMA_URL = "https://huggingface.co/opencv/inpainting_lama/resolve/main/inpainting_lama_2025jan.onnx"


def curl(url: str) -> bytes | None:
    """The body at url, or None for an error or an HTML fallback page (wuwalab answers a miss with one)."""
    out = subprocess.run(["curl", "-sfL", url], capture_output=True)
    body = out.stdout
    if out.returncode or body[:200].lstrip().lower().startswith((b"<!doctype", b"<html", b"<!--")):
        return None
    return body


def banner(id: int) -> None:
    cards = {c["id"]: c for g in json.loads(curl(WUWALAB))["groups"] for c in g["cards"]}
    slug = ROVERS.get(id) or (cards.get(id) or {}).get("slug")
    if not slug:
        print(id, "banner: not on wuwalab")
        return
    # credits per piece; an unlisted kit has no page of its own, only its card's one credit
    detail = curl(f"{WUWALAB}/{slug}")
    art = (json.loads(detail).get("art") or {}) if detail else {}
    card = next((c for c in cards.values() if c["slug"] == slug), {}).get("credit")
    credit = {k: art.get(f"{k}Credit") if detail else card for k in ("hero", "splash")}
    for kind in ("hero", "splash"):
        if credit[kind]:
            print(id, f"banner: {kind} art credited to {credit[kind].get('label')}, skipped")
            continue
        raw = curl(f"https://wuwalab.com/images/characters/{kind}/{slug}.webp")
        if not raw:
            continue
        im = Image.open(io.BytesIO(raw)).convert("RGB")
        if im.width > 1920:
            im = im.resize((1920, round(im.height * 1920 / im.width)), Image.LANCZOS)
        im.save(os.path.join(BANNERS, f"{id}.webp"), "WEBP", quality=80, method=6)
        print(id, f"banner: {slug} {kind} art, {im.size}; add {id} to BANNER_ART")
        return
    print(id, "banner: no uncredited art")


def spine_set(args: list[str]) -> None:
    """Each <id>:<folder> (or plain id, its folder kept in sets.json) copied in, the sets in parallel."""
    sets = json.load(open(SETS)) if os.path.exists(SETS) else {}
    jobs = []
    for arg in args:
        id, _, folder = arg.partition(":")
        folder = folder or sets.get(id, {}).get("client")
        if not folder:
            raise SystemExit(f"{id}: name its client set as {id}:<folder>, a folder of {CLIENT}")
        jobs.append((id, folder))
    with ProcessPoolExecutor() as pool:
        for (id, folder), size in zip(jobs, pool.map(copy_set, *zip(*jobs))):
            sets.setdefault(id, {})["client"] = folder
            print(id, f"animated: client set {folder}, page {size}")
    with open(SETS, "w", newline="\n") as f:
        json.dump(dict(sorted(sets.items())), f, indent=1)


def copy_set(id: str, folder: str) -> str:
    src = os.path.join(CLIENT, folder)
    files = {ext: [f for f in os.listdir(src) if f.endswith(ext)] for ext in (".skel", ".atlas", ".png")}
    if any(len(f) != 1 for f in files.values()):
        raise SystemExit(f"{id}: {src} holds {files}: the player and animtest take one skel, atlas and page")
    (skel,), (atlas,), (png,) = files.values()
    out = os.path.join(ANIMATED, id)
    os.makedirs(out, exist_ok=True)
    os.makedirs(FULL, exist_ok=True)
    shutil.copyfile(os.path.join(src, skel), os.path.join(out, "skel.skel"))
    # the atlas's page line names the page the player fetches
    text = open(os.path.join(src, atlas), encoding="utf-8").read().split("\n")
    text = ["texture.webp" if line.strip() == png else line for line in text]
    open(os.path.join(out, "atlas.atlas"), "w", encoding="utf-8", newline="\n").write("\n".join(text))
    # the full-size page kept aside: shrink cuts the shipped one from it, animtest's full-res mode draws it
    page = Image.open(os.path.join(src, png)).convert("RGBA")
    page.save(os.path.join(FULL, f"{id}.webp"), "WEBP", quality=95, alpha_quality=100, method=4)
    shutil.copyfile(os.path.join(FULL, f"{id}.webp"), os.path.join(out, "texture.webp"))
    return f"{page.width}x{page.height}"


def measure(ids: list[str]) -> dict:
    """sets.json, updated for ids: the shrunk page's width and animtest's full-res canvas side for each set."""
    got = json.loads(subprocess.run(["node", os.path.join(HERE, "measure.cjs"), *ids], capture_output=True,
                                    check=True, text=True).stdout)
    sets = json.load(open(SETS)) if os.path.exists(SETS) else {}
    for id, m in got.items():
        full = Image.open(os.path.join(FULL, f"{id}.webp")).width
        # half the width at which a 1280 canvas draws the lower-quartile texel density 1:1
        k = min(1, 1280 / m["view"] / m["q25"])
        # the canvas side at which the sharpest tenth of it draws 1:1 off the full page, at most 4096
        sets[id] = {**sets.get(id, {}), "shrink": min(full, round(round(m["pageW"] * k) / 2)),
                    "native": min(4096, round(m["view"] * m["q90"] * full / m["pageW"]))}
    with open(SETS, "w", newline="\n") as f:
        json.dump(dict(sorted(sets.items())), f, indent=1)
    return sets


def shrink(ids: list[str]) -> None:
    sets = measure(ids)
    # WebP's slowest method (~50 s for the widest page) is nearly all the time: the sets run in parallel
    with ProcessPoolExecutor() as pool:
        for line in pool.map(shrink_one, ids, [sets[id]["shrink"] for id in ids]):
            print(line)


def shrink_one(id: str, w: int) -> str:
    im = Image.open(os.path.join(FULL, f"{id}.webp"))
    # premultiplied while resampled, so clear texels bleed no colour into their neighbours
    small = im.convert("RGBA").convert("RGBa").resize((w, round(im.height * w / im.width)), Image.LANCZOS)
    small.convert("RGBA").save(os.path.join(ANIMATED, id, "texture.webp"), "WEBP", quality=90, alpha_quality=100,
                               method=6)
    return f"{id} texture: {im.width} -> {w} wide"


def oklab_mean(px: list[tuple]) -> str:
    """The mean of px in OKLab, as #rrggbb."""
    def lab(rgb):
        r, g, b = (v / 12.92 if v <= .04045 else ((v + .055) / 1.055) ** 2.4 for v in (c / 255 for c in rgb))
        l = (.4122214708 * r + .5363325363 * g + .0514459929 * b) ** (1 / 3)
        m = (.2119034982 * r + .6806995451 * g + .1073969566 * b) ** (1 / 3)
        s = (.0883024619 * r + .2817188376 * g + .6299787005 * b) ** (1 / 3)
        return (.2104542553 * l + .7936177850 * m - .0040720468 * s,
                1.9779984951 * l - 2.4285922050 * m + .4505937099 * s,
                .0259040371 * l + .7827717662 * m - .8086757660 * s)
    labs = [lab(p) for p in px]
    L, a, b = (sum(c[k] for c in labs) / len(labs) for k in range(3))
    l, m, s = ((L + .3963377774 * a + .2158037573 * b) ** 3, (L - .1055613458 * a - .0638541728 * b) ** 3,
               (L - .0894841775 * a - 1.2914855480 * b) ** 3)
    lin = (4.0767416621 * l - 3.3077115913 * m + .2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - .3413193965 * s,
           -.0041960863 * l - .7034186147 * m + 1.7076147010 * s)
    enc = (12.92 * c if c <= .0031308 else 1.055 * c ** (1 / 2.4) - .055 for c in (max(0.0, c) for c in lin))
    return "#" + "".join(f"{max(0, min(255, round(c * 255))):02x}" for c in enc)


# the first frame the player draws, read off its canvas in the tick that drew it (.animated goes on there): its
# pixels as drawn, premultiplied sRGB with additive light over alpha, bottom row first
GRAB = """
const get = HTMLCanvasElement.prototype.getContext;
HTMLCanvasElement.prototype.getContext = function (t, o) {
  return get.call(this, t, t.startsWith('webgl') ? { ...o, preserveDrawingBuffer: true } : o);
};
document.addEventListener('DOMContentLoaded', () => new MutationObserver(() => {
  const c = document.querySelector('#stage.animated canvas');
  if (!c || window.__shot) return;
  const gl = c.getContext('webgl2'), px = new Uint8Array(c.width * c.height * 4);
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  gl.readPixels(0, 0, c.width, c.height, gl.RGBA, gl.UNSIGNED_BYTE, px);
  let s = '';
  for (let i = 0; i < px.length; i += 0x8000) s += String.fromCharCode(...px.subarray(i, i + 0x8000));
  window.__shot = [c.width, btoa(s)];
}).observe(document.body, { subtree: true, attributes: true, attributeFilter: ['class'] }));
"""


def frame(ids: list[str], dry: bool) -> None:
    from playwright.sync_api import sync_playwright
    fits = json.load(open(os.path.join(FIT, "fit.json"))) if os.path.exists(os.path.join(FIT, "fit.json")) else {}
    sets = json.load(open(SETS)) if os.path.exists(SETS) else {}
    plated = [i for i in ids
              if fits.get(i, {}).get("place") and os.path.exists(os.path.join(ANIMATED, i, "plate.webp"))]
    if not dry and plated and subprocess.run(["curl", "-sf", "-o", os.devnull, SERVER]).returncode:
        raise SystemExit(f"frame: no server at {SERVER}: start it with python tools/dev.py")
    with sync_playwright() as p:
        browser = p.chromium.launch(args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
        for id in ids:
            # the character's own colour, for animtest's comparison: the still's solid pixels, OKLab mean
            still = Image.open(os.path.join(STILL, f"{id}.webp")).convert("RGBA").resize((320, 320))
            ground = oklab_mean([(r, g, b) for r, g, b, a in still.get_flattened_data() if a == 255])
            if not dry:
                sets.setdefault(id, {})["ground"] = ground
            if not dry and id in plated:
                # the first frame as the canvas draws it over the plate, so the canvas takes over from it unchanged:
                # a 1280 window puts the canvas at its 640 cap
                page = browser.new_page(viewport={"width": 1280, "height": 1280})
                page.add_init_script(GRAB)
                page.goto(f"{SERVER}tools/banners/animtest.html?id={id}&blur=0&behind=plate&frame=stage")
                page.wait_for_function("!!window.__shot", timeout=90000)
                side, data = page.evaluate("window.__shot")
                page.close()
                shot = Image.frombytes("RGBA", (side, side), base64.b64decode(data)).transpose(Image.FLIP_TOP_BOTTOM)
                shot.convert("RGB").save(os.path.join(ANIMATED, id, "firstframe.webp"), "WEBP", quality=85, method=6)
            print(id, f"ground {ground}" + ("" if dry else " (sets.json)")
                  + ("" if dry or id not in plated else ", firstframe.webp written")
                  + ("" if id in plated else ": no plate (run fit), so no firstframe and the page doesn't play it"))
        browser.close()
    if not dry:
        with open(SETS, "w", newline="\n") as f:
            json.dump(dict(sorted(sets.items())), f, indent=1)


def still(ids: list[str]) -> None:
    """Each set's setup pose (every attachment, so the plate's hole covers all the idle shows) as the player draws it at
    1280 off its full page, over black and over white: drawn in linear light onto an opaque ground, so the ground's
    share of a pixel is its alpha, and what's left is the set's colour."""
    from playwright.sync_api import sync_playwright
    import numpy as np
    if subprocess.run(["curl", "-sf", "-o", os.devnull, SERVER]).returncode:
        raise SystemExit(f"still: no server at {SERVER}: start it with python tools/dev.py")
    os.makedirs(STILL, exist_ok=True)
    lin = lambda v: np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4)
    with sync_playwright() as p:
        browser = p.chromium.launch(args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
        for id in ids:
            shots = []
            for ground in ("000000", "ffffff"):
                page = browser.new_page(viewport={"width": 1280, "height": 1280})
                page.add_init_script(GRAB)
                page.goto(f"{SERVER}tools/banners/animtest.html?id={id}&blur=0&behind=ground&ground={ground}"
                          "&frame=stage&full=1&side=1280&pose=setup")
                page.wait_for_function("!!window.__shot", timeout=90000)
                side, data = page.evaluate("window.__shot")
                page.close()
                px = np.frombuffer(base64.b64decode(data), np.uint8).reshape(side, side, 4)[::-1, :, :3]
                shots.append(lin(px / 255))
            black, white = shots
            a = np.clip(1 - (white - black).mean(axis=2), 0, 1)
            rgb = np.clip(black / np.maximum(a, 1e-6)[..., None], 0, 1)
            rgb = np.where(rgb <= .0031308, rgb * 12.92, 1.055 * rgb ** (1 / 2.4) - .055)
            out = np.dstack([rgb * 255, a * 255]).round().astype(np.uint8)
            Image.fromarray(out, "RGBA").save(os.path.join(STILL, f"{id}.webp"), "WEBP", lossless=True, method=4)
            print(id, f"still: {side} square, {round(float((a > .99).mean()) * 100)}% solid")
        browser.close()


def lama(img, hole):
    """LaMa (models/lama.onnx, fetched on first use) on a 512 square: img RGB, hole non-zero where it fills."""
    import cv2
    import numpy as np
    global NET
    if "NET" not in globals():
        if not os.path.exists(LAMA):
            os.makedirs(os.path.dirname(LAMA), exist_ok=True)
            subprocess.run(["curl", "-sfL", "-o", LAMA, LAMA_URL], check=True)
        NET = cv2.dnn.readNetFromONNX(LAMA)
    NET.setInput(cv2.dnn.blobFromImage(img, 1 / 255, (512, 512)), "image")
    NET.setInput((cv2.dnn.blobFromImage(hole, 1.0, (512, 512)) > 0).astype(np.float32), "mask")
    return np.clip(NET.forward()[0].transpose(1, 2, 0), 0, 255).astype(np.uint8)


def plate(ban, hole):
    """The banner with its hole painted out: LaMa over the whole of it at 512 wide, then over the hole's rim again at
    1024 wide, where the art around it gives the fill detail and the set's motion uncovers it."""
    import cv2
    import numpy as np
    H, W = ban.shape[:2]
    # whole, mirrored top and bottom to a square: the hole mirrored with it, or its mirror image reads as art
    h = round(512 * H / W)
    top = (512 - h) // 2
    def square(x, how):
        return cv2.copyMakeBorder(cv2.resize(x, (512, h), interpolation=how), top, 512 - h - top, 0, 0,
                                  cv2.BORDER_REFLECT)
    coarse = lama(square(ban, cv2.INTER_AREA), square(hole, cv2.INTER_NEAREST))[top:top + h]
    # deep in a large hole LaMa collapses to a dark grey: its low frequencies there swapped for a membrane of the
    # art around the hole (push-pull), its detail kept near the edge and faded out deeper, where the set covers it
    gap = cv2.resize(hole, (512, h), interpolation=cv2.INTER_NEAREST) > 0
    art = cv2.resize(ban, (512, h), interpolation=cv2.INTER_AREA).astype(np.float32)
    # push-pull: the known pixels averaged down by halves until none is missing, then each level filling the next up
    def membrane(img, known):
        if known.all() or min(img.shape[:2]) < 2:
            return np.where(known[..., None], img, img[known].mean(0))
        k = known[..., None].astype(np.float32)
        sz = (max(1, img.shape[1] // 2), max(1, img.shape[0] // 2))
        num = cv2.resize(img * k, sz, interpolation=cv2.INTER_AREA)
        den = cv2.resize(k[..., 0], sz, interpolation=cv2.INTER_AREA)
        low = membrane(num / np.maximum(den, 1e-6)[..., None], den > 1e-6)
        return np.where(known[..., None], img, cv2.resize(low, img.shape[1::-1], interpolation=cv2.INTER_LINEAR))
    smooth = cv2.GaussianBlur(membrane(art, ~gap), (0, 0), 12)
    c = coarse.astype(np.float32)
    detail = c - cv2.GaussianBlur(c, (0, 0), 12)
    dist = cv2.distanceTransform(gap.astype(np.uint8), cv2.DIST_L2, 5)
    depth = np.clip(dist / 24, 0, 1)[..., None]
    detail *= 1 - np.clip((dist - 24) / 40, 0, 1)[..., None]
    coarse = np.clip(c * (1 - depth) + (smooth + detail) * depth, 0, 255).round().astype(np.uint8)
    # at 1024 wide, the coarse fill stands in for art past 64 px into the hole; the rim inside that, in 512 tiles
    w2, h2 = 1024, round(1024 * H / W)
    if h2 < 512:
        raise SystemExit(f"plate: a banner wider than 2:1 ({W}x{H}) leaves no 512 tile")
    big = cv2.resize(ban, (w2, h2), interpolation=cv2.INTER_AREA)
    inside = cv2.resize(hole, (w2, h2), interpolation=cv2.INTER_NEAREST) > 0
    base = np.where(inside[..., None], cv2.resize(coarse, (w2, h2), interpolation=cv2.INTER_CUBIC), big)
    rim = inside & (cv2.distanceTransform(inside.astype(np.uint8), cv2.DIST_L2, 5) <= 64)
    total, weight = np.zeros((h2, w2, 3)), np.zeros((h2, w2, 1))
    # each tile's weight falls off towards its edges, so overlapping tiles blend without seams
    ramp = np.minimum(np.arange(512), np.arange(512)[::-1]) + 1.0
    feather = np.minimum(np.minimum.outer(ramp, ramp), 64)[..., None]
    steps = lambda n: np.linspace(0, n - 512, int(np.ceil((n - 512) / 256)) + 1).round().astype(int)
    for y in steps(h2):
        for x in steps(w2):
            cut = rim[y:y + 512, x:x + 512]
            if not cut.any():
                continue
            out = lama(np.ascontiguousarray(base[y:y + 512, x:x + 512]), cut.astype(np.uint8) * 255)
            total[y:y + 512, x:x + 512] += out * feather
            weight[y:y + 512, x:x + 512] += feather
    fine = np.where(rim[..., None] & (weight > 0), total / np.maximum(weight, 1e-6), base).astype(np.uint8)
    fill = cv2.resize(fine, (W, H), interpolation=cv2.INTER_CUBIC)
    # the art kept outside the hole, the fill feathered in over its edge
    soft = cv2.GaussianBlur(hole, (0, 0), 4)[..., None] / 255.0
    return (ban * (1 - soft) + fill * soft).round().astype(np.uint8)


def fit(ids: list[str]) -> None:
    os.makedirs(FIT, exist_ok=True)
    path = os.path.join(FIT, "fit.json")
    fits = json.load(open(path)) if os.path.exists(path) else {}
    # LaMa is most of a set's ~45 s: the sets run in parallel, a few OpenCV threads each so the cores aren't
    # oversubscribed
    cpus = os.cpu_count() or 4
    workers = max(1, min(len(ids), cpus // 2))
    with ProcessPoolExecutor(workers, initializer=cv_threads, initargs=(max(1, cpus // workers),)) as pool:
        for id, got in zip(ids, pool.map(fit_one, ids)):
            if got is None:
                print(id, "fit: no banner")
                continue
            fits[id] = got
            print(id, f"fit: [{id}, {got['place']}] for ANIMATED_ART, plate.webp written;", got)
    with open(path, "w", newline="\n") as f:
        json.dump(dict(sorted(fits.items())), f, indent=1)


def cv_threads(n: int) -> None:
    import cv2
    cv2.setNumThreads(n)


def fit_one(id: str) -> dict | None:
    """The set's still matched to its banner, and its plate written: the fit, or None with no banner."""
    import cv2
    import numpy as np
    if not os.path.exists(os.path.join(BANNERS, f"{id}.webp")):
        return None
    sift = cv2.SIFT_create(nfeatures=8000)
    still = np.array(Image.open(os.path.join(STILL, f"{id}.webp")).convert("RGBA"))
    ban = np.array(Image.open(os.path.join(BANNERS, f"{id}.webp")).convert("RGB"))
    a, side = still[:, :, 3], still.shape[0]
    # SIFT on the still's solid pixels only, so its cut edge matches nothing
    k1, d1 = sift.detectAndCompute(cv2.cvtColor(still[:, :, :3], cv2.COLOR_RGB2GRAY),
                                   (a > 250).astype(np.uint8) * 255)
    k2, d2 = sift.detectAndCompute(cv2.cvtColor(ban, cv2.COLOR_RGB2GRAY), None)
    good = [x for x, y in cv2.BFMatcher().knnMatch(d1, d2, k=2) if x.distance < 0.75 * y.distance]
    # still px -> banner px: scale, rotation and shift only
    m, inl = cv2.estimateAffinePartial2D(np.float32([k1[x.queryIdx].pt for x in good]),
                                         np.float32([k2[x.trainIdx].pt for x in good]),
                                         method=cv2.RANSAC, ransacReprojThreshold=3)
    # the banner pulled into the still's frame, compared where the still is opaque
    back = cv2.warpAffine(ban, m, (side, side), flags=cv2.WARP_INVERSE_MAP | cv2.INTER_AREA)
    inside = cv2.warpAffine(np.full(ban.shape[:2], 255, np.uint8), m, (side, side), flags=cv2.WARP_INVERSE_MAP)
    diff = np.abs(back.astype(int) - still[:, :, :3].astype(int)).mean(axis=2)[(a == 255) & (inside == 255)]
    # the cutout's footprint on the banner, a little past its glow, painted out: the set's plate
    H, W = ban.shape[:2]
    aw = cv2.warpAffine(a, m, (W, H), flags=cv2.INTER_LINEAR)
    hole = cv2.dilate((aw > 8).astype(np.uint8) * 255, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (25, 25)))
    Image.fromarray(plate(ban, hole)).save(os.path.join(ANIMATED, id, "plate.webp"), quality=80, method=6)
    scale = float(np.hypot(m[0, 0], m[1, 0]))
    return {
        # the set's stage (the square it draws in) on the banner: its left and top over the banner's width and
        # height, its side over the width, the banner's width over its height (ANIMATED_ART in banners.ts)
        "place": [round(float(m[0, 2]) / W, 4), round(float(m[1, 2]) / H, 4), round(side * scale / W, 4),
                  round(W / H, 4)],
        "scale": round(scale, 5),
        "rot": round(float(np.degrees(np.arctan2(m[1, 0], m[0, 0]))), 3),
        "tx": round(float(m[0, 2]), 2), "ty": round(float(m[1, 2]), 2), "side": side,
        "matches": len(good), "inliers": int(inl.sum()),
        # share of the still's solid pixels within 24 levels of the banner: its grading pass, mostly
        "agree": round(float((diff < 24).mean()), 3),
        # share of the cutout the banner's frame crops off, and of the banner the cutout covers
        "cut": round(float(((a > 16) & (inside < 255)).sum() / max(1, (a > 16).sum())), 3),
        "covered": round(float((hole > 0).mean()), 3),
    }


def main() -> None:
    # credit labels are often CJK; the Windows console's codepage is not
    sys.stdout.reconfigure(encoding="utf-8")
    args = sys.argv[1:]
    dry = "--dry" in args
    args = [a for a in args if a != "--dry"]
    if not args or args[0] not in ("all", "banner", "set", "measure", "shrink", "still", "frame", "fit"):
        raise SystemExit(__doc__)
    step, named = args[0], args[1:]
    if step in ("all", "banner", "set") and not named:
        raise SystemExit(f"{step}: name the ids")
    # an id may carry its client folder (1213:C_AnNa_01), which only the set step reads
    ids = [a.partition(":")[0] for a in named]
    for id in ids if step in ("all", "banner") else []:
        banner(int(id))
    if step in ("all", "set"):
        spine_set(named)
    sets = ids or sorted(os.listdir(ANIMATED))
    sets = [i for i in sets if os.path.exists(os.path.join(ANIMATED, i, "skel.skel"))]
    if step == "measure":
        measure(sets)
    if step in ("all", "shrink"):
        shrink(sets)
    if step in ("all", "still"):
        still(sets)
    if step in ("all", "fit"):
        fit(sets)
    if step in ("all", "frame"):
        frame(sets, dry)


if __name__ == "__main__":
    main()
