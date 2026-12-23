import { Rarity, Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, onAction, runningAction, queue, queueQTE, applyCurrent, applyTeam, revokeTeam, isHeld, stacksOf, removeStack, revokeCurrent, addStat, frozenStacks, addStamina } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { Action, ActionGroup } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { tuneBreak, SWORD_BREAK } from "../../engine/def/tunebreak.js";
import { EMERALD_OF_GENESIS, OVERTURE } from "../../weapons/standard.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON, BELL_BORNE_GEOCHELONE_MAINSLOT, BELL_BORNE_GEOCHELONE } from "../../echoes/jinzhou.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { BLAZING_BRILLIANCE } from "../../weapons/sword.js";
import { LUMINGLOSS, FEATHER_EDGE } from "../../weapons/battlepass.js";
import { timed } from "../timed.js";
import FRAMES from "../../../import/1102.json" with { type: "json" };

function sanhuaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Glacio, scaling: Scaling.Atk, ...def });
}

const Intro = sanhuaAction("Freezing Thorns", timed(FRAMES["1102040 AM_SkillQte"],
  { cast: Cast.Intro, updateBuffs: () => applyCurrent(THORN_BUFF, 1) }));
const Outro = sanhuaAction("Silversnow", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => queueQTE(SANHUA_OUTRO)
});

const Skill = sanhuaAction("Eternal Frost", timed(FRAMES["1102020 AM_Skill02"], { cast: Cast.Skill, cooldown: 60 * 10,
  updateBuffs: () => applyCurrent(PRISM_BUFF, 1) }));
const Liberation = sanhuaAction("Glacial Gaze", timed(FRAMES["1102030 AM_Burst01"], { cast: Cast.Liberation,
  cooldown: 60 * 16, updateBuffs: () => applyCurrent(GLACIER_BUFF, 1) }));

const BA1 = sanhuaAction("Frigid Light 1", timed(FRAMES["1102001 AM_Attack01"],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const BA2 = sanhuaAction("Frigid Light 2", timed(FRAMES["1102002 AM_Attack02"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1], castPosition: Position.Grounded }));
const BA3 = sanhuaAction("Frigid Light 3", timed(FRAMES["1102003 AM_Attack03"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2] }));
const BA4 = sanhuaAction("Frigid Light 4", timed(FRAMES["1102004 AM_Attack04"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA3] }));
const BA5 = sanhuaAction("Frigid Light 5", timed(FRAMES["1102005 AM_Attack05"], { cast: Cast.Basic, inputPriority: 1,
  after: [BA4] }));
const HA = sanhuaAction("Frigid Light", timed(FRAMES["1102010 AM_Skill01_2"], { cast: Cast.Heavy }));
const MA = sanhuaAction("Frigid Light Plunge", timed(FRAMES["1102007 AM_AirAttack_End midair"],
  { cast: Cast.Basic, castPosition: Position.Midair, endPosition: Position.Grounded }));
const BA23 = new ActionGroup([BA2, BA3]);
const BA234 = new ActionGroup([BA2, BA3, BA4]);

const FHA = sanhuaAction("Detonate", timed(FRAMES["1102011 AM_Skill01_1"], { cast: Cast.Heavy, inputPriority: 1,
    after: [BA5, Skill, Intro, Liberation], updateBuffs: () => {
  if (!isHeld(SANHUA_S2)) addStamina(-1000);
}, bullets: [{ hit: 1, updateDebuffs: () => {
        if (stacksOf(THORN_BUFF)) { queue(DETONATE_THORN); removeStack(THORN_BUFF, 1); }
        if (stacksOf(PRISM_BUFF)) { queue(DETONATE_PRISM); removeStack(PRISM_BUFF, 1); }
        const glaciers = stacksOf(GLACIER_BUFF);
        for (let i = 0; i < glaciers; i++) queue(DETONATE_GLACIER);
        if (glaciers) removeStack(GLACIER_BUFF, glaciers);
      } }] }));
const DETONATE_THORN = sanhuaAction("Forte - Ice Burst (Thorn)", { node: Node.Normal, type: Type.Skill,
  bullets: [{ hitFrame: 75, mv: 5965, energy: 200, concerto: 0 }] });
const DETONATE_PRISM = sanhuaAction("Forte - Ice Burst (Prism)", { node: Node.Normal, type: Type.Skill,
  bullets: [{ hitFrame: 62, mv: 7953, energy: 700, concerto: 1500 }], });
const DETONATE_GLACIER = sanhuaAction("Forte - Ice Burst (Glacier)", { node: Node.Normal, type: Type.Skill,
  bullets: [{ hitFrame: 75, mv: 13917, energy: 700, concerto: 1500 }], });

const CONDENSATION = new Buff({
  name: "Inherent: Condensation",
  duration: 60 * 8,
  stats: [[Stat.DmgBonus, 20, Type.Skill]],
});
const SH_INHERENT_1 = new Inherent({
  name: "Inherent: Condensation",
  grants: [{ on: onAction(Intro), buff: CONDENSATION }],
});

const AVALANCHE = new Buff({
  name: "Inherent: Avalanche",
  duration: 60 * 8,
  applyStats: () => {
    if (runningAction(DETONATE_THORN) || runningAction(DETONATE_PRISM) || runningAction(DETONATE_GLACIER))
      addStat(Stat.DmgBonus, 20);
  },
});
const SH_INHERENT_2 = new Inherent({
  name: "Inherent: Avalanche",
  grants: [{ on: onAction(BA5), buff: AVALANCHE }],
});

