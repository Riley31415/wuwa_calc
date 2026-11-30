/** The three kinds of echo cast, with their kind's default frames and priority (CLAUDE.md's "echo
 *  casts"), each a resolver playing only while its mainslot is worn — a rotation writes one per mainslot. */
import { Cast, Input } from "../engine/def/stats.js";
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
    super(name, { cast: Cast.Echo, mainslot, timing: def.timing, resolve: () => (currentMember().mainslot === mainslot
      ? press : SKIP) });
    this.press = press;
    // its wearer's Echo input, for a search walking what they can press
    mainslot.actions.push(press);
  }
}

/** An echo the wearer transforms into ("Transform into ..."): 60 frames cast and held at 5 (wuwalab's
 *  `skill_priority`), its whole animation its transform frames — only a dodge cuts it. Its def lists
 *  wuwalab's commits as given: wuwalab already lands them ahead of the hit, the transform staying on
 *  field to finish its attack. */
export class TransformEcho extends EchoAction {
  constructor(name: string, def: EchoDef) {
    super(name, { input: Input.Echo, cast: Cast.Echo, animFrames: 60, castPriority: 5,
      transformFrames: def.animFrames ?? 60, ...def });
  }
}

/** A pseudo-transform (wuwalab's semi_transform: Bell-Borne Geochelone, Mech Abomination, Threnodian -
 *  Leviathan, Thousand-Puppet Pavilion): 8 frames held at 4, cast at 5. */
// basically transforms which can be cancelled by lib
export class PseudoTransformEcho extends EchoAction {
  constructor(name: string, def: EchoDef) {
    super(name, { input: Input.Echo, cast: Cast.Echo, animFrames: 30, animPriority: { 0: 5 }, castPriority: 5,
      ...def });
  }
}

/** An echo that summons its own attack: cast where the press before it is cut into the next, its 8 frames played out,
 *  the next press as they end (`Timing.Summon`), and no break in its wearer's chain. */
export class SummonEcho extends EchoAction {
  constructor(name: string, def: EchoDef) {
    super(name, { input: Input.Echo, cast: Cast.Echo, animFrames: 8, animPriority: { 0: 8 }, castPriority: 1,
      keepsChain: true, timing: Timing.Summon, ...def });
  } // timestop moves can "cancel" it aka remov ethe time dilation
}
