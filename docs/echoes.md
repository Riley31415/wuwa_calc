# echoes
Echo casts (summons, transforms, pseudo-transforms, multi-stage chains), their frames and priorities, and where
echo and sonata data comes from. The game-data findings behind the frames are wuwa_extract's `docs/echoes.md`; known
gaps are `docs/kits.md` # echoes and sonatas.

# casts
- echo casts: a summon (`Timing.Summon`, set by its definition) is cast where the press before it is cut into the press past it (that cut is
  watched into that press), playing its own animation out (12 frames: the gourd's caster slow; into a press with a time stop from its first frame, whose lock ends the
  slow, it is cut as an instant press is, `INPUT_PRECISION` in), the press past it cast as it ends, never
  checked again for the summon's frames; it takes no timing (written
  bare, a timing throws) and wants no dodge after it; a transform ("Transform into ...") at 5, held to its `endSkill` (# transforms); a
  pseudo-transform (wuwalab's `semi_transform`: Bell-Borne Geochelone, Mech Abomination, Chisa's
  Threnodian - Leviathan, Thousand-Puppet Pavilion) at 5, held to its EndSkill at 33 (Pavilion 12: its GA drops it
  to priority 0); a cast's class is its `PhantomSkill.SkillGroupId` (wuwa_extract `docs/echoes.md` # The role's echo skills). an echo's cast is a `SummonEcho` (12 frames), `InstaSummonEcho` (0: it throws no gourd: Hecate, Adam Smasher, Vow for Tomorrow's), `TransformEcho` (60) or
  `PseudoTransformEcho` (33) from `src/echoes/echo.ts`, which fills in its cast, frames and
  priorities; its def only overrides what differs. the cast takes the echo's own name (`FALLACY`), its Mainslot the same with `_MAINSLOT` (`FALLACY_MAINSLOT`). it names its `mainslot:` (the Mainslot names no
  action) and is a resolver: it plays only while that mainslot is worn, skipped with its timing and its own move
  (`.commit(0, DODGE)`) otherwise. there is no ECHO marker — a rotation writes one cast per mainslot the character may wear,
  side by side, each timed its own way (`HERON, FALLACY, Outro`: the one worn goes instant into the Outro). a summon's hits count from its press, the gourd's 19 or 44 frames of flight
  included (wuwa_extract `docs/framecount.md` # Summons); a transform's frames are wuwalab's (`/api/app/echoes/<slug>`), and its
  hits commit at wuwalab's own `commit_frame`, which already lands ahead of the hit (the transform staying on
  field to finish its attack), so its def lists that `commitFrame` (left out where it is the hit's).
  wuwalab's `airCastable: false` = `castPosition: Position.Grounded`. a multi-stage echo (wuwalab's
  "X 1", "X 2", ...) is an action a stage, all on one mainslot, each chaining off the last (`after(X_1.press)`),
  the cooldown on the first, each but the last with its window's priority drop (# transforms); a rotation writes as many stages as it presses.

# transforms
- a transform echo casts and holds at 5 (the role's skill 200001, IL 5) to `endSkill`: the morph tag's removal (the vision's `幻象.变身.正常结束` or its montage's end, hitlag played) plus the grounded StandUp's 10 frames, or where its montage frees its summoner early (the child morph tag). its `blocks.morph` are the morph itself (what they refuse: `docs/transitions.md` # blocks), so a dodge (6) cuts it and a swap is free. unmeasured, the transform frames are the whole animation. it holds its owner to `blocks.arrival`, the morph tag's removal: a swap-in or Intro into them before then throws (`TeamMember.arrive`: the game refuses both, and swapping out does not end the morph); their own next press, or an Outro with an animation, ends it there. `TransformEcho` fills `arrival` in from `morph`, or as `endSkill` less the StandUp, and `fieldFrames` as `arrival` plus the StandUp, so only an echo with the child tag declares it (Nebulous Cannon, Nightmare: Hecate, False Sovereign).
- cut short, by a dodge, a press or an Outro with an animation alike, the echo plays its attack on for 19 frames while it vanishes (the client's 0.3s `DA_Fx_Vision_Vanish_*`), which is why its hits commit 19 ahead. what its owner does next doesn't change that: a dodge into the Outro lands the same hits as the Outro alone, 10 frames later, so the engine calls that dodge needless. an Outro without an animation, or a swap, cuts nothing: every hit lands
- Collapsar Blade is a shooting mode, not an attack: its montage lets its owner act and be swapped back into from frame 0, so it holds nothing (priority 0, `arrival` 0) and any press on field ends it. swapped out of, it plays on, and a swap back takes `CONTINUE` or a press over it (`docs/transitions.md` # dodges and swaps). the frames come from wuwa_extract (`echoes.py anims`, its docs/echoes.md)
- a multi-stage transform's next stage: the vision takes it from its skill's CooldownConfig window while the morph still holds every other input, so a stage with a next one drops to 4 from that window to its morph's end (`animPriority: { 0: 5, W: 4, B: 5 }`), and the next stage, an echo press at 5, cuts it there
- a stage the game starts by itself has no window: its hit calls the next skill. Feilian Beringal 1 ends on its hit (`GA_Comboo_Feilian_Vision`; its owner off field, that hit ends the morph instead), and the hit's ~12 frames of hitlag slow the start of 2, so 2's frames are the export's plus 12. Stonewall Bracer's charge goes into its smash on contact (`GA_CombooUp_QunJing_Vision`, skill 200001020), so its morph ends 48 frames after contact. its contact bullet (20000102) already reaches a target at 250 cm on frame 0, and that hit's 5 or so frames of hitlag slow the smash: 34, not 29, and a morph of 54
- `blocks` and `endSkill` come from the frame export's `echoes.json` (wuwa_extract, `check.py live echoes` compares them), but for those two and Dragon of Dirge, which ends in the air with no StandUp

# data
in the Rust port, echoes and sonatas are read from the game's rows: `docs/rust.md` # gear. what follows is for
`src/` and for looking something up by hand.

a sonata's text and buffs, an echo's text and a weapon's rows are all in the client (`phantomfetter`, `phantomfettergroup`,
`PhantomSkill`, `db_buff.db`), read with wuwa_extract: they are the source of truth, and the sources below only support them. a bonus "after releasing"
a move comes once a cast, one on dealing damage once a hit, held to the row's `ExtraEffectCD`. a buff an Outro hands to the
incoming resonator runs its full time, swapped out or not, unless its row is removed off field (`行为状态.逻辑状态.前台`).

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
