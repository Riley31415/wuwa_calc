import re

from look import game

QUOTED = re.compile(r'@"(?:[^"]|"")*"|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])+\'|//.*')
TYPE = re.compile(r"\b(class|struct|interface|enum|record)\s+(\w+)")
SHORT = 160


def files(name):
    import csenum
    every = csenum.files(game.BUILD)
    found = every.get(name + ".cs")
    if not found:
        lower = {n.lower(): p for n, p in every.items()}
        found = lower.get(name.lower() + ".cs")
    if not found:
        near = sorted(n[:-3] for n in every if name.lower() in n.lower())
        raise SystemExit(f"no {name}.cs in the decompiled client" + (f"; near: {', '.join(near[:40])}" if near else ""))
    unique = {}
    for path in sorted(found, key=len):
        with open(path, encoding="utf-8") as f:
            unique.setdefault(f.read(), path)
    return [(path, source.splitlines()) for source, path in unique.items()]


def members(lines):
    """[(name, first line, last line, the type it is in)], types included: a member ends where its braces close."""
    out, depth, types, start, head = [], 0, [], None, ""
    for n, line in enumerate(lines):
        bare = QUOTED.sub('""', line)
        if start is None and bare.strip() and not bare.strip().startswith(("}", "{", "using ", "#")):
            start, head, level = n, "", depth
        head += " " + bare.strip() if start is not None else ""
        opens = TYPE.search(re.sub(r"\[.*?\]|\(.*", "", head)) if start is not None else None
        if start is not None and bare.strip() == "{" and depth == level and (opens or "namespace " in head):
            if opens:
                types.append((opens[2], level, start))
            start = None
        depth += bare.count("{") - bare.count("}")
        while types and depth <= types[-1][1]:
            name, _, first = types.pop()
            out.append((name, first, n, types[-1][0] if types else ""))
        if start is not None and depth == level and re.search(r"[;}]\s*$|,\s*$", bare):
            out.append((named(head), start, n, types[-1][0] if types else ""))
            start = None
    return out


def named(head):
    head = re.sub(r"\[[^\]]*\]\s*(?=[\w\[])", " ", head, count=0) if head.strip().startswith("[") else head
    head = re.split(r"\s=>|\s=\s|\{", head)[0]
    before = head.split("(")[0] if not re.match(r"\s*\(", head) else head
    words = re.findall(r"~?\w+", re.sub(r"<[^<>]*>", "", before))
    if "operator" in head:
        return "operator"
    if "this[" in head:
        return "this"
    return words[-1] if words else ""


def body(path, lines, first, last):
    return [f"{game.shown(path)}:{first + 1}", *(f"{n + 1:5} {lines[n].replace(chr(9), ' ')}" for n in range(first, last + 1))]


def uses(lines, found, member, own):
    word, out, last = re.compile(rf"\b{re.escape(member)}\b"), [], None
    for n, line in enumerate(lines):
        if not word.search(QUOTED.sub("", line)) or any(a <= n <= b for a, b in own):
            continue
        inside = next((m[0] for m in sorted(found, key=lambda m: m[2] - m[1]) if m[1] <= n <= m[2]), "")
        out.append(f"{n + 1:5} {inside + ': ' if inside != last else '  '}{line.strip()}")
        last = inside
    return out


def outline(path, lines, found):
    yield f"{game.shown(path)} ({len(lines)} lines): name a member for its body, --all for the whole file"
    kinds = {(m[0], m[1]) for m in found if TYPE.search(" ".join(lines[m[1]:m[1] + 3]))}
    for name, first, last, _ in sorted(found, key=lambda m: m[1]):
        head = next((x for x in lines[first:last + 1] if x.strip() and not x.strip().startswith("[")), lines[first])
        yield f"{first + 1:5} {head.replace(chr(9), ' ').rstrip()}" + ("" if (name, first) in kinds or last == first else f"  [{last - first + 1}]")


def show(page, name, member=""):
    page.narrow = "name one member"
    wanted = 0
    for path, lines in files(name):
        found = members(lines)
        if not member:
            page.add(*(body(path, lines, 0, len(lines) - 1) if page.everything or len(lines) <= SHORT else outline(path, lines, found)))
            wanted += 1
            continue
        own = [m for m in found if m[0].lower() == member.lower()]
        for m in own:
            page.add(*body(path, lines, m[1], m[2]))
        used = uses(lines, found, own[0][0] if own else member, [m[1:3] for m in own])
        if used:
            page.add(f"named elsewhere in {game.shown(path)}:", *used)
        wanted += bool(own or used)
    if not wanted:
        names = sorted({m[0] for _, lines in files(name) for m in members(lines)})
        raise SystemExit(f"{name} has no {member}; it has: {', '.join(names)}")
