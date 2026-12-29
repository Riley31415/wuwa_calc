use crate::buffs;
use crate::buffs::B1409;
use crate::bullets::F1409;
use crate::cooldowns::K1409;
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

static SWORD_OF_DIVINITY: Effect = Effect {
    name: "Cartethyia: Sword of Divinity's Shadow",
    rows: rows(&[buff(1409001022), bullet(140901001)]),
    duration: F1409.lasts(140901001),
    ..BUFF
};
static SWORD_OF_DISCORD: Effect = Effect {
    name: "Cartethyia: Sword of Discord's Shadow",
    rows: rows(&[buff(1409001023), bullet(140901003)]),
    duration: F1409.lasts(140901003),
    ..BUFF
};
static SWORD_OF_VIRTUE: Effect = Effect {
    name: "Cartethyia: Sword of Virtue's Shadow",
    rows: rows(&[buff(1409001021), bullet(140901002)]),
    duration: F1409.lasts(140901002),
    ..BUFF
};
const SWORDS: [E; 3] = [&SWORD_OF_VIRTUE, &SWORD_OF_DIVINITY, &SWORD_OF_DISCORD];
const LEAVES_DISCORD: &[Change] = &[Change { gives: &[own(&SWORD_OF_DISCORD)], ..CHANGE }];
const TAKES_DISCORD: &[Change] = &[Change { takes: &[own(&SWORD_OF_DISCORD)], ..CHANGE }];

