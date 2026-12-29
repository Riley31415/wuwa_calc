"""Where wuwa_extract is, and its hub for the game's files and exports (its export/provider.py). Every tool here gets them
through `provider`. WUWA_EXTRACT names the repo where it is not beside this one."""
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXTRACT = Path(os.environ.get("WUWA_EXTRACT") or ROOT.parent / "wuwa_extract")
if not (EXTRACT / "export" / "provider.py").is_file():
    raise SystemExit(f"wuwa_extract is not at {EXTRACT}: set WUWA_EXTRACT to its folder")
sys.path.append(str(EXTRACT / "export"))
import provider  # noqa: E402
