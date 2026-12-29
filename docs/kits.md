# kits
What each kit still has by hand and why, where the game's code and its text differ, and what is missing. Read before
trusting or replacing a number; how each source is read: `docs/resonators.md` # sources.

# frame data
Every kit's timing and hits come from `extract/data/`, written from the live 4.0.0 client (`docs/resonators.md` # generated
frames). Plain and successful dodges are read from the client too, by body (`engine/src/engine/resonator.rs`). This
section lists what a kit writes itself. The hand times came from wuwalab or iris, unless the row says otherwise.

## by hand, with a reason
| kit | what | why |
|---|---|---|
| Aalto | the 50 frames of the charge; Mist Bullet's first launch and its 12-frame step; Mistcloak Dash's length | the charge: # open. the mist drains one bullet a step |
| Buling, Denia | the frames their fields are launched on, 235 and 145: the pulls count from there | the montages' notifies. the rest is read from `bullets/`. a play's simulation stops 20s after its montage, so the import has 7 of Denia's 8 pulls, 9 of 10 with S4 |
| Ciaccona | the frames of the song's ticks | the numbers are the import's (`bullet 1407200010`), whose frames count from its own launch |
| Jingran | Chimei Wangliang lands 33 frames after the heavy's first hit | the median flight of a ghost launched at random within 600 cm of the target (`DA_GhostMove`, 0.9s at most), worked out against the Matrix Mimic: 10% of them land by 6, 90% by about 40 |
| Lily | Into the Dream Cradle's length and priority | the kit holds Slumberland as one press, which Wake Up cuts short |
| Lingyang | the Pole Hop: 57 in Striding Lion, 56 in Mountain Roamer | a direction held, no press of its own. read by hand: raw frame 50 of both, plus their hitlag. the hop itself is not timed, since any press cuts it |
| Mortefi | the 47 frames of the charge; mid-air Impromptu Show's length | the charge: # open |
| Phrolova, Shorekeeper | the frames of Whispers in a Fleeting Dream, Apparition of Beyond and Flare Star Butterfly | the numbers are the import's. the butterfly's launch is random: the export marks its 38 as unsure, the kit has 36 |
| Qingxiao | the hits of Ephemeral Transcendence | the export's plays (1413080, 1413081) have none |
| Rebecca | the 12 frames between volley shots; the turret's spacing | the volleys' numbers are the import's, one bullet entry a volley. the turret shoots 54 times, 16 with Lucy: its skill starts its own 14s or 4s buff (`GA_Rebecca_ExitSkill_Jiqiangta`), and hitlag stretches 12 frames to 15.6 |
| Sanhua | the Ice Bursts' waits: Thorn 75, Prism 62, Glacier 75 | the numbers are the import's, whose frames count from the bullet's own launch |
| Sigrika | the frames of the three Runics | the numbers are the import's, one bullet entry a hit |
| Waybreaker | Exploration's held Heavy: 3 rounds fired on 29, 37 and 45, then the release | how long the player holds is assumed. the spacing is the game's (`GA_7101_Explore_HoldAttack_Start`: from the start montage's blend-out on, one every 0.12s and the frame it is re-armed in) |
| Zani | Scorching Light's 30 for a tap, 78 for a hold | how long the player holds |
| Zani | Targeted Action's swap block, 29 | no counterpart in the export |
| Suisui | the 62 frames Drizzle Stance 4 shuts her Heavy for (tag 20964148) | it has no window, which is where the kit ends the tag on the three stages before it. the frames are the montage's, which the import leaves out |
| Taoqi | Rocksteady Shield's tick: a frame before the shield ends | no period of the game's: 1601030002 and 1601030022 only last |
| Luuk | S5's 6s and 3 charges of Golden Reflux | effects of buffs, which the import has not: 1510010090 takes 2s off 1510601's cooldown (`ModifyCd`), 1510010091 adds a charge (`AddSkillLimitCount`) |

fixed damage: a row without a multiplier is left out of the import, so its number is the kit's.

| kit | hit | row |
|---|---|---|
| Chisa | Unseen Snare (S1), 61803 | 1508980011 |
| Galbrena | Hellstride, 666 | 1208066666 |
| Jingran | Shadow Step, 30 and 25 | 1212090101, 1212090102 |

## numbers by hand
multipliers the kit writes itself though they aren't fixed damage:

| kit | hit | why |
|---|---|---|
| Hiyuki | Fine Snow, 10200 | a parameter of buff 1108501133, which the server runs: no damage row |
| Lucy | Multi-threading (SQL) | written over a play's hits |
| Lucy, Rebecca | Nightmare: Adam Smasher as they cast it | rows 28004101 and 28004102 are in no skill's list, so the import would give their level 1 |
| Phrolova | Hecate's moves | Hecate is an entity of its own, whose skills the exporter doesn't follow |
| Roccia | Super Attractive Magic Box, 10000 | only in the text: # open |

lengths alone: Electro Rover (Parry Stance), Hiyuki (Iai Stance), Roccia (Pero, Easy and its loop); dodges of their own:
Baizhi, Calcharo, Camellya, Carlotta, Mornye, Phrolova.

Lucy's rotation waits before Deadlock so that Old Net Deep Dive: Override comes as its cooldown ends. it goes by 315
game frames between the two, measured in the trace (305 with an auto Tune Break between them): the game keeps the
cooldown and nothing of the wait.

## Tune Breaks
written in the engine by weapon class (`engine/src/engine/mechanics.rs`), within 3 frames of the import. one number
stands for the end, the swap block and the time stop. what that leaves off:

| kit | difference from the import |
|---|---|
| Hiyuki, Aemeath | their moves end 11 and 10 later |
| Luuk | his move ends at 190 |
| Hiyuki, Aemeath, Luuk | the next-attack window opens at 90 or 91 |
| Qingxiao | her hits are a frame early |

# gaps
The code carries no comment for these, so an entry goes here when a number is guessed and comes out when it is replaced.

## assumed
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
| Luuk | Aureole of Execution: Glare is thrown from 443 cm up (wuwa_extract `overrides.json`), which sets when it lands |
| Qingxiao | the target is Overlord or Calamity Class |
| Sigrika | S2's Divergent, gained out of combat, is held from the fight's start |
| Suisui | the Outro always counts as 600 Floral Epistle; her Energy Regen effects are at their cap (260%) |
| Waybreaker | Mechsuit Lv. 20 at Combat Lv. 90, the skills at their cap |
| Waybreaker | Blade Quake leaves out the frame or so of Force Brake a tap starts with |
| Waybreaker | the support casts follow the client's behaviour tree (`BT_EMechaMd10011`): its waits run from each cast's start, not its end, and a back dodge at 61 cuts Resonance Smite 2 before its fifth hit. between two combos it wanders for 1 to 2s at random (`TsTaskBattleWander`), taken as 1.5s |
| Waybreaker | Harmonic Response answers the Intro its own Outro leads to |
| Zhezhi | Stroke of Genius ends grounded, cast in mid-air too (1105120): its ability (`GA_Zhezhi_Skill03`) moves her nowhere, and the fall isn't timed |
| Lucy | Network Backdoor (passive 1511710007) comes in the game from a kill of an enemy her Pulse Interference marked: in the Matrix alone, each Netrunner cast is taken as one kill |

## open
| kit | value |
|---|---|
| Aalto, Cartethyia, Iuno, Jianxin, Jinhsi, Jiyan, Lupa, Lynae, Sanhua, Shorekeeper, Verina, Yinlin, Yuanwu, Zhezhi and others | their cutscene camera refuses the swap keys longer than the tag the import has (`docs/engine/transitions.md` # blocks), so a swap straight out of it can come up to 40 frames early. held, 2694 of 15786 solves move, by -0.59% where they fall. left out until a cut ends the swap block in the engine: before that, Stonewall Bracer out of Lynae's Liberation (Mornye / Lynae / Jingran) fails |
| Aalto, Mortefi | the charged shot's 50 and 47 frames: the charge completes about 44 and 42 frames after the aim starts (bullets 1403040022 and 1204008022 send the event), and the rest, release to shot, isn't traced |
| Lucielle | Wave Chaser 3's hit on 98 rests on wuwa_extract's `overrides.json`, which has bullet 1513105004 fly 11 frames (from iris). the 4.0.8 hotfix changed its speed (6500 to 21666, now on a curve) and its life (1.25s to 0.35s), so the 11 is in doubt |
| Calcharo, Encore, Iuno | their Outros' hits launch when the next Intro hands over (its `qteFrames` in the import): the engine counts them from the Outro's own cast |
| Aemeath | S2's +20% a Tune Rupture instance, 5 stacks for 1s, runs on the server (1210062003, effect 128): it is averaged over the instances, 40% for 5 and 70% for 10. it is added to Rupturous Trail's 4% a stack, though the two have keys of their own (3 and 2, 1210072021): whether the server adds or multiplies them is not in the client |
| Baizhi | the Remnant Entities' hits count from bullet 110360200's launch, 6 frames of flight. in the game it leaves an orbit 1 m round whoever is on the field, at 20 m/s: about 3 frames either way. each link of its chain can also start up to a tick late (`BulletMoveSystem.UpdateLiveTime`). a recording of the Liberation would settle both |
| Sanhua | what starts `GA_DestoryBullet` (skill 1102050) and its `_Vision` one (1102062) was not found: her buffs, passives, skills, bullets, montages and abilities name neither. it matters only if one breaks her ice outside Detonate |
| Aemeath | the Mech dodges (`Body.FemaleZ2`) end at 13 back and 12 forward, right out of a skill (12102801, 12102802). Outside one (12102815, 12102816) they run to 17 and 16: no rotation uses one |
| Brant | S2's blast answers a hit of the game's skill genre 2, taken as every teammate's `Cast::Skill`: not checked teammate by teammate |
| Ciaccona | Solo Concert's Aero bonus starts on frame 80 of Basic Attack 4: the game renews it as a 0.5s buff (1407100014), and what first puts it on isn't exported. S6's first wave, on 72, comes before it |
| Iuno | From Gloom to Gleam lands at the handoff, as when she leaves during Absolute Fullness (`GA_ExitSkill_Younuo`). left at any other time, as 14102's S6 rotation does, her own montage lands it on 41 (1410701) |
| Luuk | S6's 2 extra Interfered stacks are counted in his own Tune Strain payout alone: 1510010132 (effect 109) is a further effect of 1510010131, and the text has only his damage count them. the server runs it |
| Carlotta | Final Bow's 80% is from the text: 11070620020 and 11070610010 carry the state, but no buff row holds the 80%. her buff rows were searched, the damage formula was not |
| Hiyuki | the Iai Stance is kept at 100 Frostheart or more: in the game it also ends when a stance dodge or an Iai runs out with nothing following. it only decides which press is valid |
| Lupa | Set the Arena Ablaze (12076120001) is removed when the Dance (1207513, 1207612) ends with her on the field (`SkillEndBuff` 12076120004), so it stays only if she leaves during it. the kit always gives it: every rotation swaps out right after the Dance |
| Lupa | Wildfire Banner's 8s run from the cast: the game's start 6 to 38 frames into it, by a montage notify |
| Jingran | S2's Netherworld's Boon runs its 4s from the fight's first frame: the game's start on entering combat (1212900204) |
| Aemeath | Instant Response's and Brilliance's Synchronization comes in the game as the released heavy starts (20000, 10000): the kit pays it at the press's cast, when the charge starts |
| Aemeath | the Fusion Burst check (1210072005) ticks at once, as its row says (`ticksAtOnce`), then every 0.2s. its effect (121) runs on the server's own timer, on a buff the enemy has from the start of combat: the first tick finds no stacks, and only shifts the phase of the 0.2s grid, which depends on when combat began |
| Suisui | Roaming Transcendent's 12% is paid for 30s. in the game it asks for Reflecting Shadows (1110100730), 6s from the Outro and again from each Plume Step (12s from the third with S1), so without S1 it can end about 6s sooner. when a Plume Step's touch lands was not traced |
| Suisui | Enrichment is 2 stacks the team shares: in the game each teammate holds one (1110100101) |
| Yinlin | Electromagnetic Blast is given at the Basic's cast: in the game her ability listens for a hit |
| Augusta | what her stance windows give lasts, in the game, until a dodge or leaving the stand, then 2s: the kit has no such 2s |
| Calcharo | S4's row (1301600007) is given by the Outro's chain, at a moment that was not found: the kit gives it at the cast |
| Suoming | Seal Master's 5 Concerto is paid at the cast, where the text says on hit. the text's "every 25s" (Inherent, S3) has no cooldown on their passives, and the kit has none |
| Hsin | a Heartlock bullet (1311200105) lives 2.8s: the kit has no such time |
| Waybreaker | Helix Turbine's count (7101360008) has 5 stacks in the game, 4 in the kit |
| Changli | S2's Pursuit of Desires is given by the Enflamement bullets of Conquest and Charge (1205005011, 1205005110). what gives it for Radiance of Fealty was not found: the kit gives it at the cast, from the text |
| Lupa | Burning Matchpoint's +500% Wolflame: 12070000110 to 12070000112 give 25, 50 and 75 where 12070000100 to 12070000102 give 5, 10 and 25, so the third is x3, not x6. what gives either set was not found, and the kit keeps the text's |
| Denia | what gives Entropy Shift: Stagecraft Form (1211400001, 1211400004) outside S1 was not found: the kit gives it at Final Act: Breakdown Form's cast |
| Denia | S6's Fusion Burst from the Erosion Field runs on the server (effect 121 of 1211702602): the client holds its limits alone. the kit has it once until Final Act: Breakdown Form hits again, as the rows (1211702612, 1211702622) and the text both say; the reset's own 2s cooldown is not modelled |
| Qiuyuan | Quietude Within comes once every 22s (1411800103, started by 1411800104): the kit leaves the cooldown out. his main-DPS rotation enters Inksplash of Mind again after 21.5s, so with it 17 solves of 4 teams can't play it: Straw Cape in Drizzly Rain finds his Concerto Energy short |
| Qiuyuan | Inksplash of Mind running out by itself empties Swordster's Soliloquy (1411800002) and sets off S6's blast (passive 1411000002): the kit does neither, and every rotation spends it with To Sacrifice |
| Qiuyuan | Bamboo's Shade starts its 30s as Swordster's Soliloquy rises past 400 (1411100008): the kit starts it again on every press from 400 on |
| Qingxiao | Gathered Mind puts Mindlock on with the first damage dealt to the target (passive 1413700507): the kit has it on from the fight's start |
| Cartethyia | Manifest running out by itself leaves her Erosion interval on the target until her next swap or Blade of Howling Squall: the game's (1409201022) goes within 0.5s. every rotation ends it with the Blade |
| Aalto | the Mist Avatar draws fire for 7.8s from its appearance (1403020020), and stands for 8s (1403020060): the kit has 8s from the cast |
| Aalto | Gate of Quandary's ATK and S6's Crit. Rate are shared to the team in the game (1403080001, 1403906011), on bullets that pass the gate: the kit pays Aalto alone |
| Iuno | S4's shield for the team (1410010341) isn't given to the teammates, so an effect that asks for a shield doesn't see it |
| Phoebe | Silent Prayer's aura (1506000111) also goes with a tag (角色.3f9237d8.逻辑.9f89f980), which looks to come with her entering Absolution: not modelled, as when it is put on wasn't traced |
| Cantarella | S3's Liberation puts Mirage on at its cast, where the game does at 214, the end of its time stop (`AM_Burst01`) |
| Danjin | Vindication's +10 Energy at the cast is row 1602901002, which asks for a tag only 1602901001 gives, and nothing exported gives that one: it may not happen in the game |
| Xuanling | Melody's 20% Energy Regen is for Basic Attack 1 to 4 of either stance alone (1610006031): the kit pays it on her plunges and Dodge Counters too. no rotation plays one |
| Phrolova | Hecate's first attack after Waltz of Forsaken Depths comes at its end, 240. in the game the Waltz has her play 1608941 (`AM_Show`) from 232, whose priority drops from 5 only 30 frames in, so an attack (priority 2, enhanced 4) can't start before 262 unless the time stop holds that clock another way |
| Phrolova | Hecate's montages (`BP_Fuluoluo_HekateBurst`, beta 4.0.3) drop their priority at 34 (1), 40 (2), 90 (Strings), 70 (Winds, Cadenza); the kit starts the next at 40, 49, 91, 71. `GA_Fuluoluo_Burst` starts the next on the first tick she has none of the tags of an attack (大招普攻中 goes at 34 on Hecate 1, 74cf031f at 40; 大招技能中 at 90 or 70), at least 0.35s after the last basic it commanded. whether that tick or a swap comes first inside one tick isn't determined |
| Camellya | the 10 Pistil steps are counted from a full bar. in the game what is over carries through an Intro (SpecialEnergy3, reset by Ephemeral and Perennial alone) |
| Camellya | S3's ATK and the -100% Energy stay 0.1s after Sweet Dream is emptied (1603000005): not modelled |
| Lucielle | her Dodge Counter plays one of two montages at random (`GA_Luxier_QTE`, 50 in 101): the kit has `AM_LinitAttack`, 32 Forge Energy; `AM_LimitAttack_2` gives 15. no rotation uses it |
| Lucy | Algorithm Compaction lasts 8s from Deadlock. in the game the state (1511200100) has no time of its own, and Multi-threading starts an 8s drain of Root Access that ends it (1511400000): only its Spectro bonus is 8s |
| Lily | Woven left on a swap ends at once in the game (`GA_Lili_ChargeAttack01`, tag 前台不受控制). here it plays on to its end. no rotation does it |
| Vow for Tomorrow | the team's DMG Bonus is 0.01% for every 0.1% of the wearer's Energy Regen, 25% at most (31000040006-31000040011): the kit pays the full 25%, which takes 250% |
| Cartethyia, Yinlin | the last two hits of Blade of Howling Squall (304 and 315, the skill ends on 302) and the last of Lightning Execution (97, ends on 94) land after the skill has ended: uncut or left on a swap, the kit still pays them the crown and Deadly Focus, as an uncut press ends on its last bullet (`docs/engine/fight.md` # sides of a press) |
| every kit | a buff that pauses (`docs/engine/fight.md` # timers) also slows with its holder's hitlag, and the enemy's stands still in a motion stop: neither is modelled. what the server does with a buff's time under a stop (`RTimeStopPush`, `RTimeStopAnimPush`) isn't in the client |
| Mortefi | S1's Marcato has a 0.35s cooldown (1204010002) the kit leaves out |
| Mornye | Rest Mass Energy and Relative Momentum are one bar in the game (attribute 62), two here. the game empties it on landing out of Wide Field (skill 1209202, buff 12090000203) and when Wide Field's 30s run out; here Relative Momentum left over stays for the next Wide Field. what a swap out leaves on the bar isn't traced |
| Mortefi | S2's Energy is also refused while he holds a tag whose source isn't found |
| Roccia | Super Attractive Magic Box's 100 points of Havoc DMG are the text's: no damage row or buff of hers has them |
| Verina | her grounded Heavies (1503608, 1503609) leave out the dash that begins them when it hits (1503607, 1503105): the frame it lands on at 250 cm isn't read. no rotation plays them |

## swap-ins
every kit (`docs/resonators.md` # swap-ins), from the 4.0.3 beta client:
- one with a skill of its own (Baizhi, Carlotta, Encore, Taoqi, Verina, Zhezhi) is taken to chain into what the pressed
  stage with its damage does; Baizhi's into Basic 1
- Carlotta's banks no Moldable Crystals, as its damage rows have none: not seen in game
- Waybreaker's is predicted: the client has no blueprint for a mech
- a move's stay on the field (`field_frames`, `docs/resonators.md` # frames) is `end_skill` where the press names no
  play
- one who swaps out after the next-attack window closes but before the move ends stays to its end, not to
  `field_frames`: one number a press can't say both

## departures from the game
| kit | what differs |
|---|---|
| Zhezhi | Flourish's +15 Energy (1105001031) is taken on the next Intro's cast: the game gives it with the Outro's buffs (2002202110), as that Intro lands |
| Rebecca | both Intros share a 24s cooldown the game does not have (1308501 and 1308511 list none): it keeps her from arriving before Hot Hand is back at 120, which her rotations count on. Only five teams at S6R5 ever meet it |
| Waybreaker | its echo and sonata are empty pieces, and its weapon is the mechsuit at Lv. 20: what `mechapropertygrowth` (cap 7) and `MechaLevel` 20 add to its base stats |
| Jianxin | a release of the Spiral gives Yielding Pull (1405009) at any frame past 108 of its next-attack window, 0 to 297 (`BP_Input_Jianxin`, 攻击抬起): the kit has none from 241 on, once Outer Shock has begun |
| Jianxin | the game gives a shield as each ring closes (the montage's notifies near frames 7, 111 and 239 of `AM_Attack07_Shield`): the kit gives one on the hits of Outer Shock or Yielding Pull |
| Jianxin | Zhoutian Progress (1405001008) lasts 5s and goes with skill 1405007's tag: the kit gives it no time, and takes it on Outer Shock or Yielding Pull alone |
| Phrolova | when Maestro ends with her on the field the game has her cast Curtain Call by itself (`GA_Fuluoluo_Burst`, `K2_OnEndAbility`): the kit doesn't |
| Phrolova | the text gives no Volatile Notes during Resolving Chord (tag 乐谱锁定): the kit's gains don't stop |
| Phrolova | a tap of the Liberation in Maestro gives Curtain Call (1608302) in the kit too, as the game does on the button's release after the Waltz (`BP_Input_Fuluoluo`, 大招抬起) |
| Lupa | the tap that gives Wolf's Claw right after Firestrike or Wolf's Gnawing (`BP_Input_Lupa`) is only on the held button here |
| Brant | Captain's Rhapsody 2 to 4 are a mid-air press after a Grapple's flip only from 49 on (tag 钩索飞斩派生后空翻), where the kit has them from the chain's 47 |
| Cantarella, Zhezhi | Phantom Sting 1, Perception Drain, Flickering Reverie, Creation's Zenith and Stroke of Genius have no stand, as rotations press them in the air. Cantarella's are other skills there (1607021, 1607221, 1607211) with the same frames; Zhezhi's (1105122, 1105120) hold cast priority 6 for 5 |
| Camellya, Hsin, Ciaccona, Zhezhi | Vining Waltz 1, Illumining Form 1, Quadruple Downbeat and Living Canvas have no stand either: the game has a skill of its own for the air, the same in all the kit reads |
| Phrolova | the game takes a note off her store as `GA_Fuluoluo_Burst` reads it, the kit when its 4s are over: the note in force is the same, the store shows one more. the game's reads are 0.02s after each 4s (1608301004 ticks at once) |
| Roccia | a bounce after Real Fantasy 1 or 2 plays `End_02_LV1` / `End_02_LV2` in the game: the kit plays the plain `End_LV1` / `End_LV2` with relaunch frames 54 and 52 written by hand |
| Buling | no trigram is gained while one of her four heavies plays (1307101021, their `SkillBuff`): the kit has no such rule |
| Buling | Ghost Gate Omen takes one trigram at frame 30 (1307101004): the kit empties the bar at its cast |
| Cartethyia | a Plunging Attack counts and recalls the Sword Shadows as it is cast: the game does 8 frames in (`GA_AirAttack`, on the event `AM_AirAttack_Start` sends) |
| Waybreaker | Resonance Overrun (710130001) and Impetus Surge only stand still off the field in the game: the kit takes them on a swap, as the text says |
| Lingyang | any Furious Punches readies Feral Roars and it stays until cast: the game's needs the one after Basic Attack 4 (tag of 1104048), and only while it plays |
| Lingyang | the dodge counter doesn't ready Furious Punches: the game's second hit does (bullet 1104080002 gives 1104044001) |
| Zhezhi | a Phantasmic Imprint lasts the text's 15s from the cast: the game's can be used for 15.2s from 28 raw frames into its appearance |
| Danjin | Crimson Erosion and Sanguine Pulse stay open until her next other cast, and through a Tune Break. in the game each opens on the tag of the skill before it, which goes as that skill ends |
| Jinhsi | Eras in Unity keeps one cooldown an element and kind. in the game its 3s and 1s passives have one each, so Temporal Bender opens a channel the 3s one has just shut |
| Cartethyia, Ciaccona, Encore, Augusta | the game takes some presses in the window of the skill playing or once it has ended, but the engine's `in_window` never lets one out of a press with no window (`docs/engine/transitions.md` # priority). so these keep to the priority drop: Plunging Attack after Sword to Bear Their Names comes on 55 (60 in the game), Quadruple Downbeat after Basic Attack 4 on 73 (81), and Augusta's Thunderoar: Uppercut on Jump cuts a Basic before its window, as it has to come out of Sublime is the Sun too. Encore's Cosmos Rupture after her Cosmos Heavy is the other way, refused where the game gives it at the end, 45: no rotation presses it |
| Sanhua | Detonate is a hold let go of at any time on the ground: the kit gives it out of four presses |
| Verina | mid-air Basics stop at three until she lands, a dodge between them or not (1503011001): the kit gives a fourth |
| Yangyang | a held Basic gives nothing while one of her heavies plays (1402100 to 1402102, 1402407), so the next waits for its end: the kit lets it out at the window |
| Xuanling | her string's stage and her Bloom count are buffs that outlive the press: the kit keeps the stage only as a chain |
| Camellya | Burgeoning 4 is given after Pruning, whose stand as it ends was not found |
| Aemeath | after Heavenfall Edict: Finale the kit lets the first Basic out about 4 frames early, and Charged II without Instant Response is held 94 frames in the game, longer than the kit's |
| Lucilla | Snapshot 3 also comes on a tap (`BP_Input_Luosela`): which ending it takes, 1109004 or 1109005, was not found, so the kit has the hold alone |
| Phoebe | her heavies and Utter Confession are refused while a stage's wind-up lasts (tag 动作前摇: the first 22 to 65 frames of each of her Basics, counters, heavies and plunge): the kit asks only for the priority |
| Qingxiao | her plunge on Jump asks for Sword Flight (14130020), from her Intro or a forward dodge, gone on the ground: the kit gives it anywhere in the air |
| Zani | in Inferno Mode her Basics are skills of their own, 1507801 to 1507809: the kit plays the normal ones. 1507801 and 1507803 have the same frames, 1507802 ends on 95 for 111, and none gives the first bar |
| Lynae | with S6 her Lumiflow holds 36000 for 12000, and in Kaleidoscopic Parade it fills by 480 every 0.2s while she moves (15090000142), 1440 with S6 (15090000149), and drains as she stands: the kit keeps 12000 and neither. the Leaps never run short of it |

## where the game's code and its text differ
the kit does what the code does, but where a row says it follows the text: these are not errors to correct from the text.

| kit | what the code does |
|---|---|
| Aalto | the Mist stands 3s, not 1.5s: the Skill and Basic Attack 4 lay the same gate (bullet 1403004003), open 0.1s after its spawn on 8 and 24. The Skill's Mist Avatar is the one that lasts 8s |
| Augusta | Sword of Eternal Oath hits 10 times where the text lists 8: `GA_Aogusita_SpSkill` launches bullet 1306640001 (700 cm wide, two hits) as it starts, on top of the animation's |
| Cantarella | Hazy Dream lasts 6.7s, not 6.5s: 0.2s in which nothing breaks it (buff 1607210101), then 1s and 5.5s (1607210102, 1607210103). S6's holds off for 1.2s (1607210201, 1607210202) all but the hits that inflict it. A teammate's hit removes it with no Jolt (passive 1607301105) unless it is Coordinated, a Utility's or one of Hecate's (`SubType` 3001), a field's or a summon's included: a bullet belongs to whoever put it out |
| Calcharo | the normal Intro (1303603) starts and casts Necessary Means (1301410) at once: an Auto press after a 0-frame Wanted Outlaw. Both are Intro casts, so what counts skill starts (Kumokiri) counts two; what counts arrivals (`QteGoBattleTrigger`: Lily's Dream Aroma, Suisui's Enrichment, Buling's Thunder Spell, Lupa's Pack Hunt, Augusta's Ruler's Realm) counts one |
| Havoc Rover | the Outro's field hits 4 times a second apart (bullet 1604009009: 4.0s, one each 1.0s), not every 2s for 6s |
| Danjin | Crimson Light's 10 Ruby Blossom and 8 Concerto come with each of its two stages, from their own effects |
| Havoc Rover | with S5, Umbra: Basic Attack 5 in Dark Surge is another skill (1604012): its 50% more is a hit of its own on 49, and the press ends on 66, not 61 |
| Hiyuki | with three marks a held Basic gives Bitterfrost in the air as on the ground (`BP_Input_Feixue`, 攻击长按), and Iai's cast already gives its mark: Foreclaimed Self 3 can't be held after it |
| Jinhsi | the mid-air Incarnation - Heavy Attack deals Basic Attack DMG (1304106001 and 1304106002 are `Auto`), which the text does not say |
| Jiyan | S5 adds 120 points to the Outro lance's multiplier, for 433.40% (bullet 1404009015): x1.38, where the text's "gains an additional DMG Multiplier of 120%" can be read as x2.20 |
| Lingyang | Diligent Practice opens on any skill of the basic genre that starts in Striding Lion (buff 1104011001, tag 激活空战状态 from frame 24 of the entry): the Pole Hop (1104051, genre 0) opens it, Glorious Plunge and Striding Lion don't. The hop ignores priority (`GA_Lingyang_AirAtt` OnTick ends the skill once 可跳桩 is up) and holds 2, so Mountain Roamer cuts it from its first frame: eight a Striding Lion at the usual input precision, nine with presses within 6 frames. Feral Gyrate holds 4 to its last hit, so Mountain Roamer can't cancel it. Under 10% Lion's Spirit both buttons give Stormy Kicks (`BP_InputComponent_Baihu`), which leaves no fifth pair of the two |
| Lingyang | Lion's Pride is a 50% Intro DMG Bonus (`DamageChangeQTE`, 1104010001), adding to his other DMG Bonuses |
| Luuk | S1's 150% "Mid-air Attack DMG Bonus" does not reach Mid-air Attack - Gavel of Earthshaker: its row (1510010072) lists skills 1510101, 1510102, 1510103, 1510111, 1510112 and 1510401, and Gavel is skill 1510305, which other rows name where they mean it (1510009103, 1510010121). the same in live 4.0.8 and beta 4.0.3 |
| Phoebe | Silent Prayer is an aura on the enemies around the one on field, 30s (1506000111 puts 1506000112 to 1506000114 on them every 0.2s), so the whole team's Spectro Frazzle gains from it, where the text gives it to the incoming Resonator |
| Phoebe | Refracted Holy Light comes from Basic 1 to 3 and the normal Dodge Counter alone (their 对法阵 bullets), and not in a ring's first 1.2s (1506100224) |
| Suoming | a Thunder Crest a second, six at most: damage on field holds a 3s buff that calls one each second (1312006013), and the Outro's 8s hold six charges (1312006011). Its damage row (1312071002) is not marked Coordinated, where the text calls it one |
| Waybreaker | Resonance Overrun's 80% Amplification comes with every Barrage: an unconditional start buff of the skill, where the full zh-Hans, EN, JA and KO texts ask for a full Overclock Charge |
| Waybreaker | Harmonic Response has a 25s cooldown from its end (7101010003) |
| Waybreaker | Impetus Surge is 10s, then 15s from the first Helix Turbine (7101360001, 7101360002), where the text has 8s |
| Waybreaker | Helix Turbine costs 15 STA (7101360010) and hits four times for 7.64%, where the text has 20 and 7.64%+5.09%: no bullet names the row of the 5.09% (7101260107) |
| Waybreaker | Kinetic Fusion 2 fires twice (its montage sends the fire event on 14 and 24, `GA_7101_Explore_NormalAttack_01` shoots on each), where the text has one shot |
| Waybreaker | Heavy Boom's follow-up hits four times (7101260104: 4 hits 0.1s apart in a 0.3s life), where the text has three |
| Waybreaker | Charged Round's cooldown is 10s, where the text has 5s; it fires its 8 missiles from a charge of 1.2s |
| Waybreaker | Heavy Boom gives 10 Concerto (710130002), not in the text; the 5 the text gives Helix Turbine and Blade Quake has no buff or damage row behind it, so the kit gives none |
| Xiangli Yao | S5 adds 222 points to Chain Rule's multiplier, for 459.63% (bullet 1305090012): x1.93, where the text's "increased by 222%" reads as x3.22 |
| Zani | Inferno Mode's x1.25 is on Basic Attack 1 to 4 and Breakthrough alone: her dodge counter and mid-air attack keep their normal damage rows (150700501 to 150700503, 150760101) |
| Qiuyuan | S3's Straw Cape in Drizzly Rain restores its 30 Concerto Energy on To Sacrifice's hit alone (1411932015 on bullet 1411130002), where the text names all three blades |
| Qiuyuan | Flowing Panacea's ATK (1411910002) comes with the Intro, Straw Cape in Drizzly Rain and the Liberation, after an Echo Skill of his own (1411400007): not with every press that gives Swordster's Soliloquy, as the text reads |
| Qiuyuan | S2's 30% Echo Skill Amplification (1411931002) is on every teammate, on the field or off it: Bamboo's Shade itself (1411600005) only on whoever is on the field |
| Denia | 1211700203: its 10 Tune Break Boost goes, by the client's copy of the sum, only to a member over 100% Off-Tune Buildup Rate. the kit follows the text, which always gives 10; the server does the sum (attribute 142), so the client can't tell. to settle: in Tune Strain mode, a teammate who responds to Tune Strain - Interfered at exactly 100% Off-Tune Buildup Rate, one fixed non-critical hit with the target's stacks known, in and out of Entropy Shift. the same damage means the client's reading |
| Jingran | Fortune in Disguise (1212900806): the text's 2.5% is for each stack, and so is the kit's. the client has two copies of the sum, one capping the total and one each stack, and runs neither for this attribute (23): the server does |
| Rebecca | S6 (1308906001) is the one row of policy 10, which the client has no case for: by the text it raises her Basic DMG Bonus from every source by 40% of itself (`raises` in the import). the server does the sum |
| Iuno | S4 gives nobody off the field a stack of Blessing of the Wan Light: 1410010101 can't be put on anyone off the field (`RemovalTagIgnores` 前台, `BaseBuffComponent.CheckAdd`) |

real zeros, not gaps: Sanhua's Ice Thorn burst (Concerto), Verina's Photosynthesis Mark tick.

## not modelled
presses and effects no kit has:

| kit | effect |
|---|---|
| Aalto | the 1.5s Mist his Intro lays as it starts (1403070011): where he ends up against it isn't in the export |
| Aalto | the eight hits (1403020) the Mist Avatar scatters when it is struck (passive 1403021, `GA_Qiushui_SubAttackCheck`): nothing strikes it here |
| Augusta | the Dodge Counters of her other states: 1306710 with the tag 叠层奖励, 1306720 and 1306740 with S叠层满 (`BP_Input_Aogusita`) |
| Brant | the Slash of a Grapple that misses |
| Baizhi, Buling, Camellya, Carlotta, Chisa, Ciaccona, Danjin, Denia, Galbrena, Havoc Rover, Iuno, Jingran, Lingyang, Lucielle, Phoebe, Sanhua, Shorekeeper, Suisui, Yangyang, Zani and others | what a grounded press gives when it is pressed in the air, where the game has another skill for it: the kit's press is valid on the ground alone (`extract/data/inputs/` has the skill) |
| Calcharo | a second Extermination Order 3 (1301640, two hits): no input, skill or buff in the exports casts it |
| Cartethyia | the transform Liberation's HP cost |
| Chisa | lock-on; Thread Withdrawn: parked in the kit, its frames are in the import |
| Chisa | Death Snip can be held longer: the kit steps up a level as soon as `GA_Sp_Dash_Hold` opens it, 26 frames in and then 16 |
| Lily | Dreambind (bullet 151290012): 19.89% every 0.33s, up to 150 times over Slumberland's 50s, only while the player gives a direction and for 10s after. how much a fight gets is the player's |
| Lucy | the time the player takes to pick in her Liberation's Quick Hack menu, up to 10s inside the time stop |
| Lupa | S6's Climax without Burning Matchpoint |
| Luuk | Ichor Blade: thrown by Breach, the Intro and mid-air dodges, 10 fixed damage every 0.15s for up to 5s, until his next damaging skill or he leaves the field |
| Aemeath, Aero Rover, Carlotta, Changli, Danjin, Havoc Rover, Hsin, Iuno, Jiyan, Lingyang, Lucilla, Lucy, Lynae, Qiuyuan, Sanhua, Suisui, Taoqi, Xuanling | skills their input blueprints give that no rotation needs, with no press: # skills with no press |
| Lynae | True Color: following Leap 3 stands in for its 3 points |
| Lynae | S3's Premixed Hue: +55% Spectro DMG a stack to Additive Color, up to 25 (1509001303), one a second at 120 Lumiflow or more in combat (1509001301), one lost every 0.5s below |
| Sanhua | S5's burst of a Glacier 5s after it is laid (1102030011), and of a Thorn or Prism as its life ends (1102040011, 1102020004): no rotation leaves one so long |
| Phoebe | Prayer: nothing holds Absolution Litany or Utter Confession to its 120 points, 24s of regen |
| Phoebe | her Matrix buff: `newtowerrole` gives her 9102000102 (20%) and 9102000305, which gives the team 20% Spectro DMG for 30s (9102000306); what triggers it was not read further |
| Rebecca | Overload |
| Waybreaker | Fire Support's 10% more behind a Shield (710130005): the engine has no state for a shield being held |
| Waybreaker | Force Brake; flight |
| Waybreaker | Overclock Charge and Altered Overdrive (about ×2 on every damaging move but the Tune Break, no move of its own): one target gives under a third of a bar in a fight |
| Waybreaker | Tracer Flare and Charged Round share a cooldown group (710134), and have one each here |
| Waybreaker | a plain dodge can't be pressed in Impetus Surge: Dodge is always the held one, which goes into Helix Turbine after its 0.2s (`BP_Input_MechaMd10011`) |
| Xuanling | 523 fixed (row 161000523): never her own hit. buff 1610004001, which turns her basic rows into it, is on a summoned body alone (`summoncfg` 1610001, `BP_XuanlingVision`), and nothing in her montages, abilities, buffs or passives starts a skill on it. whether the server does isn't in the client |

### skills with no press
given by the resonator's `BP_Input_*` (`extract/data/inputs/`), and by no press of the kit:

| kit | skill |
|---|---|
| Aemeath | Form Switch, on the Skill with no Synchronization (12101101, 12102101); in the Intro's window 12101104; in Overdrive's 12101012 |
| Aero Rover | a hold out of a perfect dodge (1408009) |
| Carlotta | the plunge after Chromatic Splendor (1107022): 1107021's frames and hits |
| Changli | the Dodge Counters in True Sight, on Basic (1205015) and on Jump (1205116) |
| Danjin | the repeat of Basic Attack 1 at the end of an Erosion or a Pulse (1602004) |
| Havoc Rover | the Basic after the Heavy Attack (1604115): Basic Attack 4's frames |
| Hsin | the Liberation in Heart Manifest: 13112402 and 13112403 in Illumining Form, 13111402 and 13111403 in Answering Form |
| Iuno | the Skill in Lunar Cycle without the bow (1410203) |
| Jiyan | the Dodge Counter in Qingloong Mode (1404408) |
| Lingyang | Ancient Arts after Basic Attack 5 or Feral Roars (1104044), one priority up |
| Lucilla | the Dodge Counter in Reminiscence (1109502) |
| Lucy | the plunge after Single Threading (1511326) |
| Lynae | the Basic in the air in Kaleidoscopic Parade, below 3 True Color (1509054) |
| Qiuyuan | the Dodge Counter (1411500) |
| Sanhua | the Dodge Counter (1102009) |
| Suisui | the Dodge Counters in Drizzle Stance (1110206, 1110107 to 1110109) |
| Taoqi | the Basic out of Defense Formation with no Forte (1601028) |
| Xuanling | the Dodge Counters with Hark the Wind (1610142 to 1610144) |

in the kit, in no rotation: Jiyan's Heavy Attack with Windborne Strike (Basic still held as it ends, `BasicHold`) and
Abyssal Slash (let go: it plays itself, `Auto`), and Xiangli Yao's Dodge Counter - Unfathomed.

answers to an enemy's attack, which never comes here:

| kit | effect |
|---|---|
| Chisa | Retraction |
| Hsin | S1's Radiance Ward |
| Mornye | Expectation Error's Parry: a rotation names Optimal Solution itself |
| Taoqi | Strategic Parry, though 3s of Rocksteady Defense casts it too |
| Waybreaker | Force Brake's parry; Fire Support's parry assist |
| Zani | Pinpoint Strike |

## stamina
| kit | gap |
|---|---|
| all | entering the air within 1.2s of a forward dodge drains 1000 a second for 1.5s and stops the regen until the landing (wuwa_extract `docs/game/skills.md` # Stamina): not modelled, no rotation jumps out of one. How long an emptied bar stays shut is taken as 2s: buff 3023 scales its length by attribute 72, whose value isn't traced |
| Camellya | suspended in mid-air, her Blossom Mode drains 500 a second between presses, and each press costs 500 (skills 1603211 to 1603215): not modelled. Only Crimson Blossom cast in mid-air gets there, which no rotation does |
| Cantarella | mid-air Phantom Sting pays its 500 from a hook, so it doesn't hold the regen as the cost of its own skills (1607021 to 1607023) does |
| Iuno, Mornye | Meandering's 1000 and Wide Field Observation's 500 a second drain only while moving between presses: not modelled |
| Rebecca | Heavy - Huntress held out of a Tactical Dodge pays its 2000 and gets it back, so it holds the regen where the free one doesn't |

## hit order
That the server settles a hit's damage ahead of the buffs sent behind it is read from the client's side only
(`docs/engine/fight.md` # sides of a press): its code isn't shipped. What points to it: requests and buffs share one
ordered batch (`CombatMessageModel.MessagePack`), into which `CombatNet` puts a message set aside ahead of the one that
names it, and the client leaves a self-spending stat row's stack to the server. No recorded server damage log to test it
with.

That a bullet landing after its skill was cut no longer finds what the skill's end took is read from the client too: it
ends the skill and tells the server of the buffs it removed before the hit's `DamageExecuteRequest` (`GetServerDamage`),
and sends no attributes with it. Whether the server keeps a snapshot of its own for a skill isn't in the client.

## statuses
The enemy's status rows are buffs 10011000 (Glacio Chafe), 10021000 (Fusion Burst), 10031000 (Electro Flare), 10041000
(Aero Erosion), 10051000 (Spectro Frazzle) and 10061000 (Havoc Bane): every ladder, cap, length and period in
`mechanics.rs` matches them. What they trigger runs on the server (the C# `Abnormal*` effects are empty), so the rest is
read from the rows, `BaseBuffComponent` and the glossary (Term850008-850013).

| status | gap |
|---|---|
| Glacio Chafe | the freeze at its cap is read as 4s at 10 stacks up to 5.5s at 13, the row's second parameter: Term850010 has it grow with the stacks, where its buff 10011001 is a flat 2s. every target is taken to freeze: no monster asset or config table was found granting immunity |
| Glacio Chafe | stacks laid together deal a rung each. where they overshoot the cap, one rung too many is paid |
| Fusion Burst | the 0.2s cooldown (`ExtraEffectCD`) isn't modelled: no S0R1 team reaches the cap twice within 344 frames |

## echoes and sonatas
| echo or set | gap |
|---|---|
| Capitaneus | hits with two of its four blades: the import has the other two fly away from the target |
| Myriad Snare: Rustfire Chassis | crushes 5 times of the import's 19: the box follows the echo's root motion off the target (wuwa_extract `docs/game/echoes.md`) |
| Lady of the Sea | the ten small hits, 13.68% each, are two tornadoes that start at the echo and fly sideways, timed by hand: all ten need a target about 10 m wide |
| Nightmare: Feilian Beringal | the five small hits, 21.88% each on 107, 228, 347, 466 and 588, come from a second entity's skill (1405003, `AM_FeilianZhu_Tafang_Loop_Yingzi`), which the exporter doesn't follow: read by hand |
| Tempest Mephis | takes the import's 10 hits, some from notifies whose trigger chance is 0, as on Baizhi's basics, which do hit. no kit wears it |
| Thundering Mephis | its last stage has the 5 thunder strikes the export finds, 31.56% each: not checked in game, and no kit wears it |
| Stonewall Bracer | its montage launches the contact bullet twice (20000102, from two notifies), each good for one hit: counted once, as in its text |
| Collapsar Blade | predicted: 61 shots, the client's looped animation (8 every 40 frames) over its 300, each landing 2 frames on from 250 cm. the last starts within a frame or two of the mode's end, so it may be 60. unseen in game |
| Collapsar Blade, Nebulous Cannon | their pairing isn't modelled, since it needs a second equipped echo: each looks for the other's tag (buffs 200116, 200117001-7), for the alternating casts, Collapsar's Spectro and Dyad Origins (+10% a stack to 6, 8s). Nebulous Cannon has the pair's 2 charges all the same. Dyad Origins (200117005) names Collapsar's lone bullets, not the ones it fires when paired |
| Empyrean Anthem | takes a Coordinated crit: full uptime is assumed, so every Coordinated hit gives it. what else asks for a crit in the game's rows (requirement 6) is taken as always met too |
| the rest | an echo with `"buffs": true` in `extract/data/gear/` that no kit wears is not written, nor are some weapons: using one takes writing its buffs (`docs/engine/data.md` # gear). `extract/engine/gear.py --show <name>` says what it does |

## weapons
| weapon | gap |
|---|---|
| Old Fang | the Lawless Zone clause is left out: region-locked |
| Ocean's Gift | not a gap: its text says one stack a second, but its row (110018010) has no cooldown, where its sister weapons' have 1s. the row's is kept |

# vigor
What the Account page's best lineup spends (`web/src/state/lineup.ts`), from Endstate Matrix, in live 4.0.8:
- `NewTowerParam` gives a resonator 1 Vigor (`DefaultMaxEnergy`) and lists those with 2 (`MaxEnergy`). A fight costs
  each member 1 (`DefaultCostEnergy`), and Singularity Expansion has no limit on teams (`NewTowerLevel.TeamLimit` 0)
- the forms of Rover share one Vigor: `WheelTowerData.CheckMainCharacterCorrect` turns the id of any form into the one
  in use
- left out: the 1 extra Vigor a phase lends one resonator (`SpecialUpRoleIds`, Rebecca in cycle 10), since it changes
  with every phase, and Computational Support, which spends three resonators' Vigor on a buff
