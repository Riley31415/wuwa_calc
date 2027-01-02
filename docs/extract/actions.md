# Frames: actions/, bullets/, resonators.json and levels.json

What `data/actions/<resonator id>.json`, `data/bullets/<resonator id>.json` and `data/resonators.json` hold. The
data export writes them: how, and how it holds them against the kits, is its `docs/calc/actions.md`. The rules behind the frames are the
game's, in the code reference's `docs/game/`: `framecount.md`, `dodges.md`, `echoes.md`. Echo casts, sonatas, weapons and buffs:
[gear.md](gear.md).

## A play

One line a play of the export:

- `cast` is its skill's genre (`ESkillGenreName`; `None` for one of no genre, 无类别, which nothing that asks a genre hears; no `cast`
  for a passive), `input` the first one the role's input blueprint
  starts the skill on, a tap before a hold (the code reference's `docs/game/skills.md`). An Intro, an Outro and a Tune Break
  are the swap's and the break's own. A skill nothing of these starts has no input
- A hit's `element`, `type`, `subtype` and `scaling` are its damage row's; the element without a name is written
  `Physical`, as the row has it. It carries the row's MV, Energy, Concerto (`ElementPower`), off-tune (`WeaknessLvl`)
  and Forte (`SpecialEnergy1` to `3`), after the row's `branches` are settled by the tags the play holds, without any
  Resonance Chain. A branch that asks a gauge is taken with room left in it, and the hit's `or` is what it deals otherwise. One that deals no damage is left out
- A hit's `damage` is the damage row it is dealt by, after the branches: what the kit's text names a value by
- A skill can play several montages in one press. `then` is the frame a play hands on to the next and `starts` the frame a play begins
  on, both from the press and as the export has them, so that the chain is the play without `starts`, then the one whose `starts`
  is its `then`. A `then` past `endSkill` is not reached where another press follows. `otherwise` marks a montage played only
  in another case (in the air, charged): no part of the plain chain. What such a one goes on to has `after <montage>` in its key: the same montage with the frames and heights it has behind that one
- A skill whose `SkillMode` is Simple starts no ability, whatever its row names (**C#** `BaseSkillComponent.BeginSkillInner`): it plays its
  first montage, or the one its row's begin actions pick, and goes on to another where a notify of the montage says so
  (`SkillBehaviorAction.PlaySkillMontage`). `then`, `starts`, `when` and `otherwise` are of those jumps: a montage only a tag leads to has the
  tag as its `when`, and one that needs a height the plain way never has is `otherwise`
- `picks` is what leads to such a one: each way its skill's ability plays it, as `on`, `after` and `when` of `hands` below, and `at` the frame from the press that comes
  on, `midair` instead where it was pressed in the air and that differs. A way without `on` comes as the skill begins. `on` names the montage of an event that is not its own (`["end", "AM_.."]`), and
  `when` has `["at", event, ..]` for what held as an earlier event came, `["not", "at", event, ..]` for what did not, and `["down", "Basic", ">=", 0.1]` for how long a button is down.
  `["unread", why]` is a condition that is not read, or why no way is known. `["never", why]`, without `at`: its skill's ability was read whole and never plays it, or the skill plays its
  first montage alone.
  One without `starts` has its frames from its own start, which is then `at`. One that always hands on has `then`, and a play of the chain that it hands on to has
  `picks` for that way alone
- `when` is what a play is played in, for one that a state picks: a list in the words `inputs/` has (`["tag", id]`, `["count", id, "==", n]`,
  `["forte1", ">", 0]`). A key that ends in a state and has no `when` is another mode's, or its text could not be read
- A play only two states together reach has both in its key and its `when`. An ability that picks its shots by a buff's stacks has a play for
  each count that shoots otherwise: `["stacks", id, "==", n]`, or `>=` and `<=` where several counts in a row shoot alike. The key without one is at none
- `air` is from which frame to which she is in the air when it was pressed on the ground, `lands` the frame she touches the ground when it
  was pressed in the air to stay on it, each only before `endSkill` (but `lands` where the play has a `bound`): the game's own tag for it, from its movement mode (the code reference's
  `docs/game/framecount.md` "Falls and the air"). So a press that starts on the ground ends in the
  air where an `air` span has the frame the next one comes on, and one that starts in the air ends on the ground from its `lands` on. A
  play with `otherwise` or a tag at the end of its key has no `lands` where the plain route never plays it, as nothing says how high it begins.
  One whose `picks` all have her at one height as it begins has `air`, `rise` and `fall` from there, its `fall` over the ground (`bound` 0). Without any, she stands, or the height is not known
- `lands` counts from one named height, `jumpHeight`: the top of the body's own standing jump. The real one is a rotation's choice, so a
  press made lower lands sooner, one made above it later: `fall` says when
- `rise` is how high the play has her over the ground, pressed there, and `fall` how far over where it was pressed in the air, in cm.
  Each entry is the height on a frame, `[frame, cm]` in a straight line to the next, and `[frame, cm, speed]` by gravity alone from there, with that
  many cm a second upwards. `[frame, cm, null]` goes straight on in flight, which does not end on the ground: it holds her up. After the last it
  goes on alike. Both go on past `endSkill`: it lets any press in, and the montage plays on with what its root motion does to her
  height, which slows the way down. `rise` ends as she is down. A `fall` that starts at speed 0 is a plain one, to which the speed she comes with is added
- `bound` is the frame from which where she was pressed no longer counts (the play puts her at a height over the ground or the target):
  `fall` is over the ground from there, and `lands` holds. One the data has no single path for is `bound` from 0
- `touches` is the frame a play begins on that waits for her to touch the ground, as `lands` counts: from another height it begins then
- `groundsArriver` is on the plays of a skill with the tag 切人强制地面寻点: who swaps in beside it comes in on the ground, not at its height (**C#**
  `RoleTeamComponent.RefreshPosition`)
- The level of a row is its skill's highest, up to 10 (**C#** `RoleSkillData.GetReferencedSkillLevel`), and 1 where the
  row is in no skill's list
- `onCast` has the gains of the cast's own frame, with the skill's stamina cost. Gains on one frame are summed, and a
  Liberation's Energy is the whole bar. A spend of a gauge's whole maximum or more is written `all`,
  and `["all", n]` where a row behind it on that frame gives `n` into the emptied bar. A healer and their
  team heal by two buffs up to a frame apart, written as one. A row that only the ability's code gives is in `gives` alone.
  What a passive that hears nothing but this skill or its genre gains her at the cast is in it too, as if the skill gave it; one with a cooldown,
  a need or any other question is not, nor one whose trigger only stands for a time: whether it stands is the fight's to know (Jingran's 1212900708)
