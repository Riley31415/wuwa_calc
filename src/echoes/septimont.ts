import { Stat, Attribute, Type, Cast, Scaling, BuffTarget, Position } from "../engine/def/stats.js";
import { Buff, Sonata, Sonata3pc, Sonata2pc } from "../engine/def/gear.js";
import { Mainslot } from "../engine/def/resonator.js";
import { NM_HECATE_MAINSLOT } from "./rinascita.js";
import { casting, applied, appliedByMe, onCast, onType, onApplied, cancelHits, queue, stacksOf, stacksOfEnemy, stacksOfTeam, applyCurrent, applyTeam, maxEnergy, addStat } from "../engine/hooks/context.js";
import { Action, Cooldown } from "../engine/def/action.js";
import { SHIELD, HAVOC_BANE } from "../engine/def/status.js";
import { PseudoTransformEcho, InstaSummonEcho, SummonEcho, TransformEcho } from "./echo.js";
import { EchoRecord } from "./record.js";

export const DREAM_OF_THE_LOST_3PC = new Sonata3pc({
  id: 19,
  name: "Dream of the Lost 3pc",
  echoes: () => [NM_HECATE_MAINSLOT, FENRICO_MAINSLOT], applyStats: () => {
    if (maxEnergy() !== 0) return;
    addStat(Stat.CritRate, 20);
    addStat(Stat.DmgBonus, 35, Type.Echo);
  },
});

export const FALSE_SOVEREIGN_MAINSLOT = new Mainslot({
  id: 6000121,
  name: "False Sovereign",
  cost: 4,
  updateBuffs: () => { if (casting(Cast.Intro)) queue(FALSE_SOVEREIGN_INTRO); },
  stats: [[Stat.DmgBonus, 12, Attribute.Electro], [Stat.DmgBonus, 12, Type.Heavy]],
});
export const FALSE_SOVEREIGN = new TransformEcho("Echo - False Sovereign", {
  mainslot: FALSE_SOVEREIGN_MAINSLOT, castPosition: Position.Grounded, animFrames: 61,
  bullets: [25, 31, 40, 48].map((f) => ({ hitFrame: f, commitFrame: f - 19, mv: 5535, energy: 76 })),
  cooldown: new Cooldown({ frames: 60 * 8, charges: 2 }),
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo,
});
export const FALSE_SOVEREIGN_INTRO = new Action("Echo - False Sovereign (Intro)", {
  element: Attribute.Electro, scaling: Scaling.Atk, type: Type.Echo, bullets: [{ hitFrame: 80, commitFrame: 0,
    mv: 40500 }],
});

export const CROWN_STACKS = new Buff({
  name: "Crown of Valor", maxStacks: 5, duration: 60 * 4,
  stats: [[Stat.BonusAtk, 6], [Stat.CritDmg, 4]], perStack: true,
});
export const COV_3PC = new Sonata3pc({
  id: 20,
  name: "Crown of Valor 3pc",
  echoes: () => [FALSE_SOVEREIGN_MAINSLOT, MYA_MAINSLOT], grants: [{ on: onApplied(SHIELD), buff: CROWN_STACKS,
    stacks: () => applied(SHIELD) }],
});

export const MYA_MAINSLOT = new Mainslot({
  id: 6000160,
  name: "Lady of the Sea",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Type.Liberation], [Stat.DmgBonus, 12, Attribute.Aero]],
});
export const MYA = new SummonEcho("Echo - Lady of the Sea", {
  mainslot: MYA_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Aero, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [...[0, 0, 12, 12, 24, 24, 36, 36, 48, 48].map((f) => ({ hitFrame: f, commitFrame: 0, mv: 1368,
    energy: 19 })), { hitFrame: 60, commitFrame: 0, mv: 16416, energy: 228 }],
});

