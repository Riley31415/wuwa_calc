use crate::buffs::B1108;
use crate::cooldowns::K1108;
use crate::echoes::lahairoi::{QUIET_SNOWFALL, VOIDBORNE_CONSTRUCT, VOIDBORNE_CONSTRUCT_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::FEATHER_EDGE;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::FROSTBURN;

const PRESENT: Action = Action { holds: &[&PRESENT_SELF], ..ACTION };
const PRESENT_BASIC: Action = Action { input_priority: 1, ..PRESENT };
const FORECLAIMED: Action = Action { holds: &[&FORECLAIMED_SELF], ..ACTION };
const FORECLAIMED_BASIC: Action = Action { input_priority: 1, ..FORECLAIMED };

static GLACIO_BITE: Effect = Effect {
    name: "Glacio Bite",
    rows: rows(&[buff(1108101001), buff(1108101002), buff(1108101003)]),
    max_stacks: 10,
    ..BUFF
};
const LAYS_CHAFE: Bullet = Bullet { at_hit: &[Change { gives: &[enemy(&CHAFE)], ..CHANGE }], ..BULLET };
fn frostbind(f: &mut Fight) {
    if f.enemy_stacks(&GLACIO_BITE) >= 10 {
        f.consume(&GLACIO_BITE, 10);
    }
}

static PRESENT_SELF: Effect = Effect {
    name: "Hiyuki: Present Self",
    rows: rows(&[buff(1108101200)]),
    lost_with_it: &[&INWARD_VISION_READY],
    ..BUFF
};
static FORECLAIMED_SELF: Effect =
    Effect { name: "Hiyuki: Foreclaimed Self", rows: rows(&[buff(1108201001)]), lost_with_it: &[&IAI_STANCE], ..BUFF };
static INWARD_VISION_READY: Effect =
    Effect { name: "Hiyuki: Inward Vision Ready", rows: rows(&[buff(1108203002)]), ..BUFF };
static IAI_STANCE: Effect = Effect {
    name: "Hiyuki: Iai Stance",
    rows: rows(&[buff(1108101207), buff(1108101901)]),
    lost_on_swap: true,
    lost_at_end: Trigger::All(&[Trigger::Action(&[&IAI]), Trigger::If(|f| f.forte(2) < 100.0)]),
    ..BUFF
};

static BA1: Action = Action {
    plays: &[play(M1108, "1108001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&FORECLAIMED_SELF],
    input_priority: 0,
    ..PRESENT_BASIC
};
static BA2: Action = Action { plays: &[play(M1108, "1108002 AM_Attack02")], after: &[&BA1], ..PRESENT_BASIC };
static BA2_SWAP_IN: Action =
    Action { cast_position: Grounded, lacks: &[&FORECLAIMED_SELF], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    plays: &[play(M1108, "1108003 AM_Attack03")],
    after: &[&BA2, &DC, &PRESENT_SELF_SKILL, &INTRO, &TUNE_BREAK],
    bullets: &[Bullet { at: At::Hit(6), ..LAYS_CHAFE }],
    ..PRESENT_BASIC
};
static MA: Action = Action {
    plays: &[play(M1108, "1108006 AM_AirAttack_End_Common")],
    cast_position: Midair,
    lacks: &[&FORECLAIMED_SELF],
    end_position: Grounded,
    input_priority: 0,
    ..PRESENT_BASIC
};
static MA_SWAP_IN: Action = Action {
    cast_position: Midair,
    holds: &[&PRESENT_SELF],
    lacks: &[&FORECLAIMED_SELF],
    ..on_input(&MA, Input::SwapIn)
};
static DC: Action = Action { plays: &[play(M1108, "1108007 AM_Attack02_LimitDodge")], ..PRESENT };
static FROST_SPLINTER_PRESENT_SELF: Action = Action {
    plays: &[play(M1108, "1108005 AM_Attack04Pro")],
    cast_position: Grounded,
    needs: &[Need::Least(Forte1, 300.0)],
    casts: &[(Forte1, -300.0)],
    bullets: &[Bullet {
        at: At::Hit(3),
        at_hit: &[Change { gives: &[enemy(&CHAFE), own(&INWARD_VISION_READY)], ..CHANGE }],
        ..BULLET
    }],
    ..PRESENT
};

static FORECLAIMED_SELF1: Action = Action {
    plays: &[play(M1108, "1108101 AM_AttackBurst01")],
    cast_position: Grounded,
    lacks: &[&IAI_STANCE],
    input_priority: 0,
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change {
            when: Trigger::Held(&SPRINGLESS_1),
            takes: &[own(&SPRINGLESS_1)],
            gives: &[enemy(&CHAFE)],
            ..CHANGE
        }],
        ..BULLET
    }],
    ..FORECLAIMED_BASIC
};
static FORECLAIMED_SELF2: Action = Action {
    plays: &[play(M1108, "1108102 AM_AttackBurst02")],
    after: &[&FORECLAIMED_SELF1, &FORECLAIMED_SELF_HA, &FORECLAIMED_INTRO],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change {
            when: Trigger::Held(&SPRINGLESS_2),
            takes: &[own(&SPRINGLESS_2)],
            gives: &[enemy(&CHAFE)],
            ..CHANGE
        }],
        ..BULLET
    }],
    ..FORECLAIMED_BASIC
};
static FORECLAIMED_SELF2_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&FORECLAIMED_SELF], ..on_input(&FORECLAIMED_SELF2, Input::SwapIn) };
static FORECLAIMED_SELF3: Action = Action {
    plays: &[play(M1108, "1108103 AM_AttackBurst03")],
    after: &[&FORECLAIMED_SELF2, &FORECLAIMED_SELF_DC, &TUNE_BREAK],
    bullets: &[Bullet { at: At::Hit(5), ..LAYS_CHAFE }],
    ..FORECLAIMED_BASIC
};
static FORECLAIMED_SELF4: Action = Action {
    plays: &[play(M1108, "1108104 AM_AttackBurst04")],
    after: &[&FORECLAIMED_SELF3],
    bullets: &[Bullet { at: At::Hit(5), ..LAYS_CHAFE }],
    ..FORECLAIMED_BASIC
};
static FORECLAIMED_SELF5: Action = Action {
    plays: &[play(M1108, "1108105 AM_AttackBurst05")],
    after: &[&FORECLAIMED_SELF4],
    bullets: &[Bullet { at: At::Hit(1), ..LAYS_CHAFE }],
    ..FORECLAIMED_BASIC
};
static FORECLAIMED_SELF_DC: Action =
    Action { plays: &[play(M1108, "1108109 AM_AttackBurst02_LimitDodge")], ..FORECLAIMED };
