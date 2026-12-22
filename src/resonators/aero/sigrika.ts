import { Stat, Attribute, WeaponType, Type, Cast, Node, Scaling, Position, Input, Body } from "../../engine/def/stats.js";
import { Buff, Talent, Inherent, Sequence } from "../../engine/def/gear.js";
import { Resonator } from "../../engine/def/resonator.js";
import { Loadout, EchoLoadout } from "../../engine/def/loadout.js";
import { casting, onAction, runningAction, isActive, queue, applyCurrent, applyTeam, isHeld, stacksOfTeam, removeStack, revokeCurrent, setStacksSelf, stacksOf, lostOnSwap, addGain, forte2, addStatAs, addStat, frozenStacks, getStat } from "../../engine/hooks/context.js";
import { Rotation } from "../../engine/def/rotation.js";
import { SWAP, ActionGroup, Action, SUCCESSFUL_DODGE } from "../../engine/def/action.js";
import { START_LAST } from "../../engine/def/markers.js";
import type { ActionDef } from "../../engine/def/actiondef.js";
import { SOLSWORN_CIPHERS } from "../../weapons/gauntlet.js";
import { NEW_STD_GAUNTLET, ABYSS_SURGES } from "../../weapons/standard.js";
import { NAMELESS_EXPLORER_MAINSLOT, SOUND_OF_TRUE_NAME_5PC, NAMELESS_EXPLORER } from "../../echoes/lahairoi.js";
import { mainstatOptions, Mainstat } from "../../echoes/mainstats.js";
import { Echoes } from "../../echoes/echoes.js";
import { substats, highSubs, Substat } from "../../echoes/substats.js";
import { EchoRecord } from "../../echoes/record.js";

function sigrikaAction(id: string, def: object): Action {
  return new Action(id, { element: Attribute.Aero, scaling: Scaling.Atk, ...def });
}

const DECIPHER = new Buff({
  name: "Sigrika: Decipher",
  duration: 60 * 5,
  lostOnSwap: true,
  updateBuffs: () => { if (gainsRune()) revokeCurrent(DECIPHER); },
});

const RUNE_TRUST = { forte1: 1, updateDebuffs: () => gainRune(1, null) };
const RUNE_ANSWER = { forte1: 1, updateDebuffs: () => gainRune(2, null) };

const BA1 = sigrikaAction("Basic - One, Two, Three 1", { input: Input.Basic, castPosition: Position.Grounded,
  lacks: DECIPHER, animFrames: 22, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic,
  bullets: [{ hitFrame: 14, mv: 5297, energy: 84, concerto: 167, offtune: 2664 }]});
const MA = sigrikaAction("Mid-air - One, Two, Three Plunge", { castStamina: -3000, input: Input.Basic,
  castPosition: Position.Midair,
  endPosition: Position.Grounded, animFrames: 44, animPriority: { 36: 2 }, castPriority: 6, node: Node.Normal,
  cast: Cast.Basic, type: Type.Basic, bullets: [{ hitFrame: 38, mv: 10478, energy: 155, concerto: 310,
  offtune: 4960 }]});
const MDC = sigrikaAction("Dodge Counter - One, Two, Three (Mid-Air)", { castStamina: -3000, inputPriority: 10,
  input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  castPosition: Position.Midair, endPosition: Position.Grounded, animFrames: 44, animPriority: { 0: 6, 36: 2 },
  castPriority: 8, bullets: [{ hitFrame: 38, mv: 20617, energy: 305, concerto: 610, offtune: 9920 }], node: Node.Normal,
  cast: Cast.DodgeCounter, type: Type.Basic});
const DC = sigrikaAction("Dodge Counter - One, Two, Three", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  castPosition: Position.Grounded, animFrames: 42, animPriority: { 0: 2 }, castPriority: 8, node: Node.Normal,
  cast: Cast.DodgeCounter, type: Type.Basic, bullets: [
    { hitFrame: 8, mv: 6591, energy: 98, concerto: 195, offtune: 3008 },
    { hitFrame: 16, mv: 6591, energy: 98, concerto: 195, offtune: 3008 },
    { hitFrame: 34, mv: 8788, energy: 130, concerto: 260, offtune: 4010 },
  ]});
