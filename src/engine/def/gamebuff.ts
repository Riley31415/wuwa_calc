/** A buff as the game's own db_buff row declares it: its id and the columns the engine reads, the names ours. */
import { Buff } from "./gear.js";
import type { BuffDef } from "./gear.js";
import { Stat, EnemyStat, Type } from "./stats.js";
import type { Tag } from "./stats.js";
import { ctx, noteMutation } from "../state/runtime.js";
import { addStat, addEnemyStat, frozenStacks, getStat } from "../hooks/statwrite.js";

/** DurationPolicy: an instant change to an attribute, a buff held until removed, or one that runs out. */
export const enum DurationPolicy { Instant, Infinite, HasDuration }
/** FormationPolicy (RoleBuffComponent, RoleInheritComponent): the holder alone, a copy on every member, copied or
 *  moved to whoever swaps in, handed to a summon's summoner, or one held by the team itself. */
export const enum FormationPolicy { Holder, TeamCopies, Inherit, Pass, Summoner, Team }
/** The attribute ids (Proto_EAttributeType) the rows here modify or read. */
export const enum Attr {
  Atk = 7, Crit = 8, CritDamage = 9, Def = 10, EnergyEfficiency = 11, DamageChangeNormalSkill = 14,
}
/** CalculationPolicy[0]: the magnitude as it is, a share of the base value, or off another attribute (ActiveBuff). */
export const enum Calculation { Add, Base, Attribute }
/** ExtraEffectID (ExtraEffectDefine): the effects the engine reads. */
export const enum ExtraEffect { SnapshotModify = 1, DamageAmplifyOnHit = 37 }
/** SnapshotModify's TargetType: the holder as attacker changing its own hit or the target's, or the holder as
 *  target changing the attacker's or its own. */
export const enum SnapshotSide { AttackerOwn, AttackerTarget, TargetAttacker, TargetOwn }
/** A requirement's RequireTargetType: the holder, the other side of the hit, or whoever granted it. */
export const enum Party { Owner, Opponent, Instigator }
/** ExtraEffectRequirements type 9: `party` holds any of `tags` (`exist`), or none of them. */
export interface TagRequirement { party: Party; exist: boolean; tags: readonly GameTag[] }

/** A gameplay tag, named by hand: held by whoever holds a row granting it, or by a resonator itself. */
export class GameTag {
  /** The rows granting it, and those it removes (their RemovalTagRequirements), filled as they are built. */
  readonly grantedBy: GameBuff[] = [];
  readonly removes: GameBuff[] = [];
  constructor(readonly name: string) {}
}
/** 角色.BaseRole.技能通用标识.主角: every Rover. */
export const PROTAGONIST = new GameTag("Rover");

/** Per attribute: the stat it is, and how many of its units make one of the stat's (a percent is 100). */
const ATTR_STATS: Record<Attr, readonly [Stat, number, Tag?]> = {
  [Attr.Atk]: [Stat.FlatAtk, 1], [Attr.Crit]: [Stat.CritRate, 100], [Attr.CritDamage]: [Stat.CritDmg, 100],
  [Attr.Def]: [Stat.FlatDef, 1], [Attr.EnergyEfficiency]: [Stat.ER, 100],
  [Attr.DamageChangeNormalSkill]: [Stat.DmgBonus, 100, Type.Skill],
};
/** A share of the base value lands as the matching bonus stat, in percent. */
const BASE_STATS: Partial<Record<Attr, Stat>> = { [Attr.Atk]: Stat.BonusAtk, [Attr.Def]: Stat.BonusDef };

/** The row: hooks a kit still writes (what applies and ends it) beside the columns, which replace `BuffDef`'s own. */
export interface GameBuffDef extends Omit<BuffDef, "id" | "maxStacks" | "duration" | "stats" | "perStack" | "when"
    | "tick" | "tickOwner"> {
  id: number;
  durationPolicy: DurationPolicy;
  /** Seconds; -1 never runs out. */
  durationMagnitude?: number;
  formationPolicy?: FormationPolicy;
  stackLimitCount?: number;
  defaultStackCount?: number;
  /** What a grant onto a held row adds; 0 adds `defaultStackCount` again. */
  stackAppendCount?: number;
  /** Stacks one run-out drops, its clock restarted on what is left; 0 drops them all (the table's default is 1). */
  stackExpirationRemoveNumber?: number;
  gameAttributeId?: Attr;
  modifierMagnitude?: number;
  modifierMagnitude2?: number;
  /** [type, source attribute, source (1: the granter), its value type, snapshot, min, ratio, max, floor]. */
  calculationPolicy?: readonly number[];
  extraEffectId?: ExtraEffect;
  /** SnapshotModify: [TargetType, attribute, CalculationPolicy]. */
  extraEffectParameters?: readonly number[];
  extraEffectGrow1?: number;
  extraEffectRequirements?: readonly TagRequirement[];
  grantedTags?: readonly GameTag[];
  ongoingTagRequirements?: readonly GameTag[];
  ongoingTagIgnores?: readonly GameTag[];
  removalTagRequirements?: readonly GameTag[];
  applicationSourceTagRequirements?: readonly GameTag[];
}

