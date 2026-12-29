use crate::buffs;
use crate::buffs::{B1409, buff, line};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{FLEURDELYS, FLEURDELYS_MAINSLOT, WINDWARD};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{DEFIERS_THORN, RED_SPRING};

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };
const MARK: Bullet = Bullet { element: NONE, kind: NONE, subtype: NONE, ..BULLET };

const SWORD_SHADOW: Gear = Gear { duration: Duration::Frames(60 * 20), ..BUFF };
static SWORD_OF_DIVINITY: Gear = Gear {
    name: "Cartethyia: Sword of Divinity's Shadow",
    rows: rows(&["1409001022", "bullet 140901001"]),
    ..SWORD_SHADOW
};
static SWORD_OF_DISCORD: Gear = Gear {
    name: "Cartethyia: Sword of Discord's Shadow",
    rows: rows(&["1409001023", "bullet 140901003"]),
    ..SWORD_SHADOW
};
static SWORD_OF_VIRTUE: Gear = Gear {
    name: "Cartethyia: Sword of Virtue's Shadow",
    rows: rows(&["1409001021", "bullet 140901002"]),
    ..SWORD_SHADOW
};
const SWORDS: [G; 3] = [&SWORD_OF_VIRTUE, &SWORD_OF_DIVINITY, &SWORD_OF_DISCORD];
static SHADOWS: [Gear; 3] = [MARKER; 3];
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
    rows: rows(&["1409001004"]),
    duration: Duration::Frames(60 * 12),
    lost_with_it: &[&MAY_TEMPEST_READY, &HEART_OF_VIRTUE, &MANDATE_OF_DIVINITY, &POWER_OF_DISCORD],
    ..BUFF
};
static MAY_TEMPEST_READY: Gear = Gear {
    name: "Fleurdelys: May Tempest Break the Tides Ready",
    rows: rows(&["skill 1409253"]),
    duration: Duration::Frames(60 * 8),
    lost_on: Trigger::Action(&[&MAY_TEMPEST]),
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
    cast_position: Grounded,
    lacks: &[&MANIFEST],
    input_priority: 0,
    ..BASIC_ATTACK
};
static DC: Action =
    Action { label: "Sword to Carve My Forms", plays: &[play(M1409, "1409013 AM_Attack03_limitdodge")], ..ACTION };
static HA: Action = Action {
    label: "Sword to Carve My Forms",
    plays: &[play(M1409, "1409041 AM_Hattack")],
    cast_position: Grounded,
    bullets: &[
        Bullet { at: At::Hit(1), on_hit: Some(|f| take_sword(f, &SWORD_OF_DISCORD)), ..BULLET },
        Bullet { at: At::Hit(4), on_hit: Some(|f| leave_sword(f, &SWORD_OF_DISCORD)), ..BULLET },
    ],
    ..ACTION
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
    cast_position: Midair,
    end_position: Grounded,
    lacks: &[&MANIFEST],
    also: &[Input::SwapIn],
    gear: RECALL,
    ..BASIC_ATTACK
};
static PLUNGE0: Action = Action {
    label: "Plunging Attack",
    plays: &[play(M1409, "1409021 AM_AirAttack_End midair")],
    input_priority: 0,
    ..PLUNGE
};
static BA2: Action = Action {
    label: "Sword to Carve My Forms 2",
    plays: &[play(M1409, "1409002 AM_Attack02")],
    after: &[&BA1, &PLUNGE0, &PLUNGE1, &PLUNGE2, &PLUNGE3, &SWORD_TO_MARK],
    cast_position: Grounded,
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, lacks: &[&MANIFEST], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Sword to Carve My Forms 3",
    plays: &[play(M1409, "1409003 AM_Attack03")],
    after: &[&BA2],
    cast_position: Grounded,
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Sword to Carve My Forms 4",
    plays: &[play(M1409, "1409004 AM_Attack04")],
    after: &[&BA3],
    cast_position: Grounded,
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
    plays: &[play(M1409, "1409012 AM_Skill1")],
    end_position: Midair,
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
    ..ACTION
};
static SWORD_TO_MARK: Action = Action {
    label: "Sword to Mark Tide's Trace",
    plays: &[play(M1409, "1409061 AM_QTE")],
    lacks: &[&MANIFEST],
    bullets: &[
        Bullet { at: At::Hit(4), at_hit: &[Change { gives: &[enemy(&EROSION).n(2)], ..CHANGE }], ..BULLET },
        Bullet { at: At::Frame(6), on_hit: Some(|f| leave_sword(f, &SWORD_OF_DISCORD)), ..MARK },
        Bullet { at: At::Frame(60), commit: Some(35), on_hit: Some(|f| take_sword(f, &SWORD_OF_DISCORD)), ..MARK },
        Bullet { at: At::Frame(67), commit: Some(35), on_hit: Some(|f| leave_sword(f, &SWORD_OF_DISCORD)), ..MARK },
    ],
    ..ACTION
};

