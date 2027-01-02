# rules
Which rules of the game are written but not played, what else is a feature, and what each rule that is played is worth.
How each works is `docs/engine/fight.md` and `docs/engine/transitions.md`; what is not modelled at all is
`docs/kits.md` # not modelled.

# what is switched off
rules of the game that are written but off: each is a feature of `engine/Cargo.toml`, and is played where `default` there
names it or a build asks for it (# switching one). switching them off changed no result in the best builds of every team at S0R1
and S6R5 (2,661) and picked no other build:

| feature | the rule |
| --- | --- |
| `stamina` | the stamina bar (`engine/stamina.rs`), with every cost, gain and drain a kit or `data/` has |
| `swap-cooldown` | nobody is swapped back to within 60 frames of leaving, unless their Intro was the last press they made |
| `refusing-branches` | a branch of a button that gives nothing while it fits shuts what stands below it. not in the figure above: alone it stops rotations (# refusing branches) |
| `held-swap-in` | whoever comes in under another's motion stop is held until it ends. not in the figure above: it moves a few teams (# a held swap-in) |
| `fade` | whoever leaves with a move still playing stays there 18 frames longer (`DESPAWN_TIME`) |

- nothing waits by a rule of its own: every press is held until it is valid, an Outro for its bar like any other
  (`Wait Outro - ...` in the log), and a swap's 10 frames of input are part of the press it cuts
  (`docs/engine/transitions.md` # swaps)
- in 4,200 random fights, `fade` refuses one that plays without it and the others change none
- a kit writes its stamina as it always did: it does nothing until the feature is on

# refusing branches
what `refusing-branches` moves (`python tools/measure.py run --teams all --states four --features refusing-branches`), by the branch that does it. it stays off until the
rotations it stops are written anew, or the bit behind the branch is found to be wrong:
- Aemeath's Basic 1 straight out of Finale (12101202), in all her teams: while Finale's next-attack window is open `BP_Input_Aimisi_2`, 攻击按下, gives
  nothing, as it leaves out Heavenfall Edict's own tag (大招变身, 12101201) but not Finale's. Basic 1 is let go of, once the window is over
- Lucy's Dual Threading (1511315): a held Basic gives nothing in the window unless one of the hacker's skills just played (攻击长按)
- Lupa's Flaming Star 1 behind Foebreaker, with Jingran: a Basic pressed in the air gives nothing but after a perfect dodge or in Foebreaker's own state
- later, not stopped: Baizhi's Basics wait for the window where her companion is not out, and Changli's True Sight: Conquest for the window or the end of what
  plays. both are what the game does. Jingran's held Basic moves both ways, by what plays before it, and was not followed to its branch

# a held swap-in
a motion stop pauses every other resonator, benched ones too, and nothing of coming in lifts it (`TimeController.StopInner`,
`PawnTimeScaleComponent.AddPauseLock`, `RoleTeamComponent.GoBattle`). what `held-swap-in` plays of that:
- the press is taken, as no skill or input asks for the pause, and what the cast itself does comes at once. what stands is
  the member: the animation of that press, so its hits, its end, its own later stops and when the next one comes out of
  it, and their fields and the buffs of theirs that pause
- the first frame runs all the same: a mesh just enabled ticks once at full speed though the scale is 0
  (`UeSkeletalTickManageComponent.EnableFirstFrame`, `ProxyTick`). so a stop that starts on frame 0, as nearly every
  Intro's does, is up at once and lifts the hold (`TimeController.RecoverEntityInner`)
- as their own stop ends with the other's still up they are held again, until that one ends (`TimeController.RemoveLock`,
  `RefreshStopState`): the only way it holds an Intro with a stop of its own
- `Fight::stand_held` puts off what is left of the press on the field as a hold starts
- not played: whoever comes back while a move of theirs is still out was never disabled, so they have no such first frame,
  and a stop on it would wait too. and a button pressed while they are held counts from the end of the hold

on the site's teams it only moves those where Zhezhi leaves for Jinhsi inside the stop of Creation's Zenith, which outlasts that
of Loong's Halo by 3 frames: the rest of the Intro and all behind it come that much later
(`python tools/measure.py run --teams all --states four --features held-swap-in`). every other swap under a standing stop is into an Intro whose own lasts longer

# what is switched on
a feature that `default` names, for what a build may do without:

| feature | what it does |
| --- | --- |
| `break-plan` | when to Tune Break is planned ahead (`solve/breakplan.rs`, `docs/engine/search.md` # Tune Break plans) |

- it is a step of the search and no rule of the game. without it no plan is looked for, and every Tune Break comes out as
  soon as it can, as for a team that has no plan
- it only changes teams with Mornye below S1, the one kit with a `times_breaks_below`. without it, at S0R1 and S6R5, with
  the Matrix and without (3,588 solves, 213 of them with a plan asked for, in 164 teams), 41 solves moved in 37 teams, all
  at S0R1: 40 down, by 1.6% on average and 7.3% at most (Mornye / Anna / Qingxiao), and one up by 1.7% (Mornye / Lynae /
  Lingyang, which picks another build). nothing failed. CPU 83.5 to 80.0 s, one run each on a busy machine

# switching one
- for one build: `--features stamina,fade`, on any cargo command. for the site, the dev server, the precompute and the
  tests at once: its name in `default`, as they all build what that says. a build without one that is there:
  `--no-default-features`, with the others named
- what one is worth: `python tools/measure.py run --base tree --teams <whose> --states <which> --features <rule>`, or
  `--no-default-features` for what is on: no source is edited
- the code asks a feature in one place, `rules` in `engine/src/engine/mod.rs`, which makes a constant of each: a call site
  is a plain `if rules::STAMINA`, so both ways are compiled whichever is built, and a rule that is off leaves no code. its
  numbers (how long a cooldown is) stay constants beside what uses them. a `#[cfg(feature)]` is for what is only wanted in
  one build: with one, the other way is not looked at until someone builds it
- a feature holds for every team. what only some teams use is told as the fight goes: `docs/engine/speed.md` # a team pays
  only for what it uses
- the state of a rule stays in the fight either way (`Fight::stamina`, `Member::swap_ready_at`, `Member::fades`)
- none of them asks for another, and any set may be built together. one that comes to is written so in `Cargo.toml`
  (`b = ["a"]`)
- a new one: its feature, its constant, and its row above
- `python tools/features.py` compiles the engine with each feature turned the other way than `default` has it, and with all of
  them: after a change to one, or to what reads it. not a part of the tests, as each set checks the whole crate again
- cargo keeps the crate as each set has it beside the others in one target folder: the first build of a set is a whole
  one, going back to one that was built only links the program again. each adds hundreds of MB to the folder
- the program itself has one place there whatever its features, and is the last that was asked for: copy it before
  another build. `solves.py` does, and stops where the program has other sources than its tree, or with `--teams all` other features
- the features are part of what a team's kept solves are named by (`docs/engine/precompute.md` # kept solves), so turning one
  on solves every team again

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
| whoever has the field lets Hecate's attacks finish before Phrolova ends them | 4.6% | 8.4% |
| hits take time to travel | 8.9% | 10.8% |
| motion stops | 9.4% | 11.1% |
| each kind of block has its own frame | 7.1% | 10.0% |
| each hit lands on its own frame, not all on one | | 26% |

- a timestop is worth 44%, and a hit that a cut loses 15%
- ignoring where a press can be made from (ground or air) changes almost nothing, but 880 of the 2,661 rotations are
  then refused
- no command measures these again: a figure is as old as the kits it was taken with
