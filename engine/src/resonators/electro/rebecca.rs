use crate::buffs;
use crate::buffs::B1308;
use crate::cooldowns::{K1308, P1308};
use crate::echoes::echo::INSTA_SUMMON;
use crate::echoes::jinzhou::*;
use crate::echoes::lahairoi::{
    ADAM_SMASHER_MAINSLOT, HYVATIA, HYVATIA_MAINSLOT, NEONLIGHT_LEAP, REEL, SHATTERED_DREAMS,
};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::SWORN_VIGIL;
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::gear::{Loaded, keep};
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five, mixed};
use crate::weapons::pistol::SKULL_THRASHER;
use crate::weapons::standard::{PHASIC_HOMOGENIZER, STATIC_MIST};

const LUCY: u32 = 1511;
const FULL_HOT_HAND: f64 = 120.0;
const REBECCA_ACTION: Action = Action { renames: &[(Forte2, Kind::None), (Forte3, Kind::None)], ..ACTION };
const IN_HUNTRESS: Action = Action { holds: &[&HUNTRESS], ..REBECCA_ACTION };
const IN_GUTS: Action = Action { holds: &[&GUTS], ..REBECCA_ACTION };
const HUNTRESS_BASIC: Action = Action { input_priority: 1, ..IN_HUNTRESS };
const GUTS_BASIC: Action = Action { input_priority: 1, ..IN_GUTS };

static HUNTRESS: Effect = Effect {
    name: "Rebecca: Huntress",
    rows: rows(&[buff(1308301001), buff(1308700001)]),
    stats: &[B1308.line(1308700001)],
    when: Trigger::Not(&Trigger::Held(&A_GIRL)),
    ..BUFF
};
static GUTS: Effect = Effect {
    name: "Rebecca: Guts",
    rows: rows(&[buff(1308301002), buff(1308700002)]),
    stats: &[B1308.line(1308700002)],
    when: Trigger::Not(&Trigger::Held(&A_GIRL)),
    ..BUFF
};
const TO_GUTS: &[Change] = &[Change { takes: &[own(&HUNTRESS)], gives: &[own(&GUTS)], ..CHANGE }];
const TO_HUNTRESS: &[Change] = &[Change { takes: &[own(&GUTS)], gives: &[own(&HUNTRESS)], ..CHANGE }];
const fn changes_gun(frame: i32, to: &'static [Change]) -> Bullet {
    Bullet { at: At::Frame(frame), element: NONE, kind: NONE, subtype: NONE, at_hit: to, ..BULLET }
}

static HUNTRESS1: Action = Action {
    plays: &[play(M1308, "1308101 AM_Attack01_S")],
    cast_position: Grounded,
    lacks: &[&GUTS],
    input_priority: 0,
    also: &[Input::SwapIn],
    ..HUNTRESS_BASIC
};
static HUNTRESS2: Action =
    Action { plays: &[play(M1308, "1308102 AM_Attack02_S")], after: &[&HUNTRESS1], ..HUNTRESS_BASIC };
static HUNTRESS3: Action =
    Action { plays: &[play(M1308, "1308103 AM_Attack03_S_02")], after: &[&HUNTRESS2], ..HUNTRESS_BASIC };
static HUNTRESS_HA: Action = Action {
    plays: &[play(M1308, "1308111 AM_Attack_Hold01_S")],
    cast_position: Grounded,
    lacks: &[&MK31_HMG],
    effect: Effect {
        on_cast: Some(|f| {
            if f.after(&HUNTRESS_DODGE) || f.after(&COMIN_IN_HOT_HUNTRESS) {
                f.add_stamina(2000.0);
            }
        }),
        ..BUFF
    },
    ..IN_HUNTRESS
};
static EAT_LEAD_HUNTRESS: Action = Action {
    input: Input::BasicHold,
    plays: &[play(M1308, "1308114 AM_Attack_Hold01_S_End")],
    after: &[&HUNTRESS_HA],
    input_priority: 2,
    ..IN_HUNTRESS
};
static HUNTRESS_PLUNGE: Action = Action {
    plays: &[play(M1308, "1308131 AM_AirAttack_End_S midair")],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 0,
    also: &[Input::SwapIn],
    ..HUNTRESS_BASIC
};

