"""Writes what the game's text calls each resonator's presses, by skill: extract/data/names/<resonator id>.json, a move's `group`, its
`stage` where it has several, a `note` where two skills would show one name, the `handle` a kit calls it by, and the `talent` its hits level with (docs/extract/names.md).
A row by `<skill id> <montage>` is a play's whose name or talent is not its skill's.

usage: python -I names.py [<slug or id> ...] [--build live|beta|<build>] [--calc <a copy of this repo>] [--to <folder>] [--show]   (from extract/engine/)
  no name: every resonator; --to: in place of extract/data/names; --show: each name with the rule and the row it is from, in place of writing
  first: actions.py and inputs.py, whose files it reads"""
import argparse
import collections
import difflib
import json
import os
import re
import sys
import unicodedata

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from engine import inputs  # noqa: E402
from look import game, rows as tables  # noqa: E402
from wuwa_extract import ROOT  # noqa: E402

KINDS = {"Basic Attack": "Basic", "Normal Attack": "Basic", "Mid-air Attack": "Midair", "Mid-Air Attack": "Midair", "Plunging Attack": "Midair",
         "Mid-air Plunging Attack": "Midair", "Mid-air": "Midair", "Heavy Attack": "Heavy", "Aimed Shot": "Heavy", "Fully Charged Aimed Shot": "Heavy", "Mid-air Heavy Attack": "Heavy", "Ground Heavy Attack": "Heavy", "HA": "Heavy",
         "Dodge Counter": "DodgeCounter", "Ground Dodge Counter": "DodgeCounter", "Mid-air Dodge Counter": "DodgeCounter", "Resonance Skill": "Skill", "Skill": "Skill", "Press": "Skill", "Mid-air Press": "Skill",
         "Hold": "Skill", "Resonance Liberation": "Liberation", "Intro Skill": "Intro", "Outro Skill": "Outro", "Forte Circuit": None}
KIND = "(?:Enhanced )?(?:" + "|".join(sorted(map(re.escape, KINDS), key=len, reverse=True)) + ")"
PAYS = re.compile(r"\s*(?:(?:Continuous|Total|Base|Skill)\s+)*(?:DMG|Damage|Healing|Shield)(?:\s+Multiplier)?(?=\s*\(Hold\)$|\s*$)")
ASIDE = re.compile(r"\b(?:per|Additional|Extra|Increase|Bonus|Hold)\b")
TERM = re.compile(r"([\d.]+)%(?:\s*\*\s*(\d+))?")
ENTRY = {"Basic": "Normal Attack", "Midair": "Normal Attack", "Heavy": "Normal Attack", "DodgeCounter": "Normal Attack", "Skill": "Resonance Skill",
         "Liberation": "Resonance Liberation", "Intro": "Intro Skill", "Outro": "Outro Skill"}
OWN = ("Skill", "Liberation", "Intro", "Outro")
TALENTS = {"Normal Attack": "Normal", "Resonance Skill": "Skill", "Resonance Liberation": "Liberation", "Intro Skill": "Intro", "Forte Circuit": "Forte"}
NUMBERS = "一二三四五六七八九"
STAGE_TAG = re.compile(rf"(?:普攻|攻击|重击|[aA])(\d|[{NUMBERS}])段?$")
LEVELS = 10
MISSPELT = {"Enlightment": "Enlightenment", "Resction": "Resection"}
GIVEN = {"QTE": "Intro", "大招": "Liberation", "极限闪避": "Dodge", "极限闪避反击": "Dodge Counter"}
CODES = {"Basic": "BA", "Midair": "MA", "Heavy": "HA", "DodgeCounter": "DC"}
DIGITS = "ZERO ONE TWO THREE FOUR FIVE SIX SEVEN EIGHT NINE".split()
SAID = {"DodgeCounter": "Dodge Counter"}


def plain(text):
    text = re.sub(r"\{Cus:Ipt,Touch=(\w+)[^}]*\}", r"\1", text or "")
    return re.sub(r"<[^>]*>", "", text).replace("\u00a0", " ").replace("’", "'")


def marks(text):
    """What the text colours: moves, effects and states."""
    return [plain(h).strip() for h in re.findall(r"<color=Highlight>((?:(?!<te )[^<]|<(?!te |/color))*)</color>", text)]


