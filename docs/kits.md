# kits
Where each kit's frame data comes from, and what is known to be missing, predicted or left out. Read before trusting or
replacing a number; how each source is read: `docs/resonators.md` # sources.

# frame data
- **wuwalab**: api.wuwalab.com's ability data
- **iris**: I.R.I.S. (iriscalcs.moe)
- **datamine**: the 3.8.17 client, read in wuwa_extract (`docs/kit_carlotta.md`, `docs/kit_shorekeeper.md`),
  cross-checked against iris

a generated kit's numbers come from `import/` (`docs/resonators.md` # generated frames); the source in its row is where the presses
it still times by hand come from.

Every kit's plain dodges and successful dodges are datamined, by body (`src/engine/def/body.ts`), whatever the rest uses.

| resonator | element | frame data | parts datamined |
|---|---|---|---|
| Aalto | Aero | iris | generated from the live 4.0.0 client but Half Truths (Charged), Forte - Mist Bullet |
| Aero Rover | Aero | wuwalab | generated from the live 4.0.0 client |
| Aemeath | Fusion | wuwalab | generated from the live 4.0.0 client but Forte - Seraphic Duet: Tune Rupture |
| Anna | Fusion | iris | generated from the live 4.0.0 client |
| Augusta | Electro | wuwalab | generated from the live 4.0.0 client but Hunter's Path (Mid-Air), Sword of Eternal Oath, Sublime is the Sun, Heavy - Thunder Rage (S6) |
| Baizhi | Glacio | wuwalab | generated from the live 4.0.0 client but Heavy - Destined Promise, Liberation - Remnant Entities |
| Brant | Fusion | wuwalab | generated from the live 4.0.0 client but Captain's Rhapsody, Outro - The Course is Set! (S2 Blast), Forte - Returned from Ashes (S6 Blast), Captain's Rhapsody 1 (Charged), Captain's Rhapsody 1 (Flip), Captain's Rhapsody 2 (Charged), Captain's Rhapsody 2 (Flip), Captain's Rhapsody 3 (Flip) |
| Buling | Electro | wuwalab | generated from the live 4.0.0 client |
| Calcharo | Electro | iris | generated from the live 4.0.0 client but Hounds Roar 2, Hounds Roar 5, Forte Heavy - Death Messenger (S6 Phantom), Wanted Outlaw |
| Camellya | Havoc | wuwalab | generated from the live 4.0.0 client |
| Cantarella | Havoc | wuwalab | generated from the live 4.0.0 client but Liberation - Diffusion, Intro - Dreamweaver, Basic - Dreamweaver |
| Carlotta | Glacio | datamine | generated from the live 4.0.0 client but Outro - Kaleidoscope Sparks |
| Cartethyia | Aero | wuwalab | generated from the live 4.0.0 client but Plunging Attack, Plunging Attack (1 Sword Shadow), Plunging Attack (2 Sword Shadows), Plunging Attack (3 Sword Shadows) |
| Changli | Fusion | wuwalab | generated from the live 4.0.0 client |
| Chisa | Havoc | wuwalab | generated from the live 4.0.0 client but Death Snip, Death Snip: Spread, Basic - Death Snip (End), Basic - Thread Withdrawn, Sawring Blitz 2, Sawring Blitz 2 (After Plunge), Forte Basic - Sawring Blitz 2: Discordance, Sawring Blitz 3, Forte Basic - Sawring Blitz 3: Falltone, Basic - Unseen Snare (S1) |
| Ciaccona | Aero | wuwalab | generated from the live 4.0.0 client but Basic - Solo Concert (S6) |
| Danjin | Havoc | wuwalab | generated from the live 4.0.0 client |
| Denia | Fusion | wuwalab | generated from the live 4.0.0 client but Breakdown Form 3 (Mid-Air), Breakdown Form 3, Banish 2 |
| Electro Rover | Electro | wuwalab | generated from the live 4.0.0 client but Thrum of All Sounds: Aero (Hold), Forte Skill - Thunder Bane |
| Encore | Fusion | wuwalab | generated from the live 4.0.0 client |
| Galbrena | Fusion | wuwalab | generated from the live 4.0.0 client but Ashfall Barrage (Sustained Fire), Encroach, Ravage, Hellstride |
| Havoc Rover | Havoc | iris | generated from the live 4.0.0 client |
| Hiyuki | Glacio | wuwalab | generated from the live 4.0.0 client |
| Hsin | Electro | wuwalab | generated from the live 4.0.0 client but Answering Form, Basic - Illumining Form: Modular Heartlock, Liberation - Soaring Pillar |
| Iuno | Aero | wuwalab | generated from the live 4.0.0 client |
| Jianxin | Aero | iris | generated from the live 4.0.0 client but Calming Air: Chi Parry, Primordial Chi Spiral, Minor Zhoutian: Shock, Major Zhoutian (Inner): Shock, Major Zhoutian (Outer): Shock |
| Jingran | Fusion | wuwalab | generated from the live 4.0.0 client but Liberation - Chimei Wangliang, Shadow Step |
| Jinhsi | Spectro | wuwalab | whole kit, generated from the live 4.0.0 client |
| Jiyan | Aero | iris | generated from the live 4.0.0 client but Abyssal Slash, Outro - Discipline (Coordinated Lance) |
| Lily | Spectro | wuwalab | generated from the live 4.0.0 client but Mend and Cleanse 2, First Bloom, Wake Up and Into the Dream Cradle's length and priority |
| Lingyang | Glacio | wuwalab | generated from the live 4.0.0 client but Lion Awakens, Liberation - Strive: Lion's Vigor (S5), Glorious Plunge, Striding Lion |
| Lucielle | Spectro | iris | generated from the live 4.0.0 client but Quick Draw's three grades and Moby Jr.'s Shock |
| Lucilla | Glacio | wuwalab | generated from the live 4.0.0 client but Clip It: Hard Cut, Compensate, Spotlight, Letting It Go |
| Lucy | Spectro | wuwalab | generated from the live 4.0.0 client but Locked Thread 1, Payload, Pulse Interference and Multi-threading |
| Lupa | Fusion | wuwalab | generated from the live 4.0.0 client but Forte Skill - Set the Arena Ablaze |
| Luuk Herssen | Spectro | wuwalab | generated from the live 4.0.0 client but both Dodge Counters, Glare and Ichor Blade |
| Lynae | Spectro | wuwalab | generated from the live 4.0.0 client but Spark Collision Lv. 3 |
| Mornye | Fusion | wuwalab | generated from the live 4.0.0 client but Forte - Syntony Field |
| Mortefi | Fusion | wuwalab | generated from the live 4.0.0 client but Impromptu Show, Impromptu Show 1, Impromptu Show 2, Liberation - Marcato, Liberation - Marcato (S5 Funerary Quartet) |
| Phoebe | Spectro | wuwalab | generated from the live 4.0.0 client but Refracted Holy Light |
| Phrolova | Havoc | wuwalab | generated from the live 4.0.0 client but Hecate - Apparition of Beyond |
| Qingxiao | Aero | wuwalab | generated from the live 4.0.0 client but Basic - Juque Perdition (S1) |
| Qiuyuan | Aero | wuwalab | generated from the live 4.0.0 client but Forte - Inksplash of Mind (S6) |
| Rebecca | Electro | wuwalab | generated from the live 4.0.0 client but Mk. 31 HMG x5, Mk. 31 HMG 1st Enhancement x5, Mk. 31 HMG 2nd Enhancement x10, Outro - Preem Choom: Turret, Meltdown, Forte Heavy - Rat-tat-tat!: Huntress (S6 Strike), Forte Heavy - Bang-bang-bang!: Guts (S6 Strike) |
| Roccia | Havoc | wuwalab | generated from the live 4.0.0 client but Pero, Easy (Loop), Super Attractive Magic Box |
| Sanhua | Glacio | wuwalab | generated from the live 4.0.0 client but Forte - Ice Burst (Thorn), Forte - Ice Burst (Prism), Forte - Ice Burst (Glacier) |
| Shorekeeper | Spectro | datamine | whole kit, generated from the live 4.0.0 client |
| Sigrika | Aero | wuwalab | generated from the live 4.0.0 client but Forte - Runic Outburst, Forte - Runic Chain Whip, Forte - Runic Soliskin |
| Spectro Rover | Spectro | wuwalab | generated from the live 4.0.0 client but Resonating Spin |
| Suisui | Glacio | wuwalab | generated from the live 4.0.0 client but Outro - Plume Step |
| Suoming | Electro | wuwalab | generated from the live 4.0.0 client but Liberation - Blight Rain, Miasmic Thunder |
| Taoqi | Havoc | wuwalab | generated from the live 4.0.0 client |
| Verina | Spectro | wuwalab | whole kit, generated from the live 4.0.0 client |
| Waybreaker | Electro | datamine | whole kit, from the live 4.0.0 client |
| Xiangli Yao | Electro | iris | generated from the live 4.0.0 client but Forte Skill - Convolution Matrices (S1), Outro - Chain Rule (Laser) |
| Xuanling | Havoc | wuwalab | generated from the live 4.0.0 client but Liberation - Shadow of Xuanling, Liberation - Shadow of Xuanling: Unfaltering (S1), Liberation - Shadow of Xuanling: Strung Notes (S2), Liberation - Shadow of Xuanling: Still as Withered Wood (S6) |
| Yangyang | Aero | wuwalab | generated from the live 4.0.0 client but Stormy Strike |
| Yinlin | Electro | iris | generated from the live 4.0.0 client but Skill - Electromagnetic Blast, Forte - Judgment Strike, Skill - Furious Thunder (S6) |
| Zani | Spectro | wuwalab | generated from the live 4.0.0 client but Scorching Light and Targeted Action's swap block |
| Zhezhi | Glacio | wuwalab | generated from the live 4.0.0 client but Liberation - Inklit Spirit, Liberation - Inklit Spirit (S5), Skill - Ivory Herald (S6) |