const HA = sigrikaAction("Heavy - One, Two, Three", { castStamina: -2000, input: Input.BasicHold, animFrames: 42,
  castPriority: 2,
  node: Node.Normal, cast: Cast.Heavy, type: Type.Heavy, bullets: [
    { hitFrame: 32, mv: 5814, energy: 92, concerto: 183, offtune: 2924 },
    { hitFrame: 32, mv: 5814, energy: 92, concerto: 183, offtune: 2924 },
  ]});

const EBA = sigrikaAction("Basic - Elucidated", { input: Input.Basic, inputPriority: 3, castPosition: Position.Grounded,
  holds: DECIPHER, animFrames: 66, animPriority: { 66: 2 }, castPriority: 1, node: Node.Normal, cast: Cast.Basic,
  type: Type.Echo, bullets: [
    { hitFrame: 8, mv: 6156, energy: 52, concerto: 104, offtune: 1652, ...RUNE_TRUST ,
       },
    { hitFrame: 16, mv: 6156, energy: 52, concerto: 104, offtune: 1652 },
    { hitFrame: 24, mv: 6156, energy: 52, concerto: 104, offtune: 1652 },
    { hitFrame: 66, commitFrame: 26, mv: 12311, energy: 104, concerto: 207, offtune: 3303 },
  ]});
const EDC = sigrikaAction("Dodge Counter - Decipher", { inputPriority: 10, input: Input.Basic,
  after: [SUCCESSFUL_DODGE],
  castPosition: Position.Grounded, holds: DECIPHER, animFrames: 66, animPriority: { 66: 2 }, castPriority: 8,
  node: Node.Normal, cast: Cast.DodgeCounter, type: Type.Echo, bullets: [
    { hitFrame: 8, mv: 6156, energy: 52, concerto: 104, offtune: 1652, ...RUNE_TRUST ,
       },
    { hitFrame: 16, mv: 6156, energy: 52, concerto: 104, offtune: 1652 },
    { hitFrame: 24, mv: 6156, energy: 52, concerto: 104, offtune: 1652 },
    { hitFrame: 66, commitFrame: 26, mv: 12311, energy: 104, concerto: 207, offtune: 3303 },
  ]});

const Skill = sigrikaAction("Skill - BOOMY BOOM!", { input: Input.Skill, animFrames: 56, animPriority: { 56: 2 },
  castPriority: 3, cooldown: 60 * 10, node: Node.Skill, cast: Cast.Skill, type: Type.Skill, bullets: [
    { hitFrame: 10, mv: 2863, energy: 45, concerto: 90, offtune: 1440 },
    { hitFrame: 16, mv: 2863, energy: 45, concerto: 90, offtune: 1440 },
    { hitFrame: 36, mv: 2863, energy: 45, concerto: 90, offtune: 1440 },
    { hitFrame: 48, mv: 5726, energy: 90, concerto: 180, offtune: 2880 },
  ]});
const ESkill = sigrikaAction("Skill - BIG BOOMY BOOM!", { input: Input.Skill, inputPriority: 1,
  castPosition: Position.Grounded, holds: DECIPHER, animFrames: 56, animPriority: { 56: 2 }, castPriority: 2,
  node: Node.Skill, cast: Cast.Skill, type: Type.Echo, bullets: [
    { hitFrame: 6, mv: 2881, energy: 25, concerto: 49, offtune: 773, ...RUNE_ANSWER,},
    { hitFrame: 18, mv: 2881, energy: 25, concerto: 49, offtune: 773 },
    { hitFrame: 30, mv: 2881, energy: 25, concerto: 49, offtune: 773 },
    { hitFrame: 42, mv: 2881, energy: 25, concerto: 49, offtune: 773 },
    { hitFrame: 54, mv: 17285, energy: 145, concerto: 290, offtune: 4637, ...RUNE_ANSWER },
  ]});
const ESkill50 = sigrikaAction("Skill - Soliskin to the Aid", { input: Input.Skill, inputPriority: 2,
  castPosition: Position.Grounded, minForte2: 50, holds: DECIPHER, animFrames: 54, animPriority: { 54: 2 },
  castPriority: 2, node: Node.Skill, cast: Cast.Skill, type: Type.Echo, bullets: [
    { hitFrame: 6, mv: 2783, energy: 24, concerto: 47, offtune: 747, ...RUNE_ANSWER,},
    { hitFrame: 16, mv: 2783, energy: 24, concerto: 47, offtune: 747 },
    { hitFrame: 24, mv: 2783, energy: 24, concerto: 47, offtune: 747 },
    { hitFrame: 50, mv: 19477, energy: 164, concerto: 327, offtune: 5225 },
  ]});

