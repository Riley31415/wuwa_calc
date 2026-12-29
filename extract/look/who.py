import os
import re

from look import assets, game, rows, words


class Sought:
    def __init__(self, asked):
        self.tags = [] if re.fullmatch(r"\d+", asked) and int(asked) not in game.names().ids else tag_names(asked)
        self.words = [asked] if not self.tags else [w for t in self.tags for w in (t, str(signed(t)))]
        self.head = " ".join(f"{t} ({signed(t)})" for t in self.tags) or asked
        self.regex = re.compile("|".join(rf"(?<![\w.]){re.escape(w)}(?!\w|\.\w)" for w in self.words))
        self.bytes = [w.encode() for w in self.words]

    def inside(self, package):
        with open(game.file(package), "rb") as f:
            data = f.read()
        return any(w in data for w in self.bytes)

    def paths(self, value, path=""):
        if isinstance(value, dict):
            for k, v in value.items():
                yield from self.paths(v, f"{path}/{k}" if k not in ("TagName", "GameplayTags") else path)
        elif isinstance(value, list):
            for v in value:
                yield from self.paths(v, path)
        elif self.regex.search(str(value)):
            yield path.strip("/"), str(value)

    def around(self, part):
        if len(part) <= 400:
            return part
        spot = self.regex.search(part).start()
        return f"...{part[max(0, spot - 200):spot + 200]}..."


def signed(tag):
    from tagnames import fnv
    n = fnv(tag)
    return n - (1 << 32) if n >> 31 else n


def tag_names(asked):
    names = game.names()
    if re.fullmatch(r"-?\d+", asked):
        found = [s] if (s := names.ids.get(int(asked) & 0xFFFFFFFF)) else []
    else:
        found = [asked] if asked in names.shipped else [s for s, n in names.shipped.items() if n == asked]
        found = found or [s for s, n in names.shipped.items() if n.endswith("." + asked) or s.endswith("." + asked)]
        found = found or [s for s, n in names.shipped.items() if asked in n]
    if not found:
        raise SystemExit(f"{asked} is no tag the game ships: `tag` takes a decoded or shipped name, the end of one, or an id")
    if len(found) > 12:
        raise SystemExit(f"{len(found)} tags are named like {asked}: " + ", ".join(names.name(s) for s in found[:40]))
    return found


def in_tables(page, kit, sought, modes):
    shown, left = rows.shown_attributes(kit), 0
    for kind, said in (("buff", lambda r: words.buff(r, shown)), ("passive", rows.passive), ("damage", lambda r: rows.damage(r, kit)), ("button", button)):
        for i, row in kit.rows(kind).items():
            itself = sought.regex.fullmatch(i)
            parts = [sought.around(p) for p in said(row) if sought.regex.search(p)] if not itself else list(said(row))
            if parts and kind in ("buff", "passive") and not (modes or itself) and kit.mode(kind, row):
                left += 1
            elif parts:
                page.row(f"{kind} {i}" + (" ITSELF" if itself else "") + ":", parts)
    for node in kit.data["kitText"]["chain"]:
        if any(sought.regex.fullmatch(str(b)) for b in node.get("buffs") or []):
            page.add(f"sequence {node['index']} ({node['name']['en']}) gives it")
    for spot, what in in_text(kit, sought):
        page.add(f"kit text {spot} names it: {what}")
    return left


def in_text(kit, sought):
    for part in ("skills", "nodes"):
        for block in kit.data["kitText"][part]:
            name = (block.get("name") or block.get("title") or {}).get("en")
            fields = [f for f in ("damage", "buffs") if any(sought.regex.fullmatch(str(b)) for b in block.get(f) or [])]
            if fields:
                yield f"{part[:-1]} {block['id']}", f"{name} ({', '.join(fields)})"


def button(row):
    named = lambda m: f"{game.names().ids[n]}({m[0]})" if (n := int(m[0]) & 0xFFFFFFFF) in game.names().ids else m[0]  # noqa: E731
    yield from (f"{field} {re.sub(r'-?[0-9]{5,}', named, str(value))}" for field, value in row.items() if value and field != "Id")


def in_blueprint_rows(page, kit, sought, modes):
    for kind, pattern, said in (("skill", rows.SKILLS, rows.skill), ("bullet", rows.BULLETS, rows.bullet)):
        for package in dict.fromkeys(p for p, _, _ in rows.tables(kit, pattern, modes)):
            if not sought.inside(package):
                continue
            for i, row in game.table(package).items():
                itself = sought.regex.fullmatch(i)
                if not itself and not any(True for _ in sought.paths(row)):
                    continue
                parts = list(said(row))
                kept = parts if itself else [parts[0], *(sought.around(p) for p in parts[1:] if sought.regex.search(p))]
                if len(kept) == 1 and not itself:
                    kept += [f"{path} {value}" for path, value in sought.paths(row)]
                page.row(f"{kind} {i}{' ITSELF' if itself else ''} ({package.rsplit('/', 1)[1]}):", kept)


def players(kit):
    out = {}
    for _, i, row in rows.tables(kit, rows.SKILLS, True):
        for montage in row.get("Animations") or []:
            out.setdefault(montage["AssetPathName"].split("/")[-1].split(".")[0].lower(), []).append(i)
    return out


def in_montage(page, sought, package, plays):
    _, found = assets.montage(package, True)
    name = package.rsplit("/", 1)[1]
    by = plays.get(name.lower())
    for notify in found:
        if any(True for _ in sought.paths(notify.get("props", {}))):
            page.add(f"montage {name}" + (f" (skill {', '.join(dict.fromkeys(by))})" if by else " (no skill row names it)") + f" frame {assets.line(notify).strip()}")


def in_blueprint(page, sought, package):
    name = package.rsplit("/", 1)[1]
    for function, code in assets.functions(package).items():
        for n, (at, line) in enumerate(code):
            if not sought.regex.search(line):
                continue
            branch = line.startswith(("if not", "pop if"))
            before = code[n - 1][1] if n and not branch and code[n - 1][1].startswith(("if not", "pop if")) else ""
            page.add(f"{name} {function} {at}: {sought.around(line)}" + (f"  [after {before}]" if before else ""),
                     *(f"    then {lead}" for lead in (assets.leads(code, n + 1)[:4] if branch else [])))
    for export in game.load(package):
        if "ScriptBytecode" not in export:
            for path, value in dict.fromkeys(sought.paths(export.get("Properties") or export.get("Rows") or {})):
                page.add(f"{name} {export['Name']} {path}: {value}")


def who(page, kit, asked, modes):
    page.narrow = "one id or tag at a time"
    for one in asked:
        sought = Sought(one)
        page.add(f"== {sought.head}")
        start = len(page.lines)
        left = in_tables(page, kit, sought, modes)
        in_blueprint_rows(page, kit, sought, modes)
        plays = players(kit)
        for package in [*kit.assets("", modes), *(p for p in game.shared() if re.search(r"/(G[AB]|AM)_|/DT_Qta$", p))]:
            if re.search(r"/DT_(SkillInfo|ReBullet)", package) or not os.path.exists(game.file(package)) or not sought.inside(package):
                continue
            if re.search(r"/AM_[^/]*$", package):
                in_montage(page, sought, package, plays)
            else:
                in_blueprint(page, sought, package)
        if len(page.lines) == start:
            page.add(f"nothing of {kit.slug}'s names it: its buffs, passives, damage, buttons, skill and bullet rows, montages, abilities and blueprints. "
                     "the server can give a buff too (role defaults, unlocks)")
        if left:
            page.add(f"({left} rows of other game modes that name it left out: --modes)")
