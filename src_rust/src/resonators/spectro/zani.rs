use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{CAPITANEUS, CAPITANEUS_MAINSLOT, ETERNAL_RADIANCE};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::gauntlet::{BLAZING_JUSTICE, TRAGICOMEDY};
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

const ZANI_ACTION: Action =
    Action { element: SPECTRO, scaling: Scaling::Atk, renames: &[(Kind::Forte2, None)], ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..ZANI_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);

static INFERNO_MODE: Gear = Gear {
    name: "Zani: Inferno Mode",
    duration: Duration::Frames(60 * 20),
    stats: &[(MulMv, 25.0, ANY)],
    when: Trigger::Action(&[&BA1, &BA2, &BA3, &BA3_FOLLOW_UP, &BREAKTHROUGH, &BA4]),
    ..BUFF
};
static BLOCK_STANCE: Gear = Gear { name: "Zani: Block Stance", lost_on_swap: true, ..BUFF };

const MA_DEF: Action = Action {
    label: "Routine Negotiation",
    cast: Cast::Basic,
    plays: &[play(M1507, "1507601 AM_AirAttack_End midair")],
    cast_position: Some(Position::Midair),
    end_position: GROUNDED,
    ..ZANI_ACTION
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };
static HA: Action = Action {
    label: "Routine Negotiation",
    cast: Cast::Heavy,
    plays: &[play(M1507, "1507201 AM_Attack_Hard")],
    ..ZANI_ACTION
};
static DC: Action = Action {
    label: "Routine Negotiation",
    cast: Cast::DodgeCounter,
    plays: &[play(M1507, "1507013 AM_Attack03_2")],
    ..ZANI_ACTION
};
static STANDARD_DEFENSE_PROTOCOL: Action = Action {
    label: "Standard Defense Protocol",
    cast: Cast::Skill,
    plays: &[play(M1507, "1507701 AM_SkillE_1")],
    gear: Gear { at_cast: &[Change { gives: &[own(&BLOCK_STANCE)], ..CHANGE }], ..BUFF },
    ..ZANI_ACTION
};
static TARGETED_ACTION: Action = Action {
    label: "Targeted Action",
    cast: Cast::Skill,
    subtype: SPECTRO_FRAZZLE,
    node: Node::Forte,
    plays: &[play(M1507, "1507301 AM_AttackSP2")],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&EMBER)], ..CHANGE }], ..BULLET }],
    input_priority: Some(1),
    lacks: &[&INFERNO_MODE],
    needs: &[Need::Least(Bar::Forte1, 100.0)],
    empties: [true, false, false],
    blocks: Blocks { swap: Some(29), ..BLOCKS },
    gear: Gear {
        on_cast: Some(|f| {
            f.apply(&SUNBURST, 1);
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
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Routine Negotiation 2",
    plays: &[play(M1507, "1507002 AM_Attack02")],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Routine Negotiation 3",
    plays: &[play(M1507, "1507003 AM_Attack03")],
    after: &[&BA2, &HA, &MA],
    ..BASIC_ATTACK
};
static BA3_FOLLOW_UP: Action = Action {
    label: "Routine Negotiation 3 (Follow-Up)",
    plays: &[play(M1507, "1507003 AM_Attack03")],
    bullets: &[Bullet { at: At::Hit(3), gives: &[(Kind::Forte1, 20.0)], ..BULLET }],
    after: &[&STANDARD_DEFENSE_PROTOCOL],
    holds: &[&BLOCK_STANCE],
    gear: Gear { at_cast: &[Change { takes: &[own(&BLOCK_STANCE)], ..CHANGE }], ..BUFF },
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
    plays: &[play(M1507, "1507004 AM_Attack04")],
    after: &[&BREAKTHROUGH],
    ..BASIC_ATTACK
};

const HEAVY_SLASH: Action = Action {
    cast: Cast::Basic,
    kind: Some(HEAVY),
    subtype: SPECTRO_FRAZZLE,
    node: Node::Forte,
    holds: &[&INFERNO_MODE],
    ..ZANI_ACTION
};
const ENOUGH_BLAZE: &[Need] = &[Need::Least(Bar::Forte2, 30.0)];
const fn spends(hit: i32, blaze: &'static [(Kind, f64)]) -> Bullet {
    Bullet { at: At::Hit(hit), gives: blaze, ..BULLET }
}
static DAYBREAK: Action = Action {
    label: "Heavy Slash: Daybreak",
    plays: &[play(M1507, "1507401 AM_AttackSP1_Burst")],
    bullets: &[spends(2, &[(Kind::Forte2, -10.0)])],
    input_priority: Some(2),
    needs: ENOUGH_BLAZE,
    cast_position: GROUNDED,
    ..HEAVY_SLASH
};
static DAWNING: Action = Action {
    label: "Heavy Slash: Dawning",
    plays: &[play(M1507, "1507403 AM_AttackSP15_Burst")],
    bullets: &[spends(1, &[(Kind::Forte2, -10.0)]), spends(3, &[(Kind::Forte2, -10.0)])],
    input_priority: Some(3),
    after: &[&DAYBREAK],
    ..HEAVY_SLASH
};
static LIGHTSMASH: Action = Action {
    label: "Heavy Slash: Lightsmash",
    cast: Cast::DodgeCounter,
    plays: &[play(M1507, "1507423 AM_AttackSP15_Burst_CarryOn")],
    bullets: &[spends(1, &[(Kind::Forte2, -10.0)]), spends(3, &[(Kind::Forte2, -10.0)])],
    needs: ENOUGH_BLAZE,
    ..HEAVY_SLASH
};
static NIGHTFALL: Action = Action {
    label: "Heavy Slash: Nightfall",
    plays: &[play(M1507, "1507402 AM_AttackSP1_2_Burst")],
    bullets: &[
        spends(1, &[(Kind::Forte2, -5.0)]),
        spends(3, &[(Kind::Forte2, -5.0)]),
        spends(5, &[(Kind::Forte2, -10.0)]),
        spends(9, &[(Kind::Forte2, -20.0)]),
    ],
    input_priority: Some(3),
    after: &[&DAWNING, &LIGHTSMASH],
    ..HEAVY_SLASH
};
const SCORCHING_LIGHT: Action = Action {
    cast: Cast::Skill,
    node: Node::Forte,
    input_priority: Some(1),
    holds: &[&INFERNO_MODE],
    needs: ENOUGH_BLAZE,
    cast_priority: Some(2),
    ..ZANI_ACTION
};
static SCORCHING_LIGHT_TAP: Action = Action { label: "Scorching Light", end_skill: Some(30), ..SCORCHING_LIGHT };
static SCORCHING_LIGHT_HOLD: Action = Action {
    label: "Scorching Light (Hold)",
    input: Some(Input::SkillHold),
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
    f.hit().filter(|_| f.runs_any(SLASHES)).map_or(0, |hit| -hit.gives[3] as i32)
}
fn gain_blaze(f: &mut Fight, n: i32) {
    let before = f.team_stacks(&BLAZE);
    f.apply_on(f.team(), &BLAZE, n);
    let gained = f.team_stacks(&BLAZE) - before;
    f.add_gain(&Gain { forte: [0.0, gained as f64, 0.0], ..GAIN });
}

static REKINDLE: Action = Action {
    label: "Rekindle",
    cast: Cast::Liberation,
    plays: &[play(M1507, "1507501 AM_Burst01")],
    casts: &[(Kind::Forte2, 50.0)],
    gear: Gear { at_cast: &[Change { gives: &[own(&INFERNO_MODE), team(&BLAZE).n(50)], ..CHANGE }], ..BUFF },
    ..ZANI_ACTION
};
static THE_LAST_STAND: Action = Action {
    label: "The Last Stand",
    cast: Cast::Liberation,
    plays: &[play(M1507, "1507502 AM_Burst02_1")],
    holds: &[&INFERNO_MODE],
    gear: Gear {
        on_cast: Some(|f| {
            f.revoke(&INFERNO_MODE);
            f.revoke(&CLOCK_OUT_REFILL);
            let over = (f.team_stacks(&BLAZE) - 100).max(0);
            f.remove_on(f.team(), &BLAZE, over);
            f.add_gain(&Gain { forte: [0.0, -over as f64, 0.0], ..GAIN });
        }),
        ..BUFF
    },
    ..ZANI_ACTION
};
static IMMEDIATE_EXECUTION: Action = Action {
    label: "Immediate Execution",
    cast: Cast::Intro,
    plays: &[play(M1507, "1507901 AM_AttackSP1_2")],
    gear: Gear { at_cast: &[Change { takes: &[team(&BEACON)], ..CHANGE }], ..BUFF },
    ..ZANI_ACTION
};
static BEACON_FOR_THE_FUTURE: Action = Action {
    label: "Beacon For the Future",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    subtype: SPECTRO_FRAZZLE,
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(15000.0), ..BULLET }],
    gear: Gear {
        apply: Some(|f, row| row.add(DamageReduce, -10.0 * f.enemy_stacks(&EMBER) as f64, ANY)),
        at_cast: &[Change { gives: &[team(&BEACON)], ..CHANGE }],
        at_end: &[Change { takes: &[enemy(&EMBER)], ..CHANGE }],
        ..BUFF
    },
    ..ZANI_ACTION
};