function narrowed(press: Action, extra: ActionDef): ActionDef {
  const d = press.def, own = Object.fromEntries(Object.entries(d)
    .filter(([k]) => /^(after|notAfter|position|lacks|m(in|ax)(Concerto|Forte\d)|minOfftune)$/.test(k)));
  const holds = (g: ActionDef["holds"]) => (g === undefined ? [] : Array.isArray(g) ? g : [g]);
  return { ...own, ...extra, holds: [...holds(d.holds), ...holds(extra.holds)] };
}

function doubled(press: Action, kind: number, by: "Convergent" | "Divergent"): Action {
  const k = press.bullets.findIndex((b) => b.forte1);
  const rune = { forte1: 2, updateDebuffs: () => gainRune(kind, by) };
  return press.variant(`${press.name} (${by})`, {
    ...narrowed(press, { holds: by === "Convergent" ? CONVERGENT : DIVERGENT, maxForte2: Math.min(press.def.maxForte2 ??
      99, 99) }),
    inputPriority: press.inputPriority + (by === "Convergent" ? 0.2 : 0.1),
    bullets: press.bullets.map((b, i) => (i === k ? { ...b, ...rune } : b)),
  });
}
const rune = (): number => (forte2() >= 100 ? 0 : isHeld(CONVERGENT) ? 1 : isHeld(DIVERGENT) ? 2 : 0);

function runeForm(plain: Action, convergent: Action, divergent: Action): Action {
  if (forte2() >= 100) return plain;
  return isHeld(CONVERGENT) ? convergent : isHeld(DIVERGENT) ? divergent : plain;
}
const EBASIC = new Action("Elucidated Resolver", { cast: Cast.Basic, resolve: () => runeForm(EBA, EBA_C, EBA_D) });
const DecipherCounter = new Action("Decipher Dodge Counter Resolver", { cast: Cast.DodgeCounter,
  resolve: () => runeForm(EDC, EDC_C, EDC_D) });
const ESKILL = new Action("Decipher Skill Resolver", { cast: Cast.Skill,
  resolve: () => (forte2() >= 50 ? runeForm(ESkill50, ESkill50_C, ESkill50_D) : runeForm(ESkill, ESkill_C,
    ESkill_D)) });

const RunicOutburst = sigrikaAction("Forte - Runic Outburst", { animFrames: 68,
   node: Node.Forte, type: Type.Echo, bullets: [
     { hitFrame: 20, commitFrame: 0, mv: 11767, energy: 200, concerto: 140, offtune: 4960 },
     { hitFrame: 36, commitFrame: 0, mv: 20592, energy: 350, concerto: 245, offtune: 8680 },
     { hitFrame: 68, commitFrame: 0, mv: 26475, energy: 450, concerto: 315, offtune: 11160 },
   ]});
const RunicChainWhip = sigrikaAction("Forte - Runic Chain Whip", { animFrames: 66,
  node: Node.Forte, type: Type.Echo, bullets: [
    { hitFrame: 6, commitFrame: 0, mv: 4970, energy: 125, concerto: 88, offtune: 3100 },
    { hitFrame: 12, commitFrame: 0, mv: 4970, energy: 125, concerto: 88, offtune: 3100 },
    { hitFrame: 18, commitFrame: 0, mv: 4970, energy: 125, concerto: 88, offtune: 3100 },
    { hitFrame: 24, commitFrame: 0, mv: 4970, energy: 125, concerto: 88, offtune: 3100 },
    { hitFrame: 54, commitFrame: 0, mv: 6626, energy: 167, concerto: 117, offtune: 4134 },
    { hitFrame: 60, commitFrame: 0, mv: 6626, energy: 167, concerto: 117, offtune: 4134 },
    { hitFrame: 66, commitFrame: 0, mv: 6626, energy: 167, concerto: 117, offtune: 4134 },
  ]});
