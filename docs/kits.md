# kits
Where each kit's frame data comes from, and what is known to be missing, predicted or left out. Read before trusting or
replacing a number; how each source is read: `docs/resonators.md` # sources.

# frame data
- **wuwalab**: api.wuwalab.com's ability data
- **iris**: I.R.I.S. (iriscalcs.moe)
- **datamine**: the 3.8.17 client, read in wuwa_extract (`docs/kit_carlotta.md`, `docs/kit_shorekeeper.md`),
  cross-checked against iris

Every kit's plain dodges and successful dodges are datamined, by body (`src/engine/def/body.ts`), whatever the rest uses.

| resonator | element | frame data | parts datamined |
|---|---|---|---|
| Aalto | Aero | iris |  |
| Aero Rover | Aero | wuwalab |  |
| Aemeath | Fusion | wuwalab | Mech form dodges |
| Anna | Fusion | iris |  |
| Augusta | Electro | wuwalab |  |
| Baizhi | Glacio | wuwalab | successful dodges |
| Brant | Fusion | wuwalab |  |
| Buling | Electro | wuwalab |  |
| Calcharo | Electro | iris | back successful dodge |
| Camellya | Havoc | wuwalab | Blossom Mode dodge |
| Cantarella | Havoc | wuwalab |  |
| Carlotta | Glacio | datamine | whole kit |
| Cartethyia | Aero | wuwalab | Fleurdelys form dodges |
| Changli | Fusion | wuwalab |  |
| Chisa | Havoc | wuwalab |  |
| Ciaccona | Aero | wuwalab |  |
| Danjin | Havoc | wuwalab |  |
| Denia | Fusion | wuwalab |  |
| Electro Rover | Electro | wuwalab |  |
| Encore | Fusion | wuwalab |  |
| Galbrena | Fusion | wuwalab | Hellstride |
| Havoc Rover | Havoc | iris |  |
| Hiyuki | Glacio | wuwalab |  |
| Hsin | Electro | wuwalab |  |
| Iuno | Aero | wuwalab |  |
| Jianxin | Aero | iris |  |
| Jingran | Fusion | wuwalab |  |
| Jinhsi | Spectro | wuwalab |  |
| Jiyan | Aero | iris |  |
| Lily | Spectro | wuwalab |  |
| Lingyang | Glacio | wuwalab |  |
| Lucielle | Spectro | iris |  |
| Lucilla | Glacio | wuwalab |  |
| Lucy | Spectro | wuwalab |  |
| Lupa | Fusion | wuwalab |  |
| Luuk Herssen | Spectro | wuwalab |  |
| Lynae | Spectro | wuwalab |  |
| Mornye | Fusion | wuwalab | forward dodge |
| Mortefi | Fusion | wuwalab |  |
| Phoebe | Spectro | wuwalab |  |
| Phrolova | Havoc | wuwalab |  |
| Qingxiao | Aero | wuwalab |  |
| Qiuyuan | Aero | wuwalab |  |
| Rebecca | Electro | wuwalab | dodges, back and forward |
| Roccia | Havoc | wuwalab |  |
| Sanhua | Glacio | wuwalab |  |
| Shorekeeper | Spectro | datamine | whole kit |
| Sigrika | Aero | wuwalab |  |
| Spectro Rover | Spectro | wuwalab |  |
| Suisui | Glacio | wuwalab |  |
| Suoming | Electro | wuwalab |  |
| Taoqi | Havoc | wuwalab |  |
| Verina | Spectro | wuwalab |  |
| Waybreaker | Electro | datamine | whole kit, from the live 4.0.0 client |
| Xiangli Yao | Electro | iris |  |
| Xuanling | Havoc | wuwalab |  |
| Yangyang | Aero | wuwalab |  |
| Yinlin | Electro | iris |  |
| Zani | Spectro | wuwalab |  |
| Zhezhi | Glacio | wuwalab |  |

No kit file: Chixia, Yuanwu, Youhu, Lumi.

# gaps
The code carries no comment for these, so an entry goes here when a number is guessed and comes out when it is replaced.

## placeholder frames
| kit | presses |
|---|---|
| Aalto | Heavy (Charged), Mist Bullet |
| Brant | Dodge Counter (no source has its Bravo value either) |
| Calcharo | the S6 Ultimatum Phantom |
| Hsin | Reign at Ease held in mid-air: all 25 hits at 0 |
| Lucielle | Quick Draw Flash and Perfect, Moby Jr.'s Shock: until they are real, a held Heavy is always Overcharge |
| Waybreaker | Exploration's Heavy: 3 rounds, 20 frames apart; Charged Round's charge (50 frames for all 8 missiles) and its missiles' spacing |