/** Whether the side of the hit `enemy` names holds `tag`: the acting member (its own tags, its rows, the team's) or
 *  the target. A row stood down by its ongoing requirements grants none (an inhibited GE's tags go). */
function holdsTag(tag: GameTag, enemy: boolean): boolean {
  const state = ctx.state!;
  if (!enemy && ctx.slot!.resonator?.tags.includes(tag)) return true;
  for (const row of tag.grantedBy) {
    const held = enemy ? state.enemyStacks.has(row) : ctx.slot!.stacks.has(row) || state.globalStacks.has(row);
    if (held && row.active(enemy)) return true;
  }
  return false;
}
const holdsAny = (tags: readonly GameTag[], enemy: boolean): boolean => tags.some((t) => holdsTag(t, enemy));

export class GameBuff extends Buff {
  readonly row: GameBuffDef;
  constructor(row: GameBuffDef) {
    const { durationPolicy: policy, durationMagnitude: seconds = -1 } = row;
    if (policy === DurationPolicy.Instant) throw new Error(`${row.id}: an instant row is a gauge change, not a buff`);
    const limit = row.stackLimitCount ?? 1, drop = row.stackExpirationRemoveNumber ?? 1;
    if (drop > 0 && drop < limit) throw new Error(`${row.id}: stacks running out one at a time are not modelled`);
    const calc = row.calculationPolicy ?? [Calculation.Add];
    if (calc[0] === Calculation.Attribute && calc[4] !== 1) throw new Error(`${row.id}: only a snapshot is modelled`);
    const team = row.formationPolicy === FormationPolicy.Team || row.formationPolicy === FormationPolicy.TeamCopies;
    if (row.formationPolicy !== undefined && row.formationPolicy !== FormationPolicy.Holder && !team) {
      throw new Error(`${row.id}: FormationPolicy ${row.formationPolicy} is not modelled`);
    }
    // the hooks reach the row through `self`, set once super() has run
    let self: GameBuff | null = null;
    const snapshot = calc[0] === Calculation.Attribute;
    super({
      ...row,
      updateGlobal: snapshot ? () => {
        self!.closeSnapshot();
        row.updateGlobal?.();
      } : row.updateGlobal,
      afterAction: snapshot ? () => {
        self!.takeSnapshot();
        row.afterAction?.();
      } : row.afterAction,
      maxStacks: limit,
      duration: policy === DurationPolicy.HasDuration && seconds >= 0 ? Math.round(seconds * 60) : 0,
      applyStats: () => {
        self!.pay();
        row.applyStats?.();
      },
    });
    self = this;
    this.row = row;
    this.teamOnly = team;
    for (const tag of row.grantedTags ?? []) tag.grantedBy.push(this);
    for (const tag of row.removalTagRequirements ?? []) tag.removes.push(this);
  }

