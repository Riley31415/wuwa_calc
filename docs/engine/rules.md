# rules
Which rules of the game are written but not played, and what each rule that is played is worth. How each works is
`docs/engine/fight.md` and `docs/engine/transitions.md`; what is not modelled at all is `docs/kits.md` # not modelled.

# what is switched off
rules of the game that are written but off: each has a switch in `rules`, in `engine/src/engine/mod.rs`. switching them
off changed no result in the best builds of every team at S0R1 and S6R5 (2,661) and picked no other build:

| switch | the rule |
| --- | --- |
| `STAMINA` | the stamina bar (`engine/stamina.rs`), with every cost, gain and drain a kit or `extract/data/` has |
| `SWAP_COOLDOWN` | nobody is swapped back to within 60 frames of leaving, unless their Intro was the last press they made |
| `FADE` | whoever leaves with a move still playing stays there 18 frames longer (`DESPAWN_TIME`) |

- nothing waits by a rule of its own: every press is held until it is valid, an Outro for its bar like any other
  (`Wait Outro - ...` in the log), and a swap's 10 frames of input are part of the press it cuts
  (`docs/engine/transitions.md` # swaps)
- in 4,200 random fights, `FADE` refuses one that plays without it and the others change none
- a kit writes its stamina as it always did: it does nothing until the switch is on
- a switch is a constant, so a rule that is off costs no time. turning one on solves every team again
  (`docs/engine/precompute.md` # kept solves), and its cost in time has not been measured

# what each rule is worth
what a team's DPS moves by with one rule taken out, over the best builds of the teams on the site (752): the change one
build in a hundred exceeds, then the largest. nothing left stays under 1% for all of them.

| rule | 1 in 100 | largest |
| --- | --- | --- |
| a press is mashed rather than timed | 1.0% | 2.0% |
| a press on cooldown is mashed until it is back | 0.8% | 1.5% |
| a hold takes longer than a tap | 1.3% | 1.8% |
| an Outro's buff starts a few frames into the swap | 1.3% | 2.1% |
| a summon gives way at once to a press that stops time | 1.0% | 4.2% |
| BreakPoint frames | 0.3% | 3.3% |
| a field's ticks are held by another's motion stop | 0.8% | 2.2% |
| blocks on input, dodge and morph | 2.4% | 4.3% |
| when to Tune Break is planned ahead (`solve/breakplan.rs`) | 2.1% | 5.4% |
| whoever has the field lets Hecate's attacks finish before Phrolova ends them | 4.9% | 8.1% |
| hits take time to travel | 8.9% | 10.8% |
| motion stops | 9.4% | 11.1% |
| each kind of block has its own frame | 7.1% | 10.0% |
| each hit lands on its own frame, not all on one | | 26% |

- a timestop is worth 44%, and a hit that a cut loses 15%
- ignoring where a press can be made from (ground or air) changes almost nothing, but 880 of the 2,661 rotations are
  then refused
- no command measures these again: a figure is as old as the kits it was taken with