No kit file: Chixia, Yuanwu, Youhu, Lumi.

# gaps
The code carries no comment for these, so an entry goes here when a number is guessed and comes out when it is replaced.

## placeholder frames
| kit | presses |
|---|---|
| Aalto | Heavy (Charged), Mist Bullet |
| Augusta | Hunter's Path's mid-air Dodge Counter |
| Brant | Dodge Counter (no source has its Bravo value either) |
| Calcharo | the S6 Ultimatum Phantom |
| Galbrena | Ashfall Barrage held: one of its rounds, at 0 |
| Lucielle | Quick Draw Flash and Perfect, Moby Jr.'s Shock: until they are real, a held Heavy is always Overcharge |
| Mortefi | the Heavy |
| Rebecca | the three Mk. 31 HMG volleys: no montage plays them |
| Waybreaker | Exploration's Heavy: 3 rounds, 20 frames apart; Charged Round's charge (50 frames for all 8 missiles) and its missiles' spacing |

## one length only
These presses matched no animation in wuwa_extract's export, so their old single length stands as `totalFrames` with no
`chainFrames`. it is mostly the window's start, so a press weaker than what they hold comes out too early and a member
swapped out of one leaves too soon. every echo is the same (its transform's own window is unread), and so are the Tune
Breaks, whose length is their end within 3 frames (Hiyuki's and Aemeath's end 10 later).

| kit | presses |
|---|---|
| Aalto | Heavy - Half Truths (Charged) |
| Augusta | Liberation - Sublime is the Sun |
| Baizhi | Heavy - Destined Promise |
| Brant | Mid-air - Captain's Rhapsody 1 (Charged); Mid-air - Captain's Rhapsody 2 (Charged) |
| Calcharo | Basic - Hounds Roar 2; Intro - Wanted Outlaw |
| Cantarella | Basic - Dreamweaver; Intro - Dreamweaver |
| Cartethyia | Mid-air - Plunging Attack; Mid-air - Plunging Attack (1 Sword Shadow); Mid-air - Plunging Attack (2 Sword Shadows); Mid-air - Plunging Attack (3 Sword Shadows) |
| Chisa | Basic - Death Snip; Basic - Death Snip (End); Basic - Death Snip: Spread; Forte Basic - Sawring Blitz 2 (After Plunge); Forte Basic - Sawring Blitz 3; Forte Basic - Sawring Blitz 3 (Hold); Forte Basic - Sawring Blitz 3: Falltone |
| Denia | Skill - Banish 2 |
| Electro Rover | Forte Skill - Thrum of All Sounds: Aero (Hold) |
| Galbrena | Forte Skill - Ravage; Ground Dodge - Hellstride; Skill - Encroach |
| Hsin | Basic - Illumining Form: Modular Heartlock; Dodge Counter - Answering Form; Skill - Answering Form |
| Jianxin | Forte Heavy - Major Zhoutian (Inner): Shock; Forte Heavy - Major Zhoutian (Outer): Shock; Forte Heavy - Minor Zhoutian: Shock; Forte Heavy - Primordial Chi Spiral; Skill - Calming Air: Chi Parry |
| Jingran | Ground Dodge - Shadow Step; Liberation - Chimei Wangliang |
| Jiyan | Heavy - Abyssal Slash |
| Lingyang | Intro - Lion Awakens |
| Lucielle | Forte Basic - Moby Jr.'s Shock; Heavy - Quick Draw: Flash; Heavy - Quick Draw: Overcharge; Heavy - Quick Draw: Perfect |
| Lucilla | Skill - Compensate; Skill - Spotlight |
| Lucy | Basic - Locked Thread 1; Heavy - Multi-threading; Skill - Payload; Skill - Pulse Interference |
| Lupa | Forte Skill - Set the Arena Ablaze |
| Luuk | Dodge Counter - Such is Light; Dodge Counter - Such is Light (Mid-Air); Forte - Ichor Blade; Skill - Aureole of Execution: Glare |
| Lynae | Heavy - Spark Collision Lv. 3 |
| Mortefi | Mid-air - Impromptu Show 1; Mid-air - Impromptu Show 2 |
| Phoebe | Skill - Ring of Mirrors: Refracted Holy Light |
| Roccia | Heavy - Pero, Easy (Loop) |
| Sigrika | Forte - Runic Chain Whip; Forte - Runic Outburst; Forte - Runic Soliskin |
| Waybreaker | Basic - Kinetic Fusion 3; Basic - Resonance Deploy; Forte Heavy - Helix Turbine; Forte Skill - Threshold Execution; Ground Dodge; Heavy - Kinetic Fusion; Intro - Assault Vent; Perfect Dodge; Skill - Charged Round |
| Xuanling | Liberation - Shadow of Xuanling |
| Yangyang | Forte Dodge Counter - Stormy Strike; Forte Heavy - Stormy Strike |

## predicted or assumed values
| kit | value |
|---|---|
| Aalto | the Skill's Mist lasts 8s, as the Mist Avatar does |
| Aemeath | S2 and S3's multipliers have no data rows: taken as multiplicative |
| Anna | Eclipse's 25s cooldown is the text's alone |
| Augusta | Sword of Eternal Oath: `GA_Aogusita_SpSkill` launches bullet 1306640001 as well, for 10 hits where the skill table lists 8. the kit keeps 8 |
| Buling | energy is the old migrated sheet's; off-tune is unpublished, 0 where a press has none |
| Calcharo | Extermination Order's stage window: until used or swapped out |
| Camellya | S6 Perennial has no row: 100% of Ephemeral, no energy or off-tune |
| Cantarella | the Skill's 10, 10 and 12 Concerto are the text's: the export finds no buff giving them |
| Cantarella | S6's Phantom Sting +80% has no row: taken as multiplicative |
| Cartethyia | the Fleurdelys-form Intro's Conviction is unknown and banks none; May Tempest's window: until a swap or Manifest ends |
| Changli | S1 and S6 "Tripartite Flames" is read as covering Conquest and Charge |
| Danjin | S5's bonus below 60% HP is always on; Sanguine Pulse 1-3's 40.5 forte is known only as a total |
| Denia | per-cast Void Particle and Conformal Charge are the old migrated sheet's |
| Encore | energy and concerto are an old reference file's; always above 70% HP |
| Jiyan | iris gives Resolve per press: the per-hit split is ours |
| Lily | S6's "deals 100%/700% more" is read as Spectro DMG Bonus |
| Lucielle | the Intro's `castConcerto: 200`: no buff, damage row or text in the 4.0.0 client gives it |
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
- Aalto's and Mortefi's mid-air ones (1403062, 1204050) have no frames in the export: they take the pressed one's
- Waybreaker's is predicted: the client has no blueprint for a mech
- a move's stay on the field (`fieldFrames`, `docs/resonators.md` # frames) is unread where the press matched no
  animation, or its hits are more than 3 frames off the export's: it is `totalFrames` there
- one who swaps out after the next-attack window closes but before the move ends stays to its end, not to
  `fieldFrames`: one number a press can't say both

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
| Lingyang | Glorious Plunge opens no Diligent Practice window. Feral Gyrate holds priority 4 until its last hit (montage, live 4.0.0 and beta 4.0.3), so Mountain Roamer, a 4 too, can't cancel it before: wuwalab has 3, which let nine Skills into a Striding Lion where five fit |
| Luuk | S6 "ignores the max stack limit" is +2 to the Interfered cap |
| Phoebe | Silent Prayer is team-wide |
| Rebecca | both Intros share a 24s cooldown that is not in the kit |
| Shorekeeper | Illation's hits are kept from 23, their launch: wuwalab's 5 is wrong (iris has 23, and the game drops the launch once another skill or a jump ends the move). the five butterflies are kept from the cast |
| Suoming | Blight Rain is six Crests evenly over 8s, and not Coordinated damage |
| Waybreaker | Its weapon, echo and sonata are empty pieces. Resonance Overrun's 80% Amplification comes with every Barrage: it is an unconditional start buff of the skill, and the brief texts and the full zh-Hant one agree; the full zh-Hans, EN, JA and KO ones ask for a full Overclock Charge. Harmonic Response has the data's 25s cooldown from its end, which the text leaves out. Impetus Surge is the text's 8s (data 10s, 15s once Helix Turbine starts), Fire Support its 20% (data 30%) and Helix Turbine its 2000 STA and 2 hits (data 1500, up to 4) |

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
| Lucy | the time the player takes to pick in her Liberation's Quick Hack menu, up to 10s inside the time stop |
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

## hit order
That the server settles a hit's damage ahead of the buffs sent behind it is read from the client's side only
(`docs/engine.md` # sides of a press): its code isn't shipped. What points to it: requests and buffs share one ordered
batch (`CombatMessageModel.MessagePack`), into which `CombatNet` puts a message set aside ahead of the one that names it,
and the client leaves a self-spending stat row's stack to the server. No recorded server damage log to test it with.

## statuses
The Negative Status ladders' motion values are the old migrated sheet's. Glacio Chafe deals each gained stack's own rung,
and neither clears nor freezes at its cap. Fusion Burst has no 0.2s cooldown, and Spectro Frazzle's 3s per stack isn't
modelled (rotations re-inflict inside it). Aemeath's Mech dodge lengths are the ones for a dodge out of a skill.

## echoes and sonatas
| echo or set | gap |
|---|---|
| Stonewall Bracer | its charge is taken to reach the enemy 3 frames after the press, worked back from the smash's measured 32. its montage launches the contact bullet twice (20000102, from two notifies), each good for one hit: counted once, as in its text |
| Feilian Beringal 2 | its ~12 frames of slow start are worked out from 1's hitlag and the 84 its hit was measured at: whether hitlag carries into the next skill was not traced in the game's code |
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
