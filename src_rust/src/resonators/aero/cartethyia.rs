use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{FLEURDELYS, FLEURDELYS_MAINSLOT, WINDWARD};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{DEFIERS_THORN, RED_SPRING};

const CARTETHYIA_ACTION: Action = Action { element: AERO, scaling: Scaling::Hp, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..CARTETHYIA_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);
const MARK: Bullet = Bullet { element: Some(ANY), kind: Some(ANY), subtype: Some(ANY), ..BULLET };

const SWORD_SHADOW: Gear = Gear { duration: Duration::Frames(60 * 20), ..BUFF };
static SWORD_OF_DIVINITY: Gear = Gear { name: "Cartethyia: Sword of Divinity's Shadow", ..SWORD_SHADOW };
static SWORD_OF_DISCORD: Gear = Gear { name: "Cartethyia: Sword of Discord's Shadow", ..SWORD_SHADOW };
static SWORD_OF_VIRTUE: Gear = Gear { name: "Cartethyia: Sword of Virtue's Shadow", ..SWORD_SHADOW };
const SWORDS: [G; 3] = [&SWORD_OF_VIRTUE, &SWORD_OF_DIVINITY, &SWORD_OF_DISCORD];
static SHADOWS: [Gear; 3] = [BUFF; 3];
fn swords_held(f: &Fight) -> usize {
    SWORDS.iter().filter(|sword| f.is_held(sword)).count()
}
fn sync_shadows(f: &mut Fight) {
    let held = swords_held(f);
    for (i, shadows) in SHADOWS.iter().enumerate() {
        if held != i + 1 {
            f.revoke(shadows);
        } else if !f.is_held(shadows) {
            f.apply(shadows, 1);
        }
    }
}
fn leave_sword(f: &mut Fight, sword: G) {
    f.apply(sword, 1);
    sync_shadows(f);
}
fn take_sword(f: &mut Fight, sword: G) {
    f.revoke(sword);
    sync_shadows(f);
}

static MANIFEST: Gear = Gear {
    name: "Cartethyia: Manifest",
    duration: Duration::Frames(60 * 12),
    lost_with_it: &[&MAY_TEMPEST_READY],
    ..BUFF
};
static MAY_TEMPEST_READY: Gear = Gear {
    name: "Fleurdelys: May Tempest Break the Tides Ready",
    duration: Duration::Frames(60 * 8),
    lost_on_swap: true,
    ..BUFF
};

fn queue_erosion(f: &mut Fight) {
    if let Some(rung) = rung(&EROSION_RUNGS, f.enemy_stacks(&EROSION)) {
        f.queue(rung);
    }
}
const EROSION_BURST: Bullet = Bullet {
    on_hit: Some(|f| {
        queue_erosion(f);
        f.consume(&EROSION, 1);
    }),
    ..BULLET
};
const FLEURDELYS_EROSION: Bullet = Bullet {
    at: At::Hit(1),
    at_hit: &[Change { when: Trigger::Held(&S3), gives: &[enemy(&EROSION).n(2)], ..CHANGE }],
    ..BULLET
};

