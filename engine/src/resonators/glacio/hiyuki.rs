use crate::buffs::B1108;
use crate::echoes::lahairoi::{QUIET_SNOWFALL, VOIDBORNE_CONSTRUCT, VOIDBORNE_CONSTRUCT_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::FEATHER_EDGE;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::FROSTBURN;

presses!(
    1108,
    tag(-1148449449): Need::Least(Forte3, 3.0),
    tag(-813881558): never,
    tag(332850079): never,
    tag(-169524846): own,
    tag(1657033942): own,
);
pieces!(1108);
use self::FORECLAIMED_SELF1_1108141 as FORECLAIMED_SELF_MA1;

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
    lost_at_end: Trigger::All(&[Trigger::Action(&[&IAI, &IAI_MA]), Trigger::If(|f| f.forte(2) < 100.0)]),
    ..BUFF
};

static BA3: Action = Action { bullets: &[Bullet { at: At::Hit(6), ..LAYS_CHAFE }], ..presses::BA3 };
static FROST_SPLINTER_PRESENT_SELF: Action = Action {
    bullets: &[
        Bullet {
            at: At::Hit(3),
            at_hit: &[Change { gives: &[enemy(&CHAFE), own(&INWARD_VISION_READY)], ..CHANGE }],
            ..BULLET
        },
        Bullet { at: At::Effect(Forte1), ..BULLET },
    ],
    ..presses::FROST_SPLINTER_PRESENT_SELF
};

static FORECLAIMED_SELF1: Action = Action {
    input_priority: 5,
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
    ..presses::FORECLAIMED_SELF1
};
static FORECLAIMED_SELF2: Action = Action {
    input_priority: 6,
    holds: &[&FORECLAIMED_SELF],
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
    ..presses::FORECLAIMED_SELF2
};
static FORECLAIMED_SELF3: Action = Action {
    input_priority: 6,
    holds: &[&FORECLAIMED_SELF],
    bullets: &[Bullet { at: At::Hit(5), ..LAYS_CHAFE }],
    ..presses::FORECLAIMED_SELF3
};
static FORECLAIMED_SELF4: Action = Action {
    input_priority: 6,
    holds: &[&FORECLAIMED_SELF],
    bullets: &[Bullet { at: At::Hit(5), ..LAYS_CHAFE }],
    ..presses::FORECLAIMED_SELF4
};
static FORECLAIMED_SELF5: Action = Action {
    input_priority: 6,
    holds: &[&FORECLAIMED_SELF],
    bullets: &[Bullet { at: At::Hit(1), ..LAYS_CHAFE }],
    ..presses::FORECLAIMED_SELF5
};
static FORECLAIMED_SELF_MA2: Action = Action {
    plays: &[play(M1108, "1108142 AM_AirAttack_Burst02")],
    after: &[&FORECLAIMED_SELF_MA1],
    cast_position: Midair,
    holds: &[&FORECLAIMED_SELF],
    input_priority: 5,
    bullets: &[Bullet { at: At::Hit(4), ..LAYS_CHAFE }],
    ..ACTION
};
static FORECLAIMED_SELF_PLUNGE: Action =
    Action { bullets: &[Bullet { at: At::Hit(1), ..LAYS_CHAFE }], ..presses::FORECLAIMED_SELF_PLUNGE };
static FORECLAIMED_SELF_PLUNGE_TAP: Action = Action {
    after: &[&FORECLAIMED_SELF_MA2],
    cast_position: Midair,
    holds: &[&FORECLAIMED_SELF],
    input_priority: 5,
    ..form_on(&FORECLAIMED_SELF_PLUNGE, Input::Basic)
};
static BITTERFROST: Action = Action {
    casts: &[(Forte3, -3.0)],
    bullets: &[Bullet { at: At::Hit(9), ..LAYS_CHAFE }],
    effect: Effect { at_cast: &[Change { gives: &[own(&SNOWFORGED_BLADE)], ..CHANGE }], ..BUFF },
    ..presses::BITTERFROST_FORECLAIMED_SELF
};

static PRESENT_SELF_SKILL: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&FROSTBLIGHT_ENHANCED)], ..CHANGE }], ..BUFF },
    ..presses::PRESENT_SELF_SKILL
};

static INWARD_VISION: Action = Action {
    empties: &[Forte3],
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
    ..presses::INWARD_VISION
};
const SHEATHES: Effect =
    Effect { at_cast: &[Change { takes: &[own(&FORECLAIMED_SELF)], gives: &[own(&PRESENT_SELF)], ..CHANGE }], ..BUFF };
