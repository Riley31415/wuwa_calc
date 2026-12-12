"""Frame data from I.R.I.S. (iriscalcs.moe, its public "Frame data" tab): every character's skills with their totals,
cancels, no-swap windows, time stops, priorities (and when they change), cooldowns, on-cast Concerto / Energy, and each
hit's frame, commit ("kept from") frame, multiplier, Concerto, Energy and Off-Tune. Kept as fetched
(data/iris/raw/<slug>.json) and converted to wuwalab's ability format (data/iris/<slug>.json), which
tools/build_app_data.py reads for characters data/wuwalab has none of.

    python tools/iris/fetch_iris.py              # fetch every character (skips ones already fetched), convert
    python tools/iris/fetch_iris.py --refetch    # fetch them all again
    python tools/iris/fetch_iris.py --offline    # convert what data/iris/raw has

The site is a TanStack Start app: its server functions answer GET /_serverFn/<id>?payload=<seroval JSON> with seroval
JSON (decoded here). Its hits count from 1 (a hit wuwalab has at frame 46 is at 47): each hit's frame and commit
frame are moved back one to wuwalab's count from 0; totals, cancels, windows and marks already match it. Its on-cast
Energy leaves out a Liberation's cost: the kit's Resonance Cost is put on the skill cast with the Liberation key.
"""
import json
import os
import re
import sys
import time
import urllib.parse
import urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fetch_frame_sheet import resonance_cost  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT = os.path.join(ROOT, 'data', 'iris')
RAW = os.path.join(OUT, 'raw')
BASE = 'https://iriscalcs.moe/_serverFn/'
FN = {
    'pages': '93b2ef5ade380b30d8709fdf6239dfa40565eb5f2176f617e0f7b34278cd41fc',      # the character list
    'page': 'bbb6c2d984d5778498355c6b221f1870bb058ba7a43c9367aeb328aa8afd65bb',       # a character (its modes)
    'frames': 'fa0792427f83824aeb9b9e09f85ce8366dfdb5913abe118940b8afe61ecb077c',     # its public frame data
}
HEADERS = {
    'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36',
    'x-tsr-serverFn': 'true', 'accept': 'application/x-tss-framed, application/x-ndjson, application/json',
    'Referer': 'https://iriscalcs.moe/characters', 'sec-fetch-site': 'same-origin', 'sec-fetch-mode': 'cors', 'sec-fetch-dest': 'empty',
}
CONST = {0: None, 1: None, 2: True, 3: False, 4: -0.0, 5: float('inf'), 6: float('-inf'), 7: float('nan')}
# iris's damage types as wuwalab's
DTYPE = {'basic': 'basic_attack', 'heavy': 'heavy_attack', 'skill': 'resonance_skill', 'liberation': 'resonance_liberation',
         'intro': 'intro', 'outro': 'outro', 'echo': 'echo_skill', 'tune-break': 'tune_break', 'tuneBreak': 'tune_break'}
GENRE = {'skill': 'skill', 'liberation': 'liberation', 'intro': 'intro', 'outro': 'outro', 'tune-break': 'tunebreak', 'other': 'none'}
# the input a Basic Attack / Forte skill is cast with (its key; held Attack: a Heavy Attack), else its first hit's type
KEY_GENRE = {'attack': 'basic', 'skill': 'skill', 'liberation': 'liberation', 'echo': 'echo', 'dodge': 'basic', 'jump': 'basic'}
HIT_GENRE = {'basic': 'basic', 'heavy': 'heavy', 'skill': 'skill', 'liberation': 'liberation'}


def genre(s):
    if s['kind'] in GENRE:
        return GENRE[s['kind']]
    k = s.get('input') or s.get('reach') or {}
    if k.get('key') == 'attack' and k.get('hold'):
        return 'heavy'
    if k.get('key') in KEY_GENRE and k.get('key') != 'jump':
        return KEY_GENRE[k['key']]
    first = next((h['damage']['damageType'] for h in s.get('hits') or [] if h['damage']['damageType'] in HIT_GENRE), None)
    return HIT_GENRE.get(first, 'basic')


def gauge_scale(g):
    """Raw units per Forte point: the gauge's maximum over its points (else hundredths for a gauge of 1000 or more)."""
    if g.get('points'):
        return g['maximum'] / g['points']
    return 100 if g['maximum'] >= 1000 else 1