const RunicSoliskin = sigrikaAction("Forte - Runic Soliskin", { animFrames: 78,
   node: Node.Forte, type: Type.Echo, bullets: [
     { hitFrame: 18, commitFrame: 0, mv: 3976, energy: 100, concerto: 70, offtune: 2480 },
     { hitFrame: 36, commitFrame: 0, mv: 5963, energy: 150, concerto: 105, offtune: 3720 },
     { hitFrame: 45, commitFrame: 0, mv: 5963, energy: 150, concerto: 105, offtune: 3720 },
     { hitFrame: 54, commitFrame: 0, mv: 5963, energy: 150, concerto: 105, offtune: 3720 },
     { hitFrame: 63, commitFrame: 0, mv: 5963, energy: 150, concerto: 105, offtune: 3720 },
     { hitFrame: 78, commitFrame: 0, mv: 11926, energy: 300, concerto: 210, offtune: 7440 },
   ]});

const FHA_BARE = sigrikaAction("Forte Heavy - Schemata of Runes", { input: Input.BasicHold, inputPriority: 1,
  minForte1: 2,
  animFrames: 76, animPriority: { 0: 5, 40: 4, 58: 2 }, castPriority: 9,
  node: Node.Forte, cast: Cast.Heavy, type: Type.Echo, bullets: [
    { hitFrame: 12, mv: 13251, energy: 334, concerto: 50, offtune: 2664, forte2: 50 },
  ],
});
const OUTBURST_READY = new Buff({ /* name: "Sigrika: Runic Outburst Ready" */ });
const SOLISKIN_READY = new Buff({ /* name: "Sigrika: Runic Soliskin Ready" */ });
const CHAIN_WHIP_READY = new Buff({ /* name: "Sigrika: Runic Chain Whip Ready" */ });
const schemata = (label: string, frame: number, follow: () => Action, ready: Buff): Action =>
  FHA_BARE.variant(`Forte Heavy - Schemata of Runes (${label})`, { ...narrowed(FHA_BARE, { holds: ready }),
    inputPriority: FHA_BARE.inputPriority + 0.1, bullets: [
    ...FHA_BARE.bullets,
    { hitFrame: frame, element: null, type: null, subtype: null, updateDebuffs: () => spendRunes(follow()) },
  ]});
const FHA_OUTBURST = schemata("Outburst", 25, () => RunicOutburst, OUTBURST_READY);
const FHA_SOLISKIN = schemata("Soliskin", 31, () => RunicSoliskin, SOLISKIN_READY);
const FHA_CHAIN_WHIP = schemata("Chain Whip", 35, () => RunicChainWhip, CHAIN_WHIP_READY);
const FHA = new Action("Schemata of Runes Resolver", { cast: Cast.Heavy, resolve: () => {
  const follow = followUp();
  return follow === RunicOutburst ? FHA_OUTBURST : follow === RunicSoliskin ? FHA_SOLISKIN : follow === RunicChainWhip
    ? FHA_CHAIN_WHIP : null;
} });

function followUp(): Action | null {
  return followOf(stacksOf(RUNES));
}
function followOf(word: number): Action | null {
  const at = 2 * fullStops(word), a = (word >> at) & 3, b = (word >> (at + 2)) & 3;
  if (at >= 8 || !a || !b) return null;
  return a !== b ? RunicOutburst : a === 1 ? RunicChainWhip : RunicSoliskin;
}
function setRunes(word: number): void {
  setStacksSelf(RUNES, word);
  const follow = followOf(word);
  for (const [f, marker] of [[RunicOutburst, OUTBURST_READY], [RunicSoliskin, SOLISKIN_READY],
      [RunicChainWhip, CHAIN_WHIP_READY]] as const) {
    if (f === follow && !isHeld(marker)) applyCurrent(marker, 1);
    if (f !== follow && isHeld(marker)) revokeCurrent(marker);
  }
}
function spendRunes(follow: Action): void {
  if (followUp() !== follow) return;
  const word = stacksOf(RUNES), at = 2 * fullStops(word);
  setRunes((word & ~(0xf << at)) | (0xf << at));
  addGain({ forte1: -2 });
  queue(follow);
}

