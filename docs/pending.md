# Pending

What is open while the kits move from hand-written files to presses and buffs made from the game's data. Temporary: a
line goes when its task is done, and the doc goes with its last line. A lasting fact a task finds out goes in the doc
for its area, not here; a kit's unconfirmed numbers stay in [kits.md](kits.md) # gaps.

## Next
- move every other kit onto generated presses. Each kit is compared press by press before and after (the `kits`
  command prints every field as the engine has it), and no solve may move but for a named fix. Several agents can do
  this at once, a kit each, once the generator no longer changes under them
- where a press ends, in the air or on the ground, is read from its play at the frame of the cut. The `end_position`s the
  kits still write are taken out as each kit moves, as a measured step of its own
- what stops most presses now is kit-side: a state the kit asks that the game does not (or the reverse), and a tag of
  the game's with no kit effect joined to it. `python tools/generated.py count` says which, by kit, and `why` the first cause of each press
- the export says too little for these, which stay by hand: a stamina rate that asks for what no press says (a move through the air, as
  Mornye's 120900010 and Iuno's 1410100026 ask), another body's hit that is the caster's own on the same frame (Calcharo's Hounds Roar 5, where both hit, and Baizhi's Dodge
  Counter, plunge and Intro with her pet, where the kit has one: nothing says which do), a row an ability's code or an event gives that empties a bar (1301900111, 1603903002, 1608101005), and a row in `onCast`
  that asks a tag of its giver (Ciaccona's 14076660101, asked in the roguelike mode alone)
- the sequences and inherents `pieces!` can't say whole yet: `python tools/generated.py pieces count` ranks what stops them. what wants a word in
  the engine first: a buff held for a part of a play; a trigger on a tag that comes or
  goes, or on a bar's level. a node with nothing of its own but a tag
  that only an ability's code reads has nothing to be made from
- kit against game, found and not yet settled: what Camellya's Perennial takes and gives, the Concerto of Aalto's
  Flower in the Mist at its cast, Sanhua's S5 ice burst, the talent of Denia's Final Act in Breakdown Form, how long Zani's
  Nightfall stays unlocked (buff 1507002011 lasts until it is cast or Inferno Mode ends. the press still asks for the chain or a dodge)

- the chains for a swap-in in mid-air, which only who comes in behind Jingran needs, are the first that work and not searched for the best
- rotations to tune, which now wait for a window the game makes them wait for: Anna's own damage ones (Finale and Overture are pressed once
  their tag is on, where a tap at once gives the next Waltz), her visits without an Intro in Eclipse Phantom (Waltz 2, her Liberation, then Basics up to
  100 of Forte; played as the second half of her Sub-DPS rotation, behind Suoming and Brant), every Rebecca (no Plunge out of Hey, Leadhead, so Basic 3 fills the Fervor of
  the later visits), Zhezhi's Creation's Zenith and Xuanling's opening switch, and from S3 on Mornye's rotation that opens Wide Field on Distributed Array:
  her S3 (1209700034) fills her bar for Inversion once in 25s, and behind a team that is faster than that the press now waits for it. it was found with Ciaccona or
  Lynae and Sigrika, who got faster as her Schemata of Runes cuts Elucidated 30 frames in
- still by hand though the data has part of it: Brant's mid-air chain, whose flips the kit has on no input, and Verina's ground
  Starflowers, which no input gives here