def tidy(name):
    """`Heavy Slash - Daybreak` and `Flux: Moonbow` both have a colon here, "Of" is small, and there are no quotes."""
    name = re.sub(r"\s*[-–]\s+|\s+[-–]\s*|\s*:\s*", ": ", name).strip(' "“”:-')
    for slip, right in MISSPELT.items():
        name = name.replace(slip, right)
    return re.sub(r"(?<=\w )Of(?= )", "of", name)


def letters(name):
    return re.sub(r"[^a-z0-9]", "", name.lower())


def word(text):
    """`Let's Hit the Road!` as a Rust item: `LETS_HIT_THE_ROAD`."""
    text = unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode().replace("'", "")
    text = re.sub(r"[^A-Z0-9]+", "_", text.upper()).strip("_")
    return DIGITS[int(text[0])] + text[1:] if text[:1].isdigit() else text


def last_stage(way):
    """The last skill a branch's count goes on to."""
    most = [way["skill"] + n - 1 for word, *of in way.get("when", []) if word == "count" and of[:2] == [way.get("plusCount"), "<"] for n in of[2:]]
    return way.get("upTo", min(most, default=way["skill"]))


class Handles:
    """What a rotation and a hook call each press, from its name and its cast alone. Those of the plain Basic Attack's move are `BA1`, `MA1`, `HA`,
    `DC` and `PLUNGE`; any other goes by its move's name with its stage, after the last colon where no other move of the kit ends so. A name of several
    casts is a form's, and all but its Basic Attacks say which: `TEMPEST1`, `TEMPEST_MA1`, `TEMPEST_HA`. A note comes last."""

    def __init__(self, plain, named):
        """`plain`: what the plain Basic Attack's move goes by. `named`: (group, cast, whether it is mid-air) of each press."""
        self.plain, casts, tails = plain, collections.defaultdict(set), collections.defaultdict(set)
        for group, cast, midair in named:
            move = group.removesuffix(" Plunge")
            casts[move].add(self.code(cast, midair))
            tails[word(move.split(": ")[-1])].add(move)
        self.forms = {move for move, of in casts.items() if len(of) > 1}
        kept = {*CODES.values(), "PLUNGE", *(word(move) for move in casts if ": " not in move)}
        self.short = {tail for tail, moves in tails.items() if len(moves) == 1 and tail not in kept}

    @staticmethod
    def code(cast, midair):
        cast = "Midair" if midair and cast == "Basic" else cast
        return CODES.get(cast) or word(cast or "")

    def of(self, group, stage, note, cast, midair):
        move, code = group.removesuffix(" Plunge"), self.code(cast, midair)
        number, after = str(stage or ""), f"_{word(note)}" if note else ""
        if move in self.plain and code in CODES.values():
            return ("PLUNGE" if move != group else code + number) + after
        tail = word(move.split(": ")[-1])
        own = tail if tail in self.short else word(move)
        if move != group:
            return own + "_PLUNGE" + after
        if move in self.forms and code and code != "BA":
            return f"{own}_{code}{number}{after}"
        return own + ("_" if own[-1].isdigit() and number else "") + number + after


class Label:
    """One row of a tree entry's numbers: `Mid-air Attack Stage 2 DMG`, with its parts and its multipliers by level."""

    def __init__(self, entry, row, at):
        self.entry, self.at, self.text, self.zh = entry, at, plain(row["name"].get("en")).strip(), row["name"].get("zh-Hans") or ""
        hits = [h for v in row.get("variants") or [] for h in v["hits"]]
        self.hits = {h["id"] for h in hits} | {i for h in hits for i in h.get("alt") or []}
        text = PAYS.sub("", re.sub(r" DMG in Resonance Mode - .*", " DMG", self.text)).strip()
        self.pays = text != self.text or bool(self.hits)
        self.aside = bool(ASIDE.search(text))
        self.stage, self.note = None, None
        if m := re.match(rf"{KIND} Stage (\d+): (.+)$", text):
            text, self.note = text[:m.start(2) - 2], tidy(m[2])
        if m := re.search(r"\s*\(?Stage (\d+)\)?|(?<=[a-z]) (\d)$", text):
            self.stage = int(m[1] or m[2])
            text = (text[:m.start()].rstrip(" -:") + text[m.end():]).strip()
        kinds = re.findall("|".join(sorted(map(re.escape, KINDS), key=len, reverse=True)), text)
        self.kinds = {KINDS[k] for k in kinds}
        text = re.sub(rf"^(?:{KIND}(?:\s*[-:]\s*|$))+", "", text)
        text = re.sub(rf"^{KIND}\s+(?=[A-Z0-9])", "", text)
        text = re.sub(rf"(?:\s*[-:]\s*|(?<=\w)\s+){KIND}(?=$|\s*[-:])", "", text)
        self.name = tidy(text)
        self.levels = [[(round(float(n) * 100), int(times or 1)) for n, times in TERM.findall(value or "")] for value in (row["values"][0] if row["values"] else [])[:LEVELS]]
        self.sum = sum(n * times for n, times in self.levels[0]) if self.levels else 0

    def __repr__(self):
        return f"<{self.text}>"