static BA1: Action = Action {
    label: "Sword to Carve My Forms 1",
    plays: &[play(M1409, "1409001 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: &[&MANIFEST],
    input_priority: None,
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Sword to Carve My Forms",
    cast: Cast::DodgeCounter,
    plays: &[play(M1409, "1409013 AM_Attack03_limitdodge")],
    ..CARTETHYIA_ACTION
};
static HA: Action = Action {
    label: "Sword to Carve My Forms",
    cast: Cast::Heavy,
    kind: Some(BASIC),
    plays: &[play(M1409, "1409041 AM_Hattack")],
    cast_position: GROUNDED,
    bullets: &[
        Bullet { at: At::Hit(1), on_hit: Some(|f| take_sword(f, &SWORD_OF_DISCORD)), ..BULLET },
        Bullet { at: At::Hit(4), on_hit: Some(|f| leave_sword(f, &SWORD_OF_DISCORD)), ..BULLET },
    ],
    ..CARTETHYIA_ACTION
};

const RECALL: Gear = Gear {
    on_cast: Some(|f| {
        let recalled = swords_held(f) as i32;
        if f.is_held(&S2) && recalled > 0 {
            f.reduce_cooldown(&SWORD_TO_BEAR, 60 * recalled);
        }
        for (sword, blessing) in SWORDS.iter().zip([&HEART_OF_VIRTUE, &MANDATE_OF_DIVINITY, &POWER_OF_DISCORD]) {
            if f.is_held(sword) {
                f.revoke(sword);
                f.apply(blessing, 1);
            }
        }
        sync_shadows(f);
    }),
    ..BUFF
};
const PLUNGE: Action = Action {
    subtype: AERO_EROSION,
    cast_position: MIDAIR,
    end_position: GROUNDED,
    lacks: &[&MANIFEST],
    also: &[Input::SwapIn],
    gear: RECALL,
    ..BASIC_ATTACK
};
static PLUNGE0: Action = Action {
    label: "Plunging Attack",
    plays: &[play(M1409, "1409021 AM_AirAttack_End midair")],
    input_priority: None,
    ..PLUNGE
};
static PLUNGE1: Action = Action {
    label: "Plunging Attack (1 Sword Shadow)",
    plays: &[play(M1409, "1409021 AM_AirAttack_End2")],
    holds: &[&SHADOWS[0]],
    ..PLUNGE
};
static PLUNGE2: Action = Action {
    label: "Plunging Attack (2 Sword Shadows)",
    plays: &[play(M1409, "1409021 AM_AirAttack_End3")],
    holds: &[&SHADOWS[1]],
    ..PLUNGE
};
static PLUNGE3: Action = Action {
    label: "Plunging Attack (3 Sword Shadows)",
    plays: &[play(M1409, "1409021 AM_AirAttack_End4")],
    holds: &[&SHADOWS[2]],
    ..PLUNGE
};
const PLUNGES: &[&Action] = &[&PLUNGE0, &PLUNGE1, &PLUNGE2, &PLUNGE3];

static SWORD_TO_BEAR: Action = Action {
    label: "Sword to Bear Their Names",
    cast: Cast::Skill,
    kind: Some(BASIC),
    plays: &[play(M1409, "1409012 AM_Skill1")],
    end_position: MIDAIR,
    bullets: &[
        Bullet {
            at: At::Hit(4),
            on_hit: Some(|f| {
                f.apply_on(f.enemy(), &EROSION, 2);
                take_sword(f, &SWORD_OF_VIRTUE);
            }),
            ..BULLET
        },
        Bullet { at: At::Frame(45), commit: Some(4), on_hit: Some(|f| leave_sword(f, &SWORD_OF_VIRTUE)), ..MARK },
    ],
    ..CARTETHYIA_ACTION
};
const TAKES_BLESSING: Gear = Gear { at_cast: &[Change { takes: &[team(&WINDS_DIVINE_BLESSING)], ..CHANGE }], ..BUFF };
static SWORD_TO_MARK: Action = Action {
    label: "Sword to Mark Tide's Trace",
    cast: Cast::Intro,
    plays: &[play(M1409, "1409061 AM_QTE")],
    lacks: &[&MANIFEST],
    bullets: &[
        Bullet { at: At::Hit(4), at_hit: &[Change { gives: &[enemy(&EROSION).n(2)], ..CHANGE }], ..BULLET },
        Bullet { at: At::Frame(6), on_hit: Some(|f| leave_sword(f, &SWORD_OF_DISCORD)), ..MARK },
        Bullet { at: At::Frame(60), commit: Some(35), on_hit: Some(|f| take_sword(f, &SWORD_OF_DISCORD)), ..MARK },
        Bullet { at: At::Frame(67), commit: Some(35), on_hit: Some(|f| leave_sword(f, &SWORD_OF_DISCORD)), ..MARK },
    ],
    gear: TAKES_BLESSING,
    ..CARTETHYIA_ACTION
};
static BA2: Action = Action {
    label: "Sword to Carve My Forms 2",
    plays: &[play(M1409, "1409002 AM_Attack02")],
    after: &[&BA1, &PLUNGE0, &PLUNGE1, &PLUNGE2, &PLUNGE3, &SWORD_TO_MARK],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, lacks: &[&MANIFEST], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Sword to Carve My Forms 3",
    plays: &[play(M1409, "1409003 AM_Attack03")],
    after: &[&BA2],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Sword to Carve My Forms 4",
    plays: &[play(M1409, "1409004 AM_Attack04")],
    after: &[&BA3],
    bullets: &[
        Bullet {
            at: At::Hit(4),
            on_hit: Some(|f| {
                f.apply_on(f.enemy(), &EROSION, 1);
                take_sword(f, &SWORD_OF_DIVINITY);
            }),
            ..BULLET
        },
        Bullet { at: At::Frame(47), commit: Some(11), on_hit: Some(|f| leave_sword(f, &SWORD_OF_DIVINITY)), ..MARK },
    ],
    ..BASIC_ATTACK
};

const IN_MANIFEST: Action =
    Action { holds: &[&MANIFEST], node: Node::Forte, input_priority: Some(1), ..CARTETHYIA_ACTION };
const TEMPEST: Action = Action { cast: Cast::Basic, ..IN_MANIFEST };
static TEMPEST1: Action = Action {
    label: "Tempest 1",
    plays: &[play(M1409, "1409201 AM_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..TEMPEST
};
static TEMPEST_DODGE_COUNTER: Action = Action {
    label: "Tempest",
    cast: Cast::DodgeCounter,
    plays: &[play(M1409, "1409208 AM_Attack03_limitdodge")],
    input_priority: None,
    ..IN_MANIFEST
};
static UPWARD_CUT: Action = Action {
    label: "Tempest Upward Cut",
    plays: &[play(M1409, "1409260 AM_Jump_Start")],
    input: Some(Input::Jump),
    input_priority: None,
    cast_position: GROUNDED,
    end_position: MIDAIR,
    ..TEMPEST
};
static MIDAIR_TEMPEST1: Action = Action {
    label: "Tempest 1",
    plays: &[play(M1409, "1409275 AM_AirAttack03_new")],
    also: &[Input::SwapIn],
    input_priority: None,
    cast_position: MIDAIR,
    bullets: &[
        Bullet { at: At::Hit(1), gives: &[(Kind::Forte2, 3.0)], ..BULLET },
        Bullet { at: At::Hit(2), gives: &[(Kind::Forte2, 3.0)], ..BULLET },
    ],
    ..TEMPEST
};
static MIDAIR_TEMPEST2: Action = Action {
    label: "Tempest 2",
    plays: &[play(M1409, "1409279 AM_AirAttack04_new")],
    after: &[&MIDAIR_TEMPEST1],
    cast_position: MIDAIR,
    bullets: &[FLEURDELYS_EROSION, Bullet { at: At::Hit(3), ..EROSION_BURST }],
    ..TEMPEST
};
static MIDAIR_TEMPEST3: Action = Action {
    label: "Tempest 3",
    plays: &[play(M1409, "1409272 AM_AirAttack02_End midair")],
    input: Some(Input::BasicHold),
    input_priority: None,
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..TEMPEST
};
static TEMPEST_HEAVY: Action = Action {
    label: "Tempest",
    cast: Cast::Heavy,
    kind: Some(BASIC),
    plays: &[play(M1409, "1409211 AM_HAtt01")],
    cast_position: GROUNDED,
    ..IN_MANIFEST
};
static TEMPEST_ENHANCED: Action = Action {
    label: "Tempest (Enhanced)",
    cast: Cast::Heavy,
    kind: Some(BASIC),
    plays: &[play(M1409, "1409212 AM_AttackH_chracter")],
    input: Some(Input::Basic),
    after: &[&TEMPEST_HEAVY],
    bullets: &[FLEURDELYS_EROSION],
    ..IN_MANIFEST
};
static UPWARD_CUT_AFTER_HEAVY: Action = Action {
    input_priority: Some(1),
    after: &[&TEMPEST_ENHANCED],
    cast_position: GROUNDED,
    holds: &[&MANIFEST],
    ..on_input(&UPWARD_CUT, Input::Basic)
};

static SWORD_TO_ANSWER: Action = Action {
    label: "Sword to Answer Waves' Call",
    cast: Cast::Skill,
    plays: &[play(M1409, "1409253 AM_DAttack02")],
    end_position: MIDAIR,
    gear: Gear { at_cast: &[Change { gives: &[own(&MAY_TEMPEST_READY)], ..CHANGE }], ..BUFF },
    ..IN_MANIFEST
};
static MAY_TEMPEST: Action = Action {
    label: "May Tempest Break the Tides",
    cast: Cast::Skill,
    plays: &[play(M1409, "1409252 AM_DAttack03_End")],
    input_priority: Some(2),
    holds: &[&MAY_TEMPEST_READY],
    bullets: &[FLEURDELYS_EROSION, Bullet { at: At::Hit(5), ..EROSION_BURST }],
    gear: Gear { at_cast: &[Change { takes: &[own(&MAY_TEMPEST_READY)], ..CHANGE }], ..BUFF },
    ..IN_MANIFEST
};
static SWORD_TO_CALL: Action = Action {
    label: "Sword to Call for Freedom",
    cast: Cast::Intro,
    plays: &[play(M1409, "1409061 AM_SkillQTE")],
    holds: &[&MANIFEST],
    gear: TAKES_BLESSING,
    ..CARTETHYIA_ACTION
};
static TEMPEST2: Action = Action {
    label: "Tempest 2",
    plays: &[play(M1409, "1409202 AM_Attack02")],
    after: &[&TEMPEST1, &SWORD_TO_CALL],
    ..TEMPEST
};
static TEMPEST3: Action = Action {
    label: "Tempest 3",
    plays: &[play(M1409, "1409203 AM_Attack03")],
    after: &[&TEMPEST2, &MIDAIR_TEMPEST3, &MAY_TEMPEST],
    ..TEMPEST
};
static TEMPEST3_SWAP_IN: Action =
    Action { cast_position: GROUNDED, holds: &[&MANIFEST], ..on_input(&TEMPEST3, Input::SwapIn) };
static TEMPEST4: Action = Action {
    label: "Tempest 4",
    plays: &[play(M1409, "1409204 AM_Attack04")],
    after: &[&TEMPEST3, &TEMPEST_DODGE_COUNTER],
    ..TEMPEST
};
static TEMPEST5: Action = Action {
    label: "Tempest 5",
    plays: &[play(M1409, "1409225 AM_Attack05_plus")],
    after: &[&TEMPEST4],
    bullets: &[FLEURDELYS_EROSION, Bullet { at: At::Hit(2), ..EROSION_BURST }],
    ..TEMPEST
};

static KNIGHTS_PRAYERS: Action = Action {
    label: "A Knight's Heartfelt Prayers",
    cast: Cast::Liberation,
    plays: &[play(M1409, "1409052 AM_Bust01_Air")],
    bullets: &[
        Bullet { at: At::Frame(154), at_hit: &[Change { gives: &[own(&MANIFEST)], ..CHANGE }], ..MARK },
        Bullet { at: At::Frame(198), mv: Some(0.0), ..BULLET },
    ],
    ..CARTETHYIA_ACTION
};
static BLADE_OF_HOWLING_SQUALL: Action = Action {
    label: "Blade of Howling Squall",
    cast: Cast::Liberation,
    plays: &[play(M1409, "1409281 AM_Burst02")],
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte2, 120.0)],
    holds: &[&MANIFEST],
    casts: &[(Kind::Forte2, -120.0)],
    bullets: &[
        Bullet { at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..MARK },
        Bullet {
            at: At::Frame(200),
            at_hit: &[Change {
                takes: &[
                    own(&MANIFEST),
                    own(&HEART_OF_VIRTUE),
                    own(&MANDATE_OF_DIVINITY),
                    own(&POWER_OF_DISCORD),
                    enemy(&EROSION_HASTE),
                ],
                ..CHANGE
            }],
            ..MARK
        },
        Bullet {
            at: At::Frame(316),
            commit: Some(253),
            on_hit: Some(|f| {
                if f.is_held(&S6) {
                    f.apply_on(f.enemy(), &EROSION, f.enemy_max(&EROSION));
                } else {
                    f.consume(&EROSION, f.enemy_stacks(&EROSION));
                }
                f.revoke(&CROWN_OF_FATE);
            }),
            ..MARK
        },
    ],
    gear: Gear { apply: Some(|f, row| row.add(Amp, 20.0 * f.enemy_stacks(&EROSION).min(5) as f64, ANY)), ..BUFF },
    ..CARTETHYIA_ACTION
};
static OUTRO_SKILL: Action = Action {
    label: "Wind's Divine Blessing",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[team(&WINDS_DIVINE_BLESSING)], ..CHANGE }], ..BUFF },
    ..CARTETHYIA_ACTION
};
static CARTETHYIA_BREAK: Action =
    Action { input_priority: Some(0), lacks: &[&MANIFEST], ..tune_break(91, 70, SWORD_BREAK) };
