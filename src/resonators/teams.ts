/**
 * Every team the comparison table runs, by slot: each entry is three positions, and stands for
 * every team picking one loadout from each. A position names a bare loadout to be a main DPS, or a
 * list of loadouts to be a support running each in turn — a support with only one choice is still
 * a one-entry list. Position matters: slot 1 runs its opener. Workers are handed a team's index
 * into `ALL_TEAMS` (`teamKey`), which both threads build alike.
 */
import type { Loadout } from "../engine/def/loadout.js";
import { teamPlayable } from "../engine/def/rotation.js";
import { CARTETHYIA } from "./aero/cartethyia.js";
import { CIACCONA, CIACCONA_YELLOW } from "./aero/ciaccona.js";
import { IUNO, IUNO_MDPS } from "./aero/iuno.js";
import { JIANXIN } from "./aero/jianxin.js";
import { JIYAN } from "./aero/jiyan.js";
import { QINGXIAO, QINGXIAO_16s } from "./aero/qingxiao.js";
import { QIUYUAN, QIUYUAN_MDPS } from "./aero/qiuyuan.js";
import { ROVER_AERO } from "./aero/rover_aero.js";
import { YANGYANG } from "./aero/yangyang.js";
import { SIGRIKA_EBA, SIGRIKA_FAST } from "./aero/sigrika.js";
import { AUGUSTA } from "./electro/augusta.js";
import { BULING } from "./electro/buling.js";
import { CALCHARO } from "./electro/calcharo.js";
import { HSIN_FLARE, HSIN_UNISON } from "./electro/hsin.js";
import { REBECCA } from "./electro/rebecca.js";
import { ROVER_ELECTRO, ROVER_ELECTRO_MDPS } from "./electro/rover_electro.js";
import { SUOMING, SUOMING_MDPS, SUOMING_MDPS_DOUBLE } from "./electro/suoming.js";
import { XIANGLI_YAO } from "./electro/xiangli_yao.js";
import { YINLIN } from "./electro/yinlin.js";
import { AEMEATH_BURST as AMY_BURST, AEMEATH_RUPTURE as AMY_RUPTURE } from "./fusion/aemeath.js";
import { ANNA_CONCORD, ANNA_RUPTURE, ANNA_RUPTURE_MDPS } from "./fusion/anna.js";
import { BRANT, BRANT_MDPS, BRANT_MDPS_DOUBLE } from "./fusion/brant.js";
import { CHANGLI } from "./fusion/changli.js";
import { DENIA_BURST, DENIA_STRAIN } from "./fusion/denia.js";
import { ENCORE } from "./fusion/encore.js";
import { GALBRENA, GALBRENA_ECHO } from "./fusion/galbrena.js";
import { JINGRAN } from "./fusion/jingran.js";
import { LUPA } from "./fusion/lupa.js";
import { MORNYE } from "./fusion/mornye.js";
import { MORTEFI } from "./fusion/mortefi.js";
import { CARLOTTA, CARLOTTA_FAST } from "./glacio/carlotta.js";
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
import { PHRO_12s, PHRO_11s, PHRO_9s } from "./havoc/phrolova.js";
import { ROCCIA, ROCCIA_MDPS } from "./havoc/roccia.js";
import { XUANLING } from "./havoc/xuanling.js";
import { JINHSI, JINHSI_SUPPORT } from "./spectro/jinhsi.js";
import { LILY } from "./spectro/lily.js";
import { LUCY } from "./spectro/lucy.js";
import { LUUK, LUUK_16s } from "./spectro/luuk.js";
import { LYNAE_RUPTURE, LYNAE_STRAIN } from "./spectro/lynae.js";
import { LUCIELLE } from "./spectro/lucielle.js";
import { PHOEBE_ABSOLUTION, PHOEBE_CONFESSION } from "./spectro/phoebe.js";
import { ROVER_SPECTRO } from "./spectro/rover_spectro.js";
import { SHOREKEEPER } from "./spectro/shorekeeper.js";
import { VERINA } from "./spectro/verina.js";
import { BAIZHI } from "./glacio/baizhi.js";
import { ZANI } from "./spectro/zani.js";
import { ROVER_HAVOC, ROVER_HAVOC_SUB } from "./havoc/rover_havoc.js";