static FORECLAIMED_SELF_MA1: Action = Action {
    plays: &[play(M1108, "1108141 AM_AirAttack_Burst01")],
    cast_position: Midair,
    lacks: &[&IAI_STANCE],
    input_priority: 0,
    ..FORECLAIMED_BASIC
};
static FORECLAIMED_SELF_MA1_SWAP_IN: Action = Action {
    cast_position: Midair,
    holds: &[&FORECLAIMED_SELF],
    lacks: &[&IAI_STANCE],
    ..on_input(&FORECLAIMED_SELF_MA1, Input::SwapIn)
};
static FORECLAIMED_SELF_MA2: Action = Action {
    plays: &[play(M1108, "1108142 AM_AirAttack_Burst02")],
    after: &[&FORECLAIMED_SELF_MA1],
    cast_position: Midair,
    bullets: &[Bullet { at: At::Hit(4), ..LAYS_CHAFE }],
    ..FORECLAIMED_BASIC
};
static FORECLAIMED_SELF_PLUNGE: Action = Action {
    plays: &[play(M1108, "1108143 AM_AirAttack_End midair")],
    after: &[&FORECLAIMED_SELF_MA2],
    cast_position: Midair,
    end_position: Grounded,
    bullets: &[Bullet { at: At::Hit(1), ..LAYS_CHAFE }],
    ..FORECLAIMED_BASIC
};
static FORECLAIMED_SELF_PLUNGE_HOLD: Action = Action {
    input_priority: 1,
    cast_position: Midair,
    holds: &[&FORECLAIMED_SELF],
    ..on_input(&FORECLAIMED_SELF_PLUNGE, Input::BasicHold)
};
static FORECLAIMED_SELF_HA: Action = Action { plays: &[play(M1108, "1108106 AM_AttackBurst06_End")], ..FORECLAIMED };
const BITTERFROST_FORECLAIMED_SELF_DEF: Action = Action {
    plays: &[play(M1108, "1108107 AM_AttackBurst06Pro")],
    cast_position: Grounded,
    end_position: Grounded,
    input_priority: 2,
    needs: &[Need::Least(Forte3, 3.0)],
    casts: &[(Forte3, -3.0)],
    bullets: &[Bullet { at: At::Hit(9), ..LAYS_CHAFE }],
    effect: Effect { at_cast: &[Change { gives: &[own(&SNOWFORGED_BLADE)], ..CHANGE }], ..BUFF },
    ..FORECLAIMED
};
static BITTERFROST: Action = BITTERFROST_FORECLAIMED_SELF_DEF;
static BITTERFROST_FORECLAIMED_SELF: Action = Action {
    plays: &[
        play(M1108, "1108107 AM_AttackBurst06Pro_Air_Start midair"),
        play(M1108, "1108107 AM_AttackBurst06Pro_Air_Loop midair"),
        play(M1108, "1108107 AM_AttackBurst06Pro_Air_End midair"),
        play(M1108, "1108107 AM_AttackBurst06Pro midair"),
    ],
    cast_position: Midair,
    form_of: Some(&BITTERFROST),
    ..BITTERFROST_FORECLAIMED_SELF_DEF
};