class Entry:
    """One of the skill tree's: its name, its numbers, and the moves its headings name."""

    def __init__(self, row, at):
        self.type, self.name, self.damage = row["typeName"]["en"], tidy(plain(row["name"].get("en"))), set(row["damage"])
        text = (row.get("describe") or {}).get("en") or ""
        self.text = plain(text)
        self.headings = [plain(h).strip() for h in re.findall(r"<size=40><color=Title>(.*?)</color></size>", text)]
        self.marks = marks(text)
        self.labels = [Label(self, x, at + n) for n, x in enumerate(row["levels"])]
        self.moves = [self.move(h) for h in self.headings if h not in KINDS]

    @staticmethod
    def move(heading):
        """A heading as (kind, name): `Basic Attack - Real Fantasy`, `Cosmos: Dodge Counter`."""
        for shape in (rf"(?P<k>{KIND})\s*[-:]\s*(?P<n>.+)$", rf"(?P<n>.+?)\s*[-:]\s*(?P<k>{KIND})$"):
            if m := re.match(shape, heading):
                return KINDS.get(m["k"].removeprefix("Enhanced ")), tidy(m["n"])
        return None, tidy(heading)

    def named(self, kinds):
        """The one move its headings name of these kinds. A name behind several kinds is a form's, not a move's."""
        by = collections.defaultdict(set)
        for kind, name in self.moves:
            by[name].add(kind)
        found = [name for name, of in by.items() if len(of) == 1 and of & kinds]
        return found[0] if len(found) == 1 else None

    def heads(self, name):
        """Whether a heading names it, or it is a part of what one names."""
        parts = {letters(x) for _, n in self.moves for x in (n, *n.split(": "))}
        return bool(parts & {letters(x) for x in (name, name.split(": ")[0])})

    def says(self, name):
        """Whether it is a move's whole name in the text: a heading's or a coloured one's."""
        return letters(name) in {letters(tidy(x)) for x in (*self.marks, *(n for _, n in self.moves))}


def fits(label, have):
    """How well a play's hits are a label's numbers, at every level: 4 the very same hits, 3 their sum, 2 the label is some of
    them, 1 they are some of the label's; and how much of the play it is."""
    levels = label.levels
    if not levels or not levels[0] or not have or any(len(h) < len(levels) for h in have):
        return 0, 0
    want, times = [[at[j][0] for at in levels] for j in range(len(levels[0]))], [t for _, t in levels[0]]
    rest, missing = list(have), 0
    for w, n in zip(want, times):
        for _ in range(n):
            hit = next((h for h in rest if all(abs(a - b) <= 1 for a, b in zip(h, w))), None)
            if hit is None:
                missing += 1
            else:
                rest.remove(hit)
    share = min(1, label.sum / max(1, sum(h[0] for h in have)))
    if not missing:
        return (2 if rest else 4), share
    total = [sum(w[i] * n for w, n in zip(want, times)) for i in range(len(levels))]

    def summed(some):
        return all(abs(sum(h[i] for h in some) - total[i]) <= sum(times) + len(some) for i in range(len(total)))
    if summed(have):
        return 3, 1
    if any(summed(have[a:b]) for a in range(len(have)) for b in range(a + 2, len(have) + 1)):
        return 2, share
    return (1, share) if missing < sum(times) and not rest else (0, 0)