/** One position in a team: the main DPS bare, or the list of loadouts a support position runs. */
type Slot = Loadout | Loadout[];

/** Supports that fill one another's slot: with the rest of the team held, swapping one of these for
 *  another is the same fight behind a different buffer. A slot list shows every one it names by
 *  default; the ones `orSupport()` adds behind them stay hidden until the group is opened up
 *  (page/model.ts's own `teamWanted()`). */
export const INTERCHANGEABLE = new Set<Loadout>([SHOREKEEPER, MORNYE, SUISUI, BULING, VERINA, LILY, BAIZHI, LUCIELLE]);
// TODO make interchangeable and 2 vigor auto generate from resonator

declare global {
  interface Array<T> {
    /** This slot list (at least one interchangeable support in it), then the rest of
     *  `INTERCHANGEABLE` behind it, hidden by default. */
    orSupport(this: Loadout[]): Loadout[];
  }
}
/** Per slot list `orSupport()` made, the loadouts it shows by default: the ones written in it. */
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

  // anna mdps, fusion basic concord
  [[LUCIELLE, MORNYE], [SANHUA, LYNAE_RUPTURE], ANNA_RUPTURE_MDPS],
  [[DENIA_BURST, MORNYE, LUCIELLE], [LUPA], ANNA_RUPTURE_MDPS],
  [[LUPA], ANNA_RUPTURE_MDPS, [LYNAE_RUPTURE]],

  // suoming mdps, electro basic unison
  [[SHOREKEEPER].orSupport(), [SANHUA], SUOMING_MDPS_DOUBLE],
  [[LILY].orSupport(), [JINHSI_SUPPORT], SUOMING_MDPS],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE, REBECCA], SUOMING_MDPS],
  [[LUCIELLE].orSupport(), [ANNA_CONCORD], SUOMING_MDPS],

  // hsin, Unison mode: Suoming or Jinhsi behind her hands over the Unison her Intro answers
  [[SHOREKEEPER].orSupport(), [SUOMING], HSIN_UNISON],
  [[LILY], [SUOMING], HSIN_UNISON],
  [[BULING], [SUOMING], HSIN_UNISON],
  [[SUOMING], HSIN_UNISON, [JINHSI_SUPPORT],],
  //[[SUOMING], HSIN_UNISON, [SANHUA]], // missing 10 concerto suoming no unison intro
  [[LILY],[JINHSI], HSIN_UNISON, ],
  [[BULING],[JINHSI], HSIN_UNISON, ],
  [[SHOREKEEPER].orSupport(),[JINHSI], HSIN_UNISON, ],

  // hsin (Electro Flare mode): electro skill flare
  [[SUISUI, CHISA].orSupport(), [ROVER_ELECTRO, CHISA], HSIN_FLARE],
  [[BAIZHI], [CHISA], HSIN_FLARE],
  [[BULING], [CHISA, ROVER_ELECTRO], HSIN_FLARE],
  [[SUISUI].orSupport(), [LYNAE_RUPTURE, REBECCA], HSIN_FLARE],
  [[BULING], [LYNAE_RUPTURE, REBECCA], HSIN_FLARE],

  // electro rover mdps: Apex Resonance, the Thrum of All Sounds chains
  [[MORNYE, CHISA].orSupport(), [LYNAE_RUPTURE, REBECCA], ROVER_ELECTRO_MDPS],
  [[LUCIELLE, CHISA].orSupport(), [ANNA_CONCORD], ROVER_ELECTRO_MDPS],

  // jingran: fusion heavy shielder
  [[LUPA], [MORTEFI, BRANT], JINGRAN],
  [[SHOREKEEPER, LUPA].orSupport(), [IUNO, MORTEFI], JINGRAN],
  [[MORNYE, LUPA].orSupport(), [LUPA, REBECCA], JINGRAN],
  [[MORNYE], [LYNAE_RUPTURE], JINGRAN],

  [[MORNYE, LUCIELLE, LUPA], [ANNA_RUPTURE], JINGRAN],

  // qingxiao: aero heavy/basic/liberation on tune strain
  // Baizhi shares too little Energy for Qingxiao to fill his bar beside Ciaccona or Jianxin
  [[MORNYE, CIACCONA].orSupport(), [CIACCONA, JIANXIN], QINGXIAO],
  [[MORNYE, CIACCONA].orSupport(), [LYNAE_STRAIN, MORTEFI, REBECCA], QINGXIAO],
  [[MORNYE, CIACCONA].orSupport(), [DENIA_STRAIN, SANHUA], QINGXIAO_16s],
  [[LUCIELLE].orSupport(), [ANNA_CONCORD], QINGXIAO],

  // xuanling: havoc heavy attack on Havoc Bane — Chisa's +3 to every Negative Status cap is what
  // takes Unbroken Vow off its 3-stack 30% tier onto the 4-6 stack 36% one
  [[SUISUI, CHISA].orSupport(), [MORTEFI, REBECCA, IUNO, CHISA], XUANLING],
  [[SUISUI, CHISA].orSupport(), [PHRO_9s], XUANLING],

  // lucy: spectro heavy on tune hack, with rebecca feeding her the outro
  [[MORNYE].orSupport(), [REBECCA], LUCY],
  [[SHOREKEEPER].orSupport(), [REBECCA, MORTEFI], LUCY],
  // TODO add lucielle as another default when combined with rebecca only

  // hiyuki: glacio chafe/bite — every stack the team lands calculates at the target's own limit,
  // which is why Chisa (+3 to it) and Lucilla's Chafe build stand behind her
  [[SUISUI], [PHRO_9s], HIYUKI],
  [[SUISUI], [LINGYANG], HIYUKI],
  [[PHRO_9s], [LUCILLA], HIYUKI],
  //[[SUISUI], [CARLOTTA_FAST], HIYUKI],
  //[HIYUKI, [CARLOTTA_FAST], [LUCILLA_CHAFE]],
  [[SUISUI, CHISA].orSupport(), [LUCILLA_CHAFE, LYNAE_RUPTURE, CHISA, JIANXIN, ROVER_ELECTRO], HIYUKI],

  // geeek double dont publish
  //[[SHOREKEEPER], [QIUYUAN, LUCILLA], SIGRIKA_DOUBLE],
  //[[LILY], [QIUYUAN, LUCILLA], SIGRIKA_DOUBLE],
  //[[SHOREKEEPER], [QIUYUAN], SIGRIKA_DOUBLE],
  //[[VERINA], [QIUYUAN], SIGRIKA_DOUBLE],

  // sigrika: aero + echo
  [[SHOREKEEPER, LILY].orSupport(), [CIACCONA, CANTARELLA, QIUYUAN], SIGRIKA_EBA],
  [[SHOREKEEPER, LILY].orSupport(), [LUCILLA], SIGRIKA_FAST],
  [[QIUYUAN], [LUCILLA], SIGRIKA_FAST],
  [[LILY], [PHRO_9s], SIGRIKA_FAST],
  [[PHRO_9s], [QIUYUAN, LUCILLA], SIGRIKA_FAST],
  [[MORNYE, LILY], [LYNAE_RUPTURE], SIGRIKA_FAST],
  [[CIACCONA], [QIUYUAN, LUCILLA], SIGRIKA_FAST],
  [[SHOREKEEPER].orSupport(), [ROVER_AERO], SIGRIKA_FAST],
  [[QIUYUAN], SIGRIKA_FAST, [IUNO]],

  // luuk: spectro basic, tune strain
  [[MORNYE].orSupport(), [SANHUA], LUUK_16s],
  [[MORNYE].orSupport(), [DENIA_STRAIN], LUUK_16s],
  // Baizhi shares too little Energy for Luuk to fill his bar beside Lynae
  [[MORNYE].orSupport(), [LYNAE_STRAIN], LUUK],
  [[LUCIELLE].orSupport(), [ANNA_CONCORD], LUUK],

  // aemeath (amy): fusion liberation on tune rupture — Mornye and Lynae answer the break beside her
  [[LUCIELLE].orSupport(), [LYNAE_RUPTURE, ANNA_RUPTURE], AMY_RUPTURE],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE,LUPA, ANNA_RUPTURE], AMY_RUPTURE],

  [[LUPA], [LYNAE_RUPTURE, ANNA_RUPTURE], AMY_RUPTURE],
  [[DENIA_BURST], [ANNA_RUPTURE], AMY_RUPTURE],
  [[ANNA_RUPTURE], [LYNAE_RUPTURE], AMY_RUPTURE],
  [[MORNYE], [LUCIELLE], AMY_RUPTURE],

  // aemeath: fusion liberation on fusion burst — Denia's Burst mode feeds the stacks and amplifies
  [[SUISUI, CHISA], [DENIA_BURST], AMY_BURST],
  [[DENIA_BURST], [LYNAE_RUPTURE, LUPA], AMY_BURST],
  [[LUPA], [ BRANT], AMY_BURST],
  [[SUISUI, DENIA_BURST, CHISA].orSupport(), [DENIA_BURST], AMY_BURST],
  // Baizhi shares too little Energy for Aemeath to fill her bar beside Jianxin or Electro Rover
  [[SUISUI, LUPA, DENIA_BURST, CHISA].orSupport(), [ROVER_ELECTRO], AMY_BURST],
  [[LUPA, DENIA_BURST, CHISA], [LUPA], AMY_BURST],

  // qiuyuan: aero heavy echo
  [[SHOREKEEPER, CIACCONA].orSupport(), [MORTEFI, IUNO, CIACCONA, LUCILLA], QIUYUAN_MDPS],
  [[LILY], [MORTEFI, IUNO, CIACCONA, LUCILLA], QIUYUAN_MDPS],
  [[MORNYE, CIACCONA].orSupport(), [REBECCA,LYNAE_RUPTURE], QIUYUAN_MDPS],
  [[LILY], [REBECCA,LYNAE_RUPTURE], QIUYUAN_MDPS],
  [[SHOREKEEPER].orSupport(), [PHRO_9s], QIUYUAN_MDPS],
  [[LILY], [PHRO_9s], QIUYUAN_MDPS],

  // galbrena: fusion echo focused
  [[SHOREKEEPER, LUPA].orSupport(), [QIUYUAN, LUCILLA], GALBRENA_ECHO],
  [[LILY], [QIUYUAN, LUCILLA], GALBRENA_ECHO],

  [[QIUYUAN], [LUCILLA], GALBRENA],
  [[PHRO_9s], [QIUYUAN], GALBRENA],

  // galbrena: fusion echo heavy mix
  [[LILY, LUPA, SHOREKEEPER], [PHRO_9s], GALBRENA],
  [[SHOREKEEPER, LUPA].orSupport(), [MORTEFI, IUNO], GALBRENA],
  [[LILY], [MORTEFI, IUNO], GALBRENA],
  [[LUPA], [BRANT], GALBRENA],
  [[MORNYE, DENIA_BURST].orSupport(), [LUPA], GALBRENA],
  [[LILY], [LUPA], GALBRENA],
  [[MORNYE, DENIA_BURST].orSupport(), [REBECCA], GALBRENA],
  [[LILY], [REBECCA], GALBRENA],
  [[MORNYE], [LYNAE_RUPTURE], GALBRENA],
  
  // mono fus galb
  [[LUPA], [ANNA_RUPTURE], GALBRENA ],
  [[LUPA], GALBRENA, [ANNA_RUPTURE] ],

  // iuno mdps: aero + echo
  [[SHOREKEEPER, CIACCONA].orSupport(), [CIACCONA, JIANXIN], IUNO_MDPS],
  [[MORNYE, CIACCONA, ANNA_RUPTURE].orSupport(), [LYNAE_RUPTURE], IUNO_MDPS],

  // augusta: electro heavy shielder
  [[SHOREKEEPER].orSupport(), [IUNO, MORTEFI, YINLIN], AUGUSTA],
  [[MORNYE].orSupport(), [REBECCA], AUGUSTA],
  [[MORNYE], [LYNAE_RUPTURE], AUGUSTA],

  // phrolova: havoc, echo, skill
  // each team on the loadout that beats the other two at both S0 and S2: 3 Forte Basics (PHRO_9s),
  // 4 (PHRO_11s) or 5 (PHRO_12s)
  [PHRO_12s, [JINHSI_SUPPORT], [CANTARELLA]],
  [PHRO_9s, [DANJIN], [LYNAE_RUPTURE, LUCILLA]],
  [PHRO_11s, [QIUYUAN], [LUCILLA]],
  [PHRO_12s, [QIUYUAN], [LYNAE_RUPTURE]],
  [PHRO_11s, [LUCILLA], [LYNAE_RUPTURE, CANTARELLA]],
  [PHRO_11s, [DANJIN], [QIUYUAN, CANTARELLA]],
  [PHRO_11s, [LYNAE_RUPTURE], [LUCILLA, QIUYUAN, CANTARELLA]],

  [PHRO_12s, [QIUYUAN, ROCCIA], [CANTARELLA]],
  [PHRO_11s, [ROCCIA], [QIUYUAN]],

  [PHRO_12s, [SHOREKEEPER].orSupport(), [QIUYUAN, CANTARELLA, ROCCIA]],
  [PHRO_12s, [LILY], [QIUYUAN, CANTARELLA, ROCCIA]],
  [PHRO_12s, [SHOREKEEPER].orSupport(), [DANJIN]],
  [PHRO_12s, [LILY], [DANJIN]],
  [PHRO_12s, [SHOREKEEPER].orSupport(), [LUCILLA]],
  [PHRO_12s, [LILY], [LUCILLA]],
  [PHRO_12s, [QIUYUAN], [SHOREKEEPER].orSupport()],
  [PHRO_12s, [QIUYUAN], [LILY]],
  [PHRO_11s, [DANJIN], [SHOREKEEPER].orSupport()],
  [PHRO_11s, [DANJIN], [LILY]],

  [PHRO_11s, [MORNYE, ANNA_RUPTURE], [LYNAE_RUPTURE]],
  [PHRO_11s, [LUCIELLE], [ANNA_CONCORD]],

  // cartethyia: aero HP-scaling basic attack on Aero Erosion — Aero Rover and Chisa both raise the
  // status's own cap, which is what her Erosion ticks and her Blade's amplification both read
  [[CHISA, ROVER_AERO, CIACCONA], [SANHUA, ROVER_AERO], CARTETHYIA],
  [[SUISUI, CHISA, CIACCONA].orSupport(), [SANHUA, ROVER_AERO, CHISA], CARTETHYIA],
  [[SUISUI].orSupport(), [CIACCONA], CARTETHYIA],
  [[CHISA, ROVER_AERO, CIACCONA, LUCIELLE], [ANNA_CONCORD], CARTETHYIA],
  [[CHISA, ROVER_AERO, CIACCONA, LUCIELLE, MORNYE], [LYNAE_RUPTURE], CARTETHYIA],

  // zani: spectro frazzle heavy
  // Baizhi shares too little Energy for Zani (beside Spectro Rover) or Phoebe to fill their bar
  [[SHOREKEEPER, CHISA].orSupport(), [ROVER_SPECTRO, PHOEBE_CONFESSION], ZANI],
  [[ROVER_SPECTRO, CIACCONA_YELLOW, PHOEBE_CONFESSION], [LYNAE_RUPTURE, MORTEFI, REBECCA], ZANI],
  [[CIACCONA_YELLOW, ROVER_SPECTRO], [ROVER_SPECTRO, PHOEBE_CONFESSION], ZANI],

  // cantarella: havoc basic, echo
  //[[SHOREKEEPER], [SANHUA, ROCCIA], CANTARELLA_MDPS],
  //[[SHOREKEEPER].orSupport(), [SANHUA, ROCCIA], CANTARELLA_MDPS],
  //[[LILY], [SANHUA, ROCCIA], CANTARELLA_MDPS],
  //[[MORNYE], [REBECCA], CANTARELLA_MDPS],
  //[[MORNYE], [LYNAE_RUPTURE], CANTARELLA_MDPS],
  //[[LUCIELLE].orSupport(), [ANNA_CONCORD], CANTARELLA_MDPS],

  // brant: fusion basic
  [[SHOREKEEPER, DENIA_BURST].orSupport(), [SANHUA], BRANT_MDPS_DOUBLE],
  [[MORNYE, DENIA_BURST].orSupport(), [LUPA], BRANT_MDPS],
  [[LUPA], [ANNA_CONCORD], BRANT_MDPS],
  [[LUPA], [ANNA_RUPTURE], BRANT_MDPS],
  
  // phoebe - spectro frazzle heavy
  [[SHOREKEEPER, CHISA].orSupport(), [ROVER_SPECTRO, CIACCONA_YELLOW], PHOEBE_ABSOLUTION],
  [[ROVER_SPECTRO, CIACCONA_YELLOW], [LYNAE_RUPTURE, MORTEFI, REBECCA], PHOEBE_ABSOLUTION],
  [[CIACCONA_YELLOW], [ROVER_SPECTRO ], PHOEBE_ABSOLUTION],

  // roccia: havoc heavy
  [[SHOREKEEPER].orSupport(), [MORTEFI, IUNO], ROCCIA_MDPS],
  [[MORNYE].orSupport(), [REBECCA], ROCCIA_MDPS],
  [[MORNYE], [LYNAE_RUPTURE], ROCCIA_MDPS],

  // carlotta: glacio skill
  // Baizhi shares too little Energy for Carlotta to fill her bar beside Brant (4 ER rolls wanted)
  [[SHOREKEEPER].orSupport(), [ZHEZHI, LUCILLA_CHAFE, YANGYANG, BRANT, TAOQI], CARLOTTA],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE, REBECCA], CARLOTTA],
  [[LUCIELLE].orSupport(), [ANNA_RUPTURE], CARLOTTA],

  // camellya: havoc basic
  [[SHOREKEEPER].orSupport(), [SANHUA,ROCCIA], CAMELLYA_123_ALWAYS],
  [[MORNYE], [LYNAE_RUPTURE], CAMELLYA_123_ALWAYS],
  [[LUCIELLE], [ANNA_CONCORD], CAMELLYA_123_ALWAYS],

  // xiangli yao: electro liberation
  [[SHOREKEEPER].orSupport(), [YINLIN, JIANXIN], XIANGLI_YAO],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE, REBECCA], XIANGLI_YAO],

  // calcharo: electro liberation
  [[SHOREKEEPER].orSupport(), [YINLIN], CALCHARO],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE, REBECCA], CALCHARO],

  // jinhsi: spectro skill
  [[SHOREKEEPER].orSupport(), [CANTARELLA, YINLIN, SUOMING], JINHSI],
  [[LILY], [CANTARELLA, YINLIN, SUOMING], JINHSI],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE], JINHSI],
  [[LILY], [LYNAE_RUPTURE], JINHSI],
  [[MORNYE].orSupport(), [REBECCA], JINHSI],
  [[LILY], [REBECCA], JINHSI],

  [[SHOREKEEPER].orSupport(), [ZHEZHI], JINHSI],
  [[LILY], [ZHEZHI], JINHSI],

  // changli: fusion skill+liberation
  [[DENIA_BURST], [LUPA], CHANGLI],
  [[LUPA], [BRANT], CHANGLI],

  // jiyan: aero heavy
  [[SHOREKEEPER, CIACCONA].orSupport(), [MORTEFI, IUNO, CIACCONA], JIYAN],
  [[SHOREKEEPER, CIACCONA].orSupport(), [PHRO_9s], JIYAN],
  [[MORNYE, CIACCONA].orSupport(), [REBECCA], JIYAN],
  [[MORNYE], [LYNAE_RUPTURE], JIYAN],

  // lingyang: glacio basic+skill
  [[SHOREKEEPER].orSupport(), [SANHUA, ZHEZHI], LINGYANG],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE, REBECCA], LINGYANG],
  [[LUCIELLE].orSupport(), [ANNA_CONCORD], LINGYANG],

  // encore: fusion basic
  [[SHOREKEEPER].orSupport(), [SANHUA], ENCORE],
  [[MORNYE, DENIA_BURST].orSupport(), [LUPA], ENCORE],
  [[LUCIELLE, LUPA].orSupport(), [ANNA_CONCORD], ENCORE],
  [[LUPA], ENCORE, [BRANT]],

  // havoc rover: havoc, mixed
  [[SHOREKEEPER].orSupport(), [ROCCIA, CANTARELLA], ROVER_HAVOC],
  [[SHOREKEEPER].orSupport(), [DANJIN, SANHUA], ROVER_HAVOC],
  [[MORNYE].orSupport(), [LYNAE_RUPTURE, REBECCA], ROVER_HAVOC],
  [[LUCIELLE].orSupport(), [ANNA_CONCORD], ROVER_HAVOC],

  [[SHOREKEEPER].orSupport(), PHRO_9s, [ROVER_HAVOC_SUB]],
];