// animFrames and the swap block are set by hand to the last hit's 140: it lands after the
// animation ends, and a cut must not lose it
const FSkill = sigrikaAction("Forte Skill - Learn My True Name", { input: Input.SkillHold, minForte2: 100,
   animFrames: 140, blocks: { swap: 140 },
   animPriority: { 0: 10, 132: 9, 138: 2 }, castPriority: 5, cooldown: 60 * 25,
   node: Node.Forte, cast: Cast.Skill, type: Type.Echo, bullets: [
     { hitFrame: 86, mv: 30287, energy: 136, concerto: 500, offtune: 25334 },
     { hitFrame: 140, commitFrame: 86, mv: 90861, energy: 407, concerto: 1500, offtune: 76002 },
   ], castConcerto: 1000, castForte2: -100,
  updateBuffs: () => {
    const word = stacksOf(RUNES);
    setRunes((word & ~0xff) | ((word & 0xff) >> (2 * fullStops(word))));
  },
});

const Liberation = sigrikaAction("Liberation - Where Trust Leads Me!", {
  // animPriority { 206: 2 } is left out, needs testing: it let a dash cut this inside its time stop
  input: Input.Liberation, animFrames: 228, /* animPriority: { 206: 2 }, */ castPriority: 10, timestop: [0, 228],
    motionStop: [0, 228], cooldown: 60 * 25,
  node: Node.Liberation, cast: Cast.Liberation, type: Type.Echo,
    bullets: [{ hitFrame: 176, mv: 86143, offtune: 50400 }], castEnergy: -12500,
  updateBuffs: () => applyCurrent(DIVERGENT),
});

const Intro = sigrikaAction("Intro - Solsworn Etymology", { input: Input.Intro, endPosition: Position.Grounded,
  qteFrames: 42, animFrames: 58, blocks: { swap: 48 }, animPriority: { 58: 2 }, castPriority: 11, motionStop: [5, 42],
  node: Node.Intro, cast: Cast.Intro, type: Type.Intro, bullets: [{ hitFrame: 46, mv: 16342, energy: 1000,
  offtune: 7736 }]});
const BA2 = sigrikaAction("Basic - One, Two, Three 2", { input: Input.Basic, inputPriority: 2,
  castPosition: Position.Grounded, after: [BA1, HA, MA, MDC, Intro], animFrames: 41, castPriority: 2, node: Node.Normal,
    cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 18, mv: 5034, energy: 80, concerto: 159, offtune: 2532 },
    { hitFrame: 30, mv: 5034, energy: 80, concerto: 159, offtune: 2532 },
  ]});
const BA2Start = BA2.variant(BA2.name, { input: Input.Basic, inputPriority: 1, castPosition: Position.Grounded,
  lacks: DECIPHER, minForte2: 50 });
BA2Start.formOf = BA2;
const BA3 = sigrikaAction("Basic - One, Two, Three 3", { input: Input.Basic, inputPriority: 2, after: [BA2, Skill],
  animFrames: 44, castPriority: 2, node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 8, mv: 3341, energy: 53, concerto: 105, offtune: 1680 },
    { hitFrame: 16, mv: 3341, energy: 53, concerto: 105, offtune: 1680 },
    { hitFrame: 34, mv: 4454, energy: 70, concerto: 140, offtune: 2240 },
  ]});
const BA4 = sigrikaAction("Basic - One, Two, Three 4", {
  input: Input.Basic, inputPriority: 2, after: [BA3, DC], animFrames: 78, animPriority: { 72: 1 }, castPriority: 2,
  node: Node.Normal, cast: Cast.Basic, type: Type.Basic, bullets: [
    { hitFrame: 22, mv: 4136, energy: 65, concerto: 130, offtune: 2080 },
    { hitFrame: 28, mv: 5170, energy: 82, concerto: 163, offtune: 2600 },
    { hitFrame: 46, mv: 5170, energy: 82, concerto: 163, offtune: 2600 },
    { hitFrame: 60, element: null, type: null, subtype: null, updateDebuffs: () => applyCurrent(DECIPHER, 1) },
    { hitFrame: 72, commitFrame: 60, mv: 6203, energy: 98, concerto: 195, offtune: 3120 },
  ],
});

const Outro = sigrikaAction("Outro - In This Very Moment", { animFrames: 48, castPriority: 10, cast: Cast.Outro,
  type: Type.Outro, bullets: [{ hitFrame: 18, mv: 79500 }], input: Input.SwapOut, minConcerto: 10000,
  castConcerto: -10000, updateBuffs: () => SOLISKIN_ECHOES.clear() });

