import type { Loadout } from "../engine/def/loadout.js";
import { teamPlayable } from "../engine/def/rotation.js";
import { CARTETHYIA } from "./aero/cartethyia.js";
import { CIACCONA } from "./aero/ciaccona.js";
import { IUNO, IUNO_MDPS } from "./aero/iuno.js";
import { JIANXIN } from "./aero/jianxin.js";
import { JIYAN } from "./aero/jiyan.js";
import { QINGXIAO } from "./aero/qingxiao.js";
import { QIUYUAN, QIUYUAN_MDPS } from "./aero/qiuyuan.js";
import { ROVER_AERO } from "./aero/rover_aero.js";
import { YANGYANG } from "./aero/yangyang.js";
import { SIGRIKA } from "./aero/sigrika.js";
import { AALTO } from "./aero/aalto.js";
import { AUGUSTA } from "./electro/augusta.js";
import { BULING } from "./electro/buling.js";
import { CALCHARO } from "./electro/calcharo.js";
import { HSIN_FLARE, HSIN_UNISON } from "./electro/hsin.js";
import { REBECCA } from "./electro/rebecca.js";
import { ROVER_ELECTRO, ROVER_ELECTRO_MDPS } from "./electro/rover_electro.js";
import { SUOMING, SUOMING_MDPS } from "./electro/suoming.js";
//import { WAYBREAKER } from "./electro/waybreaker.js";
import { XIANGLI_YAO } from "./electro/xiangli_yao.js";
import { YINLIN } from "./electro/yinlin.js";
import { AEMEATH_BURST as AMY_BURST, AEMEATH_RUPTURE as AMY_RUPTURE } from "./fusion/aemeath.js";
import { ANNA_CONCORD, ANNA_RUPTURE, ANNA_RUPTURE_MDPS } from "./fusion/anna.js";
import { BRANT, BRANT_MDPS } from "./fusion/brant.js";
import { CHANGLI } from "./fusion/changli.js";
import { DENIA_BURST, DENIA_STRAIN } from "./fusion/denia.js";
import { ENCORE } from "./fusion/encore.js";
import { GALBRENA } from "./fusion/galbrena.js";
import { JINGRAN } from "./fusion/jingran.js";
import { LUPA } from "./fusion/lupa.js";
import { MORNYE } from "./fusion/mornye.js";
import { MORTEFI } from "./fusion/mortefi.js";
import { CARLOTTA } from "./glacio/carlotta.js";
import { TAOQI } from "./havoc/taoqi.js";
import { HIYUKI } from "./glacio/hiyuki.js";
import { LINGYANG } from "./glacio/lingyang.js";
import { LUCILLA, LUCILLA_CHAFE } from "./glacio/lucilla.js";
import { SANHUA } from "./glacio/sanhua.js";
import { SUISUI } from "./glacio/suisui.js";
import { ZHEZHI } from "./glacio/zhezhi.js";
import { CAMELLYA_123_ALWAYS_OUTRO as CAMELLYA_123_ALWAYS } from "./havoc/camellya.js";
import { CANTARELLA } from "./havoc/cantarella.js";
import { CHISA } from "./havoc/chisa.js";
import { DANJIN } from "./havoc/danjin.js";
import { PHROLOVA } from "./havoc/phrolova.js";
import { ROCCIA, ROCCIA_MDPS } from "./havoc/roccia.js";
import { XUANLING } from "./havoc/xuanling.js";
import { JINHSI } from "./spectro/jinhsi.js";
import { LILY } from "./spectro/lily.js";
import { LUCY } from "./spectro/lucy.js";
import { LUUK } from "./spectro/luuk.js";
import { LYNAE_RUPTURE, LYNAE_STRAIN } from "./spectro/lynae.js";
import { LUCIELLE } from "./spectro/lucielle.js";
import { PHOEBE_ABSOLUTION, PHOEBE_CONFESSION } from "./spectro/phoebe.js";
import { ROVER_SPECTRO } from "./spectro/rover_spectro.js";
import { SHOREKEEPER } from "./spectro/shorekeeper.js";
import { VERINA } from "./spectro/verina.js";
import { BAIZHI } from "./glacio/baizhi.js";
import { ZANI } from "./spectro/zani.js";
import { ROVER_HAVOC as HROVER, ROVER_HAVOC_SUB } from "./havoc/rover_havoc.js";

