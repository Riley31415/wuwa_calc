# rotations
Rotation markers, Intro chains, a loadout's rotation options, and what a press may follow and where it may stand. How a
press's conditions and `inputPriority` are declared is `docs/resonators.md` # presses; its written timing is
`docs/transitions.md` # cuts.

# writing a rotation
- `ResonanceMode` on a loadout's `mode` is only for a stance a build *commits to* with no cast entering it
  (Hsin's Flare/Unison, Lucilla's Echo/Chafe, Denia's, Aemeath's) — it stands from combat start. a stance
  a cast actually enters is an ordinary Buff that cast grants and the opposite cast revokes (Phoebe's
  Absolution/Confession), so she is in neither until it lands, opening visit included
- slot 1 of a team leads, so its loadout must declare a `SWAPIN` chain or the team is unplayable; writing
  `SWAPIN,` immediately before the Intro shares the whole body with no second copy. like Intros, a rotation
  may write one SWAPIN chain per press a swap-in can open on (`SWAPIN, BA23..., Outro, SWAPIN, CurtainCall,
  ..., Outro`): an arrival with no Intro picks its `Input.SwapIn` press and plays the chain opening on
  that press, throwing where none does (a lone chain stands, its first press checked as it is cast)
- a member swapped back into while their last move still plays gets no swap-in (`docs/transitions.md` # dodges and
  swaps). their chain is, in order (`chainOverriding()`, fight.ts): the one opening on `CONTINUE` (`SWAPIN,
  CONTINUE.hit(3), BA1, ..., Outro`; only right after a SWAPIN), one opening on a press no swap-in gives (Lily's
  `SWAPIN, WakeUpPhantasm`), the one their swap-in would have picked, any other; past `CONTINUE`, only where its first
  press is valid at that moment
- an Intro chain opens on the kit's own Intro, or every Intro it could open on written back to back
  (`Intro, EIntro, ..., Outro`), each cut alike (`Intro.cancel(), EIntro.cancel()`); an Intro written
  further in is another place the chain starts — an arrival starts on the Intro it casts and
  passes every other one it reaches by. It closes on the one Outro that section really leaves on
  (`OutroUnison` where the visit lands Unison, else `Outro`): two in a row throws; a written Outro that
  isn't valid gives way to the kit's Outro that is (`unisonOutro()`'s is valid while UNISON is held, one
  `inputPriority` above the plain one), else plays and warns like any press. Every resonator's Outro input also
  holds `SWAP` (-1), valid below a full Concerto where none of its own Outros is: a marker that leaves either way
  resolves to `pickInput(currentMember(), Input.SwapOut)` (Havoc Rover's `OutroOrSwap`). An Outro short of its Concerto first
  waits for its owner's hits still to land, cast as the one that fills it lands; never filled, it warns.
  The Intro an arrival casts is the highest-`inputPriority` one of the Resonator's `actions` on `Input.Intro`
  whose conditions hold; the first listed where none does. A dodge, jump or Tune Break is picked the same
  way on its input, after the press it cuts, the defaults included. A pick takes the highest valid press with a cooldown charge, else the
  valid one waiting on its cooldown. The
  arrival plays the chain listing the Intro it casts, and throws where none does: a rotation
  may give each Intro a chain of its own or list several in one, but never one in two chains of a
  kind. `.firstIntro()` (the first arrival), `.inFirstSlot()` / `.inLastSlot()` (a team position),
  `.previsit()` (the pre-visit) and `.firstPrevisit()` (the first pre-visit) on an Intro open
  the special chains, each Intro of a run marked alike (`Intro.inLastSlot().mashCancel()`); a
  first-arrival or position chain stands in only for the Intros it lists

# several rotations on one loadout
- `rotation` takes one `Rotation`, a list of them, or either per sequence (`{ 0: [A, B], 3: [C, A] }`). a level's
  entry replaces the lower one whole: a rotation that should stay on offer is listed again. two ways of playing one
  build are two rotations of one loadout, never two loadouts
- the optimizer picks one per team (`searchGear` in `src/solve/solver.ts`): each combination of the members' options is
  scored on the best gear of its own, and the winner fills everyone's Energy bar first, then has the most DPS (damage per
  rotation only favours the longer one). the first combination tries all gear; the others try what came within
  `GEAR_MARGIN` on it, more only until everyone's Energy fills, and stop once `ROTATION_MARGIN` behind