const IN_MANIFEST: Action = Action { holds: &[&MANIFEST], node: Node::Forte, input_priority: 1, ..ACTION };
static TEMPEST1: Action = Action {
    label: "Tempest 1",
    plays: &[play(M1409, "1409201 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..IN_MANIFEST
};
static TEMPEST_DODGE_COUNTER: Action = Action {
    label: "Tempest",
    plays: &[play(M1409, "1409208 AM_Attack03_limitdodge")],
    input_priority: 11,
    ..IN_MANIFEST
};
static UPWARD_CUT: Action = Action {
    label: "Tempest Upward Cut",
    plays: &[play(M1409, "1409260 AM_Jump_Start")],
    input: Input::Jump,
    input_priority: 0,
    cast_position: Grounded,
    end_position: Midair,
    ..IN_MANIFEST
};
static MIDAIR_TEMPEST1: Action = Action {
    label: "Tempest 1",
    plays: &[play(M1409, "1409275 AM_AirAttack03_new")],
    also: &[Input::SwapIn],
    input_priority: 0,
    cast_position: Midair,
    ..IN_MANIFEST
};
static MIDAIR_TEMPEST2: Action = Action {
    label: "Tempest 2",
    plays: &[play(M1409, "1409279 AM_AirAttack04_new")],
    after: &[&MIDAIR_TEMPEST1],
    cast_position: Midair,
    bullets: &[FLEURDELYS_EROSION, Bullet { at: At::Hit(3), ..EROSION_BURST }],
    ..IN_MANIFEST
};
static MIDAIR_TEMPEST3: Action = Action {
    label: "Tempest 3",
    plays: &[play(M1409, "1409272 AM_AirAttack02_End midair")],
    input: Input::BasicHold,
    input_priority: 0,
    cast_position: Midair,
    end_position: Grounded,
    ..IN_MANIFEST
};
static TEMPEST_HEAVY: Action =
    Action { label: "Tempest", plays: &[play(M1409, "1409211 AM_HAtt01")], cast_position: Grounded, ..IN_MANIFEST };
static TEMPEST_ENHANCED: Action = Action {
    label: "Tempest (Enhanced)",
    plays: &[play(M1409, "1409212 AM_AttackH_chracter")],
    after: &[&TEMPEST_HEAVY],
    bullets: &[FLEURDELYS_EROSION],
    ..IN_MANIFEST
};
static UPWARD_CUT_AFTER_HEAVY: Action = Action {
    input_priority: 1,
    after: &[&TEMPEST_ENHANCED],
    cast_position: Grounded,
    holds: &[&MANIFEST],
    ..on_input(&UPWARD_CUT, Input::Basic)
};

static SWORD_TO_ANSWER: Action = Action {
    label: "Sword to Answer Waves' Call",
    plays: &[play(M1409, "1409253 AM_DAttack02")],
    end_position: Midair,
    gear: Gear { at_cast: &[Change { gives: &[own(&MAY_TEMPEST_READY)], ..CHANGE }], ..BUFF },
    ..IN_MANIFEST
};
static MAY_TEMPEST: Action = Action {
    label: "May Tempest Break the Tides",
    plays: &[play(M1409, "1409252 AM_DAttack03_End")],
    input_priority: 2,
    holds: &[&MAY_TEMPEST_READY],
    bullets: &[FLEURDELYS_EROSION, Bullet { at: At::Hit(5), ..EROSION_BURST }],
    ..IN_MANIFEST
};
static SWORD_TO_CALL: Action = Action {
    label: "Sword to Call for Freedom",
    plays: &[play(M1409, "1409061 AM_SkillQTE")],
    holds: &[&MANIFEST],
    ..ACTION
};
static TEMPEST2: Action = Action {
    label: "Tempest 2",
    plays: &[play(M1409, "1409202 AM_Attack02")],
    after: &[&TEMPEST1, &SWORD_TO_CALL],
    ..IN_MANIFEST
};
static TEMPEST3: Action = Action {
    label: "Tempest 3",
    plays: &[play(M1409, "1409203 AM_Attack03")],
    after: &[&TEMPEST2, &MIDAIR_TEMPEST3, &MAY_TEMPEST],
    ..IN_MANIFEST
};
static TEMPEST3_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&MANIFEST], ..on_input(&TEMPEST3, Input::SwapIn) };
static TEMPEST4: Action = Action {
    label: "Tempest 4",
    plays: &[play(M1409, "1409204 AM_Attack04")],
    after: &[&TEMPEST3, &TEMPEST_DODGE_COUNTER],
    ..IN_MANIFEST
};
static TEMPEST5: Action = Action {
    label: "Tempest 5",
    plays: &[play(M1409, "1409225 AM_Attack05_plus")],
    after: &[&TEMPEST4],
    bullets: &[FLEURDELYS_EROSION, Bullet { at: At::Hit(2), ..EROSION_BURST }],
    ..IN_MANIFEST
};