export const LIONESS_OF_GLORY_MAINSLOT = new Mainslot({
  id: 6000114,
  name: "Lioness of Glory",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Type.Liberation], [Stat.DmgBonus, 12, Attribute.Fusion]],
});
export const LIONESS_OF_GLORY = new SummonEcho("Echo - Lioness of Glory", {
  mainslot: LIONESS_OF_GLORY_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Fusion, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [{ hitFrame: 23, commitFrame: 0, mv: 8208, energy: 114 }, { hitFrame: 110, commitFrame: 0, mv: 19152,
    energy: 266 }],
});

export const CLAWPRINT_TEAM = new Buff({ name: "Flaming Clawprint 5pc (team)", duration: 60 * 35,
  stats: [[Stat.DmgBonus, 15, Attribute.Fusion]] });
export const CLAWPRINT_LIBERATION = new Buff({ name: "Flaming Clawprint 5pc", duration: 60 * 35,
  stats: [[Stat.DmgBonus, 20, Type.Liberation]] });
export const CLAWPRINT_2PC = new Sonata2pc({ id: 18, name: "Flaming Clawprint 2pc",
  echoes: () => [LIONESS_OF_GLORY_MAINSLOT, CORROSAURUS_MAINSLOT], stats: [[Stat.DmgBonus, 10, Attribute.Fusion]] });
export const CLAWPRINT_5PC = new Sonata({
  id: 18,
  name: "Flaming Clawprint 5pc",
  sonata2pc: CLAWPRINT_2PC,
  grants: [
    { on: onCast(Cast.Liberation), buff: CLAWPRINT_TEAM, to: BuffTarget.Team },
    { on: onCast(Cast.Liberation), buff: CLAWPRINT_LIBERATION },
  ],
});

export const CORROSAURUS_MAINSLOT = new Mainslot({
  id: 6000120,
  name: "Corrosaurus",
  cost: 3,
  stats: [[Stat.DmgBonus, 12, Attribute.Fusion], [Stat.DmgBonus, 20, Type.Echo]],
});
export const CORROSAURUS = new SummonEcho("Echo - Corrosaurus", {
  mainslot: CORROSAURUS_MAINSLOT, cooldown: 60 * 20,
  element: Attribute.Fusion, scaling: Scaling.Atk, type: Type.Echo, bullets: [{ hitFrame: 22, commitFrame: 0, mv: 27360,
    energy: 380 }],
});

export const FLAMEWING_SHADOW_ECHO = new Buff({
  name: "Flamewing's Shadow 3pc (echo)",
  duration: 60 * 6,
  stats: [[Stat.CritRate, 20, Type.Heavy]],
});
export const FLAMEWING_SHADOW_HEAVY = new Buff({
  name: "Flamewing's Shadow 3pc (heavy)",
  duration: 60 * 6,
  stats: [[Stat.CritRate, 20, Type.Echo]],
});
export const FLAMEWING_SHADOW_3PC = new Sonata3pc({
  id: 22,
  name: "Flamewing's Shadow 3pc",
  echoes: () => [THRENODIAN_LEVIATHAN_MAINSLOT, CORROSAURUS_MAINSLOT], grants: [
    { on: onType(Type.Echo), buff: FLAMEWING_SHADOW_ECHO, onHit: true },
    { on: onType(Type.Heavy), buff: FLAMEWING_SHADOW_HEAVY, onHit: true },
  ],
  applyStats: () => {
    if (stacksOf(FLAMEWING_SHADOW_ECHO) && stacksOf(FLAMEWING_SHADOW_HEAVY)) addStat(Stat.DmgBonus, 16,
      Attribute.Fusion);
  },
});

export const FENRICO_MAINSLOT = new Mainslot({
  id: 6000116,
  name: "Reminiscence: Fenrico",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Aero], [Stat.DmgBonus, 12, Type.Heavy]],
});
export const FENRICO = new InstaSummonEcho("Echo - Reminiscence: Fenrico", {
  mainslot: FENRICO_MAINSLOT, castPosition: Position.Grounded, cooldown: 60 * 20,
  element: Attribute.Aero, scaling: Scaling.Atk, type: Type.Echo, bullets: [{ hitFrame: 22, commitFrame: 0, mv: 27360,
    energy: 380 }],
});

