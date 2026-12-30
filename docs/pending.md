# Pending

What is open while the kits move from hand-written files to presses and buffs made from the game's data. Temporary: a
line goes when its task is done, and the doc goes with its last line. A lasting fact a task finds out goes in the doc
for its area, not here; a kit's unconfirmed numbers stay in [kits.md](kits.md) # gaps.

## Next
- move every other kit onto generated presses. Each kit is compared press by press before and after (the `kits`
  command prints every field as the engine has it), and no solve may move but for a named fix. Several agents can do
  this at once, a kit each, once the generator no longer changes under them
- where a press ends, in the air or on the ground: the data and the kits still disagree on a number of presses. Each is
  settled against the game as its kit moves, as a measured step of its own
- what stops most presses now is kit-side: a state the kit asks that the game does not (or the reverse), and a tag of
  the game's with no kit effect joined to it. `python tools/generated.py count` says which, by kit
- kit against game, found and not yet settled: what Camellya's Perennial takes and gives, the Concerto of Aalto's
  Flower in the Mist at its cast, Sanhua's S5 ice burst, the talent of Denia's Final Act in Breakdown Form

- a hand-written press a fix now frees, each a step of its own: Lupa's Firestrike and Wolf's Claw, Cartethyia's Tempest Heavy 2, Verina's
  mid-air Basics and Starflowers and Brant's mid-air chain (a tag the game counts can be joined); Changli's Heavy, her Charge out of a
  jump and her mid-air held Heavy, with the bullets of hers the data now has; Suoming's Whirling Thunder 1 and 2 with their holds and the
  held Unfurled Canopy 3; `in_window: true` said by hand in Encore, Spectro Rover and Jiyan; Jianxin's `bullets` on Chi Counter
- Jiyan's Intro ends in the air by the data and on the ground in the kit: with the air end his rotation stops, and where he stands as the
  next press comes on is not read
- Jinhsi's Overflowing Radiance, cast on the ground and played past the frame she leaves it, ends in the air; the kit keeps the stand it was
  cast from. right for every rotation there is, which cut it before that or cast it in the air. an end by the frame of the cut
  needs a word in the engine
- Lucielle: the Liberation asks 4 Heartforge in the kit and full Energy alone in the game (`BP_Input_Luxier`); after Wave Chaser 3 the game
  gives a skill of its own, the same in all that is read; Moby Jr.'s Shock has a loop the kit lacks
- Verina's mid-air swap-in is a skill of its own in the game, stronger with Forte

## The generator's (engine/build/)
what the movers' reports list and is not fixed. in brackets the report and its number
- a tag held for part of a play is judged only as the window opens, or not at all "from that frame on" (k1 8, k3 k)
- a state that lasts until she lands has no word, and `never` on its tag also takes the form the skill's own play gives (k1 9)
- handles that say less than the name in the kit, or belong to another press (k1 10, k2 7, k4 13)
- a bar the kit renames to `None` can't be said by a join (k2 4)
- a chain's gains at the cast come from its first play alone (k2 6)
- another input's form of a press (`presses::X_HOLD`) can't be built on, so one wrong field means writing all of it (k2 12)
- a condition is left out as settled by a press above even where that one has a cooldown (k3 c)
- a skill's ways on the ground and in the air are merged though their montages differ (k3 d)
- two joins of one meaning leave the lower press out of reach, and it is dropped (k3 m)
- an `end_position` is of the whole play, also for a press cut before it leaves the ground (k4 5)
- a montage that asks a tag of its own skill, or of the one before, is parted into ways that are not there (k4 7)
- an effect whose `rows` hold a tag that is also a skill's own is read as a state behind that skill (k4 8)
- a start, a loop and an end are one whole play, and a skill that casts another is not followed (k4 10)
- several tags for thresholds of one bar part a press into ways, one of which can never come out (k4 11)
- the montage without the hit is taken for a skill that has both, and a stronger form comes without `form_of` (k4 12)
- a branch whose skill has no play or no handle in the data is passed over without a word, and does not bar what stands below it. making
  all of them bar took the wholeness of presses it says nothing about, so it wants the branches told apart first (found with k1 3)