static BA1: Action = Action {
    plays: &[play(M1308, "1308001 AM_Attack01_M")],
    cast_position: Grounded,
    input_priority: 0,
    also: &[Input::SwapIn],
    ..GUTS_BASIC
};
static BA2: Action = Action { plays: &[play(M1308, "1308002 AM_Attack02_M")], after: &[&BA1], ..GUTS_BASIC };
static BA3: Action = Action { plays: &[play(M1308, "1308003 AM_Attack03_M")], after: &[&BA2], ..GUTS_BASIC };
static HA: Action = Action {
    plays: &[play(M1308, "1308011 AM_Attack_Hold_M")],
    cast_position: Grounded,
    lacks: &[&MK31_HMG],
    ..IN_GUTS
};
static PLUNGE: Action = Action {
    plays: &[play(M1308, "1308031 AM_AirAttack_End_M midair")],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    ..GUTS_BASIC
};

static SKILL_COOLDOWN: Cooldown = K1308.cooldown(1308121);
static ITS_BIG_BOOMIN_TIME: Action = Action {
    plays: &[play(M1308, "1308121 AM_Skill02")],
    shared_cooldown: Some(&SKILL_COOLDOWN),
    bullets: &[changes_gun(46, TO_GUTS)],
    cast_position: Grounded,
    ..IN_HUNTRESS
};
static COME_N_GET_ME: Action = Action {
    plays: &[play(M1308, "1308021 AM_Skill01_Start01")],
    end_position: Grounded,
    shared_cooldown: Some(&SKILL_COOLDOWN),
    bullets: &[changes_gun(40, TO_HUNTRESS)],
    cast_position: Grounded,
    ..IN_GUTS
};

const fn hack_cooldown(rows: Rows) -> Effect {
    Effect { rows, duration: P1308.cooldown_of(rows), ..BUFF }
}
fn hack_every_3s(f: &mut Fight, cooldown: E) {
    if !f.is_held(cooldown) {
        f.apply(cooldown, 1);
        lay_shifting(f, &HACK_SHIFTING);
    }
}
const FULL_FORTE: Action =
    Action { node: Node::Forte, input_priority: 1, needs: &[Need::Least(Forte1, 12000.0)], ..REBECCA_ACTION };
const FORTY_HOT_HAND: &[(Kind, f64)] = &[(Forte2, 40.0)];
static RAT_TAT_TAT_COOLDOWN: Effect =
    Effect { name: "Rebecca: Rat-tat-tat! (Hack cooldown)", ..hack_cooldown(rows(&[passive(1308700017)])) };
static RAT_TAT_TAT_HUNTRESS: Action = Action {
    plays: &[play(M1308, "1308112 AM_Attack_Hold_S_Ex")],
    cast_position: Grounded,
    lacks: &[&MK31_HMG],
    bullets: &[Bullet {
        at: At::Hit(5),
        gives: FORTY_HOT_HAND,
        at_hit: &[Change { when: Trigger::Held(&S6), plays: &[&RAT_TAT_TAT_STRIKE], ..CHANGE }],
        ..BULLET
    }],
    holds: &[&HUNTRESS],
    effect: Effect { on_hit: Some(|f| hack_every_3s(f, &RAT_TAT_TAT_COOLDOWN)), ..BUFF },
    ..FULL_FORTE
};
static BANG_BANG_BANG_COOLDOWN: Effect =
    Effect { name: "Rebecca: Bang-bang-bang! (Hack cooldown)", ..hack_cooldown(rows(&[passive(1308700018)])) };
static BANG_BANG_BANG_GUTS: Action = Action {
    plays: &[play(M1308, "1308012 AM_Attack_Hold_M_Ex")],
    cast_position: Grounded,
    lacks: &[&MK31_HMG],
    bullets: &[Bullet {
        at: At::Hit(1),
        gives: FORTY_HOT_HAND,
        at_hit: &[Change { when: Trigger::Held(&S6), plays: &[&BANG_BANG_BANG_STRIKE], ..CHANGE }],
        ..BULLET
    }],
    holds: &[&GUTS],
    effect: Effect { on_hit: Some(|f| hack_every_3s(f, &BANG_BANG_BANG_COOLDOWN)), ..BUFF },
    ..FULL_FORTE
};

