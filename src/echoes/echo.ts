import { Cast, Input } from "../engine/def/stats.js";
import { Timing } from "../engine/def/actiondef.js";
import { Action, SKIP } from "../engine/def/action.js";
import type { ActionDef } from "../engine/def/actiondef.js";
import type { Mainslot } from "../engine/def/resonator.js";
import { currentMember } from "../engine/hooks/context.js";

type EchoDef = ActionDef & { mainslot: Mainslot };

export class EchoAction extends Action {
  readonly press: Action;
  constructor(name: string, def: EchoDef) {
    const press = new Action(name, def);
    const { mainslot } = def;
    super(name, { cast: Cast.Echo, mainslot, timing: def.timing, resolve: () => (currentMember().mainslot === mainslot
      ? press : SKIP) });
    this.press = press;
    mainslot.actions.push(press);
  }
}

export class TransformEcho extends EchoAction {
  constructor(name: string, def: EchoDef) {
    super(name, { input: Input.Echo, cast: Cast.Echo, animFrames: 60, castPriority: 5, ...def,
      blocks: { morph: def.animFrames ?? 60, ...def.blocks } });
  }
}

export class PseudoTransformEcho extends EchoAction {
  constructor(name: string, def: EchoDef) {
    super(name, { input: Input.Echo, cast: Cast.Echo, animFrames: 33, animPriority: { 0: 5 }, castPriority: 5,
      ...def });
  }
}

export class SummonEcho extends EchoAction {
  constructor(name: string, def: EchoDef) {
    super(name, { input: Input.Echo, cast: Cast.Echo, animFrames: 12, animPriority: { 0: 8 }, castPriority: 1,
      keepsChain: true, timing: Timing.Summon, ...def });
  }
}

// a summon on its own ability: it throws no gourd, so its caster is never slowed
export class InstaSummonEcho extends SummonEcho {
  constructor(name: string, def: EchoDef) {
    super(name, { animFrames: 0, ...def });
  }
}