static KNIGHTS_PRAYERS: Action = Action {
    label: "A Knight's Heartfelt Prayers",
    element: AERO,
    scaling: Scaling::Hp,
    kind: LIBERATION,
    plays: &[play(M1409, "1409052 AM_Bust01_Air")],
    bullets: &[
        Bullet {
            at: At::Frame(154),
            at_hit: &[
                Change { gives: &[own(&MANIFEST)], ..CHANGE },
                Change { when: Trigger::Held(&MANDATE_OF_DIVINITY), gives: &[enemy(&EROSION_HASTE)], ..CHANGE },
            ],
            ..MARK
        },
        Bullet { at: At::Frame(198), mv: Some(0.0), ..BULLET },
    ],
    ..ACTION
};
static BLADE_OF_HOWLING_SQUALL: Action = Action {
    label: "Blade of Howling Squall",
    plays: &[play(M1409, "1409281 AM_Burst02")],
    input_priority: 1,
    needs: &[Need::Least(Forte2, 120.0)],
    holds: &[&MANIFEST],
    casts: &[(Forte2, -120.0)],
    bullets: &[
        Bullet { at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..MARK },
        Bullet {
            at: At::Frame(200),
            at_hit: &[Change { takes: &[own(&MANIFEST), enemy(&EROSION_HASTE)], ..CHANGE }],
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
            }),
            ..MARK
        },
    ],
    gear: Gear { apply: Some(|f, row| row.add(Amp, 20.0 * f.enemy_stacks(&EROSION).min(5) as f64, ANY)), ..BUFF },
    ..ACTION
};
static OUTRO_SKILL: Action = Action {
    label: "Wind's Divine Blessing",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[team(&WINDS_DIVINE_BLESSING)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static CARTETHYIA_BREAK: Action = Action { input_priority: 0, lacks: &[&MANIFEST], ..tune_break(91, 70, SWORD_BREAK) };
static FLEURDELYS_BREAK: Action =
    Action { input_priority: 0, holds: &[&MANIFEST], ..tune_break(94, 64, BROADBLADE_BREAK) };

static HEART_OF_VIRTUE: Gear =
    Gear { name: "Cartethyia: Heart of Virtue", rows: rows(&["1409001031", "1409201001", "1409201011"]), ..BUFF };
static MANDATE_OF_DIVINITY: Gear = Gear {
    name: "Cartethyia: Mandate of Divinity",
    rows: rows(&["1409001032", "1409201002", "1409201012", "1409201022"]),
    stats: &[line(B1409, "1409201012")],
    when: Trigger::Held(&MANIFEST),
    at_cast: &[
        Change { when: Trigger::SwapOut, takes: &[enemy(&EROSION_HASTE)], ..CHANGE },
        Change {
            when: Trigger::All(&[Trigger::Not(&Trigger::SwapOut), Trigger::Held(&MANIFEST)]),
            gives: &[enemy(&EROSION_HASTE)],
            ..CHANGE
        },
    ],
    ..BUFF
};
static POWER_OF_DISCORD: Gear =
    Gear { name: "Cartethyia: Power of Discord", rows: rows(&["1409001033", "1409201003"]), ..BUFF };

static INHERENT_1: Gear = Gear {
    name: "Inherent: A Heart's Truest Wishes",
    rows: rows(&["1409401096"]),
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
    rows: rows(&["1409401095", "1409401098", "1409200004"]),
    stats: &[(HealingReceived, 20.0, ANY)],
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Liberation]), Trigger::If(|f| f.me().resonator.id == ROVER_AERO)]),
        gains: &[(Forte2, 25.0)],
        ..CHANGE
    }],
    ..BUFF
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Wind's Indelible Imprint",
    rows: rows(&["1409302101", "1409302201", "1409302301", "1409302401", "1409302501", "1409302601"]),
    apply: Some(|f, row| {
        const BY_STACKS: [StatLine; 6] = [
            line(B1409, "1409302101"),
            line(B1409, "1409302201"),
            line(B1409, "1409302301"),
            line(B1409, "1409302401"),
            line(B1409, "1409302501"),
            line(B1409, "1409302601"),
        ];
        let held = f.enemy_stacks(&EROSION) as usize;
        if held > 0 {
            let (kind, amount, on) = BY_STACKS[held.min(6) - 1];
            row.add(kind, amount, on);
        }
    }),
    ..PIECE
};
static WINDS_DIVINE_BLESSING: Gear = Gear {
    name: "Cartethyia: Outro",
    when: Trigger::All(&[
        Trigger::Active,
        Trigger::Not(&Trigger::Held(&CARTETHYIA_RESONATOR.gear)),
        Trigger::If(Fight::has_negative_status),
    ]),
    ..buff(B1409, "1409401094")
};