const BLESSING_OF_RUNES = new Buff({
  name: "Sigrika: Blessing of Runes", maxStacks: 6,
  applyStats: () => {
    const held = stacksOfTeam(BLESSING_OF_RUNES);
    if (held >= 6 && isHeld(SIGRIKA_RESONATOR)) {
      addStat(Stat.DmgBonus, 30, Attribute.Aero);
      addStat(Stat.DmgBonus, 30, Type.Echo);
    }

    if (isActive()) {
        addStat(Stat.DmgBonus, 3 * held, Attribute.Aero);
        addStat(Stat.DmgBonus, 3 * held, Type.Echo);
    }
  },
});

const BLESSING_ECHOES = new EchoRecord();
const SR_INHERENT_2 = new Inherent({
  name: "Inherent: True Names Aligned",
  updateGlobal: () => { if (casting(Cast.Echo) && BLESSING_ECHOES.claim()) applyTeam(BLESSING_OF_RUNES, 1); },
  convertStats: () => addStat(Stat.DmgBonus, Math.min(50, 2 * Math.max(0, Math.floor(getStat(Stat.ER)) - 125)),
    Type.Echo),
});
const SR_INHERENT_1 = new Inherent({
  name: "Inherent: True Names Invoked",
  grants: [{ on: onAction(Intro), buff: () => CONVERGENT }],
});

function gainsRune(): boolean {
  return RUNE_PRESSES.some((a) => runningAction(a));
}

const CONVERGENT = new Buff({ name: "Sigrika: Convergent", duration: 60 * 20 });
const DIVERGENT = new Buff({ name: "Sigrika: Divergent", duration: 60 * 20 });
const EBA_C = doubled(EBA, 1, "Convergent"), EBA_D = doubled(EBA, 1, "Divergent");
const EDC_C = doubled(EDC, 1, "Convergent"), EDC_D = doubled(EDC, 1, "Divergent");
const ESkill_C = doubled(ESkill, 2, "Convergent"), ESkill_D = doubled(ESkill, 2, "Divergent");
const ESkill50_C = doubled(ESkill50, 2, "Convergent"), ESkill50_D = doubled(ESkill50, 2, "Divergent");
const RUNE_PRESSES = [EBA, EDC, ESkill, ESkill50, EBA_C, EDC_C, ESkill_C, ESkill50_C, EBA_D, EDC_D, ESkill_D,
  ESkill50_D];

// A packed word: bits 0-7 are four 2-bit slots, left to right (1 Trust, 2 Answer, 3 Full Stop);
// bit 8 is always set, so an empty store is still a held buff
const RUNES = new Buff({
  name: "Sigrika: Runes", maxStacks: 0x1ff,
  display: (): string => {
    const word = frozenStacks();
    let slots = "";
    for (let k = 0; k < 4; k++) slots += "-TAF"[(word >> (2 * k)) & 3]!;
    return `Sigrika: Runes [${slots}]`;
  },
});
function fullStops(word: number): number {
  let n = 0;
  while (n < 4 && ((word >> (2 * n)) & 3) === 3) n++;
  return n;
}

function gainRune(kind: number, by: "Convergent" | "Divergent" | null): void {
  const doubler = by === "Convergent" ? CONVERGENT : by === "Divergent" ? DIVERGENT : null;
  let extra = 0;
  if (doubler && isHeld(doubler)) {
    extra = doubler === CONVERGENT ? kind : 3 - kind;
    revokeCurrent(doubler);
  } else if (doubler) addGain({ forte1: -1 });
  // The hit's forte1 already counts every Rune it may bank: one that finds no room takes its 1 back
  if (!pushRune(kind)) addGain({ forte1: -1 });
  if (extra && !pushRune(extra)) addGain({ forte1: -1 });
}
function pushRune(kind: number): boolean {
  const word = stacksOf(RUNES), at = 2 * fullStops(word);
  if (at >= 8) return false;
  const a = (word >> at) & 3, b = (word >> (at + 2)) & 3;
  const pair = !a ? kind : !b ? a | (kind << 2) : b | (kind << 2);
  setRunes((word & ~(0xf << at)) | (pair << at));
  return !a || !b;
}

