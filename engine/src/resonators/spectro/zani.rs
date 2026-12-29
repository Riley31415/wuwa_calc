use crate::buffs::B1507;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{CAPITANEUS, CAPITANEUS_MAINSLOT, ETERNAL_RADIANCE};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::gauntlet::{BLAZING_JUSTICE, TRAGICOMEDY};
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

const ZANI_ACTION: Action = Action { renames: &[(Forte2, Kind::None)], ..ACTION };
const BASIC_ATTACK: Action = Action { input_priority: 1, lacks: &[&INFERNO_MODE], ..ZANI_ACTION };
const INFERNO_BASIC: Action = Action { input_priority: 1, holds: &[&INFERNO_MODE], ..ZANI_ACTION };

static INFERNO_MODE: Effect = Effect {
    name: "Zani: Inferno Mode",
    rows: rows(&[buff(1507501005)]),
    duration: B1507.lasts(1507501005),
    lost_at_end: Trigger::Action(&[&THE_LAST_STAND]),
    lost_with_it: &[&CLOCK_OUT_REFILL],
    ..BUFF
};
static BLOCK_STANCE: Effect = Effect {
    name: "Zani: Block Stance",
    rows: rows(&[skill(1507701)]),
    lost_at_cast: Trigger::Action(&[&BA3_FOLLOW_UP, &INFERNO_BA3_FOLLOW_UP]),
    lost_on_swap: true,
    ..BUFF
};

static MA: Action = Action {
    label: "Routine Negotiation",
    plays: &[play(M1507, "1507601 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    lacks: &[&INFERNO_MODE],
    also: &[Input::SwapIn],
    ..ZANI_ACTION
};
static INFERNO_MA: Action = Action {
    label: "Routine Negotiation (Inferno Mode)",
    plays: &[play(M1507, "1507602 AM_AirAttack_End_2 midair")],
    cast_position: Midair,
    end_position: Grounded,
    holds: &[&INFERNO_MODE],
    also: &[Input::SwapIn],
    ..ZANI_ACTION
};
static HA: Action = Action {
    label: "Routine Negotiation",
    plays: &[play(M1507, "1507201 AM_Attack_Hard")],
    lacks: &[&INFERNO_MODE],
    cast_position: Grounded,
    ..ZANI_ACTION
};
static DC: Action = Action {
    label: "Routine Negotiation",
    plays: &[play(M1507, "1507013 AM_Attack03_2")],
    lacks: &[&INFERNO_MODE],
    ..ZANI_ACTION
};
static INFERNO_DC: Action = Action {
    label: "Routine Negotiation (Inferno Mode)",
    plays: &[play(M1507, "1507809 AM_AttackNormalSP_3_2")],
    holds: &[&INFERNO_MODE],
    ..ZANI_ACTION
};
static STANDARD_DEFENSE_PROTOCOL: Action = Action {
    label: "Standard Defense Protocol",
    plays: &[play(M1507, "1507701 AM_SkillE_1")],
    effect: Effect { at_cast: &[Change { gives: &[own(&BLOCK_STANCE)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ZANI_ACTION
};
static TARGETED_ACTION: Action = Action {
    label: "Targeted Action",
    input: Input::Skill,
    cast: Cast::Skill,
    node: Node::Forte,
    plays: &[play(M1507, "1507301 AM_AttackSP2")],
    cast_position: Grounded,
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&EMBER)], ..CHANGE }], ..BULLET }],
    input_priority: 1,
    lacks: &[&INFERNO_MODE],
    needs: &[Need::Least(Forte1, 100.0)],
    empties: &[Forte1],
    blocks: Blocks { swap: Some(29), ..BLOCKS },
    effect: Effect {
        at_cast: &[Change { gives: &[own(&SUNBURST)], ..CHANGE }],
        on_cast: Some(|f| {
            let room = 100 - f.team_stacks(&BLAZE);
            gain_blaze(f, room.clamp(0, 10));
        }),
        ..BUFF
    },
    ..ZANI_ACTION
};

