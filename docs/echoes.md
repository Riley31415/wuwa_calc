# echoes
Echo casts (summons, transforms, pseudo-transforms, multi-stage chains), their frames and priorities, and where
echo and sonata data comes from. The game-data findings behind the frames are the code reference's `docs/game/echoes.md`;
known gaps are `docs/kits.md` # echoes and sonatas; how the files of `extract/data/gear/` are read is `docs/engine/data.md` #
gear.

# casts
- an echo's casts come from `extract/data/gear/echoes.json`, each of a `kind` that gives it its shape in
  `engine/src/echoes/echo.rs`: `summon` (`SUMMON`, 12 frames), `insta` (`INSTA_SUMMON`, 0: it throws no gourd: Hecate,
  Adam Smasher, Vow for Tomorrow's), `transform` (`transform()`) and `pseudo` (`PSEUDO_TRANSFORM`, 33). a cast's class
  is its `PhantomSkill.SkillGroupId` (the code reference's `docs/game/echoes.md` # The role's echo skills)
- a summon (`Pace::Summon`) is cast where the press before it is cut into the press past it (that cut is watched into
  that press), playing its own animation out: 12 frames, the gourd's caster slow. into a swap, an Outro or a press with
  a time stop from its first frame, whose lock ends the slow, it is cut as an instant press is, `INPUT_PRECISION` in.
  one without a gourd takes 0 before any press, pressed during the press before it, whose own cut into the press past it
  stands (Liberation, Hecate, Outro: the Outro is still `INPUT_PRECISION` after the Liberation opens to it). the press
  past it is cast as it ends, never checked again for the summon's frames. it needs no timing, and no dodge after it
- a transform ("Transform into ...") casts at 5, held to its end (# transforms)
- a pseudo-transform (wuwalab's `semi_transform`: Bell-Borne Geochelone, Mech Abomination, Chisa's Threnodian -
  Leviathan, Thousand-Puppet Pavilion) casts at 5, held to its EndSkill at 33 (Pavilion 12: its GA drops it to priority
  0)
- the cast takes the echo's own name (`FALLACY`), its mainslot the same with `_MAINSLOT` (`FALLACY_MAINSLOT`). it plays
  only while that mainslot is worn, and is left out with its timing and its own move (`.commit(0).then(DODGE)`)
  otherwise: a rotation writes one cast per mainslot the character may wear, side by side, each timed its own way
  (`HERON, FALLACY, OUTRO`: the one worn goes straight into the Outro)
- a summon's hits count from its press, the gourd's 19 or 44 frames of flight included (the code reference's
  `docs/game/framecount.md` # Summons). a transform's hits commit ahead of landing (the transform staying on field to
  finish its attack: # transforms)
- one that can't be cast in the air has no `air` in its entry, and takes `cast_position: Grounded`
- a multi-stage echo is an action a stage, all on one mainslot, each chaining off the last, the cooldown on the first,
  each but the last with its window's priority drop (# transforms); a rotation writes as many stages as it presses

# transforms
- a transform echo casts and holds at 5 (the role's skill 200001, IL 5) to its `end`: the morph tag's removal (the
  vision's `幻象.变身.正常结束` or its montage's end, hitlag played) plus the grounded StandUp's 10 frames (`STAND_UP`), or
  where its montage frees its summoner early (the child morph tag). its `morph` is the morph itself (what it refuses:
  `docs/engine/transitions.md` # blocks), so a dodge (6) cuts it and a swap is free. it holds its owner to `arrival`,
  the morph tag's removal: a swap-in or Intro into them before then stops the fight (the game refuses both, and swapping
  out does not end the morph); their own next press, or an Outro with an animation, ends it there. `arrival` is `morph`
  where the entry names no other, and `field_frames` is `arrival` plus the StandUp, so only an echo with the child tag
  names it (Nebulous Cannon, Nightmare: Hecate, False Sovereign, Ironhoof)
- cut short, by a dodge, a press or an Outro with an animation alike, the echo plays its attack on for 19 frames while
  it vanishes (the client's 0.3s `DA_Fx_Vision_Vanish_*`), which is why its hits commit 19 ahead. what its owner does
  next doesn't change that: a dodge into the Outro lands the same hits as the Outro alone, 10 frames later, so that
  dodge is never worth writing. an Outro without an animation, or a swap, cuts nothing: every hit lands
- Collapsar Blade is a shooting mode, not an attack: its montage lets its owner act and be swapped back into from frame
  0, so it holds nothing (priority 0, `arrival` 0) and any press on field ends it. swapped out of, it plays on, and a
  swap back takes a press over it (`docs/engine/transitions.md` # dodges and swaps). the frames come from the data export
  (`echoes.py anims`, its `docs/game/echoes.md`)
- a multi-stage transform's next stage: the vision takes it from its skill's CooldownConfig window while the morph still
  holds every other input, so a stage with a next one drops to 4 from that `window` to its morph's end (`[(0, 5),
  (window, 4), (morph, 5)]`), and the next stage, an echo press at 5, cuts it there
- a stage the game starts by itself has no window: its hit calls the next skill. Feilian Beringal 1 ends on its hit
  (`GA_Comboo_Feilian_Vision`; its owner off field, that hit ends the morph instead), and the hit's ~12 frames of hitlag
  slow the start of 2, so 2's frames are the export's plus 12. Stonewall Bracer's charge goes into its smash on contact
  (`GA_CombooUp_QunJing_Vision`, skill 200001020), so its morph ends 48 frames after contact. its contact bullet
  (20000102) already reaches a target at 250 cm on frame 0, and that hit's 5 or so frames of hitlag slow the smash: 34,
  not 29, and a morph of 54
- the entries' frames come from the frame export's `echoes.json` (the data export's `calc_export/engine/check.py live echoes` compares them),
  but for those two and Dragon of Dirge, which ends in the air with no StandUp

# rows
what each buff of a piece names (`docs/engine/data.md` # gear), and how its row is found:
- `calc_export/look.py - gear <name or id>` prints every buff and passive a piece leads to, in the order they are
  reached: what gives it, what it pays, its time. the row an effect names is the one that pays what the effect pays, or
  that its trigger gives. two rows with one time are told apart so, never by the time
- a gap between two answers is the time of the row or passive that answers: `B21010074.cooldown(110005701)`,
  `P30.cooldown(31000030003)`
- rows that one trigger gives together are one effect here, which names them all and reads the first
- a state that ends a bullet at its end (`DestroyBullet`) has the time of what stands in that bullet: Frostburn's and
  Blooming Jadehaven's auras. what such a bullet gives is on the target (110048131, 110058107): it amplifies the status
  whoever dealt it, and works while its giver is on field (`GIVER_ON_FIELD`)
- an echo's cooldown is its cast's, in the entry. one whose casts are written anew takes it from there
  (`casts[0].cooldown`)

# data
the numbers are the game's rows, written to `extract/data/gear/` by the data export, and every buff is written in Rust
(`docs/engine/data.md` # gear). what follows is for looking something up by hand.

a sonata's text and buffs, an echo's text and a weapon's rows are all in the client (`phantomfetter`,
`phantomfettergroup`, `PhantomSkill`, `db_buff.db`), read with the data export: they are the source of truth, and the
sources below only support them. a bonus "after releasing" a move comes once a cast, one on dealing damage once a hit,
held to the row's `ExtraEffectCD`. a buff an Outro hands to the incoming resonator runs its full time, swapped out or
not, unless its row is removed off field (`行为状态.逻辑状态.前台`).

echoes are the same shape at `.../en/echo/<id>.json`, and every id resolves — 6000042-60002xx (the
unreleased ones included, still named "Stay tuned") beside the old 3900700xx/3900770xx. `rate_lv[4]`
is the level-5 MV there, and `skill.damage` carries no hit counts: substitute `skill.param[4]` into
`skill.desc`'s `{n}` and read them off the text, then the action is per-hit × that count. encore's
`/api/en/echo` list is the only name→id index, and it omits the unreleased ones — probe ids instead.

sonata sets are on no CDN endpoint at all (`/sonata/`, `/suit/`, `/set/`, `/echoset/` all 404). read a
set's 2pc/5pc text off the fandom wiki, which needs a browser UA:
`https://wutheringwaves.fandom.com/api.php?action=parse&page=<Set%20Name>&prop=wikitext&format=json`.
which echoes carry a set is `FetterGroups` on each entry of encore's `/api/en/echo` list. its `Rarity` (= nanoka's
`intensity_code`) is the echo *class*, not the
cost: 0 Common = 1 cost, 1 Elite = 3, 2 Overlord = 4, 3 Calamity = 4. so a set can have exactly one
4-cost and still have good 3-cost mainslots — Eternal Radiance's only Overlord is Nightmare:
Mourning Aix, but Zani wears Capitaneus, an Elite. slot costs are ceilings, not requirements, so a
3-cost in the main slot is legal and just leaves a point unspent.
