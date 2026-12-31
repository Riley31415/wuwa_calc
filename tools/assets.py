"""What the site serves of assets/raw/: python tools/assets.py makes assets/webp/'s icons, peebs, gifs and still banners.

Only files whose original changed are made again; --all makes every one. tools/dev.py runs it.
"""
import os
import shutil
import sys
from collections.abc import Callable
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

from PIL import Image

ASSETS = Path(__file__).resolve().parents[1] / "assets"
RAW, WEBP = ASSETS / "raw", ASSETS / "webp"
ICON = 80


def icon(source: Path, to: Path) -> None:
    Image.open(source).convert("RGBA").resize((ICON, ICON), Image.LANCZOS).save(to, quality=90, method=6)


def same_size(source: Path, to: Path) -> None:
    Image.open(source).convert("RGBA").save(to, quality=90, method=6)


def element(source: Path, to: Path) -> None:
    image = Image.open(source).convert("RGBA")
    rim = image.width // 8
    image.crop((rim, rim, image.width - rim, image.height - rim)).save(to, lossless=True, method=6)


def animation(source: Path, to: Path) -> None:
    gif = Image.open(source)
    frames, durations = [], []
    for i in range(gif.n_frames):
        gif.seek(i)
        frames.append(gif.convert("RGBA"))
        durations.append(gif.info["duration"])
    frames[0].save(to, save_all=True, append_images=frames[1:], duration=durations, loop=0, quality=85, method=6)


def still_banners() -> list[Path]:
    drip = (RAW / "banners" / "drip").glob("*.webp")
    return [art for art in drip if art.stem.isdigit() and not (WEBP / "banners" / "animated" / art.stem).exists()]


FOLDERS: dict[str, Callable[[Path, Path], None]] = {
    "resonators": icon, "weapons": icon, "echoes": icon, "peebs": same_size, "elements": element, "gifs": animation,
}

Job = tuple[Callable[[Path, Path], None], Path, Path]


def all_jobs() -> list[Job]:
    jobs: list[Job] = [(make, source, WEBP / folder / f"{source.stem}.webp")
                       for folder, make in FOLDERS.items() for source in (RAW / folder).iterdir()]
    jobs += [(shutil.copyfile, art, WEBP / "banners" / "drip" / art.name) for art in still_banners()]
    return jobs


def is_stale(job: Job) -> bool:
    _, source, to = job
    return not to.exists() or to.stat().st_mtime_ns != source.stat().st_mtime_ns


def run(job: Job) -> None:
    make, source, to = job
    edited = source.stat()
    make(source, to)
    # the original's time marks what the file was made from, so an older original put in its place counts too
    os.utime(to, ns=(edited.st_atime_ns, edited.st_mtime_ns))


if __name__ == "__main__":
    jobs = [job for job in all_jobs() if "--all" in sys.argv or is_stale(job)]
    for folder in {to.parent for _, _, to in jobs}:
        folder.mkdir(parents=True, exist_ok=True)
    if jobs:
        with ProcessPoolExecutor(max(1, (os.cpu_count() or 2) // (1 if "CI" in os.environ else 2))) as pool:
            list(pool.map(run, jobs))
    print(f"{len(jobs)} files")
