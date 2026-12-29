import re

from look import game

SHOWN = r"/([Gg][Aa]|AM|GB|BP|DT)_[^/]*$"
CALL = re.compile(r"\b(CallFunc|K2Node)_\w+|\b\w+_Variable(_\d+)?\b|\bTemp_\w+")
NOISE = ((r"\b\w*?Default__\w+?\.", ""), (r"\bN(?='[^']*')", ""), (r"\bOwnerActor\.EntityIdInternal, ", ""), (r", (self|none)(?=\))", ""), (r"\bself, ", ""),
         (r"MakeLiteralGameplayTagContainer\(\{\[(.*?)\]\}\)", r"[\1]"), (r"\{('[^']*')\}", r"\1"),
         (r"\bCallFunc_|\bK2Node_|_ReturnValue\b(?=(_\d+)?)", ""), (r"\.AbilitySystemComponent\b", ""), (r"(_[0-9A-F]{32})\b", ""))
CALLED = re.compile(r"(\w+)\(")
PURE = re.compile(r"Get|Has|Is|Equal|Not|Boolean|Greater|Less|Make|Break|Conv|Add_|Subtract|Multiply|Divide|Array_(Get|Length|IsValid|Contains)|Contains|Select|Find"
                  r"|Concat|BuildString|cast|switch|if|EX_")
STATIC = ("exportIndex", "CurrentTimeLength")
IDLE = ("S:WeaponHang", "WeaponHang", "S:SubMeshControl")


def raw(package):
    import kismet
    out = {}
    for export in game.load(package):
        if "ScriptBytecode" in export:
            lines = ((step.get("StatementIndex", 0), kismet.ex(step)) for step in export["ScriptBytecode"])
            out[export["Name"]] = [(at, line) for at, line in lines if line]
    return out


def acts(line):
    return any(not PURE.match(re.sub(r"^CallFunc_|^K2_", "", c)) for c in CALLED.findall(line))


def moved(value, between):
    """Whether a value read after these lines, not before them, could be another."""
    changed = {m[1] for line in between if (m := re.match(r"(\w+) = ", line))}
    after = any("(" in line for line in between) if acts(value) else "(" in value and any(map(acts, between))
    return after or bool(changed & set(re.findall(r"\w+", value)))


def folded(code):
    """A value used once, by a later line with no call between, goes into that line, which then starts where the value did: a
    goto to its offset still finds it."""
    words = [set(m[0] for m in CALL.finditer(line)) for _, line in code]
    starts, lines, gone = [at for at, _ in code], [line for _, line in code], set()
    for n, line in enumerate(lines):
        made = re.match(r"(\w+) = (.*)$", line)
        if not made or not CALL.fullmatch(made[1]):
            continue
        name, uses = made[1], [k for k, w in enumerate(words) if made[1] in w and k != n]
        if len(uses) != 1 or uses[0] < n or len(re.findall(rf"\b{name}\b", lines[uses[0]])) != 1:
            continue
        if moved(made[2], [lines[k] for k in range(n + 1, uses[0]) if k not in gone]) or len(lines[uses[0]]) + len(made[2]) > 900:
            continue
        lines[uses[0]] = re.sub(rf"\b{name}\b", lambda _, value=made[2]: value, lines[uses[0]])
        if all(k in gone for k in range(n + 1, uses[0])):
            starts[uses[0]] = starts[n]
        gone.add(n)
    return [(starts[n], lines[n]) for n in range(len(lines)) if n not in gone]


def short(line):
    for old, new in NOISE:
        line = re.sub(old, new, line)
    return line


def functions(package, plain=False):
    return raw(package) if plain else {name: [(at, short(line)) for at, line in folded(code)] for name, code in raw(package).items()}


