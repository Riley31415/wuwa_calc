import contextlib
import functools
import json
import os
import re
import sqlite3
import subprocess
import sys

from wuwa_extract import provider

COMBAT = os.path.join(provider.REPO, "export", "combat")
sys.path += [os.path.join(COMBAT, folder) for folder in ("read", "kit")]
os.environ.setdefault("WW_PRIORITY", "normal")
os.environ.setdefault("WW_CORES", "4")

CONTENT = "Client/Content/Aki/"
TABLES = {"buff": ("db_buff.db", "buff", "Buff"), "damage": ("db_damage.db", "damage", "Damage"),
          "passive": ("db_PassiveSkill.db", "passiveskill", "PassiveSkill"),
          "button": ("db_skillButton.db", "skillbutton", "SkillButton"), "skilltext": ("db_skill.db", "skill", "Skill"),
          "chaintext": ("db_resonate_chain.db", "resonantchain", "ResonantChain"), "nodetext": ("db_skillTree.db", "skilltree", "SkillTree")}
LISTED = re.compile(rf"{CONTENT}(Character/(Role|MobilityKit|BaseCharacter|Input|Monster/Summon)/.*|Core/Fight/E\w+|Data/Fight/(BulletDataAsset/)?[^/]+"
                    r"|Data/QuickTimeAction/DT_Qta)\.uasset$")
READ = re.compile(r"/([Gg][Aa]|AM|GB|BP)_[^/]*$|/DT_(SkillInfo|ReBullet)[^/]*$")
SHARED = re.compile(rf"{CONTENT}(Character/Role/[^/]+/BaseAnim[^/]*/AM_[^/]*|Character/(BaseCharacter|Role/Common)/.*/G[AB]_[^/]*"
                    r"|Character/BaseCharacter/E\w+|Core/Fight/E\w+|Data/Fight/(C?DT_Common(_Role_SkillInfo|BulletData)|BulletDataAsset/DA_[^/]*)|Data/QuickTimeAction/DT_Qta)$")
OTHER_MODES = re.compile(r"/[^/]*(rouge|rogue)[^/]*(/|$)|_fp/|_story/", re.I)
MODE_TAG = re.compile(r"\b(Rogue|Roguelike|TowerDefence)\.")
BUILD = OUT = ""


def use(build):
    global BUILD, OUT
    BUILD = os.environ["WW_BUILD"] = provider.build(build)
    OUT = provider.out(BUILD, "look")
    os.makedirs(OUT, exist_ok=True)


def combat(*path):
    return os.path.join(provider.out(BUILD, "combat"), *path)


def shown(path):
    return re.split(rf"/cs/|{CONTENT}", path.replace("\\", "/"))[-1].removesuffix(".json")


def say(text):
    print(text, file=sys.stderr)


def stamp(*paths):
    return [[os.path.basename(p), os.path.getsize(p), os.path.getmtime(p)] for p in paths if os.path.exists(p)]


def put(path, write):
    """Written beside and moved into place: two runs can make the same file at once."""
    part = f"{path}.{os.getpid()}.tmp"
    write(part)
    try:
        os.replace(part, path)
    except PermissionError:
        os.remove(part)


def kept(name, sources, make):
    path, now = os.path.join(OUT, name + ".json"), stamp(*sources)
    with contextlib.suppress(OSError, ValueError), open(path, encoding="utf-8") as f:
        found = json.load(f)
        if found["of"] == now:
            return found["is"]
    made = make()

    def write(part):
        with open(part, "w", encoding="utf-8", newline="\n") as f:
            json.dump({"of": now, "is": made}, f, ensure_ascii=False)
    put(path, write)
    return made