static MANIFEST: Effect = Effect {
    name: "Cartethyia: Manifest",
    rows: rows(&[buff(1409001004)]),
    duration: B1409.lasts(1409001004),
    lost_with_it: &[&MAY_TEMPEST_READY, &HEART_OF_VIRTUE, &MANDATE_OF_DIVINITY, &POWER_OF_DISCORD],
    ..BUFF
};
static MAY_TEMPEST_READY: Effect = Effect {
    name: "Fleurdelys: May Tempest Break the Tides Ready",
    rows: rows(&[skill(1409253)]),
    duration: Duration::Frames(K1409.stays_open(1409253)),
    lost_at_cast: Trigger::Action(&[&MAY_TEMPEST]),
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
static DC: Action = Action {
    label: "Sword to Carve My Forms",
    plays: &[play(M1409, "1409013 AM_Attack03_limitdodge")],
    cast_position: Grounded,
    ..ACTION
};
const HEAVY_ATTACK: Action = Action {
    bullets: &[
        Bullet { at: At::Hit(1), at_hit: TAKES_DISCORD, ..BULLET },
        Bullet { at: At::Hit(4), at_hit: LEAVES_DISCORD, ..BULLET },
    ],
    ..ACTION
};
static HA: Action = Action {
    label: "Sword to Carve My Forms",
    plays: &[play(M1409, "1409041 AM_Hattack")],
    cast_position: Grounded,
    ..HEAVY_ATTACK
};
static MIDAIR_HA: Action = Action {
    label: "Sword to Carve My Forms (Mid-Air)",
    plays: &[play(M1409, "1409042 AM_Hattack_Air")],
    cast_position: Midair,
    ..HEAVY_ATTACK
};

const RECALL: Bullet = Bullet {
    at: At::Frame(8),
    on_hit: Some(|f| {
        let recalled = SWORDS.iter().filter(|sword| f.is_held(sword)).count() as i32;
        if f.is_held(&S2) && recalled > 0 {
            f.reduce_cooldown(&SWORD_TO_BEAR, Time::frames(60 * recalled));
        }
        for (sword, blessing) in SWORDS.iter().zip([&HEART_OF_VIRTUE, &MANDATE_OF_DIVINITY, &POWER_OF_DISCORD]) {
            if f.is_held(sword) {
                f.revoke(sword);
                f.apply(blessing, 1);
            }
        }
    }),
    ..MARK
};
const PLUNGE: Action = Action {
    in_window: true,
    cast_position: Midair,
    end_position: Grounded,
    lacks: &[&MANIFEST],
    also: &[Input::SwapIn],
    bullets: &[RECALL],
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
    after: &[&BA3, &DC],
    cast_position: Grounded,
    bullets: &[
        Bullet {
            at: At::Hit(4),
            at_hit: &[Change { takes: &[own(&SWORD_OF_DIVINITY)], gives: &[enemy(&EROSION)], ..CHANGE }],
            ..BULLET
        },
        Bullet {
            at: At::Frame(47),
            commit: Some(11),
            at_hit: &[Change { gives: &[own(&SWORD_OF_DIVINITY)], ..CHANGE }],
            ..MARK
        },
    ],
    ..BASIC_ATTACK
};
const ONE_SHADOW: Action =
    Action { label: "Plunging Attack (1 Sword Shadow)", plays: &[play(M1409, "1409021 AM_AirAttack_End2")], ..PLUNGE };
static PLUNGE1: Action = Action { holds: &[&SWORD_OF_VIRTUE], ..ONE_SHADOW };
static PLUNGE1_DIVINITY: Action = Action { form_of: Some(&PLUNGE1), holds: &[&SWORD_OF_DIVINITY], ..ONE_SHADOW };
static PLUNGE1_DISCORD: Action = Action { form_of: Some(&PLUNGE1), holds: &[&SWORD_OF_DISCORD], ..ONE_SHADOW };
const TWO_SHADOWS: Action = Action {
    label: "Plunging Attack (2 Sword Shadows)",
    plays: &[play(M1409, "1409021 AM_AirAttack_End3")],
    input_priority: 2,
    ..PLUNGE
};
static PLUNGE2: Action = Action { holds: &[&SWORD_OF_VIRTUE, &SWORD_OF_DIVINITY], ..TWO_SHADOWS };
static PLUNGE2_VIRTUE_DISCORD: Action =
    Action { form_of: Some(&PLUNGE2), holds: &[&SWORD_OF_VIRTUE, &SWORD_OF_DISCORD], ..TWO_SHADOWS };
static PLUNGE2_DIVINITY_DISCORD: Action =
    Action { form_of: Some(&PLUNGE2), holds: &[&SWORD_OF_DIVINITY, &SWORD_OF_DISCORD], ..TWO_SHADOWS };
static PLUNGE3: Action = Action {
    label: "Plunging Attack (3 Sword Shadows)",
    plays: &[play(M1409, "1409021 AM_AirAttack_End4")],
    input_priority: 3,
    holds: &SWORDS,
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
            at_hit: &[Change { takes: &[own(&SWORD_OF_VIRTUE)], gives: &[enemy(&EROSION).n(2)], ..CHANGE }],
            ..BULLET
        },
        Bullet {
            at: At::Frame(45),
            commit: Some(4),
            at_hit: &[Change { gives: &[own(&SWORD_OF_VIRTUE)], ..CHANGE }],
            ..MARK
        },
    ],
    ..ACTION
};
static SWORD_TO_MARK: Action = Action {
    label: "Sword to Mark Tide's Trace",
    plays: &[play(M1409, "1409061 AM_QTE")],
    lacks: &[&MANIFEST],
    bullets: &[
        Bullet { at: At::Hit(4), at_hit: &[Change { gives: &[enemy(&EROSION).n(2)], ..CHANGE }], ..BULLET },
        Bullet { at: At::Frame(6), at_hit: LEAVES_DISCORD, ..MARK },
        Bullet { at: At::Frame(60), commit: Some(35), at_hit: TAKES_DISCORD, ..MARK },
        Bullet { at: At::Frame(67), commit: Some(35), at_hit: LEAVES_DISCORD, ..MARK },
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
    cast_position: Grounded,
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
    cast_position: Midair,
    end_position: Grounded,
    ..IN_MANIFEST
};
static MIDAIR_TEMPEST3_TAP: Action = Action {
    input_priority: 1,
    after: &[&MIDAIR_TEMPEST2],
    cast_position: Midair,
    holds: &[&MANIFEST],
    ..on_input(&MIDAIR_TEMPEST3, Input::Basic)
};
static TEMPEST_HEAVY: Action = Action {
    label: "Tempest",
    plays: &[play(M1409, "1409211 AM_HAtt01")],
    cast_position: Grounded,
    in_window: true,
    ..IN_MANIFEST
};
static TEMPEST_ENHANCED: Action = Action {
    label: "Tempest (Enhanced)",
    plays: &[play(M1409, "1409212 AM_AttackH_chracter")],
    after: &[&TEMPEST_HEAVY],
    cast_position: Grounded,
    in_window: true,
    bullets: &[FLEURDELYS_EROSION],
    ..IN_MANIFEST
};
static UPWARD_CUT_AFTER_HEAVY: Action = Action {
    input_priority: 1,
    after: &[&TEMPEST_ENHANCED],
    in_window: true,
    cast_position: Grounded,
    holds: &[&MANIFEST],
    ..on_input(&UPWARD_CUT, Input::Basic)
};

static SWORD_TO_ANSWER: Action = Action {
    label: "Sword to Answer Waves' Call",
    plays: &[play(M1409, "1409253 AM_DAttack02")],
    end_position: Midair,
    effect: Effect { at_cast: &[Change { gives: &[own(&MAY_TEMPEST_READY)], ..CHANGE }], ..BUFF },
    ..IN_MANIFEST
};
static MAY_TEMPEST: Action = Action {
    label: "May Tempest Break the Tides",
    plays: &[play(M1409, "1409252 AM_DAttack03_End")],
    input_priority: 2,
    holds: &[&MAY_TEMPEST_READY],
    end_position: Grounded,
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
    cast_position: Grounded,
    ..IN_MANIFEST
};
static TEMPEST3: Action = Action {
    label: "Tempest 3",
    plays: &[play(M1409, "1409203 AM_Attack03")],
    after: &[&TEMPEST2, &MIDAIR_TEMPEST3, &MAY_TEMPEST],
    cast_position: Grounded,
    ..IN_MANIFEST
};
static TEMPEST3_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&MANIFEST], ..on_input(&TEMPEST3, Input::SwapIn) };
static TEMPEST4: Action = Action {
    label: "Tempest 4",
    plays: &[play(M1409, "1409204 AM_Attack04")],
    after: &[&TEMPEST3, &TEMPEST_DODGE_COUNTER],
    cast_position: Grounded,
    ..IN_MANIFEST
};
static TEMPEST5: Action = Action {
    label: "Tempest 5",
    plays: &[play(M1409, "1409225 AM_Attack05_plus")],
    after: &[&TEMPEST4],
    cast_position: Grounded,
    bullets: &[FLEURDELYS_EROSION, Bullet { at: At::Hit(2), ..EROSION_BURST }],
    ..IN_MANIFEST
};