- `gainsIf` has each of those gains that is not sure: its `gain`, `at`, `amount` and `row`; `when`, what the row, or the play as it gives it, asks that the play does not tell of;
  `supposed`, the trigger row behind it that nothing in the client names and only the rule of births gives her (`server` of [gear.md](gear.md));
  and `counted` where `onCast` or `effects` has it all the same. One without `counted` is in neither: so a
  refill by a `supposed` trigger as the same cast surely spends that bar, or the cast would read as free (Yangyang's Liberation). What only another mode's tag lets through is in none
- a hit's `launchFrame` is the one its first bullet is launched on, where that is not its `commitFrame`: a bar that picks between two launches is asked there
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
- `blocks.casts` is what the tags that forbid a genre of skills refuse (战斗状态.技能限制.禁止E技能 and its siblings, **C#**
  `BaseSkillComponent.IsSkillGenreForbidden`): the last frame of each, by the `cast` a play of that genre has. A montage's tag
  stays past `endSkill`, to its own end or the start of the montage it hands on to. One that a buff puts on is not in it, as it outlives
  the play: `calcdata actions --gaps` lists those
- An Outro gets no `clearsBreak`: **C#** `RoleQteComponent.UseExitSkill` casts it by an event as its resonator leaves.
  It is told by its genre (passive) and the stays-on-swap tag from frame 0, which no pressed move has together
- `actor` names whose montage it is where not the resonator's own: a summon's, or that of a thing of hers with a skill table (Hecate)
- Each stance of a mid-air way is there whole, by a key ending in the stance: what is pressed on the ground and in the air has a play each
- A skill that starts by its ability (`SkillMode` GameplayAbility), and whose ability plays no montage of its own, ends as the ability does, so its `endSkill` can be before the montage's end (**C#**
  `BaseSkillComponent.OnEndAbility`). Of echoes this is not read