export const LAW_OF_HARMONY_SELF = new Buff({
  name: "Law of Harmony",
  duration: 60 * 4,
  stats: [[Stat.DmgBonus, 30, Type.Heavy]],
});
export const LAW_OF_HARMONY_TEAM = new Buff({
  name: "Law of Harmony (team)", maxStacks: 4, duration: 60 * 30,
  applyStats: () => { addStat(Stat.DmgBonus, 4 * stacksOfTeam(LAW_OF_HARMONY_TEAM), Type.Echo); },
});
const LAW_OF_HARMONY_ECHOES = new EchoRecord({ lostWith: LAW_OF_HARMONY_TEAM, team: true });
export const LAW_OF_HARMONY_3PC = new Sonata3pc({
  id: 21,
  name: "Law of Harmony 3pc",
  echoes: [FENRICO_MAINSLOT], grants: [{ on: onCast(Cast.Echo), buff: LAW_OF_HARMONY_SELF }],
  updateBuffs: () => {
    if (!casting(Cast.Echo)) return;
    if (stacksOfTeam(LAW_OF_HARMONY_TEAM) >= 4 || LAW_OF_HARMONY_ECHOES.claim()) applyTeam(LAW_OF_HARMONY_TEAM, 1);
  },
});

export const THRENODIAN_LEVIATHAN_MAINSLOT = new Mainslot({
  id: 6000167,
  name: "Reminiscence: Threnodian - Leviathan",
  cost: 4,
  stats: [[Stat.DmgBonus, 12, Attribute.Havoc], [Stat.DmgBonus, 12, Type.Liberation]],
});
export const THRENODIAN_LEVIATHAN = new PseudoTransformEcho("Echo - Reminiscence: Leviathan", {
  mainslot: THRENODIAN_LEVIATHAN_MAINSLOT, castPosition: Position.Grounded, cooldown: 60 * 25,
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo,
  bullets: [
    { hitFrame: 19, commitFrame: 0, mv: 13104, energy: 91, updateDebuffs: () => {
      cancelHits(CORES_OF_COLLAPSE);
      queue(CORE_OF_COLLAPSE);
    } },
    { hitFrame: 91, commitFrame: 0, mv: 13104, energy: 91 },
  ],
});
export const CORE_OF_COLLAPSE = new Action("Echo - Core of Collapse", {
  element: Attribute.Havoc, scaling: Scaling.Atk, type: Type.Echo,
  bullets: Array.from({ length: 8 }, (_, k) => ({ hitFrame: 30 * (k + 1), mv: 2457, energy: 17 })),
  applyStats: () => { if (stacksOfEnemy(HAVOC_BANE) > 0) addStat(Stat.DmgBonus, 100); },
});
const CORES_OF_COLLAPSE = new Set<Action>([CORE_OF_COLLAPSE]);

// hitGlobal, not a grant: a grant runs only on the wearer's own turn, and Chisa's Unseen Snare
// also inflicts Bane for her off field. Here appliedByMe reads the wearer, not whoever hit.
export const THREAD_OF_SEVERED_FATE_3PC = new Sonata3pc({
  id: 23,
  name: "Thread of Severed Fate 3pc",
  echoes: [THRENODIAN_LEVIATHAN_MAINSLOT], hitGlobal: () => {
    if (appliedByMe(HAVOC_BANE)) applyCurrent(THREAD_OF_SEVERED_FATE_BUFF, 1);
  },
});
export const THREAD_OF_SEVERED_FATE_BUFF = new Buff({
  name: "Thread of Severed Fate",
  duration: 60 * 5,
  stats: [[Stat.BonusAtk, 20], [Stat.DmgBonus, 30, Type.Liberation]],
});