static KNIGHTS_PRAYERS: Action = Action {
    label: "A Knight's Heartfelt Prayers",
    element: AERO,
    scaling: Scaling::Hp,
    kind: LIBERATION,
    plays: &[play(M1409, "1409052 AM_Bust01_Air")],
    lacks: &[&MANIFEST],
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
    effect: Effect { apply: Some(|f, row| row.add(Amp, 20.0 * f.enemy_stacks(&EROSION).min(5) as f64, ANY)), ..BUFF },
    ..ACTION
};
static OUTRO_SKILL: Action = Action {
    label: "Wind's Divine Blessing",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[team(&WINDS_DIVINE_BLESSING)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static CARTETHYIA_BREAK: Action = Action { input_priority: 0, lacks: &[&MANIFEST], ..tune_break(91, 70, SWORD_BREAK) };
static FLEURDELYS_BREAK: Action =
    Action { input_priority: 0, holds: &[&MANIFEST], ..tune_break(94, 64, BROADBLADE_BREAK) };

static HEART_OF_VIRTUE: Effect = Effect {
    name: "Cartethyia: Heart of Virtue",
    rows: rows(&[buff(1409001031), buff(1409201001), buff(1409201011)]),
    ..BUFF
};
static MANDATE_OF_DIVINITY: Effect = Effect {
    name: "Cartethyia: Mandate of Divinity",
    rows: rows(&[buff(1409001032), buff(1409201002), buff(1409201012), buff(1409201022)]),
    stats: &[B1409.line(1409201012)],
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
static POWER_OF_DISCORD: Effect =
    Effect { name: "Cartethyia: Power of Discord", rows: rows(&[buff(1409001033), buff(1409201003)]), ..BUFF };

static INHERENT_1: Effect = Effect {
    name: "Inherent: A Heart's Truest Wishes",
    rows: rows(&[buff(1409401096)]),
    every_cast: Some(|f| {
        let who = f.who;
        for other in (0..f.team()).filter(|&i| i != who) {
            f.apply_on(other, &TRUEST_WISHES, 1);
        }
    }),
    ..PIECE
};
const ROVER_AERO: u32 = 1406;
static TRUEST_WISHES: Effect = Effect {
    name: "Inherent: A Heart's Truest Wishes",
    rows: rows(&[buff(1409401095), buff(1409401098), buff(1409200004)]),
    stats: &[B1409.line(1409401095)],
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Liberation]), Trigger::If(|f| f.me().resonator.id == ROVER_AERO)]),
        gains: &[(Forte2, 25.0)],
        ..CHANGE
    }],
    ..BUFF
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Wind's Indelible Imprint",
    rows: rows(&[
        buff(1409302101),
        buff(1409302201),
        buff(1409302301),
        buff(1409302401),
        buff(1409302501),
        buff(1409302601),
    ]),
    apply: Some(|f, row| {
        const BY_STACKS: [StatLine; 6] = [
            B1409.line(1409302101),
            B1409.line(1409302201),
            B1409.line(1409302301),
            B1409.line(1409302401),
            B1409.line(1409302501),
            B1409.line(1409302601),
        ];
        let held = f.enemy_stacks(&EROSION) as usize;
        if held > 0 {
            let (kind, amount, on) = BY_STACKS[held.min(6) - 1];
            row.add(kind, amount, on);
        }
    }),
    ..PIECE
};
static WINDS_DIVINE_BLESSING: Effect = Effect {
    name: "Cartethyia: Outro",
    when: Trigger::All(&[
        Trigger::Active,
        Trigger::Not(&Trigger::Held(&CARTETHYIA_RESONATOR.effect)),
        Trigger::If(Fight::has_negative_status),
    ]),
    ..B1409.buff(1409401094)
};