const S1_CRIT = new Buff({
  name: "Sanhua S1: Solitude's Embrace",
  duration: 60 * 10,
  stats: [[Stat.CritRate, 15]],
});

const S4_WINDOW = new Buff({
  name: "Sanhua S4: Blade Mastery",
  duration: 60 * 5,
  applyStats: () => { if (runningAction(FHA)) addStat(Stat.DmgBonus, 120); },
  afterAction: () => { if (runningAction(FHA)) revokeCurrent(S4_WINDOW); },
});

const S6_ATK = new Buff({
  name: "Sanhua S6: Daybreak Radiance", maxStacks: 2, duration: 60 * 20,
  applyStats: () => { if (!isHeld(SANHUA_RESONATOR)) addStat(Stat.BonusAtk, 10 * frozenStacks()); },
  updateBuffs: () => { if (casting(Cast.Intro) && isHeld(SANHUA_RESONATOR)) revokeTeam(S6_ATK); },
});

const THORN_BUFF = new Buff({
  name: "Sanhua: Ice Thorn",
});
const PRISM_BUFF = new Buff({
  name: "Sanhua: Ice Prism",
});
const GLACIER_BUFF = new Buff({
  name: "Sanhua: Glacier", maxStacks: 2, duration: 60 * 5,
});

const SANHUA_OUTRO = new Buff({
  name: "Sanhua: Outro",
  duration: 60 * 14,
  stats: [[Stat.Amp, 38, Type.Basic]],
  lostOnSwap: true,
});

const SANHUA_S1 = new Sequence({
  name: "Sanhua S1: Solitude's Embrace",
  grants: [{ on: onAction(BA5), buff: S1_CRIT }],
});

const SANHUA_S2 = new Sequence({ name: "Sanhua S2: Snowy Clarity" });

const SANHUA_S3 = new Sequence({
  name: "Sanhua S3: Anomalous Vision", stats: [[Stat.DmgBonus, 24.5]],
});

const SANHUA_S4 = new Sequence({
  name: "Sanhua S4: Blade Mastery",
  grants: [{ on: onAction(Liberation), buff: S4_WINDOW }],
});

const SANHUA_S5 = new Sequence({
  name: "Sanhua S5: Unraveling Fate",
  applyStats: () => {
    if (runningAction(DETONATE_THORN) || runningAction(DETONATE_PRISM) || runningAction(DETONATE_GLACIER))
      addStat(Stat.CritDmg, 100);
  },
  grants: [{ on: onAction(Liberation), buff: GLACIER_BUFF }],
});

const SANHUA_S6 = new Sequence({
  name: "Sanhua S6: Daybreak Radiance",
  updateBuffs: () => {
    if (runningAction(DETONATE_PRISM) || runningAction(DETONATE_GLACIER)) applyTeam(S6_ATK, 1);
  },
});

const SANHUA_TALENTS = new Talent({
  name: "Sanhua: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.DmgBonus, 12, Attribute.Glacio]],
});

const SANHUA_RESONATOR = new Resonator({
  id: 1102,
  body: Body.FemaleM,
  release: 1.0,
  name: "Sanhua",
  talent: SANHUA_TALENTS,
  inherent1: SH_INHERENT_1,
  inherent2: SH_INHERENT_2,
  element: Attribute.Glacio,
  weapon: WeaponType.Sword,
  color: "#5fc9e8",
  actions: [Intro, Outro, Skill, Liberation, BA1, BA2, BA2.swapIn(), BA3, BA4, BA5, HA, MA, MA.swapIn(), FHA,
    tuneBreak(92, 92, [0, 92], [0, 70], SWORD_BREAK)],
  maxEnergy: 10000,
  tier: Rarity.FreeS6,

  stats: [[Stat.BaseHp, 10062.5], [Stat.BaseAtk, 275], [Stat.BaseDef, 941.1094]],
});

const SH_ROTATION_S5 = new Rotation([
  SWAPIN, BA23,
  Intro, Skill, Liberation, FHA, HERON.insta(), BELL_BORNE_GEOCHELONE, Outro,
]);
const SH_ROTATION = new Rotation([
  SWAPIN, BA234, Skill, Liberation, FHA, HERON.insta(), BELL_BORNE_GEOCHELONE, Outro,
  Intro, FHA, Skill, Liberation, FHA, HERON.insta(), BELL_BORNE_GEOCHELONE, Outro,
]);

export const SANHUA = new Loadout({
  id: 11021,
  resonator: SANHUA_RESONATOR,
  weapons: [EMERALD_OF_GENESIS, BLAZING_BRILLIANCE, OVERTURE, LUMINGLOSS, FEATHER_EDGE],
  echoes: new Echoes({
    sets: [new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC), new EchoLoadout(BELL_BORNE_GEOCHELONE_MAINSLOT,
      MOONLIT_CLOUDS_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Glacio3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Skill, Substat.FlatAtk,
      Substat.Liberation, Substat.Heavy),
  }),
    rotation: { 0: SH_ROTATION, 5: SH_ROTATION_S5 },
  sequences: [SANHUA_S1, SANHUA_S2, SANHUA_S3, SANHUA_S4, SANHUA_S5, SANHUA_S6],
});
