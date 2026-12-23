import json
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
EXTRACT = ROOT.parent / "wuwa_extract"
SETS = Path(__file__).with_name("sets.json")
if str(EXTRACT / "src") not in sys.path:
    sys.path.append(str(EXTRACT / "src"))


def set_files(folder: str) -> dict[str, Path]:
    """A client set's skel, atlas and page, by extension, from the newest build that has it."""
    import provider
    found = Path(provider.served_file("live", "out", os.path.join("convene", "spine", folder)))
    files = {ext: list(found.glob(f"*{ext}")) for ext in (".skel", ".atlas", ".png")}
    if any(len(f) != 1 for f in files.values()):
        raise SystemExit(f"{found} holds {files}: the player and animtest take one skel, atlas and page")
    return {ext: f[0] for ext, f in files.items()}


def full_page(id: str) -> Path:
    return set_files(json.loads(SETS.read_text(encoding="utf-8"))[id]["client"])[".png"]