static BA1: Action = Action {
    label: "Routine Negotiation 1",
    plays: &[play(M1507, "1507001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Routine Negotiation 2",
    plays: &[play(M1507, "1507002 AM_Attack02")],
    after: &[&BA1, &TARGETED_ACTION],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action =
    Action { cast_position: Grounded, lacks: &[&INFERNO_MODE], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Routine Negotiation 3",
    plays: &[play(M1507, "1507003 AM_Attack03")],
    after: &[&BA2, &HA, &MA],
    ..BASIC_ATTACK
};
static BA3_FOLLOW_UP: Action = Action {
    label: "Routine Negotiation 3 (Follow-Up)",
    plays: &[play(M1507, "1507023 AM_Attack03_1")],
    after: &[&STANDARD_DEFENSE_PROTOCOL],
    holds: &[&BLOCK_STANCE],
    ..BASIC_ATTACK
};
static BREAKTHROUGH: Action = Action {
    label: "Breakthrough",
    plays: &[play(M1507, "1507101 AM_AttackSP1_1_1")],
    after: &[&BA3, &BA3_FOLLOW_UP, &DC],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Routine Negotiation 4",
    plays: &[play(M1507, "1507005 AM_Attack04_2")],
    after: &[&BREAKTHROUGH],
    ..BASIC_ATTACK
};
static INFERNO_BA1: Action = Action {
    label: "Routine Negotiation 1 (Inferno Mode)",
    plays: &[play(M1507, "1507801 AM_AttackNormalSP_1")],
    cast_position: Grounded,
    input_priority: 0,
    ..INFERNO_BASIC
};
static INFERNO_BA2: Action = Action {
    label: "Routine Negotiation 2 (Inferno Mode)",
    plays: &[play(M1507, "1507802 AM_AttackNormalSP_2")],
    after: &[&INFERNO_BA1, &TARGETED_ACTION, &NIGHTFALL],
    ..INFERNO_BASIC
};
static INFERNO_BA2_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&INFERNO_MODE], ..on_input(&INFERNO_BA2, Input::SwapIn) };
static INFERNO_BA3: Action = Action {
    label: "Routine Negotiation 3 (Inferno Mode)",
    plays: &[play(M1507, "1507803 AM_AttackNormalSP_3")],
    after: &[&INFERNO_BA2, &INFERNO_MA],
    ..INFERNO_BASIC
};
static INFERNO_BA3_FOLLOW_UP: Action = Action {
    label: "Routine Negotiation 3 (Follow-Up, Inferno Mode)",
    plays: &[play(M1507, "1507808 AM_AttackNormalSP_3_1")],
    after: &[&STANDARD_DEFENSE_PROTOCOL],
    holds: &[&BLOCK_STANCE, &INFERNO_MODE],
    ..INFERNO_BASIC
};
static INFERNO_BREAKTHROUGH: Action = Action {
    label: "Breakthrough (Inferno Mode)",
    plays: &[play(M1507, "1507804 AM_AttackNormalSP_4")],
    after: &[&INFERNO_BA3, &INFERNO_BA3_FOLLOW_UP, &INFERNO_DC],
    ..INFERNO_BASIC
};
static INFERNO_BA4: Action = Action {
    label: "Routine Negotiation 4 (Inferno Mode)",
    plays: &[play(M1507, "1507807 AM_AttackNormalSP_5_1")],
    after: &[&INFERNO_BREAKTHROUGH],
    ..INFERNO_BASIC
};

const HEAVY_SLASH: Action = Action { node: Node::Forte, holds: &[&INFERNO_MODE], ..ZANI_ACTION };
const ENOUGH_BLAZE: &[Need] = &[Need::Least(Forte2, 30.0)];
const fn spends(hit: i32, blaze: &'static [(Kind, f64)]) -> Bullet {
    Bullet { at: At::Hit(hit), gives: blaze, ..BULLET }
}
static DAYBREAK: Action = Action {
    label: "Heavy Slash: Daybreak",
    input: Input::Basic,
    plays: &[play(M1507, "1507401 AM_AttackSP1_Burst")],
    bullets: &[spends(2, &[(Forte2, -10.0)])],
    input_priority: 2,
    needs: ENOUGH_BLAZE,
    cast_position: Grounded,
    ..HEAVY_SLASH
};
static DAWNING: Action = Action {
    label: "Heavy Slash: Dawning",
    plays: &[play(M1507, "1507403 AM_AttackSP15_Burst")],
    bullets: &[spends(1, &[(Forte2, -10.0)]), spends(3, &[(Forte2, -10.0)])],
    input_priority: 3,
    after: &[&DAYBREAK],
    ..HEAVY_SLASH
};
static LIGHTSMASH: Action = Action {
    label: "Heavy Slash: Lightsmash",
    plays: &[play(M1507, "1507423 AM_AttackSP15_Burst_CarryOn")],
    bullets: &[spends(1, &[(Forte2, -10.0)]), spends(3, &[(Forte2, -10.0)])],
    input_priority: 11,
    needs: ENOUGH_BLAZE,
    ..HEAVY_SLASH
};
static NIGHTFALL: Action = Action {
    label: "Heavy Slash: Nightfall",
    input: Input::Basic,
    plays: &[play(M1507, "1507402 AM_AttackSP1_2_Burst")],
    bullets: &[
        spends(1, &[(Forte2, -5.0)]),
        spends(3, &[(Forte2, -5.0)]),
        spends(5, &[(Forte2, -10.0)]),
        spends(9, &[(Forte2, -20.0)]),
    ],
    input_priority: 12,
    after: &[&DAWNING, &LIGHTSMASH],
    ..HEAVY_SLASH
};
const SCORCHING_LIGHT: Action =
    Action { node: Node::Forte, input_priority: 1, holds: &[&INFERNO_MODE], needs: ENOUGH_BLAZE, ..ZANI_ACTION };
static SCORCHING_LIGHT_TAP: Action = Action {
    label: "Scorching Light",
    cast: Cast::Skill,
    input: Input::Skill,
    cast_priority: 2,
    end_skill: Some(30),
    ..SCORCHING_LIGHT
};
static SCORCHING_LIGHT_BASIC: Action =
    Action { after: &[&REKINDLE], input_priority: 12, ..on_input(&SCORCHING_LIGHT_TAP, Input::Basic) };
static SCORCHING_LIGHT_HOLD: Action = Action {
    label: "Scorching Light (Hold)",
    cast: Cast::Skill,
    cast_priority: 2,
    input: Input::SkillHold,
    also: &[Input::BasicHold],
    end_skill: Some(78),
    ..SCORCHING_LIGHT
};
static DAYBREAK_TAP: Action =
    Action { after: &[&SCORCHING_LIGHT_TAP], holds: &[&INFERNO_MODE], ..on_input(&DAYBREAK, Input::Auto) };
static NIGHTFALL_HOLD: Action =
    Action { after: &[&SCORCHING_LIGHT_HOLD], holds: &[&INFERNO_MODE], ..on_input(&NIGHTFALL, Input::Auto) };

const SLASHES: &[&Action] = &[&DAYBREAK, &DAWNING, &NIGHTFALL, &LIGHTSMASH];
fn slash_spend(f: &Fight) -> i32 {
    f.hit().filter(|_| f.runs_any(SLASHES)).map_or(0, |hit| -hit.gives[Forte2] as i32)
}
fn gain_blaze(f: &mut Fight, n: i32) {
    let before = f.team_stacks(&BLAZE);
    f.apply_on(f.team(), &BLAZE, n);
    let gained = f.team_stacks(&BLAZE) - before;
    f.gain(&[(Forte2, gained as f64)]);
}
fn refill_low_blaze(f: &mut Fight) {
    if f.is_held(&INFERNO_MODE) && f.is_held(&CLOCK_OUT_REFILL) && f.team_stacks(&BLAZE) < 70 {
        gain_blaze(f, 70);
        f.revoke(&CLOCK_OUT_REFILL);
    }
}

static REKINDLE: Action = Action {
    label: "Rekindle",
    plays: &[play(M1507, "1507501 AM_Burst01")],
    casts: &[(Forte2, 50.0)],
    effect: Effect { at_cast: &[Change { gives: &[own(&INFERNO_MODE), team(&BLAZE).n(50)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ZANI_ACTION
};
static THE_LAST_STAND: Action = Action {
    label: "The Last Stand",
    plays: &[play(M1507, "1507502 AM_Burst02_1")],
    holds: &[&INFERNO_MODE],
    effect: Effect {
        on_end: Some(|f| {
            let over = (f.team_stacks(&BLAZE) - 100).max(0);
            f.remove_on(f.team(), &BLAZE, over);
            f.gain(&[(Forte2, -over as f64)]);
        }),
        ..BUFF
    },
    cast_position: Grounded,
    input_priority: 1,
    ..ZANI_ACTION
};
static IMMEDIATE_EXECUTION: Action =
    Action { label: "Immediate Execution", plays: &[play(M1507, "1507901 AM_AttackSP1_2")], ..ZANI_ACTION };
static BEACON_FOR_THE_FUTURE: Action = Action {
    label: "Beacon For the Future",
    input: Input::SwapOut,
    cast: Cast::Outro,
    subtype: SPECTRO_FRAZZLE,
    end_skill: Some(0),
    plays: &[play(M1507, "bullet 150790103").apart()],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { takes: &[enemy(&EMBER)], ..CHANGE }], ..BULLET }],
    effect: Effect {
        apply: Some(|f, row| row.add(DamageReduce, -10.0 * f.enemy_stacks(&EMBER) as f64, ANY)),
        at_cast: &[Change { gives: &[team(&BEACON)], ..CHANGE }],
        ..BUFF
    },
    ..ZANI_ACTION
};

static SUNBURST: Effect = Effect {
    name: "Zani: Sunburst",
    rows: rows(&[buff(150721030)]),
    duration: B1507.lasts(150721030),
    stats: &[B1507.line(150721030)],
    ..BUFF
};
static QUICK_RESPONSE: Effect = Effect {
    name: "Inherent: Quick Response",
    rows: rows(&[buff(150722012)]),
    duration: B1507.lasts(150722012),
    stats: &[B1507.line(150722012)],
    ..BUFF
};
static INHERENT_1: Effect = Effect {
    name: "Inherent: Quick Response",
    rows: rows(&[buff(150722011)]),
    at_cast: &[Change { when: Trigger::Action(&[&IMMEDIATE_EXECUTION]), gives: &[own(&QUICK_RESPONSE)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Effect = Effect { name: "Inherent: Fear No Pain", ..PIECE };

// The real count: Forte 2 only mirrors it, so every gain and spend writes both.
static BLAZE: Effect = Effect {
    name: "Zani: Blaze",
    rows: rows(&[buff(1507001016), buff(1507001021), buff(1507001025), buff(150723612)]),
    max_stacks: 150,
    apply: Some(|f, row| {
        if f.runs(&NIGHTFALL) {
            row.add(AddMv, 995.0 * slash_spend(f).min(f.stacks) as f64, ANY);
        }
    }),
    on_after_hit: Some(|f| {
        let spend = slash_spend(f).min(f.team_stacks(&BLAZE));
        if spend == 0 {
            return;
        }
        f.remove_on(f.team(), &BLAZE, spend);
        if f.is_held(&S3) && f.is_held(&INFERNO_MODE) {
            f.apply(&BLAZE_SPENT, spend);
        }
        refill_low_blaze(f);
    }),
    ..BUFF
};
static BEACON: Effect = Effect {
    name: "Zani: Outro",
    when: Trigger::All(&[Trigger::Not(&Trigger::Held(&ZANI_RESONATOR.effect)), Trigger::Enemy(&EMBER)]),
    ..B1507.buff(2002203220)
};

static S1: Effect = Effect {
    name: "Zani S1: When the Alarm Clock Rings",
    rows: rows(&[buff(150723101)]),
    at_cast: &[Change { when: Trigger::Action(&[&TARGETED_ACTION]), gives: &[own(&S1_SPECTRO)], ..CHANGE }],
    ..PIECE
};
static S1_SPECTRO: Effect = Effect {
    name: "Zani S1: When the Alarm Clock Rings",
    rows: rows(&[buff(150723102)]),
    duration: B1507.lasts(150723102),
    stats: &[B1507.line(150723102)],
    ..BUFF
};
static S2: Effect = Effect {
    name: "Zani S2: Stale Bread With Energy Drink",
    rows: rows(&[buff(150723201), buff(150723211)]),
    stats: &[B1507.line(150723201)],
    pays: &[Pay { when: Trigger::Action(&[&TARGETED_ACTION]), stats: &[(UniqueAmp1, 80.0, ANY)], ..PAY }],
    ..PIECE
};
static S3: Effect = Effect { name: "Zani S3: Each Day A New Commute", ..PIECE };
static BLAZE_SPENT: Effect = Effect {
    name: "Zani S3: Each Day A New Commute",
    rows: rows(&[buff(150723301), buff(150723302)]),
    shows: Shows::By(|_, blaze| format!("Zani S3: Each Day A New Commute ({blaze} Blaze)")),
    max_stacks: 150,
    stats: &[(AddMv, 800.0, ANY)],
    when: Trigger::Bullet(&THE_LAST_STAND, -1),
    per_stack: true,
    lost_at_cast: Trigger::Action(&[&REKINDLE]),
    ..BUFF
};
static S4: Effect = Effect {
    name: "Zani S4: More Efficiency, Less Drama",
    rows: rows(&[buff(150723401)]),
    at_cast: &[Change { when: Trigger::Action(&[&IMMEDIATE_EXECUTION]), gives: &[team(&S4_TEAM)], ..CHANGE }],
    ..PIECE
};
static S4_TEAM: Effect = Effect {
    name: "Zani S4: More Efficiency, Less Drama",
    rows: rows(&[buff(150723402)]),
    duration: B1507.lasts(150723402),
    stats: &[B1507.line(150723402)],
    ..BUFF
};
static S5: Effect = Effect {
    name: "Zani S5: Delivered In Full On Time",
    rows: rows(&[buff(150723511)]),
    stats: &[(UniqueAmp1, 120.0, ANY)],
    when: Trigger::Action(&[&REKINDLE]),
    ..PIECE
};
static CLOCK_OUT_REFILL: Effect = Effect { rows: rows(&[buff(150723611)]), ..BUFF };
static S6: Effect = Effect {
    name: "Zani S6: First Things First? Clock Out!",
    rows: rows(&[buff(150723601), buff(150723614)]),
    stats: &[(UniqueAmp1, 40.0, ANY)],
    when: Trigger::Action(SLASHES),
    at_end: &[Change { when: Trigger::Action(&[&REKINDLE]), gives: &[own(&CLOCK_OUT_REFILL)], ..CHANGE }],
    ..PIECE
};

static TUNE_BREAK: Action = tune_break(94, 70, &[break_hit(72, 72, 160000.0)]);
pub static ZANI_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Zani",
        on_cast: Some(|f| {
            if f.press.cast.is_dodge() {
                for slash in [&DAWNING, &LIGHTSMASH] {
                    if f.after(slash) {
                        f.chain_as(slash.press());
                    }
                }
            }
        }),
        every_hit: Some(|f| {
            if f.applied(&FRAZZLE) == 0 {
                return;
            }
            let (enemy, held) = (f.enemy(), f.enemy_stacks(&FRAZZLE));
            if let Some(ember) = rung(&EMBER_RUNGS, held) {
                f.queue_on_applier(&FRAZZLE, ember);
            }
            f.revoke_on(enemy, &FRAZZLE);
            let before = f.enemy_stacks(&EMBER);
            let room = if f.is_held(&INFERNO_MODE) { 150 } else { 100 } - f.team_stacks(&BLAZE);
            f.apply_on(enemy, &EMBER, held);
            let turned = f.enemy_stacks(&EMBER) - before;
            let blaze = (5 * turned).min(room).max(0);
            f.apply_on(f.team(), &BLAZE, blaze);
            f.set_forte(2, f.forte(2).max(0.0) + blaze as f64);
            if blaze > 0 {
                refill_low_blaze(f);
            }
        }),
        ..PIECE
    },
    // matrix: Some(&MATRIX), with matrix_stats!(25.0)
    max_forte: Some([100.0, 150.0, 0.0]),
    ..resonator!(1507, "Zani")
};

pub static ZANI: Loadout = Loadout {
    id: 15071,
    resonator: &ZANI_RESONATOR,
    weapons: &[&BLAZING_JUSTICE, &PULSATION_BRACER, &ABYSS_SURGES, &TRAGICOMEDY],
    sets: &[five(&CAPITANEUS_MAINSLOT, &ETERNAL_RADIANCE)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Spectro3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::Heavy, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Heavy, Sub::AtkPct, Sub::FlatAtk, Sub::Liberation, Sub::Skill])
    },
    rotations: |sequence| {
        let slashes = rotation![DAYBREAK, DAWNING, NIGHTFALL];
        let first = rotation![DODGE, DAYBREAK, DAWNING, NIGHTFALL];
        let more = if sequence >= 6 { 2 } else { 1 };
        vec![
            [
                rotation![IMMEDIATE_EXECUTION, STANDARD_DEFENSE_PROTOCOL, BA3_FOLLOW_UP, TARGETED_ACTION, REKINDLE],
                first.clone(),
                vec![slashes.clone(); more].concat(),
                rotation![THE_LAST_STAND, CAPITANEUS, BEACON_FOR_THE_FUTURE],
            ]
            .concat(),
            [
                rotation![START, BA2.insta(), STANDARD_DEFENSE_PROTOCOL, BA3_FOLLOW_UP.insta(), SWAP],
                rotation![IMMEDIATE_EXECUTION.previsit(), TARGETED_ACTION, REKINDLE],
                first,
                slashes.clone(),
                rotation![BEACON_FOR_THE_FUTURE, SWAP_IN, INFERNO_BA2.insta()],
                slashes.clone(),
                rotation![THE_LAST_STAND, STANDARD_DEFENSE_PROTOCOL, BA3_FOLLOW_UP.insta(), CAPITANEUS, SWAP],
                rotation![IMMEDIATE_EXECUTION],
                slashes,
                rotation![THE_LAST_STAND, CAPITANEUS, SWAP],
            ]
            .concat(),
        ]
    },
    ..LOADOUT
};
