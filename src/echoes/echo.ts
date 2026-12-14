/** The three kinds of echo cast, with their kind's default frames and priority (CLAUDE.md's "echo
 *  casts"), each a resolver playing only while its mainslot is worn — a rotation writes one per mainslot. */
import { Genre, Input } from "../engine/def/stats.js";
import { Timing } from "../engine/def/actiondef.js";
import { Action, SKIP } from "../engine/def/action.js";
import type { ActionDef } from "../engine/def/actiondef.js";
import type { Mainslot } from "../engine/def/resonator.js";
import { currentMember } from "../engine/hooks/context.js";

type EchoDef = ActionDef & { mainslot: Mainslot };

/** A mainslot echo's cast as a rotation writes it: `press` while `mainslot` is worn, else SKIP. */
export class EchoAction extends Action {
  /** The press itself, as its wearer makes it — what hooks and queues name. */
  readonly press: Action;
  constructor(name: string, def: EchoDef) {
    const press = new Action(name, def);
    const { mainslot } = def;
    // a summon's resolver carries its timing, so one written on it is refused as on the summon
    super(name, { genre: Genre.Echo, mainslot, timing: def.timing, resolve: () => (currentMember().mainslot === mainslot
      ? press : SKIP) });
    this.press = press;
    // its wearer's Echo input, for a search walking what they can press
    mainslot.actions.push(press);
  }
}

/** A transform echo: held at 5 (IL 5) to `animFrames`, the morph's end plus a grounded StandUp's 10; through its
 *  `blocks.morph` (the morph; unmeasured, the whole animation) only a swap, a dodge, an echo or no input comes
 *  out. A stage with a next one drops to 4 from that one's window (CooldownConfig `StartTime`) to its morph's end:
 *  the next stage, at 5, cuts it there. */
export class TransformEcho extends EchoAction {
  constructor(name: string, def: EchoDef) {
    super(name, { input: Input.Echo, genre: Genre.Echo, animFrames: 60, castPriority: 5, ...def,
      blocks: { morph: def.animFrames ?? 60, ...def.blocks } });
  }
}

/** A pseudo-transform (Bell-Borne Geochelone, Mech Abomination, Threnodian - Leviathan, Thousand-Puppet Pavilion):
 *  cast and held at 5 (skill 2300xx) to its montage's EndSkill at 0.55s, on every body. */
// basically transforms which can be cancelled by lib
export class PseudoTransformEcho extends EchoAction {
  constructor(name: string, def: EchoDef) {
    super(name, { input: Input.Echo, genre: Genre.Echo, animFrames: 33, animPriority: { 0: 5 }, castPriority: 5,
      ...def });
  }
}

/** An echo that summons its own attack: cast where the press before it is cut into the next, its 12 frames (the
 *  gourd's caster slow, bullet 300000004: 12.3) played out, the next press as they end, and no break in its wearer's
 *  chain. */
export class SummonEcho extends EchoAction {
  constructor(name: string, def: EchoDef) {
    super(name, { input: Input.Echo, genre: Genre.Echo, animFrames: 12, animPriority: { 0: 8 }, castPriority: 1,
      keepsChain: true, timing: Timing.Summon, ...def });
  } // timestop moves can "cancel" it aka remov ethe time dilation
}

/** A summon on its own ability (Hecate, Fenrico, Trickster, Adam Smasher, Formrender: skills 2300xx, group 11):
 *  it throws no gourd, so its caster is never slowed and it takes 0 frames. */
export class InstaSummonEcho extends SummonEcho {
  constructor(name: string, def: EchoDef) {
    super(name, { animFrames: 0, ...def });
  }
}