## predicted or assumed values
| kit | value |
|---|---|
| Aalto | the Skill's Mist lasts 8s, as the Mist Avatar does |
| Aemeath | S2 and S3's multipliers have no data rows: taken as multiplicative |
| Anna | Eclipse's 4th middle hit (frame 148); the empty-bar Blood Frenzy total shared over the hits; Eclipse's 25s cooldown is the text's alone |
| Buling | energy is the old migrated sheet's; off-tune is unpublished, 0 where a press has none |
| Calcharo | Extermination Order's stage window: until used or swapped out |
| Camellya | S6 Perennial has no row: 100% of Ephemeral, no energy or off-tune |
| Cantarella | S6's Phantom Sting +80% has no row: taken as multiplicative |
| Carlotta | Fatal Finale's priority 10 from frame 0 is from in-game testing |
| Cartethyia | the Fleurdelys-form Intro's Conviction is unknown and banks none; May Tempest's window: until a swap or Manifest ends |
| Changli | S1 and S6 "Tripartite Flames" is read as covering Conquest and Charge |
| Danjin | S5's bonus below 60% HP is always on; Sanguine Pulse 1-3's 40.5 forte is known only as a total |
| Denia | per-cast Void Particle and Conformal Charge are the old migrated sheet's |
| Encore | energy and concerto are an old reference file's; always above 70% HP |
| Jiyan | iris gives Resolve per press: the per-hit split is ours |
| Lily | S6's "deals 100%/700% more" is read as Spectro DMG Bonus |
| Lucielle | the Liberation's `minForte2: 4` is not in the text, which only says 4 grants the team buffs (S3's, which refills them itself, is a press of its own without it); her Energy Regen team buffs are at their cap (260%) |
| Lucilla | Perfect Focus always hits |
| Lupa | energy, concerto and off-tune are older references'; Pack Hunt's Overlord/Calamity gate is always met |
| Luuk | the Ichor Blade runs its full 33 ticks, where his next damaging cast would end it; whether S6's 30% stacks with Tune Strain is unknown |
| Phrolova | whether the 8 Aftersound of S6's Apparition count for its own damage is unchecked |
| Qingxiao | the target is Overlord or Calamity Class; the Intro's 30 Sword Cadence is in no table and banks none |
| Rebecca | no source has the dodge counters' Fervor, or any row for Comin' in Hot! |
| Rover (Aero) | Cloudburst Dance Ready has no stated duration |
| Rover (Havoc) | Dark Surge's 12s is a stand-in |
| Rover (Spectro) | Reticence's +60% is DMG Bonus: it may be a multiplier |
| Sigrika | BIG BOOMY BOOM!'s last Rune (frame 54); S2's Divergent held from the fight's start; Stage 2 from 50 Full Stop is untested |
| Suisui | the Outro always counts as 600 Floral Epistle; her Energy Regen effects are at their cap (260%) |
| Suoming | the Aligned Seals handoff assumes the Outro within 8s of the Liberation or Engraved Heart |
| Taoqi | the Liberation's drop to priority 2 at frame 124 is left out, untested |
| Waybreaker | Mechsuit Lv. 20 at Combat Lv. 90, the skills at their cap; missile flight to a target 2.5 m away is simulated from the bullet data (launched sideways, then homing: 15 frames for Resonance Smite 3's, 14 for the others; 10 to 14 by where on the body those launch); Blade Quake leaves out the frame or so of Force Brake a tap starts with; the support casts' order and waits follow the client's behaviour tree, one pass a visit; Harmonic Response answers the Intro its own Outro leads to |
| Xiangli Yao | S5's x3.22 on Chain Rule's lasers is read off the sentence; the Performance Capacity reset is iris's alone |
| Yinlin | Lightning Execution's "not activated in a while" is read as 10s |
| Zhezhi | Stroke of Genius ends grounded: it moves her to the Phantasmic Imprint, taken to be on the ground |

swap-ins, every kit (`docs/resonators.md` # swap-ins), from the 4.0.3 beta client:
- one with a skill of its own (Baizhi, Carlotta, Encore, Taoqi, Verina, Zhezhi) is taken to chain into what the pressed
  stage with its damage does; Baizhi's into Basic 1
- Carlotta's banks no Moldable Crystals, as its damage rows have none: not seen in game
- Baizhi's is timed as the summon (14 frames) plus the summoned attack
- Aalto's and Mortefi's mid-air ones (1403062, 1204050) have no frames in the export: they take the pressed one's
- Waybreaker's is predicted: the client has no blueprint for a mech
- a move's stay on the field (`fieldFrames`) is only declared by the animated Outros and the transforms. the game holds
  a swapped-out resonator to the skill's end or its next-attack window's, whichever is first: past `animFrames` by 10
  frames or more on 1243 of 1946 attack montages, 28 at the median. it only counts for a swap back that soon, and no
  written rotation returns within 314 frames of the press it left
- the plunges of Encore, Jingran and Lucilla's Snapshot have no frames in wuwalab: iris has some, not taken yet

## departures from the source
| kit | what differs |
|---|---|
| Calcharo | iris's second Stage 3 (1301640) is not used. Necessary Means is an Auto press after a 0-frame Wanted Outlaw, as in the client: the normal Intro (1303603) starts first and casts it (1301410) at once. Both are Intro casts, so what counts skill starts (Kumokiri) counts two; what counts arrivals (the client's `QteGoBattleTrigger`: Lily's Dream Aroma, Suisui's Enrichment, Buling's Thunder Spell, Lupa's Pack Hunt, Augusta's Ruler's Realm) counts one |
| Camellya | the Blossom Mode dodges are outside the dodge lockout, as in the game |
| Hiyuki | the ground Iai Stance takes the dodge lockout, which its skill row lacks; the air one and the held-Skill ones don't. the air Iai is taken to hit as the ground one does: only their timings were compared |
| Carlotta, Galbrena, Jingran | the Outro casts at 10, not 11, so it can't cut a Liberation holding 10 |
| Denia | the Breakdown dodge counters take wuwalab's Stage 3 values |
| Galbrena | wuwalab lists Encroach and Ravage as one row: Encroach keeps the Sinflame gain, Ravage the Purging Flame spend |
| Hsin | Tides of Succession's Electro Rover clause is 30s: the text's 7s is wrong |
| Jingran | Fire of Life's per-HP multiplier is paid whole on the heavy's last hit |
| Jiyan | iris's single 81f Heavy and Abyssal Slash is split at the 6th hit |
| Lily | Woven steps commit on their own frames; Phantasm's End casts at 4, wuwalab says 3 |
| Lingyang | Glorious Plunge opens no Diligent Practice window |
| Luuk | S6 "ignores the max stack limit" is +2 to the Interfered cap |
| Phoebe | Silent Prayer is team-wide |
| Rebecca | both Intros share a 24s cooldown that is not in the kit; Guts Basic 1's first hit has custom frames |
| Sigrika | Learn My True Name's length and swap block are 140, set by hand; the Liberation's `{ 206: 2 }` priority is left out |
| Suoming | Blight Rain is six Crests evenly over 8s, and not Coordinated damage |
| Waybreaker | Its weapon, echo and sonata are empty pieces. Resonance Overrun's 80% Amplification comes with every Barrage: it is an unconditional start buff of the skill, and the brief texts and the full zh-Hant one agree; the full zh-Hans, EN, JA and KO ones ask for a full Overclock Charge. Harmonic Response has the data's 25s cooldown from its end, which the text leaves out. Impetus Surge is the text's 8s (data 10s, 15s once Helix Turbine starts), Fire Support its 20% (data 30%) and Helix Turbine its 2000 STA and 2 hits (data 1500, up to 4) |
| Xiangli Yao | the Liberation's motion stop is one span, where iris has two |

wuwalab and the kit disagree, encore backs the kit, to be checked again: Luuk's mid-air Dodge Counter (7.5 Concerto
against 7.6), Verina's Intro, Xuanling's Flow: Feather (15 against 10.02), Azure Heavy (8.67 against 15), Havoc in Bloom 3
(8.67 against 12.67) and the Liberation's off-tune (12.32 against 13.64). Real zeros, not gaps: Sanhua's Ice Thorn burst
(Concerto), Verina's Photosynthesis Mark tick.