static MK31_HMG: Effect = Effect {
    name: "Rebecca: Mk. 31 HMG",
    rows: rows(&[buff(1308301003), buff(1308301004)]),
    duration: Duration::Frames(570),
    lost_at_cast: Trigger::Action(&[&BOOM_FIREWORKS]),
    ..BUFF
};
static PARTY_TIL_DAWN: Action = Action {
    plays: &[play(M1308, "1308301 AM_Burst01")],
    effect: Effect { at_cast: &[Change { gives: &[own(&MK31_HMG)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..REBECCA_ACTION
};
const fn shots<const N: usize>(frames: [i32; N], shot: Bullet) -> [Bullet; N] {
    let mut out = [shot; N];
    let mut n = 0;
    while n < N {
        out[n].at = At::Frame(frames[n]);
        n += 1;
    }
    out
}
const fn hmg_shot(bullet: &str) -> Bullet {
    let hit = play(M1308, bullet).hits[0];
    Bullet { mv: Some(hit.mv), gives: hit.gives, ..BULLET }
}
// The gun shoots every 12 frames, inside the time stop its ability holds until BOOM_FIREWORKS!
const fn volley(frames: i32) -> Action {
    const LOADED: &[E] = &[&MK31_HMG];
    Action {
        input: Input::Liberation,
        element: ELECTRO,
        scaling: Scaling::Atk,
        cast: Cast::Liberation,
        kind: BASIC,
        cast_priority: 10,
        end_skill: Some(frames),
        blocks: Blocks { swap: Some(frames), ..BLOCKS },
        timestop: Some((0, frames)),
        motion_stop: Some((0, frames)),
        holds: LOADED,
        ..REBECCA_ACTION
    }
}
static VOLLEY1: Action = Action {
    name: named("Mk. 31 HMG x5"),
    after: &[&PARTY_TIL_DAWN],
    bullets: &shots([0, 12, 24, 36, 48], hmg_shot("bullet 1308201002")),
    ..volley(60)
};
static VOLLEY2: Action = Action {
    name: named("Mk. 31 HMG 1st Enhancement x5"),
    after: &[&VOLLEY1],
    bullets: &shots([0, 12, 24, 36, 48], hmg_shot("bullet 1308202002")),
    ..volley(60)
};
static VOLLEY3: Action = Action {
    name: named("Mk. 31 HMG 2nd Enhancement x10"),
    after: &[&VOLLEY2],
    bullets: &shots([0, 12, 24, 36, 48, 60, 72, 84, 96, 108], hmg_shot("bullet 1308203002")),
    ..volley(109)
};
static BOOM_COOLDOWN: Effect =
    Effect { name: "Rebecca: BOOM! Fireworks! (Hack cooldown)", ..hack_cooldown(rows(&[passive(1308700019)])) };
const BOOM_FIREWORKS_DEF: Action = Action {
    plays: &[play(M1308, "1308302 AM_BurstAttack_Ex")],
    holds: &[&MK31_HMG],
    effect: Effect { on_hit: Some(|f| hack_every_3s(f, &BOOM_COOLDOWN)), ..BUFF },
    ..REBECCA_ACTION
};
static BOOM_FIREWORKS: Action = Action { input: Input::Auto, after: &[&VOLLEY3], ..BOOM_FIREWORKS_DEF };
static BOOM_FIREWORKS_EARLY: Action =
    Action { input: Input::LiberationHold, form_of: Some(&BOOM_FIREWORKS), ..BOOM_FIREWORKS_DEF };

static YO_COOLDOWN: Effect = Effect {
    name: "Rebecca: Yo, It's Big Boomin' Time! (Hack cooldown)",
    ..hack_cooldown(rows(&[passive(1308700016)]))
};
static YO_ITS_BIG_BOOMIN_TIME: Action = Action {
    plays: &[play(M1308, "1308511 AM_QTE_S")],
    lacks: &[&GUTS],
    bullets: &[changes_gun(58, TO_GUTS)],
    effect: Effect { on_hit: Some(|f| hack_every_3s(f, &YO_COOLDOWN)), ..BUFF },
    ..REBECCA_ACTION
};
static HEY_COOLDOWN: Effect = Effect {
    name: "Rebecca: Hey, Leadhead, Come 'n' Get Me! (Hack cooldown)",
    ..hack_cooldown(rows(&[passive(1308700015)]))
};
static HEY_LEADHEAD_COME_N_GET_ME: Action = Action {
    plays: &[play(M1308, "1308501 AM_QTE_M_Start01")],
    bullets: &[changes_gun(32, TO_HUNTRESS)],
    effect: Effect { on_hit: Some(|f| hack_every_3s(f, &HEY_COOLDOWN)), ..BUFF },
    ..IN_GUTS
};
static COMIN_IN_HOT_HUNTRESS: Action = Action {
    name: named("Comin' in Hot!: Huntress"),
    plays: &[play(M1308, "1308412 AM_Dash_B_S_qte")],
    after: &[&COME_N_GET_ME, &HEY_LEADHEAD_COME_N_GET_ME],
    cast_position: Grounded,
    ..HUNTRESS_BASIC
};

static STREET_SMARTS: Effect = Effect {
    name: "Rebecca S1: Street Smarts",
    rows: rows(&[buff(1308403001)]),
    max_stacks: 3,
    duration: B1308.lasts(1308403001),
    ..BUFF
};
const TACTICAL_DODGE: Action = Action {
    node: Node::Normal,
    cast_position: Grounded,
    lacks: GROUND.lacks,
    effect: Effect {
        on_cast: Some(|f| {
            if f.is_held(&STREET_SMARTS) {
                f.remove(&STREET_SMARTS, 1);
                f.add_stamina(2000.0);
            }
        }),
        ..GROUND.effect
    },
    ..REBECCA_ACTION
};
const TACTICAL_DODGE_HUNTRESS_DEF: Action = Action {
    plays: &[play(M1308, "1308411 AM_Dash_B_S")],
    holds: &[&HUNTRESS],
    after: &[
        &HUNTRESS1,
        &HUNTRESS2,
        &HUNTRESS3,
        &HUNTRESS_HA,
        &EAT_LEAD_HUNTRESS,
        &COMIN_IN_HOT_HUNTRESS,
        &HUNTRESS_DODGE,
        &ITS_BIG_BOOMIN_TIME,
        &COME_N_GET_ME,
        &YO_ITS_BIG_BOOMIN_TIME,
        &HEY_LEADHEAD_COME_N_GET_ME,
    ],
    ..TACTICAL_DODGE
};
static HUNTRESS_DODGE: Action = TACTICAL_DODGE_HUNTRESS_DEF;
static HUNTRESS_DODGE_FORWARD: Action =
    Action { name: noted("Forward"), form_of: Some(&HUNTRESS_DODGE), ..TACTICAL_DODGE_HUNTRESS_DEF };
const TACTICAL_DODGE_GUTS_GROUNDDODGE_DEF: Action = Action {
    plays: &[play(M1308, "1308401 AM_Dash_B_M")],
    holds: &[&GUTS],
    after: &[
        &BA1,
        &BA2,
        &BA3,
        &GUTS_DODGE,
        &ITS_BIG_BOOMIN_TIME,
        &COME_N_GET_ME,
        &YO_ITS_BIG_BOOMIN_TIME,
        &HEY_LEADHEAD_COME_N_GET_ME,
    ],
    keeps_chain: true,
    ..TACTICAL_DODGE
};
static GUTS_DODGE: Action = TACTICAL_DODGE_GUTS_GROUNDDODGE_DEF;
static GUTS_DODGE_FORWARD: Action =
    Action { name: noted("Forward"), form_of: Some(&GUTS_DODGE), ..TACTICAL_DODGE_GUTS_GROUNDDODGE_DEF };

const LUCY_NEXT: Trigger = Trigger::If(|f| f.members[f.next].resonator.id == LUCY);
static PREEM_CHOOM: Action = Action {
    name: named("Preem Choom"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect {
        at_cast: &[
            Change { when: LUCY_NEXT, gives: &[team(&TURRET_LUCY).n(8)], ..CHANGE },
            Change { when: Trigger::Not(&LUCY_NEXT), gives: &[team(&TURRET).n(27)], ..CHANGE },
            Change { gives: &[qte(&EDGERUNNER_BONDS)], ..CHANGE },
        ],
        ..BUFF
    },
    ..REBECCA_ACTION
};
const TURRET_SHOT_DEF: Action = Action { name: named("Outro - Preem Choom: Turret"), field: true, ..REBECCA_ACTION };
const fn one_shot(play: Play) -> [Hit; 1] {
    [Hit { at: 0, ..play.hits[0] }]
}
const TURRET_PLAY: Play = play(M1308, "13080009 AM_Burst01_Sp");
const TURRET_LUCY_PLAY: Play = play(M1308, "13080009 AM_Burst01_Sp02");
static TURRET_SHOT: Action =
    Action { plays: &[Play { hits: &one_shot(TURRET_PLAY), ..TURRET_PLAY }.apart()], ..TURRET_SHOT_DEF };
static TURRET_SHOT_LUCY: Action = Action {
    name: named("Outro - Preem Choom: Turret").note("Enhanced"),
    plays: &[Play { hits: &one_shot(TURRET_LUCY_PLAY), ..TURRET_LUCY_PLAY }.apart()],
    ..TURRET_SHOT_DEF
};
// A shot every 12 frames and its own 3.6 of hitlag, until the turret's buff (14s, 4s for Lucy) ends it: 54 shots, or 16.
const TURRET_TICK: Tick = Tick {
    every: Every::Frames(31),
    fire: Fire::Play(&TURRET_SHOT),
    hits: 2,
    owner: Some(&REBECCA_RESONATOR),
    spends: true,
    field: true,
    ..TICK
};
static TURRET: Effect = Effect {
    name: "Rebecca: Outro Turret",
    rows: rows(&[buff(1308405001)]),
    max_stacks: 27,
    tick: Some(TURRET_TICK),
    ..BUFF
};
static TURRET_LUCY: Effect = Effect {
    name: "Rebecca: Outro Turret (Lucy)",
    rows: rows(&[buff(1308405002)]),
    max_stacks: 8,
    tick: Some(Tick { fire: Fire::Play(&TURRET_SHOT_LUCY), ..TURRET_TICK }),
    ..BUFF
};
static EDGERUNNER_BONDS: Effect = Effect {
    name: "Rebecca: Outro - Edgerunner Bonds",
    rows: rows(&[buff(2002204602), buff(2002204603), buff(2002204608), buff(2002204609)]),
    at_cast: &[Change {
        when: Trigger::If(|f| f.me().resonator.id == LUCY),
        gives: &[own(&OVERLIMIT).n(70)],
        ..CHANGE
    }],
    tick: Some(Tick {
        every: Every::By(
            |f| if f.stacks_of(&OVERLIMIT) >= 70 { Time::NONE } else { const { B1308.period(2002204609) } },
        ),
        fire: Fire::Now(|f| {
            if f.stacks_of(&OVERLIMIT) < 70 {
                f.apply(&OVERLIMIT, 1);
            }
        }),
        ..B1308.ticks(2002204609)
    }),
    lost_with_it: &[&OVERLIMIT],
    ..B1308.buff(2002204602)
};
static OVERLIMIT: Effect = Effect { name: "Rebecca: Outro - Overlimit", lost_on_swap: true, ..B1308.buff(2002204606) };

static MELTDOWN_COOLDOWN: Effect =
    Effect { rows: rows(&[buff(1308700012)]), duration: B1308.lasts(1308700012), ..BUFF };
static MELTDOWN: Action = Action {
    name: named("Meltdown"),
    input: Input::None,
    cast: Cast::HackResponse,
    node: Node::Forte,
    scaling: Scaling::Tune,
    end_skill: Some(0),
    plays: &[play(M1308, "damage 1308090001").apart()],
    ..REBECCA_ACTION
};

static A_GIRL: Effect = Effect {
    name: "Rebecca: A Girl Gets What She Wants!",
    rows: rows(&[buff(1308102002), buff(1308700003), buff(1308700004), buff(1308904001), buff(1308904002)]),
    duration: Duration::Frames(60 * 12),
    pays: &[
        Pay {
            when: Trigger::Not(&Trigger::Held(&S4)),
            stats: &[B1308.line(1308700003), B1308.line(1308700004)],
            ..PAY
        },
        Pay { when: Trigger::Held(&S4), stats: &[B1308.line(1308904001), B1308.line(1308904002)], ..PAY },
    ],
    on_hit: Some(|f| {
        let hot_hand = f.hit().map_or(0.0, |hit| hit.gives[Forte2]);
        if hot_hand > 0.0 {
            f.gain(&[(Forte2, -hot_hand)]);
        }
    }),
    tick: Some(Tick { fire: Fire::Now(|f| f.gain(&[(Forte2, -2.0)])), ..B1308.ticks(1308102002) }),
    ..BUFF
};
fn refills(f: &Fight) -> bool {
    !f.is_held(&A_GIRL) && f.forte(2) < FULL_HOT_HAND
}
static HOT_HAND: Effect = Effect {
    name: "Rebecca: Hot Hand (regen)",
    rows: rows(&[buff(1308102001)]),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            if refills(f) {
                f.gain(&[(Forte2, HOT_HAND_A_TICK)]);
            }
        }),
        ..B1308.ticks(1308102001)
    }),
    ..BUFF
};
const HOT_HAND_A_TICK: f64 = 2.0;
const HOT_HAND_EVERY: Time = B1308.period(1308102001);
// Her rotations open on a full Hot Hand. S3's Intros fill it, once the last one is spent.
fn until_hot_hand(f: &Fight, next: P) -> Option<Wait> {
    if next.cast != Cast::Intro {
        return None;
    }
    let her = f.member_of(&REBECCA_RESONATOR);
    let spending = f.stacks_on(her, &A_GIRL) > 0;
    let missing = if f.stacks_on(her, &S3) > 0 {
        0.0
    } else if spending {
        FULL_HOT_HAND
    } else {
        FULL_HOT_HAND - f.members[her].bars[Forte2]
    };
    let ticks = (missing / HOT_HAND_A_TICK).ceil() as i32;
    let mut full_in = f.left(her, &A_GIRL);
    if ticks > 0 {
        full_in += Time::units(HOT_HAND_EVERY.in_units() * ticks) - f.progress(&f.held(her, &HOT_HAND)?);
    }
    let frames = f.clock.game + full_in.due() - f.clock.game_of(f.free_at());
    (full_in.is_some() && frames > 0).then(|| Wait::game(frames, Reason::Named("Hot Hand")))
}

static TAG_YOURE_IT: Effect = Effect { name: "Inherent: Tag, You're It!", ..B1308.buff(1308800002) };
static TAG_YOURE_IT_TBB: Effect = Effect { name: "Inherent: Tag, You're It! (team)", ..B1308.buff(1308800005) };
const FORTE_HEAVIES: Trigger = Trigger::Action(&[&RAT_TAT_TAT_HUNTRESS, &BANG_BANG_BANG_GUTS]);
static INHERENT_1: Effect = Effect {
    name: "Inherent: Tag, You're It!",
    rows: rows(&[buff(1308800001), buff(1308800004), passive(1308800010)]),
    every_hit: Some(|f| {
        if f.applied(&HACK_SHIFTING) > 0 {
            f.apply_on(f.active, &TAG_YOURE_IT_TBB, 1);
        }
    }),
    at_cast: &[Change {
        when: Trigger::Any(&[Trigger::Applied(&[&A_GIRL]), FORTE_HEAVIES]),
        gives: &[own(&TAG_YOURE_IT)],
        ..CHANGE
    }],
    ..PIECE
};
static LEFT_AN_OPENING: Effect = Effect { name: "Inherent: Left an Opening!", ..B1308.buff(1308800009) };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Left an Opening!",
    rows: rows(&[buff(1308800008)]),
    at_cast: &[Change { when: Trigger::Action(&[&PARTY_TIL_DAWN]), gives: &[team(&LEFT_AN_OPENING)], ..CHANGE }],
    ..PIECE
};