class Kit:
    def __init__(self, asked):
        found = next((k for k in kits() if asked.lower() in (k["slug"], str(k["role"]))), None)
        if not found:
            raise SystemExit(f"no resonator is named {asked}; there are: "
                             + ", ".join(f"{k['slug']} {k['role']}" for k in sorted(kits(), key=lambda k: k["slug"])))
        self.slug, self.id = found["slug"], str(found["role"])
        with open(combat("kits", self.slug, "configkit.json"), encoding="utf-8") as f:
            self.data = json.load(f)

    @functools.cached_property
    def frames(self):
        path = combat("frames", self.slug + ".json")
        if not os.path.exists(path):
            raise SystemExit(f"{self.slug} has no frame export: frames.exe {BUILD} {self.slug} (wuwa_extract export/combat/frames)")
        with open(path, encoding="utf-8") as f:
            return json.load(f)

    @functools.cached_property
    def folders(self):
        out = {CONTENT + "/".join(t.split("/")[:4]) for s in self.data["skills"] for t in (s.get("row") or {}).get("tables") or []}
        with contextlib.suppress(SystemExit):
            tables = {s["table"].split("/")[0] for s in self.frames["skills"].values()}
            out |= {m[1] for p in listing() if (m := re.match(rf"({CONTENT}Character/{'Monster/Summon' if out else 'Role/[^/]+'}/([^/]+))/", p)) and m[2] in tables}
        return sorted(out)

    def packages(self):
        return [p for p in listing() if p.startswith(tuple(f + "/" for f in self.folders))]

    def assets(self, pattern="", modes=False):
        read = [p for p in self.packages() if READ.search(p)]
        ready(read, self.slug)
        return [p for p in read if re.search(pattern, p) and os.path.exists(file(p)) and (modes or not OTHER_MODES.search(p))]

    @functools.cached_property
    def marked(self):
        rows = {"buff": self.data["buffs"].values(), "passive": self.data["passives"]}
        return {kind: {str(r["Id"]) for r in of if (r.get("origin") or {}).get("kind") == "mode"} for kind, of in rows.items()}

    def mode(self, kind, row):
        """Whether a row is another game mode's: marked so, one of its own ids that a mode's table names, or by its tags."""
        i = str(row["Id"])
        return (i in self.marked.get(kind, ()) or i.startswith(self.id) and int(i) in mode_ids()
                or bool(MODE_TAG.search(names().text(json.dumps(row, ensure_ascii=False)))))

    def rows(self, kind):
        found = ask(kind, "id glob ?", [self.id + "*"])
        mine = {"buff": self.data["buffs"], "damage": self.data["damage"], "passive": [str(p["Id"]) for p in self.data["passives"]],
                "button": [str(b["id"]) for b in self.data["buttons"]]}[kind]
        found.update(ask(kind, f"id in ({','.join('?' * len(mine))})", list(mine)))
        return dict(sorted(found.items(), key=lambda r: (len(r[0]), r[0])))


@functools.cache
def kits():
    with open(combat("viewer", "kits.json"), encoding="utf-8") as f:
        return json.load(f)


@functools.cache
def listing():
    path = os.path.join(provider.out(BUILD, "lists"), "all.tsv")
    if not os.path.exists(path):
        raise SystemExit(f"no {path}: made by unpak list (wuwa_extract export/unpak)")

    def make():
        with open(path, encoding="utf-8") as f:
            return sorted({p[:-7] for line in f if line.startswith(CONTENT) and LISTED.match(p := line.split("\t", 1)[0])})
    return kept("assets", [path], make)


def file(package):
    return os.path.join(OUT, "sk", *package.split("/")) + ".json"


def ready(packages, what):
    lost, unread = os.path.join(OUT, "unread.txt"), set()
    with contextlib.suppress(FileNotFoundError), open(lost, encoding="utf-8") as f:
        unread = set(f.read().split("\n"))
    packages = [p for p in packages if p not in unread and not os.path.exists(file(p))]
    if not packages:
        return
    say(f"exporting {len(packages)} assets of {what}, once: seconds for one role, minutes for all")
    asked = os.path.join(OUT, f"asked.{os.getpid()}.txt")
    with open(asked, "w", encoding="utf-8", newline="\n") as f:
        f.write("=" + "\n".join(packages))
    done = subprocess.run([os.path.join(provider.REPO, "export", "unpak", "bin", "unpak.exe"), "export", provider.paks(BUILD),
                           os.path.join(OUT, "sk"), "@" + asked], capture_output=True, encoding="utf-8", errors="replace",
                          env={**os.environ, "WW_SCRIPTDATA": "1"})
    os.remove(asked)
    if done.returncode:
        raise SystemExit(f"unpak failed:\n{done.stdout[-1500:]}\n{done.stderr[-1500:]}")
    if still := [p for p in packages if not os.path.exists(file(p))]:
        say(f"unpak wrote none of: {', '.join(still[:10])}" + (f" and {len(still) - 10} more" if len(still) > 10 else ""))
        with open(lost, "a", encoding="utf-8", newline="\n") as f:
            f.write("\n".join(still) + "\n")


