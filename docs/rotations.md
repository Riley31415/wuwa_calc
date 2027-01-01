# rotations
Rotation markers, Intro chains, a loadout's rotation options, and what a press may follow and where it may stand. How a
press's conditions and `input_priority` are declared is `docs/resonators.md` # presses; its written timing is
`docs/engine/transitions.md` # cuts. The names are those of `engine/src/engine/rotation.rs`.

# writing a rotation
a rotation is `rotation![...]`: presses, a press with a timing (`BA3.commit(0)`), markers (`DODGE`, `JUMP`, `SWAP`, `SWAP_IN`),
and a `Group` of stages (`const MA123: Group = Group(&[&MA1, &MA2, &MA3])`), whose cut goes on its last press. shared
stretches are `Vec<Word>`s joined with `.concat()`

- `mode` on a loadout is only for a stance a build *commits to* with no cast entering it
  (Hsin's Flare/Unison, Lucilla's Echo/Chafe, Denia's, Aemeath's): it stands from combat start. a stance
  a cast actually enters is an ordinary buff that cast grants and the opposite cast revokes (Phoebe's
  Absolution/Confession), so she is in neither until it lands, opening visit included
- slot 1 of a team leads, so its loadout must have a `SWAP_IN` chain or the team is unplayable (`playable()`); writing
  `SWAP_IN,` immediately before the Intro shares the whole body with no second copy. like Intros, a rotation
  may write one `SWAP_IN` chain per press a swap-in can open on (`SWAP_IN, BA2, ..., OUTRO, SWAP_IN, CURTAIN_CALL,
  ..., OUTRO`): an arrival with no Intro picks its `Input::SwapIn` press and plays the chain opening on
  that press, stopping the fight where none does (a lone chain stands, its first press checked as it is cast).
  `SWAP_IN_OPENER` is for the first time they come in, with a `SWAP_IN` chain beside it where somebody may swap back
  into them: Lucielle's S3 opener rests on a buff the game gives once a fight. `START` and `START_LAST` are for what is
  pressed before the first visit, up to a `SWAP` (by anybody, or by the last slot in place of that)
