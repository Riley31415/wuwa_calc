import shutil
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
    "resonators": icon, "weapons": icon, "echoes": icon, "peebs": same_size, "gifs": animation,
}

if __name__ == "__main__":
    jobs = [(make, source, WEBP / folder / f"{source.stem}.webp")
            for folder, make in FOLDERS.items() for source in (RAW / folder).iterdir()]
    jobs += [(shutil.copyfile, art, WEBP / "banners" / "drip" / art.name) for art in still_banners()]
    for folder in {to.parent for _, _, to in jobs}:
        folder.mkdir(parents=True, exist_ok=True)
    with ProcessPoolExecutor() as pool:
        for made in [pool.submit(make, source, to) for make, source, to in jobs]:
            made.result()
    print(f"{len(jobs)} files")