def leads(code, n, asked="", depth=0):
    """What comes first from a line on: past gotos, and down both ways of a branch, each with what it asks."""
    if n is None or n >= len(code):
        return []
    at, line = code[n]
    spot = lambda to: next((k for k, (o, _) in enumerate(code) if o >= to), None)  # noqa: E731
    if depth < 5 and (jump := re.fullmatch(r"goto (\d+)", line)):
        return leads(code, spot(int(jump[1])), asked, depth + 1)
    if depth < 5 and (fork := re.fullmatch(r"if not \((.*)\) goto (\d+)", line)):
        if fork[1] in ("true", "false"):
            return leads(code, n + 1 if fork[1] == "true" else spot(int(fork[2])), asked, depth + 1)
        return (leads(code, n + 1, f"{asked} if {fork[1]}", depth + 2)
                + leads(code, spot(int(fork[2])), f"{asked} if not {fork[1]}", depth + 2))
    return [f"{at}: {line}{asked}"]


def code(page, kit, name, function, pattern, plain):
    page.narrow = "name one function, or --grep a regex"
    package = game.find(name, kit, SHOWN)
    every = functions(package, plain)
    named = game.names().text
    if function:
        chosen = {n: c for n, c in every.items() if n.lower() == function.lower()} or {n: c for n, c in every.items() if function.lower() in n.lower()}
        if not chosen:
            raise SystemExit(f"{game.shown(package)} has no function {function}; it has: {', '.join(every)}")
        every = chosen
    page.add(f"{game.shown(package)}: {len(every)} functions, {sum(map(len, every.values()))} lines" + ("" if every else "; `who` reads what else it holds"))
    if not function and not pattern and not page.everything and sum(len(line) + 9 for c in every.values() for _, line in c) > 10000:
        page.add("too much to print whole: name one, or --grep a regex", *(f"  {n} [{len(c)} lines]" for n, c in every.items()))
        return
    for n, lines in every.items():
        hits = [k for k, (_, line) in enumerate(lines) if not pattern or re.search(pattern, named(line)) or re.search(pattern, line)]
        near = sorted({k for h in hits for k in range(h - 3, h + 4) if 0 <= k < len(lines)}) if pattern else hits
        if near:
            page.add(f"=== {n}")
        for before, k in zip([None, *near], near):
            page.add(*(["   ..."] if before is not None and k > before + 1 else []),
                     f"{'>' if pattern and k in hits else ' '}{lines[k][0]:6}: {lines[k][1]}")


def plain(value):
    from look.rows import slim
    return {k: v for k, v in slim(value).items() if k not in STATIC and not (isinstance(v, str) and v.endswith("::NewEnumerator0"))}


def montage(package, everything=False):
    from montage import notify_rows
    exports = game.load(package)
    main = next((e for e in exports if e.get("Type") in ("AnimMontage", "AnimSequence")), None)
    if not main:
        return None, []
    return main, sorted(notify_rows(main["Properties"].get("Notifies", []), dict(enumerate(exports)), everything), key=lambda r: r["frame"])


def line(notify):
    from look.rows import pretty
    span = f"{notify['frame']}-{notify['end']}" if notify.get("end", notify["frame"]) != notify["frame"] else str(notify["frame"])
    fields = plain(notify.get("props", {}))
    return f"{span:>9} {notify['name']} {pretty(fields) if fields else ''}"


def notifies(page, kit, names):
    page.narrow = "name fewer montages"
    for name in names:
        package = game.find(name, kit, r"/AM_[^/]*$")
        main, found = montage(package, page.everything)
        props = main["Properties"]
        length = sum(s.get("AnimEndTime", 0) - s.get("AnimStartTime", 0) for t in props.get("SlotAnimTracks", [])[:1] for s in t["AnimTrack"]["AnimSegments"])
        page.add(f"{game.shown(package)}: {round(length * 60)} frames, plays at {props.get('RateScale', 1):g}",
                 *(line(n) for n in found if page.everything or n["name"] not in IDLE))


def assets(page, kit, pattern):
    page.narrow = "a narrower regex"
    found = [p for p in kit.packages() if re.search(pattern, p, re.I)] if pattern else [p for p in kit.packages() if re.search(SHOWN, p)]
    folder = None
    for package in found:
        where, name = package.rsplit("/", 1)
        if where != folder:
            page.add(f"{game.shown(where)}/")
        page.add(f"  {name}")
        folder = where
    if not found:
        page.add(f"no asset in {', '.join(map(game.shown, kit.folders))} matches {pattern}")
