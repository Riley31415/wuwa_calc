# Frames for the calculator

How wuwa_extract's frame export becomes `extract/data/actions/<resonator id>.json` and `extract/data/resonators.json`, and how it is
compared with the kits (`extract/engine/`). The rules behind the frames are the game's, in wuwa_extract's `docs/game/`:
`framecount.md`, `dodges.md`, `echoes.md`. Echo casts, sonatas, weapons and buffs: [gear.md](gear.md).

| what | made by |
| --- | --- |
| `extract/data/actions/`, `extract/data/resonators.json` | `python -I extract/engine/actions.py <slug or id ... \| all>` |
| `extract/data/bullets/` | `python -I extract/engine/bullets.py [slug or id ...]` |
| the comparison with the kits | `python -I extract/engine/check.py <build> [resonator ... \| shared \| echoes]` |
| echo assets beside the kits' echo presses | `python -I extract/engine/echocompare.py` |
| what an agent needs to write a new kit | `python -I extract/engine/fullkit.py <build> <slug>` |

Before `actions.py`: wuwa_extract's frame export and its `export/combat/kit/inputs.py`. The skill tables themselves, for the
cooldowns in seconds, are read as `look.py` reads them, which exports the ones that are missing (`extract/look/game.py`).

## A play

One line a play of the export:

- `cast` is its skill's genre (`ESkillGenreName`; none for a passive), `input` the first one the role's input blueprint
  starts the skill on, a tap before a hold (wuwa_extract's `docs/game/skills.md`). An Intro, an Outro and a Tune Break
  are the swap's and the break's own. A skill nothing of these starts has no input
- A hit's `element`, `type`, `subtype` and `scaling` are its damage row's; the element without a name is written
  `Physical`, as the row has it. It carries the row's MV, Energy, Concerto (`ElementPower`), off-tune (`WeaknessLvl`)
  and Forte (`SpecialEnergy1` to `3`), after the row's `branches` are settled by the tags the play holds, without any
  Resonance Chain. One that deals no damage is left out
- A hit's `damage` is the damage row it is dealt by, after the branches: what the kit's text names a value by
- A skill can play several montages in one press. `then` is the frame a play hands on to the next and `starts` the frame a play begins
  on, both from the press and as the export has them, so that the chain is the play without `starts`, then the one whose `starts`
  is its `then`. A `then` past `endSkill` is not reached where another press follows. `otherwise` marks a montage the ability plays only
  in another case (in the air, charged): no part of the plain chain
- `when` is what a play is played in, for one that a state picks: a list in the words `inputs/` has (`["tag", id]`, `["count", id, "==", n]`,
  `["forte1", ">", 0]`). A key that ends in a state and has no `when` is another mode's, or its text could not be read
- `air` is from which frame to which she is in the air when it was pressed on the ground, `lands` the frame she touches the ground when it
  was pressed in the air to stay on it, each only before `endSkill`: the game's own tag for it, from its movement mode (wuwa_extract's
  `docs/game/framecount.md` "Falls and the air"). So a press that starts on the ground ends in the
  air where an `air` span has the frame the next one comes on, and one that starts in the air ends on the ground from its `lands` on. A
  play with `otherwise` or a tag at the end of its key has no `lands` where the plain route never plays it, as nothing says how high it begins
