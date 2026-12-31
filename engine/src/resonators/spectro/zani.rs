use crate::buffs::B1507;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{CAPITANEUS, CAPITANEUS_MAINSLOT, ETERNAL_RADIANCE};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::gauntlet::{BLAZING_JUSTICE, TRAGICOMEDY};
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

pieces!(1507);

const ZANI_ACTION: Action = Action { renames: &[(Forte2, Kind::None)], ..ACTION };
const HELD_LONG: Action = Action { input_priority: 20, cast_position: Grounded, ..ZANI_ACTION };

presses!(
    1507,
    tag(187784447): [INFERNO_MODE, Need::Least(Forte2, 30.0)],
    forte2: Forte2,
    tag(-217014885): never,
    tag(-1915934298): own,
    tag(1271021040): !LAST_STAND_LOCKED,
    tag(1711542439): never,
    tag(1287756240): never,
    tag(469671874): own,
    tag(-1279064597): never,
    tag(797103417): never,
    skill(1507004): never,
    skill(1507805): never,
    ..ZANI_ACTION,
);

static INFERNO_MODE: Effect = Effect {
    name: "Zani: Inferno Mode",
    rows: rows(&[buff(1507501005)]),
    duration: B1507.lasts(1507501005),
    lost_at_end: Trigger::Action(&[&THE_LAST_STAND]),
    lost_with_it: &[&CLOCK_OUT_REFILL],
    ..BUFF
};
static LAST_STAND_LOCKED: Effect = Effect {
    name: "Zani: The Last Stand Locked",
    rows: rows(&[buff(1507501011)]),
    duration: B1507.lasts(1507501011),
    ..BUFF
};
static BLOCK_STANCE: Effect = Effect {
    name: "Zani: Block Stance",
    rows: rows(&[skill(1507701)]),
    lost_at_cast: Trigger::Action(&[&BA3_FOLLOW_UP, &BA3_FOLLOW_UP_INFERNO_MODE]),
    lost_on_swap: true,
    ..BUFF
};

static PLUNGE_INFERNO_MODE: Action = Action { name: noted("Inferno Mode"), ..presses::PLUNGE_1507602 };
static DC_INFERNO_MODE: Action = Action { name: noted("Inferno Mode"), ..presses::DC_1507809 };
static STANDARD_DEFENSE_PROTOCOL: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&BLOCK_STANCE)], ..CHANGE }], ..BUFF },
    ..presses::STANDARD_DEFENSE_PROTOCOL
};
static TARGETED_ACTION: Action = Action {
    cast: Cast::Skill,
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&EMBER)], ..CHANGE }], ..BULLET }],
    effect: Effect {
        at_cast: &[Change { gives: &[own(&SUNBURST)], ..CHANGE }],
        on_cast: Some(|f| {
            let room = 100 - f.team_stacks(&BLAZE);
            gain_blaze(f, room.clamp(0, 10));
        }),
        ..BUFF
    },
    ..presses::TARGETED_ACTION
};

static BA3_FOLLOW_UP: Action = Action { name: noted("Follow-Up"), ..presses::BA3_AFTER_STANDARD_DEFENSE_PROTOCOL };
static BREAKTHROUGH: Action = Action {
    plays: &[play(M1507, "1507101 AM_AttackSP1_1_1")],
    after: &[&BA3, &BA3_FOLLOW_UP, &DC],
    lacks: &[&INFERNO_MODE],
    ..HELD_LONG
};
static BA1_INFERNO_MODE: Action = Action { name: noted("Inferno Mode"), ..presses::BA1_1507801 };
static BA2_INFERNO_MODE: Action = Action { name: noted("Inferno Mode"), ..presses::BA2_1507802 };
static BA3_INFERNO_MODE: Action = Action { name: noted("Inferno Mode"), ..presses::BA3_1507803 };
static BA3_FOLLOW_UP_INFERNO_MODE: Action =
    Action { name: noted("Follow-Up, Inferno Mode"), ..presses::BA3_AFTER_STANDARD_DEFENSE_PROTOCOL_1507808 };