## not modelled
| kit | effect |
|---|---|
| Aemeath | Mid-air Attack - Mech (wuwalab omits it) |
| Augusta | S6's 1s gate on Crown of Wills |
| Brant | Returned from Ashes' shield; the Slash after a missed Grapple |
| Buling, Encore, Mortefi | S2's trigger cooldown (24s, 10s, 20s) |
| Cantarella | S1's 1 forte on every Resonance Skill |
| Cartethyia | the transform Liberation's HP cost |
| Chisa | Retraction and lock-on; Thread Withdrawn |
| Hsin | S1's Radiance Ward |
| Jiyan | Windborne Strike; Discipline's 1s trigger cooldown |
| Lily | Dreambind's continuous 19.89% (no published tick rate) |
| Lucy | Data Crash's 8s limit per target |
| Lupa | S6 lifting Climax's Burning Matchpoint requirement |
| Lynae | True Color: following Leap 3 stands in for it |
| Mornye | Expectation Error's Parry: a rotation names Optimal Solution itself |
| Phoebe | Prayer |
| Rebecca | Meltdown's 8s limit per target; Overload |
| Rover (Havoc) | Bleak Crescendo's 1s cooldown |
| Taoqi | Strategic Parry: no enemy attacks here |
| Waybreaker | Force Brake and its parry; Fire Support's further 10% behind a Shield and its parry assist; Overclock Charge and Altered Overdrive (about ×2 on every damaging move but the Tune Break, no move of its own): one target gives under a third of a bar in a fight; flight; Stage 4's extra missile, not in the text. A dodge can't be pressed in Impetus Surge: Dodge is always Helix Turbine |
| Xiangli Yao | Unfathomed; the lasers' 2s trigger cooldown |
| Zani | the block-stance branch |