static FLEURDELYS_BREAK: Action =
    Action { input_priority: Some(0), holds: &[&MANIFEST], ..tune_break(94, 64, BROADBLADE_BREAK) };

static HEART_OF_VIRTUE: Gear = Gear { name: "Cartethyia: Heart of Virtue", ..BUFF };
static MANDATE_OF_DIVINITY: Gear = Gear {
    name: "Cartethyia: Mandate of Divinity",
    stats: &[(Amp, 50.0, AERO_EROSION)],
    at_cast: &[
        Change { when: Trigger::SwapOut, takes: &[enemy(&EROSION_HASTE)], ..CHANGE },
        Change { when: Trigger::Not(&Trigger::SwapOut), gives: &[enemy(&EROSION_HASTE)], ..CHANGE },
    ],
    ..BUFF
};
static POWER_OF_DISCORD: Gear = Gear { name: "Cartethyia: Power of Discord", ..BUFF };

static INHERENT_1: Gear = Gear {
    name: "Inherent: A Heart's Truest Wishes",
    every_cast: Some(|f| {
        let who = f.who;
        for other in (0..f.team()).filter(|&i| i != who) {
            f.apply_on(other, &TRUEST_WISHES, 1);
        }
    }),
    ..PIECE
};
const ROVER_AERO: u32 = 1406;
static TRUEST_WISHES: Gear = Gear {
    name: "Inherent: A Heart's Truest Wishes",
    stats: &[(HealingReceived, 20.0, ANY)],
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Liberation]), Trigger::If(|f| f.me().resonator.id == ROVER_AERO)]),
        gains: Some(Gain { forte: [0.0, 25.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    ..BUFF
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Wind's Indelible Imprint",
    apply: Some(|f, row| {
        let held = f.enemy_stacks(&EROSION);
        if held > 0 {
            row.add(DmgBonus, (30 + 10 * (held - 3).clamp(0, 3)) as f64, ANY);
        }
    }),
    ..PIECE
};
static WINDS_DIVINE_BLESSING: Gear = Gear {
    name: "Cartethyia: Outro",
    duration: Duration::Frames(60 * 20),
    stats: &[(Amp, 17.5, AERO)],
    when: Trigger::All(&[
        Trigger::Active,
        Trigger::Not(&Trigger::Held(&CARTETHYIA_RESONATOR.gear)),
        Trigger::If(Fight::has_negative_status),
    ]),
    ..BUFF
};

static S1: Gear = Gear {
    name: "Cartethyia S1: Crown Destined by Fate",
    on_end: Some(|f| {
        let crowns = ((f.forte(2) / 30.0) as i32).min(4);
        if !f.runs(&BLADE_OF_HOWLING_SQUALL) && crowns > f.stacks_of(&CROWN_OF_FATE) {
            f.hold(&CROWN_OF_FATE, crowns);
        }
    }),
    ..PIECE
};
static CROWN_OF_FATE: Gear = Gear {
    name: "Cartethyia S1: Crown Destined by Fate",
    max_stacks: 4,
    duration: Duration::Frames(60 * 15),
    stats: &[(CritDmg, 25.0, ANY)],
    per_stack: true,
    ..BUFF
};
static S2: Gear = Gear {
    name: "Cartethyia S2: Blade Broken by Tempest",
    on_cast: Some(|f| {
        if f.runs(&KNIGHTS_PRAYERS) {
            f.raise_max(&EROSION, 3);
            f.apply(&BROKEN_BLADE, 1);
        }
    }),
    pays: &[
        Pay { when: Trigger::Action(PLUNGES), stats: &[(MulMv, 200.0, ANY)], ..PAY },
        Pay {
            when: Trigger::All(&[
                Trigger::Cast(&[Cast::Basic, Cast::Heavy, Cast::DodgeCounter, Cast::Intro]),
                Trigger::Not(&Trigger::Action(PLUNGES)),
                Trigger::If(|f| f.press.action.node() != Node::Forte),
            ]),
            stats: &[(MulMv, 50.0, ANY)],
            ..PAY
        },
    ],
    ..PIECE
};
static BROKEN_BLADE: Gear = Gear {
    name: "Cartethyia S2: Blade Broken by Tempest",
    on_hit: Some(|f| {
        f.apply_on(f.enemy(), &EROSION, 3);
        queue_erosion(f);
        f.revoke(&BROKEN_BLADE);
    }),
    ..BUFF
};
static S3: Gear = Gear {
    name: "Cartethyia S3: Prisoner Hanged in the Tower",
    stats: &[(MulMv, 100.0, ANY)],
    when: Trigger::Action(&[&BLADE_OF_HOWLING_SQUALL]),
    ..PIECE
};
static S4: Gear = Gear {
    name: "Cartethyia S4: Sacrifice Made for Salvation",
    every_hit: Some(|f| {
        if NEGATIVE_STATUSES.iter().any(|status| f.applied_by(status, f.active) > 0) {
            f.apply_on(f.team(), &SACRIFICE, 1);
        }
    }),
    ..PIECE
};
static SACRIFICE: Gear = Gear {
    name: "Cartethyia S4: Sacrifice Made for Salvation",
    duration: Duration::Frames(60 * 20),
    stats: &[(DmgBonus, 20.0, ANY)],
    ..BUFF
};
static S5: Gear = Gear { name: "Cartethyia S5: Hope Reshaped in Storms", ..PIECE };
static S6: Gear = Gear {
    name: "Cartethyia S6: Freedom Found in Storm's Wake",
    every_hit: Some(|f| {
        if f.applied_by(&EROSION, f.active) > 0 && f.enemy_stacks(&EROSION) >= f.enemy_max(&EROSION) {
            queue_erosion(f);
        }
    }),
    stats: &[(DamageReduce, -40.0, ANY)],
    when: Trigger::Action(&[
        &SWORD_TO_CALL,
        &TEMPEST1,
        &TEMPEST2,
        &TEMPEST3,
        &TEMPEST4,
        &TEMPEST5,
        &TEMPEST_DODGE_COUNTER,
        &MIDAIR_TEMPEST1,
        &MIDAIR_TEMPEST2,
        &MIDAIR_TEMPEST3,
        &TEMPEST_HEAVY,
        &TEMPEST_ENHANCED,
        &SWORD_TO_ANSWER,
        &MAY_TEMPEST,
        &BLADE_OF_HOWLING_SQUALL,
    ]),
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Cartethyia: Talents", stats: &[(CritRate, 8.0, ANY), (BonusHp, 11.9999997, ANY)], ..PIECE };
// static MATRIX: Gear = Gear { name: "Cartethyia: Matrix Buff", stats: matrix_stats!(25.0), ..PIECE };
pub static CARTETHYIA_RESONATOR: Resonator = Resonator {
    id: 1409,
    name: "Cartethyia",
    element: AERO,
    weapon: WeaponType::Sword,
    body: Body::FemaleMS,
    forms: &[(&MANIFEST, Body::FemaleZ)],
    stats: &[(BaseHp, 14800.0, ANY), (BaseAtk, 312.5, ANY), (BaseDef, 611.11, ANY)],
    gear: Gear { name: "Cartethyia", on_cast: Some(sync_shadows), ..PIECE },
    // matrix: Some(&MATRIX),
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [0.0, 120.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &DC,
        &HA,
        &PLUNGE0,
        &PLUNGE1,
        &PLUNGE2,
        &PLUNGE3,
        &SWORD_TO_BEAR,
        &SWORD_TO_MARK,
        &TEMPEST1,
        &TEMPEST2,
        &TEMPEST3,
        &TEMPEST3_SWAP_IN,
        &TEMPEST4,
        &TEMPEST5,
        &TEMPEST_DODGE_COUNTER,
        &UPWARD_CUT,
        &UPWARD_CUT_AFTER_HEAVY,
        &MIDAIR_TEMPEST1,
        &MIDAIR_TEMPEST2,
        &MIDAIR_TEMPEST3,
        &TEMPEST_HEAVY,
        &TEMPEST_ENHANCED,
        &SWORD_TO_ANSWER,
        &MAY_TEMPEST,
        &SWORD_TO_CALL,
        &KNIGHTS_PRAYERS,
        &BLADE_OF_HOWLING_SQUALL,
        &OUTRO_SKILL,
        &CARTETHYIA_BREAK,
        &FLEURDELYS_BREAK,
    ],
    ..RESONATOR
};

pub static CARTETHYIA: Loadout = Loadout {
    id: 14091,
    resonator: &CARTETHYIA_RESONATOR,
    weapons: &[&DEFIERS_THORN, &EMERALD_OF_GENESIS, &RED_SPRING, &LUMINGLOSS, &FEATHER_EDGE],
    sets: &[five(&FLEURDELYS_MAINSLOT, &WINDWARD)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::HP4, Main::Aero3, Main::HP1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::HpPct, Sub::Basic, Sub::FlatHp, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::HpPct, Sub::Basic, Sub::FlatHp, Sub::Liberation, Sub::Skill])
    },
    rotations: |_| {
        vec![rotation![
            SWORD_TO_MARK,
            BA2,
            BA3,
            BA4,
            SWORD_TO_BEAR,
            PLUNGE3,
            FLEURDELYS,
            KNIGHTS_PRAYERS,
            SWORD_TO_ANSWER,
            MIDAIR_TEMPEST3,
            TEMPEST3,
            TEMPEST4,
            TEMPEST5,
            MAY_TEMPEST,
            TEMPEST3,
            TEMPEST4,
            TEMPEST5,
            BLADE_OF_HOWLING_SQUALL,
            OUTRO_SKILL,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
