import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Subtype, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence, matrix } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { runningAction, runningAnyOf, currentCast, triggeredAction, currentTeam, onCast, casting, previousPress, chainAs, cancelHits, queue, applyTeam, applyEnemy, revokeTeam, isHeld, addGain, addStatAs, addStat, dodging } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { DODGE, JUMP, ActionGroup, Action, Cooldown } from "../../engine/def/action.js";
import { SWAPIN } from "../../engine/def/markers.js";
import { tuneBreak } from "../../engine/def/tunebreak.js";
import { AERO_EROSION, SPECTRO_FRAZZLE, gainShield } from "../../engine/def/status.js";
import { WOODLAND_ARIA } from "../../weapons/pistol.js";
import { NM_KELPIE_MAINSLOT, NM_KELPIE, GUSTS_OF_WELKIN_5PC, FLEURDELYS_MAINSLOT, FLEURDELYS } from "../../echoes/rinascita.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { NEW_STD_PISTOL, STATIC_MIST } from "../../weapons/standard.js";
import { SOLAR_FLAME } from "../../weapons/battlepass.js";
import { HERON_MAINSLOT, MOONLIT_CLOUDS_5PC, HERON } from "../../echoes/jinzhou.js";
import { apart, timedAs } from "../timed.js";
import FRAMES from "../../../import/1407.json" with { type: "json" };

const timed = timedAs({ forte3: null });

function ciacconaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const BA1 = ciacconaAction("Quadruple Time Steps 1",
  timed([FRAMES["1407001 AM_Attack01 2"], FRAMES["1407001 AM_Attack01"]],
  { cast: Cast.Basic, castPosition: Position.Grounded }));
const EROSION = { updateDebuffs: () => applyEnemy(AERO_EROSION, 1) };

const SoloConcertS6 = ciacconaAction("Basic - Solo Concert (S6)", { node: Node.Normal, type: Type.Liberation,
  bullets: [{ hitFrame: 0, mv: 22000 }] });

const HA = ciacconaAction("Attack", timed(FRAMES["1407010 AM_Attack_Hold 2"],
  { cast: Cast.Heavy, endPosition: Position.Midair }));
// the aimed shots are the hold's length, not a state: disabled
// const AimedShot = ciacconaAction("Heavy - Aimed Shot", { input: Input.BasicHold, valid: () => false, castPriority: 2,
// node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 3261, energy: 50, concerto:
// 160,
// offtune: 1600 }] });
// const ChargedShot = ciacconaAction("Heavy - Fully Charged Aimed Shot", { input: Input.BasicHold, valid: () => false,
// castPriority: 2, node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [{ hitFrame: 0, mv: 7337, energy:
// 113, concerto: 360, offtune: 3600 }] });
const MA1 = ciacconaAction("Attack 1", timed([FRAMES["1407021 AM_AirAttack01 2"], FRAMES["1407021 AM_AirAttack01"]],
  { cast: Cast.Basic, castPosition: Position.Midair }));
const MA2 = ciacconaAction("Attack 2", timed([FRAMES["1407022 AM_AirAttack_Start"],
  FRAMES["1407022 AM_AirAttack_End 2"], FRAMES["1407022 AM_AirAttack_End"]], { cast: Cast.Basic, inputPriority: 1,
  after: [MA1], castPosition: Position.Midair, endPosition: Position.Grounded }));
const DC = ciacconaAction("Quadruple Time Steps", timed([FRAMES["1407030 AM_Move_Attack 2"],
  FRAMES["1407030 AM_Move_Attack"]], { cast: Cast.DodgeCounter }));

const SKILL_CD = new Cooldown({ frames: 60 * 10, charges: () => (isHeld(CI_S3) ? 2 : 1) });
const Skill = ciacconaAction("Harmonic Allegro", timed(FRAMES["1407101 AM_Skill01"],
  { cast: Cast.Skill, cooldown: SKILL_CD, bullets: [{ hit: 1, ...EROSION }] }));
const BA2 = ciacconaAction("Quadruple Time Steps 2",
  timed([FRAMES["1407002 AM_Attack02 2"], FRAMES["1407002 AM_Attack02"]], { cast: Cast.Basic, inputPriority: 1,
  after: [BA1, Skill] }));

const Downbeat = ciacconaAction("Quadruple Downbeat", timed(FRAMES["1407111 AM_Skill03"],
  { cast: Cast.Heavy, inputPriority: 1, minForte1: 3, node: Node.Forte, castForte1: -3,
  bullets: [{ hit: 11, ...EROSION }] }));