- an option that throws or has no chain for its slot is skipped in that team, so an option may be written for some teams
  only. one that can throw needs a sibling that never does (Lucielle's S3 opener beside her base rotation)
- a compared row on other sequences than the team's own searches again at them, on the team's own weapons; every other
  row keeps the team's pick
- order matters to links alone: a saved one stores the index, so a new option goes last
- `retired: [id]` on a loadout lists the ids of loadouts merged into it: links saved with them still open its teams

# chains and positions
the chain (`after`, `notAfter`) and the stand (`castPosition`) are the condition fields read first. OFF_FIELD presses
neither check nor count
- `after(X, ...)` — the press directly follows one of these: its owner's last own press this
  visit, any form of it (cuts, swap forms); DODGE/JUMP stand for any press of that cast. left out, it
  follows anything (a Basic 1). read them off the kit text: stage n follows n−1, plus whatever the text
  leads into it ("follow up with Basic Attack to start the cycle from Stage 2"); a dodge counter follows SUCCESSFUL_DODGE unwritten (`docs/resonators.md` # presses), which nothing inserts: a rotation writes it right before the counter.
- `notAfter(X, ...)` — the press may *not* directly follow these, read the same way, only where no other
  press takes its button there (a string needs none). it reads what the
  press follows: the last press, or what an effect stood in for it (`chainAs()`)
- an effect setting up the next press ("the next mid-air Basic Attack starts at stage 2", a string carried
  through a dodge) stands a press in for the one being cast, which the chain then never sees: `chainAs(MA1)`, or
  `chainAs(previousPress())` on the dodge's cast — never a later stage listing `DODGE` in its `after()`. a
  summon echo (`keepsChain`) leaves the press before it standing; arriving clears it. a window lasting past the
  next press (Suoming's Engraved Heart) is the window's buff (`holds`), not a chain. the auto Tune Break stands
  itself in (`chainAs(TUNE_BREAK)`): a press the text says follows a Tune Break lists `TUNE_BREAK`. a press the
  text says follows a dodge as such (Brant's mid-air Stage 3) lists `DODGE`
- `castPosition: Position.Grounded`/`Midair`, and `endPosition` (`Position.Grounded`/`Midair`): mid-air presses need
  `midair()`, a plunge lands GROUNDED, a jump lifts to MIDAIR and only from the ground
  (`docs/transitions.md` # jumps and the glide), dodges change nothing; a stand only where
  the text restricts a press. a press cut within 6f (an insta cut, a mash at 6) leaves them where they stood, a jump aside. an Intro ends grounded: write `endPosition: Position.Midair` where its text leaves them in the air
- 18f (`DESPAWN_TIME`) past its last press a resonator off field despawns. an Intro into one still standing keeps
  their position, as does a swap back into one; a despawned one takes the outgoing one's (the fight's first actor and
  START: GROUNDED). a despawned one's arrival with no Intro (SWAPIN, START) opens on the kit's press on `Input.SwapIn` that is valid there, its `after()`/`notAfter()` reading
  true and the rest of its conditions as written, the same on arrival as anywhere, the highest `inputPriority`
  on `Input.SwapIn` first. the swap-in press is a copy of the press it opens on, listed in `actions` beside
  it; the rotation still writes the plain press (`BA2`, `BA2.insta()`). which press that is differs by kit
  (often Basic 2 or 3, not Basic 1) and by ground, air and state: `docs/resonators.md` # swap-ins
- the fight opens neutral (no swap, nothing playing): the first press of the first list it plays (the first START
  section, else the leader's opener; never an Intro) is skipped, a group's first member alone (a lone press's
  following press too, `X.commit(0, DODGE)`), where the press after it is valid with nothing before it (grounded); that press opens the
  fight with no swap-in check. `X.noskip()` (after any timing) keeps it
