use crate::echoes::lahairoi::{QUIET_SNOWFALL, VOIDBORNE_CONSTRUCT, VOIDBORNE_CONSTRUCT_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::FEATHER_EDGE;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::FROSTBURN;

const HIYUKI_ACTION: Action = Action { element: GLACIO, scaling: Scaling::Atk, ..ACTION };
const PRESENT: Action = Action { holds: &[&PRESENT_SELF], ..HIYUKI_ACTION };
const PRESENT_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..PRESENT };
const FORECLAIMED: Action = Action { kind: Some(LIBERATION), holds: &[&FORECLAIMED_SELF], ..HIYUKI_ACTION };
const FORECLAIMED_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..FORECLAIMED };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static GLACIO_BITE: Gear = Gear { name: "Glacio Bite", max_stacks: 10, ..BUFF };
const LAYS_CHAFE: Bullet = Bullet { at_hit: &[Change { gives: &[enemy(&CHAFE)], ..CHANGE }], ..BULLET };
fn frostbind(f: &mut Fight) {
    if f.enemy_stacks(&GLACIO_BITE) >= 10 {
        f.consume(&GLACIO_BITE, 10);
    }
}

static PRESENT_SELF: Gear = Gear { name: "Hiyuki: Present Self", lost_with_it: &[&INWARD_VISION_READY], ..BUFF };
static FORECLAIMED_SELF: Gear = Gear { name: "Hiyuki: Foreclaimed Self", lost_with_it: &[&IAI_STANCE], ..BUFF };
static INWARD_VISION_READY: Gear = Gear { name: "Hiyuki: Inward Vision Ready", ..BUFF };
static IAI_STANCE: Gear = Gear {
    name: "Hiyuki: Iai Stance",
    lost_on_swap: true,
    lost_after: Some(Trigger::All(&[Trigger::Action(&[&IAI]), Trigger::If(|f| f.forte(2) < 100.0)])),
    ..BUFF
};
static IAI_PLAYING: Gear = Gear { lost_after: Some(Trigger::Action(&[&IAI])), ..BUFF };

static BA1: Action = Action {
    label: "Present Self 1",
    plays: &[play(M1108, "1108001 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: &[&FORECLAIMED_SELF],
    input_priority: None,
    ..PRESENT_BASIC
};
static BA2: Action =
    Action { label: "Present Self 2", plays: &[play(M1108, "1108002 AM_Attack02")], after: &[&BA1], ..PRESENT_BASIC };
static BA2_SWAP_IN: Action =
    Action { cast_position: GROUNDED, lacks: &[&FORECLAIMED_SELF], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Present Self 3",
    plays: &[play(M1108, "1108003 AM_Attack03")],
    after: &[&BA2, &DC, &FROSTBLIGHT, &INTRO, &TUNE_BREAK],
    bullets: &[Bullet { at: At::Hit(6), ..LAYS_CHAFE }],
    ..PRESENT_BASIC
};
static MA: Action = Action {
    label: "Present Self Plunge",
    plays: &[play(M1108, "1108006 AM_AirAttack_End_Common")],
    cast_position: MIDAIR,
    lacks: &[&FORECLAIMED_SELF],
    end_position: GROUNDED,
    input_priority: None,
    ..PRESENT_BASIC
};
static MA_SWAP_IN: Action = Action {
    cast_position: MIDAIR,
    holds: &[&PRESENT_SELF],
    lacks: &[&FORECLAIMED_SELF],
    ..on_input(&MA, Input::SwapIn)
};
static DC: Action = Action {
    label: "Present Self 2",
    cast: Cast::DodgeCounter,
    plays: &[play(M1108, "1108007 AM_Attack02_LimitDodge")],
    ..PRESENT
};
static FROST_SPLINTER: Action = Action {
    label: "Frost Splinter: Present Self",
    cast: Cast::Heavy,
    kind: Some(LIBERATION),
    plays: &[play(M1108, "1108005 AM_Attack04Pro")],
    needs: &[Need::Least(Bar::Forte1, 300.0)],
    casts: &[(Kind::Forte1, -300.0)],
    bullets: &[Bullet {
        at: At::Hit(3),
        at_hit: &[Change { gives: &[enemy(&CHAFE), own(&INWARD_VISION_READY)], ..CHANGE }],
        ..BULLET
    }],
    ..PRESENT
};

static UBA1: Action = Action {
    label: "Foreclaimed Self 1",
    plays: &[play(M1108, "1108101 AM_AttackBurst01")],
    cast_position: GROUNDED,
    lacks: &[&IAI_STANCE],
    input_priority: None,
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { when: Trigger::Held(&SPRINGLESS_1), gives: &[enemy(&CHAFE)], ..CHANGE }],
        ..BULLET
    }],
    ..FORECLAIMED_BASIC
};
static UBA2: Action = Action {
    label: "Foreclaimed Self 2",
    plays: &[play(M1108, "1108102 AM_AttackBurst02")],
    after: &[&UBA1, &UHA, &FORECLAIMED_INTRO],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { when: Trigger::Held(&SPRINGLESS_2), gives: &[enemy(&CHAFE)], ..CHANGE }],
        ..BULLET
    }],
    ..FORECLAIMED_BASIC
};
static UBA2_SWAP_IN: Action =
    Action { cast_position: GROUNDED, holds: &[&FORECLAIMED_SELF], ..on_input(&UBA2, Input::SwapIn) };
