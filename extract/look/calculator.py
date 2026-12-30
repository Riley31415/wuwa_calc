import collections
import functools
import json
import os
import re
import subprocess
import sys
from pathlib import Path

from wuwa_extract import ROOT

SOURCES = ("build.rs", "build", "Cargo.toml", "Cargo.lock", "src", "../extract/data")
ITEM = re.compile(r"(?:pub(?:\([^)]*\))? )?(?:static|const|fn|struct|enum|type) (?:mut )?(\w+)")
FIELDS = ("after", "afterCasts", "holds", "lacks", "needs", "cooldown", "inWindow")


def newest(crate):
    paths = [Path(crate, of) for of in SOURCES]
    return max((file for path in paths for file in (path.rglob("*") if path.is_dir() else [path]) if file.is_file()), key=lambda file: file.stat().st_mtime)


def kits(calc=None, given=None):
    """What the calculator's `kits` command writes, kept in engine/target until a source of it is newer."""
    crate = Path(calc or ROOT, "engine")
    path = Path(given or crate / "target" / "kits.json")
    source = None if given else newest(crate)
    if source and not (path.is_file() and path.stat().st_mtime >= source.stat().st_mtime):
        print(f"{path} is {'older than ' + source.name if path.is_file() else 'not there'}: building the calculator for it, which takes the cargo lock "
              "(--kits <file> reads one as it is)", file=sys.stderr, flush=True)
        now = source.stat().st_mtime
        done = subprocess.run(["cargo", "run", "--quiet", "--profile", "quick", "--", "kits"], cwd=crate, stdout=subprocess.PIPE)
        if done.returncode:
            raise SystemExit("the calculator's `kits` command failed: its error is above")
        part = path.with_suffix(f".{os.getpid()}.tmp")
        part.parent.mkdir(exist_ok=True)
        part.write_bytes(done.stdout)
        # a source saved while it was built is newer than what was built
        os.utime(part, (now, now))
        os.replace(part, path)
    return json.loads(path.read_text(encoding="utf-8"))


def by_plays(kits, ids):
    """Each kit's entry by the resonator most of its plays are of: a Rover's kit has the id of one body and may play the other's."""
    out = {}
    for own, entry in kits.items():
        played = collections.Counter(n for p in entry.get("presses", []) for key in p["plays"] for n in ids if key.startswith(n))
        out[max(played, key=lambda n: (played[n], n == own), default=own)] = own, entry
    return out


@functools.cache
def files(calc=None):
    root = Path(calc or ROOT, "engine", "src", "resonators")
    return {path: path.read_text(encoding="utf-8") for path in sorted(root.rglob("*.rs"))}


def items(text):
    """Every item of a file rustfmt wrote, by name: its first line's number and its lines. The next line that starts at the margin ends it."""
    lines, at, out = text.split("\n"), None, []
    for number, line in enumerate(lines):
        if re.match(r"[\w#/]", line):
            at = None
            if found := ITEM.match(line):
                at = []
                out.append((found[1], number + 1, at))
        if at is not None:
            at.append(line)
    return [(name, number, "\n".join(body).rstrip().split("\n")) for name, number, body in out]


def source(page, kit, asked, calc):
    played = {path: collections.Counter(re.findall(r'(?:"|presses!\()(\d{4})(?:\d+ |\b)', text)).most_common(1) for path, text in files(calc).items()}
    path = next((path for path, most in played.items() if most and most[0][0] == kit.id), None)
    if not path:
        raise SystemExit(f"no kit plays a skill of {kit.slug} ({kit.id})")
    every = items(files(calc)[path])
    made = sorted(Path(calc or ROOT, "engine", "target").glob(f"*/build/phrololab-*/out/presses/{kit.id}.rs"), key=lambda file: file.stat().st_mtime)
    if made and "presses!(" in files(calc)[path]:
        every += [(f"presses::{name}", number, body) for name, number, body in items(made[-1].read_text(encoding="utf-8"))]
    page.add(path.relative_to(Path(calc or ROOT)).as_posix())
    for name in asked:
        same = [item for item in every if re.fullmatch(name, item[0].removeprefix("presses::"), re.I)]
        same = same or [item for item in every if any(re.search(name, said, re.I) for said in re.findall(r'\b(?:label|name): (?:(?:named|noted)\()?"([^"]*)"', "\n".join(item[2])))]
        if not same:
            page.add(f"no item or label {name}; it has: {' '.join(item[0] for item in every)}")
        for own, number, body in same:
            page.lines += [f"{made[-1]}:{number}:" if own.startswith("presses::") else f"{number}:", *(f"  {line}" for line in body)]


def told(field, value):
    if field in ("holds", "lacks"):
        return ", ".join(f"{e['name'] or 'unnamed'}{' (' + ' '.join(e['rows']) + ')' if e['rows'] else ''}" for e in value)
    if field == "after":
        return ", ".join(of["name"] for of in value)
    if field == "needs":
        return ", ".join(" ".join(map(str, need)) for need in value)
    return "" if value is True else ", ".join(value)


def presses(page, kit, ids, calc, given):
    own, entry = by_plays(kits(calc, given)["kits"], ids).get(kit.id, (None, {}))
    if not entry.get("presses"):
        raise SystemExit(f"no kit plays a skill of {kit.slug} ({kit.id})")
    groups = {}
    for press in entry["presses"]:
        groups.setdefault(press["input"], []).append(press)
    for button, of in groups.items():
        page.add(button)
        for press in sorted(of, key=lambda press: -press["priority"]):
            asks = [f"{field} {told(field, press[field])}".rstrip() for field in FIELDS if press[field]]
            where = f"{press['position']}->{press['ends']}"
            page.add("  " + " | ".join([f"[{press['priority']}] {press['name']}", " + ".join(press["plays"]) or "no play", where, *asks]))


def show(page, kit, ids, asked, calc, given):
    page.narrow = "name an item of its file, or --grep an input or a press"
    if asked:
        source(page, kit, asked, calc)
    else:
        presses(page, kit, ids, calc, given)