def shared():
    found = [p for p in listing() if SHARED.match(p)]
    ready(found, "every resonator")
    return found


def find(name, kit, kinds=""):
    want = name.lower().removesuffix(".uasset")
    for places in (kit.packages(), listing()):
        found = [p for p in places if re.search(kinds, p)]
        same = [p for p in found if p.lower().endswith("/" + want)]
        hits = same or [p for p in found if want in p.lower().rsplit("/", 1)[1]]
        if len(hits) > 1:
            raise SystemExit(f"{len(hits)} assets are named like {name}, give more of the path: " + ", ".join(shown(p) for p in hits[:40]))
        if hits:
            ready(hits, shown(hits[0]))
            if not os.path.exists(file(hits[0])):
                raise SystemExit(f"{shown(hits[0])} is in the paks, but unpak could not export it")
            return hits[0]
    raise SystemExit(f"no asset of the characters is named {name}; `assets` lists the kit's")


@functools.cache
def load(package):
    import uejson
    return uejson.load(file(package))


def table(package):
    return next((e["Rows"] for e in load(package) if "Rows" in e), {})


@functools.cache
def names():
    """wuwa_extract's TagNames, filled from a copy of what it reads, which takes it seconds."""
    from tagnames import TagNames

    def make():
        found = TagNames(BUILD)
        return {"shipped": found.shipped, "ids": found.ids}
    made = kept("tags", [os.path.join(provider.TAGS, BUILD, "tags.tsv")], make)
    out = TagNames.__new__(TagNames)
    out.shipped, out.ids = made["shipped"], {int(i): s for i, s in made["ids"].items()}
    return out


@functools.cache
def mode_ids():
    def make():
        import kit
        return sorted(kit.mode_rows({int(i) for i in ask("buff", "1", [])}))
    return set(kept("modes", [combat("sk", *CONTENT.split("/")[:-1], "ConfigDB", "db_buff.db")], make))


@functools.cache
def database():
    path = os.path.join(OUT, "rows.db")
    source = combat("sk", *CONTENT.split("/")[:-1], "ConfigDB")
    now = json.dumps(stamp(*(os.path.join(source, t[0]) for t in TABLES.values())))
    if os.path.exists(path):
        db = provider.db(path)
        with contextlib.suppress(sqlite3.Error):
            if db.execute("select made from stamp").fetchone()[0] == now:
                return db
        db.close()

    def write(part):
        db = sqlite3.connect(part)
        for kind, of in TABLES.items():
            say(f"reading every {kind} row, once")
            rows = subprocess.run([os.path.join(COMBAT, "kitbuild", "bin", "kitbuild.exe"), BUILD, "dump", *of],
                                  capture_output=True, encoding="utf-8", check=True).stdout
            db.execute(f"create table {kind} (id text, row text)")
            db.executemany(f"insert into {kind} values (?, ?)", ((str(json.loads(x)["Id"]), x) for x in rows.splitlines()))
            db.execute(f"create index {kind}_id on {kind} (id)")
        db.execute("create table stamp (made text)")
        db.execute("insert into stamp values (?)", [now])
        db.commit()
        db.close()
    put(path, write)
    return provider.db(path)


def ask(kind, where, given):
    return {i: json.loads(row) for i, row in database().execute(f"select id, row from {kind} where {where}", given)}