class Kit:
    def __init__(self, slug, data=os.path.join(ROOT, "extract", "data")):
        kit = game.Kit(slug)
        self.slug, self.id = kit.slug, str(kit.id)
        with open(os.path.join(data, "actions", self.id + ".json"), encoding="utf-8") as f:
            self.actions = json.load(f)
        self.entries, at = [], 0
        for s in kit.data["kitText"]["skills"]:
            self.entries.append(Entry(s, at)); at += len(s["levels"])
        self.labels = [x for e in self.entries for x in e.labels if x.pays]
        texts = [x for of in ("chain", "terms") for x in kit.data["kitText"][of]]
        known = {letters(m) for e in self.entries for m in (e.name, *e.headings, *e.marks, *(x.name for x in e.labels))}
        chain = [(c.get("describe") or {}).get("en") or "" for c in kit.data["kitText"]["chain"]]
        self.chain = [sorted({tidy(m) for m in marks(text) if letters(tidy(m)) not in known}) for text in chain]
        self.text = "\n".join([f"{e.name}\n{e.text}" for e in self.entries] + [x.text for e in self.entries for x in e.labels]
                              + [plain((c.get(k) or {}).get("en")) for c in texts if isinstance(c, dict) for k in ("name", "title", "describe", "text")])
        self.rates = {int(i): r["RateLv"][:LEVELS] for i, r in kit.data["damage"].items() if any(r.get("RateLv") or ())}
        self.branches = {int(i): [b["dmg"] for b in r["branches"]] for i, r in kit.data["damage"].items() if r.get("branches")}
        self.plays = {int(s): [{"montage": p.get("montage") or p.get("name"), "held": p.get("held"), "midair": p.get("midair"),
                                "hits": [h["damage"] for h in p.get("hits", []) if h.get("damage")]} for p in v["plays"]] for s, v in kit.frames["skills"].items()}
        self.skills = {int(i): {"name": row.get("SkillName") or "", "genre": row.get("SkillGenre"),
                                "tags": [game.names().name(t) for t in inputs.bp.default(row.get("SkillTag") or [])]}
                       for _, i, row in tables.tables(kit, tables.SKILLS) if i.isdigit() and i.startswith(self.id)}
        self.casts = {}
        for key, row in self.actions.items():
            head = key.split(" ", 2)
            if head[0].isdigit() and (row.get("cast") or row.get("hits")):
                of = self.casts.setdefault(int(head[0]), {"cast": None, "midair": False})
                of["cast"] = of["cast"] or row.get("cast")
                of["midair"] |= key.endswith(" midair")
        with open(os.path.join(data, "inputs", self.id + ".json"), encoding="utf-8") as f:
            self.inputs = json.load(f)
        self.ways = collections.defaultdict(list)
        for name, events in self.inputs.items():
            for event, ways in events.items():
                for way in ways if name != "tags" and " " in event else ():
                    for skill in range(way["skill"], last_stage(way) + 1) if "skill" in way else ():
                        self.ways[skill].append((event, way.get("when", [])))
        places = {s: {next((c[0] for c in when if c[0] in ("air", "ground")), "any") for _, when in of} for s, of in self.ways.items()}
        for skill in [skill for skill, place in places.items() if place == {"any"}]:
            places[skill] = self.let_go(skill, places) or places[skill]
        self.swaps = {skill for skill, of in self.ways.items() if {event for event, _ in of} == {inputs.ARRIVES}}
        for skill, of in self.casts.items():
            of["midair"] = places.get(skill) == {"air"} or of["midair"] and "ground" not in places.get(skill, ())
        self.places = places
        self.spell()
        self.link()

    def let_go(self, skill, places):
        """Where what is let go of stands: where its hold does, whose tag every branch that gives it asks."""
        holds = {s for s, of in self.ways.items() if any(event.endswith(" hold") for event, _ in of)}
        tags = [{self.inputs["tags"].get(str(c[1])) for c in when if c[0] == "tag"} if event.endswith(" release") else set() for event, when in self.ways[skill]]
        of = [{s for s in holds if asked & set(self.skills.get(s, {}).get("tags", ()))} for asked in tags]
        return set().union(*(places[s] for s in set().union(*of))) if all(of) else None

    def stage(self, skill):
        """By its tag (`普攻2`), else as its developer counts it (`电锯第2段`, `空中-II`)."""
        if m := re.search(r"空中-(I{1,3})$", self.dev(skill)):
            return len(m[1])
        for text in (*self.skills.get(skill, {}).get("tags", ()), ""):
            if m := STAGE_TAG.search(text) or not text and re.search(rf"第?(\d|[{NUMBERS}])段", self.dev(skill)):
                return int(m[1]) if m[1].isdigit() else NUMBERS.index(m[1]) + 1
        return None

    def rolls(self, skill, keys=()):
        """What hits together may be a label's numbers, and how much they are the press: 3 all of its own plays, 2 each of them, 1 all of the
        skill's or its first that hits, 0 the others, those of a state, and at last the damage rows of the skill's number."""
        own = {}
        for key in keys:
            number, montage, tail = (*key.split(" ", 2), "", "")[:3]
            if not number.isdigit():
                own[key] = {"hits": [int(montage)]}
                continue
            held = bool(tail and tail != "midair" and not tail.isdigit())
            found = [p for p in self.plays.get(int(number), []) if p["montage"] == montage and bool(p["held"]) == held]
            for p in found[:1] if not held else [p for p in found if p["held"].split(".")[-1] == tail or p["held"].endswith(tail)] or found[:1]:
                own[key] = p
        plays, seen = self.plays.get(skill, []), False
        free = list({p["montage"]: p for p in reversed(plays) if not p["held"]}.values())[::-1]
        near = [i for i in self.rates if str(i).startswith(str(skill))]
        for of, mine in ((list(own.values()), 3), *(([p], 2) for p in own.values()), (free, 1), *(([p], None) for p in free), *(([p], 0) for p in plays if p["held"]),
                         *(([{"hits": [i]}], -1) for i in near)):
            hits = [h for p in of for h in p["hits"]]
            if not any(h in self.rates or h in self.branches for h in hits):
                continue
            if mine is None:
                mine, seen = 0 if seen else 1, True
            yield mine, hits
            if switched := max((len(self.branches.get(h, ())) for h in hits), default=0):
                yield from ((mine, [self.branches[h][min(n, len(self.branches[h]) - 1)] if h in self.branches else h for h in hits]) for n in range(switched))

    def ranked(self, skill, cast, keys=()):
        """The labels whose numbers a skill's hits are, best first, with how good each is."""
        stage, best = self.stage(skill), {}
        for mine, hits in self.rolls(skill, keys):
            have = [self.rates[h] for h in hits if h in self.rates]
            for label in self.labels:
                fit, share = fits(label, have)
                if not fit and label.hits & set(hits):
                    fit, share = 1, 0
                if fit:
                    score = (fit >= 2, mine, fit >= 3, bool(label.entry.damage & set(hits)), ("DodgeCounter" in label.kinds) == (cast == "DodgeCounter"),
                             not label.aside, fit, stage is not None and stage == label.stage, round(share, 1), label.entry.type == ENTRY.get(cast), round(share, 2))
                    best[label.at] = max(best.get(label.at, (score, label)), (score, label), key=lambda x: x[0])
        return sorted(best.values(), key=lambda x: (x[0], -x[1].at), reverse=True)

    def tied(self, ranks):
        return [x for score, x in ranks if score == ranks[0][0]]

    def link(self):
        """Each skill's label, and what tells labels of the same numbers apart."""
        self.ranks = {s: r for s, of in self.casts.items() if (r := self.ranked(s, of["cast"]))}
        tied = {s: self.tied(r) for s, r in self.ranks.items()}
        self.words, self.all = collections.defaultdict(collections.Counter), collections.Counter()
        for s, of in tied.items():
            if len({x.name for x in of}) == 1 and of[0].name:
                self.all.update(set(re.findall(r"\w+", of[0].name)))
                for c in self.signs(s):
                    self.words[c].update(set(re.findall(r"\w+", of[0].name)))
        self.of, self.taken = {}, collections.Counter()
        for s, of in sorted(tied.items(), key=lambda x: (len(x[1]), x[0])):
            self.of[s] = self.pick(s, of)
            self.taken[self.of[s].at] += 1

    def pick(self, skill, of):
        """Of labels as good as each other: the one whose words the kit's other skills with these characters in their developer's name have,
        whose Chinese has these characters, that no other skill has, of its kind, the shortest."""
        cast = self.casts.get(skill) or {"cast": None, "midair": False}
        kinds = {cast["cast"]} | ({"Midair"} if cast["midair"] else set())

        def says(label):
            others = [x for x in of if x is not label]
            mine = set(re.findall(r"\w+", label.name)) - {w for x in others for w in re.findall(r"\w+", x.name)}
            votes = sum(max(0, self.words[c][w] / sum(self.words[c].values()) - self.all[w] / sum(self.all.values()))
                        for c in self.signs(skill) if c in self.words for w in mine)
            zh = sum(c in label.zh for c in self.signs(skill) if not any(c in x.zh for x in others))
            return round(votes, 1), zh, -self.taken[label.at], bool(label.kinds & kinds) - bool(label.kinds - kinds), -len(label.name), -label.at
        return max(of, key=says)

    def dev(self, skill):
        return self.skills.get(skill, {}).get("name", "")

    def signs(self, skill):
        return set(re.findall(r"[㐀-鿿]", self.dev(skill)))

    def spell(self):
        """How the text spells each name: of names with the same letters, or a letter apart, a heading's, then the one it has most often."""
        said = collections.Counter()
        for e in self.entries:
            said.update([e.name] * 5 + [n for _, n in e.moves] * 5 + [tidy(m) for m in e.marks] + [x.name for x in e.labels if x.name])
        self.spelled = {}
        for name in said:
            like = [n for n in said if letters(n) == letters(name) or len(name) > 8 and re.sub(r"\D", "", n) == re.sub(r"\D", "", name)
                    and abs(len(n) - len(name)) <= 2 and difflib.SequenceMatcher(None, letters(n), letters(name)).ratio() > 0.95]
            self.spelled[name] = max(like, key=lambda n: (sum(said[m] for m in like if letters(m) == letters(n)), said[n], n == name))

    def together(self, ranks, entry):
        """Two labels or more that are a play's hits only together: what their names begin with alike, else their entry's name."""
        of = [x for score, x in ranks if score[:2] == ranks[0][0][:2] and score[6] == 2 and x.entry is entry and not x.aside and x.stage is None and x.name]
        if ranks[0][0][6] != 2 or any(entry.says(x.name) for x in of if x.name != entry.name) or len({x.name for x in of}) < 2 or not 0.97 < sum(score[-1] for score, x in ranks if x in of and score[:2] == ranks[0][0][:2]) < 1.03:
            return None
        if entry.name in {x.name for x in of}:
            return None
        words = []
        for at in zip(*(x.name.split() for x in of)):
            if len(set(at)) > 1:
                break
            words.append(at[0])
        return " ".join(words).strip(" :") or entry.name

    def name(self, skill, cast, midair, sole=False, used=(), keys=()):
        """(group, stage, why, whether a label is all of these plays' numbers, the label's own note)"""
        kinds = {cast} | ({"Midair"} if midair and cast == "Basic" else set())
        home = next((e for e in self.entries if e.type == ENTRY.get(cast)), None)
        ranks = self.ranked(skill, cast, keys)
        if ranks and ranks[0][0][1] < 0 and cast in OWN and home and ranks[0][1].entry is not home:
            ranks = []
        tag, best, plunge = self.stage(skill), None, True
        if (m := re.search(r"共鸣(\d)", self.dev(skill))) and len(own := self.chain[int(m[1]) - 1]) == 1:
            return own[0], None, "sequence", True, None
        if ranks:
            of, best = self.tied(ranks), self.of.get(skill)
            if best not in of and not (best and of[0].aside and not best.aside):
                best = self.pick(skill, of)
            entry, group, stage, why = best.entry, best.name, best.stage, "label"
            if whole := self.together(ranks, entry):
                group, why = whole, "together"
            elif not group:
                named = entry.named(kinds) if entry is not home or cast == "DodgeCounter" and "Dodge Counter" not in entry.headings else None
                group, why = (named, "heading") if named else (entry.name, "entry")
            elif entry.type == ENTRY.get(cast) and cast in OWN and (not entry.heads(group) and (sole or ranks[0][0][6] == 2 and ranks[0][0][-1] < 0.5) or ranks[0][0][1] < 0):
                group, why = entry.name, "sole"
            plunge = why != "label" or "Midair" in best.kinds and any(x.name == best.name and "Midair" not in x.kinds for x in self.labels)
        elif home:
            entry, stage = home, None
            left = {n for e in self.entries for k, n in e.moves if k == cast and cast != "Basic" and n not in used}
            group, why = (left.pop(), "heading left") if len(left) == 1 else (home.name, "home")
        else:
            return None, None, "nothing", False, None
        falls = re.search("下落|落地", self.dev(skill)) or any(key.startswith(f"{skill} ") and key.endswith(" midair") for key in self.actions)
        several = len({x.stage for x in self.labels if x.name == group} - {None}) > 1
        if stage is None and (cast == "Basic" and not (midair and falls) or several and cast in OWN):
            stage = tag
        if cast == "DodgeCounter" and not (best and "DodgeCounter" in best.kinds):
            stage = None
        group = self.spelled.get(group, group)
        if midair and cast == "Basic" and stage is None and plunge and falls:
            group += " Plunge"
        return group, stage, why, why == "together" or bool(ranks) and ranks[0][0][1] == 3 and (ranks[0][0][6] == 4 or ranks[0][0][-1] >= 0.9 and len(keys) == 1), best and best.note

    def moves(self):
        """The name of each skill that is cast, and of each of its plays where that is another: {key: (group, stage, note, why)}."""
        pressed = {s: of for s, of in self.casts.items() if s in self.ways or s in self.swaps}
        skills = collections.Counter(of["cast"] for of in pressed.values())
        used = {self.spelled.get(x.name, x.name) for s, x in self.of.items() if s in pressed}
        out = {}
        for skill, of in self.casts.items():
            sets, casts = collections.defaultdict(dict), {}
            for key, row in self.actions.items():
                number, montage, held = (*key.split(" ", 2), "", "")[:3]
                if number == str(skill):
                    held = held.removesuffix("midair").strip()
                    sets[held].setdefault(montage, []).append(key)
                    casts[held] = casts.get(held) or row.get("cast")

            def called(keys, held=""):
                return self.name(skill, "DodgeCounter" if "极限闪避反击" in held else casts.get(held) or of["cast"], of["midair"], skills[of["cast"]] <= 1, used, keys)
            out[str(skill)] = plain = called([keys[0] for keys in sets[""].values()])
            for held, plays in sets.items():
                keys = [key for same in plays.values() for key in same]
                whole = called([same[0] for same in plays.values()], held) if held else plain
                out.update({key: whole for key in keys if whole[:2] != plain[:2]})
                if whole[3]:
                    continue
                for key in keys:
                    own = called([key], held)
                    if own[3] and (own[0] != whole[0] or own[4]):
                        out[key] = own
        told = {key: row[4] for key, row in out.items() if row[4]}
        out = {key: row[:3] for key, row in out.items()}
        stages = collections.defaultdict(set)
        for group, stage, _ in out.values():
            stages[group].add(stage)
        out = {key: (group, stage if len(stages[group] - {None}) > 1 else None, why) for key, (group, stage, why) in out.items() if group}
        notes = self.notes({s: out[str(s)][:2] for s in pressed if str(s) in out})
        rows = {key: (group, stage, told.get(key) or notes.get(int(key.split(" ", 1)[0])), why) for key, (group, stage, why) in out.items()}
        return self.handled(rows, pressed)

    def talent(self, keys):
        """The tree entry whose `DamageList` has a hit's damage row, the first of several (RoleSkillData.SetSkillReferenceMapBySkillId); of a press
        with hits of two, the one that has the most of its multipliers."""
        of = collections.Counter()
        for hit in (h for key in keys for h in self.actions[key].get("hits", []) if "damage" in h):
            entry = next((e for e in self.entries if hit["damage"] in e.damage), None)
            of[TALENTS.get(entry.type) if entry else None] += hit["mv"]
        return max(of, key=of.get) if of else None

    def talents(self):
        """The talent of each skill, of the montages it plays in no special case, and of each of its plays where that is another."""
        plays, out = collections.defaultdict(list), {}
        for key in self.actions:
            if (skill := key.split(" ", 1)[0]).isdigit():
                plays[skill].append(key)
        for skill, keys in plays.items():
            plain = [key for key in keys if len(key.split(" ")) < 3 and not self.actions[key].get("otherwise")]
            out[skill] = self.talent(plain) or self.talent(keys)
            out.update((key, own) for key in keys if (own := self.talent([key])) and own != out[skill])
        return out

    def handled(self, rows, pressed):
        """Each row with its handle. Of several with one, a press's of the lowest id has it, and the others' end in their skill's id."""
        def cast(key):
            of = self.casts[int(key.split(" ", 1)[0])]
            return of["cast"], of["midair"]
        order = sorted(rows, key=lambda key: (int(key.split(" ", 1)[0]) not in pressed, int(key.split(" ", 1)[0]), key))
        first = next((rows[key][0] for key in order if cast(key) == ("Basic", False) and rows[key][1] == 1), None)
        handles = Handles({first, self.entries[0].name}, [(rows[key][0], *cast(key)) for key in order if int(key.split(" ", 1)[0]) in pressed])
        out, taken = {}, {}
        for key in order:
            group, stage, note, why = rows[key]
            handle, skill = handles.of(group, stage, note, *cast(key)), key.split(" ", 1)[0]
            if taken.setdefault(handle, skill) != skill:
                handle += f"_{skill}"
            out[key] = group, stage, note, handle, why
        return out

    def notes(self, named):
        """What sets a skill apart from the one it shares a name with: that it is mid-air, a swap-in, of a Sequence, or what its branch comes
        after. One of them is left without."""
        alike, out = collections.defaultdict(list), {}
        for skill, name in named.items():
            cast = self.casts[skill]
            alike[cast["cast"], cast["midair"] and cast["cast"] == "Basic", *name].append(skill)
        for skills in alike.values():
            found = {skill: self.apart(skill, [s for s in skills if s != skill], named) for skill in skills}
            if all(found.values()) and (pressed := set(found) - self.swaps):
                found.pop(min(pressed))
            out.update({skill: note for skill, note in found.items() if note})
        return out

    def apart(self, skill, others, named):
        own, place = self.casts[skill], self.places.get(skill)
        if not others:
            return None
        if skill in self.swaps:
            return "Swap-In"
        if own["cast"] != "Basic" and any(own["midair"] > self.casts[s]["midair"] or "ground" not in place and self.places.get(s) == {"ground"} for s in others):
            return "Mid-Air"
        after = {self.after(skill, when, named) for _, when in self.ways[skill]}
        return after.pop() if len(after) == 1 else None

    def after(self, skill, when, named):
        """What a branch asks for that a move before it leaves: one of the tags every cast of a kind has, a Sequence's, or a skill's own. The stage
        before it is nothing to note."""
        cast = self.casts[skill]["cast"]
        for tag in (self.inputs["tags"].get(str(c[1]), "") for c in when if c[0] == "tag"):
            last = tag.rsplit(".", 1)[-1]
            if m := re.search(r"共鸣(\d)$", tag):
                return f"S{m[1]}"
            if ".Common." in tag and last in GIVEN and not (cast == "DodgeCounter" and last == "极限闪避"):
                return f"After {GIVEN[last]}"
            of = {s for s in named if tag in self.skills.get(s, {}).get("tags", ()) and s != skill} if ".Common." not in tag else ()
            stage = named[skill][1]
            if not of or any(named[s][0] == named[skill][0] and (stage is None or named[s][1] == stage - 1) for s in of) or stage and any(self.stage(s) == stage - 1 for s in of):
                continue
            casts = {self.casts[s]["cast"] for s in of}
            if len(casts) == 1:
                before = casts.pop()
                groups = {named[s][0] for s in of}
                if any(group in named[skill][0] and before == cast for group in groups):
                    return None
                alone = len({named[s][0] for s in named if self.casts[s]["cast"] == before}) == 1
                return f"After {SAID.get(before, before) if alone or len(groups) > 1 or groups == {named[skill][0]} else groups.pop()}"
        return None


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("slugs", nargs="*")
    parser.add_argument("--build", default="live")
    parser.add_argument("--calc", default=str(ROOT))
    parser.add_argument("--to")
    parser.add_argument("--show", action="store_true")
    args = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    game.use(args.build)
    data, written = os.path.join(args.calc, "extract", "data"), 0
    to = args.to or os.path.join(data, "names")
    if not args.show:
        os.makedirs(to, exist_ok=True)
    for slug in args.slugs or sorted(k["slug"] for k in game.kits()):
        kit = Kit(slug, data)
        named, talents = kit.moves(), kit.talents()
        named.update((key, named[skill]) for key in talents if key not in named and (skill := key.split(" ", 1)[0]) in named)
        rows = sorted(named.items(), key=lambda row: (int(row[0].split(" ", 1)[0]), row[0]))
        written += len(rows)
        if args.show:
            print(*(f"{kit.slug} {key} {handle}: {group} {stage or ''} {f'({note})' if note else ''} [{talents.get(key)}] <- {why}: {kit.of.get(int(key.split(' ', 1)[0]))}" for key, (group, stage, note, handle, why) in rows), sep="\n")
            continue
        out = {key: {"group": group} | ({"stage": stage} if stage else {}) | ({"note": note} if note else {}) | {"handle": handle}
               | ({"talent": talent} if (talent := talents.get(key)) else {}) for key, (group, stage, note, handle, _) in rows}
        with open(os.path.join(to, f"{kit.id}.json"), "w", encoding="utf-8", newline="\n") as f:
            f.write("{\n" + ",\n".join(f'  "{key}": {json.dumps(row, ensure_ascii=False)}' for key, row in out.items()) + "\n}\n")
    print(f"{written} names from {game.BUILD}")


if __name__ == "__main__":
    main()