/** `mdps[i]`: whether slot i is the team's one main DPS — per team, never stamped on the shared
 *  Loadout. `shown`: whether some slot list names every interchangeable support on it outright,
 *  rather than through `orSupport()` (`PRIMARY_TEAM`). `from`: which line of `TEAMS` named it first. */
export interface TeamEntry { loadouts: Loadout[]; mdps: boolean[]; shown: boolean; from: number }

/** Teams the scheduler can't play — thrown below so the roster's mistake shows on the loading screen. */
const UNPLAYABLE_TEAMS: { names: string[]; why: string }[] = [];

/** A stable number per distinct Loadout, so a team's identity is the objects it holds rather than
 *  the names on them — Phrolova's three loadouts share a resonator and a mode, and are not the same. */
const LOADOUT_ID = new Map<Loadout, number>();
const idOf = (l: Loadout): number => {
  const seen = LOADOUT_ID.get(l);
  if (seen !== undefined) return seen;
  LOADOUT_ID.set(l, LOADOUT_ID.size);
  return LOADOUT_ID.size - 1;
};

/** `TEAMS` expanded: every pick of one loadout per slot, minus any that repeats a resonator. */
const EXPANDED: TeamEntry[] = TEAMS.flatMap((slots, from) => {
  // a bare loadout is a main DPS; a list is a support position, however many choices it holds
  const mdps = slots.map((s) => !Array.isArray(s));
  // a plain list shows everyone in it; an `orSupport()` list only those written in it
  const shown = slots.map((s) => (Array.isArray(s) ? SHOWN.get(s) : null) ?? null);
  const visible = (l: Loadout, slot: number): boolean => !INTERCHANGEABLE.has(l) || !shown[slot] || shown[slot]!.has(l);
  const [a, b, c] = slots.map((s) => (Array.isArray(s) ? [...new Set(s)] : [s]));
  // exactly one main DPS per team: the cost modes' grant goes to them alone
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
    // every chain level its members declare rotations for must be playable (rotation.ts `teamPlayable()`)
    .filter((team) => {
      const names = team.loadouts.map((l) => l.resonator.name);
      const [x, y, z] = team.loadouts.map((l) => l.rotations);
      let why: string | null = null;
      for (const rx of x!) for (const ry of y!) for (const rz of z!) why ??= teamPlayable([rx, ry, rz], names);
      if (why) UNPLAYABLE_TEAMS.push({ names, why });
      return why === null;
    });
});
const keyOf = (team: TeamEntry): string => `${team.loadouts.map(idOf).join(".")}|${team.mdps.map(Number).join("")}`;