type Slot = Loadout | Loadout[];

export const INTERCHANGEABLE = new Set<Loadout>([SHOREKEEPER, MORNYE, SUISUI, BULING, VERINA, LILY, BAIZHI, LUCIELLE]);

declare global {
  interface Array<T> {
    orSupport(this: Loadout[]): Loadout[];
  }
}
const SHOWN = new WeakMap<Loadout[], Set<Loadout>>();
Object.defineProperty(Array.prototype, "orSupport", {
  configurable: true,
  value(this: Loadout[]): Loadout[] {
    if (!this.some((l) => INTERCHANGEABLE.has(l))) {
      throw new Error(`[${this.map((l) => l.resonator.name).join(", ")}].orSupport() names no interchangeable support`);
    }
    const out = [...this, ...[...INTERCHANGEABLE].filter((l) => !this.includes(l))];
    SHOWN.set(out, new Set(this));
    return out;
  },
});

const TEAMS: Slot[][] = [

  [[LUCIELLE, MORNYE], [SANHUA, LYNAE_RUPTURE], ANNA_RUPTURE_MDPS],
  [[DENIA_BURST, MORNYE, LUCIELLE], [LUPA], ANNA_RUPTURE_MDPS],
  [[MORNYE], [LUCIELLE], ANNA_RUPTURE_MDPS],
  [[LUPA], ANNA_RUPTURE_MDPS, [LYNAE_RUPTURE]],

  [[SHOREKEEPER].orSupport(), [SANHUA], SUOMING_MDPS],
  [[SHOREKEEPER].orSupport(), [JINHSI], SUOMING_MDPS],
  [[MORNYE, LUCIELLE, SHOREKEEPER].orSupport(), [LYNAE_RUPTURE, REBECCA], SUOMING_MDPS],
  [[LUCIELLE, MORNYE, SHOREKEEPER].orSupport(), [ANNA_CONCORD], SUOMING_MDPS],

  [[SHOREKEEPER].orSupport(), [SUOMING], HSIN_UNISON],
  [[LILY], [SUOMING], HSIN_UNISON],
  [[BULING], [SUOMING], HSIN_UNISON],
  [[SUOMING], HSIN_UNISON, [JINHSI],],
  //[[SUOMING], HSIN_UNISON, [SANHUA]], // missing 10 concerto suoming no unison intro
  [[LILY],[JINHSI], HSIN_UNISON, ],
  [[BULING],[JINHSI], HSIN_UNISON, ],
  [[SHOREKEEPER].orSupport(),[JINHSI], HSIN_UNISON, ],

  [[SUISUI, CHISA].orSupport(), [ROVER_ELECTRO, CHISA], HSIN_FLARE],
  [[BAIZHI], [CHISA], HSIN_FLARE],
  [[BULING], [CHISA, ROVER_ELECTRO], HSIN_FLARE],
  [[SUISUI, CHISA].orSupport(), [LYNAE_RUPTURE, REBECCA], HSIN_FLARE],
  [[BULING, CHISA], [LYNAE_RUPTURE, REBECCA], HSIN_FLARE],

  [[MORNYE, LUCIELLE, CHISA].orSupport(), [LYNAE_RUPTURE, REBECCA], ROVER_ELECTRO_MDPS],
  [[MORNYE], [ANNA_RUPTURE], ROVER_ELECTRO_MDPS],
  [[LUCIELLE, CHISA].orSupport(), [ANNA_CONCORD], ROVER_ELECTRO_MDPS],

  [[LUPA], [MORTEFI, BRANT], JINGRAN],
  [[SHOREKEEPER, LUPA].orSupport(), [IUNO, MORTEFI], JINGRAN],
  [[MORNYE, LUPA].orSupport(), [LUPA, REBECCA], JINGRAN],
  [[MORNYE], [LYNAE_RUPTURE], JINGRAN],
  [[MORNYE, LUPA], [ANNA_RUPTURE], JINGRAN],
  [[LUCIELLE], [ANNA_CONCORD], JINGRAN],

  [[MORNYE, CIACCONA].orSupport(), [CIACCONA, JIANXIN], QINGXIAO],
  [[MORNYE, CIACCONA].orSupport(), [LYNAE_STRAIN, MORTEFI, REBECCA, AALTO], QINGXIAO],
  [[MORNYE, CIACCONA].orSupport(), [DENIA_STRAIN, SANHUA], QINGXIAO],
  [[LUCIELLE].orSupport(), [ANNA_CONCORD], QINGXIAO],

  [[SUISUI, CHISA].orSupport(), [MORTEFI, REBECCA, IUNO, CHISA], XUANLING],
  [[SUISUI, CHISA].orSupport(), [PHROLOVA], XUANLING],

  [[MORNYE].orSupport(), [REBECCA], LUCY],
  [[SHOREKEEPER].orSupport(), [REBECCA, MORTEFI], LUCY],

  [[SUISUI], [PHROLOVA], HIYUKI],
  //[[SUISUI], [LINGYANG], HIYUKI],
  [[PHROLOVA], [LUCILLA], HIYUKI],
  //[[SUISUI], [CARLOTTA], HIYUKI],
  //[HIYUKI, [CARLOTTA], [LUCILLA_CHAFE]],
  [[SUISUI, CHISA].orSupport(), [LUCILLA_CHAFE, CHISA, JIANXIN, ROVER_ELECTRO], HIYUKI],
  [[SUISUI, CHISA, MORNYE].orSupport(), [LYNAE_RUPTURE], HIYUKI],
  [[SUISUI, CHISA, LUCIELLE].orSupport(), [ANNA_CONCORD], HIYUKI],
  [[ANNA_RUPTURE], [LYNAE_RUPTURE], HIYUKI],

  // geeek double dont publish
  //[[SHOREKEEPER], [QIUYUAN, LUCILLA], SIGRIKA_DOUBLE],
  //[[LILY], [QIUYUAN, LUCILLA], SIGRIKA_DOUBLE],
  //[[SHOREKEEPER], [QIUYUAN], SIGRIKA_DOUBLE],
  //[[VERINA], [QIUYUAN], SIGRIKA_DOUBLE],

  [[SHOREKEEPER, LILY].orSupport(), [CIACCONA, CANTARELLA, QIUYUAN], SIGRIKA],
  [[SHOREKEEPER, LILY].orSupport(), [LUCILLA /*, WAYBREAKER*/], SIGRIKA],
  [[QIUYUAN], [LUCILLA /*, WAYBREAKER*/], SIGRIKA],
  [[SHOREKEEPER, LILY].orSupport(), [PHROLOVA], SIGRIKA],
  [[PHROLOVA], [QIUYUAN, LUCILLA /*, WAYBREAKER*/], SIGRIKA],
  [[MORNYE, LILY], [LYNAE_RUPTURE], SIGRIKA],
  [[CIACCONA], [QIUYUAN, LUCILLA /*, WAYBREAKER*/], SIGRIKA],
  [[SHOREKEEPER, LILY].orSupport(), [ROVER_AERO, AALTO], SIGRIKA],
  [[QIUYUAN], SIGRIKA, [IUNO]],

  [[MORNYE].orSupport(), [SANHUA], LUUK],
  [[MORNYE].orSupport(), [DENIA_STRAIN], LUUK],
  [[MORNYE].orSupport(), [LYNAE_STRAIN], LUUK],
  [[LUCIELLE].orSupport(), [ANNA_CONCORD], LUUK],

  [[MORNYE, LUCIELLE].orSupport(), [LYNAE_RUPTURE, ANNA_RUPTURE], AMY_RUPTURE],
  [[MORNYE].orSupport(), [LUPA], AMY_RUPTURE],
  [[LUPA], [LYNAE_RUPTURE, ANNA_RUPTURE], AMY_RUPTURE],
  [[ANNA_RUPTURE], [LYNAE_RUPTURE], AMY_RUPTURE],
  [[MORNYE], [LUCIELLE], AMY_RUPTURE],

  [[CHISA], [DENIA_BURST], AMY_BURST],
  [[DENIA_BURST], [LYNAE_RUPTURE, LUPA], AMY_BURST],
  [[LUPA], [ BRANT], AMY_BURST],
  [[SUISUI].orSupport(), [DENIA_BURST], AMY_BURST],
  [[SUISUI, LUPA, DENIA_BURST, CHISA].orSupport(), [ROVER_ELECTRO], AMY_BURST],
  [[LUPA, DENIA_BURST, CHISA], [LUPA], AMY_BURST],

  [[SHOREKEEPER, LILY, CIACCONA].orSupport(), [MORTEFI, IUNO, CIACCONA, LUCILLA, AALTO /*, WAYBREAKER*/], QIUYUAN_MDPS],
  [[MORNYE, CIACCONA, LILY].orSupport(), [REBECCA,LYNAE_RUPTURE], QIUYUAN_MDPS],
  [[SHOREKEEPER, LILY].orSupport(), [PHROLOVA], QIUYUAN_MDPS],

  [[SHOREKEEPER, LUPA, LILY].orSupport(), [QIUYUAN], GALBRENA],
  [[SHOREKEEPER, LILY].orSupport(), [LUCILLA], GALBRENA],
  [[QIUYUAN, LUPA], [LUCILLA /*, WAYBREAKER*/], GALBRENA],
  //[[SHOREKEEPER, LILY].orSupport(), [WAYBREAKER], GALBRENA],
  [[PHROLOVA], [QIUYUAN /*, WAYBREAKER*/], GALBRENA],

  [[LILY, LUPA, SHOREKEEPER], [PHROLOVA], GALBRENA],
  [[SHOREKEEPER, LUPA, LILY].orSupport(), [MORTEFI, IUNO], GALBRENA],
  [[LUPA], [BRANT], GALBRENA],
  [[MORNYE, LILY, DENIA_BURST].orSupport(), [LUPA], GALBRENA],
  [[MORNYE, LILY].orSupport(), [REBECCA], GALBRENA],
  [[MORNYE, LILY], [LYNAE_RUPTURE], GALBRENA],
  [[LUPA, LILY, LUCIELLE], [ANNA_CONCORD], GALBRENA ],
  [[MORNYE], [ANNA_RUPTURE], GALBRENA ],

  [[SHOREKEEPER, CIACCONA].orSupport(), [CIACCONA, JIANXIN, AALTO], IUNO_MDPS],
  [[MORNYE, CIACCONA, ANNA_RUPTURE].orSupport(), [LYNAE_RUPTURE], IUNO_MDPS],

  [[SHOREKEEPER].orSupport(), [IUNO, MORTEFI, YINLIN], AUGUSTA],
  [[MORNYE].orSupport(), [REBECCA], AUGUSTA],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE], AUGUSTA],
  [[LUCIELLE].orSupport(), [ANNA_CONCORD], AUGUSTA],

  [PHROLOVA, [JINHSI, QIUYUAN, ROCCIA /*, WAYBREAKER*/], [CANTARELLA]],
  [PHROLOVA, [DANJIN, LUCILLA, LYNAE_RUPTURE, ANNA_CONCORD, REBECCA], [CANTARELLA]],
  [PHROLOVA, [ROCCIA], [QIUYUAN]],
  [PHROLOVA, [DANJIN], [QIUYUAN]],
  [PHROLOVA, [ROCCIA], [LUCILLA /*, WAYBREAKER*/]],
  [PHROLOVA, [QIUYUAN], [LUCILLA /*, WAYBREAKER*/]],
  //[PHROLOVA, [WAYBREAKER], [LUCILLA]],
  [PHROLOVA, [DANJIN], [LUCILLA]],

  [PHROLOVA, [QIUYUAN, ROCCIA], [LYNAE_RUPTURE, ANNA_CONCORD, REBECCA]],
  [PHROLOVA, [DANJIN, LUCILLA], [LYNAE_RUPTURE, ANNA_CONCORD, REBECCA]],
  [PHROLOVA, [ANNA_RUPTURE], [LYNAE_RUPTURE]],

  [PHROLOVA, [SHOREKEEPER, LILY].orSupport(), [QIUYUAN, CANTARELLA /*, WAYBREAKER*/]],
  [PHROLOVA, [SHOREKEEPER, LILY].orSupport(), [LUCILLA, DANJIN]],
  [PHROLOVA, [QIUYUAN, ROCCIA], [SHOREKEEPER, LILY].orSupport()],
  [PHROLOVA, [DANJIN, LUCILLA], [SHOREKEEPER, LILY].orSupport()],
  [PHROLOVA, [MORNYE, LUCIELLE].orSupport(), [LYNAE_RUPTURE, ANNA_CONCORD, REBECCA]],

  [[SUISUI, CHISA, CIACCONA, ROVER_AERO].orSupport(), [SANHUA, ROVER_AERO, CHISA, AALTO], CARTETHYIA],
  [[SUISUI].orSupport(), [CIACCONA], CARTETHYIA],
  [[CHISA, ROVER_AERO, CIACCONA, LUCIELLE], [ANNA_CONCORD], CARTETHYIA],
  [[CHISA, ROVER_AERO, CIACCONA, LUCIELLE, MORNYE], [LYNAE_RUPTURE], CARTETHYIA],

  [[SHOREKEEPER, CHISA].orSupport(), [ROVER_SPECTRO, PHOEBE_CONFESSION], ZANI],
  [[CIACCONA ], [PHOEBE_CONFESSION], ZANI],
  [[CIACCONA, PHOEBE_CONFESSION], [ROVER_SPECTRO], ZANI],

  [[ROVER_SPECTRO, CIACCONA, PHOEBE_CONFESSION], [LYNAE_RUPTURE, MORTEFI, REBECCA, ANNA_CONCORD], ZANI],

  //[[SHOREKEEPER], [SANHUA, ROCCIA], CANTARELLA_MDPS],
  //[[SHOREKEEPER].orSupport(), [SANHUA, ROCCIA], CANTARELLA_MDPS],
  //[[LILY], [SANHUA, ROCCIA], CANTARELLA_MDPS],
  //[[MORNYE], [REBECCA], CANTARELLA_MDPS],
  //[[MORNYE], [LYNAE_RUPTURE], CANTARELLA_MDPS],
  //[[LUCIELLE].orSupport(), [ANNA_CONCORD], CANTARELLA_MDPS],

  [[SHOREKEEPER, DENIA_BURST].orSupport(), [SANHUA], BRANT_MDPS],
  [[MORNYE, DENIA_BURST].orSupport(), [LUPA], BRANT_MDPS],
  [[LUPA], [ANNA_CONCORD], BRANT_MDPS],
  
  [[SHOREKEEPER, CHISA].orSupport(), [ROVER_SPECTRO, CIACCONA], PHOEBE_ABSOLUTION],
  [[ROVER_SPECTRO, CIACCONA], [LYNAE_RUPTURE, MORTEFI, REBECCA], PHOEBE_ABSOLUTION],
  [[CIACCONA], [ROVER_SPECTRO ], PHOEBE_ABSOLUTION],

  [[SHOREKEEPER].orSupport(), [MORTEFI, IUNO], ROCCIA_MDPS],
  [[MORNYE].orSupport(), [REBECCA], ROCCIA_MDPS],
  [[MORNYE], [LYNAE_RUPTURE], ROCCIA_MDPS],

  [[SHOREKEEPER].orSupport(), [ZHEZHI, LUCILLA_CHAFE, YANGYANG, BRANT, TAOQI], CARLOTTA],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE, REBECCA], CARLOTTA],
  [[LUCIELLE].orSupport(), [ANNA_RUPTURE], CARLOTTA],

  [[SHOREKEEPER].orSupport(), [SANHUA,ROCCIA], CAMELLYA_123_ALWAYS],
  [[MORNYE], [LYNAE_RUPTURE], CAMELLYA_123_ALWAYS],
  [[LUCIELLE], [ANNA_CONCORD], CAMELLYA_123_ALWAYS],

  [[SHOREKEEPER].orSupport(), [YINLIN, JIANXIN], XIANGLI_YAO],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE, REBECCA], XIANGLI_YAO],

  [[SHOREKEEPER].orSupport(), [YINLIN], CALCHARO],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE, REBECCA], CALCHARO],

  [[SHOREKEEPER].orSupport(), [CANTARELLA, YINLIN, SUOMING], JINHSI],
  [[LILY], [CANTARELLA, YINLIN, SUOMING], JINHSI],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE], JINHSI],
  [[LILY], [LYNAE_RUPTURE], JINHSI],
  [[MORNYE].orSupport(), [REBECCA], JINHSI],
  [[LILY], [REBECCA], JINHSI],

  [[SHOREKEEPER].orSupport(), [ZHEZHI], JINHSI],
  [[LILY], [ZHEZHI], JINHSI],

  [[DENIA_BURST], [LUPA], CHANGLI],
  [[LUPA], [BRANT], CHANGLI],

  [[SHOREKEEPER, CIACCONA].orSupport(), [MORTEFI, IUNO, CIACCONA, AALTO], JIYAN],
  [[SHOREKEEPER, CIACCONA].orSupport(), [PHROLOVA], JIYAN],
  [[MORNYE, CIACCONA].orSupport(), [REBECCA], JIYAN],
  [[MORNYE], [LYNAE_RUPTURE], JIYAN],

  [[SHOREKEEPER].orSupport(), [SANHUA, ZHEZHI], LINGYANG],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE, REBECCA], LINGYANG],
  [[LUCIELLE].orSupport(), [ANNA_CONCORD], LINGYANG],

  [[SHOREKEEPER].orSupport(), [SANHUA], ENCORE],
  [[MORNYE, DENIA_BURST].orSupport(), [LUPA], ENCORE],
  [[LUCIELLE, LUPA].orSupport(), [ANNA_CONCORD], ENCORE],
  [[LUPA], ENCORE, [BRANT]],

  [[SHOREKEEPER].orSupport(), [ROCCIA, CANTARELLA], HROVER],
  [[SHOREKEEPER].orSupport(), [DANJIN, SANHUA], HROVER],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE, REBECCA], HROVER],
  [[LUCIELLE].orSupport(), [ANNA_CONCORD], HROVER],
  [[SHOREKEEPER].orSupport(), PHROLOVA, [ROVER_HAVOC_SUB]],
];