SCALING = {'ATK': 'attack', 'HP': 'hp', 'DEF': 'defense'}
ELEMENT = {1: 'glacio', 2: 'fusion', 3: 'electro', 4: 'aero', 5: 'spectro', 6: 'havoc'}


def slug(name):
    return {'Yangyang: Xuanling': 'xuanling'}.get(name) or re.sub(r'[^a-z]', '', name.lower().replace('rover:', 'rover'))


def decode(node, refs):
    t = node.get('t')
    if t in (0, 1):
        return node['s']
    if t == 2:
        return CONST[node['s']]
    if t == 4:
        return refs[node['i']]
    if t == 9:
        out = []
        refs[node['i']] = out
        out.extend(None if x is None else decode(x, refs) for x in node['a'])
        return out
    if t in (10, 11):
        out = {}
        refs[node['i']] = out
        p = node.get('p') or {'k': [], 'v': []}
        for k, v in zip(p['k'], p['v']):
            out[k] = decode(v, refs)
        return out
    if t == 25:
        raise RuntimeError(json.dumps(node)[:300])
    raise ValueError(f'unknown seroval node {t}: {str(node)[:200]}')


def ser(v, ids):
    if isinstance(v, bool):
        return {'t': 2, 's': 2 if v else 3}
    if isinstance(v, (int, float)):
        return {'t': 0, 's': v}
    if isinstance(v, str):
        return {'t': 1, 's': v}
    i = ids[0]
    ids[0] += 1
    return {'t': 10, 'i': i, 'p': {'k': list(v.keys()), 'v': [ser(x, ids) for x in v.values()]}, 'o': 0}


def call(fn, data=None):
    url = BASE + FN[fn]
    if data is not None:
        payload = json.dumps({'t': ser({'data': data}, [0]), 'f': 63, 'm': []}, separators=(',', ':'))
        url += '?' + urllib.parse.urlencode({'payload': payload})
    with urllib.request.urlopen(urllib.request.Request(url, headers=HEADERS), timeout=60) as r:
        j = json.loads(r.read().decode('utf-8'))
    return decode(j, {})['result']


def fetch(refetch):
    os.makedirs(RAW, exist_ok=True)
    chars = call('pages')['characters']
    for c in chars:
        p = os.path.join(RAW, f"{slug(c['name'])}.json")
        if os.path.exists(p) and not refetch:
            continue
        page = call('page', {'roleId': c['roleId']})
        time.sleep(0.5)
        frames = {}
        for m in page.get('modes') or [None]:
            data = {'roleId': c['roleId'], **({'skillBranch': m['id']} if m else {})}
            frames[str(m['id']) if m else ''] = call('frames', data)
            time.sleep(0.5)
        with open(p, 'w', encoding='utf-8', newline='\n') as f:
            json.dump({'character': c, 'modes': page.get('modes') or [], 'version': page.get('version'), 'frames': frames},
                      f, ensure_ascii=False, indent=1)
        print('fetched', c['name'], sum(len(v['skills']) for v in frames.values()), 'skills')