static SUNBURST: Gear = Gear {
    name: "Zani: Sunburst",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 20.0, SPECTRO_FRAZZLE)],
    ..BUFF
};
static QUICK_RESPONSE: Gear = Gear {
    name: "Inherent: Quick Response",
    duration: Duration::Frames(60 * 14),
    stats: &[(DmgBonus, 12.0, SPECTRO)],
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Quick Response",
    grants: &[Change { when: Trigger::Action(&[&IMMEDIATE_EXECUTION]), gives: &[own(&QUICK_RESPONSE)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Gear = Gear { name: "Inherent: Fear No Pain", ..PIECE };

// The real count: Forte 2 only mirrors it, so every gain and spend writes both.
static BLAZE: Gear = Gear {
    name: "Zani: Blaze",
    max_stacks: 150,
    apply: Some(|f, row| {
        if f.runs(&NIGHTFALL) {
            row.add(AddMv, 995.0 * slash_spend(f).min(f.stacks) as f64, ANY);
        }
    }),
    on_dealt: Some(|f| {
        let spend = slash_spend(f).min(f.team_stacks(&BLAZE));
        if spend == 0 {
            return;
        }
        f.remove_on(f.team(), &BLAZE, spend);
        if f.is_held(&S3) && f.is_held(&INFERNO_MODE) {
            f.apply(&BLAZE_SPENT, spend);
        }
    }),
    ..BUFF
};
static BEACON: Gear = Gear {
    name: "Zani: Outro",
    stats: &[(Amp, 20.0, SPECTRO)],
    when: Trigger::All(&[Trigger::Not(&Trigger::Held(&ZANI_RESONATOR.gear)), Trigger::Enemy(&EMBER)]),
    ..BUFF
};

static S1: Gear = Gear {
    name: "Zani S1: When the Alarm Clock Rings",
    grants: &[Change { when: Trigger::Action(&[&TARGETED_ACTION]), gives: &[own(&S1_SPECTRO)], ..CHANGE }],
    ..PIECE
};
static S1_SPECTRO: Gear = Gear {
    name: "Zani S1: When the Alarm Clock Rings",
    duration: Duration::Frames(60 * 14),
    stats: &[(DmgBonus, 50.0, SPECTRO)],
    ..BUFF
};
static S2: Gear = Gear {
    name: "Zani S2: Stale Bread With Energy Drink",
    stats: &[(CritRate, 20.0, ANY)],
    pays: &[Pay { when: Trigger::Action(&[&TARGETED_ACTION]), stats: &[(UniqueAmp1, 80.0, ANY)], ..PAY }],
    ..PIECE
};
static S3: Gear = Gear {
    name: "Zani S3: Each Day A New Commute",
    at_end: &[Change { when: Trigger::Action(&[&THE_LAST_STAND]), takes: &[own(&BLAZE_SPENT)], ..CHANGE }],
    ..PIECE
};
static BLAZE_SPENT: Gear = Gear {
    name: "Zani S3: Each Day A New Commute",
    shows: Shows::By(|_, blaze| format!("Zani S3: Each Day A New Commute ({blaze} Blaze)")),
    max_stacks: 150,
    stats: &[(AddMv, 800.0, ANY)],
    when: Trigger::Bullet(&THE_LAST_STAND, -1),
    per_stack: true,
    ..BUFF
};
static S4: Gear = Gear {
    name: "Zani S4: More Efficiency, Less Drama",
    grants: &[Change { when: Trigger::Action(&[&IMMEDIATE_EXECUTION]), gives: &[team(&S4_TEAM)], ..CHANGE }],
    ..PIECE
};
static S4_TEAM: Gear = Gear { name: "Zani S4: More Efficiency, Less Drama", stats: &[(BonusAtk, 20.0, ANY)], ..BUFF };
static S5: Gear = Gear {
    name: "Zani S5: Delivered In Full On Time",
    stats: &[(UniqueAmp1, 120.0, ANY)],
    when: Trigger::Action(&[&REKINDLE]),
    ..PIECE
};
static CLOCK_OUT_REFILL: Gear = BUFF;
static S6: Gear = Gear {
    name: "Zani S6: First Things First? Clock Out!",
    at_cast: &[Change { when: Trigger::Action(&[&REKINDLE]), gives: &[own(&CLOCK_OUT_REFILL)], ..CHANGE }],
    stats: &[(UniqueAmp1, 40.0, ANY)],
    when: Trigger::Action(SLASHES),
    on_end: Some(|f| {
        if f.is_held(&INFERNO_MODE) && f.is_held(&CLOCK_OUT_REFILL) && f.team_stacks(&BLAZE) < 70 {
            gain_blaze(f, 70);
            f.revoke(&CLOCK_OUT_REFILL);
        }
    }),
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Zani: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritRate, 8.0, ANY)], ..PIECE };
static TUNE_BREAK: Action = tune_break(94, 70, &[break_hit(72, 72, 160000.0)]);
pub static ZANI_RESONATOR: Resonator = Resonator {
    id: 1507,
    name: "Zani",
    element: SPECTRO,
    weapon: WeaponType::Gauntlets,
    body: Body::FemaleXL,
    stats: &[(BaseHp, 10775.0, ANY), (BaseAtk, 437.5, ANY), (BaseDef, 1136.6646, ANY)],
    gear: Gear {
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
        }),
        ..PIECE
    },
    talent: &TALENTS,
    // matrix: Some(&MATRIX), with matrix_stats!(25.0)
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [100.0, 150.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA3_FOLLOW_UP,
        &BREAKTHROUGH,
        &BA4,
        &MA,
        &MA_SWAP_IN,
        &HA,
        &DC,
        &STANDARD_DEFENSE_PROTOCOL,
        &TARGETED_ACTION,
        &SCORCHING_LIGHT_TAP,
        &SCORCHING_LIGHT_HOLD,
        &DAYBREAK_TAP,
        &NIGHTFALL_HOLD,
        &DAYBREAK,
        &DAWNING,
        &NIGHTFALL,
        &LIGHTSMASH,
        &REKINDLE,
        &THE_LAST_STAND,
        &IMMEDIATE_EXECUTION,
        &BEACON_FOR_THE_FUTURE,
        &TUNE_BREAK,
    ],
    ..RESONATOR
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
        let combos = if sequence >= 6 { 3 } else { 2 };
        vec![
            [
                rotation![IMMEDIATE_EXECUTION, STANDARD_DEFENSE_PROTOCOL, BA3_FOLLOW_UP, TARGETED_ACTION, REKINDLE],
                vec![slashes.clone(); combos].concat(),
                rotation![THE_LAST_STAND, CAPITANEUS, BEACON_FOR_THE_FUTURE],
            ]
            .concat(),
            [
                rotation![START, BA2.insta(), STANDARD_DEFENSE_PROTOCOL, BA3_FOLLOW_UP.insta(), SWAP],
                rotation![IMMEDIATE_EXECUTION.previsit(), TARGETED_ACTION, REKINDLE],
                vec![slashes.clone(); 2].concat(),
                rotation![BEACON_FOR_THE_FUTURE, SWAP_IN, BA2.insta()],
                slashes.clone(),
                rotation![THE_LAST_STAND, STANDARD_DEFENSE_PROTOCOL, BA3_FOLLOW_UP.insta(), CAPITANEUS, SWAP],
                rotation![IMMEDIATE_EXECUTION],
                slashes,
                rotation![THE_LAST_STAND, CAPITANEUS, SWAP],
            ]
            .concat(),
        ]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