**What a play gives.** All of these are the skill's rows, notifies, ability and hits, by the buffs' ids (`buffs/`, [gear.md](gear.md) # what a
row does). An id written twice is two stacks, one that is in no file does nothing that counts:

| key | |
| --- | --- |
| `gives.start`, `gives.while`, `gives.end` | as the skill starts, held to its end, as it ends. `startRemoves` and `endRemoves` take away. Once a cast: the first are on the play without `starts`, or on the skill's first where all have it, the last on the one without `then` |
| `gives.at`, `gives.held`, `gives.removes` | `[frame, id]`, `[from, to, id]` and `[frame, id]`, with a last entry `when` where it asks for something, also what an ability asks before it gives, the stacks it counts too, and what it gives some frames after the skill's begin. Of several counts each is taken alone, with the others at none; `["unread", "count", id]` is one it gives by in turns, as the two landings of an air shot |
| `gives.incoming`, `gives.target`, `gives.summon`, `gives.summoner` | `[frame, id]` as `at` has it, of what an ability gives another: the role coming on, its target, an entity it keeps, and of a summon's ability its summoner. `incomingRemoves` and so on take away. Which entity a `summon` is is not told: the buff's own row says what it is for. What an Outro gives the role coming on is under `outro` of `nodes/` |
| a hit's `gives`, a bullet's | `target`, `self` and `onField`, for each hit; `once` for one moment however many are hit; `inside`, whoever stands in it. `hits` is whom it is for where that is not the enemy; `when`, what it asks of whom it hits, a tag they have or have not (Yinlin's 1302013001 to 1302013003, a Punishment Mark each) |
| `gives.called` | `[on, id, when]`: what the ability gives as a class of the game calls a function of it, `on` as `["called", "<class>.<method>"]` |
| `gives.on` | `[on, id, when]`: what the ability gives once the events of `on` have come, which no frame says, where the row is in no other of the play's `gives`. `["unread", "too many ways"]` stands for too many sets of conditions to write, as of Sigrika's beans |
| `programs` | what her hacking device can be made to do once the play has opened it (Lucy): each `program` with the `ram` of the device, its `cost` and `uses`, what it gives `self` and the `target`, `at` and `when` the device opens. Which are run is the player's choice |
| `sent` | `[frame, event]`: the events that the montage's notifies send, and those its bullets send her as they appear, hit or end. A branch or an ability that waits for one goes on from there |
| `launches` | `[frame, bullet]`: the bullets that deal no damage, whose times are in `bullets/`, with a last entry `when` where only a state lets it out: a bullet that needs several tags to be born needs all of them (**C#** `BulletModel.InitBullet`, `BornRequireTagIds`) |
| `touched` | what a hit without damage gives by its bullet: its `hitFrame`, the `bullet`, `gives` as a hit has it, and `when` where only a state of the play has it |
| `ends` | what else the play ends of the buffs somebody may have as it comes, below |
| a hit's `bullet` | the bullet that lands it, only where a condition of `buffs/` or `passives/` goes by it: another bullet deals the same `damage` row and is not asked for |
| a hit's `heals` | the row is a cure |
| a hit's `or` | what it deals where a gauge is otherwise than its own row asks: `when`, as in [inputs.md](inputs.md), and that row's `mv` and `damage` (Qingxiao's Ephemeral Transcendence at a full Forte) |
| a hit's `mvPer` | what its rate grows by for each point of an attribute of the attacker's: `[attribute, share]`, the share in `mv`'s unit at the same level, the attribute `forteN` or by the game's own name (Phrolova's Aftersound, Zani's Blaze). `["unread", ..]`: a formula not read |

**What a play ends** beside what it takes itself (`startRemoves`, `removes`, `endRemoves` above) is `ends`, a list. A play that has a row in it does not say that the row is there: what nobody
has is not ended.

| key | |
| --- | --- |
| `row` | the buff that goes, all its stacks, or `stacks` of them |
| `asleep` | it stays and stops working until its `works` holds again (a buff's `works`) |
| `at` | a frame, `"end"`, `["hit", frame]` as that hit lands, `["program", n]` as that one of `programs` is run, or a list of what the ability waits for, each as in `on` of `hands` |
| `by` | the way there, in order: a buff's id, `["passive", id]`, `["bullet", id]`, `["tag", id]` one of the play's own tags, `"ability"` its code, `"answers"` the row's own `spends`. The last is what ends it |
| `when` | what the way asks, in the words of a passive's `when`, and what is not known from the play: also the giver's tags that a row on the way needs. Without it, always |
| `to` | `target`: the row is on the enemy |
| `server` | a passive on the way is run by the server alone, and what gives it, as in `passives/`; or a buff on the way is one that nothing shows given, `open` ([gear.md](gear.md)) |

Of a row that goes whole, the first time is the one written: a way that asks nothing stands for all others to it. One that loses `stacks`, and what waits for none to be left, is there for each
moment and each way, as every one takes as many again. What ends a row by its time, or by a resonator's coming and going, is the row's own (`seconds`, `onField`, `ends` in
`buffs/`). `python tools/generated.py gives count` says how many of the kits' takes it has, and `gives list` at which moment.

**What casts a skill without a press** is `castBy` on its plays: a list, one entry for each trigger, with `on` (`intro`, `outro`, `tune break`,
`perfect dodge`, `tag`, `untag`, `event`, `inflicts`, `passive` with its id, `button` with its input), `about` and `when` as a passive has them. So of a resonator's Intros the
one whose `when` holds is the one the game casts: `incoming` is she, `["value", "QteType", ..]` is 1 where the two are of one system and the swap spends no Concerto (`RoleQteComponent.GetRoleQteType`), else 0.
`through` is the skill that has the trigger, or the button, and does nothing but go on to this one, `waits` what it waits for first (each as in `on` of `hands`)
and `after` for how many seconds. It is from the skill's `SkillTriggers` and, for the older
kits, `AbilityTriggers` in the defaults of its ability. `casts` is `[frame, skill]`: what a play starts itself, whatever is asked. One that plays nothing is cast for its genre alone, and has that as a third:
the press is then of both (`subcast`).

**The hits without a press** are all there, whether a kit has use for them or not. The same hit can be there twice, as its bullet and as its damage row: `engine/build/sides.rs`
counts it once, and gives only those that a kit builds on.

**What sets off a hit without a press** is `playedBy` of a play under `bullet <id>` or `damage <id>`: a list, one entry for each way there, each from what begins it.

| field | what it is |
| --- | --- |
| `buff`, `passive` | the row that plays it. Its event, its period, its cooldown and what it asks are its own, in `buffs/` and `passives/` (`on`, `period`, `cooldown`, `when`, `needs`), and what gives the row is where it is given. `gone`: as the buff comes off |
| `skill`, `montage`, `at` | the play that does, and its frame (`end`: as the skill does) |
| `on` | in place of `at`: the event that the skill's ability waits for, as `on` of `hands` |
| `sent` | where `on` is one event: the looping animations that send it, each with the frames it does (`at`) and its `length` in frames. How often it loops is the ability's |
| `castBy` | what casts that skill, where no press does |
| `destroys` | the bullet that is destroyed there, which fires its own by it, due or not |
| `when` | what is asked there, as elsewhere. Of a step: the tags its bullet comes out with, or those a damage row goes on to another by |
| `through` | the bullets and damage rows between that and the hit, first to last, each with how it leads on |
| `unread` | in place of all: why nothing read sets it off |

A bullet or damage row that the game still has and that nothing can set off has no play: how that shows is in the data export's `docs/calc/actions.md` # what sets off a hit without a press.

A step of `through` is a `bullet` that fires the next (`after` seconds, `times`, `every`, as in `fires` of `bullets/`) or deals the hit, or a `damage` row that only goes on to another by what its
attacker has. Where a bullet does not fire by the clock the step says what does: `atEnd` its time is over, `onHit` and `onObstacle` what it touches, `atLastHit` its hits are used up, `whileIn` a unit
stands in it, `destroys` a bullet of its ability's or its turn's goes, `most` how many in all (none: no limit). `hitlag` are the frames that come on top of `after` where the bullet lives by
its attacker's time (`TimeScaleWithAttacker`) and the hitlag of that play holds it: one number, or one for each shot. With `onHit` and `whileIn` how often it can is there too: `seconds` it lasts, `delay`, `interval` and `hits`.

**What a play goes on to by itself** is `hands`, from the code of its ability: a list of `skill`, `on`, `when` (as elsewhere) and `after`, seconds waited from there.
A skill its ability has a summoned body play (`GA_Fuluoluo_Burst` sends Hecate the event her own ability waits for) is a hand of it too, with what both ask.
`on` is every event that has to have come, in any order:

| `on` | |
| --- | --- |
| `["start"]`, `["end"]`, `["cut"]` | as it begins; at its `endSkill`, played out; as another press cuts it |
| `["end", n]` | the same end, for one that goes on as the montage starts to blend out, on frame `n` |
| `["frame", n]` | the frame a notify or a bullet of the play sends its ability the event |
| `["plays"]` | on any frame of it, as soon as `when` holds |
| `["button", "Basic release"]` | that button's function sends the event. What the function asks is in `when` |
| `["ability ends"]` | however it ends, played out or cut |
| `["tag", id]`, `["untag", id]`, `["event", id]` | as the tag comes or goes, or something else sends the event: a hit, another skill, a buff |
| `["bar", ..]` | as a bar changes |
| `["called", "<class>.<method>"]` | as that class calls a function of the ability; `when` can ask what it hands over, `["argument", name]` or `["argument", name, sign, n]` |
| `["check", how, from, to]` | as a timed check of those frames is `passed`, `failed`, has `ran out` or is `called off` |
| `["through", how]` | as `through` itself ends, is cut, plays or its ability ends |

In its `when`, `["down", "Basic"]` is a button held then and `["before", ..]` an event that has not come yet. `through` is a skill between the two that plays
nothing itself. A play that begins one skill in several ways has an entry for each. The frames of the skill begun count from its own start, but where it has `starts`
without another play before it: then from the press of the one that begins it.

**A skill that only hands on** is there as `<skill id>` too, where a `through` names it and it plays no montage: no `hits`, `endSkill` 0, and what it is cast as, its `input`, its cooldown and
what it gives itself, which the skill it goes on to (`hands`) does not repeat. A `through` without such a row plays a montage that is no press of hers (a shared dodge, the start of a sprint).

**Hits outside a montage** have `endSkill` 0, no cast or input, and are committed on frame 0. `<skill id>`, a skill
without a montage, is always written. `bullet <id>` is an `unplaced` bullet, one no play launches, with what it needs to be launched and to hit as its
`when`; where a state changes its hits it is there again as `bullet <id> <state>`. It is written where a buff or a passive `plays` it, a buff launches it, an ability names it,
or another bullet turns into it, and `damage <row>`, a damage row dealt on
frame 0, where a buff or a passive `plays` it. Both are also written where a kit of the calculator has that string in its source, for the resonator whose
`M<id>` the source reads. One that a kit names and the export or the damage rows lack stops the publish, naming it.

## What every resonator is

`data/resonators.json` is written for every resonator, whichever are named: element, weapon type, body, maximum Energy,
the maximum of each Forte gauge some play fills or spends (0 for the others, whose maximum stands for nothing), base
stats at the highest level, how its `jump` takes it up to the top and its `airDodges` (back, then forward) move it, as `rise` and `fall` have it,
half the height of its capsule and how high it steps (`halfHeight` and `stepHeight`, of the blueprint its model names), and
talents, every skill tree node's bonus summed, from `configkit.json`.

- The element is the property row's `ElementPropertyType`: a mech's RoleInfo has its pilot's
- The client gets a role's stats from the server and shows no rounding, so they are base × ratio, unrounded. A mech's
  are floored, as **C#** `MechaAttributeData.MulRatio` does

## What goes by level alone

`data/levels.json` has, each list from level 1:

- `innate`: the Crit, Crit DMG, ER and Off-Tune Buildup Rate that a resonator has of its own, of its `BaseProperty` row. All have the same:
  one that differs stops the export
- `status`: the base of a Negative Status's damage, one for all of them (`AbnormalDamageConfig`)
- `enemyDef`: what percent of its base DEF an enemy has (`MonsterPropertyGrowth`, the curve 0, which is that of every monster that names none)

An enemy's base DEF and RES are of its own `BaseProperty` row, so which enemy is the calculator's to choose.

## Dodges, jumps and transforms

- `chainEnd` is where the window shuts, `montageEnd` where the montage stops with nothing after it, and `clearsInputs` where the
  presses kept until then are dropped (`TsAnimNotifyClearInputCache`). The first two are written only where they say more than
  `endSkill`: EndSkill alone ends nothing (`IsMainSkillReadyEnd`), so the window and the skill's tags may stand on past it, until
  the montage stops or another skill cuts it (`BaseSkillComponent.DoSkillEnd`). The engine reads none of the three yet
- A dodge's NextAtt is the calculator's `chainFrame`, its EndSkill `endSkill`, its priority drops `animPriority`. The
  calculator has the plain and successful dodges by body (`engine/src/engine/resonator.rs`), and a kit writes its own
  only where it differs. the data export's `calc_export/engine/check.py <build> shared` compares them
- The frames before a mid-air press is valid after a jump are the calculator's assumption: no data times a take-off
- A transform's `endSkill` is the export's `animFrames`, its `blocks.morph` the end of the refused input (the code reference's
  `docs/game/echoes.md` # the ends of a morph), and a stage with a next one has its window start as `chainFrame`

## What is left to the kit

- Which skills need the air (`castPosition`): no tag marks them
- What a hit's event adds through an ability (a gauge, a bullet launched by a hit). The export reads it for echoes only
  (`Ability.Echo`). Reading it for resonators means taking it out of the kits in the same step, or it counts twice
- When a bullet of its own row (`bullet <id>`) is launched, where an ability shoots it past what the export runs: the row has what it does and what it asks
- What an ability gives by a buff's stacks alone, its shots the same: it is there as at none (Luuk's `GA_Weapon01_Attack02`)
- A held attack that shoots until the button's release
- When a buff works ([gear.md](gear.md#resonators))

## Bullets

`data/bullets/<resonator id>.json` has the times of the bullets that are no hit of a play, by the game's row, in its
seconds. A field, a summon or a sword left on the ground lasts as long as its bullet lives.

- `gives` is what it gives whom it touches, as a hit's (# a play)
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
- `after` and `every` are the row's own times. In the game a shot with an `after` comes a tick later than it, as do those behind it,
  and `actions/` has them there: the parent asks its age as of the last tick. Read in the code and seen in the running game
  (beta 4.0.3: Encore's field, Calcharo's Outro, Qiuyuan's 1411120 and others; the data export's `docs/game/framecount.md`)
- One without an `after` comes a frame after a bullet that a notify, a hit or an Outro makes, which has hit in its own frame by then, and
  in the same frame as one a skill makes as it begins: `actions/` has both, and `F.after` the first. A `bullet <id>` play does not know
  what launches it and has it at 0
- A life is over on the first tick at or past it (**C#** `BulletActionUpdateLiveTime.AfterTick`), as a buff's time is, so the
  same rounding holds (`docs/engine/data.md` # seconds). It runs on the bullet's own clock: hitlag on the bullet slows it
- A buff can lengthen a life or stretch an interval (effects 73 and 74, **C#** `BulletModel.InitAddition`). None does so to a
  resonator's bullet
- `turns` is which bullets one clears as they touch it and what each fires there (**C#** `LogicDataDestroyBullet`, `SummonChildBullet`): a list of `bullet` and
  `fires`, whose hits are in `actions/` as `bullet <id>`. Aalto's mist does so to the shots that pass it, but not to the first of Basic 4's two
- An entity launches from its own table (**C#** `BaseSkillComponent.FindBulletDataMain`), so a number can be two bullets: where a
  summon has another by the same one (three of Ciaccona's), the resonator's is written
- The engine reads the times (`docs/engine/data.md` # bullets), but not `hits` and `times`
