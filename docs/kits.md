# Resonator kits

Where each kit's frame data comes from, and when it last changed. **Last commit** is the kit file's last commit.
Every kit also has uncommitted Dec 13 2026 edits (at least its `body`). The ones whose frames changed that day are
named in **Dec 13**.

Sources:
- **wuwalab**: api.wuwalab.com's ability data (`docs/resonators.md`)
- **iris**: I.R.I.S. (iriscalcs.moe) frame data
- **datamine**: the 3.8.17 client, read in wuwa_extract (`docs/kit_carlotta.md`, `docs/kit_shorekeeper.md`),
  cross-checked against iris

**buffs**: **game buff** kits build their buffs from the game's own buff rows (`GameBuff`, `def/gamebuff.ts`);
**old** kits write each buff by hand from its text.

| resonator | element | frame data | buffs | last commit | Dec 13 |
|---|---|---|---|---|---|
| Aalto | Aero | iris | old | 2026-12-06 | |
| Aero Rover | Aero | wuwalab | old | 2026-12-08 | |
| Aemeath | Fusion | wuwalab | old | 2026-12-03 | Mech form dodges (datamine) |
| Anna | Fusion | iris | old | 2026-12-12 | body FemaleXL |
| Augusta | Electro | wuwalab | old | 2026-12-03 | |
| Baizhi | Glacio | wuwalab | old | 2026-12-03 | successful dodges (datamine) |
| Brant | Fusion | wuwalab | old | 2026-12-03 | |
| Buling | Electro | wuwalab | old | 2026-12-03 | |
| Calcharo | Electro | iris | old | 2026-12-06 | back successful dodge (datamine) |
| Camellya | Havoc | wuwalab | old | 2026-12-03 | Blossom Mode dash (datamine) |
| Cantarella | Havoc | wuwalab | old | 2026-12-06 | |
| Carlotta | Glacio | datamine | game buff | 2026-12-03 | whole kit (datamine) |
| Cartethyia | Aero | wuwalab | old | 2026-12-08 | Fleurdelys form dodges (datamine) |
| Changli | Fusion | wuwalab | old | 2026-12-03 | |
| Chisa | Havoc | wuwalab | old | 2026-12-08 | |
| Ciaccona | Aero | wuwalab | old | 2026-12-10 | |
| Danjin | Havoc | wuwalab | old | 2026-12-03 | |
| Denia | Fusion | wuwalab | old | 2026-12-06 | |
| Electro Rover | Electro | wuwalab | old | 2026-12-06 | |
| Encore | Fusion | wuwalab | old | 2026-12-03 | |
| Galbrena | Fusion | wuwalab | old | 2026-12-03 | Hellstride (datamine) |
| Havoc Rover | Havoc | iris | old | 2026-12-06 | |
| Hiyuki | Glacio | wuwalab | old | 2026-12-03 | |
| Hsin | Electro | wuwalab | old | 2026-12-03 | |
| Iuno | Aero | wuwalab | old | 2026-12-06 | |
| Jianxin | Aero | iris | old | 2026-12-06 | |
| Jingran | Fusion | wuwalab | old | 2026-12-03 | |
| Jinhsi | Spectro | wuwalab | old | 2026-12-03 | |
| Jiyan | Aero | iris | old | 2026-12-06 | |
| Lily | Spectro | wuwalab | old | 2026-12-03 | |
| Lingyang | Glacio | wuwalab | old | 2026-12-06 | |
| Lucielle | Spectro | iris | old | 2026-12-12 | body FemaleMS |
| Lucilla | Glacio | wuwalab | old | 2026-12-03 | |
| Lucy | Spectro | wuwalab | old | 2026-12-03 | |
| Lupa | Fusion | wuwalab | old | 2026-12-06 | |
| Luuk Herssen | Spectro | wuwalab | old | 2026-12-06 | |
| Lynae | Spectro | wuwalab | old | 2026-12-06 | |
| Mornye | Fusion | wuwalab | old | 2026-12-03 | forward dash (datamine) |
| Mortefi | Fusion | wuwalab | old | 2026-12-03 | |
| Phoebe | Spectro | wuwalab | old | 2026-12-03 | |
| Phrolova | Havoc | wuwalab | old | 2026-12-03 | |
| Qingxiao | Aero | wuwalab | old | 2026-12-03 | |
| Qiuyuan | Aero | wuwalab | old | 2026-12-10 | |
| Rebecca | Electro | wuwalab | old | 2026-12-06 | dashes, back and forward (datamine) |
| Roccia | Havoc | wuwalab | old | 2026-12-06 | |
| Sanhua | Glacio | wuwalab | old | 2026-12-03 | |
| Shorekeeper | Spectro | datamine | game buff | 2026-12-03 | whole kit (datamine) |
| Sigrika | Aero | wuwalab | old | 2026-12-03 | |
| Spectro Rover | Spectro | wuwalab | old | 2026-12-06 | |
| Suisui | Glacio | wuwalab | old | 2026-12-04 | |
| Suoming | Electro | wuwalab | old | 2026-12-03 | |
| Taoqi | Havoc | wuwalab | old | 2026-12-06 | |
| Verina | Spectro | wuwalab | old | 2026-12-03 | |
| Xiangli Yao | Electro | iris | old | 2026-12-03 | |
| Xuanling | Havoc | wuwalab | old | 2026-12-11 | |
| Yangyang | Aero | wuwalab | old | 2026-12-06 | |
| Yinlin | Electro | iris | old | 2026-12-03 | |
| Zani | Spectro | wuwalab | old | 2026-12-03 | |
| Zhezhi | Glacio | wuwalab | old | 2026-12-03 | |

Every kit's plain dashes and successful dodges come from its body (`def/body.ts`, datamine), whatever the rest uses.

## Unimplemented
Chixia, Yuanwu, Youhu, Lumi: no kit file.