static UBA3: Action = Action {
    label: "Foreclaimed Self 3",
    plays: &[play(M1108, "1108103 AM_AttackBurst03")],
    after: &[&UBA2, &UDC, &TUNE_BREAK],
    bullets: &[Bullet { at: At::Hit(5), ..LAYS_CHAFE }],
    ..FORECLAIMED_BASIC
};
static UBA4: Action = Action {
    label: "Foreclaimed Self 4",
    plays: &[play(M1108, "1108104 AM_AttackBurst04")],
    after: &[&UBA3],
    bullets: &[Bullet { at: At::Hit(5), ..LAYS_CHAFE }],
    ..FORECLAIMED_BASIC
};
static UBA5: Action = Action {
    label: "Foreclaimed Self 5",
    plays: &[play(M1108, "1108105 AM_AttackBurst05")],
    after: &[&UBA4],
    bullets: &[Bullet { at: At::Hit(1), ..LAYS_CHAFE }],
    ..FORECLAIMED_BASIC
};
static UDC: Action = Action {
    label: "Foreclaimed Self 2",
    cast: Cast::DodgeCounter,
    plays: &[play(M1108, "1108109 AM_AttackBurst02_LimitDodge")],
    ..FORECLAIMED
};
static UMA1: Action = Action {
    label: "Foreclaimed Self 1",
    plays: &[play(M1108, "1108141 AM_AirAttack_Burst01")],
    cast_position: MIDAIR,
    lacks: &[&IAI_STANCE],
    input_priority: None,
    ..FORECLAIMED_BASIC
};
static UMA1_SWAP_IN: Action = Action {
    cast_position: MIDAIR,
    holds: &[&FORECLAIMED_SELF],
    lacks: &[&IAI_STANCE],
    ..on_input(&UMA1, Input::SwapIn)
};
static UMA2: Action = Action {
    label: "Foreclaimed Self 2",
    plays: &[play(M1108, "1108142 AM_AirAttack_Burst02")],
    after: &[&UMA1],
    cast_position: MIDAIR,
    bullets: &[Bullet { at: At::Hit(4), ..LAYS_CHAFE }],
    ..FORECLAIMED_BASIC
};
static UMA3: Action = Action {
    label: "Foreclaimed Self 3",
    plays: &[play(M1108, "1108143 AM_AirAttack_End midair")],
    after: &[&UMA2],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    bullets: &[Bullet { at: At::Hit(1), ..LAYS_CHAFE }],
    ..FORECLAIMED_BASIC
};
static UMA3_HOLD: Action = Action {
    input_priority: Some(2),
    cast_position: MIDAIR,
    holds: &[&FORECLAIMED_SELF],
    ..on_input(&UMA3, Input::BasicHold)
};
static UHA: Action = Action {
    label: "Foreclaimed Self",
    cast: Cast::Heavy,
    plays: &[play(M1108, "1108106 AM_AttackBurst06_End")],
    ..FORECLAIMED
};
static BITTERFROST: Action = Action {
    label: "Bitterfrost: Foreclaimed Self",
    cast: Cast::Heavy,
    plays: &[play(M1108, "1108107 AM_AttackBurst06Pro")],
    end_position: GROUNDED,
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte3, 3.0)],
    casts: &[(Kind::Forte3, -3.0)],
    bullets: &[Bullet { at: At::Hit(9), ..LAYS_CHAFE }],
    gear: Gear { at_cast: &[Change { gives: &[own(&SNOWFORGED_BLADE)], ..CHANGE }], ..BUFF },
    ..FORECLAIMED
};