function cadenza(name: string, input: Input, inflict: () => void): Action {
  const TONIC = { updateDebuffs: inflict };
  // Priority 10 for the time stop only: held longer it would bar a swap for all 2240 frames
  return ciacconaAction(name, { cast: Cast.Liberation, input, totalFrames: 2240, animPriority: { 0: 10, 220: 2 },
    timestop: [0, 220], motionStop: [0, 215], cooldown: 60 * 20, endsOnReturn: true, bullets: [
      { hitFrame: 200, mv: 110042, offtune: 48000, updateDebuffs: () => gainShield() },
      { hitFrame: 246, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 326, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 424, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 522, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 620, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 718, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 816, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 914, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1012, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1110, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1208, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1306, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1404, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1502, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1600, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1698, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1796, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1894, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      { hitFrame: 1992, commitFrame: 220, mv: 612, offtune: 2182, ...TONIC },
      {
        hitFrame: 2090, commitFrame: 220, mv: 612, offtune: 2182,
        updateDebuffs: () => {
          inflict();
          revokeTeam(RECITAL);
        },
      },
    ], castConcerto: 2000, castEnergy: -12500, updateBuffs: () => applyTeam(RECITAL, 1)
  });
}
const Liberation = cadenza("Singer's Triple Cadenza", Input.Liberation, () => applyEnemy(AERO_EROSION, 1));
// The yellow Tonic is an on-screen button in the game: the hold input stands in for it
const LiberationYellow = cadenza("Singer's Triple Cadenza (Yellow Tonic)", Input.LiberationHold,
  () => applyEnemy(SPECTRO_FRAZZLE, 1));
const CADENZAS = new Set<Action>([Liberation, LiberationYellow]);
const endRecital = (): void => {
  cancelHits(CADENZAS);
  revokeTeam(RECITAL);
};
const Intro = ciacconaAction("Roaming with the Wind", timed(FRAMES["1407300 AM_SkillQte"],
  { cast: Cast.Intro, castForte1: 1, bullets: [{ hit: 1, ...EROSION }] }));
const BA3 = ciacconaAction("Quadruple Time Steps 3",
  timed([FRAMES["1407003 AM_Attack03 2"], FRAMES["1407003 AM_Attack03"]], { cast: Cast.Basic, inputPriority: 1,
  after: [BA2, Intro, DC] }));
const BA4 = ciacconaAction("Quadruple Time Steps 4", timed([FRAMES["1407004 AM_Attack04_Qin"],
    apart(FRAMES["1407004 AM_Attack04_Qin 2"])], { cast: Cast.Basic, inputPriority: 1, after: [BA3, MA2], castForte1: 1,
    castEnergy: 0, bullets: [{ hit: 4, ...EROSION }, { hitFrame: 80, commitFrame: 0, element: null, type: null,
    subtype: null, updateDebuffs: () => {
      applyTeam(SOLO_CONCERT, 1);
      if (isHeld(CI_S6)) queue(SoloConcertS6);
    } }] }));
const Outro = ciacconaAction("Windcalling Tune", { cast: Cast.Outro, totalFrames: 0,
  updateBuffs: () => applyTeam(WINDCALLING_TUNE, 1)
});

const SOLO_CONCERT = new Buff({
  name: "Ciaccona: Solo Concert",
  stats: [[Stat.DmgBonus, 24, Attribute.Aero]],
});

const RECITAL = new Buff({
  name: "Ciaccona: Recital",
  applyStats: () => {
    if (currentTeam().slots.find((m) => m.resonator === CIACCONA_RESONATOR)?.isHeld(CI_S2)) {
      addStatAs(CI_S2, Stat.DmgBonus, 40, Attribute.Aero);
    }
  },
});

const CI_INHERENT_1 = new Inherent({ name: "Inherent: Interlude Tune" });

const CI_INHERENT_2 = new Inherent({
  name: "Inherent: Winds of Rinascita",
  applyStats: () => { if (runningAction(Downbeat)) addStat(Stat.DmgBonus, 30); },
});

const WINDCALLING_TUNE = new Buff({ 
  name: "Ciaccona: Outro",
  duration: 60 * 30,
  stats: [[Stat.Amp, 100, Subtype.AeroErosion]],
});

const CIACCONA_TALENTS = new Talent({
  name: "Ciaccona: Talents",
  stats: [[Stat.BonusAtk, 11.9999997], [Stat.CritDmg, 16]],
});

// const CIACCONA_MATRIX_TEAM = new Buff({
//   name: "Ciaccona: Matrix Buff", duration: 60 * 30,
//   stats: [[Stat.DmgBonus, 20, Attribute.Aero]],
// });
// const CIACCONA_MATRIX = matrix("Ciaccona", 20, {
//   updateBuffs: () => { if (casting(Cast.Liberation)) applyTeam(CIACCONA_MATRIX_TEAM); },
// });

export const CIACCONA_RESONATOR = new Resonator({
  id: 1407,
  body: Body.FemaleM,
  release: 2.35,
  name: "Ciaccona",
  // matrix: CIACCONA_MATRIX,
  talent: CIACCONA_TALENTS,
  inherent1: CI_INHERENT_1,
  inherent2: CI_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Pistols,
  color: "#5ac4a3",
  actions: [BA1, BA1.swapIn(), BA2, BA3, BA4, HA, MA1, MA2, MA2.onInput(Input.SwapIn,
    timed([FRAMES["1407022 AM_AirAttack_Start"], FRAMES["1407022 AM_AirAttack_End 2"],
      FRAMES["1407022 AM_AirAttack_End"]], { castPosition: Position.Midair, castStamina: 0 })), DC, Skill, Downbeat,
      Liberation,
    LiberationYellow, Intro, Outro, tuneBreak(97, 96, [0, 97], [0, 70], [[72, 160000]], { 0: 11, 97: 3 })],
  maxEnergy: 12500,
  maxForte1: 3,

  updateBuffs: () => {
    const press = currentCast();
    const pressed = press.input !== Input.None && !press.swapOut && !triggeredAction();
    if (pressed && !runningAnyOf(CADENZAS)) endRecital();
    if (!dodging()) return;
    for (let p = previousPress(); p; p = p.formOf) {
      if (p === BA1 || p === BA2 || p === BA3) chainAs(p);
    }
  },

  sentOff: () => {
    endRecital();
    revokeTeam(SOLO_CONCERT);
  },

  stats: [[Stat.BaseHp, 12237.5], [Stat.BaseAtk, 375], [Stat.BaseDef, 1197.7756]],
});

const WHERE_WIND_SINGS = new Buff({
  name: "Ciaccona S1: Where Wind Sings",
  duration: 60 * 10,
  stats: [[Stat.BonusAtk, 35]],
});
const CI_S1 = new Sequence({
  name: "Ciaccona S1: Where Wind Sings",
  grants: [{ on: onCast(Cast.Basic), buff: WHERE_WIND_SINGS }],
});

const CI_S2 = new Sequence({ name: "Ciaccona S2: Song of the Four Seasons" });

const CI_S3 = new Sequence({
  name: "Ciaccona S3: Starlit Improv",
  updateBuffs: () => {
    if (runningAction(BA4)) addGain({ forte1: 1 });
  },
});

const CI_S4 = new Sequence({
  name: "Ciaccona S4: Toccata and Fugue",
  applyStats: () => {
    if (runningAction(Downbeat)) addStat(Stat.DefIgnore, 45);
    addStat(Stat.DefIgnore, 45, Type.Liberation);
  },
});

const CI_S5 = new Sequence({
  name: "Ciaccona S5: Eternal Idyll to Lasting Summer",
  stats: [[Stat.DmgBonus, 40, Type.Liberation]],
});

const CI_S6 = new Sequence({ name: "Ciaccona S6: Unending Cadence" });

const CI_SEQUENCES = [CI_S1, CI_S2, CI_S3, CI_S4, CI_S5, CI_S6];

const MA12 = new ActionGroup([MA1, MA2]);
const BA34 = new ActionGroup([BA3, BA4]);
const BA234 = new ActionGroup([BA2, BA3, BA4]);

const CI_ROTATION = new Rotation([
  SWAPIN, BA1,
  Skill, BA234.commit(0, JUMP), MA12, BA4.commit(0, JUMP), MA12, BA4,
  Downbeat, HERON.insta(DODGE), FLEURDELYS, Liberation, Outro,

  Intro, BA34.commit(0, JUMP),
  MA12, BA4,
  Skill, Downbeat, HERON.insta(DODGE), FLEURDELYS, Liberation, Outro,
]);

const CI_ROTATION_YELLOW = new Rotation([
  SWAPIN, BA1,
  Skill, BA234.commit(0, JUMP), MA12, BA4.commit(0, JUMP), MA12, BA4,
  Downbeat,HERON.insta(DODGE), FLEURDELYS, LiberationYellow, Outro,

  Intro, BA34.commit(0, JUMP),
  MA12, BA4,
  Skill, Downbeat, HERON.insta(DODGE), FLEURDELYS, LiberationYellow, Outro,
]);

const CI_ROTATION_S3 = new Rotation([
  SWAPIN, BA1,
  Skill, BA234.commit(0, JUMP), MA12, BA4,
  Skill, Downbeat, HERON.insta(DODGE), FLEURDELYS, Liberation, Outro,

  Intro, BA34,
  Skill, Downbeat, Skill, HERON.insta(DODGE), FLEURDELYS, Liberation, Outro,
]);

const CIACCONA_BUILD = {
  resonator: CIACCONA_RESONATOR,
  weapons: [WOODLAND_ARIA, NEW_STD_PISTOL, STATIC_MIST, SOLAR_FLAME],
  echoes: new Echoes({
    sets: [new EchoLoadout(NM_KELPIE_MAINSLOT, GUSTS_OF_WELKIN_5PC), new EchoLoadout(FLEURDELYS_MAINSLOT,
      GUSTS_OF_WELKIN_5PC), new EchoLoadout(HERON_MAINSLOT, MOONLIT_CLOUDS_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ATK1),
    substats: substats(Substat.CritDmg, Substat.CritRate, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Heavy),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.AtkPct, Substat.Liberation, Substat.FlatAtk,
      Substat.Basic, Substat.Heavy),
  }),
  sequences: CI_SEQUENCES,
};
export const CIACCONA = new Loadout({
  id: 14071,
  retired: [14072],
  ...CIACCONA_BUILD,
  rotation: { 0: [CI_ROTATION, CI_ROTATION_YELLOW], // 3: CI_ROTATION_S3 disabled for er and extension issue
   },
});