static S1: Effect = Effect {
    name: "Rebecca S1: Try Not to Get in the Way!",
    rows: rows(&[sequence(1)]),
    stats: &[B1308.line(sequence(1))],
    when: Trigger::Action(&[
        &HUNTRESS1,
        &HUNTRESS2,
        &HUNTRESS3,
        &HUNTRESS_HA,
        &HUNTRESS_DODGE,
        &BA1,
        &BA2,
        &BA3,
        &GUTS_DODGE,
    ]),
    ..PIECE
};
static S2: Effect = Effect {
    name: "Rebecca S2: Oh, Hey Choom!",
    rows: rows(&[buff(1308902001), buff(1308902008)]),
    every_hit: Some(|f| {
        if f.applied(&HACK_SHIFTING) > 0 {
            f.apply_on(f.active, &OH_HEY_CHOOM_HACK, 1);
        }
    }),
    at_cast: &[Change {
        when: Trigger::Action(&[&YO_ITS_BIG_BOOMIN_TIME, &HEY_LEADHEAD_COME_N_GET_ME, &PARTY_TIL_DAWN]),
        gives: &[team(&OH_HEY_CHOOM)],
        ..CHANGE
    }],
    ..PIECE
};
static OH_HEY_CHOOM: Effect = Effect {
    name: "Rebecca S2: Oh, Hey Choom! (intro/lib)",
    ..buffs!(B1308, 1308902002, 1308902003, 1308902004, 1308902005, 1308902006, 1308902007)
};
static OH_HEY_CHOOM_HACK: Effect = Effect { name: "Rebecca S2: Oh, Hey Choom! (hack)", ..B1308.buff(1308902009) };
static S3: Effect = Effect {
    name: "Rebecca S3: Don't Sweat Your Six!",
    rows: rows(&[sequence(3)]),
    stats: &[B1308.line(sequence(3))],
    when: Trigger::Action(&[&VOLLEY1, &VOLLEY2, &VOLLEY3, &BOOM_FIREWORKS]),
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Intro]), Trigger::If(refills)]),
        gains: &[(Forte2, FULL_HOT_HAND)],
        ..CHANGE
    }],
    ..PIECE
};
static S4: Effect = Effect { name: "Rebecca S4: Got Ya Covered!", ..PIECE };
static S5: Effect = Effect {
    name: "Rebecca S5: Dreamin' on the Edge",
    rows: rows(&[buff(1308905001)]),
    grants: &[Change { when: Trigger::Inflicts(&[&HACK_SHIFTING]), gives: &[own(&DREAMIN_ON_THE_EDGE)], ..CHANGE }],
    ..PIECE
};
static DREAMIN_ON_THE_EDGE: Effect = Effect { name: "Rebecca S5: Dreamin' on the Edge", ..B1308.buff(1308905002) };
static S6: Effect = Effect {
    name: "Rebecca S6: Maybe, Just Maybe...",
    rows: rows(&[buff(1308906001)]),
    at_hit: &[Change {
        when: Trigger::All(&[FORTE_HEAVIES, Trigger::Not(&Trigger::Held(&A_GIRL))]),
        gains: &[(Forte2, 20.0)],
        ..CHANGE
    }],
    converts: &[Convert {
        from: BasicDmgBonus,
        per: B1308.raises(1308906001),
        to: (DmgBonus, BASIC),
        late: true,
        ..CONVERT
    }],
    ..PIECE
};
const fn last_shot(play: Play) -> [Hit; 1] {
    [Hit { at: 0, ..play.hits[play.hits.len() - 1] }]
}
const RAT_TAT_TAT_S6: Play = play(M1308, "1308112 AM_Attack_Hold_S_Ex 5701542f");
const BANG_BANG_BANG_S6: Play = play(M1308, "1308012 AM_Attack_Hold_M_Ex 5701542f");
static RAT_TAT_TAT_STRIKE: Action = Action {
    name: named("Forte Heavy - Rat-tat-tat!: Huntress").note("S6 Strike"),
    node: Node::Forte,
    plays: &[Play { hits: &last_shot(RAT_TAT_TAT_S6), ..RAT_TAT_TAT_S6 }.apart()],
    ..REBECCA_ACTION
};
static BANG_BANG_BANG_STRIKE: Action = Action {
    name: named("Forte Heavy - Bang-bang-bang!: Guts").note("S6 Strike"),
    node: Node::Forte,
    plays: &[Play { hits: &last_shot(BANG_BANG_BANG_S6), ..BANG_BANG_BANG_S6 }.apart()],
    ..REBECCA_ACTION
};

