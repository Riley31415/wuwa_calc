# echoes
Echo casts — summons, transforms, pseudo-transforms, multi-stage chains — their frames and priorities, and where
echo and sonata data comes from: read before adding or changing an echo. the game-data findings behind the frames
are wuwa_extract's docs/echoes.md.

# casts
- echo casts: a summon (`Timing.Summon`, set by its definition) is cast where the press before it is cut into the press past it (that cut is
  watched into that press), playing its own animation out (12 frames: the gourd's caster slow; into a press with a time stop from its first frame, whose lock ends the
  slow, it is cut as an instant press is, `INPUT_PRECISION` in), the press past it cast as it ends, never
  checked again for the summon's frames; it takes no timing (written
  bare, a timing throws) and wants no dash after it; a transform ("Transform into ...") at 5, held to its `animFrames` (# transforms); a
  pseudo-transform (wuwalab's `semi_transform`: Bell-Borne Geochelone, Mech Abomination, Chisa's
  Threnodian - Leviathan, Thousand-Puppet Pavilion) at 5, held to its EndSkill at 33 (Pavilion 12: its GA drops it
  to priority 0); the class follows wuwalab's
  `type`. an echo's cast is a `SummonEcho` (12 frames), `TransformEcho` (60) or
  `PseudoTransformEcho` (33) from `src/echoes/echo.ts`, which fills in its cast, frames and
  priorities; its def only overrides what differs. the cast takes the echo's own name (`FALLACY`), its Mainslot the same with `_MAINSLOT` (`FALLACY_MAINSLOT`). it names its `mainslot:` (the Mainslot names no
  action) and is a resolver: it plays only while that mainslot is worn, skipped with its timing and its own move
  (`.dash()`) otherwise. there is no ECHO marker — a rotation writes one cast per mainslot the character may wear,
  side by side, each timed its own way (`HERON, FALLACY, Outro`: the one worn goes instant into the Outro). echo frames are wuwalab's (`/api/app/echoes/<slug>`); a transform's
  hits commit at wuwalab's own `commit_frame`, which already lands ahead of the hit (the transform staying on
  field to finish its attack), so its def lists that `commitFrame` (left out where it is the hit's).
  wuwalab's `airCastable: false` = `castPosition: Position.Grounded`. a multi-stage echo (wuwalab's
  "X 1", "X 2", ...) is an action a stage, all on one mainslot, each chaining off the last (`after(X_1.press)`),
  the cooldown on the first, each but the last with its window's priority drop (# transforms); a rotation writes as many stages as it presses.

# transforms
- a transform echo casts and holds at 5 (the role's skill 200001, IL 5) to `animFrames`: the morph tag's removal (the vision's `幻象.变身.正常结束` or its montage's end, hitlag played) plus the grounded StandUp's 10 frames, or where its montage frees its summoner early (the child morph tag). its `blocks.morph` are the morph itself (the input check refuses every press while the tag is up): inside them only a press on the swap input (a SWAP, an Outro), a Dodge input (the move component's own check), the echo input (the vision's own input layer) or no input (`Input.Background`) comes out, priority permitting, so a dodge (6) cuts it and a swap is free — every other input waits them out, an Intro and a swap-in included (`freeForNext()`). unmeasured, the transform frames are the whole animation. it holds its owner through them: a swap-in or Intro into them before then throws (`Slot.arrive`; the game's swap-out listener is dead code); their own next press ends it. the frames come from wuwa_extract (`echoes.py anims`, its docs/echoes.md)
- a multi-stage transform's next stage: the vision takes it from its skill's CooldownConfig window while the morph still holds every other input, so a stage with a next one drops to 4 from that window to its morph's end (`animPriority: { 0: 5, W: 4, B: 5 }`), and the next stage, an echo press at 5, cuts it there

# data
echoes are the same shape at `.../en/echo/<id>.json`, and every id resolves — 6000042-60002xx (the
unreleased ones included, still named "Stay tuned") beside the old 3900700xx/3900770xx. `rate_lv[4]`
is the level-5 MV there, and `skill.damage` carries no hit counts: substitute `skill.param[4]` into
`skill.desc`'s `{n}` and read them off the text, then the action is per-hit × that count. encore's
`/api/en/echo` list is the only name→id index, and it omits the unreleased ones — probe ids instead.

sonata sets are on no CDN endpoint at all (`/sonata/`, `/suit/`, `/set/`, `/echoset/` all 404). read a
set's 2pc/5pc text off the fandom wiki, which needs a browser UA:
`https://wutheringwaves.fandom.com/api.php?action=parse&page=<Set%20Name>&prop=wikitext&format=json`.
which echoes carry a set is `FetterGroups` on each entry of encore's `/api/en/echo` list — the only
set→echo index there is. its `Rarity` (= nanoka's `intensity_code`) is the echo *class*, not the
cost: 0 Common = 1 cost, 1 Elite = 3, 2 Overlord = 4, 3 Calamity = 4. so a set can have exactly one
4-cost and still have good 3-cost mainslots — Eternal Radiance's only Overlord is Nightmare:
Mourning Aix, but Zani wears Capitaneus, an Elite. slot costs are ceilings, not requirements, so a
3-cost in the main slot is legal and just leaves a point unspent.