static BREAKTHROUGH_INFERNO_MODE: Action = Action {
    name: named("Breakthrough").note("Inferno Mode"),
    plays: &[play(M1507, "1507804 AM_AttackNormalSP_4")],
    after: &[&BA3_INFERNO_MODE, &BA3_FOLLOW_UP_INFERNO_MODE, &DC_INFERNO_MODE],
    holds: &[&INFERNO_MODE],
    ..HELD_LONG
};
static BA4_INFERNO_MODE: Action =
    Action { name: named("Routine Negotiation").stage(4).note("Inferno Mode"), ..presses::BA5_1507807 };

const fn spends(hit: i32, blaze: &'static [(Kind, f64)]) -> Bullet {
    Bullet { at: At::Hit(hit), gives: blaze, ..BULLET }
}
static DAYBREAK: Action = Action { bullets: &[spends(2, &[(Forte2, -10.0)])], ..presses::DAYBREAK };
static DAWNING: Action =
    Action { bullets: &[spends(1, &[(Forte2, -10.0)]), spends(3, &[(Forte2, -10.0)])], ..presses::DAWNING };
static LIGHTSMASH: Action =
    Action { bullets: &[spends(1, &[(Forte2, -10.0)]), spends(3, &[(Forte2, -10.0)])], ..presses::LIGHTSMASH };
static NIGHTFALL: Action = Action {
    bullets: &[
        spends(1, &[(Forte2, -5.0)]),
        spends(3, &[(Forte2, -5.0)]),
        spends(5, &[(Forte2, -10.0)]),
        spends(9, &[(Forte2, -20.0)]),
    ],
    input_priority: 12,
    ..presses::NIGHTFALL
};
static DAYBREAK_TAP: Action =
    Action { form_of: Some(&DAYBREAK), bullets: DAYBREAK.bullets, ..presses::DAYBREAK_1507401 };
static NIGHTFALL_HOLD: Action =
    Action { form_of: Some(&NIGHTFALL), bullets: NIGHTFALL.bullets, ..presses::NIGHTFALL_1507402 };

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
    casts: &[(Forte2, 50.0)],
    effect: Effect {
        at_cast: &[
            Change { gives: &[own(&INFERNO_MODE), team(&BLAZE).n(50)], ..CHANGE },
            Change { at: 110, gives: &[own(&LAST_STAND_LOCKED)], ..CHANGE },
        ],
        ..BUFF
    },
    ..presses::REKINDLE
};
static THE_LAST_STAND: Action = Action {
    effect: Effect {
        on_end: Some(|f| {
            let over = (f.team_stacks(&BLAZE) - 100).max(0);
            f.remove_on(f.team(), &BLAZE, over);
            f.gain(&[(Forte2, -over as f64)]);
        }),
        ..BUFF
    },
    ..presses::THE_LAST_STAND
};
static BEACON_FOR_THE_FUTURE: Action = Action {
    name: named("Beacon For the Future"),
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
        if f.team_stacks(&BLAZE) < 30 {
            f.revoke(&LAST_STAND_LOCKED);
        }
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

static S3: Effect = pieces::S3;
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
static CLOCK_OUT_REFILL: Effect = Effect { rows: rows(&[buff(150723611)]), ..BUFF };
static S6: Effect = Effect {
    name: "Zani S6: First Things First? Clock Out!",
    rows: rows(&[buff(150723601), buff(150723614)]),
    stats: &[B1507.line(150723601)],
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
                rotation![
                    IMMEDIATE_EXECUTION,
                    STANDARD_DEFENSE_PROTOCOL,
                    BA3_FOLLOW_UP,
                    RESTLESS_WATCH_SKILL,
                    CAPITANEUS
                ],
                rotation![REKINDLE],
                vec![slashes.clone(); more + 1].concat(),
                rotation![THE_LAST_STAND, DODGE, STANDARD_DEFENSE_PROTOCOL, BEACON_FOR_THE_FUTURE],
            ]
            .concat(),
            [
                rotation![START, BA2.insta(), STANDARD_DEFENSE_PROTOCOL, BA3_FOLLOW_UP.insta(), SWAP],
                rotation![IMMEDIATE_EXECUTION.previsit(), RESTLESS_WATCH_SKILL, REKINDLE],
                first,
                slashes.clone(),
                rotation![BEACON_FOR_THE_FUTURE, SWAP_IN, BA2_INFERNO_MODE],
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