pub static REBECCA_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Rebecca",
        on_start: Some(|f| f.set_forte(2, FULL_HOT_HAND)),
        at_start: &[Change { gives: &[own(&HUNTRESS), own(&HOT_HAND), enemy(&TUNE_SHIFTABLE)], ..CHANGE }],
        on_cast: Some(|f| {
            let intro = f.casting(Cast::Intro);
            let full = f.forte(2) >= FULL_HOT_HAND || intro && f.is_held(&S3);
            if !full || f.is_held(&A_GIRL) || !intro && !f.casting(Cast::Skill) {
                return;
            }
            f.apply(&A_GIRL, 1);
            if f.is_held(&S1) {
                f.apply(&STREET_SMARTS, 3);
            }
            if intro {
                f.gain(&[(Forte1, 5000.0)]);
            }
        }),
        every_hit: Some(|f| {
            if broke_into(f, &HACK_INTERFERED) && f.stacks_on(f.enemy(), &MELTDOWN_COOLDOWN) == 0 {
                f.apply_on(f.enemy(), &MELTDOWN_COOLDOWN, 1);
                f.queue(&MELTDOWN);
            }
        }),
        ..PIECE
    },
    hold_before: Some(until_hot_hand),
    max_forte: Some([12000.0, FULL_HOT_HAND, 0.0]),
    ..resonator!(1308, "Rebecca")
};