export interface TeamEntry { loadouts: Loadout[]; mdps: boolean[]; shown: boolean; from: number }

const UNPLAYABLE_TEAMS: { names: string[]; why: string }[] = [];

const LOADOUT_ID = new Map<Loadout, number>();
const idOf = (l: Loadout): number => {
  const seen = LOADOUT_ID.get(l);
  if (seen !== undefined) return seen;
  LOADOUT_ID.set(l, LOADOUT_ID.size);
  return LOADOUT_ID.size - 1;
};

const EXPANDED: TeamEntry[] = TEAMS.flatMap((slots, from) => {
  const mdps = slots.map((s) => !Array.isArray(s));
  const shown = slots.map((s) => (Array.isArray(s) ? SHOWN.get(s) : null) ?? null);
  const visible = (l: Loadout, slot: number): boolean => !INTERCHANGEABLE.has(l) || !shown[slot] || shown[slot]!.has(l);
  const [a, b, c] = slots.map((s) => (Array.isArray(s) ? [...new Set(s)] : [s]));
  if (mdps.filter(Boolean).length !== 1) {
    const names = [a, b, c].map((s) => s!.map((l) => l.resonator.name).join("/")).join(", ");
    throw new Error(
      `the team [${names}] needs exactly one bare loadout naming its main DPS, has ${mdps.filter(Boolean).length}`);
  }
  return a!.flatMap((x, i) => b!.flatMap((y, j) => c!.map((z, k) => ({
    loadouts: [x, y, z], mdps, from,
    shown: visible(x, 0) && visible(y, 1) && visible(z, 2),
  }))))
    .filter((team) => new Set(team.loadouts.map((l) => l.resonator)).size === team.loadouts.length)
    .filter((team) => {
      const names = team.loadouts.map((l) => l.resonator.name);
      const [x, y, z] = team.loadouts.map((l) => l.rotationLists);
      const whys = x!.flatMap((xs) => y!.flatMap((ys) => z!.map((zs) => {
        const each = xs.flatMap((rx) => ys.flatMap((ry) => zs.map((rz) => teamPlayable([rx, ry, rz], names))));
        return each.includes(null) ? null : each[0]!;
      })));
      const why = whys.find((w) => w !== null);
      if (why) UNPLAYABLE_TEAMS.push({ names, why });
      return !why;
    });
});
const keyOf = (team: TeamEntry): string => `${team.loadouts.map(idOf).join(".")}|${team.mdps.map(Number).join("")}`;