static FROSTBLIGHT: Action = Action {
    label: "Frostblight: Present Self",
    cast: Cast::Skill,
    plays: &[play(M1108, "1108011 AM_Skill01")],
    gear: Gear { at_cast: &[Change { gives: &[own(&FROSTBLIGHT_ENHANCED)], ..CHANGE }], ..BUFF },
    ..PRESENT
};
static FORECLAIMED_SKILL_COOLDOWN: Cooldown = Cooldown { frames: 60 * 12, charges: 2, ..COOLDOWN };
const FORECLAIMED_SKILL: Action = Action {
    cast: Cast::Skill,
    holds: &[&FORECLAIMED_SELF],
    shared_cooldown: Some(&FORECLAIMED_SKILL_COOLDOWN),
    ..HIYUKI_ACTION
};
static JADE_CLEAVE: Action = Action {
    label: "Frostblight: Jade Cleave",
    plays: &[play(M1108, "1108111 AM_SkillBurst01")],
    cast_position: GROUNDED,
    ..FORECLAIMED_SKILL
};
static PETALFALL: Action = Action {
    label: "Frostblight: Petalfall",
    plays: &[play(M1108, "1108112 AM_SkillBurst02_Start"), play(M1108, "1108112 AM_SkillBurst02_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..FORECLAIMED_SKILL
};

static INWARD_VISION: Action = Action {
    label: "Foreclaiming: Inward Vision",
    cast: Cast::Liberation,
    plays: &[play(M1108, "1108031 AM_Burst01")],
    holds: &[&INWARD_VISION_READY],
    empties: [false, true, true],
    casts: &[(Kind::Forte2, 50.0)],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { gives: &[enemy(&CHAFE).n(4)], ..CHANGE }],
        on_hit: Some(frostbind),
        ..BULLET
    }],
    gear: Gear {
        at_cast: &[Change {
            takes: &[own(&PRESENT_SELF)],
            gives: &[own(&FROSTHARDEN_IAI).n(3), own(&FORECLAIMED_SELF)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..HIYUKI_ACTION
};
const BLADE_LIBERATION_DEF: Action = Action {
    label: "Foreclaiming: Blade Liberation",
    cast: Cast::Liberation,
    plays: &[play(M1108, "1108131 AM_Burst02")],
    holds: &[&FORECLAIMED_SELF],
    shared_cooldown: Some(&BLADE_LIBERATION_COOLDOWN),
    empties: [true; 3],
    bullets: &[
        Bullet { at: At::Frame(216), mv: Some(19881.0), ..BULLET },
        Bullet { at: At::Frame(270), mv: Some(79524.0), ..BULLET },
    ],
    gear: Gear {
        at_cast: &[Change { takes: &[own(&FORECLAIMED_SELF)], gives: &[own(&PRESENT_SELF)], ..CHANGE }],
        ..BUFF
    },
    ..HIYUKI_ACTION
};
static BLADE_LIBERATION_COOLDOWN: Cooldown = Cooldown { frames: 60 * 25, ..COOLDOWN };
static BLADE_LIBERATION: Action = BLADE_LIBERATION_DEF;
static BLADE_LIBERATION_HOLD: Action = Action { input: Some(Input::LiberationHold), ..BLADE_LIBERATION_DEF };

const FROSTEDGE: Action = Action {
    cast: Cast::Intro,
    kind: Some(LIBERATION),
    plays: &[play(M1108, "1108201 AM_SkillQte")],
    bullets: &[Bullet { at: At::Hit(1), ..LAYS_CHAFE }],
    gear: Gear { at_cast: &[Change { takes: &[team(&SNOWLIGHT_BLESSING)], ..CHANGE }], ..BUFF },
    ..HIYUKI_ACTION
};
static INTRO: Action = Action { label: "Frostedge: Present Self", lacks: &[&FORECLAIMED_SELF], ..FROSTEDGE };
static FORECLAIMED_INTRO: Action = Action {
    label: "Frostedge: Foreclaimed Self",
    holds: &[&FORECLAIMED_SELF],
    casts: &[(Kind::Forte1, 0.0)],
    ..FROSTEDGE
};
static OUTRO_SKILL: Action = Action {
    label: "Snowlight Blessing",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[qte_team(&SNOWLIGHT_BLESSING)], ..CHANGE }], ..BUFF },
    ..HIYUKI_ACTION
};