static ADAM_SMASHER_REBECCA: Loaded<Action> = Loaded::new(|| {
    keep(Action {
        name: named("Adam Smasher"),
        mainslot: Some(&ADAM_SMASHER_MAINSLOT.effect),
        cooldown: Some(Time::frames(60 * 20)),
        input_priority: 1,
        holds: const { &[&REBECCA_RESONATOR.effect] },
        element: ELECTRO,
        scaling: Scaling::Atk,
        bullets: const {
            &shots(
                [32, 42, 48, 53, 56, 64, 70, 81, 84, 87, 95, 102, 106, 118, 123, 130],
                Bullet { commit: Some(0), mv: Some(1710.0), gives: &[(Energy, 23.0)], ..BULLET },
            )
        },
        ..INSTA_SUMMON
    })
});

const SMASHER: (&Loaded<Sonata>, i32) = (&SHATTERED_DREAMS, 1);
pub static REBECCA: Loadout = Loadout {
    id: 13081,
    resonator: &REBECCA_RESONATOR,
    weapons: &[&SKULL_THRASHER, &PHASIC_HOMOGENIZER, &STATIC_MIST],
    sets: &[
        mixed(&ADAM_SMASHER_MAINSLOT, [SMASHER, (&LINGERING_TUNES, 2), (&VOID_THUNDER, 2)]),
        mixed(&ADAM_SMASHER_MAINSLOT, [SMASHER, (&LINGERING_TUNES, 2), (&REEL, 2)]),
        mixed(&ADAM_SMASHER_MAINSLOT, [SMASHER, (&SWORN_VIGIL, 2), (&VOID_THUNDER, 2)]),
        mixed(&ADAM_SMASHER_MAINSLOT, [SMASHER, (&LINGERING_TUNES, 2), (&MOONLIT_CLOUDS, 2)]),
        mixed(&ADAM_SMASHER_MAINSLOT, [SMASHER, (&MOONLIT_CLOUDS, 2), (&VOID_THUNDER, 2)]),
        five(&HYVATIA_MAINSLOT, &NEONLIGHT_LEAP),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&STONEWALL_BRACER_MAINSLOT, &MOONLIT_CLOUDS).requires(&[&JINGRAN_RESONATOR]),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Electro3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::Basic, Sub::AtkPct, Sub::FlatAtk, Sub::Heavy]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Basic, Sub::AtkPct, Sub::FlatAtk, Sub::Heavy, Sub::Skill])
    },
    rotations: |_| {
        let finish = rotation![
            BANG_BANG_BANG_GUTS,
            HA,
            ADAM_SMASHER_REBECCA,
            HYVATIA,
            HERON.insta().then(DODGE),
            STONEWALL_BRACER_1.insta().then(DODGE),
            PARTY_TIL_DAWN,
            VOLLEY1,
            VOLLEY2,
            VOLLEY3,
            BOOM_FIREWORKS.insta(),
            PREEM_CHOOM,
        ];
        let first = rotation![
            YO_ITS_BIG_BOOMIN_TIME.first_intro(),
            HEY_LEADHEAD_COME_N_GET_ME.first_intro(),
            BA1.hit(1),
            DODGE,
            BA2,
            BA3,
            HA,
        ];
        let second = rotation![
            YO_ITS_BIG_BOOMIN_TIME,
            HEY_LEADHEAD_COME_N_GET_ME.commit(0).then(JUMP),
            HUNTRESS_PLUNGE,
            ITS_BIG_BOOMIN_TIME.commit(0).then(DODGE),
            BA1,
        ];
        vec![[first, finish.clone(), second, finish].concat()]
    },
    ..LOADOUT
};