static PRESENT_SELF_SKILL: Action = Action {
    plays: &[play(M1108, "1108011 AM_Skill01")],
    effect: Effect { at_cast: &[Change { gives: &[own(&FROSTBLIGHT_ENHANCED)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..PRESENT
};
static FORECLAIMED_SKILL_COOLDOWN: Cooldown = K1108.cooldown(1108111);
const FORECLAIMED_SKILL: Action =
    Action { holds: &[&FORECLAIMED_SELF], shared_cooldown: Some(&FORECLAIMED_SKILL_COOLDOWN), ..ACTION };
static JADE_CLEAVE: Action =
    Action { plays: &[play(M1108, "1108111 AM_SkillBurst01")], cast_position: Grounded, ..FORECLAIMED_SKILL };
static PETALFALL: Action = Action {
    plays: &[play(M1108, "1108112 AM_SkillBurst02_Start"), play(M1108, "1108112 AM_SkillBurst02_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..FORECLAIMED_SKILL
};

static INWARD_VISION: Action = Action {
    plays: &[play(M1108, "1108031 AM_Burst01")],
    holds: &[&INWARD_VISION_READY],
    empties: &[Forte2, Forte3],
    casts: &[(Forte2, 50.0)],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { gives: &[enemy(&CHAFE).n(4)], ..CHANGE }],
        on_hit: Some(frostbind),
        ..BULLET
    }],
    effect: Effect {
        at_cast: &[Change {
            takes: &[own(&PRESENT_SELF)],
            gives: &[own(&FROSTHARDEN_IAI).n(3), own(&FORECLAIMED_SELF)],
            ..CHANGE
        }],
        ..BUFF
    },
    cast_position: Grounded,
    ..ACTION
};
const BLADE_LIBERATION_DEF: Action = Action {
    plays: &[play(M1108, "1108131 AM_Burst02 2fca1ea3=0")],
    cast_position: Grounded,
    holds: &[&FORECLAIMED_SELF],
    shared_cooldown: Some(&BLADE_LIBERATION_COOLDOWN),
    empties: &[Forte1, Forte2, Forte3],
    effect: Effect {
        at_cast: &[Change { takes: &[own(&FORECLAIMED_SELF)], gives: &[own(&PRESENT_SELF)], ..CHANGE }],
        ..BUFF
    },
    input_priority: 1,
    ..ACTION
};
static BLADE_LIBERATION_COOLDOWN: Cooldown = K1108.cooldown(1108131);
static BLADE_LIBERATION: Action = Action { input: Input::Liberation, ..BLADE_LIBERATION_DEF };
static BLADE_LIBERATION_HOLD: Action = Action { input: Input::LiberationHold, ..BLADE_LIBERATION_DEF };

const FROSTEDGE_DEF: Action = Action {
    plays: &[play(M1108, "1108201 AM_SkillQte")],
    bullets: &[Bullet { at: At::Hit(1), ..LAYS_CHAFE }],
    effect: Effect { at_cast: &[Change { takes: &[team(&SNOWLIGHT_BLESSING)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static INTRO: Action = Action { name: noted("Present Self"), lacks: &[&FORECLAIMED_SELF], ..FROSTEDGE_DEF };
static FORECLAIMED_INTRO: Action =
    Action { name: noted("Foreclaimed Self"), holds: &[&FORECLAIMED_SELF], casts: &[(Forte1, 0.0)], ..FROSTEDGE_DEF };
static OUTRO_SKILL: Action = Action {
    name: named("Snowlight Blessing"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte_team(&SNOWLIGHT_BLESSING)], ..CHANGE }], ..BUFF },
    ..ACTION
};

static IAI: Action = Action {
    node: Node::Forte,
    plays: &[play(M1108, "1108122 AM_AttackSp03")],
    input_priority: 1,
    after: &[&IAI_FLASH, &IAI_AIR_FLASH, &IAI],
    holds: &[&IAI_STANCE],
    needs: FULL_FROSTHEART,
    in_window: true,
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change {
            when: Trigger::Held(&FROSTHARDENED),
            takes: &[own(&FROSTHARDENED)],
            gives: &[enemy(&CHAFE).n(3)],
            ..CHANGE
        }],
        on_hit: Some(frostbind),
        ..BULLET
    }],
    ..ACTION
};
const FULL_FROSTHEART: &[Need] = &[Need::Least(Forte2, 100.0)];
const FLASH: Action = Action {
    name: named("Iai Stance"),
    input: Input::Dodge,
    chain_frame: Some(30),
    end_skill: Some(30),
    cast_priority: 6,
    anim_priority: &[(0, 9)],
    casts: &[(Stamina, -2000.0)],
    needs: FULL_FROSTHEART,
    after: &[
        &FORECLAIMED_SELF1,
        &FORECLAIMED_SELF2,
        &FORECLAIMED_SELF3,
        &FORECLAIMED_SELF4,
        &FORECLAIMED_SELF5,
        &FORECLAIMED_SELF_HA,
        &FORECLAIMED_SELF_MA1,
        &FORECLAIMED_SELF_MA2,
        &FORECLAIMED_SELF_PLUNGE,
        &FORECLAIMED_SELF_DC,
        &JADE_CLEAVE,
        &PETALFALL,
        &IAI,
        &INTRO,
        &FORECLAIMED_INTRO,
    ],
    effect: Effect { at_cast: &[Change { gives: &[own(&IAI_STANCE)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static IAI_FLASH: Action = Action { cast: Cast::GroundDodge, cast_position: Grounded, ..FLASH };
static IAI_AIR_FLASH: Action = Action { cast: Cast::AirDodge, cast_position: Midair, ..FLASH };
static IAI_HOLD: Action = Action {
    cast_position: Grounded,
    after: &[&JADE_CLEAVE, &PETALFALL],
    in_window: true,
    needs: FULL_FROSTHEART,
    ..on_input(&IAI_FLASH, Input::SkillHold)
};
static IAI_AIR_HOLD: Action = Action {
    cast_position: Midair,
    after: &[&JADE_CLEAVE, &PETALFALL],
    in_window: true,
    needs: FULL_FROSTHEART,
    ..on_input(&IAI_AIR_FLASH, Input::SkillHold)
};

static FINE_SNOW_BITE: Action = Action {
    name: named("Glacio Bite - Fine Snow"),
    element: GLACIO,
    kind: STATUS,
    subtype: GLACIO_CHAFE,
    scaling: Scaling::Dot,
    bullets: &[Bullet { mv: Some(10200.0), ..BULLET }],
    field: true,
    ..ACTION
};
static FROSTHARDEN_IAI: Effect = Effect {
    name: "Hiyuki: Frostharden Iai",
    rows: rows(&[buff(1108101701)]),
    max_stacks: 3,
    at_cast: &[Change {
        when: Trigger::Action(&[&IAI]),
        takes: &[own(&FROSTHARDEN_IAI).n(1)],
        gives: &[own(&FROSTHARDENED)],
        gains: &[(Forte3, 1.0)],
        ..CHANGE
    }],
    ..BUFF
};
static FROSTHARDENED: Effect = Effect { rows: rows(&[bullet(1108122001), bullet(1108124001)]), ..BUFF };
static SNOWFORGED_BLADE: Effect = Effect {
    name: "Hiyuki: Snowforged Blade",
    rows: rows(&[buff(1108101301), buff(1108101304)]),
    max_stacks: 3,
    stats: &[(MulMv, 80.0, ANY)],
    per_stack: true,
    when: Trigger::Any(&[
        Trigger::Action(&[&BLADE_LIBERATION_HOLD]),
        Trigger::All(&[Trigger::Action(&[&BLADE_LIBERATION]), Trigger::Stacks(3)]),
    ]),
    lost_at_end: Trigger::Any(&[
        Trigger::Action(&[&BLADE_LIBERATION_HOLD]),
        Trigger::All(&[Trigger::Action(&[&BLADE_LIBERATION]), Trigger::Stacks(3)]),
    ]),
    ..BUFF
};
static FROSTBLIGHT_ENHANCED: Effect = Effect {
    name: "Hiyuki: Frostblight (Stage 3)",
    rows: rows(&[buff(1108501901)]),
    lost_on_swap: true,
    at_cast: &[Change {
        when: Trigger::Action(&[&BA3]),
        takes: &[own(&FROSTBLIGHT_ENHANCED)],
        gains: &[(Forte1, 100.0)],
        ..CHANGE
    }],
    ..BUFF
};

// Its stacks are a bit set: one bit for each slot that has paid, the fourth for S3's free one.
static SNOW_RUST: Effect = Effect {
    name: "Hiyuki: Snow Rust",
    rows: rows(&[buff(1108501104), buff(1108501131), buff(1108501820), buff(1108501122), buff(1108501142)]),
    shows: Shows::Bits(3),
    max_stacks: 0b1111,
    every_hit: Some(|f| {
        if f.active != f.who || snow_rust(f.stacks) < 2 {
            return;
        }
        let laid = if f.is_held(&S6) { f.applied(&CHAFE) } else { f.applied_by(&CHAFE, f.who) };
        for _ in 0..laid {
            f.queue(&FINE_SNOW_BITE);
        }
    }),
    pays: &[
        Pay { stats: &[B1108.line(1108501131)], ..PAY },
        Pay {
            when: Trigger::All(&[Trigger::Held(&S6), Trigger::If(|f| snow_rust(f.stacks) >= 2)]),
            stats: &[B1108.line(1108501820)],
            by: Some(&S6),
            ..PAY
        },
        Pay {
            when: Trigger::All(&[Trigger::Held(&S3), Trigger::Action(&[&FINE_SNOW_BITE])]),
            stats: &[(MulMv, 488.0, ANY)],
            by: Some(&S3),
            ..PAY
        },
        Pay { when: B1108.works(1108501122), stats: &[(Amp, B1108.line(1108501122).1, GLACIO_CHAFE)], ..PAY },
        Pay {
            when: Trigger::All(&[B1108.works(1108501142), Trigger::If(|f| snow_rust(f.stacks) >= 3)]),
            stats: &[(Amp, B1108.line(1108501142).1, GLACIO_CHAFE)],
            ..PAY
        },
    ],
    ..BUFF
};
fn snow_rust(slots: i32) -> u32 {
    slots.count_ones().min(3)
}
static SNOWLIGHT_BLESSING: Effect = Effect {
    name: "Hiyuki: Outro",
    when: Trigger::All(&[Trigger::Not(&Trigger::Held(&HIYUKI_RESONATOR.effect)), Trigger::Enemy(&GLACIO_BITE)]),
    ..B1108.buff(2002204703)
};

static INHERENT_1: Effect = Effect {
    name: "Inherent: Fine Snow",
    rows: rows(&[buff(1108501101), buff(1108501103), buff(1108501811)]),
    every_hit: Some(|f| {
        for i in 0..f.team() {
            let paid = f.applied_by(&CHAFE, i) > 0 || f.applied_by(&HAVOC_BANE, i) > 0;
            if paid && f.stacks_of(&SNOW_RUST) & 1 << i == 0 {
                f.apply(&SNOW_RUST, 1 << i);
            }
        }
        if f.is_held(&S6) && snow_rust(f.stacks_of(&SNOW_RUST)) >= 3 {
            f.apply_on(f.enemy(), &NIGHT_WITHOUT_END, 1);
        }
    }),
    ..PIECE
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Ephemeral Realm",
    rows: rows(&[buff(1108501201)]),
    at_start: &[Change { gives: &[own(&SNOWFORGED_BLADE)], ..CHANGE }],
    ..PIECE
};

static SPRINGLESS_1: Effect =
    Effect { name: "Hiyuki S1: Springless (Stage 1)", rows: rows(&[buff(1108501301)]), ..BUFF };
static SPRINGLESS_2: Effect =
    Effect { name: "Hiyuki S1: Springless (Stage 2)", rows: rows(&[buff(1108501302)]), ..BUFF };
static S1: Effect = Effect {
    name: "Hiyuki S1: Springless",
    rows: rows(&[sequence(1), buff(1108501309)]),
    when: Trigger::Action(&[
        &FORECLAIMED_SELF1,
        &FORECLAIMED_SELF2,
        &FORECLAIMED_SELF3,
        &FORECLAIMED_SELF4,
        &FORECLAIMED_SELF5,
        &FORECLAIMED_SELF_HA,
        &FORECLAIMED_SELF_MA1,
        &FORECLAIMED_SELF_MA2,
        &FORECLAIMED_SELF_PLUNGE,
        &FORECLAIMED_SELF_DC,
    ]),
    at_cast: &[Change {
        when: Trigger::Action(&[&INWARD_VISION]),
        gives: &[own(&SPRINGLESS_1), own(&SPRINGLESS_2)],
        ..CHANGE
    }],
    ..B1108.buff(sequence(1)).worn()
};
const FORECLAIMED_SKILLS: Trigger = Trigger::Action(&[&JADE_CLEAVE, &PETALFALL]);
static FROSTHEART_SURGE: Effect = Effect {
    name: "Hiyuki S2: To Burn Cold in Silence",
    rows: rows(&[buff(1108501405), buff(1108501406)]),
    max_stacks: 2,
    at_cast: &[Change {
        when: FORECLAIMED_SKILLS,
        takes: &[own(&FROSTHEART_SURGE).n(1)],
        gains: &[(Forte2, 50.0)],
        ..CHANGE
    }],
    ..BUFF
};
static S2: Effect = Effect {
    name: "Hiyuki S2: To Burn Cold in Silence",
    rows: rows(&[sequence(2), buff(1108501401)]),
    at_start: &[Change { gives: &[own(&SNOWFORGED_BLADE).n(3), own(&FROSTHEART_SURGE).n(2)], ..CHANGE }],
    when: Trigger::Action(&[&IAI]),
    ..B1108.buff(sequence(2)).worn()
};
static S3: Effect = Effect {
    name: "Hiyuki S3: No Self, No Bound",
    rows: rows(&[sequence(3), buff(1108501501)]),
    at_start: &[Change { gives: &[own(&SNOW_RUST).n(0b1000)], ..CHANGE }],
    when: Trigger::Action(&[&FROST_SPLINTER_PRESENT_SELF, &BITTERFROST]),
    ..B1108.buff(sequence(3)).worn()
};
const ANY_SKILL: Trigger = Trigger::Action(&[&PRESENT_SELF_SKILL, &JADE_CLEAVE, &PETALFALL]);
static LIKE_REEDS_ON_TIDES: Effect = Effect { name: "Hiyuki S4: Like Reeds on Tides", ..B1108.buff(1108501603) };
static S4: Effect = Effect {
    name: "Hiyuki S4: Like Reeds on Tides",
    rows: rows(&[buff(1108501601), buff(1108501610)]),
    at_cast: &[Change { when: ANY_SKILL, gives: &[team(&LIKE_REEDS_ON_TIDES), own(&HEALS)], ..CHANGE }],
    ..PIECE
};
static S5: Effect =
    Effect { name: "Hiyuki S5: Vessel of Thousand Wishes", when: ANY_SKILL, ..B1108.buff(sequence(5)).worn() };
static S6: Effect = Effect {
    name: "Hiyuki S6: Into a Night Without End",
    when: Trigger::Action(&[&INWARD_VISION, &BLADE_LIBERATION, &BLADE_LIBERATION_HOLD]),
    ..B1108.buff(1108501830).worn()
};
static NIGHT_WITHOUT_END: Effect = Effect {
    name: "Hiyuki S6: Into a Night Without End (Glacio Bite)",
    rows: rows(&[buff(1108501811)]),
    stats: &[(UniqueAmp1, 25.0, GLACIO_CHAFE)],
    ..BUFF
};

pub static HIYUKI_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Hiyuki",
        at_start: &[Change { gives: &[own(&PRESENT_SELF)], ..CHANGE }],
        on_cast: Some(|f| {
            if let Some(last) = f.me().last_press
                && (f.after(&FORECLAIMED_SELF_MA1) || f.after(&FORECLAIMED_SELF_MA2))
                && !f.runs_any(&[
                    &IAI,
                    &IAI_FLASH,
                    &IAI_AIR_FLASH,
                    &FORECLAIMED_SELF_MA1,
                    &FORECLAIMED_SELF_MA2,
                    &FORECLAIMED_SELF_PLUNGE,
                ])
            {
                f.chain_as(last);
            }
        }),
        every_hit: Some(|f| {
            let laid = f.applied(&CHAFE);
            if laid == 0 {
                return;
            }
            f.revoke_on(f.enemy(), &CHAFE);
            f.apply_on(f.enemy(), &GLACIO_BITE, laid);
            let k = f.enemy_max(&CHAFE) as usize - 1;
            let applier = f.active;
            let own = f.members[applier].resonator.chafe.filter(|_| f.on_field == Some(applier));
            for _ in 0..laid {
                f.queue_on(applier, own.map_or(CHAFE_RUNGS[k], |own| &own[k]));
            }
        }),
        ..PIECE
    },
    max_forte: Some([300.0, 300.0, 3.0]),
    ..resonator!(1108, "Hiyuki")
};

pub static HIYUKI: Loadout = Loadout {
    id: 11081,
    resonator: &HIYUKI_RESONATOR,
    weapons: &[&FROSTBURN, &EMERALD_OF_GENESIS, &FEATHER_EDGE],
    sets: &[five(&VOIDBORNE_CONSTRUCT_MAINSLOT, &QUIET_SNOWFALL)],
    mainstats: || main_options(&[Main::CR4, Main::ATK4, Main::CD4, Main::ATK3, Main::Glacio3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::Liberation, Sub::AtkPct, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Liberation, Sub::AtkPct, Sub::FlatAtk, Sub::Skill, Sub::Basic])
    },
    rotations: |sequence| {
        let foreclaim = rotation![
            BA3,
            FROST_SPLINTER_PRESENT_SELF,
            INWARD_VISION,
            FORECLAIMED_SELF_HA,
            FORECLAIMED_SELF2,
            FORECLAIMED_SELF3,
            FORECLAIMED_SELF_HA,
            FORECLAIMED_SELF2,
            FORECLAIMED_SELF3.commit(0),
            DODGE,
            IAI.commit(0),
            JUMP,
            PETALFALL.commit(0),
            DODGE,
            IAI.commit(0),
            JUMP,
            PETALFALL.commit(0),
            DODGE,
        ];
        // 4 iai:
        // FORECLAIMED_SELF_HA, FORECLAIMED_SELF2, FORECLAIMED_SELF3, FORECLAIMED_SELF_HA, FORECLAIMED_SELF2, FORECLAIMED_SELF3, FORECLAIMED_SELF_HA, FORECLAIMED_SELF2, FORECLAIMED_SELF3.commit(0), DODGE, IAI.commit(0), JUMP,
        // PETALFALL.commit(0), DODGE, IAI, IAI.commit(0), JUMP, PETALFALL.commit(0), DODGE, IAI,
        let finish = rotation![IAI.commit(0), DODGE, BITTERFROST, VOIDBORNE_CONSTRUCT];
        let last = [foreclaim.clone(), finish.clone()].concat();
        let visit = if sequence < 2 { last.clone() } else { [foreclaim, rotation![IAI], finish].concat() };
        let swap_in = rotation![BA2, BA3.hit(1), PRESENT_SELF_SKILL];
        vec![
            [
                [rotation![SWAP_IN_OPENER], swap_in.clone(), visit.clone()].concat(),
                rotation![BLADE_LIBERATION, OUTRO_SKILL, INTRO.first_intro()],
                visit,
                rotation![BLADE_LIBERATION, PRESENT_SELF_SKILL.insta(), OUTRO_SKILL, SWAP_IN],
                [swap_in, rotation![INTRO], last].concat(),
                rotation![BLADE_LIBERATION_HOLD, PRESENT_SELF_SKILL.insta(), OUTRO_SKILL],
            ]
            .concat(),
        ]
    },
    ..LOADOUT
};
