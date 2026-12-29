"""Prints the game's echo timelines (`echoes.py anims --json`) beside the kits' echo presses, by mainslot id.
usage: python -I echocompare.py <anims.jsonl> <kits.json>   (from extract/engine/; the second from
`cargo run --profile quick -- kits` in engine)
Hits read world(montage)/MV; ~ a moving bullet, ? a curve not exported.
A transform montage adds its free (animFrames) and block (transformFrames) ends (docs/extract/actions.md "Echoes")."""
import json
import sys

KINDS = {"EVisionType::NewEnumerator0": "summon", "EVisionType::NewEnumerator1": "transform"}


def lines(path: str) -> list:
    return [json.loads(x) for x in open(path, encoding="utf-8") if x.startswith("{")]


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    kit = json.load(open(sys.argv[2], encoding="utf-8"))["echoes"]
    for e in lines(sys.argv[1]):
        print(f"### {e['name']} [{KINDS.get(e['type'], e['type'])}{' gourd' if e['gourd'] else ''}]")
        for s in e["skills"]:
            ms = [m for m in s["montages"] if not m.get("missing")]
            ends = [f"{m['name']}:{m['length']}" + "".join(f" {ev[2].split('.')[-1]}@{ev[0]:g}({ev[1]})" for ev in m["events"])
                    + (" | free {free:g} block {block:g}".format(**m["morph"]) if m.get("morph") else "") for m in ms]
            hits = [f"{h['frame']:g}({h.get('raw', 0):g})/{h.get('mv', '?')}" + ("~" if h.get("moves") else "") + ("?" if h.get("curveMissing") else "")
                    for m in ms for h in m["hits"]]
            print(f"  game {s['id']} IL{s['il']} next{s['window']} | {'; '.join(ends)}")
            print(f"       hits {' '.join(hits)}")
        k = kit.get(str(e["id"]))
        for a in (k or {}).get("actions", []):
            print(f"  kit  {a['name']} anim {a['endSkill']} tf {a['blocks']['morph']} chain {a['chainFrame']} cp {a['castPriority']} | hits {' '.join(f"{h['hitFrame']}/{h['mv']}" for h in a['bullets'])}")
        if not k:
            print("  kit  (no mainslot match)")