def ability(s, gauges, mode=None, label=None, cost=None):
    """One iris skill (or one of its branches) as a wuwalab ability."""
    win = {w['kind']: w for w in s.get('windows') or []}
    total = s.get('totalFrame') if s.get('totalFrame') is not None else s.get('endFrame') or 0
    tl = sorted({(0, s['priority'])} | {(m['frame'], m['priority']) for m in s.get('marks') or [] if m.get('priority') is not None})
    hits = []
    for h in s.get('hits') or []:
        d = h['damage']
        hits.append({'frame': max(0, h['frame'] - 1), **({'commit_frame': max(0, h['keptFrom'] - 1)} if h.get('keptFrom') is not None else {}),
                     'motion_value': round((d.get('motionValue') or 0) * 100), 'motion_value_scaling': SCALING.get(d.get('scaling'), d.get('scaling')),
                     'attribute': ELEMENT.get(d.get('element'), d.get('element')), 'damage_type': DTYPE.get(d.get('damageType'), d.get('damageType')),
                     'sub_type': None, 'damage_id': d.get('damageId'), 'concerto': round(h.get('concerto') * 100), 'energy': round(h.get('energy') * 100),
                     'off_tune': d.get('offTune') or 0, **({'by': h['by']} if h.get('by') else {})})
    oc = (s.get('totals') or {}).get('onCast') or {}
    forte = {g['attribute']: g for g in (s.get('totals') or {}).get('forte') or []}
    name = s['name'] + (f' ({label})' if label else '')
    return {'name': name, 'skill_id': s.get('skillId'), 'genre': genre(s), 'kind': s['kind'],
            'family': s.get('family'), 'detail': s.get('detail'), 'mode': mode, 'state': label, 'trigger': s.get('trigger'),
            'refused': s.get('refused'),
            'total_frames': total, 'end_frame': s.get('endFrame'), 'earliest_frame_cancel': s.get('cancelFrame') if s.get('cancelFrame') is not None else total,
            'hits_kept_frame': s.get('hitsKeptFrame'),
            'no_swap': (win.get('no-swap') or {}).get('end') or 0, 'time_stop': s.get('timeStopFrames') or 0,
            'time_stop_start': (win.get('time-stop') or {}).get('start') or 0,
            'motion_stop': ((win.get('motion-stop') or {}).get('end') or 0) - ((win.get('motion-stop') or {}).get('start') or 0),
            'motion_stop_start': (win.get('motion-stop') or {}).get('start') or 0,
            'cooldown': round((s.get('cooldown') or 0) * 60), 'skill_priority': s['priority'],
            'priority_timeline': json.dumps([list(x) for x in tl]),
            'on_cast_concerto': round((oc.get('concerto') or 0) * 100),
            'on_cast_energy': -cost * 100 if cost and (s.get('input') or {}).get('key') == 'liberation' and not oc.get('energy') else round((oc.get('energy') or 0) * 100),
            # Forte by gauge (iris's totals per skill: gained / spent; none per hit)
            **{f'on_cast_forte_{k}': round((((forte.get(g['attribute']) or {}).get('gained') or 0) - ((forte.get(g['attribute']) or {}).get('spent') or 0))
                                             / gauge_scale(g), 2) for k, g in enumerate(gauges, start=1)},
            'gains': s.get('gains') or [], 'exits': s.get('exits') or [], 'follows': s.get('follows') or [],
            'hits': hits, 'heals': [], 'events': [], 'source': 'iris'}


def convert(raw):
    c = raw['character']
    modes = {str(m['id']): m for m in raw.get('modes') or []}
    abilities, gauges, seen = [], [], set()
    cost = resonance_cost(slug(c['name']))
    for mid, fr in raw['frames'].items():
        for g in fr.get('forteGauges') or []:
            if g['attribute'] not in [x['attribute'] for x in gauges]:
                gauges.append(g)
    for mid, fr in raw['frames'].items():
        mode = (modes.get(mid) or {}).get('name') if mid else None
        for s in fr['skills']:
            # (a skill every mode has is kept once; a mode's own has its mode)
            key = json.dumps([s['skillId'], s.get('totalFrame'), s.get('cancelFrame'), [h['frame'] for h in s['hits']]])
            if key in seen:
                continue
            seen.add(key)
            abilities.append(ability(s, gauges, mode, cost=cost))
            for b in s.get('branches') or []:
                if b.get('refused') is not None:
                    continue
                abilities.append(ability({**s, **b, 'name': s['name'], 'priority': s['priority']}, gauges, mode, b.get('label'), cost))
    return {'id': c['roleId'], 'name': c['name'], 'slug': slug(c['name']), 'source': 'iris (iriscalcs.moe)', 'version': raw.get('version'),
            'modes': [m.get('name') for m in raw.get('modes') or []],
            'fortes': [{'name': g.get('name'), 'max': round(g['maximum'] / gauge_scale(g), 2),
                        'attribute': g['attribute']} for g in gauges],
            'abilities': abilities}


def main(argv):
    if '--offline' not in argv:
        fetch('--refetch' in argv)
    os.makedirs(OUT, exist_ok=True)
    for f in sorted(os.listdir(RAW)):
        if not f.endswith('.json'):
            continue
        d = convert(json.load(open(os.path.join(RAW, f), encoding='utf-8')))
        with open(os.path.join(OUT, f), 'w', encoding='utf-8', newline='\n') as fh:
            json.dump(d, fh, ensure_ascii=False, indent=1)
            fh.write('\n')
    print('converted', len([f for f in os.listdir(RAW) if f.endswith('.json')]))


if __name__ == '__main__':
    main(sys.argv[1:])
