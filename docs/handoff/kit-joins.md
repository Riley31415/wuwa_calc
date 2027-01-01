# Handoff: kit joins

Temporary: delete this file once the work is landed.

## Goal
Make the presses whole whose cause is on the kit's side: a state, tag, bar or count of the game with no effect joined to it
in `presses!(..)`, and a chain (`after`) written by hand. Each join is confirmed in the game's data, a whole press's
hand-written static goes, and each kit is a measured step. A result may move only where the kit was wrong against the
game. What needs a generator word or an export fix is listed, not worked around. No new rotation options. Lucy, Chisa,
`engine/build/` and `engine/src/engine/` belonged to another agent.

The work is not accepted and not landed. It is handed back first, and lands only after the orchestrator accepts it.

## Where everything is
| what | path |
| --- | --- |
| private copy (its HEAD is 73af02a5, with b6c1e7a6 applied on the working tree) | `%TEMP%\phrololab_copies\kitjoins` |
| all the work, docs included | `handoff_kitjoins.patch` in that copy |
| next two steps, prepared and never built | `handoff_next_anna.patch`, `handoff_next_rover_electro.patch` there |
| a try that failed (Hiyuki's presses) | `handoff_tried_hiyuki_presses.patch` there |
| the tally this started from, per press and cause | `handoff_presses_before.txt` there (lines that start with `NOT`) |
| two small readers of `data/inputs/` and `data/tags/` | `handoff_inl.py`, `handoff_ch.py` there |
| measure reports: keep until the work is committed | `%TEMP%\phrololab_measure\kitjoins_1e5139a9` |
| build of `generated.py` | `%TEMP%\phrololab_generated\kitjoins_1e5139a9` |
| scratch to delete at the end | in `%TEMP%\phrololab_copies`: `kj_*` (with the folder `kj_tmp`), `kk_*`, `kl_*`, `p1*_0.rs`, `kitjoins_*`, `hiyuki_try.patch`, `m2 m3 s1 s2 sig2 h2 zz w3 why1` (`.txt`), `sig_edit step2 step3 docs_edit inl ch` (`.py`) |

`handoff_kitjoins.patch` is a diff against b6c1e7a6. `git apply --check` passes on 1156a43f, as it does for both `next`
patches, but nothing was built or measured on 1156a43f. That commit changes the generator, so the kits have to be built,
counted and measured again on it. The other folders in `phrololab_copies` belong to others.

## Done and measured
All have 0 errors, over 3588 solves in the four states. Count is the engine's instructions.

| kit | change | moved | count |
| --- | --- | --- | --- |
| Zhezhi, Hsin (one measure) | Zhezhi: Painter's Delight holds 3 (row 1105120001), the Stroke's forms are the data's. Hsin: four tags joined, three presses now whole | 0 | +0.001% |
| Sigrika | her Convergent and Divergent forms, rune forms and hand priorities are gone. runes follow C# `SpecialSkillXigelika.AddBean` | 143 in 64 teams: 137 up (mean +3.079%), 6 down (mean -0.319%) | +0.036% |
| Danjin, Hiyuki's surge, Cartethyia (a step each) | see the follow-ups | 0 each | at most +0.001% |
| Cantarella, Xiangli Yao, Havoc Rover, Lucilla (a step each) | hand-written refusals gone: in the game's input list the state's own press simply stands first | 0 each | Havoc Rover -0.006%, others at most 0.001% |
| Luuk | tag 2092030875 is `MIDAIR_BASICS` | 0 | 0 |
| Suisui | tag 1060722439 is `!SKY_OVER_WATER_SPENT`, both Sky Over Water presses on the data's | 0 | -0.001% |
| Shorekeeper | tag 1532031109 is `SUPERNAL_REALM` | 0 | 0 |
| Qingxiao | tag -415065140 is both bars full. her Heavy is the data's, which spends them on frame 68 and not at the cast | 0 | +0.003% |

- Sigrika's largest: Buling / Lucilla / Sigrika s6r5, 286547 to 308663 (+7.718%). Schemata comes 30 frames after
  Elucidated, not 72: 1412202 has cast priority 9 over 1412005's 1, and only tag -692814213, on frames 0 to 30 of
  `AM_Attack04_burst`, bars it.
- Three of Sigrika's rotation options stop and are to be tuned: Mornye / Ciaccona / Sigrika 1.0.0 and 1.1.0, Mornye / Lynae /
  Sigrika 1.0.1, all s6r5 ("Mornye: Skill - Distributed Array: Commit(0) timing into Forte Heavy - Inversion found no
  frame to cut on").
- Tests: buttons, rated and teams passed at each step. `rows` failed on Hsin's (a static since deleted) and on the
  Shorekeeper step, as DISCERNMENT was whole and still written by hand: the edit below is meant to fix that. It also failed on
  the Qingxiao step, which is stacked on it; the names it gave there were not read.

Not whole, before and after, by `generated.py why`: Sigrika 12 and 0, Hsin 14 and 11, Zhezhi 11 and 11 (her count cause is gone,
another is left), Hiyuki 12 and 12, Lily 13 (kit unchanged, not counted again). Also whole now: Danjin's Vindication, Suisui's Intro, Xiangli Yao's
Decipher and Deduction, Luuk's Resections, Cantarella's Ripple, the first Basics of Havoc Rover and Lucilla, Qingxiao's Heavy.

## In the patch, not measured
- `spectro/shorekeeper.rs`: DISCERNMENT is built on `presses::DISCERNMENT`, with `needs: &[]` as the kit keeps the realm's
  stage as effects, not as Forte 2. `cargo check` passed; tests and measure were not run.
- `docs/pending.md` (the list for the generator and export) and `docs/kits.md` (two gaps closed: Danjin, Cartethyia).

## The four follow-ups
- Lupa S6: looked up, no change made. Both forms of Feral Fang give row 12070006004: bullet 120760201 where the target has
  no Mark, 120760211 where it has. So the kit is right not to ask for the Mark. The generator has to see that the
  twins together ask nothing.
- Danjin's Vindication Energy: confirmed and removed. Row 1602901002 asks a tag only 1602901001 gives, and nothing gives that.
- Cartethyia: done. 1409402001 and 1409402002 are out of the kit, which keeps its effect: `GA_KatixiyaBurst` makes
  bullet 140990006 at the cast with S2, and that gives 1409402003 (+3 to the cap).
- Hiyuki: done. 1108501406 is out. The montages give 1108501407 (+50 Forte 2) and 1108501408 (takes one Surge) on frame
  18 of `AM_SkillBurst01` and 16 of `AM_SkillBurst02_Start`; the kit had them at the cast.

## Left
Next, in this order:
1. Bring the copy to the current head, or make a new one and apply the patch. Build, run `rows`, and measure the whole patch.
2. Anna: Waltz 3 and 4 come by a press, as the data has it, not by a held button with no length. Patch ready, not built.
3. Electro Rover: Overshock's hold does not need 60 Concerto. Its input branches, skill row 1310112 and row
   1309800006 ask for none (the text says it consumes 60). None was seen in its ability
   `GA_ThunderNanzhu_Skill02_Ground` either, by a search for attribute and buff lines only. Patch ready, not built; it may move
   results.

Waiting on the generator or the export (details in the patch's `docs/pending.md`):

| kit | press | cause |
| --- | --- | --- |
| Hiyuki | Foreclaimed Self 2 to 5, IAI | her plain Basics are made without their refusal of tag 2062253766, so they outrank these. The try without the kit's own priorities gave 112 errors |
| Hiyuki | held IAI, held Blade Liberation | tag 406910254 would be `Need::Least(Forte2, 100.0)`; no word for another skill's cooldown (-1759440971); names unsaid |
| Hiyuki | her Liberations | the kit empties Forte 3; rows 1108301003 and 1108302004 empty only bars 1 and 2, and nothing was found for the third |
| Lily, Galbrena, Lucilla | Intros 15129002, 1208401, 1109601, and Lily's Wake Up 15128002 | one press of the game, which the kit splits by a state so a rotation can chain by it |
| Hsin | Realm Protector | joining tag 1518898975 stops the build (E0716) |
| Hsin | Formshift's 5 Flare | a bullet with no damage; `launches` says 254, the notify is at 206: for the export |
| Zhezhi | 11 presses | montages of the actor `Zhezhi_He`, with no hits, stand among the picks |
| Xuanling | both Flows, both Switches | the empty bar is left to the rank; the Switches' tag windows are by hand |
| Galbrena | Basic 2, Seraphic Execution 2 after the Burst | 1208002001 runs out into 1208002011, which is not followed. The kit is right |
| Spectro Rover, Lynae | Resonance after Basic 3, held Basic 1 | a chain on a held button. Spectro Rover's kit is right; Lynae's was not checked |
| Lucilla, Qingxiao | Basic 2 after Spotlight, Basic 4 after Judgement | the window opens on `EndSkill`'s frame. The kits are right |
| Ciaccona, Phoebe | Basic 4 with S6 and an instrument, the Liberation with Absolution and S1 | a form with two states at once |
| Yangyang | Zephyr Domain | two skills joined as one; cause read from the output, not traced |

Not taken further: Aemeath (`FINALE_ENDING` is a rule of the kit's own; Charge lacks a name), Rebecca's Boom Fireworks, Phrolova's
three Hecate attacks (tag 399900043; other causes stop them as well), Jingran's chains after a Tune Break, Lucielle's Wave Chaser 2
after a dodge (the game has it, by tag 1108568622).

## Learned, and not in the docs
- `data/inputs/` lists are ordered and the first branch that holds wins. A kit's `lacks` against a state whose own press
  stands above is not needed.
- A join can take a form away: joined `always`, Luuk's tag removed the Jump form as well. With `MIDAIR_BASICS` the Resections have one form.
  Read the generated file after a join.
- A bar spent on a frame of the play has to be placed beside the kit's own bullets, as `Bullet { at: At::Effect(Forte1), ..BULLET }`,
  since the kit's `bullets` replace the generated ones.
- Inside a `const fn`, `&[own(&X).n(1)]` does not build; a `const` of `Change` does.
- `measure.py run --base tree --patch a.patch b.patch` measures each patch as its own step in one run. The tree must be without
  them, so take them out first with `git apply -R`.

## Commands
In the copy:

    python tools/generated.py why <ids>          # presses not whole, by cause
    python tools/generated.py pieces list <id>
    python tools/measure.py run --base tree --patch <a.patch> <b.patch> --count --test rows,rated,teams,buttons
    python tools/measure.py wait 165
    python tools/solves.py base <commit>         # then `diff`, then `pays` or `casts <team no.> <name> <state>`, to trace a mover
    rustfmt --check --edition 2024 engine/src/resonators/<element>/<kit>.rs
    python -X utf8 handoff_inl.py 1607:Skill     # a button's branches, in order
    python -X utf8 handoff_ch.py 1413:1413040    # what a skill asks, and what gives those tags
    git diff b6c1e7a6 -- engine docs             # the work as one patch, while the copy is as it is now

In the data export:

    python -X utf8 -I calc_export/look.py <slug> <what> ... , <what> ...

The kit's generated presses are in `target\debug\build\phrololab-*\out\presses\<id>.rs` of the `generated.py` build.