- `lands` counts from one named height, `jumpHeight`: the top of the body's own standing jump. The real one is anywhere up to it, and a kit's
  own chain is a rotation's choice that no asset fixes. So it is the latest she lands after a plain jump: a press made lower lands sooner, one
  made above it, after a move that climbs, later. Where the frame the next press comes on is close to `lands`, the height decides which
  stand it ends in (Luuk's Aureole of Execution: Glare, Carlotta's Era of New Wave, Lupa's Feral Fang)
- The level of a row is its skill's highest, up to 10 (**C#** `RoleSkillData.GetReferencedSkillLevel`), and 1 where the
  row is in no skill's list
- `onCast` has the gains of the cast's own frame, with the skill's stamina cost. Gains on one frame are summed, and a
  Liberation's Energy is the whole bar. A spend of a gauge's whole maximum or more is written `all`. A healer and their
  team heal by two buffs up to a frame apart, written as one
- `cooldownSeconds` is the skill's cooldown, the game's own number, with `charges`
  (above one), `cooldownDelay`, the time until it starts, and `cooldownGroup`, which the skills that share one cooldown have in
  common. The later stages of a skill of several have `cooldownSeconds` 0: the game gives them none, whatever their row
  says (**C#** `CharacterSkillCdComponent.InitSkillCdBySkillInfo`)
- `nextSkill` is a skill's next stage, and `nextWindow` the frames of this one's it can be pressed on, from and until
  (**C#** `MultiSkillData.StartMultiSkill`). The export's own: the window is part of the action, so it has no seconds
- What a Resonance Chain does to a cooldown or its charges is not in the file: it is in another skill's row or in a
  buff's `recharges` ([gear.md](gear.md) # Resonators)
- The export's `gauge1` to `gauge5` are written `forte1` to `forte5`. A play that needs a tag or a test has it at the
  end of its key: a gauge named as the kits do, a tag by its last part. One whose row is the same as another's of that
  montage, its order and damage rows too, is left out
- The `holds` of a skill and the `blocks` of its play are merged. `swap`, `dodge`, `jump` and `echo` have a cutscene
  camera's last frame too, as the export writes it: `docs/engine/transitions.md` # blocks
- An Outro gets no `clearsBreak`: **C#** `RoleQteComponent.UseExitSkill` casts it by an event as its resonator leaves.
  It is told by its genre (passive) and the stays-on-swap tag from frame 0, which no pressed move has together

**Hits outside a montage** have `endSkill` 0, no cast or input, and are committed on frame 0. `<skill id>`, a skill
without a montage, is always written. `bullet <id>`, an `unplaced` bullet, and `damage <row>`, a damage row dealt on
frame 0, only where a kit of the calculator has that string in its source, for the resonator whose `M<id>` the source
reads. One that a kit names and the export or the damage rows lack stops the publish, naming it.

## What every resonator is

`extract/data/resonators.json` is written for every resonator, whichever are named: element, weapon type, body, maximum Energy,
the maximum of each Forte gauge some play fills or spends (0 for the others, whose maximum stands for nothing), base
stats at the highest level, and talents, every skill tree node's bonus summed, from `configkit.json`.

- The element is the property row's `ElementPropertyType`: a mech's RoleInfo has its pilot's
- The client gets a role's stats from the server and shows no rounding, so they are base × ratio, unrounded. A mech's
  are floored, as **C#** `MechaAttributeData.MulRatio` does

## Dodges, jumps and transforms

- A dodge's NextAtt is the calculator's `chainFrame`, its EndSkill `endSkill`, its priority drops `animPriority`. The
  calculator has the plain and successful dodges by body (`engine/src/engine/resonator.rs`), and a kit writes its own
  only where it differs. `check.py <build> shared` compares them
- The frames before a mid-air press is valid after a jump are the calculator's assumption: no data times a take-off
- A transform's `endSkill` is the export's `animFrames`, its `blocks.morph` the end of the refused input (wuwa_extract's
  `docs/game/echoes.md` # the ends of a morph), and a stage with a next one has its window start as `chainFrame`

## What is left to the kit

- Which skills need the air (`castPosition`): no tag marks them
- What a hit's event adds through an ability (a gauge, a bullet launched by a hit). The export reads it for echoes only
  (`Ability.Echo`). Reading it for resonators means taking it out of the kits in the same step, or it counts twice
- A held attack that shoots until the button's release
- When a buff works ([gear.md](gear.md#resonators))

## Checking against the calculator

`check.py` reads the kits as they are now, through the calculator's own `kits` command, which builds what changed first.
It matches an action to a play by its multipliers and then subtracts hit frames, window and end. Another script reads
the pairs with `paired(build, kits)`. **The kits are a cross-check, not a source**: their hand-written times came from
tools that measured or guessed. A gap is expected where:

| the gap | why |
| --- | --- |
| the same offset on the window, the end and every hit | the kit adds a hold whose length the data does not fix, or holds one longer than the part before it lasts |
| plunges a little later here | the kit leaves the fall out. Earlier: its source was higher up |
| hits earlier with the animation equal | the kit's source stood further from the target |
| projectiles a little later, the animation equal | the kit's source left the flight out |
| up to a frame for each short hitlag | some kits charge a fraction more than the code's whole ticks (wuwa_extract's `docs/game/framecount.md` # per tick evaluation) |
| hits later by the wait of a child bullet | the kit leaves the wait out, or adds up the delays of two children that both count from the parent |
| hits that follow the attacker's hitlag | the kit's do not |
| anything the kit does not see as a hit or a notify | a hitstop bullet without damage, a `RateScale`, a slow span |
| the end alone | the kit's `endSkill` is a total from outside, which is not read off one marker: mostly `next`, `end` where there is no window. A press that names no play has one length for both |

Where the kit writes something by hand and why: `docs/kits.md`.

## Echoes

`check.py <build> echoes` compares every echo press; a summon's hits count from the press on both sides, the gourd's
flight included. `echocompare.py` shows the assets instead (wuwa_extract's `echoes.py anims --json`) beside the presses,
hits as `world(montage)/MV`: `~` marks a moving bullet, whose travel is not added, and `?` a hitlag curve that is not
exported and is taken as flat.

The calculator departs from the export where a stage depends on what the export plays alone:

- **A chain that runs on through several montages** ends with the last one's `幻象.变身.正常结束` (Nightmare: Inferno Rider).
  `check.py` compares the first play only
- **A stage whose ability waits for a hit** ends on that hit, not at its own length (Feilian Beringal)
- **The stage after it** starts under the hitlag of that hit, so everything in it is later than when it is played alone
- **A charge that goes into its smash on contact** (Stonewall Bracer) ends a fixed time after the contact. The export
  has that montage as `otherwise`
- **A transform that ends in the air** is free at its removal, without the stand-up (Dragon of Dirge)

## A new kit

`fullkit.py` writes wuwa_extract's `export/out/<build>/combat/kits/<slug>/fullkit.md` and `.json`: the swap-ins and the
frame data so far. What is not read yet is marked TODO in its output.

## Open

- Gaps nothing explains: False Sovereign, Formrender, Corrosaurus, Tempest Mephis's second press and Hyvatia among the
  echoes (by `echoes.py`'s own timing), and Thundering Mephis's last press, which has more hits in the game than in the
  kit. Xuanling's Havoc in Bloom and Azure Sword Stance, Rebecca's BOOM! Fireworks!, Roccia's Real Fantasy, Phrolova's
  Intro and Luuk's Breach among the resonators
- A few kit numbers fit neither the live client nor the beta: Hsin's Flare Intro, a stage of Cartethyia's Sword to
  Answer Waves' Call
- Some totals are longer than anything in their montage (Electro Rover's Basic 3)
- Jinhsi's Overflowing Radiance would settle in the game whether a short hitlag costs whole ticks or a fraction more
- Lady of the Sea's tornadoes fly off sideways, so an average enemy is hit by only some of each one's ticks; the kit
  counts all, which takes a very wide target
- A notify state that starts a hair before frame 0 is dropped by the exporter: Mortefi's `AM_Execute01` holds a swap to
  96, its tag from -0.0003 s on, and the data says 77. The kit's own 96 is right
- The number of shots in Twin Nova: Collapsar Blade's mode is one off at most: the last starts right as `VisionDisable`
  falls

## Bullets

`python -I extract/engine/bullets.py` writes `extract/data/bullets/<resonator id>.json`: the times of the bullets that are no
hit of a play, by the game's row, in its seconds. A field, a summon or a sword left on the ground lasts as long as its bullet lives.

- **Which**: every bullet of the resonator's own tables, their summons' included, that deals no damage, and every one
  such a bullet fires by itself, damage or not: the wait of a hit is its parent's `after` and its own `delay`. Another
  bullet that deals damage has its hits in `actions/`. Those of other game modes are left out, and those with no time
- `seconds` is its life. None is one that ends by something else alone. What ends one sooner is not in the file: a skill that ends
  or destroys it (**C#** `BulletController.DestroySpecifiedBullet`) or a buff that does (effect 59, `DestroyBullet`)
- `delay` is the time until it can hit, `interval` the time between its hits on one target, and `hits` the most of them. An `interval`
  with no `hits` goes on for its life, the first hit at once: 3 s in a life of 25 s is 9
- `fires` has what it launches: `after` its own launch (none is at once), `times` in all, `every` so long, or `atEnd`,
  as its life runs out. `times` counts those its life leaves room for: one due as it ends never comes (**C#**
  `BulletActionChild.UpdateSummonChildBullet`). The delays of two children both count from the parent. A child the
  rows put past the life (999 s) is launched only by a skill that destroys the bullet, and is left out
- A life is over on the first tick at or past it (**C#** `BulletActionUpdateLiveTime.AfterTick`), as a buff's time is, so the
  same rounding holds (`docs/engine/data.md` # seconds). It runs on the bullet's own clock: hitlag on the bullet slows it
- A buff can lengthen a life or stretch an interval (effects 73 and 74, **C#** `BulletModel.InitAddition`). None does so to a
  resonator's bullet
- An entity launches from its own table (**C#** `BaseSkillComponent.FindBulletDataMain`), so a number can be two bullets: where a
  summon has another by the same one (three of Ciaccona's), the resonator's is written
- The engine reads the times (`docs/engine/data.md` # bullets), but not `hits` and `times`
