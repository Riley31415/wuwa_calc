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
  the game's with no kit effect joined to it. `python -I extract/engine/generated.py count` says which, by kit
- kit against game, found and not yet settled: what Camellya's Perennial takes and gives, the Concerto of Aalto's
  Flower in the Mist at its cast, Sanhua's S5 ice burst, the talent of Denia's Final Act in Breakdown Form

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
- a held press of a hand-written kit still comes out after the usual hold and not its role's own `holdAfter`. A kit gets
  its own as it moves to `presses!`, which can move its teams
- a generated `hold` is the least a charge's zone needs. Its end is not checked: a button let go too late counts as on time
- `inputcheck.py` reads neither `stacks` nor `hold`, so it lists Sanhua's held presses as asking less than the game
- the cooldown rule adds the input precision alone for a held input; `wait_for` adds the hold buffer too. Making them
  agree moves teams, so it is a decision before it is a change
- the timing change and the sleeping buffs each cost about a percent of processor cycles, measured on a busy machine:
  race them again on a quiet one ([engine/speed.md](engine/speed.md))

## Housekeeping
- the tests agents run again and again: have them streamlined
- docs written before the rule against data tables and version-bound values still hold some: move those to the tool
  and command that exports them

## Waiting on something outside the repo
- the Waybreaker: the live build's export has no kit, frames or buffs for it, so its kit stays by hand and unverified
- the data is one game version behind the newest export
- a recording or the server would settle: what a swap does during a time stop, and whether the live build lifts a
  character off the ground by the same rule as the beta build the native code was read in. The kit rows that need
  one are in [kits.md](kits.md) # gaps