const resonatorsOf = (team: TeamEntry): string =>
  team.loadouts.map((l, i) => `${l.resonator.name}${team.mdps[i] ? "*" : ""}`).join();
const LISTED = new Set(EXPANDED.filter((team) => team.shown).map(resonatorsOf));

// A team `orSupport` fills in gives way to one listed with the same resonators.
export const ALL_TEAMS: TeamEntry[] = [...EXPANDED.reduce((by, team) => {
  const key = keyOf(team);
  const seen = by.get(key);
  if (!seen) {
    by.set(key, team);
    return by;
  }
  seen.shown ||= team.shown;
  return by;
}, new Map<string, TeamEntry>()).values()].filter((team) => team.shown || !LISTED.has(resonatorsOf(team)));

{
  const label = (l: Loadout): string =>
    `${l.resonator.name}${l.mode ? ` (${l.mode.name.replace(/^Resonance Mode - /, "")})` : ""} #${l.id}`;
  const alike = new Map<string, TeamEntry[]>();
  for (const team of ALL_TEAMS) {
    for (let s = 0; s < team.loadouts.length; s++) {
      const key = `${s}|${team.loadouts.map((l, j) => (j === s ? l.resonator.name : `${idOf(l)}${team.mdps[j] ? "m"
        : ""}`)).join(".")}`;
      const list = alike.get(key);
      if (list) list.push(team);
      else alike.set(key, [team]);
    }
  }
  const pairs = [...alike].filter(([key,
    list]) => new Set(list.map((t) => t.loadouts[Number(key.split("|")[0])])).size > 1)
    .map(([, list]) => list.map((t) => `${t.loadouts.map(label).join(" / ")} (TEAMS[${t.from}])`).join("  vs  "));
  if (pairs.length) {
    console.warn(
      `teams.ts lists ${pairs.length} team(s) twice with one resonator on two loadouts:\n  ${pairs.join("\n  ")}`);
  }
}

if (UNPLAYABLE_TEAMS.length) {
  throw new Error(`teams.ts lists ${UNPLAYABLE_TEAMS.length} team(s) the scheduler can't play:\n`
    + UNPLAYABLE_TEAMS.map((t) => `  ${t.names.join(" / ")} — ${t.why}`).join("\n"));
}

export const PRIMARY_TEAM: boolean[] = ALL_TEAMS.map((team) => team.shown);

export const teamKey = (index: number): string => `t${index}`;

export const teamAt = (key: string): TeamEntry | undefined =>
  /^t\d+$/.test(key) ? ALL_TEAMS[Number(key.slice(1))] : undefined;