## The exporter's (the export tools)
- an ability that plays one montage or another in turns and ends its skill by a delay (`GA_Common_AirShot`): neither is read (k4 9)
- a count given by an ability's code is not known (k3 e)
- a summon's montages are filed under the resonator (k3 g)
- a mid-air way whose default montage is filed as a ground way, so that a stance or a play with no hit is taken (k3 h)
- a buff given at the cast is taken for given whoever may give it (k3 i)
- Concerto that a passive gives as a skill is cast is missing (k3 j)
- a Liberation's cost of Energy is missing for some (k4, by kit)
- where a move to the target leaves her in height, for Lucielle's Wave Chasers and Verina's Verdant Growth (k2, ends left)

## Toward the full export
- a wait a player chooses belongs in the rotation: the kits that still wait through a press's own `waits` take
  `wait_for` ([rotations.md](rotations.md) # waiting for something) before their presses are generated
- not generated yet: Tune Breaks, Outros, a field's hits, and which Intro the game
  casts (the ability that listens to the swap-in trigger is not exported)
- damage is still paid from what a kit writes, not from the buff rows' own keys (conversions, amplifies, levels)
- launch frames a kit writes by hand, where a bullet is shot by code the frame export does not follow
- the gear times still by hand, each needing an export path of its own ([echoes.md](echoes.md))
- the cooldown and charge changes the export now writes are read by no engine code yet; rows that take time off a
  running cooldown are not exported at all
- a buff's works-while requirement the engine cannot tie to anything it knows: sequence and inherent unlocks, modes,
  air, combat and near-death states, tags a skill holds ([engine/fight.md](engine/fight.md))

## Exporter gaps
- a notify that moves the character to her target is not followed for height, so the landing frame of an air press
  that has one is unconfirmed; a mech's plunge has no landing frame at all
- a notify state that begins before a montage's first frame is dropped
- some tags the input branches ask for have no giver found: tags picked from a list at run time and tags given to
  another actor were not read
- a branch that only its window opens is refused past the skill's end in the game, and not in the engine

## Engine
- a hold comes out about a frame sooner than the game's, which weighs the time the button was down less the frame's own
  (`CharacterInputComponent.ShouldTriggerHoldEvent`)
- a held press of a hand-written kit still comes out after the usual hold and not its role's own `holdAfter`. A kit gets
  its own as it moves to `presses!`, which can move its teams
- a generated `hold` is the least a charge's zone needs. Its end is not checked: a button let go too late counts as on time
- `inputcheck.py` reads neither `stacks` nor `hold`, so it lists Sanhua's held presses as asking less than the game
- the cooldown rule adds the input precision alone for a held input; `wait_for` adds the hold buffer too. Making them
  agree moves teams, so it is a decision before it is a change
- the timing change and the sleeping buffs each cost about a percent of processor cycles, measured on a busy machine:
  race them again on a quiet one ([engine/speed.md](engine/speed.md))

## Housekeeping
- the data export's writers for this repo (its `calc_export/`) were moved as they were. what follows there: each reads the same tables and
  code again for every resonator, which is most of its time, so they read once; then the writers are ported to C#, one at a time, the Python
  one kept as the reference until the port writes the same bytes for every resonator. the look-ups, the checks and the banner tools stay Python.
  one command for the whole export comes with it
- the tests agents run again and again: have them streamlined
- docs written before the rule against data tables and version-bound values still hold some: move those to the tool
  and command that exports them

## Waiting on something outside the repo
- the Waybreaker: the live build's export has no kit, frames or buffs for it, so its kit stays by hand and unverified
- the data is one game version behind the newest export
- a recording or the server would settle: what a swap does during a time stop, and whether the live build lifts a
  character off the ground by the same rule as the beta build the native code was read in. The kit rows that need
  one are in [kits.md](kits.md) # gaps