static IAI: Action = Action {
    label: "Iai",
    cast: Cast::Basic,
    kind: Some(LIBERATION),
    node: Node::Forte,
    plays: &[play(M1108, "1108122 AM_AttackSp03")],
    input_priority: Some(1),
    after: &[&IAI_FLASH, &IAI_AIR_FLASH, &IAI],
    holds: &[&IAI_STANCE],
    lacks: &[&IAI_PLAYING],
    needs: FULL_FROSTHEART,
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { when: Trigger::Held(&FROSTHARDEN_IAI), gives: &[enemy(&CHAFE).n(3)], ..CHANGE }],
        on_hit: Some(frostbind),
        ..BULLET
    }],
    gear: Gear { at_cast: &[Change { gives: &[own(&IAI_PLAYING)], ..CHANGE }], ..BUFF },
    ..HIYUKI_ACTION
};
const FULL_FROSTHEART: &[Need] = &[Need::Least(Bar::Forte2, 100.0)];
const FLASH: Action = Action {
    label: "Iai Stance",
    end_skill: Some(30),
    cast_priority: Some(6),
    anim_priority: Some(&[(0, 9)]),
    casts: &[(Kind::Stamina, -2000.0)],
    needs: FULL_FROSTHEART,
    after: &[
        &UBA1,
        &UBA2,
        &UBA3,
        &UBA4,
        &UBA5,
        &UHA,
        &UMA1,
        &UMA2,
        &UMA3,
        &UDC,
        &JADE_CLEAVE,
        &PETALFALL,
        &IAI,
        &INTRO,
        &FORECLAIMED_INTRO,
    ],
    gear: Gear { at_cast: &[Change { gives: &[own(&IAI_STANCE)], ..CHANGE }], ..BUFF },
    ..HIYUKI_ACTION
};
static IAI_FLASH: Action = Action { cast: Cast::GroundDodge, cast_position: GROUNDED, ..FLASH };
static IAI_AIR_FLASH: Action = Action { cast: Cast::AirDodge, cast_position: MIDAIR, ..FLASH };
static IAI_HOLD: Action = Action {
    cast_position: GROUNDED,
    after: &[&JADE_CLEAVE, &PETALFALL],
    needs: FULL_FROSTHEART,
    ..on_input(&IAI_FLASH, Input::SkillHold)
};
static IAI_AIR_HOLD: Action = Action {
    cast_position: MIDAIR,
    after: &[&JADE_CLEAVE, &PETALFALL],
    needs: FULL_FROSTHEART,
    ..on_input(&IAI_AIR_FLASH, Input::SkillHold)
};