- a resolver that picks one press by a state can be the first press with the others in its `ways` (Aemeath's Duet, Phoebe's
  Starflash and Liberation, Carlotta's and Lily's by a Sequence, Buling's Liberation)
- Lucielle: the Liberation asks 4 Heartforge in the kit and full Energy alone in the game (`BP_Input_Luxier`); after Wave Chaser 3 the game
  gives a skill of its own, the same in all that is read; Moby Jr.'s Shock has a loop the kit lacks
- Verina's mid-air swap-in is a skill of its own in the game, stronger with Forte

## The generator's (engine/build/)
what the movers' reports list and is not fixed. in brackets the report and its number
- a tag that starts or ends while the window is open is judged as the window opens (k1 8, k3 k): Anna's Waltz, Lupa, both Rovers and Changli
  have such plays. a press that comes only from some frame of another on is the kit's to say, the tag joined as `own` ([resonators.md](resonators.md)):
  as an effect with the tag's row it parts every press that asks the tag into ways
- a handle that says less than the name in the kit, or is for another press: the exporter's names (k1 10, k2 7, k4 13)
- Sigrika's Skill gives nothing at full confidence unless Learn My True Name is on its cooldown (tag 1896584801), and its release then gives
  Boomy Boom: the kit has the tag as `never`, and no bar the generator can tie her second gauge to
- a branch that asks for no next stage of a skill (`["next stage", X, "==", 0]`) is written as the second stage alone in the presses (the button
  tables have it right), so Calcharo's Extermination Orders 1 and 2 say their stages by hand (k7 i)
- a montage that asks a tag of its own skill, or of the one before, is parted into ways that are not there (k4 7)
- an effect whose `rows` hold a tag that is also a skill's own is read as a state behind that skill, unless the tag is joined as `own` (k4 8)
- a start, a loop and an end are one whole play (k4 10)
- a press another begins is left to the kit where it comes about on a hit or a tag alone
  (Roccia's 1606013 and 1606014): made as a `const` whose start is the kit's to say. nothing begins Electro Rover's 1310101
- several tags for thresholds of one bar part a press into ways, one of which can never come out (k4 11)
- the montage without the hit is taken for a skill that has both, and a stronger form comes without `form_of` (k4 12)
- a branch whose skill has no play or no handle is only named in a comment, and does not bar what stands below it. making
  all of them bar took the wholeness of presses it says nothing about, so it wants the branches told apart first (found with k1 3)
- a buff that works only in the air isn't read as "cast in the air" (Jingran's 1212000005 and 1212000006; k5 e)
- a press the kit has on one input alone is made on another alone (Curtain Call on a held Liberation, though the Liberation gives it in
  Maestro; k5 h)
- a stance that shuts every branch of a button by a tag of the skill's own is not asked, so the generated presses stand above the kit's in
  that stance, which has to outrank them by hand (Phrolova's Hecate in Maestro, tag 1361455570; m5)
- a state's own press is no way of a first that the kit adds to, as it would come without what the kit adds: the kit writes it too, or a
  rotation names it
- a `forteN: ForteN` join stops the build where the kit's `Resonator` has no `max_forte` (`share` in `kit.rs`; Lingyang, Calcharo), and
  `forte1` as a need isn't read there: Mercy's is the kit's (k6 a, k7 j)
- a `play(..)` a kit's static writes makes the whole skill the kit's, a slice of it or the end of a let-go too, so its forms are neither
  made nor missed by `tests/rows.rs`. behind a `const` the play is hidden, and then `pieces!` no longer finds the press by its hits either
  (Lucilla's S3 names Letting It Go for that; k6 c, k7 h)
- a press given only on a button's release is not made: Chisa's Hanging Finality 1508003, Zani's Breakthrough (k6 d)
- a form with `inherits` loses the note the kit names it by (Chisa's held Blitzes; k6 e)
- Iuno's Fullness Beyond Wax and Wane 1410205 is asked by its Concerto
  alone: buff 1410100013, which holds the tag it asks, sleeps under the one the press gives (1410100014), as her kit has it
- a way behind an Intro names one press of the skill, which may be a form of the one that plays: Hsin's Basic 3 in Unison names its base by hand
- "its place among the others" stops Aero Rover's AWAKENING_GALE and UNBOUND_FLOW1_SKILL (k6 i)
- Luuk's count of mid-air Basics (tag 251397614, buff 1510001018) is by hand in the button tables (`holders.rs` has no word for a play that gives it by how
  many she has, `["buff", id, "<", 2]`). the kit has it from the data. what is known of it:
  - the third's own gives (1510103, and 1510111 and 1510112) go by how often the Enhanced Skill was used (`GA_Weapon01_Attack03`, `GA_Weapon02_Attack`)
  - the ability asks the count as it is activated, before its montage's frame 0 gives the next one: `gives.at` lists them in that order, on the same frame
  - 1510009104, which takes it at three, is of another game mode. in this one a Forte Skill alone ends it (effect 43, `BuffController.AddBuffRef` adds its tags to
    `RemoveTagExistAny`, which `BaseBuffComponent.CheckRemove` asks)
  - by that code his Forte's third (1510112) readies an Aureole too where it is the third mid-air Basic. the kit's does not, and no rotation does it
- an ask of `stamina != 0` is read as false, so Qingxiao's Heavy 1413070 is not made (`"stamina"` in `presses.rs` and `tables.rs`; k6 k)
- they follow a tag through the montages a kit's press names alone: Brant's second grapple is written from its second section, so what the first
  clears as it starts (12060080019) stays up in them, and the first grapple out of To the Horizon reads as the second (what parts
  on 1206010). whether the kit is right to leave the first section out was not checked
- where the tables and the kits' own fields part, not traced to the end, each the kit's to look at first: Brant's 1206040, pressed on
  the last frame that 1206006002, a buff of 1206030, still shuts it; Anna's 1213112, which the tables give where the kit's `lacks` refuses it (1213104
  and 1213003 likewise), and her 1213101, asked after Waltz 2's window opens and before Overture's tag is on; Hiyuki's 1108121, which the tables give
  again after itself where the engine gives a plain dodge
- a skill that hands on to another on a check of the player's (`["check", "passed" | "failed" | "called off", ..]` in `hands`) is made as the first alone:
  Lucilla's 1109003 and 1109201 write both outcomes by hand. Baizhi's 1103002, which hands on as Basic is let go, is the same
- what a field the press lays does while the press still runs is made as hits of the press, where the kit has the field as a state of its own:
  Mornye's Geopotential Shift and Convergence, Buling's Harmony, Luuk Herssen's Glare
- a `_FR` and a `_FL` montage of one skill: the generator takes the left one and the kits the right (Aalto's 1403062, Mortefi's 1204050). nothing was found that
  says which a fight with no stick plays
- a tag that only a buff nothing gives has is left to say, and `own` answers it (Qingxiao's 14130052 to 14130054; k6 m)
- the next stage behind a skill is found by the `rows` of an effect alone, not by a `skill(..)` join (Carlotta's Chromatic Splendor; k7 a)
- a skill's `own` tags count as gone at its end, but `TsAnimNotifyEndSkill` sets `ReadyEnd` alone and they last as long as the montage:
  Danjin's 1602004 is taken for one that never comes first (k7 b)
- a press that a state's own press stands above counts as missed there, so a Tune Break waits for the state's end (Lucilla's Basic 1; k7 d)
- a kit's `const` built on `presses::X` is not seen, so X counts as missing (Ciaccona's Cadenza; k7 e)
- a tag asked by its parent is not matched with the child a skill has (Ciaccona's Basic 2 after Harmonic Allegro; k7 g)
- a `skill(..): never` also takes the branch behind it out of what stands below: Roccia's Plunge refused Beyond Imagination as long as her
  S6's press was left out so (k7 k)
- found by joining the states that the kits asked by hand, each with what it waits for:
  - a refused state whose own press stands above is left unsaid, by its rank alone. it is then missing where that press has other asks as
    well: Hiyuki's Basics (1108001 to 1108005, which refuse tag 2062253766) stand above her Foreclaimed Self and IAI, Xuanling's Flows (1610052,
    1610152) lose their empty bar, and Suisui's Skill is made with the spent state as its plain press
  - a first press by its state, for an Intro, which a rotation follows by another chain in each: Lily's 15129002 and 15128002, Galbrena's
    1208401, Lucilla's 1109601
  - a join whose state has a generated form of its own stops the build (`form_on` a press the kit names otherwise): Hsin's 1518898975, and with it Realm
    Protector
  - a tag asked by what runs out into it is not followed: Galbrena's Burst leads to her Basic 2 by 1208002001, which runs out into 1208002011
  - a chain on a held button alone: Spectro Rover's 1502006 after Basic 3, Lynae's 1509001
  - forms with two states at once: Ciaccona's 1407004 with S6 and an instrument, Phoebe's 1506200 with Absolution and S1
  - a cooldown another skill has, asked by its tag: Hiyuki's 1108132 asks the one of 1108131 (-1759440971)
  - a give with nothing but a place on the frames of a cast, or of a bullet with no damage: Hsin's 1311140101 (her 5 Flare). `launches` has it
    at 254 and the notify of `AM_Burst01` is at 206: for the export
  - two bullets that part a press by a state of the target and give the same row ask nothing together, which is not seen: Lupa's S6 row 12070006004 comes of
    Feral Fang's bullet 120760201 without the Mark and of 120760211 with it, so it is the kit's
  - a montage of another actor (`Zhezhi_He`), no hits, stands among the picks: 11 of Zhezhi's presses say "which of its montages it plays"
- a hit does not know its bullet, so a row that asks for one is told by the presses where only that bullet deals its damage row. a word for it is `bullet`
  on `Hit` and `Shot`, set where some row of the resonator asks, and a `Trigger` beside `Deals`. it waits for Chixia's kit: her S1 (1202951013) is the one
  row that needs it. of the others whose bullet deals a row beside another, Mortefi's S5 (1204050001) is told by its press, and Changli's 1205400002 has no giver
- stamina that a kit still gives by hand, by why: a cost a play has only without a sequence (`gainsIf`, Sanhua's 1102011001), a row a play gives that
  asks for a sequence (Rebecca's 1308403002, on her dodges, which are by hand too), a tick that pays only on the field (Iuno's 1410010103), and a gain "of its most"
  (Luuk's 1510001082), which has no word
- Chisa's 1508800101 runs out into a drain of her first bar that goes on outside the saw (1508800102): a state her kit does not have yet
- what a buff's `ends` asks of a state is a word (`stays`, `docs/engine/fight.md` # asleep), but for a piece that writes more than one row of what it pays, and
  for a tag that a skill or a play gives: those pieces still wait on it, nearly always beside something else
- kits still write by hand that a state takes another with it (`lost_with_it`) where the other is not made by `.buff(id)`: `stays` can have those one by one
- the gain of Zephyr Domain (Yangyang's 1402702008) is her kit's, with the cast: the game has it a frame behind the hit
- montages an ability picks that are still no press (`// not picked, <montage>: <why>` in the generated file lists them), by what each waits for:
  - `moving` and `stick`: whether the stick is pushed as the press comes out, and which way. a fight has no stick: a kit says `moving: never`, and the
    montages for standing are the press's (Carlotta). Chisa's 1508005 is left, as `moving` there would say the same of her dodges: its montage for the
    stick differs from the plain one in nothing a fight has. a side a rotation is to go to wants a word of the rotation's
  - when it comes, as no frame of the press says it:
    - on landing: Lucy's 1511316 wants a fall far longer than any press leaves her
    - on an event whose sender is not in the data. Zhezhi's 1105101 AM_Skill02 comes as Skill is held on into AM_Skill01: her button table has that branch
      as a `command` `event`, without which (`BP_Input_Zhezhi` 技能1长按). Chisa's 1508004 goes on at the second press, but not before a notify of the montage
      she is in (`SendGamePlayEvent` 剪刀重击派生). the export has to write the event's id on the branch, and the events a montage's notifies send with their frames
      on the play. each is then a press of its own, as what a button goes over to is ([rotations.md](rotations.md) # writing a rotation)
    - on a tag that only an attack of the enemy's gives, and a fight has none: Suoming's 1312005 (the bullet 1312005002 hits only what has the tag 可被弹反)
      and Qiuyuan's 1411200 (the shield of `GB_Qiuyuan_GP`)
    - on a tag nothing of hers gives while the skill runs: Jianxin's 1405007 (切人不隐藏)
    - on what the player does in a menu: Lucy's 1511400 waits for what `OpenQuickHack` sends
    - with nothing to play, no hit and nothing that it goes on to: Phrolova's 1608301 AM_Burst_End01, Qiuyuan's 1411210 AM_EX_Skill03 (a run to a far target),
      Lily's 15128001 AM_Burst01_Stand1 to 4
  - Jianxin's 1405011 AM_Skill01_R comes on the frames of her first montage, and the plain chain has left that one by then
- what a pick that asks nothing plays is the press's own, always (Lucy's Deadlock 1511200, AM_Skill4_Start and then AM_Skill05: `GA_Lucy_E4` has no branch
  between them), but is not made where its gains at the cast are in part the press's: the kit writes both montages, and the gives and takes of the
  second come at its own start there

- gifts that are not made, found by moving the kits' own gives onto the data. most leave no note:
  - Ciaccona's Microphone (1407100010), an aura that `gives.at` has on a frame of `AM_Attack04_*`. her Solo Concert comes of its first tick, by a
    bullet that a cut does not stop, and a state given has no `commit`
  - Brant's flips give what readies the next mid-air Basic (1206008001 at 14 of `AM_SwAttack01_F`, 1206009001): the game asks for that state and for
    being in the air alone. the kit has it so behind his Intro, and by `after` and `chain_as` behind the flips
  - Jiyan's Qingloong Mode (1404300001) asks for none of a tag that only 1404300013 has. that row is a switch for special fights by its tag
    (特殊用), and the export has it `unnamed`. Hsin's 1311001423 refuses one of her own rows the same way and may well be there
  - Cartethyia's swords are bullets a play launches: a state given has no `commit`, so a cut would lose them
  - Hsin's gains that ask for none of two tags of their giver (1311200101 and on) stay in Mechanism Dominion's `on_hit`
  - Iuno's New Moon (1410100004) on Absolute Fullness, which her S6 gives: a take of Lunar Cycle made behind what the kit gives by hand takes it along
  - Lucielle's Reel-In Ready (1513807001, by tag -2033635676, 4 Heartforge). `data/actions/` has one notify of `AM_Burst01`, on frame 100, on two frames: what
    it takes off the bar at 100 (`effects`) and what it gives at 212, as the time she stands still counts as where that ends (`Stopped` in the export's
    `Moves.cs`). asked at 212 the bar is empty. the kit does both at 100, by hand. the export's to settle

## Button tables
- the two rules still off: `refusing-branches`, measured, which waits for the rotations it stops (`docs/engine/rules.md` # refusing branches), and a
  held button's own press coming out before the hold, which is not written: today the hold's own fields answer there
- they cost the precompute a few percent more instructions than the fields did, spread over the walks with no line that stands out
  (`docs/engine/speed.md` # the button tables' cost). a press of a skill that others share is asked both ways
- where a press's own fields still choose, and what each waits for:
  - several presses of one skill on one input: 298 groups in 53 kits. a table ends at a skill, and which montage of it plays is in
    `data/actions/` (`when` of a variant, `picks`, the `midair` of a key). `presses!` makes fields of that (`ways`): the generator would have to
    write it as bits beside the rows, and a press the kit parts by hand (Iuno's Enhanced Moonbows, Cartethyia's swords) needs its state named
  - a press no branch names: 39 in 13 kits. the stages of a hold under way (Roccia, Galbrena, Chisa), the buttons of a summon or a second body
    (Phrolova's Hecate, Waybreaker, Rebecca, Ciaccona), what is no skill (Electro Rover's parry stance, Aalto's dash, Lingyang's dismount),
    and Aemeath's and Qingxiao's. `inputs/` has each character's own input blueprint and not who takes the buttons over while an ability runs:
    the export's. the plain jump, a command, needs nothing of it
  - the first press of a visit: its branches are in the tables (`Swap in`), and the engine does not ask them yet
  - an answer about a moment to come: whether a Tune Break leaves the next press valid (`break_ready`), where a cut stands (`next_standing`), a
    rested start (`schedule.rs`), a dodge or jump behind a press cut to nothing (`marker`). the tables are asked about now alone: they would have
    to take what plays, and which frame of it, from the `View`
- the generator puts a Tune Break and the presses before the flash in the `after` of Hiyuki's `IAI_OTHERWISE`, as it does not see that the branches
  above 1108122 shut it there: the kit says the flash alone
- three kits answer a tag with a state made by hand, to be replaced by the game's own rows:
  - Roccia: `BEYOND_IMAGINATION` for tag 1459704896 (buffs 1606009901 and 1606009908). what ends them, 1606009911, judges her position, which
    nothing exports: the export's
  - Zani: `NIGHTFALL_UNLOCKED` for tag -217014885, given by Dawning as buff 1507002011. the tag's other row, 1507002003, counts as born in the
    export, as no recording has anything that gives it. born, it would hold Nightfall open always and leave 1507002011 nothing to do: the export's
  - Iuno: `KEEPS_MOONBOW1` and `_2` for tags 426563666 and 629802119. `GA_Skill03_Younuo` gives one by which Basic she made last, a value on its
    blackboard, which no file of `data/` has: waits for the abilities' own steps
- rotations to retire or write anew: the first of `BRANT_MDPS` (`main_dps`), which stops in Shorekeeper / Sanhua, Buling / Sanhua, Lucielle / Sanhua,
  Shorekeeper / Lupa, Baizhi / Lupa and Lucielle / Lupa. he waits for Dragon of Dirge's cooldown between his third grapple and the dodge. the
  grapple gives 1206010002 for 2 s, and a dodge within them turns it into 1206010003, which opens the grapple again: by then it has run out.
  no team's best build played it there
- Brant's tag -65448451 has no answer, and only his release 1206011 asks for it, which the kit has no press for. his dodge ban is `own`, as Hsin's
- Hsin's `tag(1748929007): own` leaves out that a perfect dodge lifts the ban
- once those four have their answer in the tables: the condition fields go

## The exporter's (the export tools)
- in `data/` and read by no generator yet (`left` in `engine/build/fields.rs`): the triggers and deeds of `buffs/` and `passives/` that `pieces!`
  has no word for, and of `actions/` `launches`, `touched`, `heals` and `mvPer` ([extract/gear.md](extract/gear.md) # what a row does,
  [extract/actions.md](extract/actions.md))
- the tags that forbid a genre of skills are in `blocks.casts` of `actions/` where a play holds them. where a buff does, the kit has to say it:
  `calcdata actions --gaps` lists those buffs
- what starts a skill without a button is in the data (`hands`, `castBy` and `casts` of `actions/`, `Swap in` of `inputs/`), and the generator makes presses of a part of it:
  a `castBy` other than an Intro's, and a `hands` with `after`, `check` or `through` in its `on`, give a press whose start is the kit's to say. `calcdata inputs --gaps` lists the skills that nothing read starts
- `mvPer` is a hit's share by an attribute, which kits still write as a number: Phrolova's Aftersound, Zani's Blaze, Jinhsi's Incandescence (the bar is the data's), Chisa
- which of the two landings of an air shot (`GA_Common_AirShot`) plays goes by the parity of a buff's stacks, which no file says
- `onCast` adds up what every trigger row of the role gives as a skill starts, also a row that nothing in the client gives her (Augusta's Warrior's
  Blade had two, k5 f; Jingran's Liberation, m5). `gainsIf` names each with its `supposed` trigger, and the pieces ask it. the kit's text settles most by the amount it states;
  `python export/combat/read/births.py <build> --open` of the export lists the rest
- names: Hsin's 13111005 is REIGN_AT_EASE_PLUNGE, Mornye's Expectation Error RESOLUTION and her Shift SYNTONY_FIELD, and Aemeath's DEBUT handle
  is on the other montage (k5 i)
- of `nodes/`, `acts`, `bullets` and `branches` are read by nothing yet ([extract/gear.md](extract/gear.md) # the parts of a resonator), nor are the `S<n> damage` rows of `buffs/`
- ten inherents have no row or one that fits another part too, and some abilities the export can't run to their end: `calcdata nodes --gaps`,
  [kits.md](kits.md) # gaps
- it also lists the rows without end that ask for a node's tag and that only a birth could give. no kit pays one for the tag alone
- of a row that `pieces!` has no giver for, all but those are in the data where it does not look: the rows of another part of `nodes/`, `branches`, `acts`,
  `does`, `binds`, `touched` and `runBy`
- the presses take what `ends` says (`docs/engine/data.md` # presses). what the kits still take by hand though the data has it, by why:
  - Lily's Nightmare Blend: the data has one press for it and Reverie Blend, whose play a tag picks
- the takes that `gives list` calls not found, by why:
  - no row to end, a count or a cost the kit keeps itself: Zhezhi's Conjuration, Hsin's Modular Heartlock, Lily's Cradle Lullaby, Lucielle's Moby Jr.'s Watch, and the enemy's
    statuses that Cartethyia and Zani take
  - nothing found in the client's data ends it: Aemeath's two forms (no asset of hers names 1210011001), Baizhi's Rejuvenating Flow, Hiyuki's Outro
  - it runs out by its own time alone: Electro Rover's Overshock, Iuno's Full Moon Domain
  - held by the play before: Augusta's Leap Window goes as the next press cuts that play's montage, on a dodge's tag or on landing. `ends` knows one play alone, so this
    wants the play before, which the kit or the engine has and the exporter does not
  - not followed by the exporter: an Outro's rows (Suisui's Transcendent Dance), a passive as the next one comes on (Anna's Bloodbathed Ready), a field's rows taken by another
    ability (Mornye's Syntony Field), a row that goes with another that runs out (Buling's Thunder Spells), Lucielle's Moby Jr.'s Aid, and Hsin's presses that join no written play
  - not traced: why Perennial's play does not reach the end of Camellya's Sweet Dream (passive 1603906061, or her Forte at 0)
- the rows a play gives that nothing read ends: `calcdata actions --gaps`. Some are never meant to end, and which is not told apart
- an ability that asks many things that have nothing to do with each other can't be run to its end (`GA_Summon_Bailian_Skill`, Cartethyia's and Phoebe's):
  its ways double with each. a hundred times the steps did not reach the end either. it wants the ways told apart by what they change
- a sequence or inherent whose tag only a damage row's variables ask for is a name in the files and no effect
- a bullet an ability shoots past what the export runs has its hits and what it asks (`bullet <id>`), not when it is launched (Yinlin's third)
- `onCast` has 200 Forte for Roccia's Acrobatic Trick and the text 100: 1606001005, given as the skill starts, and 1606009004, given by
  1606009003 on the same cast. nothing in the client gives her 1606009003 (`born` by rule, as the row of her Intro's 100 is). S1's own 100
  (1606010110) is not in the sum. the kit has 100 (k7 f)
- a window that opens on the frame of `EndSkill`, or the one before, is no `chainFrame`: Lucilla's `AM_Skill_SpQTE`, `AM_Skill01_End2`,
  `AM_Attack03_End2` and `AM_Skill_QTE`, Qingxiao's Judgement and Tune Break, which her Basics 4 and 3 follow by hand (k7 c)
- handles that name another press: Chisa's CHAINSAW_MODE (Blitz 2's dodge counter), Lingyang's LIONS_VIGOR (Strive), Galbrena's
  ASHFALL_BARRAGE_1208028 (Hellsent Barrage's plunge), Qingxiao's BA1_14130111 (her first Basic in the air) and Rebecca's
  TACTICAL_DODGE_GUTS_HA (the Huntress Heavies; k6 h)

## Dodges, jump and glide
No dodge has a frame by hand: every play is the data's. What the data gives and no press plays yet:
- a state no kit has a word for, so its dodges are never up: Suisui 1110000, 1110100, 1110018 and 1110019 (810952830,
  -69562997, -453337085), Lingyang's in the air 1104070 (Forte over 0), Augusta 1306601 (1519720150), Qingxiao 14130183 and
  14130184 (1552667325), Phoebe 1506701 and 1506702 (1940616802), Chisa 1508801 and 1508802 (-1373839165)
- a dodge to the side, as a held direction is the one she faces here: Aemeath's Mech 12102803, 12102804, 12102807,
  12102808, 12102813 and 12102814, the Waybreaker 71011103, 71011104, 71011111 and 71011112. and what water or another way
  to fly asks for: 100023, the Waybreaker's 71011105
- a perfect dodge in the air of who has none of her own for it: `GA_LimitDodge` plays nothing there and casts no skill of
  the perfect dodge's genre. the air dodge goes on, its lockout (1101004005) goes and 3152 is given. so there are no frames
  to read, but the lockout's end is not modelled
- 30 presses whose swap block begins later than their first frame, as Brant's 1206400, Carlotta's 1107091, Lucy's
  1511400 and the Shorekeeper's 1505201: `Press.blocks` has an end alone, so these stand from frame 0
- of the glide: the half second before another try, leaving it by a jump press, 1212's 0.8 s, and how fast she sinks
- Ciaccona's air dodge has a montage the export does not read
- `body` in `data/resonators.json` is read by nothing: the writer can leave it out

## Toward the full export
- a wait a player chooses belongs in the rotation: the kits that still wait through a press's own `waits` take
  `wait_for` ([rotations.md](rotations.md) # waiting for something) before their presses are generated
- a condition of one moment is dropped where a plainer form of the same press asks less, so the rank of some made forms is right only through the button
  tables (Anna's Basic 1 above Overture). keeping it moved solves and broke rotations of kits whose by-hand presses count on today's ranks
- presses on a button that are still by hand, as the kit parts one skill in several: Brant's mid-air Basics,
  Jianxin's rings
- Chisa's 1508016 is not made: its tag (-1866785102, buff 1508004000) is joined as never held. the data gives it in the air (1508000) and ends it on
  the ground (1508004001), so an effect could stand for it: not tried
- not generated yet: Tune Breaks, which the data has (`castBy`)
- what sets off a hit that no press plays is in the data (`playedBy`, [extract/actions.md](extract/actions.md)) and what the clock alone leads to is made ([engine/data.md](engine/data.md) # presses). `calcdata actions --gaps` counts the ways and lists
  what nothing read sets off, and the hits of a row that nothing read gives:
  - Ciaccona's Burst beats, 1407200010: `SpecialSkillXiaKong.OnResult` (C#) calls `判定结果` of her ability, and only what an ability's own graph starts is read
  - Waybreaker's: functions of `GA_7101_*` with arguments, or with another shooter
  - Aalto's 1403004012: a child of 1403004001, later than that one's life. Nothing found destroys it with its children, and its own hit does not
  - Baizhi's 1103000010 to 1103000012: nothing in use names them
  - rows given to somebody else: Shorekeeper's 1505009001 and 1505009003 (from rows on the adjacent roles), 1505999511 (to what `GA_summonShouAnRen` summons)
  - rows that no asset, row or ability read gives: of Aalto, Baizhi, Lucielle, Lucy (two of whose hits her kit has), Lynae, Spectro Rover and Taoqi
- a change moves the bars of who acts, not of who comes in, so an Outro that leaves them a gain is told (`who gains`) and by hand: Zhezhi's second
  inherent (1105001031)
- Outros still by hand: Jiyan's, Xiangli Yao's, Iuno's, Hsin's, Suoming's, Jinhsi's, Rebecca's and Camellya's
- Rebecca's volley (1308201002, 1308202002, 1308203002): `sent` of `playedBy` has the frames of her aim's loop that shoot, but how long each stage goes on is with her
  ability's tags (`GA_Rebecca_BurstAttack`): her kit times them. nothing in the engine reads `sent`
- Aemeath's Basic 2 out of Overdrive by Resonance Skill (`BA2_FORM_SWITCH`) goes through skill 12101012, which has no montage: the build leaves it out, and her kit writes the press by hand
- a skill that only hands on and adds nothing (Ciaccona's 1407100) is left out of the press it leads to, and with it its own cast priority. that one is right to go: 1407100 is of
  `GroupId` 2, and `BaseSkillComponent.DoCheckInterrupt` weighs only those of group 1 against what plays. `GA_Xiakong_Skill` then asks that what plays is below 4 on the ground and 7 in
  the air, which are the priorities of what it begins. all it adds is that at the same level an open window does not let it out, and no play of hers has one open at 4 or 7.
- a row a bullet without damage gives by its hit (Xuanling's 1610007303 by 161002106) is made as a give on a frame, which sets off nothing that waits for a hit
- Phrolova's commands are made from `hands` of 1608301. off the field Hecate's are sent by ticks of the ability, which no press stands for: by hand (`HECATE_1`, `STRINGS`).
- what a tick gives by `Fire::Change` or `Fire::Now` is not seen by what asks who inflicts it, and nothing asks of any that does today (`docs/engine/fight.md` # sides of a press)
- a give by a formula (`50-GetBuffStack(..)`, as the game's row has it) is read by `ids` of `pieces.rs` as 1. no kit takes such a piece today (Hsin's 1311400129): it is to be worded as a
  fill to that many, or left to the kit
- Aemeath's S3 in Fusion Burst mode (buff 1210063003 by bullets 1210100508 and 1210200605) is left to the kit by `pieces::S3`, which has the Tune Rupture half alone
- Aemeath's Overture is detonated by a hand-written event, later than the data's bullet: which is right was not looked into
- Phoebe's S1 form under Absolution gets the handle of the plain press, so it is not made: her kit writes the press and takes the hit from the data's play
- a Denia who casts her field again with one up is to have one pull of the old at once (`destroys` of 1211990001 and 1211990002): her kit's field is no effect, so nothing stands for the bullet
- Phrolova's Whispers hits are those of skill 1608911, which Hecate plays as she casts (`hands`): her kit writes both by hand
- Hsin's two Outro rows (2002205301 and 2002205306) both run out into her hits, and the node does not say which is given when: the kit has them once
- an Intro that goes on into another skill is whole by its first one alone (Verina's Verdant Growth), and Hsin's four ask a mode no row of hers
  gives (`QteType`, the tags of `双模式`): both are the kit's
- the buff rows' own keys: amplifies are read. conversions (`converts`) and rows by level (`levels`) are still what a kit writes. a `Convert` wants
  its `from`, `over`, `step`, `per`, `most` as they stand in the row, and a reader beside `.line()`; `levels` one entry by the refinement or the
  skill's level, all 10 for a talent
- `.buff()` does not carry the row's own `when`: a kit writes it by hand. it wants the triggers `build/pieces.rs` makes of it, whose presses are
  statics of the kit's, so it can only be made where the kit's names are known: in `pieces/<id>.rs`, not in `buffs.rs`
- launch frames a kit writes by hand, where a bullet is shot by code the frame export does not follow: those it does are `launches`
- the cooldown and charge changes the export writes (`recharges`, and `cuts` off a running one) are read by no engine code yet
- a buff's works-while requirement the engine cannot tie to anything it knows: sequence and inherent unlocks, modes,
  air, combat and near-death states, tags a skill holds ([engine/fight.md](engine/fight.md))

## Exporter gaps
- a bullet of `launches` (`data/actions/`) has no frame from which a cut no longer loses it, as a hit's `commitFrame` is. a press that lays by one (`build/lays.rs`) gives it on its
  own frame, lost to any cut before. the writer needs: the frame its parent is launched on, where that parent has no `DestroyOnSkillEnd`, and its own frame where it has one or there
  is no parent. Hsin's Stages 1 and 2 (1311220102, 1311220203) are written by hand until then
- Phoebe's 1506300030 (8 Spectro Frazzle by Dawn of Enlightenment without S1) has no giver in `data/`. the writer needs whatever gives it, a bullet, an ability or a passive, as S1's
  1506300031 has one
- `born.rows` of 1409 has passives that lay Erosion on a hit whose own bullet lays it too (1409302021, 1409302023) and one that asks nothing (1409302024). the writer needs to tell a
  row that is still given at birth from one that stayed in the tables. the build goes by the bullet, and says so (`which lays it itself`)
- a play's `ends` in `data/actions/` leaves out a way that asks something where another way to the same row asks nothing, though the other comes later: Denia's
  Stagecraft Entropy (1211400001, 1211400004) is there by 1211100013, at 253 of 1211051 and at 49 of 1211062, and not by 1211100011, which both plays give at their start
  and which clears the same tag (`BuffDefinition.RemoveBuffWithTags`, `CharacterBuffComponent.OnBuffAdded`) but needs its giver to lack 1211999500. the rule the writer needs
  (`actions/Ends.cs`, where a way with no `when` is noted in `met` without its moment): a way that asks nothing stands for those that come with it or after it, and one
  that asks and comes sooner is written too, with its `when`, ahead of it. the engine has the clears of each from the same list, so it then ends the state at the first
- moves to a target that is looked for as the notify runs, bullets on a spline and bullets that follow an echo are played as if they did not: `frames.exe <build> all --unsure`
  lists them, on live and on beta
- a mech's plunge has no landing frame
- some tags the input branches ask for have no giver found: tags picked from a list at run time and tags given to
  another actor were not read. `calcdata inputs --gaps` lists them by resonator
- a branch that only its window opens is refused past the skill's end in the game, and not in the engine
- what picks an `otherwise` play is not whole in every `picks`: `calcdata actions --gaps [--build beta]` lists each open one with its reason. They are
  abilities with too many ways for the reader (Baizhi `1103802`, Phrolova `1608001` and `1608301`, the mech `71013403`), skills of the mech that C# runs
  (`SkillMode` Code), and questions it has no word for: what Lingyang's floor is a part of, a place turned by the slope a trace met
  (Phoebe), and a tag that is a summon's (Baizhi, Yinlin, Phrolova's Hecate)
- `picks` takes a counter no event has set yet at its class default, so it takes an ability to be made anew at each cast. That is inferred:
  Cartethyia's sword count is never cleared by her ability, and neither the assets nor the decompiled code name an instancing policy
- a hit without a press that nothing can set off is not written. one that something names, and how is not read, is, with why in its `playedBy`:
  `calcdata actions --gaps [--build beta]` lists them (Baizhi, Ciaccona's Burst, Phrolova's Burst, Shorekeeper)
- what `ends` has by a passive that only the server runs and nothing found gives (`server` is `open`) the generator leaves out: so far Hsin's 1311400025 ([kits.md](kits.md) # open), and a
  buff that only the rule gives (Hiyuki's 1108501406, which would take her Frostheart a second time in one cast). Hsin's other
  `open` passives are the kit's by its text, so a take by one of them would be left out too
- two rows that a weapon's bullet gives are in no file: 110058107 (Hundredfold Artifice) and 110048131 (Self No More), on the enemy. a weapon's row fires the
  bullet, and the export of the weapons does not follow a bullet to what it gives. their numbers stay by hand. `kitbuild <build> weapons` has to
  read those bullets from the game's files and add what they give, and then the `gear` writer runs
- nobody writes `data/gear/weapons.json` until the weapons' effects are generated: the exporter now writes every row of a weapon whole, and
  `tests/rows.rs` fails where an effect by hand writes a stat its file has. the exporter's `weapons` writer runs only where it is named, `gear` leaves it out
- by hand with no source: the base of a Tune Break, and the most Off-Tune an enemy holds (`docs/engine/data.md` # levels). the config tables were searched for the
  first one's bytes, and what was opened of the hits are ids and one motion value (`db_property`, `db_damage`, `db_creature_gen_group`, `db_function`). still
  to look at: the hits in `db_blueprint`, `db_cook`, `db_cycle_tower`, `db_drop`, `db_exchangereward`, `db_quest` and `db_subtitle_text`, the files that
  sort before `db_adventure_detect` (capitals first), whose result was lost, and those left out for their size (`db_level_entity`,
  `db_entity_skill_preload`, `db_bullet_preload`, `db_EntityVoxelInfo`, `db_ui_prefabRichTextData`)

## Engine
- a summon is cast on the frame the press before it is cut into the press past it, and only that one is asked what the press before refuses. so
  a summon behind a Liberation comes out while the camera still refuses the echo key (`blocks.echo`) where the press past it is let out sooner
- a button set to repeat (`holdRepeats`) that is held into the end of a cooldown comes out on its frame in the game, and `INPUT_PRECISION`
  after in the engine: only Waybreaker's Charged Round and Lucielle's held Rod Technique, in no rotation
- where a transform cast in the air leaves its owner is in `data/gear/` (`rise`, `fall`, `bound`, `touches`, `inAir`) and read by nothing: `echo_cast` in `src/gear.rs` ends all of them on the ground
- an echo skill that has the tag 切人强制地面寻点 (Phrolova's phantom) does not say so in `gear/`: no loadout has it
- `inputcheck.py` reads neither `stacks` nor `hold`, so it lists Sanhua's held presses as asking less than the game
- the timing change and the sleeping buffs each cost about a percent of processor cycles, measured on a busy machine:
  race them again on a quiet one ([engine/speed.md](engine/speed.md))
- whether the input gives another press that would come out (`Fight::misfires`) is asked as a quiet stretch begins and taken for all of it, though
  the press before lets that one out from some frame on (`Press::opens_to`). asked for each frame a buffered or a held press might come out
  on another one. what that moves was not measured
- the statuses' late period: a changed period (Phoebe's on Spectro Frazzle, Cartethyia's on Aero Erosion) counts at once in the engine, and one
  beat later in the client's own timer. whether the server's is late too is not known ([kits.md](kits.md) # statuses)
- two things of the statuses that only the server's handlers decide, so open until those can be seen: whether stacks of Glacio Chafe laid
  together deal once each, and what a Fusion Burst that is full within its cooldown does (kits.md # statuses, how each is taken now)
- `SHIMMER`'s 9s, and `EMBER`'s cap and tick, are still typed by hand in `mechanics.rs`, where the other statuses take theirs from `STATUSES`
- a task of its own: a row with `keepsTime` keeps its time when it is given again, and the engine starts every effect's again. 37 rows of
  `data/buffs/` have it, and the engine's source names 16 of them

## Housekeeping
- for when `picks.rs` is opened for the folder move: the bits of the asks that are so are folded by hand in `stretches` (273 to 276), `button` (315 to 318 and 335 to 338) and
  `charging` (885 to 887), which one `Buttons::bits(is)` can say, and the `same` closure of `reads` (712) is `view.after == m.last_press`, as `Press` is equal by its address. on the
  tables before those it counted +0.22% in one build and -0.11% in another, none of it on its own lines: count it again there
- the tests agents run again and again: have them streamlined
- docs written before the rule against data tables and version-bound values still hold some: move those to the tool
  and command that exports them
- what `kits` prints of an effect leaves some of its fields out: `slots` (`site/kits.rs`) and `fields` (`site/effects.rs`) both lack
  `at_full`, `at_lapse`, `at_loss`, `asks_given`, `replaces` and `spills`, and `slots` also `sleeps`. so `tools/generated.py compare`
  and `pieces` see no difference there. filling them in is a step of its own, as it may show differences that are real. taking
  `Effect` apart without `..` there has the compiler name the next one left out

## Waiting on something outside the repo
- the data is one game version behind the newest export
- a recording or the server would settle: what a swap does during a time stop, and whether the live build lifts a
  character off the ground by the same rule as the beta build the native code was read in. The kit rows that need
  one are in [kits.md](kits.md) # gaps. no longer waiting: an agent may test them in the game on the data export's server

## How this work is run
- the main chat coordinates and agents code, each in a private copy; an agent hands back a report and lands only once the main chat has
  accepted it. Before each commit the main chat checks that the changed files match the report, that the diff names no private repository, and
  the formatting of `engine/`
- a change is measured on the teams it can move, and the main chat measures a landing with `--teams all --states four`
  ([overview.md](engine/overview.md) # commands). The cpu line of such a run and `--count` are the speed checks: no separate speed race while they stay within bounds
- what is correct to the game but changes how teams play goes in as a cargo feature, off by default
- nothing that reads game files runs beside another such run, and the disk stays under 80% active time

## Decided by the owner, to be written where each belongs
- no filler options for rotations until how teams play and choose among several rotations is reworked. A re-tune replaces an old rotation in
  place
- no hand-written frame override feeds `data/`: what the game cannot say is written in the kit code, with its line in [kits.md](kits.md) # gaps
- Waybreaker's kit takes whatever the export gives: its old hand-written kit is unverified
- Aalto's Mist shots are left for last
- a press that can never happen needs no row; summoned and off-field actions that can be triggered keep theirs. What to avoid is a row only an
  event has
- a rotation that asks for a press the game would not allow stops the fight, or fails at compile time; the branches that can be made are made
- the engine's states are the game's own tags, under the game's names, and what refuses or allows a press is the game's handler for that tag, translated: no window or block written from a tag's name or from a number measured by hand. Our own code translates the client's handlers and reads the export; what is custom goes as the export and a handler replace it. The input tags, the dodges, the lockout, the jump and the glide are so now ([transitions.md](engine/transitions.md)).
- open: whether `llm` is squashed as it merges into `main`, or regrouped into a few commits by topic before

## Taken while the owner was away, each by the game's data against the kit
The owner may still object: Yinlin's Raging Storm Energy removed, Hsin's Concerto gain only on her two Liberations, Mortefi's Burning Rhapsody
at the game's frame, Luuk's mid-air count, Qiuyuan's Flowing Panacea, Lucy's SQL hit frames.

## Left by the generator work
- for the export: a release polled in an ability's tick is missing for six Chisa skills and one of Lucy's; three Lingyang skills sum two rows
  that exclude each other; one Taoqi row has no gains; one Lucy tag has no entry
- generator causes still open: fields that live inside a press, plays handed on by a check, mirrored montages, Calcharo's shadow casts and
  kept chains, Zhezhi's "which montage", the place among others for Aero Rover and Lynae
- what a kit still adds to a press that is otherwise whole, and the data has, by the word it wants (`python -I tools/generated.py gives list` has the
  row and the moment of each):
  - a status that hangs on what has no word yet, or whose row nothing gives in the data: Spectro Rover's resonant forms (`AM_Skill02_SP`, `AM_Burst_SP` are
    picked by a quest item, and the plain play by nothing), Phoebe's 1506300030, Hsin's 13111301 and Formshift, Xuanling's Feather Release, a
    passive that answers a side's hit (Denia's Erosion Field) or counts them by victim (Qingxiao's 1413700201)
  - a heal of the play (`heals`), by hand as `own(&HEALS)`: Cantarella, Shorekeeper, Mornye, Lucielle, Verina, Baizhi, both Rovers, Danjin and others
  - a bar that a row gains which is given at a frame or on a hit (Baizhi's 1103200005, Calcharo's 1301900003, Hsin's 1311001002, Ciaccona's
    1407900000), or that is under a state (`gainsIf`: Carlotta's 11070000104, Zani's 1507001018, Rebecca's 1308101008)
  - the stacks a row starts with (`starts`): Yinlin's 1302121031, Zhezhi's 1105040011, Hsin's 1311001102, Xiangli Yao's 1305061100, Cantarella's
    1607301308
  - an effect that stands for rows of two moments ("its rows come at different times"): Iuno's Full Moon Domain, Roccia's Beyond Imagination, Lucy's
    Outdated Hallucination, Qingxiao's Resonant Chime, Ciaccona's Solo Concert
  - a row that a worn row or passive answers the cast of a skill with: Mortefi's 1204100004, Roccia's 1606009907, Zhezhi's 1105001033, Hsin's
    1311400010, Xuanling's 1610005002, Camellya's 1603600105, Lupa's 12079000140. with the hand's give gone nothing gives it
  - a state given by hand in one place is made in none of the others: Qingxiao's Sword Flight (14130020) waits on her air dodge, Cantarella's Mirage
    on S3's Liberation
  - Anna's 526680885 and -1922072519 start while the window is open: joined as `own` the presses they open are not made and the build fails
- tried without the kit's own give, and nothing came in its place, the cause not found: Lily's Cradle Lullaby (1512800101, still told as given by
  hand) and Waybreaker's Annihilation Mode (71010048) at Resonance Deploy. the same with Tidal Surge's takes of Cantarella's 1607101001 and 1607101002

## Not run since many result-moving changes
The browser check of the WASM, `npm run precompute`, `--profile solve --test every`, the `checked` profile, and the measure in the real tree
after the generator commit that made Lucy's and Chisa's presses.