const INNATE_GIFT = new Buff({
  name: "Sigrika: Innate Gift?", maxStacks: 4,
  applyStats: () => {
    if (runningAction(RunicChainWhip) || runningAction(RunicOutburst) || runningAction(RunicSoliskin) ||
        runningAction(FSkill)) {
        const n = frozenStacks();
        addStat(Stat.Amp, 30 * n, Type.Echo);
        if (isHeld(SR_S6)) {
          addStatAs(SR_S6, Stat.Amp, Math.min(60, 15 * n));
          addStatAs(SR_S6, Stat.DefIgnore, Math.min(30, 7.5 * n));
        }
    }
  },
  updateBuffs: () => { if (!isHeld(SR_S3)) lostOnSwap(); },
  afterAction: () => { if (runningAction(FSkill) && !isHeld(SR_S3)) revokeCurrent(INNATE_GIFT); },
});

const SOLISKIN_VITALITY = new Buff({
  name: "Sigrika: Soliskin Vitality", maxStacks: 60,
  updateBuffs: () => {
    if (!runningAction(RunicOutburst) && !runningAction(RunicChainWhip) && !runningAction(RunicSoliskin)) return;
    const held = frozenStacks();
    if (held >= 30 && (isHeld(SR_S3) || stacksOf(INNATE_GIFT) < 2)) applyCurrent(INNATE_GIFT, 1);
  },
  applyStats: () => {
    if (!runningAction(RunicOutburst) && !runningAction(RunicChainWhip) && !runningAction(RunicSoliskin)) return;
    const held = frozenStacks();
    if (held >= 30) { addStat(Stat.MulMv, 50); }
    else if (held > 0) addStat(Stat.Amp, 15 * Math.floor(held / 10));
  },
  afterAction: () => {
    if (runningAction(RunicOutburst) || runningAction(RunicChainWhip) || runningAction(RunicSoliskin)) {
      removeStack(SOLISKIN_VITALITY, Math.min(frozenStacks(), 30));
    }
  },
});

const SOLISKIN_ECHOES = new EchoRecord();

const SIGRIKA_TALENTS = new Talent({
  name: "Sigrika: Talents",
  stats: [[Stat.CritRate, 8], [Stat.BonusAtk, 11.9999997]],
});

const SIGRIKA_RESONATOR = new Resonator({
  id: 1412,
  body: Body.FemaleMS,
  release: 3.2,
  name: "Sigrika",
  stats: [[Stat.BaseHp, 10775], [Stat.BaseAtk, 437.5], [Stat.BaseDef, 1136.6646]],
  talent: SIGRIKA_TALENTS,
  inherent1: SR_INHERENT_1,
  inherent2: SR_INHERENT_2,
  element: Attribute.Aero,
  weapon: WeaponType.Gauntlets,
  color: "#e0aa7e",
  actions: [BA1, BA1.swapIn(), BA2, BA2Start, BA2Start.swapIn(), BA3, BA4, MA, MA.swapIn(), MDC, DC, HA, EBA, EDC,
    EBA_C, EBA_D, EDC_C, EDC_D, Skill, ESkill, ESkill50, ESkill_C, ESkill_D, ESkill50_C, ESkill50_D, FHA_BARE,
    FHA_OUTBURST, FHA_SOLISKIN, FHA_CHAIN_WHIP, FSkill, Liberation, Intro, Outro],
  maxEnergy: 12500,
  maxForte1: 2,
  maxForte2: 100,

  combatStart: () => applyCurrent(RUNES, 1 << 8),
  updateGlobal: () => { if (casting(Cast.Echo) && SOLISKIN_ECHOES.claim()) applyCurrent(SOLISKIN_VITALITY, 10); },

});

const SR_S1 = new Sequence({
  name: "Sigrika S1: The Gleam Meant for Radiance",
  applyStats: () => {
    if (RUNE_PRESSES.some((a) => runningAction(a))) addStat(Stat.MulMv, 70);
  },
});

const SR_S2 = new Sequence({
  name: "Sigrika S2: The Bitterness Steeped in Hope",
  combatStart: () => applyCurrent(DIVERGENT, 1),
  applyStats: () => { if (runningAction(FSkill)) addStat(Stat.MulMv, 120); },
});

const SR_S3 = new Sequence({ name: "Sigrika S3: I Flee, Yet I Seek" });

const I_LOSE_YET_I_GAIN = new Buff({ name: "Sigrika S4: I Lose, Yet I Gain", duration: 60 * 20,
  stats: [[Stat.BonusAtk, 20]] });