/** One row per distinct team. The same three loadouts, in the same three positions, with the same
 *  main-DPS slots, is the same fight however many entries produced it — the rosters overlap
 *  constantly. First occurrence keeps its place. */
export const ALL_TEAMS: TeamEntry[] = [...EXPANDED.reduce((by, team) => {
  const key = keyOf(team);
  const seen = by.get(key);
  if (!seen) {
    by.set(key, team);
    return by;
  }
  // shown if any line names it outright
  seen.shown ||= team.shown;
  return by;
}, new Map<string, TeamEntry>()).values()];

// two teams alike but for one slot holding two loadouts of the same resonator (Sigrika FAST vs EBA)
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

/** The teams the table runs by default: every one some line names outright (`TeamEntry.shown`).
 *  The ones only `orSupport()` reaches are never solved until the group is opened (page/model.ts's
 *  own `teamWanted()`). */
export const PRIMARY_TEAM: boolean[] = ALL_TEAMS.map((team) => team.shown);

/** A team's key: its slot in `ALL_TEAMS`. No dash — a row key is this plus per-member combo keys. */
export const teamKey = (index: number): string => `t${index}`;

/** `undefined` for a stale key, so an old bookmark falls back to the table. */
export const teamAt = (key: string): TeamEntry | undefined =>
  /^t\d+$/.test(key) ? ALL_TEAMS[Number(key.slice(1))] : undefined;