static FINE_SNOW_BITE: Action = Action {
    label: "Glacio Bite - Fine Snow",
    element: GLACIO,
    kind: Some(STATUS),
    subtype: GLACIO_CHAFE,
    scaling: Scaling::Dot,
    bullets: &[Bullet { mv: Some(10200.0), ..BULLET }],
    field: true,
    ..ACTION
};
static FROSTHARDEN_IAI: Gear = Gear {
    name: "Hiyuki: Frostharden Iai",
    max_stacks: 3,
    at_cast: &[Change {
        when: Trigger::Action(&[&IAI]),
        gains: Some(Gain { forte: [0.0, 0.0, 1.0], ..GAIN }),
        ..CHANGE
    }],
    at_end: &[Change { when: Trigger::Action(&[&IAI]), takes: &[own(&FROSTHARDEN_IAI).n(1)], ..CHANGE }],
    ..BUFF
};
static SNOWFORGED_BLADE: Gear = Gear {
    name: "Hiyuki: Snowforged Blade",
    max_stacks: 3,
    stats: &[(AddMv, 79524.0, ANY)],
    per_stack: true,
    when: Trigger::Any(&[
        Trigger::Bullet(&BLADE_LIBERATION_HOLD, -1),
        Trigger::All(&[Trigger::Bullet(&BLADE_LIBERATION, -1), Trigger::Stacks(3)]),
    ]),
    lost_after: Some(Trigger::Any(&[
        Trigger::Action(&[&BLADE_LIBERATION_HOLD]),
        Trigger::All(&[Trigger::Action(&[&BLADE_LIBERATION]), Trigger::Stacks(3)]),
    ])),
    ..BUFF
};
static FROSTBLIGHT_ENHANCED: Gear = Gear {
    name: "Hiyuki: Frostblight (Stage 3)",
    lost_on_swap: true,
    at_cast: &[Change {
        when: Trigger::Action(&[&BA3]),
        gains: Some(Gain { forte: [100.0, 0.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    lost_after: Some(Trigger::Action(&[&BA3])),
    ..BUFF
};

// Its stacks are a bit set: one bit for each slot that has paid, the fourth for S3's free one.
static SNOW_RUST: Gear = Gear {
    name: "Hiyuki: Snow Rust",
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
    apply: Some(|f, row| {
        let tier = snow_rust(f.stacks);
        row.add(CritDmg, 40.0, ANY);
        if f.is_held(&S6) && tier >= 2 {
            row.credit(&S6, |row| row.add(CritDmg, 40.0, ANY));
        }
        if f.is_held(&S3) && f.runs(&FINE_SNOW_BITE) {
            row.credit(&S3, |row| row.add(MulMv, 488.0, ANY));
        }
        if f.is_active() {
            row.add(Amp, if tier >= 3 { 60.0 } else { 30.0 }, GLACIO_CHAFE);
        }
    }),
    ..BUFF
};
fn snow_rust(slots: i32) -> u32 {
    slots.count_ones().min(3)
}
static SNOWLIGHT_BLESSING: Gear = Gear {
    name: "Hiyuki: Outro",
    duration: Duration::Frames(60 * 20),
    stats: &[(Amp, 20.0, GLACIO)],
    when: Trigger::All(&[Trigger::Not(&Trigger::Held(&HIYUKI_RESONATOR.gear)), Trigger::Enemy(&GLACIO_BITE)]),
    ..BUFF
};

static INHERENT_1: Gear = Gear {
    name: "Inherent: Fine Snow",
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
static INHERENT_2: Gear = Gear {
    name: "Inherent: Ephemeral Realm",
    at_start: &[Change { gives: &[own(&SNOWFORGED_BLADE)], ..CHANGE }],
    ..PIECE
};

static CONVERTED: Gear = Gear { max_stacks: i32::MAX / 2, ..BUFF };
fn turn_to_bite(f: &mut Fight, n: i32) {
    f.revoke_on(f.enemy(), &CHAFE);
    f.apply_on(f.enemy(), &GLACIO_BITE, n);
}
// Chafe laid as a press ends comes after her own conversion. The enemy holds this, so it runs last.
static LATE_BITE: Gear = Gear {
    on_end: Some(|f| {
        let late = f.enemy_stacks(&CHAFE);
        if late == 0 {
            return;
        }
        turn_to_bite(f, late);
        let rung = CHAFE_RUNGS[f.enemy_max(&CHAFE) as usize - 1];
        let hiyuki = f.member_of(&HIYUKI_RESONATOR);
        if f.on_field == Some(hiyuki) {
            for _ in 0..late {
                f.queue_on(hiyuki, rung);
            }
            if snow_rust(f.stacks_of(&SNOW_RUST)) >= 2 {
                for _ in 0..late {
                    f.queue_on(hiyuki, &FINE_SNOW_BITE);
                }
            }
            return;
        }
        let mut rest = late;
        for i in 0..f.team() {
            let n = rest.min(f.applied_by(&CHAFE, i) - f.stacks_on(i, &CONVERTED)).max(0);
            for _ in 0..n {
                f.queue_on(i, rung);
            }
            rest -= n;
        }
        for _ in 0..rest {
            f.queue_on(f.active, rung);
        }
    }),
    ..BUFF
};

static SPRINGLESS_1: Gear =
    Gear { name: "Hiyuki S1: Springless (Stage 1)", lost_after: Some(Trigger::Action(&[&UBA1])), ..BUFF };
static SPRINGLESS_2: Gear =
    Gear { name: "Hiyuki S1: Springless (Stage 2)", lost_after: Some(Trigger::Action(&[&UBA2])), ..BUFF };
static S1: Gear = Gear {
    name: "Hiyuki S1: Springless",
    stats: &[(MulMv, 120.0, ANY)],
    when: Trigger::Action(&[&UBA1, &UBA2, &UBA3, &UBA4, &UBA5, &UHA, &UMA1, &UMA2, &UMA3, &UDC]),
    grants: &[Change {
        when: Trigger::Action(&[&INWARD_VISION]),
        gives: &[own(&SPRINGLESS_1), own(&SPRINGLESS_2)],
        ..CHANGE
    }],
    ..PIECE
};
const FORECLAIMED_SKILLS: Trigger = Trigger::Action(&[&JADE_CLEAVE, &PETALFALL]);
static FROSTHEART_SURGE: Gear = Gear {
    name: "Hiyuki S2: To Burn Cold in Silence",
    max_stacks: 2,
    at_cast: &[Change { when: FORECLAIMED_SKILLS, gains: Some(Gain { forte: [0.0, 50.0, 0.0], ..GAIN }), ..CHANGE }],
    at_end: &[Change { when: FORECLAIMED_SKILLS, takes: &[own(&FROSTHEART_SURGE).n(1)], ..CHANGE }],
    ..BUFF
};
static S2: Gear = Gear {
    name: "Hiyuki S2: To Burn Cold in Silence",
    at_start: &[Change { gives: &[own(&SNOWFORGED_BLADE).n(3), own(&FROSTHEART_SURGE).n(2)], ..CHANGE }],
    stats: &[(MulMv, 125.0, ANY)],
    when: Trigger::Action(&[&IAI]),
    ..PIECE
};
static S3: Gear = Gear {
    name: "Hiyuki S3: No Self, No Bound",
    at_start: &[Change { gives: &[own(&SNOW_RUST).n(0b1000)], ..CHANGE }],
    stats: &[(MulMv, 160.0, ANY)],
    when: Trigger::Action(&[&FROST_SPLINTER, &BITTERFROST]),
    ..PIECE
};
const ANY_SKILL: Trigger = Trigger::Action(&[&FROSTBLIGHT, &JADE_CLEAVE, &PETALFALL]);
static LIKE_REEDS_ON_TIDES: Gear = Gear {
    name: "Hiyuki S4: Like Reeds on Tides",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 20.0, ANY)],
    ..BUFF
};
static S4: Gear = Gear {
    name: "Hiyuki S4: Like Reeds on Tides",
    at_cast: &[Change { when: ANY_SKILL, gives: &[team(&LIKE_REEDS_ON_TIDES), own(&HEALS)], ..CHANGE }],
    ..PIECE
};
static S5: Gear =
    Gear { name: "Hiyuki S5: Vessel of Thousand Wishes", stats: &[(MulMv, 80.0, ANY)], when: ANY_SKILL, ..PIECE };
static S6: Gear = Gear {
    name: "Hiyuki S6: Into a Night Without End",
    stats: &[(CritDmg, 500.0, ANY)],
    when: Trigger::Action(&[&INWARD_VISION, &BLADE_LIBERATION, &BLADE_LIBERATION_HOLD]),
    ..PIECE
};
static NIGHT_WITHOUT_END: Gear = Gear {
    name: "Hiyuki S6: Into a Night Without End (Glacio Bite)",
    stats: &[(UniqueAmp1, 25.0, GLACIO_CHAFE)],
    ..BUFF
};

static TALENTS: Gear =
    Gear { name: "Hiyuki: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritRate, 8.0, ANY)], ..PIECE };
pub static HIYUKI_RESONATOR: Resonator = Resonator {
    id: 1108,
    name: "Hiyuki",
    element: GLACIO,
    weapon: WeaponType::Sword,
    body: Body::FemaleXL,
    stats: &[(BaseHp, 10300.0, ANY), (BaseAtk, 462.5, ANY), (BaseDef, 1112.2202, ANY)],
    gear: Gear {
        name: "Hiyuki",
        at_start: &[Change { gives: &[enemy(&LATE_BITE), own(&PRESENT_SELF)], ..CHANGE }],
        on_cast: Some(|f| {
            if let Some(last) = f.me().last_press
                && (f.after(&UMA1) || f.after(&UMA2))
                && !f.runs_any(&[&IAI, &IAI_FLASH, &IAI_AIR_FLASH, &UMA1, &UMA2, &UMA3])
            {
                f.chain_as(last);
            }
        }),
        every_hit: Some(|f| {
            for i in 0..f.team() {
                f.hold_on(i, &CONVERTED, f.applied_by(&CHAFE, i));
            }
            let laid = f.applied(&CHAFE);
            if laid == 0 {
                return;
            }
            turn_to_bite(f, laid);
            let k = f.enemy_max(&CHAFE) as usize - 1;
            let applier = f.active;
            let own = f.members[applier].resonator.chafe.filter(|_| f.on_field == Some(applier));
            for _ in 0..laid {
                f.queue_on(applier, own.map_or(CHAFE_RUNGS[k], |own| &own[k]));
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [300.0, 300.0, 3.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &FROST_SPLINTER,
        &UBA1,
        &UBA2,
        &UBA2_SWAP_IN,
        &UBA3,
        &UBA4,
        &UBA5,
        &UDC,
        &UMA1,
        &UMA1_SWAP_IN,
        &UMA2,
        &UMA3,
        &UMA3_HOLD,
        &UHA,
        &BITTERFROST,
        &FROSTBLIGHT,
        &JADE_CLEAVE,
        &PETALFALL,
        &INWARD_VISION,
        &BLADE_LIBERATION,
        &BLADE_LIBERATION_HOLD,
        &IAI,
        &INTRO,
        &FORECLAIMED_INTRO,
        &OUTRO_SKILL,
        &IAI_FLASH,
        &IAI_AIR_FLASH,
        &IAI_HOLD,
        &IAI_AIR_HOLD,
    ],
    ..RESONATOR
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
            FROST_SPLINTER,
            INWARD_VISION,
            UHA,
            UBA2,
            UBA3,
            UHA,
            UBA2,
            UBA3.commit(0),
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
        // UHA, UBA2, UBA3, UHA, UBA2, UBA3, UHA, UBA2, UBA3.commit(0), DODGE, IAI.commit(0), JUMP,
        // PETALFALL.commit(0), DODGE, IAI, IAI.commit(0), JUMP, PETALFALL.commit(0), DODGE, IAI,
        let plunge = rotation![IAI.commit(0), JUMP, UMA3_HOLD];
        let finish = rotation![BITTERFROST, VOIDBORNE_CONSTRUCT];
        let (visit, last) = if sequence < 2 {
            let visit = [foreclaim, plunge, finish].concat();
            (visit.clone(), visit)
        } else {
            let visit = [foreclaim, rotation![IAI]].concat();
            ([visit.clone(), plunge, finish.clone()].concat(), [visit, finish].concat())
        };
        let swap_in = rotation![BA2, BA3.hit(1), FROSTBLIGHT];
        vec![
            [
                [rotation![SWAP_IN_OPENER], swap_in.clone(), visit.clone()].concat(),
                rotation![BLADE_LIBERATION, OUTRO_SKILL, INTRO.first_intro()],
                visit,
                rotation![BLADE_LIBERATION, FROSTBLIGHT.insta(), OUTRO_SKILL, SWAP_IN],
                [swap_in, rotation![INTRO], last].concat(),
                rotation![BLADE_LIBERATION_HOLD, FROSTBLIGHT.insta(), OUTRO_SKILL],
            ]
            .concat(),
        ]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
