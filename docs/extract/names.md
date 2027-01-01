# Names: names/

What each press is called, from the game's own text, and what a kit calls it by: `data/names/<resonator id>.json`. The data export
writes it: where each name is found in the text is its `docs/calc/names.md`, and its `calc_export/calcdata/bin/calcdata.exe names --show` prints each with the rule and the
row it came from.

```json
"1102003": {"group": "Frigid Light", "stage": 3, "handle": "BA3"},
"1105103": {"group": "Manifestation", "note": "Mid-Air", "handle": "MANIFESTATION_MID_AIR"},
"13112205 AM_Skill02 9cf65cdd": {"group": "Illumining Form: Stilling All Horizons", "handle": "STILLING_ALL_HORIZONS"}
```

`talent` is the skill-tree entry whose level scales it, by the kit's word (`Normal`, `Skill`, `Forte`, `Liberation`, `Intro`): the entry the
game itself links the skill to (**C#** `RoleSkillData.SetSkillReferenceMapBySkillId`).

A row is a skill's, by its id. A play has a row of its own, by its key in `actions/`, only where it is called something else than its
skill. `group` is the move, `stage` its number where the move has several, `note` what stands in brackets. How the engine takes them
is `docs/engine/data.md` # names, and how a kit writes over one `docs/resonators.md` # naming.

## Notes

But for a row's own words, only where two skills of one kind would show the same name, and the press of the lowest id goes without.

| note | from |
| --- | --- |
| `(Swap-In)` | the skill is cast on arriving without an Intro |
| `(Mid-Air)` | its branch in `inputs/` or its montage is in the air, and another's is on the ground. What a release gives stands where the hold before it does, as the release itself may ask no ground |
| `(After X)` | its branch asks for a tag, and X is what holds it: the kind of cast where all of that kind do or it has one move, else the move |
| `(Flip)` | the row's own words behind its stage (`Stage 1: Flip`), whether or not another has the name |
| `(S5)` | its branch asks for the tag a Sequence gives |

No table tells a hold from a tap where both give one skill, nor what a state the kit counts is called: those notes are the kit's.

## Handles

What a rotation, a hook or an `after` calls the press: made of its name and its cast alone, so that it stays when a kit gains a press.

- the move of the plain Basic Attack: `BA1`, `MA1` in the air, `HA`, `DC`, `PLUNGE`
- any other: its move's name in capitals, with its stage: `CLARITY_OF_MIND`, `MOONBOW2`. Of `Form: Move`, only the move where no other
  in the kit ends so
- a name several kinds of cast have is a form's: its Basic Attacks have it bare, the others say which they are: `ILLUMINING_FORM2`,
  `ILLUMINING_FORM_MA1`, `ILLUMINING_FORM_HA`, `ILLUMINING_FORM_DC`, `ILLUMINING_FORM_PLUNGE`, `ILLUMINING_FORM_SKILL`
- a note comes last: `BA2_SWAP_IN`, `BA3_AFTER_SKILL`
- of several skills with one handle, the press of the lowest id has it and the others end in their id: `BA4_1507005`. One that plays nothing and only hands on comes after all that play

## What it can't name

A name by hand is for one of these:

- two rows have the very same numbers, and the link takes the wrong one
- the skill deals nothing a row counts, and the text names it only in a sentence
- the text names the move and calls its row of numbers something else
- the data has one name for two presses the kit tells apart
- what is no skill of the data: a hit from the bench, a field, an Outro
