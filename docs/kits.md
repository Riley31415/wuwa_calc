# kits
Where each kit's frame data comes from, and what is known to be missing, predicted or left out. Read before trusting or
replacing a number; how each source is read: `docs/resonators.md` # sources.

# frame data
The game's own data is the source of truth (`docs/resonators.md` # sources): a kit's numbers come from `import/`, written
from the live 4.0.0 client (`docs/resonators.md` # generated frames). The last column names the presses still timed by hand,
and the one before it the supporting source they were timed off, to be replaced by the game's:
- **wuwalab**: api.wuwalab.com's ability data
- **iris**: I.R.I.S. (iriscalcs.moe)
- **datamine**: the 3.8.17 client, read in wuwa_extract (`docs/kit_carlotta.md`, `docs/kit_shorekeeper.md`)

Every kit's plain dodges and successful dodges are datamined, by body (`engine/src/engine/resonator.rs`), whatever the rest uses.

| resonator | element | hand-timed off | read from the game |
|---|---|---|---|
| Aalto | Aero | iris | generated from the live 4.0.0 client but Half Truths (Charged), Forte - Mist Bullet |
| Aero Rover | Aero | wuwalab | generated from the live 4.0.0 client |
| Aemeath | Fusion | wuwalab | generated from the live 4.0.0 client but Forte - Seraphic Duet: Tune Rupture |
| Anna | Fusion | iris | generated from the live 4.0.0 client |
| Augusta | Electro | wuwalab | generated from the live 4.0.0 client but Sublime is the Sun |
| Baizhi | Glacio | wuwalab | generated from the live 4.0.0 client but Liberation - Remnant Entities |
| Brant | Fusion | wuwalab | generated from the live 4.0.0 client but Outro - The Course is Set! (S2 Blast) |
| Buling | Electro | wuwalab | generated from the live 4.0.0 client |
| Calcharo | Electro | iris | generated from the live 4.0.0 client but Forte Heavy - Death Messenger (S6 Phantom) |
| Camellya | Havoc | wuwalab | generated from the live 4.0.0 client |
| Cantarella | Havoc | wuwalab | generated from the live 4.0.0 client but Liberation - Diffusion, Intro - Dreamweaver, Basic - Dreamweaver |
| Carlotta | Glacio | datamine | generated from the live 4.0.0 client but Outro - Kaleidoscope Sparks |
| Cartethyia | Aero | wuwalab | generated from the live 4.0.0 client |
| Changli | Fusion | wuwalab | generated from the live 4.0.0 client |
| Chisa | Havoc | wuwalab | generated from the live 4.0.0 client but Basic - Unseen Snare (S1) |
| Ciaccona | Aero | wuwalab | generated from the live 4.0.0 client but the song's ticks of Singer's Triple Cadenza |
| Danjin | Havoc | wuwalab | generated from the live 4.0.0 client |
| Denia | Fusion | wuwalab | generated from the live 4.0.0 client but Banish 2's hit |
| Electro Rover | Electro | wuwalab | generated from the live 4.0.0 client but Forte Skill - Thunder Bane |
| Encore | Fusion | wuwalab | generated from the live 4.0.0 client |
| Galbrena | Fusion | wuwalab | generated from the live 4.0.0 client |
| Havoc Rover | Havoc | iris | generated from the live 4.0.0 client |
| Hiyuki | Glacio | wuwalab | generated from the live 4.0.0 client |
| Hsin | Electro | wuwalab | generated from the live 4.0.0 client but Basic - Illumining Form: Modular Heartlock, Liberation - Soaring Pillar |
| Iuno | Aero | wuwalab | generated from the live 4.0.0 client |
| Jianxin | Aero | iris | generated from the live 4.0.0 client |
| Jingran | Fusion | wuwalab | generated from the live 4.0.0 client but Liberation - Chimei Wangliang |
| Jinhsi | Spectro | wuwalab | whole kit, generated from the live 4.0.0 client |
| Jiyan | Aero | iris | generated from the live 4.0.0 client but Outro - Discipline (Coordinated Lance) |
| Lily | Spectro | wuwalab | generated from the live 4.0.0 client but Wake Up and Into the Dream Cradle's length and priority |
| Lingyang | Glacio | wuwalab | generated from the live 4.0.0 client but Pole Hop |
| Lucielle | Spectro | iris | generated from the live 4.0.0 client |
| Lucilla | Glacio | wuwalab | generated from the live 4.0.0 client |
| Lucy | Spectro | wuwalab | generated from the live 4.0.0 client |
| Lupa | Fusion | wuwalab | generated from the live 4.0.0 client |
| Luuk Herssen | Spectro | wuwalab | generated from the live 4.0.0 client but Ichor Blade |
| Lynae | Spectro | wuwalab | generated from the live 4.0.0 client |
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
| Spectro Rover | Spectro | wuwalab | generated from the live 4.0.0 client |
| Suisui | Glacio | wuwalab | generated from the live 4.0.0 client but Outro - Plume Step |
| Suoming | Electro | wuwalab | generated from the live 4.0.0 client but Liberation - Blight Rain, Miasmic Thunder |
| Taoqi | Havoc | wuwalab | generated from the live 4.0.0 client |
| Verina | Spectro | wuwalab | whole kit, generated from the live 4.0.0 client |
| Waybreaker | Electro | datamine | generated from the live 4.0.0 client but the held Heavy's rounds, the support casts' waits |
| Xiangli Yao | Electro | iris | generated from the live 4.0.0 client but Outro - Chain Rule (Laser) |
| Xuanling | Havoc | wuwalab | generated from the live 4.0.0 client but Liberation - Shadow of Xuanling, Liberation - Shadow of Xuanling: Unfaltering (S1), Liberation - Shadow of Xuanling: Strung Notes (S2), Liberation - Shadow of Xuanling: Still as Withered Wood (S6) |
| Yangyang | Aero | wuwalab | generated from the live 4.0.0 client |
| Yinlin | Electro | iris | generated from the live 4.0.0 client but Skill - Electromagnetic Blast, Forte - Judgment Strike, Skill - Furious Thunder (S6) |
| Zani | Spectro | wuwalab | generated from the live 4.0.0 client but Scorching Light and Targeted Action's swap block |
| Zhezhi | Glacio | wuwalab | generated from the live 4.0.0 client but Liberation - Inklit Spirit, Liberation - Inklit Spirit (S5) |

No kit file: Chixia, Yuanwu, Youhu, Lumi.

# gaps
The code carries no comment for these, so an entry goes here when a number is guessed and comes out when it is replaced.

## placeholder frames
| kit | presses |
|---|---|
| Waybreaker | Exploration's Heavy: 3 rounds, on 29, 37 and 45, then the release. the spacing is the game's (`GA_7101_Explore_HoldAttack_Start`: from the start montage's blend-out on, one every 0.12 s and the frame it is re-armed in), how long the player holds is assumed |

## one length only
These presses matched no animation in wuwa_extract's export, so their old single length stands as `end_skill` with no
`chain_frame`. it is mostly the window's start, so a press weaker than what they hold comes out too early and a member
swapped out of one leaves too soon. every echo is the same (its transform's own window is unread), and so are the Tune
Breaks, whose length is their end within 3 frames (Hiyuki's and Aemeath's end 10 later).

| kit | presses |
|---|---|
| Luuk | Forte - Ichor Blade (no rotation uses it) |

## predicted or assumed values
taken as given about the fight or the player:

| kit | value |
|---|---|
| Danjin | S5's bonus below 60% HP is always on |
| Encore | always above 70% HP |
| Sanhua | S3's 35% against a target below 70% HP is taken as 24.5% throughout, 70% of a fight |
| Lucielle | a held Heavy is always let go at Quick Draw: Perfect, the strongest and the one S1 and S4 add to: how long it was held is not a state the presses can tell apart. no rotation plays it: S1's shot is worth less than the 2s it takes, bar 3 of 28 teams at S4 (up to 1.7%) |
| Lucielle | the Liberation's `Need::Least(Forte2, 4.0)` is not in the text, which only says 4 grants the team buffs (S3's, which refills them itself, is a press of its own without it); her Energy Regen team buffs are at their cap (260%) |
| Lucielle | Moby Jr.'s Shock lands 4 of its 5 ticks: the fifth is out of reach from 250 cm |
| Lucilla | Perfect Focus always hits |
| Lupa | Pack Hunt's Overlord/Calamity gate is always met |
| Luuk | the Ichor Blade runs its full 33 ticks, where his next damaging cast would end it: no rotation uses it. Aureole of Execution: Glare is thrown from 443 cm up (wuwa_extract `overrides.json`), which sets when it lands |
| Qingxiao | the target is Overlord or Calamity Class |
| Sigrika | S2's Divergent, gained out of combat, is held from the fight's start |
| Suisui | the Outro always counts as 600 Floral Epistle; her Energy Regen effects are at their cap (260%) |
| Waybreaker | Mechsuit Lv. 20 at Combat Lv. 90, the skills at their cap; Blade Quake leaves out the frame or so of Force Brake a tap starts with; the support casts follow the client's behaviour tree (`BT_EMechaMd10011`): its waits run from each cast's start, not its end, a back dodge at 61 cuts Resonance Smite 2 before its fifth hit, and between two combos it wanders for 1 to 2s at random (`TsTaskBattleWander`), taken as 1.5s; Harmonic Response answers the Intro its own Outro leads to |
| Zhezhi | Stroke of Genius ends grounded, cast in mid-air too (1105120): its ability (`GA_Zhezhi_Skill03`) moves her nowhere, and the fall isn't timed |

still open:

| kit | value |
|---|---|
| Ciaccona | Solo Concert's Aero bonus starts on frame 80 of Basic Attack 4: the game renews it as a 0.5s buff (1407100014), and what first puts it on isn't exported. S6's first wave, on 72, comes before it |
| Aalto | a Mist Bullet's flight is that of the avatar's identical bullet |
| Aemeath | S2's +20% a Tune Rupture instance, 5 stacks for 1s, runs on the server (1210062003, effect 128): it is averaged over the instances, 40% for 5 and 70% for 10. It is added to Rupturous Trail's 4% a stack, but the two have keys of their own (3 and 2, 1210072021): whether the server adds or multiplies them is not in the client |
| Lingyang | the frames of the Pole Hop are read by hand, not exported: a direction held hops him from raw frame 50 of Striding Lion and Mountain Roamer, 57 and 56 with their hitlag. The hop itself is not timed, since any press cuts it |
| Luuk | S6's "ignores the max stack limit" is taken as +2 to the Interfered cap: the client holds only the 2 (1510010132, effect 109), the server runs it |

swap-ins, every kit (`docs/resonators.md` # swap-ins), from the 4.0.3 beta client:
- one with a skill of its own (Baizhi, Carlotta, Encore, Taoqi, Verina, Zhezhi) is taken to chain into what the pressed
  stage with its damage does; Baizhi's into Basic 1
- Carlotta's banks no Moldable Crystals, as its damage rows have none: not seen in game
- Aalto's and Mortefi's mid-air ones (1403062, 1204050) have no frames in the export: they take the pressed one's
- Waybreaker's is predicted: the client has no blueprint for a mech
- a move's stay on the field (`field_frames`, `docs/resonators.md` # frames) is unread where the press matched no
  animation, or its hits are more than 3 frames off the export's: it is `end_skill` there
- one who swaps out after the next-attack window closes but before the move ends stays to its end, not to
  `field_frames`: one number a press can't say both

## departures from the game
| kit | what differs |
|---|---|
| Rebecca | both Intros share a 24s cooldown the game does not have (1308501 and 1308511 list none): it keeps her from arriving before Hot Hand is back at 120, which her rotations count on. Only five teams at S6R5 ever meet it |
| Waybreaker | its echo and sonata are empty pieces, and its weapon is the mechsuit at Lv. 20: what `mechapropertygrowth` (cap 7) and `MechaLevel` 20 add to its base stats |

## where the game's code and its text differ
the kit does what the code does: these are not errors to correct from the text.

| kit | what the code does |
|---|---|
| Aalto | the Mist stands 3s, not 1.5s: the Skill and Basic Attack 4 lay the same gate (bullet 1403004003), open 0.1s after its spawn on 8 and 24. The Skill's Mist Avatar is the one that lasts 8s |
| Augusta | Sword of Eternal Oath hits 10 times where the text lists 8: `GA_Aogusita_SpSkill` launches bullet 1306640001 (700 cm wide, two hits) as it starts, on top of the animation's |
| Cantarella | Hazy Dream lasts 6.7s, not 6.5s: 0.2s in which nothing breaks it (buff 1607210101), then 1s and 5.5s (1607210102, 1607210103). S6's holds off for 1.2s (1607210201, 1607210202) all but the hits that inflict it. A teammate's hit removes it with no Jolt (passive 1607301105) unless it is Coordinated, a Utility's or one of Hecate's (`SubType` 3001), a field's or a summon's included: a bullet belongs to whoever put it out |
| Calcharo | the normal Intro (1303603) starts and casts Necessary Means (1301410) at once: an Auto press after a 0-frame Wanted Outlaw. Both are Intro casts, so what counts skill starts (Kumokiri) counts two; what counts arrivals (`QteGoBattleTrigger`: Lily's Dream Aroma, Suisui's Enrichment, Buling's Thunder Spell, Lupa's Pack Hunt, Augusta's Ruler's Realm) counts one |
| Hsin | Tides of Succession's Electro Rover clause runs 30s (buff 1311500135), not the text's 7s |
| Jinhsi | the mid-air Incarnation - Heavy Attack deals Basic Attack DMG (1304106001 and 1304106002 are `Auto`), which the text does not say |
| Jiyan | S5 adds 120 points to the Outro lance's multiplier, for 433.40% (bullet 1404009015): x1.38, where the text's "gains an additional DMG Multiplier of 120%" can be read as x2.20 |
| Lingyang | Diligent Practice opens on any skill of the basic genre that starts in Striding Lion (buff 1104011001, tag 激活空战状态 from frame 24 of the entry): the Pole Hop (1104051, genre 0) opens it, Glorious Plunge and Striding Lion don't. The hop ignores priority (`GA_Lingyang_AirAtt` OnTick ends the skill once 可跳桩 is up) and holds 2, so Mountain Roamer cuts it from its first frame: eight a Striding Lion at the usual input precision, nine with presses within 6 frames. Feral Gyrate holds 4 to its last hit, so Mountain Roamer can't cancel it. Under 10% Lion's Spirit both buttons give Stormy Kicks (`BP_InputComponent_Baihu`), which leaves no fifth pair of the two |
| Lingyang | Lion's Pride is a 50% Intro DMG Bonus (`DamageChangeQTE`, 1104010001), adding to his other DMG Bonuses |
| Phoebe | Silent Prayer is an aura on the enemies around the one on field, 30s (1506000111 puts 1506000112 to 1506000114 on them every 0.2s), so the whole team's Spectro Frazzle gains from it, where the text gives it to the incoming Resonator |
| Suoming | a Thunder Crest a second, six at most: damage on field holds a 3s buff that calls one each second (1312006013), and the Outro's 8s hold six charges (1312006011). Its damage row (1312071002) is not marked Coordinated, where the text calls it one |
| Waybreaker | Resonance Overrun's 80% Amplification comes with every Barrage: an unconditional start buff of the skill, where the full zh-Hans, EN, JA and KO texts ask for a full Overclock Charge. Harmonic Response has a 25s cooldown from its end (7101010003). Impetus Surge is 10s, then 15s from the first Helix Turbine (7101360001, 7101360002), where the text has 8s. Helix Turbine costs 15 STA (7101360010) and hits four times for 7.64%, where the text has 20 and 7.64%+5.09%: no bullet names the row of the 5.09% (7101260107). Kinetic Fusion 2 fires twice (its montage sends the fire event on 14 and 24, `GA_7101_Explore_NormalAttack_01` shoots on each) and Heavy Boom's follow-up hits four times (7101260104: 4 hits 0.1s apart in a 0.3s life), where the text has one shot and three hits. Charged Round's cooldown is 10s, where the text has 5s; it fires its 8 missiles from a charge of 1.2s. Heavy Boom gives 10 Concerto (710130002), not in the text; the 5 the text gives Helix Turbine and Blade Quake has no buff or damage row behind it, so the kit gives none. Fire Support is one unconditional 30% (710130004), where the text has 20% and 10% more behind a Shield; nothing in the exports or the config databases names what grants that row |
| Xiangli Yao | S5 adds 222 points to Chain Rule's multiplier, for 459.63% (bullet 1305090012): x1.93, where the text's "increased by 222%" reads as x3.22 |
| Zani | Inferno Mode's x1.25 is on Basic Attack 1 to 4 and Breakthrough alone: her dodge counter and mid-air attack keep their normal damage rows (150700501 to 150700503, 150760101) |

real zeros, not gaps: Sanhua's Ice Thorn burst (Concerto), Verina's Photosynthesis Mark tick.

## not modelled
presses and effects no kit has:

| kit | effect |
|---|---|
| Aalto | the 1.5s Mist his Intro lays as it starts (1403070011): where he ends up against it isn't in the export |
| Brant | the Slash of a Grapple that misses |
| Calcharo | a second Extermination Order 3 (1301640, two hits): no input, skill or buff in the exports casts it |
| Cartethyia | the transform Liberation's HP cost |
| Chisa | Retraction and lock-on; Thread Withdrawn. Death Snip can be held longer: the kit steps up a level as soon as `GA_Sp_Dash_Hold` opens it, 26 frames in and then 16 |
| Encore | S2's Energy on Wooly Strike: only Energetic Welcome pays it |
| Jiyan | Windborne Strike |
| Lily | Dreambind's continuous 19.89%: its tick rate isn't published |
| Lucy | the time the player takes to pick in her Liberation's Quick Hack menu, up to 10s inside the time stop |
| Lupa | S6's Climax without Burning Matchpoint |
| Lynae | True Color: following Leap 3 stands in for its 3 points |
| Phoebe | Prayer: nothing holds Absolution Litany or Utter Confession to its 120 points, 24s of regen |
| Rebecca | Overload |
| Waybreaker | Force Brake; Overclock Charge and Altered Overdrive (about ×2 on every damaging move but the Tune Break, no move of its own): one target gives under a third of a bar in a fight; flight; Tracer Flare and Charged Round share a cooldown group (710134), and have one each here. A plain dodge can't be pressed in Impetus Surge: Dodge is always the held one, which goes into Helix Turbine after its 0.2s (`BP_Input_MechaMd10011`) |
| Xiangli Yao | Dodge Counter - Unfathomed |

trigger cooldowns nothing enforces, so an effect triggered again inside one is overpaid:

| kit | effect | cooldown |
|---|---|---|
| Augusta | S6's Crown of Wills | 1s |
| Buling | S2's Energy | 24s |
| Encore | S2's Energy | 10s |
| Jiyan | Discipline's lances | 1s |
| Lucy | Data Crash | 8s per target |
| Mortefi | S2's Energy | 20s |
| Rebecca | Meltdown | 8s per target |
| Rover (Havoc) | Bleak Crescendo's Energy | 1s |
| Xiangli Yao | Chain Rule's lasers | 2s |

answers to an enemy's attack, which never comes here:

| kit | effect |
|---|---|
| Hsin | S1's Radiance Ward |
| Mornye | Expectation Error's Parry: a rotation names Optimal Solution itself |
| Taoqi | Strategic Parry, though 3s of Rocksteady Defense casts it too |
| Waybreaker | Force Brake's parry; Fire Support's parry assist |
| Zani | Pinpoint Strike |

## stamina
| kit | gap |
|---|---|
| all | entering the air within 1.2s of a forward dodge drains 1000 a second for 1.5s and stops the regen until the landing (wuwa_extract `docs/skills.md` # Stamina): not modelled, no rotation jumps out of one. How long an emptied bar stays shut is taken as 2s: buff 3023 scales its length by attribute 72, whose value isn't traced |
| Camellya | suspended in mid-air, her Blossom Mode drains 500 a second between presses, and each press costs 500 (skills 1603211 to 1603215): not modelled. Only Crimson Blossom cast in mid-air gets there, which no rotation does |
| Cantarella | mid-air Phantom Sting pays its 500 from a hook, so it doesn't hold the regen as the cost of its own skills (1607021 to 1607023) does |
| Iuno, Mornye | Meandering's 1000 and Wide Field Observation's 500 a second drain only while moving between presses: not modelled |
| Rebecca | Heavy - Huntress held out of a Tactical Dodge pays its 2000 and gets it back, so it holds the regen where the free one doesn't |

## hit order
That the server settles a hit's damage ahead of the buffs sent behind it is read from the client's side only
(`docs/engine.md` # sides of a press): its code isn't shipped. What points to it: requests and buffs share one ordered
batch (`CombatMessageModel.MessagePack`), into which `CombatNet` puts a message set aside ahead of the one that names it,
and the client leaves a self-spending stat row's stack to the server. No recorded server damage log to test it with.

## statuses
The enemy's status rows are buffs 10011000 (Glacio Chafe), 10021000 (Fusion Burst), 10031000 (Electro Flare), 10041000
(Aero Erosion), 10051000 (Spectro Frazzle) and 10061000 (Havoc Bane): every ladder, cap, length and period in `mechanics.rs`
matches them. What they trigger runs on the server (the C# `Abnormal*` effects are empty), so the rest is read from the
rows, `BaseBuffComponent` and the glossary (Term850008-850013).

| status | gap |
| --- | --- |
| Roccia | Super Attractive Magic Box's 100 points of Havoc DMG are the text's: no damage row or buff of hers has them |
| Glacio Chafe | the freeze at its cap is read as 4s at 10 stacks up to 5.5s at 13, the row's second parameter: Term850010 has it grow with the stacks, where its buff 10011001 is a flat 2s. every target is taken to freeze: no monster asset or config table was found granting immunity |
| Glacio Chafe | stacks laid together deal a rung each. where they overshoot the cap, one rung too many is paid |
| Fusion Burst | the 0.2s cooldown (`ExtraEffectCD`) isn't modelled: no S0R1 team reaches the cap twice within 344 frames |
| Aemeath | the Mech dodges (`Body.FemaleZ2`) end at 13 back and 12 forward, right out of a skill (12102801, 12102802). Outside one (12102815, 12102816) they run to 17 and 16: no rotation uses one |

## echoes and sonatas
| echo or set | gap |
|---|---|
| Capitaneus | its 4 follow-up hits all land on 87, as timed by hand: the export finds 2 of them, on 87 and 93, where the text has 4 |
| Myriad Snare: Rustfire Chassis | crushes 5 times, as timed by hand: the export's bullet lands 19 |
| Lady of the Sea, Nightmare: Feilian Beringal | the small hits, 13.68% ten times and 21.88% five times, are in the text and not in the export: their frames are timed by hand |
| Empyrean Anthem | takes a Coordinated crit: full uptime is assumed, so every Coordinated hit gives it. what else asks for a crit in the game's rows (requirement 6) is taken as always met too |
| Thundering Mephis | its last stage has the 5 thunder strikes the export finds, 31.56% each: not checked in game, and no kit wears it |
| the rest | an echo with `"buffs": true` in `import/gear/` that no kit wears is not written, nor are some weapons: using one takes writing its buffs (`docs/rust.md` # gear). wuwa_extract's `publish.py --show <name>` says what it does |
| Stonewall Bracer | its montage launches the contact bullet twice (20000102, from two notifies), each good for one hit: counted once, as in its text |
| Tempest Mephis | the 4 strikes are the first bolt's and the three it chains (28000403 on 46, then 18 apart), as hand timing has them. the montage has three bolts more, on notifies whose trigger chance is 0: left out, though Baizhi's basics have the same 0 and do hit. no kit wears it |
| Collapsar Blade | predicted: 61 shots, the client's looped animation (8 every 40 frames) over its 300, each landing 2 frames on from 250 cm. the last starts within a frame or two of the mode's end, so it may be 60. unseen in game |
| Collapsar Blade, Nebulous Cannon | their pairing isn't modelled, since it needs a second equipped echo: each looks for the other's tag (buffs 200116, 200117001-7), for the alternating casts, Collapsar's Spectro and Dyad Origins (+10% a stack to 6, 8s). Nebulous Cannon has the pair's 2 charges all the same. Dyad Origins (200117005) names Collapsar's lone bullets, not the ones it fires when paired |

## weapons
| weapon | gap |
|---|---|
| Meow | the 10% Max HP loss isn't checked: each of Lucielle's is 15% |
| Old Fang | the Lawless Zone clause is left out: region-locked |
| Ocean's Gift | not a gap: its text says one stack a second, but its row (110018010) has no cooldown, where its sister weapons' have 1s. the row's is kept |

# vigor
What the Account page's best lineup spends (`web/page/state/lineup.ts`), from Endstate Matrix, in live 4.0.8:
- `NewTowerParam` gives a resonator 1 Vigor (`DefaultMaxEnergy`) and lists those with 2 (`MaxEnergy`). A fight costs each
  member 1 (`DefaultCostEnergy`), and Singularity Expansion has no limit on teams (`NewTowerLevel.TeamLimit` 0)
- the forms of Rover share one Vigor: `WheelTowerData.CheckMainCharacterCorrect` turns the id of any form into the one
  in use
- left out: the 1 extra Vigor a phase lends one resonator (`SpecialUpRoleIds`, Rebecca in cycle 10), since it changes
  with every phase, and Computational Support, which spends three resonators' Vigor on a buff