- a member swapped back into while their last move still plays gets no swap-in (`docs/engine/transitions.md` # dodges and
  swaps). their chain is, of those whose first press is valid at that moment (`over_last_press()`): the one opening on a press
  no swap-in gives (Lily's `SWAP_IN, WAKE_UP_PHANTASM`), the one their swap-in would have picked, any other
- an Intro chain opens on the kit's own Intro, or every Intro it could open on written back to back
  (`INTRO, ENHANCED_INTRO, ..., OUTRO`), each cut alike; an Intro written
  further in is another place the chain starts: an arrival starts on the Intro it casts and
  passes every other one it reaches by. it closes on the one Outro or `SWAP` that section really leaves on. a written Outro
  that isn't valid gives way to the kit's Outro that is (`outro_there()`: a Unison one is valid while `UNISON` is held, one
  `input_priority` above the plain one). `SWAP` (-1) is on every resonator's Outro input, valid below a full Concerto. an Outro
  short of its Concerto waits for its owner's hits still to land, cast as the one that fills it lands; never filled, the fight
  stops
- the Intro an arrival casts is the highest-`input_priority` one its rotation lists whose conditions hold, else the first of
  the kit's that does. a dodge, jump or Tune Break is picked the same
  way on its input, after the press it cuts, the defaults included. a pick takes the highest valid press with a cooldown
  charge, else the valid one waiting on its cooldown. the
  arrival plays the chain listing the Intro it casts, and the fight stops where none does: a rotation
  may give each Intro a chain of its own or list several in one, but never one in two chains of a
  kind. `.first_intro()` (the first arrival), `.in_last_slot()` (a team position),
  `.previsit()` (the pre-visit) and `.first_previsit()` (the first pre-visit) on an Intro open
  the special chains; a first-arrival or position chain stands in only for the Intros it lists
- a team led by the only member with a `.previsit()` is refused: nobody ahead of them hands over to it
- `X.wait_for(...)`: # waiting for something
- `.every_other()` plays a press every other time its step is reached
- a press that commits its last hit long before it lets the next one out has an idle tail. a `DODGE` behind it cuts that: a plain dodge
  outranks most Skills and Basics, and hands over at its own window (Xiangli Yao's Law of Reigns into Impale). it gains nothing where the
  next press waits on its cooldown anyway

# waiting for something
`X.wait_for(...)` has the player see something before they press X, where the game would let them press it sooner:
`YO_ITS_BIG_BOOMIN_TIME.wait_for(full(Forte2).named("Hot Hand"))`. how the wait goes, and the frames the player takes on
top, is `docs/engine/transitions.md` # written waits. a cooldown of X's own is waited out unwritten. one the game keeps as a
state, with a plain press that comes out meanwhile, is not: it is written (`SCARLET_CODA.wait_for(gone(&CODA_SPENT))`)

| written | seen |
| --- | --- |
| `full(Forte2)` | the bar at its cap. a bar of their own or off-tune, never Energy: no fight knows it |
| `at_least(Forte1, 50.0)`, `at_most(...)` | the bar at that or past it |
| `held(&X)`, `gone(&X)` | the buff on them, the team or the enemy, or on none of those |
| `back(&X)` | a charge of that press ready |

- the log names the wait by the bar, the buff or the press; `.named("...")` names it another way
- on a `Group` it goes on the first press. of Intros written back to back, one with none has that of the first
- a wait is the player's choice, so it is in the rotation: never in a press's conditions or a kit's hook

# several rotations on one loadout
- `rotations: |sequence| vec![...]` gives every rotation there is to pick from at a sequence, none where it can't be played
  there. two ways of playing one build are two rotations of one loadout, never two loadouts
- the solver picks one per team (`Search::best_gear()` in `solve/search.rs`): each combination of the members' options is
  scored on the best gear of its own, and the winner fills everyone's Energy bar first, then has the most DPS, as gear does
  (damage only favours the longer fight). every combination tries gear in the order it ranked on the first, skips
  what is predicted to trail (`docs/engine/search.md` # rotations after the first)
- an option that stops the fight or has no chain for its slot is skipped in that team, so an option may be written for some
  teams only. one that can stop it needs a sibling that never does
- a compared row on other sequences than the team's own searches again at them, on the team's own weapons; every other
  row keeps the team's pick
- order matters to links alone: a saved one stores the index, so a new option goes last
- `RETIRED` in `web/src/game/looks.ts` has the ids of loadouts merged into another: links saved with them still open its teams

# chains and positions
the chain (`after`) and the stand (`cast_position`) are the condition fields read first. presses played beside the fight
neither check nor count
- `after: &[&X, ...]`: the press directly follows one of these, its owner's last own press this
  visit, any form of it (cuts, swap forms); `after_casts` stands for any press of those casts, and `&GROUND_DODGE` for any
  plain grounded dodge. left out, it follows anything (a Basic 1). read them off the kit text: stage n follows n−1, plus
  whatever the text leads into it ("follow up with Basic Attack to start the cycle from Stage 2"); a dodge counter follows a
  perfect dodge unwritten (`docs/resonators.md` # presses), which nothing inserts: a rotation writes it right before the
  counter
- what a press with no hits of its own begins by itself is not written (Aemeath's charged heavies, Zani's Targeted Action, Baizhi's swap-in):
  the press before it is. its timing is when the button is let go, and with none it is a tap. to hold a charge to its end, or to give the
  press begun a timing of its own, write that press behind it: `CHARGE, AEMEATH_CHARGED_II.insta()`
- a press that hits while its button is held goes on to what is written: the press it begins as the button is let go
  (`WOVEN_FAIRYTALE.hit(1), FAIRYTALES_FINALE`), or another, pressed with the button still down (Suisui's Heavy into a Skill). what
  the same skill goes over to is written alike: `<press>_LET_GO` as the button is let go, so its frame is the timing of the press before
  it (`ASHFALL_BARRAGE_SUSTAINED_FIRE.hit(3), ASHFALL_BARRAGE_LET_GO`), and `<press>_HELD`, or the montage's own name, on the frame the
  game asks whether the button is still down (`HA, WINDBORNE_STRIKE`). without it behind, the button is let go by then
- an effect setting up the next press ("the next mid-air Basic Attack starts at stage 2", a string carried
  through a dodge) stands a press in for the one being cast, which the chain then never sees: `f.chain_as(MA1.press())`, or
  the last press (`f.me().last_press`) on the dodge's cast, never a later stage listing the dodge in its `after`. a
  summon echo (`keeps_chain`) leaves the press before it standing; arriving clears it. a window lasting past the
  next press (Iuno's Closing Refrain) is the window's buff (`holds`), not a chain. the auto Tune Break stands
  itself in: a press the text says follows a Tune Break lists `&TUNE_BREAK`. a press the
  text says follows a dodge as such (Brant's mid-air Stage 3) lists the dodge
- `cast_position` (`Grounded`/`Midair`): mid-air presses need the air, and a jump is made only from the ground
  (`docs/engine/transitions.md` # jumps and the glide); a stand where the resonator's input blueprint asks for one
  (`docs/extract/inputs.md`), which the text often leaves out. where a press leaves them is not written: it is what its
  play says of the frame it is cut on (`docs/engine/transitions.md` # where a press leaves them), so a move still in the
  air needs no `JUMP` behind it before a plunge. `end_position` is only for a play the data has no stand of
- a swap back into one still on the field keeps their position; how one who has left stands as they come in is in
  `docs/engine/transitions.md` # where a press leaves them (the fight's first actor and `START`: grounded). one who may
  come in either way has a `SWAP_IN` chain for each (`SWAP_IN, PLUNGE, SWAP_IN, BA1, ...`: in the air they plunge, then play
  the next chain). their arrival with no Intro opens on the kit's press on
  `Input::SwapIn` that is valid there, its `after` reading
  true and the rest of its conditions as written, the highest `input_priority` first. the swap-in press is a form of the press
  it opens on; the rotation still writes the plain press (`BA2`, `BA2.insta()`). which press
  that is differs by kit (often Basic 2 or 3, not Basic 1) and by ground, air and state: `docs/resonators.md` # swap-ins
- the fight opens neutral (no swap, nothing playing): the first press of the first list it plays (the first `START`
  section, else the leader's opener; never an Intro) is skipped, a group's first member alone (what goes with a lone press too,
  `X.commit(0).then(DODGE)`), where the press after it is valid with nothing before it (grounded); that press opens the
  fight with no swap-in check. `X.no_skip()` keeps it

# teams
`engine/src/resonators/teams.rs` lists them, a slot each: a bare name is the main DPS, `[A, B]` a team for each, and
`[A, ..]` every interchangeable support besides, which the site hides until asked for. a new loadout goes in `LOADOUTS` too
(`resonators/mod.rs`)
