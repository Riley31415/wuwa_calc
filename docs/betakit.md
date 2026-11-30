# beta kits
Assumptions for a kit implemented from its text alone, with no frame data: read before adding or
changing one. Everything else (naming, units, buff wording, gauges) still follows `docs/resonators.md`.
Swap the predictions below for real frames once wuwalab or a pasted table has them.

# frames
- every action is `animFrames: 60`, whatever the text describes
- every hit lands at the end of the animation: each bullet is `hitFrame: 60`, no `commitFrame` (it
  commits on the animation's last frame). a multi-hit press keeps one bullet per hit the text lists, all
  on frame 60; a summon echo's hits too (`commitFrame: 0`, as every summon)
- a Liberation adds `timestop: [0, 60]` and `motionStop: [0, 60]` (its 60 no-swap frames follow from the stop); no other press
  gets a time stop or motion stop. a press whose text says she "cannot be switched out" while casting
  it takes `noSwapFrames: 60` as well
- an Outro with no animation of its own stays `animFrames: 0`, as in the released kits

# priority
- set `castPriority` only, never `animPriority`: the press holds its cast priority for the whole
  animation
- the tier comes from the cast, the kit doc's own fallback for a press wuwalab has no priority for:

| cast | castPriority |
|---|---|
| Basic, Mid-air, Heavy | 2 |
| Skill | 4 |
| Forte / enhanced Skill | 5 |
| plunge | 6 |
| Dodge Counter | 8 |
| Liberation | 10 |
| Intro | 11 |

# gauges
- a gauge amount no source gives (wuwalab included) is predicted, and the kit's header lists every
  one under PREDICTED so a later import knows what to replace
- a predicted on-hit gain goes on a marker bullet at frame 60 (`element: null, type: null, subtype:
  null`), so it banks with the press it belongs to

# rotations
- since every hit commits on the last frame, a cancel or dodge cancel saves nothing and can cost hits:
  press plainly unless the text gives a reason to cut
