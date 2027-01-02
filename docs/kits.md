# kits
What each kit still has by hand and why, where the game's code and its text differ, and what is missing. Read before
trusting or replacing a number; how each source is read: `docs/resonators.md` # sources.

# frame data
Every kit's timing and hits come from `data/`, written from the live 4.0.0 client (`docs/resonators.md` # generated
frames). Plain and successful dodges are read from the client too, by body (`engine/src/engine/resonator.rs`). This
section lists what a kit writes itself. The hand times came from wuwalab or iris, unless the row says otherwise.

## by hand, with a reason
| kit | what | why |
|---|---|---|
| Aalto | the 50 frames of the charge; Mist Bullet's first launch and its 12-frame step; Mistcloak Dash's length | the charge: # open. the mist drains one bullet a step |
| Chisa | Severed Facet's landing, and the frames it can come in | `GA_Ex2_Air_Land` asks for the ground and a tag of the montage at once. the generator leaves it out, as the landing gives something more than the play before it |
| Ciaccona | the frames of the song's ticks | the numbers are the import's (`bullet 1407200010`), whose frames count from its own launch |
| Jingran | Chimei Wangliang lands 33 frames after the heavy's first hit | the median flight of a ghost launched at random within 600 cm of the target (`DA_GhostMove`, 0.9s at most), worked out against the Matrix Mimic: 10% of them land by 6, 90% by about 40 |
| Lily | Into the Dream Cradle's length and priority | the kit holds Slumberland as one press, which Wake Up cuts short |
| Lingyang | the Pole Hop: 57 in Striding Lion, 56 in Mountain Roamer | a direction held, no press of its own. read by hand: raw frame 50 of both, plus their hitlag. the hop itself is not timed, since any press cuts it |
| Mortefi | the 47 frames of the charge; mid-air Impromptu Show's length and which hand fires | the charge: # open. the shot's ability ends its skill by a delay of its own, ahead of the montage, and turns to the other hand each shot (`GA_Common_AirShot`) |
| Phrolova, Shorekeeper | the frames of Whispers in a Fleeting Dream and Flare Star Butterfly | the numbers are the import's. the butterfly's launch is random: the export marks its 38 as unsure, the kit has 36 |
| Rebecca | the 12 frames between volley shots; the turret's spacing | the volleys' numbers are the import's, one bullet entry a volley. the turret shoots 54 times, 16 with Lucy: its skill starts its own 14s or 4s buff (`GA_Rebecca_ExitSkill_Jiqiangta`), and hitlag stretches 12 frames to 15.6 |
| Sanhua | the Ice Bursts' wait of 46 from her detonation's notify on 31 | 0.76s, the `Delay` of the skill its tag casts (`GA_DestoryBulletTrigger`), which then destroys the ices with their children. open: whether an ability's `Delay` ends before or after the bullets' tick, a frame at most |
| Waybreaker | Exploration's held Heavy: 3 rounds fired on 29, 37 and 45, then the release | how long the player holds is assumed. the spacing is the game's (`GA_7101_Explore_HoldAttack_Start`: from the start montage's blend-out on, one every 0.12s and the frame it is re-armed in) |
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
| Lucy, Rebecca | Nightmare: Adam Smasher as they cast it | rows 28004101 and 28004102 are in no skill's list, so the import would give their level 1 |
| Phrolova | how long Hecate's moves last off the field (`sent_off_field`), and her entrance | `GA_Fuluoluo_Burst` sends the next on the first tick that none of an attack's tags is left, whatever the priority: 大招普攻中 and 74cf031f for a basic (the second holds the second basic long past its hits), 大招技能中 for an enhanced one, each with the hits' own hitlag and a tick more. `look.py phrolova frames` on her moves has the tags. the entrance is 1608941 (`AM_Show`), cast as the Waltz blends out: nothing comes before 大招归位 goes. what was seen in the running game and what was not: # open |
| Roccia | Super Attractive Magic Box, 10000 | only in the text: # open |

lengths alone: Electro Rover (Parry Stance), Roccia (Pero, Easy and its loop); dodges of their own:
Baizhi, Calcharo, Camellya, Carlotta, Mornye, Phrolova.

Lucy's rotation waits at Deadlock (`wait_for`) so that Old Net Deep Dive: Override comes as its cooldown ends. it goes
by 315 game frames between the two, measured in the trace (305 with an auto Tune Break between them), less the 10 the
player takes to see the mark gone: the game keeps the cooldown and nothing of the wait.

Qiuyuan's main-DPS rotation waits before Inkwash 4, which fills Swordster's Soliloquy, for the 22s of Quietude Within
(1411800103): its next loop comes after 21.5s in some teams, and without the 30 Concerto Energy Straw Cape in Drizzly Rain
can't be cast (`wait_for(gone(&QUIETUDE_COOLDOWN))`). The wait comes off the one for Sundering Strike's cooldown later in the same visit.

## Tune Breaks
written in the engine by weapon class (`engine/src/engine/mechanics.rs`), within 3 frames of the import. one number
stands for the end, the swap block and the time stop, but where a kit writes one. what that leaves off:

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
| every kit | a glide needs the last one 0.3 s behind and over 250 cm of height, and stamina over 10 (`GLIDE_STRENGTH_THREADHOLD`): constants in the game's code, **C#** `CharacterMoveComponent.TrySetGlide`, in no table the export could read. `BETWEEN_GLIDES`, `HEIGHT_TO_GLIDE` and `STAMINA_TO_GLIDE` in `resonator.rs`, to be looked at again with a new version of the client |
| every kit | what flies to the target's height (`TsAnimNotifyStatePositionBranchTarget`, its `rise` and `fall` in `actions/`) goes to the Matrix Mimic's lock-on socket: `HitCase`, the one part its `DA_PartHitEffect` lists, taken as it is halfway through its idle (`Stand2`), which moves it some 10 cm either way. the data export's `PullHeight`, with its arithmetic in `docs/game/framecount.md` # the target. another enemy has a socket and an idle of its own |
| every kit | a `rise` or `fall` has nothing in its way. in the running game the Mimic's hitbox is solid: pressed near it, a root motion into it from above slides up over it (Lupa's 1207401, up to 90 cm). how much goes by the distance and the height it is pressed at, which one path does not say (the code reference's `docs/game/framecount.md`, "Falls and the air") |
| Danjin | S5's bonus below 60% HP is always on |
| Encore | always above 70% HP |
| Sanhua | S3's 35% against a target below 70% HP is taken as 24.5% throughout, 70% of a fight |
| Lucielle | a held Heavy is always let go at Quick Draw: Perfect, the strongest and the one S1 and S4 add to: how long it was held is not a state the presses can tell apart. no rotation plays it: S1's shot is worth less than the 2s it takes, bar 3 of 28 teams at S4 (up to 1.7%) |
| Lucielle | her Energy Regen team buffs are at their cap (260%) |
| Lucielle | Moby Jr.'s Shock lands 4 of its 5 ticks: the fifth is out of reach from 250 cm |
| Lucilla | Perfect Focus always hits |
| Lupa | Pack Hunt's Overlord/Calamity gate is always met |
| Luuk | Aureole of Execution: Glare is thrown from 443 cm up (the data export's `overrides.json`), which sets when it lands: seen so in the running game (beta 4.0.3), wherever he began |
| Mornye | S2's Crit. DMG for the team is at its cap (32%), and so is the DMG Bonus of her Interfered Marker (40%): both need 260% Energy Regen |
| Qingxiao | the target is Overlord or Calamity Class |
| Sigrika | S2's Divergent, gained out of combat, is held from the fight's start |
| Suisui | the Outro always counts as 600 Floral Epistle; her Energy Regen effects are at their cap (260%) |
| Waybreaker | Mechsuit Lv. 20 at Combat Lv. 90, the skills at their cap, which is lower than a resonator's: `maxLevel` of each text |
| Waybreaker | Blade Quake is let go as soon as Force Brake's own press is over, and has no cooldown: its skill row has none, where the text gives one |
| Waybreaker | the support casts follow the client's behaviour tree (`BT_EMechaMd10011`): its waits run from each cast's start, not its end, and a back dodge at 61 cuts Resonance Smite 2 before its fifth hit. between two combos it wanders for 1 to 2s at random (`TsTaskBattleWander`), taken as 1.5s |
| Waybreaker | Harmonic Response answers the Intro its own Outro leads to |
| Aemeath | Mech 4 and the Mech Plunge end on the ground (`end_position`): the import has no `lands` for a Mech's play pressed in the air |
| Zhezhi | her plunge comes only straight after her mid-air Basic (1105007): in the game the count that asks for it (buff 1105007001) stays until she lands; what her mid-air Strokes, whose rows name it too, do to it is not read |
| Lucy | Network Backdoor (passive 1511710007) comes in the game from a kill of an enemy her Pulse Interference marked: in the Matrix alone, each Netrunner cast is taken as one kill |

## open
| kit | value |
|---|---|
| Aalto, Mortefi | the charged shot's 50 and 47 frames: the charge completes about 44 and 42 frames after the aim starts (bullets 1403040022 and 1204008022 send the event), and the rest, release to shot, isn't traced |
| Lucielle | Wave Chaser 3's hit on 98 rests on the data export's `overrides.json`, which has bullet 1513105004 fly 11 frames (from iris). the 4.0.8 hotfix changed its speed (6500 to 21666, now on a curve) and its life (1.25s to 0.35s), so the 11 is in doubt |
| Lucielle | her Liberation is written with the enhanced play (`3930f229`, tag -2033635676, 4 Heartforge) whatever she holds: the two differ only in what frame 100 takes and gives, and the kit asks for the 4 there |
| Lucielle | Wave Chaser 2 follows a dodge by the kit's `after_casts`, not by the tag the data asks for (1108568622, buff 1513401003), which the kit joins as never held |
| Lucielle | her storm begins as her first gauge is seen full (`forge`), up to 12 frames behind the hit that fills it: what begins it in the game is in none of her buffs, passives, abilities or montages |
| Galbrena | Sustained Fire pressed on the ground: its loop force-flies (`AirAttack_Loop_1`, `bForceFlyMotion`), but `data/actions/` has no `air`, `rise` or `fall` for it, so she counts as standing from where the loop begins. pressed in the air she keeps her height (`Flight::until`). no rotation uses it: let go, she climbs again before she dives, and in place of the plain Ashfall Barrage nearly every team loses |
| the Matrix | the token all damage has there is the total DMG half of a later cycle's General Enhancement (9101000103, key 6), taken as a typical baseline: the owner's choice. its half for one type of attack is left out. it adds up with a Matrix Buff's (9102000101 and 9102000102, effect 127, key 6), as they share the key. the first cycle's plain General Enhancement (9101000101, effect 38) has key 8 and would multiply with them. the client has no code that joins keys: `GENERAL` alone changes which is used |
| Cartethyia | Blade of Howling Squall's Amp (1409303004) is paid by the Aero Erosion it finds: nothing in the client's data names what would give the row (1409303003, 1409303011) |
| Aemeath | S2's +20% a Tune Rupture instance, 5 stacks for 1s, runs on the server (1210062003, effect 128): it is averaged over the instances, 40% for 5 and 70% for 10. it multiplies with Rupturous Trail's 4% a stack, as the two have keys of their own (3 and 2, 1210072021): the client has no code of effect 128, so no more than the keys says that |
| Baizhi | the Remnant Entities' hits count from bullet 110360200's launch, 6 frames of flight. in the running game (beta 4.0.3) it touches 24 to 25 frames after its launch from 250 cm, 29 from 400 and 32 from 500: its 20 m/s and some 17 frames more, which nothing read explains. in the game it leaves an orbit 1 m round whoever is on the field, at 20 m/s: about 3 frames either way. each link of its chain can also start up to a tick late (`BulletMoveSystem.UpdateLiveTime`). a recording of the Liberation would settle both |
| Sanhua | what starts `GA_DestoryBullet` (skill 1102050) and its `_Vision` one (1102062) was not found: her buffs, passives, skills, bullets, montages and abilities name neither. it matters only if one breaks her ice outside Detonate |
| Aemeath | the Mech dodges are the ones right out of a skill (12102801 to 12102808): the list asks for it by a tag her Mech skills hold (-354673116), which the kit says is always up. outside one (12102815 to 12102818) they run some frames longer: no rotation uses one |
| Brant | S2's blast answers a hit of the game's skill genre 2, taken as every teammate's `Cast::Skill`: not checked teammate by teammate |
| Ciaccona | Solo Concert's bonus (1407100014) is counted from the first tick of the aura on her Vision (1407100010), 2 frames after `AM_Attack04_*` puts it on, and stays: the game's goes 0.5s after the last tick. which of the three montages plays goes by the instrument she took up last (1407100101 to 1407100103). the microphone's was seen in the running game, the drum's and the strings' frames (78 and 69) are by the data alone |
| Luuk | S6's 2 extra Interfered stacks (1510010132) are counted in his own Tune Strain payout alone, as the text has only his damage count them |
| Danjin | Chaoscleave's 20 Energy (row 1602310201, on the cast of 1602101) is left out: nothing in the client gives her that row, no node names anything of its hundred ids, where a sequence's would stand, and her text has no such Energy |
| Carlotta | Final Bow's 80% is from the text: 11070620020 and 11070610010 carry the state, but no buff row holds the 80%. her buff rows were searched, the damage formula was not |
| Hiyuki | the Iai Stance is kept at 100 Frostheart or more: in the game it also ends when a stance dodge or an Iai runs out with nothing following. it only decides which press is valid |
| Lupa | behind her swap-in attack 1207401 a held Basic is the plunge, 25 frames after it at the soonest: the press 10 in, then the blueprint's 0.25s. in the running game (beta 4.0.3) it came on 18 and 19, which is no limit of the game: the test ran at half speed, where a button's time still runs in real time. tapped, the Basic is the second air one (1207402) |
| Jingran | S2's Netherworld's Boon runs its 4s from the fight's first frame: the game's start on entering combat (1212900204) |
| Jingran | the Liberation's Qi (1212900808) comes twice in the data and so in the kit, where the text has it once: `AM_Burst01` gives it by a notify, and 1212900706 as the skill is cast. nothing in the client gives her 1212900706, so whether she holds it isn't read. the bar is full after either in her rotations: no solve moves |
| Aemeath | the Fusion Burst check (1210072005) ticks at once, as its row says (`ticksAtOnce`), then every 0.2s. its effect (121) runs on the server's own timer, on a buff the enemy has from the start of combat: the first tick finds no stacks, and only shifts the phase of the 0.2s grid, which depends on when combat began |
| Suisui | Roaming Transcendent's 12% is paid for 30s. in the game it asks for Reflecting Shadows (1110100730), 6s from the Outro and again from each Plume Step (12s from the third with S1), so without S1 it can end about 6s sooner. when a Plume Step's touch lands was not traced |
| Suisui | Enrichment is 2 stacks the team shares: in the game each teammate holds one (1110100101) |
| Yinlin | Electromagnetic Blast is given at the Basic's cast: in the game her ability listens for a hit |
| Augusta | what her stance windows give lasts, in the game, until a dodge or leaving the stand, then 2s: the kit has no such 2s |
| Suoming | Seal Master's 5 Concerto is paid at the cast, where the text says on hit. the text's "every 25s" (Inherent, S3) has no cooldown on their passives, and the kit has none |
| Hsin | a Heartlock bullet (1311200105) lives 2.8s: the kit has no such time |
| Hsin | Pillars Aligned inflicts 1 Electro Flare and takes 1 Pillar Charge a strike, as its bullets' rows do (1311400001, 1311400022) and as the text's "up to 5 times" reads. passive 1311400025 would add 1 of each, so 5 charges would go in 3 strikes. the client does not run it: its `ActionExecuteFlag` is 1, by which `CharacterPassiveSkillComponent.LearnPassiveSkill` only asks the server for it and adds no trigger. nothing read gives her the buff that teaches it (1311400025; `nodes/` has it from birth by rule alone), so whether the real server gives and runs it is open. footage of strike 1 settles it: 1 Flare or 2 |
| Lupa | Burning Matchpoint's +500% Wolflame: 12070000110 to 12070000112 give 25, 50 and 75 where 12070000100 to 12070000102 give 5, 10 and 25, so the third is x3, not x6. what gives either set was not found, and the kit keeps the text's |
| Denia | S6's Fusion Burst from the Erosion Field (1211702602): the kit has it once until Final Act: Breakdown Form hits again, as the rows (1211702612, 1211702622) and the text both say; the reset's own 2s cooldown is not modelled |
| Denia | Final Act changes her form at its cast, where `AM_Burst02` does at 142: nothing is pressed in between |
| Qiuyuan | S5's DEF ignore is in two rows of the same size, 1411000005 (the node's own) and 1411930019 (hers from the start by rule, asleep without S5): no file read gives the second. the kit has the first alone, which is what the text says |
| Qiuyuan | Inksplash of Mind running out by itself empties Swordster's Soliloquy (1411800002) and sets off S6's blast (passive 1411000002): the kit does neither, and every rotation spends it with To Sacrifice |
| Qiuyuan | Bamboo's Shade starts its 30s as Swordster's Soliloquy rises past 400 (1411100008): the kit starts it again on every press from 400 on |
| Qingxiao | Gathered Mind puts Mindlock on with the first damage dealt to the target (passive 1413700507): the kit has it on from the fight's start |
| Aalto | the Mist Avatar draws fire for 7.8s from its appearance (1403020020), and stands for 8s (1403020060): the kit has 8s from the cast |
| Aalto | Gate of Quandary's ATK and S6's Crit. Rate are shared to the team in the game (1403080001, 1403906011), on bullets that pass the gate: the kit pays Aalto alone |
| Iuno | S4's shield for the team (1410010341) isn't given to the teammates, so an effect that asks for a shield doesn't see it |
| Zani | S5's 120% on Rekindle is in the montage it swaps in (`AM_Burst01 2debd06b`). buff 150723511 has the same 120%, and nothing in the client names it: it is left out, as the older way of the same rate |
| Phoebe | Silent Prayer's aura (1506000111) also goes with a tag (角色.3f9237d8.逻辑.9f89f980), which looks to come with her entering Absolution: not modelled, as nothing read says what gives that tag. the aura itself comes at the handoff, by 1506000110 (`GA_ExitSkill_Feibi`) |
| Phoebe | the 8 stacks of Spectro Frazzle that Dawn of Enlightenment lays in Confession without S1 are 1506300030, which nothing in the client's data gives (S1's 20, 1506300031, come with her first hit): laid by hand with the first hit |
| Hsin | the Electro Flare of Pillars Aligned comes with a bullet that the strike's own launches, by its time and not by its hit, a frame behind the first hit (1311220102 to 1311220404: **C#** `BulletActionChild` asks `LiveTime`, a tick behind the `LiveTimeAddDelta` of the collision). the strikes of Stages 1 and 2 (1311220101, 1311220201, 1311200601) fly on past a cut, so theirs comes once they are launched: written by hand with the hit, as `data/` does not say so. those of Stages 3 and 4 end with the press (`DestroyOnSkillEnd`), and a cut on their first hit loses it |
| Cantarella | S3's Liberation puts Mirage on at its cast, where the game does at 214, the end of its time stop (`AM_Burst01`) |
| Phrolova | off the field, Hecate's basics (42 and 134 frames to the next), her enhanced Strings (91), Winds and Cadenza (71) and the wait behind the Waltz were seen in the running game (beta 4.0.3) |
| Phrolova | Hecate's first basic after her entrance comes as that gives way: in the game on the first of the ability's tries, 0.35s apart, that finds it over, up to a few frames later. whether her next move or a swap comes first inside one tick isn't determined. commanded on the field, her second basic takes the first again only once 大招普攻2 is gone (`HECATE_2_HOLDS`), and an enhanced attack came 45 frames after it (beta 4.0.3, four times): no rotation commands her, so the kit was not held against that |
| Camellya | the 10 Pistil steps are counted from a full bar. in the game what is over carries through an Intro (SpecialEnergy3, reset by Ephemeral and Perennial alone) |
| Camellya | S3's ATK and the -100% Energy stay 0.1s after Sweet Dream is emptied (1603000005): not modelled |
| Lucielle | her Dodge Counter plays one of two montages at random (`GA_Luxier_QTE`, 50 in 101): the kit has `AM_LinitAttack`, 32 Forge Energy; `AM_LimitAttack_2` gives 15. no rotation uses it |
| Lily | she starts on Woven Fairytale by the text (`Skill_1006302`). its state (1512100000) is given by Reverie Blend alone in the client, and no row she is born with holds it: the kit gives it at the start |
| Lily | Woven left on a swap ends at once in the game (`GA_Lili_ChargeAttack01`, tag 前台不受控制). here it plays on to its end. no rotation does it |
| Vow for Tomorrow | the team's DMG Bonus is 0.01% for every 0.1% of the wearer's Energy Regen, 25% at most (31000040006-31000040011): the kit pays the full 25%, which takes 250% |
| Cartethyia, Yinlin | the last two hits of Blade of Howling Squall (304 and 315, the skill ends on 302) and the last of Lightning Execution (97, ends on 94) land after the skill has ended: uncut or left on a swap, the kit still pays them the crown and Deadly Focus, as an uncut press ends on its last bullet (`docs/engine/fight.md` # sides of a press) |
| every kit | a buff that pauses (`docs/engine/fight.md` # timers) also slows with its holder's hitlag, and the enemy's stands still in a motion stop: neither is modelled. what the server does with a buff's time under a stop (`RTimeStopPush`, `RTimeStopAnimPush`) isn't in the client |
| Mornye | the game empties her bar however Wide Field goes (its tag going sets off skill 1209202, which gives 12090000203): the kit does on a swap out, not when its 30s run out or as Reactor Husk lands. no rotation reaches the first, and after the second she swaps out |
| Mortefi | S2's Energy is also refused while he holds a tag whose source isn't found |
| Roccia | Super Attractive Magic Box's 100 points of Havoc DMG are the text's: no damage row or buff of hers has them |
| Brant (440%), Galbrena (0.875%), Iuno (32%, 1600%), Sigrika (2%), Phoebe (528.41%, 91%, 249%) | these amounts of their texts are in no row as they stand: not settled. each may be worked out from several rows |
| Verina | her grounded Heavies (1503608, 1503609) leave out the dash that begins them when it hits (1503607, 1503105: its touch is their `told`). no rotation plays them |
| Lupa I1, Denia I1, Jingran I1, Iuno I1 and I2, Verina I2, Shorekeeper I1 | which rows are theirs is not in the client: no table names them, no tag says it, and their texts state no amount a row pays (a shield, a revive, a count, a bar set). what the kits have of them is by hand |
| Aemeath I2, Danjin I1, Lucielle I2 | a row fits their text, and another part's as well: 1210075017 and 1210075117 (S3), 1602201011 (S2 and the Skill), 1513702002 (the Forte). not settled |
| rows that ask for a sequence or inherent and that only a birth could give | `calcdata nodes --gaps` lists them (Ciaccona's auras 1407800010, 1407000011 and 1407300604, Hsin's 1311600132, Taoqi's 1601020031, Jingran's 1212900811 among them). every table, asset of a kit, class and other row was searched for their numbers. they last until taken, so the server can give them at birth, and none of these resonators is in the developers' recordings (`ShowTimeline`). the resonators that are hold no such row (a time of -1) that nothing names. no kit is to pay them for the tag alone. one that ends by itself can't be a birth's, and is `unnamed` in `data/buffs/` |

## swap-ins
every kit (`docs/resonators.md` # swap-ins), from the 4.0.3 beta client:
- one with a skill of its own (Baizhi, Carlotta, Encore, Spectro Rover, Taoqi, Verina, Zhezhi) is taken to chain into what
  the pressed stage with its damage does; Baizhi's into Basic 1
- Carlotta's banks no Moldable Crystals: its damage rows have none, and none came in the running game (beta 4.0.3)
- Waybreaker's is predicted: the client has no blueprint for a mech
- a move's stay on the field (`field_frames`, `docs/resonators.md` # frames) is `end_skill` where the press names no
  play
- one who swaps out after the next-attack window closes but before the move ends stays to its end, not to
  `field_frames`: one number a press can't say both

## departures from the game
| kit | what differs |
|---|---|
| everybody | how high they are leaves out: a drop while gliding, a mech, and what else brings them to the target but `TsAnimNotifyStatePositionBranchTarget` with `永远修正Z轴`. a play that touches the ground and leaves it again lands as from a jump |
| Lily | a Woven comes without an attack's window, so out of a Tune Break too: in the game a held Basic then gives Basic Attack 1 (`BP_Input_Lili`, 攻击长按, asks `GetSkillAcceptInput`) |
| Waybreaker | its echo and sonata are empty pieces, and its weapon is the mechsuit at Lv. 20: what `mechapropertygrowth` (cap 7) and `MechaLevel` 20 add to its base stats |
| Phrolova | the game takes a note off her store as `GA_Fuluoluo_Burst` reads it, the kit when its 4s are over: the note in force is the same, the store shows one more. the game's reads are 0.02s after each 4s (1608301004 ticks at once) |
| Cartethyia | which ending her Plunging Attack has is picked by the Sword Shadows as it is cast. the game counts them 8 frames in, as it recalls them (`GA_AirAttack`, on the event `AM_AirAttack_Start` sends), and a press here can't turn into another once it plays. asked of every Plunge that recalls in the best builds of her teams, at the default and the highest state, both counts are the same |
| Lynae | with S6 her Lumiflow holds 36000 for 12000, and in Kaleidoscopic Parade it fills by 480 every 0.2s while she moves (15090000142), 1440 with S6 (15090000149), and drains as she stands. a third of the bar pays for a Leap either way, so the kit keeps 12000, and leaves out both as nobody steers her between presses here. the Leaps never run short of it |

## where the game's code and its text differ
the kit does what the code does, but where a row says it follows the text: these are not errors to correct from the text.

| kit | what the code does |
|---|---|
| Aalto | the Mist stands 3s, not 1.5s: the Skill and Basic Attack 4 lay the same gate (bullet 1403004003), open 0.1s after its spawn on 8 and 24. The Skill's Mist Avatar is the one that lasts 8s |
| Cantarella | Hazy Dream lasts 6.7s, not 6.5s: 0.2s in which nothing breaks it (buff 1607210101), then 1s and 5.5s (1607210102, 1607210103). S6's holds off for 1.2s (1607210201, 1607210202) all but the hits that inflict it. A teammate's hit removes it with no Jolt (passive 1607301105) unless it is Coordinated, a Utility's or one of Hecate's (`SubType` 3001), a field's or a summon's included: a bullet belongs to whoever put it out |
| Calcharo | the normal Intro (1303603) starts and casts Necessary Means (1301410) some frames in (the event `E技能瞬移判断` of `AM_SkillQTE`, which `GA_Kakaluo_QTE` waits for), before its own hits. The shadow's `GA_Kakaluo_QTE_Shadow` waits for the same event of his and ends itself there, so neither of them hits. Both are Intro casts, so what counts skill starts (Kumokiri) counts two; what counts arrivals (`QteGoBattleTrigger`: Lily's Dream Aroma, Suisui's Enrichment, Buling's Thunder Spell, Lupa's Pack Hunt, Augusta's Ruler's Realm) counts one |
| Havoc Rover | the Outro's field hits 4 times a second apart (bullet 1604009009: 4.0s, one each 1.0s), not every 2s for 6s |
| Danjin | Crimson Light's 10 Ruby Blossom and 8 Concerto come with each of its two stages, from their own effects |
| Havoc Rover | with S5, Umbra: Basic Attack 5 in Dark Surge is another skill (1604012): its 50% more is a hit of its own on 49, and the press ends on 66, not 61 |
| Hiyuki | with three marks a held Basic gives Bitterfrost in the air as on the ground (`BP_Input_Feixue`, 攻击长按), and Iai's cast already gives its mark: Foreclaimed Self 3 can't be held after it |
| Hiyuki | no Iai (1108122) behind a Tune Break that cut her flash: every branch above it in `BP_Input_Feixue`'s Basic press (1108102 to 1108105) is shut by tag 1110335489 alone, which the montages of 1108121 and 1108123 have up while they play. the generator's `after` lets it through |
| Hiyuki | the Liberation her charge begins (1108131) has no cooldown of its own: 1108131, 1108134 and 1108135 share `cooldownGroup` 1108131, which the charge (1108132) asks for by tag -1759440971. the kit spends it as the charge begins |
| Hiyuki | Blade Liberation's charged form puts up 1108101304, the blades' Multiplier, as many times as it takes blades (`AM_Burst02_Xuli`'s notifies, one each on three frames): `gives.at` has all three on its last frame under tag 2100525778, so the kit counts the blades by hand |
| Jinhsi | the mid-air Incarnation - Heavy Attack deals Basic Attack DMG (1304106001 and 1304106002 are `Auto`), which the text does not say |
| Jiyan | S5 adds 120 points to the Outro lance's multiplier, for 433.40% (bullet 1404009015): x1.38, where the text's "gains an additional DMG Multiplier of 120%" can be read as x2.20 |
| Lingyang | Diligent Practice opens on any skill of the basic genre that starts in Striding Lion (buff 1104011001, tag 激活空战状态 from frame 24 of the entry): the Pole Hop (1104051, genre 0) opens it, Glorious Plunge and Striding Lion don't. The hop ignores priority (`GA_Lingyang_AirAtt` OnTick ends the skill once 可跳桩 is up) and holds 2, so Mountain Roamer cuts it from its first frame: eight a Striding Lion at the usual input precision, nine with presses within 6 frames. Feral Gyrate holds 4 to its last hit, so Mountain Roamer can't cancel it. Under 10% Lion's Spirit both buttons give Stormy Kicks (`BP_InputComponent_Baihu`), which leaves no fifth pair of the two |
| Lingyang | Lion's Pride is a 50% Intro DMG Bonus (`DamageChangeQTE`, 1104010001), adding to his other DMG Bonuses |
| Luuk | S1's 150% "Mid-air Attack DMG Bonus" does not reach Mid-air Attack - Gavel of Earthshaker: its row (1510010072) lists skills 1510101, 1510102, 1510103, 1510111, 1510112 and 1510401, and Gavel is skill 1510305, which other rows name where they mean it (1510009103, 1510010121). the same in live 4.0.8 and beta 4.0.3 |
| Phoebe | Silent Prayer is an aura on the enemies around the one on field, 30s (1506000111 puts 1506000112 to 1506000114 on them every 0.2s), so the whole team's Spectro Frazzle gains from it, where the text gives it to the incoming Resonator |
| Phoebe | Refracted Holy Light comes from Basic 1 to 3 and the normal Dodge Counter alone (their 对法阵 bullets), and not in a ring's first 1.2s (1506100224) |
| Taoqi | Timed Counters and Fortified Defense scale with DEF, as their damage rows say (`look.py taoqi damage`), where the text names DEF for Unmovable alone |
| Suoming | a Thunder Crest a second, six at most: damage on field holds a 3s buff that calls one each second (1312006013), and the Outro's 8s hold six charges (1312006011). Its damage row (1312071002) is not marked Coordinated, where the text calls it one |
| Waybreaker | Resonance Overrun's 80% Amplification comes with every Barrage: an unconditional start buff of the skill, where the full zh-Hans, EN, JA and KO texts ask for a full Overclock Charge. it and Impetus Surge (710130001, 7101360002) stand still off the field, where the text ends them on a swap |
| Waybreaker | she always hovers in a fight, so `CustomMovementMode == 16` is `always`: `CharacterHoverComponent` (**C#**) puts her in that mode as she starts and back into it from every other (`OnMovementModeChanged`). out of it lead jet flight (17), which no rotation has, and a fall with the energy spent higher up than 低空 |
| Waybreaker | Harmonic Response has a 25s cooldown from its end (7101010003) |
| Waybreaker | Impetus Surge is 15s from the second hit of Resonance Smite 4, and no Helix Turbine renews it (7101360002, which `AM_WipeoutMode_Attack04` gives), where the text has 8s |
| Waybreaker | Helix Turbine costs 15 STA (7101360010), where the text has 20. its first hit (7101260107) is worth two of the three after it (7101260100), and its montage drops to priority 3 as it starts, under its own 8: the next one comes out as soon as the input does |
| Waybreaker | Kinetic Fusion 2 fires twice (its montage sends the fire event on 14 and 24, `GA_7101_Explore_NormalAttack_01` shoots on each), where the text has one shot |
| Waybreaker | Heavy Boom's follow-up hits four times (7101260104: 4 hits 0.1s apart in a 0.3s life), where the text has three |
| Waybreaker | Charged Round's cooldown is 10s, where the text has 5s; it fires 5 missiles and one more for each stack of 7101000019, given at 0.4, 0.8 and 1.2s of charge (`GA_7101_Explore_Skill_LockOn`): the press is the data's (`DEEPROAR_MISSILES`, where the lock-on ends), which counts no charge, and its 5 |
| Waybreaker | Heavy Boom gives 10 Concerto (710130002), not in the text; the 5 the text gives Helix Turbine and Blade Quake has no buff or damage row behind it, so the kit gives none |
| Xiangli Yao | S5 adds 222 points to Chain Rule's multiplier, for 459.63% (bullet 1305090012): x1.93, where the text's "increased by 222%" reads as x3.22 |
| Zani | Inferno Mode's x1.25 is on Basic Attack 1 to 4 and Breakthrough alone: her dodge counter and mid-air attack keep their normal damage rows (150700501 to 150700503, 150760101) |
| Qiuyuan | S3's Straw Cape in Drizzly Rain restores its 30 Concerto Energy on To Sacrifice's hit alone (1411932015 on bullet 1411130002), where the text names all three blades |
| Qiuyuan | Flowing Panacea's ATK (1411910002) comes with each press that gives Swordster's Soliloquy, after an Echo Skill of his own (1411400007), and not in Inksplash of Mind: not with the Liberation, whose passive 1411000003 nothing teaches |
| Qiuyuan | S2's 30% Echo Skill Amplification (1411931002) is on every teammate, on the field or off it: Bamboo's Shade itself (1411600005) only on whoever is on the field |
| Denia | 1211700203: its 10 Tune Break Boost goes, by the client's copy of the sum, only to a member over 100% Off-Tune Buildup Rate. the kit follows the text, which always gives 10; the server does the sum (attribute 142), so the client can't tell. to settle: in Tune Strain mode, a teammate who responds to Tune Strain - Interfered at exactly 100% Off-Tune Buildup Rate, one fixed non-critical hit with the target's stacks known, in and out of Entropy Shift. the same damage means the client's reading |
| Jingran | Fortune in Disguise (1212900806): the text's 2.5% is for each stack, and so is the kit's. the client has two copies of the sum, one capping the total and one each stack, and runs neither for this attribute (23): the server does |
| Rebecca | S6 (1308906001) is the one row of policy 10, which the client has no case for: by the text it raises her Basic DMG Bonus from every source by 40% of itself (`raises` in the import). the server does the sum |
| Iuno | S1's Energy (1410010314) goes on until the Full Moon Domain ends, off the field too, where the text wants her inside it: its row asks only for the domain's tag, which a team buff puts on every member (`PlayerTagComponent`). seen so in the running game (beta 4.0.3) |
| Iuno | S4 gives nobody off the field a stack of Blessing of the Wan Light: 1410010101 can't be put on anyone off the field (`RemovalTagIgnores` 前台, `BaseBuffComponent.CheckAdd`) |
| Thousand-Puppet Pavilion | a Blade answers Havoc Bane from anyone of the team, where the text says the Resonator: passives 280043001 and 280043002 listen to `LocalFormation` (`BuffInstigatorTrigger`). only while its wearer is on field: buff 280043001 is asleep off it, which takes the passives away (`ExtraEffectManager.OnBuffInhibitedChanged`) |

real zeros, not gaps: Sanhua's Ice Thorn burst (Concerto), Verina's Photosynthesis Mark tick.

## not modelled
presses and effects no kit has:

| kit | effect |
|---|---|
| Aalto | the 1.5s Mist his Intro lays as it starts (1403070011): where he ends up against it isn't in the export |
| Aalto | the eight hits (1403020) the Mist Avatar scatters when it is struck (passive 1403021, `GA_Qiushui_SubAttackCheck`): nothing strikes it here |
| Brant | the Slash of a Grapple that misses |
| Baizhi, Buling, Camellya, Carlotta, Chisa, Ciaccona, Danjin, Galbrena, Havoc Rover, Jingran, Lingyang, Lucielle, Phoebe, Sanhua, Yangyang, Zani and others | what a grounded press gives when it is pressed in the air, where the game has another skill for it: the kit's press is valid on the ground alone (`data/inputs/` has the skill) |
| Calcharo | a second Extermination Order 3 (1301640, two hits): no input, skill or buff in the exports casts it |
| Cartethyia | the transform Liberation's HP cost |
| Chisa | lock-on |
| Chisa | Death Snip can be held longer: the kit steps up a level as soon as `GA_Sp_Dash_Hold` opens it, 26 frames in and then 16 |
| Lily | Dreambind (bullet 151290012): 19.89% every 0.33s, up to 150 times over Slumberland's 50s, only while the player gives a direction and for 10s after. how much a fight gets is the player's |
| Lucy | the time the player takes to pick in her Liberation's Quick Hack menu, up to 10s inside the time stop |
| Luuk | Ichor Blade: thrown by Breach, the Intro and mid-air dodges, 10 fixed damage every 0.15s for up to 5s, until his next damaging skill or he leaves the field |
| Lynae | S3's Premixed Hue: +55% Spectro DMG a stack to Additive Color, up to 25 (1509001303), one a second at 120 Lumiflow or more in combat (1509001301), one lost every 0.5s below |
| Sanhua | S5's burst of a Glacier 5s after it is laid (1102030011), and of a Thorn or Prism as its life ends (1102040011, 1102020004): no rotation leaves one so long |
| Phoebe | Prayer: nothing holds Absolution Litany or Utter Confession to its 120 points, 24s of regen |
| Rebecca | Overload |
| Shorekeeper | the Collapsed Cores her plain Heavy Attack leaves as she turns back, one for each point of the bar it drew from (`GA_ButterFly_skill` 移除蝴蝶运动状态): no rotation plays it |
| Waybreaker | Fire Support's 10% more behind a Shield (710130005): the engine has no state for a shield being held |
| Waybreaker | Force Brake; flight |
| Waybreaker | Overclock Charge and Altered Overdrive (about ×2 on every damaging move but the Tune Break, by the damage rows of 爆发状态; no move of its own): one target gives under a third of a bar in a fight |
| Waybreaker | the mechs' link mode: the skills of `DT_SkillInfo_Link` (71017001 on), copies of her moves for another mode, which `data/actions/` has |
| Waybreaker | Tracer Flare and Charged Round share a cooldown group (710134), and have one each here |
| Waybreaker | a plain dodge can't be pressed in Impetus Surge: Dodge is always the held one, which goes into Helix Turbine after its 0.2s (`BP_Input_MechaMd10011`) |
| Xuanling | 523 fixed (row 161000523): never her own hit. buff 1610004001, which turns her basic rows into it, is on a summoned body alone (`summoncfg` 1610001, `BP_XuanlingVision`), and nothing in her montages, abilities, buffs or passives starts a skill on it. whether the server does isn't in the client |

### skills with no press
given by the resonator's `BP_Input_*` (`data/inputs/`), with hits and frames no press of the kit has, and not
looked into: some may belong to a quest or another mode, or be an animation the kit has under another skill. each needs
its branch read (`look.py <slug> inputs <skill>`) before it is a press

| kit | skills |
|---|---|
| Aalto | 1403042 |
| Cartethyia | 1409053, 1409054, 1409292 |
| Chisa | 1508202 |
| Ciaccona | 1407050, 1407105 |
| Jianxin | 1405006 |
| Lingyang | 1104017 |
| Lynae | 1509061, 1509062, 1509064 |
| Suisui | 1110101, 1110106 |
| Zani | 1507004 and 1507805 (let go before 60), 1507006 and 1507806 (after a dodge) |

a second skill that is the same in all the kit reads (hits, frames, what it gives, where it leads) is no gap: the first
one's press stands for both. such are Carlotta's plunge after Chromatic Splendor (1107022 for 1107021) and Suisui's Basics
out of a perfect dodge in Drizzle Stance (1110206, 1110107 to 1110109 for 1110006 to 1110009).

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
| all | entering the air within 1.2s of a forward dodge drains 1000 a second for 1.5s and stops the regen until the landing (the code reference's `docs/game/skills.md` # Stamina): not modelled, no rotation jumps out of one. How long an emptied bar stays shut is taken as 2s: buff 3023 scales its length by attribute 72, whose value isn't traced |
| Iuno, Mornye | Meandering's 1000 and Wide Field Observation's 500 a second drain only while moving between presses: not modelled |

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
`mechanics.rs` is read from them. What they trigger runs on the server (the C# `Abnormal*` effects are empty, but for Electro
Flare's), so the rest is read from the rows, `BaseBuffComponent` and the glossary (Term850008-850013).

| status | gap |
|---|---|
| Glacio Chafe | the freeze at its cap is read as 4s at 10 stacks up to 5.5s at 13, the row's second parameter: Term850010 has it grow with the stacks, where its buff 10011001 is a flat 2s. every target is taken to freeze: no monster asset or config table was found granting immunity |
| Glacio Chafe | stacks laid together deal a rung each. where they overshoot the cap, one rung too many is paid |
| Fusion Burst | that it goes off as it reaches its cap is its text's: "upon reaching 10 stacks, Fusion Burst explodes". its row only shows all stacks cleared by an application that finds it full (`BClearStackOnOverflow`), and the handler that sets it off is the server's, unread |
| Fusion Burst | that one which is full within its 0.2s cooldown stays so until the next is given: what the server does then isn't in the client |
| Spectro Frazzle, Aero Erosion | a changed period counts at once here. the client's timer gives the beat that runs, and the one after, the old length (`ActiveBuffInternal.PeriodCallback`), but an enemy's runs on the server |

## echoes and sonatas
| echo or set | gap |
|---|---|
| Capitaneus | hits four times: its smash and three of its four blades, each paying its Energy, as in the running game (beta 4.0.3) from 250 and 400 cm. the fourth, bullet 200088006, never reaches the target. the last blade that hits is 2 frames behind the game's |
| Myriad Snare: Rustfire Chassis | crushes 5 times of the import's 19, and 8 times in the running game (beta 4.0.3), which nothing read gives: the box follows the echo's root motion off the target (the code reference's `docs/game/echoes.md`) |
| Lady of the Sea | its two tornadoes are timed by hand, ten small hits of 13.68% each. in the running game (beta 4.0.3) they hit six times, on 20, 33 and 69, two each, and the big one comes on 80 to 85. the import has the six with the last two early: the tornadoes go along a spline, which it does not follow |
| Nightmare: Feilian Beringal | the five small hits, 21.88% each on 107, 228, 347, 466 and 588, come from a second entity's skill (1405003, `AM_FeilianZhu_Tafang_Loop_Yingzi`), which the exporter doesn't follow: read by hand, and seen within 2 frames of it in the running game (beta 4.0.3) |
| Reactor Husk | from a jump at the engine's distance, 250 cm to the Mimic's surface and so 410 to its centre, it leaves its caster on the ground by the frame the import has (six of six in the running game). nearer, the Mimic can hold her up until the echo goes: how near the echo's body dives to it decides, which the import's one path (`rise` and `fall`) does not say. from Wide Field and from the ground the two agree. no kit reads the import's heights yet |
| Tempest Mephis | takes the import's 10 hits, where its first press hits 4 times in the running game (beta 4.0.3): the three bullets of its montage whose trigger chance is 0 do not come, though Baizhi's basics carry the same and hit. no kit wears it |
| Thundering Mephis | its last stage has the 5 thunder strikes the export finds, 31.56% each: not checked in game, and no kit wears it |
| Stonewall Bracer | its montage launches the contact bullet twice (20000102, from two notifies), each good for one hit: counted once, as in its text |
| Collapsar Blade | predicted: 61 shots, the client's looped animation (8 every 40 frames) over its 300, each landing 2 frames on from 250 cm. the last starts within a frame or two of the mode's end: in the running game (beta 4.0.3) it came five times and was missing once |
| Collapsar Blade, Nebulous Cannon | their pairing isn't modelled, since it needs a second equipped echo: each looks for the other's tag (buffs 200116, 200117001-7), for the alternating casts, Collapsar's Spectro and Dyad Origins (+10% a stack to 6, 8s). Nebulous Cannon has the pair's 2 charges all the same. Dyad Origins (200117005) names Collapsar's lone bullets, not the ones it fires when paired |
| Empyrean Anthem | takes a Coordinated crit: full uptime is assumed, so every Coordinated hit gives it. what else asks for a crit in the game's rows (requirement 6) is taken as always met too |
| Thousand-Puppet Pavilion, and any bullet an ability makes after its own `Delay` or `WaitDelay` | whether the game's bullets have had their tick of that frame by then isn't read: the two are native timers. it only matters to a shot without a delay, of which the live data has one such (280004300 to 280004302), taken on its parent's frame: else its hit on 46 comes on 47. a log of the two bullets' hits in the running game settles it: the same frame, or the one after (the data export's `docs/game/framecount.md`) |
| Dreamless | its +50% after a Liberation is the game's row, but that the echo gives its wearer 280011001, and that this asks for a Havoc Rover, is in the text alone |
| Twin Nova: Collapsar Blade, Midnight Veil, Tidebreaking Courage | an amount of each one's text was not traced to its damage row |
| the rest | an echo with `"buffs": true` in `data/gear/` that no kit wears is not written, nor are some weapons: using one takes writing its buffs (`docs/engine/data.md` # gear). the data export's `calc_export/calcdata/bin/calcdata.exe gear --show <name>` says what it does |

## weapons
| weapon | gap |
|---|---|
| Old Fang | the Lawless Zone clause is left out: region-locked |
| Ocean's Gift | not a gap: its text says one stack a second, but its row (110018010) has no cooldown, where its sister weapons' have 1s. the row's is kept |
| Dauntless Evernight, Commando of Conviction | the text and the rows differ at the second and fourth refinement. the rows are kept |
| Novaburst | the text and the rows differ at every refinement. the rows are kept |

# vigor
What the Account page's best lineup spends (`web/src/state/lineup.ts`), from Endstate Matrix, in live 4.0.8:
- `NewTowerParam` gives a resonator 1 Vigor (`DefaultMaxEnergy`) and lists those with 2 (`MaxEnergy`). A fight costs
  each member 1 (`DefaultCostEnergy`), and Singularity Expansion has no limit on teams (`NewTowerLevel.TeamLimit` 0)
- the forms of Rover share one Vigor: `WheelTowerData.CheckMainCharacterCorrect` turns the id of any form into the one
  in use
- left out: the 1 extra Vigor a phase lends one resonator (`SpecialUpRoleIds`, Rebecca in cycle 10), since it changes
  with every phase, and Computational Support, which spends three resonators' Vigor on a buff