## stamina
| kit | gap |
|---|---|
| all | a jump out of a sprint drains 1000 a second for 1.5s |
| Aalto | the regen while in Mistcloak Dash; whether it costs a dodge's 2000 is assumed |
| Baizhi, Verina, Cartethyia, Lynae | buffs giving stamina back (10000; 3000; the full bar; 600, 2500) whose trigger isn't traced |
| Brant | the charged mid-air presses' extra drain |
| Camellya | the 4000 refund (untraced); the 500 a second and per press while suspended: her Blossom Mode presses have no position |
| Cantarella | Phantom Sting's 500 a press in mid-air: its presses have no position |
| Galbrena | whether Sustained Fire pays the plunge's 3000 as it opens, or on its release (taken so) |
| Hiyuki, Rover (Electro) | Hold Breath's and Parry Stance's drain per second |
| Iuno | no regen in mid-air; Meandering's drain; the domain's refund is taken to reach the active member alone |
| Jianxin | Primordial Chi Spiral pays the held heavy's opening 2000 |
| Luuk | the 500 a second while airborne |
| Rebecca | Heavy - Huntress is free out of a Tactical Dodge; the 20 a Street Smarts stack gives back |
| Taoqi | Strategic Parry's 2500 refund and drain |

## statuses
The Negative Status ladders' motion values are the old migrated sheet's. Glacio Chafe deals each gained stack's own rung,
and neither clears nor freezes at its cap. Fusion Burst has no 0.2s cooldown, and Spectro Frazzle's 3s per stack isn't
modelled (rotations re-inflict inside it). Aemeath's Mech dodge lengths are the ones for a dodge out of a skill.

## echoes and sonatas
| echo or set | gap |
|---|---|
| Polemos, Vow for Tomorrow's echo (unnamed in every source) | no frame data: every hit at 60 |
| Soulfrayer | hits at 0 and the 20s cooldown are placeholders |
| Reminiscence: Suhsin | summon or transform is unconfirmed: taken as a summon |
| Formrender | its Fusion element is from a CN translation |
| Tempest Mephis, Myriad Snare | the hit counts (4 strikes, 5 crushes) are wuwalab's: the text gives none, and "up to 19" |
| Collapsar Blade | predicted: 60 shots, the client's looped animation (8 every 40 frames) over its 300, each landing 2 frames on from 250 cm. unseen in game |
| Collapsar Blade, Nebulous Cannon | their pairing isn't modelled: the alternating casts, Collapsar's Spectro, Dyad Origins. Nebulous Cannon has the pair's 2 charges all the same. the client's Dyad Origins buff (200117005) names Collapsar's lone bullets, not the ones it fires when paired |
| Nightmare: Crownless | +20% on consecutive hits isn't modelled |
| Bell-Borne Geochelone | the 50% DMG Reduction, and vanishing after 3 hits, aren't modelled |
| False Sovereign | its Intro summon is taken to use no Echo Skill charge |
| Thousand-Puppet Pavilion | the four blades fire 1s apart, as if the wearer always inflicts Bane in time |
| Empyrean Anthem | the team ATK comes on every Coordinated hit, not only a crit |
| Thorns of Ambition | read off the CN text |
| Rite of Gilded Revelation, Flower of Tinged Yearning | no stated duration for the 5pc bonus |

## weapons
| weapon | gap |
|---|---|
| Verity's Handle | Skill casts don't extend its 8s window |
| Red Spring | no cooldown on its Basic stacks |
| Woodland Aria | the RES shred comes on inflicting Erosion, not on hitting an eroded target |
| Pulsation Bracer | no 0.5s limit on its stacks |
| Whispers of Sirens | "within 10s of an Intro/Basic" is always met |
| Lullaby, Meow | the 20s cooldown on +8 Concerto isn't coded: Lily and Lucielle's 25s Liberations cover it, another wielder's might not |
| Lullaby | 3.8.1 beta numbers; no duration found for the Unison ATK |
| Meow | the 10% Max HP loss isn't checked |
| Blooming Jadehaven, Frostburn | no stated duration: permanent once granted |
| Old Fang | the Lawless Zone clause is left out: region-locked |
