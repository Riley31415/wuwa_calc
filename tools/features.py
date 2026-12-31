"""Checks that the engine compiles with each feature of engine/Cargo.toml turned the other way than `default` has it, alone and
then all at once: no other build takes a rule of the game that is off, or leaves out one that is on (docs/engine/rules.md).

    python tools/features.py            # every feature
    python tools/features.py fade ...   # these

It prints what cargo says of each (a warning too) and exits with 1 where one does not compile. Built in engine/target,
under the budget of tools/quiet.py."""
import subprocess
import sys
import time
import tomllib
from pathlib import Path

import quiet

CRATE = Path(__file__).resolve().parent.parent / "engine"


def compiles(features: set[str]) -> bool:
    began = time.time()
    done = subprocess.run(["cargo", "check", "--quiet", "--offline", "--locked", "--all-targets", "--profile", "quick",
                           "--no-default-features", "--features", ",".join(sorted(features))], cwd=CRATE)
    print(f"{'ok' if not done.returncode else 'does not compile'}: [{', '.join(sorted(features))}], {time.time() - began:.0f} s", flush=True)
    return not done.returncode


def main() -> int:
    table = tomllib.loads((CRATE / "Cargo.toml").read_text(encoding="utf-8"))["features"]
    default, every = set(table.pop("default")), set(table)
    asked = set(sys.argv[1:]) or every
    if asked - every:
        sys.exit(f"{', '.join(sorted(asked - every))}: no such feature, only {', '.join(sorted(every))}")
    quiet.limit()
    sets = [default ^ {name} for name in sorted(asked)] + ([default ^ asked] if len(asked) > 1 else [])
    return int(not all([compiles(features) for features in sets]))


if __name__ == "__main__":
    raise SystemExit(main())