static S1: Effect = Effect {
    name: "Cartethyia S1: Crown Destined by Fate",
    rows: rows(&[buff(1409401051)]),
    on_cast: Some(|f| crown(f, f.forte(2) + f.press.gives[Forte2])),
    on_after_hit: Some(|f| crown(f, f.forte(2))),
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
static CONVICTION_REACHED: Effect = Effect {
    rows: rows(&[buff(1409401004), buff(1409401005), buff(1409401006), buff(1409401007)]),
    max_stacks: 4,
    ..BUFF
};
const AS_FLEURDELYS: Trigger = Trigger::Any(&[Trigger::Held(&MANIFEST), Trigger::Action(&[&BLADE_OF_HOWLING_SQUALL])]);
static CROWN_OF_FATE: Effect = Effect {
    name: "Cartethyia S1: Crown Destined by Fate",
    duration: Duration::By(|f, _| match f.left(f.who, &CROWN_OF_FATE) {
        Time::NONE => Time::frames(60 * 15),
        left => left,
    }),
    when: AS_FLEURDELYS,
    lost_at_end: Trigger::Action(&[&BLADE_OF_HOWLING_SQUALL]),
    ..B1409.buff(1409401008)
};
static S2: Effect = Effect {
    name: "Cartethyia S2: Blade Broken by Tempest",
    rows: rows(&[sequence(2), buff(1409402001), buff(1409402002), buff(1409402003)]),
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
static BROKEN_BLADE: Effect = Effect {
    name: "Cartethyia S2: Blade Broken by Tempest",
    rows: rows(&[buff(1409402012), bullet(140990005)]),
    on_after_hit: Some(|f| {
        f.apply_on(f.enemy(), &EROSION, 3);
        queue_erosion(f);
        f.revoke(&BROKEN_BLADE);
    }),
    ..BUFF
};
static S3: Effect = Effect {
    name: "Cartethyia S3: Prisoner Hanged in the Tower",
    rows: rows(&[sequence(3), buff(1409303012)]),
    stats: &[(MulMv, 100.0, ANY)],
    when: Trigger::Action(&[&BLADE_OF_HOWLING_SQUALL]),
    ..PIECE
};
static S4: Effect = Effect {
    name: "Cartethyia S4: Sacrifice Made for Salvation",
    rows: rows(&[buff(1409405001)]),
    every_hit: Some(|f| {
        if NEGATIVE_STATUSES.iter().any(|status| f.applied_by(status, f.active) > 0) {
            f.apply_on(f.team(), &SACRIFICE, 1);
        }
    }),
    ..PIECE
};
static SACRIFICE: Effect = Effect {
    name: "Cartethyia S4: Sacrifice Made for Salvation",
    ..buffs!(B1409, 1409405002, 1409405003, 1409405004, 1409405005, 1409405006, 1409405007)
};
static S5: Effect = Effect { name: "Cartethyia S5: Hope Reshaped in Storms", ..PIECE };
static S6: Effect = Effect {
    name: "Cartethyia S6: Freedom Found in Storm's Wake",
    rows: rows(&[buff(1409406001), buff(1409406021), buff(1409406022)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&SWORD_TO_MARK, &SWORD_TO_CALL, &KNIGHTS_PRAYERS, &BLADE_OF_HOWLING_SQUALL]),
        gives: &[own(&STORMS_WAKE)],
        ..CHANGE
    }],
    stats: &[B1409.line(1409406021)],
    when: AS_FLEURDELYS,
    ..PIECE
};
static STORMS_WAKE: Effect = Effect {
    name: "Cartethyia S6: Freedom Found in Storm's Wake",
    rows: rows(&[buff(1409406011), buff(1409406013)]),
    duration: B1409.lasts(1409406011),
    every_hit: Some(|f| {
        if f.applied_by(&EROSION, f.active) > 0 && f.enemy_stacks(&EROSION) >= f.enemy_max(&EROSION) {
            queue_erosion(f);
        }
    }),
    ..BUFF
};

// static MATRIX: Effect = Effect { name: "Cartethyia: Matrix Buff", stats: matrix_stats!(25.0), ..PIECE };
pub static CARTETHYIA_RESONATOR: Resonator = Resonator {
    forms: &[(&MANIFEST, Body::FemaleZ)],
    effect: Effect {
        name: "Cartethyia",
        on_cast: Some(|f| {
            if f.press.cast == Cast::AirDodge
                && let Some(stage) = [&MIDAIR_TEMPEST1, &MIDAIR_TEMPEST2].into_iter().find(|stage| f.after(stage))
            {
                f.chain_as(stage.press());
            }
        }),
        ..PIECE
    },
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