static S1: Gear = Gear {
    name: "Cartethyia S1: Crown Destined by Fate",
    rows: rows(&["1409401004", "1409401005", "1409401006", "1409401007"]),
    on_cast: Some(|f| crown(f, f.forte(2) + f.press.gives[Forte2])),
    on_dealt: Some(|f| crown(f, f.forte(2))),
    ..PIECE
};
fn crown(f: &mut Fight, conviction: f64) {
    let reached = ((conviction / 30.0) as i32).min(4);
    let gained = reached - f.stacks_of(&CONVICTION_REACHED);
    f.hold(&CONVICTION_REACHED, reached);
    if gained > 0 {
        f.apply(&CROWN_OF_FATE, gained);
    }
}
static CONVICTION_REACHED: Gear = Gear { max_stacks: 4, ..MARKER };
const AS_FLEURDELYS: Trigger = Trigger::Any(&[Trigger::Held(&MANIFEST), Trigger::Action(&[&BLADE_OF_HOWLING_SQUALL])]);
static CROWN_OF_FATE: Gear = Gear {
    name: "Cartethyia S1: Crown Destined by Fate",
    duration: Duration::By(|f, _| match f.left(f.who, &CROWN_OF_FATE) {
        0 => 60 * 15,
        left => left,
    }),
    expires_by: 0,
    when: AS_FLEURDELYS,
    lost_after: Trigger::Action(&[&BLADE_OF_HOWLING_SQUALL]),
    ..buff(B1409, "1409401008")
};
static S2: Gear = Gear {
    name: "Cartethyia S2: Blade Broken by Tempest",
    rows: rows(&["S2", "1409402001", "1409402002", "1409402003"]),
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
    rows: rows(&["1409402012", "bullet 140990005"]),
    on_dealt: Some(|f| {
        f.apply_on(f.enemy(), &EROSION, 3);
        queue_erosion(f);
        f.revoke(&BROKEN_BLADE);
    }),
    ..BUFF
};
static S3: Gear = Gear {
    name: "Cartethyia S3: Prisoner Hanged in the Tower",
    rows: rows(&["S3", "1409303012"]),
    stats: &[(MulMv, 100.0, ANY)],
    when: Trigger::Action(&[&BLADE_OF_HOWLING_SQUALL]),
    ..PIECE
};
static S4: Gear = Gear {
    name: "Cartethyia S4: Sacrifice Made for Salvation",
    rows: rows(&["1409405001"]),
    every_hit: Some(|f| {
        if NEGATIVE_STATUSES.iter().any(|status| f.applied_by(status, f.active) > 0) {
            f.apply_on(f.team(), &SACRIFICE, 1);
        }
    }),
    ..PIECE
};
static SACRIFICE: Gear = Gear {
    name: "Cartethyia S4: Sacrifice Made for Salvation",
    ..buffs!(B1409, "1409405002", "1409405003", "1409405004", "1409405005", "1409405006", "1409405007")
};
static S5: Gear = Gear { name: "Cartethyia S5: Hope Reshaped in Storms", ..PIECE };
static S6: Gear = Gear {
    name: "Cartethyia S6: Freedom Found in Storm's Wake",
    rows: rows(&["1409406001", "1409406021", "1409406022"]),
    at_cast: &[Change {
        when: Trigger::Action(&[&SWORD_TO_MARK, &SWORD_TO_CALL, &KNIGHTS_PRAYERS, &BLADE_OF_HOWLING_SQUALL]),
        gives: &[own(&STORMS_WAKE)],
        ..CHANGE
    }],
    stats: &[line(B1409, "1409406021")],
    when: AS_FLEURDELYS,
    ..PIECE
};
static STORMS_WAKE: Gear = Gear {
    name: "Cartethyia S6: Freedom Found in Storm's Wake",
    rows: rows(&["1409406011", "1409406013"]),
    duration: Duration::Frames(60 * 30),
    every_hit: Some(|f| {
        if f.applied_by(&EROSION, f.active) > 0 && f.enemy_stacks(&EROSION) >= f.enemy_max(&EROSION) {
            queue_erosion(f);
        }
    }),
    ..BUFF
};

// static MATRIX: Gear = Gear { name: "Cartethyia: Matrix Buff", stats: matrix_stats!(25.0), ..PIECE };
pub static CARTETHYIA_RESONATOR: Resonator = Resonator {
    forms: &[(&MANIFEST, Body::FemaleZ)],
    gear: Gear { name: "Cartethyia", on_cast: Some(sync_shadows), ..PIECE },
    // matrix: Some(&MATRIX),
    ..resonator!(1409, "Cartethyia")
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
    ..LOADOUT
};