  override stacksFor(held: number): number {
    const append = this.row.stackAppendCount ?? 0;
    return held > 0 && append > 0 ? append : this.row.defaultStackCount ?? 1;
  }
  /** ApplicationSourceTagRequirements, read off the granter. */
  override admits(): boolean {
    const need = this.row.applicationSourceTagRequirements;
    return !need || need.every((t) => holdsTag(t, false));
  }
  /** The rows its tags remove go from whoever holds them, and a snapshot reads its source off the granter now. */
  override granted(): void {
    const state = ctx.state!;
    for (const tag of this.row.grantedTags ?? []) {
      for (const gone of tag.removes) {
        state.revokeGlobal(gone);
        state.revokeEnemy(gone);
        for (const member of state.slots) member.revoke(gone);
      }
    }
    const calc = this.row.calculationPolicy;
    if (!calc || calc[0] !== Calculation.Attribute || ctx.dryRun) return;
    if (calc[2] !== 1) throw new Error(`${this.row.id}: a source other than the granter is not modelled`);
    const was = state.rowSnapshots.get(this);
    state.rowSnapshots.set(this, { by: ctx.slot!, value: was?.value ?? NaN, open: true, taken: false });
  }
  /** A grant lands on a cast, which banks no stat: the granter's next press with hits reads the source. Read with
   *  getStat and noted, so a variant reading it otherwise is fought in full. */
  private takeSnapshot(): void {
    const snap = ctx.state!.rowSnapshots.get(this);
    if (!snap?.open || snap.by !== ctx.slot) return;
    const [stat, unit] = ATTR_STATS[this.row.calculationPolicy![1] as Attr];
    const value = getStat(stat) * unit;
    // a press with no hit has no row to read (its ER, never 0 on one, is)
    if (!getStat(Stat.ER)) return;
    noteMutation(this.engineId, value);
    if (ctx.dryRun) return;
    snap.value = value;
    snap.taken = true;
  }
  private closeSnapshot(): void {
    const snap = ctx.state!.rowSnapshots.get(this);
    if (snap?.taken && !ctx.dryRun) snap.open = false;
  }
  /** Whether its ongoing tag requirements hold on the side holding it. */
  active(enemy: boolean): boolean {
    const need = this.row.ongoingTagRequirements, ignore = this.row.ongoingTagIgnores;
    return (!need || need.every((t) => holdsTag(t, enemy))) && !(ignore && holdsAny(ignore, enemy));
  }
  /** The modifier and the extra effect, for a hit this row reaches. */
  private pay(): void {
    const row = this.row, enemy = ctx.state!.enemyStacks.has(this);
    if (!this.active(enemy)) return;
    const n = frozenStacks();
    if (row.gameAttributeId !== undefined) this.payModifier(row.gameAttributeId, n);
    if (row.extraEffectId === undefined) return;
    for (const r of row.extraEffectRequirements ?? []) {
      // the opponent of a row on the target is the attacker, and the other way round
      const side = r.party === Party.Opponent ? !enemy : enemy;
      if (r.party === Party.Instigator || holdsAny(r.tags, side) !== r.exist) return;
    }
    const grow = (row.extraEffectGrow1 ?? 0) * n;
    if (row.extraEffectId === ExtraEffect.DamageAmplifyOnHit) {
      addStat(Stat.Amp, grow / 100);
      return;
    }
    const [side, attr, calc] = row.extraEffectParameters ?? [];
    if (side === SnapshotSide.AttackerOwn && calc === Calculation.Add) {
      const [stat, unit, tag] = ATTR_STATS[attr as Attr];
      addStat(stat, grow / unit, tag);
    } else if (side === SnapshotSide.TargetOwn && attr === Attr.Def && calc === Calculation.Base) {
      // the target's own DEF, by a share of itself
      addEnemyStat(EnemyStat.DefReduce, -grow / 100);
    } else throw new Error(`${row.id}: SnapshotModify ${row.extraEffectParameters} is not modelled`);
  }
  private payModifier(attr: Attr, n: number): void {
    const row = this.row, calc = row.calculationPolicy ?? [Calculation.Add];
    const magnitude = (row.modifierMagnitude ?? 0) * n;
    if (calc[0] === Calculation.Base) {
      addStat(BASE_STATS[attr]!, magnitude / 100);
      return;
    }
    const [stat, unit, tag] = ATTR_STATS[attr];
    if (calc[0] === Calculation.Add) {
      addStat(stat, magnitude / unit, tag);
      return;
    }
    // ActiveBuff/BaseAttributeComponent: (source - min) / ratio x magnitude / 10000 + magnitude2, capped at max
    const [, , , , , min = 0, ratio = 0, max = 0] = calc;
    let source = (ctx.state!.rowSnapshots.get(this)?.value ?? NaN) - min;
    if (!(source > 0)) return;
    if (ratio) source = calc[8] === 1 ? Math.floor(source / ratio) : source / ratio;
    let value = source * magnitude / 10000 + (row.modifierMagnitude2 ?? 0) * n;
    if (max && value > max) value = max;
    addStat(stat, value / unit, tag);
  }
}