const SR_S4 = new Sequence({
  name: "Sigrika S4: I Lose, Yet I Gain",
  updateGlobal: () => { if (casting(Cast.Echo)) applyTeam(I_LOSE_YET_I_GAIN, 1); },
});

const SR_S5 = new Sequence({
  name: "Sigrika S5: Until Submerged by the Dark",
  applyStats: () => { if (runningAction(Liberation)) addStat(Stat.MulMv, 30); },
});

const SR_S6 = new Sequence({ name: "Sigrika S6: True Names Resurfaced, Rising in Light",
  stats: [[Stat.DamageReduce, -30]] });

const SR_SEQUENCES = [SR_S1, SR_S2, SR_S3, SR_S4, SR_S5, SR_S6];

const BA234 = new ActionGroup("Basic - One, Two, Three 234", [BA2, BA3, BA4]);
const BA234_START = new ActionGroup("Basic - One, Two, Three 234", [BA2Start, BA3, BA4]);

const BA34 = new ActionGroup("Basic - One, Two, Three 34", [BA3, BA4]);

const SR_ROTATION = new Rotation([
  Intro, NAMELESS_EXPLORER,
  BA234, EBASIC, FHA, Liberation,
  BA234_START, EBASIC, FHA, FSkill,
  Skill, BA34, EBASIC,
  Outro,
]);

const SR_ROTATION_DOUBLE = new Rotation([
  START_LAST, BA1.insta(), Liberation,
  Skill, BA34, EBASIC.insta(), SWAP,

  Intro.inLastSlot(), NAMELESS_EXPLORER, FHA.dash(),
  BA234, ESKILL, BA234, EBASIC,
  FHA, FSkill, Liberation,
  Skill, BA34, EBASIC,
  Outro,
]);


const SR_ROTATION_FAST = new Rotation([
  Intro, NAMELESS_EXPLORER,
  BA234, EBASIC, FHA, Liberation,
  BA234_START, EBASIC, FHA, FSkill,
  Outro,
]);

export const SIGRIKA_EBA = new Loadout({
  id: 14121,
  resonator: SIGRIKA_RESONATOR,
  weapons: [SOLSWORN_CIPHERS, NEW_STD_GAUNTLET, ABYSS_SURGES],
  echoes: new Echoes({
    sets: [new EchoLoadout(NAMELESS_EXPLORER_MAINSLOT, SOUND_OF_TRUE_NAME_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ER3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.AtkPct, Substat.FlatAtk, Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic, Substat.Skill),
  }),
  rotation: SR_ROTATION,
  sequences: SR_SEQUENCES,
});
export const SIGRIKA_DOUBLE = new Loadout({
  id: 14122,
  resonator: SIGRIKA_RESONATOR,
  weapons: [SOLSWORN_CIPHERS, NEW_STD_GAUNTLET, ABYSS_SURGES],
  echoes: new Echoes({
    sets: [new EchoLoadout(NAMELESS_EXPLORER_MAINSLOT, SOUND_OF_TRUE_NAME_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ER3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.AtkPct, Substat.FlatAtk, Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic, Substat.Skill),
  }),
  rotation: SR_ROTATION_DOUBLE,
  sequences: SR_SEQUENCES,
});
export const SIGRIKA_FAST = new Loadout({
  id: 14123,
  resonator: SIGRIKA_RESONATOR,
  weapons: [SOLSWORN_CIPHERS, NEW_STD_GAUNTLET, ABYSS_SURGES],
  echoes: new Echoes({
    sets: [new EchoLoadout(NAMELESS_EXPLORER_MAINSLOT, SOUND_OF_TRUE_NAME_5PC)],
    mainstats: mainstatOptions(Mainstat.CR4, Mainstat.CD4, Mainstat.ATK3, Mainstat.Aero3, Mainstat.ER3, Mainstat.ATK1),
    substats: substats(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.AtkPct, Substat.FlatAtk, Substat.Basic),
    highSubstats: highSubs(Substat.CritRate, Substat.CritDmg, Substat.Er, Substat.AtkPct, Substat.FlatAtk,
      Substat.Basic, Substat.Skill),
  }),
  rotation: SR_ROTATION_FAST,
  sequences: SR_SEQUENCES,
});