static BLADE_LIBERATION: Action =
    Action { also: &[], empties: &[Forte3], effect: SHEATHES, ..presses::BLADE_LIBERATION };
static BLADE_LIBERATION_HOLD: Action = Action {
    name: named("Blade Liberation - Charge"),
    plays: &[play(M1108, "1108132 AM_Burst02_Xuli")],
    cast_position: Grounded,
    holds: &[&FORECLAIMED_SELF],
    // The game spends it on 1108131 and asks for it here: it stands still in between, as time does.
    shared_cooldown: Some(&presses::COOLDOWN_1108131),
    ..ACTION
};
static BLADE_LIBERATION_1108131: Action = Action {
    plays: &[play(M1108, "1108131 AM_Burst02 2fca1ea3=0")],
    empties: &[Forte3],
    effect: SHEATHES,
    shared_cooldown: None,
    ..presses::BLADE_LIBERATION_1108131
};

const FROSTEDGE_HIT: Bullet = Bullet { at: At::Hit(1), ..LAYS_CHAFE };
const SPENDS_BLESSING: Effect = Effect { at_cast: &[Change { takes: &[team(&SNOWLIGHT_BLESSING)], ..CHANGE }], ..BUFF };
static INTRO: Action =
    Action { name: noted("Present Self"), bullets: &[FROSTEDGE_HIT], effect: SPENDS_BLESSING, ..presses::FROSTEDGE };
static FORECLAIMED_INTRO: Action = Action {
    name: noted("Foreclaimed Self"),
    bullets: &[FROSTEDGE_HIT],
    effect: SPENDS_BLESSING,
    ..presses::FROSTEDGE_1108202
};
static OUTRO_SKILL: Action = Action {
    name: named("Snowlight Blessing"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte_team(&SNOWLIGHT_BLESSING)], ..CHANGE }], ..BUFF },
    ..ACTION
};

const IAI_HIT: Bullet = Bullet {
    at: At::Hit(1),
    at_hit: &[Change {
        when: Trigger::Held(&FROSTHARDENED),
        takes: &[own(&FROSTHARDENED)],
        gives: &[enemy(&CHAFE).n(3)],
        ..CHANGE
    }],
    on_hit: Some(frostbind),
    ..BULLET
};
const AFTER_FLASH: &[&Action] = &[&IAI_FLASH, &IAI_AIR_FLASH, &IAI, &IAI_MA];
static IAI: Action = Action { after: AFTER_FLASH, input_priority: 7, bullets: &[IAI_HIT], ..presses::IAI };
static IAI_MA: Action = Action { after: AFTER_FLASH, input_priority: 7, bullets: &[IAI_HIT], ..presses::IAI_MA };
const FULL_FROSTHEART: &[Need] = &[Need::Least(Forte2, 100.0)];
const FLASH: Action = Action {
    name: named("Iai Stance"),
    input: Input::Dodge,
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
        &IAI_MA,
        &INTRO,
        &FORECLAIMED_INTRO,
    ],
    effect: Effect { at_cast: &[Change { gives: &[own(&IAI_STANCE)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static IAI_FLASH: Action = Action {
    plays: &[play(M1108, "1108121 AM_AttackSp01")],
    cast: Cast::GroundDodge,
    cast_position: Grounded,
    ..FLASH
};
static IAI_AIR_FLASH: Action =
    Action { plays: &[play(M1108, "1108123 AM_AirAttackSp01")], cast: Cast::AirDodge, cast_position: Midair, ..FLASH };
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
        when: Trigger::Action(&[&IAI, &IAI_MA]),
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
        Trigger::Action(&[&BLADE_LIBERATION_1108131]),
        Trigger::All(&[Trigger::Action(&[&BLADE_LIBERATION]), Trigger::Stacks(3)]),
    ]),
    lost_at_end: Trigger::Any(&[
        Trigger::Action(&[&BLADE_LIBERATION_1108131]),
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
    when: Trigger::Action(&[&IAI, &IAI_MA]),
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
static S6: Effect = pieces::S6;
static NIGHT_WITHOUT_END: Effect =
    Effect { name: "Hiyuki S6: Into a Night Without End (Glacio Bite)", ..B1108.buff(1108501811) };

pub static HIYUKI_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Hiyuki",
        at_start: &[Change { gives: &[own(&PRESENT_SELF)], ..CHANGE }],
        on_cast: Some(|f| {
            if let Some(last) = f.me().last_press
                && (f.after(&FORECLAIMED_SELF_MA1) || f.after(&FORECLAIMED_SELF_MA2))
                && !f.runs_any(&[
                    &IAI,
                    &IAI_MA,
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
