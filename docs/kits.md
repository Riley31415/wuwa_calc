# Resonator kits

Where each kit's frame data comes from, and when it last changed. **Last commit** is the kit file's last commit.
Every kit also has uncommitted Dec 13 2026 edits (at least its `body`). The ones whose frames changed that day are
named in **Dec 13**.

Sources:
- **wuwalab**: api.wuwalab.com's ability data (`docs/resonators.md`)
- **iris**: I.R.I.S. (iriscalcs.moe) frame data
- **datamine**: the 3.8.17 client, read in wuwa_extract (`docs/kit_carlotta.md`, `docs/kit_shorekeeper.md`),
  cross-checked against iris

| resonator | element | frame data | last commit | Dec 13 |
|---|---|---|---|---|
| Aalto | Aero | iris | 2026-12-06 | |
| Aero Rover | Aero | wuwalab | 2026-12-08 | |
| Aemeath | Fusion | wuwalab | 2026-12-03 | Mech form dodges (datamine) |
| Anna | Fusion | iris | 2026-12-12 | body FemaleXL |
| Augusta | Electro | wuwalab | 2026-12-03 | |
| Baizhi | Glacio | wuwalab | 2026-12-03 | successful dodges (datamine) |
| Brant | Fusion | wuwalab | 2026-12-03 | |
| Buling | Electro | wuwalab | 2026-12-03 | |
| Calcharo | Electro | iris | 2026-12-06 | back successful dodge (datamine) |
| Camellya | Havoc | wuwalab | 2026-12-03 | Blossom Mode dash (datamine) |
| Cantarella | Havoc | wuwalab | 2026-12-06 | |
| Carlotta | Glacio | datamine | 2026-12-03 | whole kit (datamine) |
| Cartethyia | Aero | wuwalab | 2026-12-08 | Fleurdelys form dodges (datamine) |
| Changli | Fusion | wuwalab | 2026-12-03 | |
| Chisa | Havoc | wuwalab | 2026-12-08 | |
| Ciaccona | Aero | wuwalab | 2026-12-10 | |
| Danjin | Havoc | wuwalab | 2026-12-03 | |
| Denia | Fusion | wuwalab | 2026-12-06 | |
| Electro Rover | Electro | wuwalab | 2026-12-06 | |
| Encore | Fusion | wuwalab | 2026-12-03 | |
| Galbrena | Fusion | wuwalab | 2026-12-03 | Hellstride (datamine) |
| Havoc Rover | Havoc | iris | 2026-12-06 | |
| Hiyuki | Glacio | wuwalab | 2026-12-03 | |
| Hsin | Electro | wuwalab | 2026-12-03 | |
| Iuno | Aero | wuwalab | 2026-12-06 | |
| Jianxin | Aero | iris | 2026-12-06 | |
| Jingran | Fusion | wuwalab | 2026-12-03 | |
| Jinhsi | Spectro | wuwalab | 2026-12-03 | |
| Jiyan | Aero | iris | 2026-12-06 | |
| Lily | Spectro | wuwalab | 2026-12-03 | |
| Lingyang | Glacio | wuwalab | 2026-12-06 | |
| Lucielle | Spectro | iris | 2026-12-12 | body FemaleMS |
| Lucilla | Glacio | wuwalab | 2026-12-03 | |
| Lucy | Spectro | wuwalab | 2026-12-03 | |
| Lupa | Fusion | wuwalab | 2026-12-06 | |
| Luuk Herssen | Spectro | wuwalab | 2026-12-06 | |
| Lynae | Spectro | wuwalab | 2026-12-06 | |
| Mornye | Fusion | wuwalab | 2026-12-03 | forward dash (datamine) |
| Mortefi | Fusion | wuwalab | 2026-12-03 | |
| Phoebe | Spectro | wuwalab | 2026-12-03 | |
| Phrolova | Havoc | wuwalab | 2026-12-03 | |
| Qingxiao | Aero | wuwalab | 2026-12-03 | |
| Qiuyuan | Aero | wuwalab | 2026-12-10 | |
| Rebecca | Electro | wuwalab | 2026-12-06 | dashes, back and forward (datamine) |
| Roccia | Havoc | wuwalab | 2026-12-06 | |
| Sanhua | Glacio | wuwalab | 2026-12-03 | |
| Shorekeeper | Spectro | datamine | 2026-12-03 | whole kit (datamine) |
| Sigrika | Aero | wuwalab | 2026-12-03 | |
| Spectro Rover | Spectro | wuwalab | 2026-12-06 | |
| Suisui | Glacio | wuwalab | 2026-12-04 | |
| Suoming | Electro | wuwalab | 2026-12-03 | |
| Taoqi | Havoc | wuwalab | 2026-12-06 | |
| Verina | Spectro | wuwalab | 2026-12-03 | |
| Xiangli Yao | Electro | iris | 2026-12-03 | |
| Xuanling | Havoc | wuwalab | 2026-12-11 | |
| Yangyang | Aero | wuwalab | 2026-12-06 | |
| Yinlin | Electro | iris | 2026-12-03 | |
| Zani | Spectro | wuwalab | 2026-12-03 | |
| Zhezhi | Glacio | wuwalab | 2026-12-03 | |

Every kit's plain dashes and successful dodges come from its body (`def/body.ts`, datamine), whatever the rest uses.

## Unimplemented
Chixia, Yuanwu, Youhu, Lumi: no kit file.
