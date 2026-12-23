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
const REBECCA_ACTION: Action = Action {
    element: ELECTRO,
    scaling: Scaling::Atk,
    renames: &[(Forte2, Kind::None), (Forte3, Kind::None)],
    ..ACTION
};
const IN_HUNTRESS: Action = Action { holds: &[&HUNTRESS], ..REBECCA_ACTION };
const IN_GUTS: Action = Action { holds: &[&GUTS], ..REBECCA_ACTION };
const HUNTRESS_BASIC: Action = Action { cast: Cast::Basic, input_priority: 1, ..IN_HUNTRESS };
const GUTS_BASIC: Action = Action { cast: Cast::Basic, input_priority: 1, ..IN_GUTS };

static HUNTRESS: Gear = Gear { name: "Rebecca: Huntress", stats: &[(CritDmg, 30.0, ANY)], ..BUFF };
static GUTS: Gear = Gear { name: "Rebecca: Guts", stats: &[(DefIgnore, 15.0, ANY)], ..BUFF };
const TO_GUTS: &[Change] = &[Change { takes: &[own(&HUNTRESS)], gives: &[own(&GUTS)], ..CHANGE }];
const TO_HUNTRESS: &[Change] = &[Change { takes: &[own(&GUTS)], gives: &[own(&HUNTRESS)], ..CHANGE }];

const HBA1_DEF: Action = Action {
    label: "Huntress 1",
    plays: &[play(M1308, "1308101 AM_Attack01_S")],
    cast_position: Grounded,
    lacks: &[&GUTS],
    input_priority: 0,
    ..HUNTRESS_BASIC
};
static HBA1: Action = HBA1_DEF;
static HBA1_SWAP_IN: Action = Action { input: Input::SwapIn, form_of: Some(&HBA1), ..HBA1_DEF };
static HBA2: Action =
    Action { label: "Huntress 2", plays: &[play(M1308, "1308102 AM_Attack02_S")], after: &[&HBA1], ..HUNTRESS_BASIC };
static HBA3: Action = Action {
    label: "Huntress 3",
    plays: &[play(M1308, "1308103 AM_Attack03_S_02")],
    after: &[&HBA2],
    ..HUNTRESS_BASIC
};
static HHA: Action = Action {
    label: "Huntress",
    cast: Cast::Heavy,
    plays: &[play(M1308, "1308111 AM_Attack_Hold01_S")],
    gear: Gear {
        on_cast: Some(|f| {
            if f.after(&HUNTRESS_DODGE) || f.after(&COMIN_IN_HOT) {
                f.add_stamina(2000.0);
            }
        }),
        ..BUFF
    },
    ..IN_HUNTRESS
};
static EAT_LEAD: Action = Action {
    label: "Eat Lead!: Huntress",
    cast: Cast::Heavy,
    plays: &[play(M1308, "1308114 AM_Attack_Hold01_S_End")],
    after: &[&HHA],
    ..IN_HUNTRESS
};
const HMA_DEF: Action = Action {
    label: "Huntress Plunge",
    plays: &[play(M1308, "1308131 AM_AirAttack_End_S midair")],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 0,
    ..HUNTRESS_BASIC
};
static HMA: Action = HMA_DEF;
static HMA_SWAP_IN: Action = Action { input: Input::SwapIn, form_of: Some(&HMA), ..HMA_DEF };

const GBA1_DEF: Action = Action {
    label: "Guts 1",
    plays: &[play(M1308, "1308001 AM_Attack01_M")],
    cast_position: Grounded,
    input_priority: 0,
    ..GUTS_BASIC
};
static GBA1: Action = GBA1_DEF;
static GBA1_SWAP_IN: Action = Action { input: Input::SwapIn, form_of: Some(&GBA1), ..GBA1_DEF };
static GBA2: Action =
    Action { label: "Guts 2", plays: &[play(M1308, "1308002 AM_Attack02_M")], after: &[&GBA1], ..GUTS_BASIC };
static GBA3: Action =
    Action { label: "Guts 3", plays: &[play(M1308, "1308003 AM_Attack03_M")], after: &[&GBA2], ..GUTS_BASIC };
static GHA: Action =
    Action { label: "Guts", cast: Cast::Heavy, plays: &[play(M1308, "1308011 AM_Attack_Hold_M")], ..IN_GUTS };
const GMA_DEF: Action = Action {
    label: "Guts Plunge",
    plays: &[play(M1308, "1308031 AM_AirAttack_End_M midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..GUTS_BASIC
};
static GMA: Action = GMA_DEF;
static GMA_SWAP_IN: Action = Action { input: Input::SwapIn, form_of: Some(&GMA), ..GMA_DEF };

static SKILL_COOLDOWN: Cooldown = Cooldown { frames: 60, ..COOLDOWN };
static BIG_BOOMIN_TIME: Action = Action {
    label: "It's Big Boomin' Time!",
    cast: Cast::Skill,
    plays: &[play(M1308, "1308121 AM_Skill02")],
    shared_cooldown: Some(&SKILL_COOLDOWN),
    gear: Gear { at_cast: TO_GUTS, ..BUFF },
    ..IN_HUNTRESS
};
static COME_N_GET_ME: Action = Action {
    label: "Come 'n' Get Me!",
    cast: Cast::Skill,
    plays: &[play(M1308, "1308021 AM_Skill01_Start01")],
    end_position: Grounded,
    shared_cooldown: Some(&SKILL_COOLDOWN),
    gear: Gear { at_cast: TO_HUNTRESS, ..BUFF },
    ..IN_GUTS
};

const HACK_COOLDOWN: Gear = Gear { duration: Duration::Frames(60 * 3), ..BUFF };
fn hack_every_3s(f: &mut Fight, cooldown: G) {
    if !f.is_held(cooldown) {
        f.apply(cooldown, 1);
        lay_shifting(f, &HACK_SHIFTING);
    }
}
const FULL_FORTE: Action = Action {
    cast: Cast::Heavy,
    node: Node::Forte,
    input_priority: 1,
    needs: &[Need::Least(Forte1, 12000.0)],
    ..REBECCA_ACTION
};
const FORTY_HOT_HAND: &[(Kind, f64)] = &[(Forte2, 40.0)];
static RAT_TAT_TAT_COOLDOWN: Gear = Gear { name: "Rebecca: Rat-tat-tat! (Hack cooldown)", ..HACK_COOLDOWN };
static RAT_TAT_TAT: Action = Action {
    label: "Rat-tat-tat!: Huntress",
    plays: &[play(M1308, "1308112 AM_Attack_Hold_S_Ex")],
    bullets: &[Bullet {
        at: At::Hit(5),
        gives: FORTY_HOT_HAND,
        at_hit: &[Change { when: Trigger::Held(&S6), plays: &[&RAT_TAT_TAT_STRIKE], ..CHANGE }],
        ..BULLET
    }],
    holds: &[&HUNTRESS],
    gear: Gear { on_hit: Some(|f| hack_every_3s(f, &RAT_TAT_TAT_COOLDOWN)), ..BUFF },
    ..FULL_FORTE
};
static BANG_BANG_BANG_COOLDOWN: Gear = Gear { name: "Rebecca: Bang-bang-bang! (Hack cooldown)", ..HACK_COOLDOWN };
static BANG_BANG_BANG: Action = Action {
    label: "Bang-bang-bang!: Guts",
    plays: &[play(M1308, "1308012 AM_Attack_Hold_M_Ex")],
    bullets: &[Bullet {
        at: At::Hit(1),
        gives: FORTY_HOT_HAND,
        at_hit: &[Change { when: Trigger::Held(&S6), plays: &[&BANG_BANG_BANG_STRIKE], ..CHANGE }],
        ..BULLET
    }],
    holds: &[&GUTS],
    gear: Gear { on_hit: Some(|f| hack_every_3s(f, &BANG_BANG_BANG_COOLDOWN)), ..BUFF },
    ..FULL_FORTE
};

static MK31_HMG: Gear = Gear { name: "Rebecca: Mk. 31 HMG", duration: Duration::Frames(570), ..BUFF };
static PARTY_TIL_DAWN: Action = Action {
    label: "Party 'til Dawn!",
    cast: Cast::Liberation,
    plays: &[play(M1308, "1308301 AM_Burst01")],
    gear: Gear { at_cast: &[Change { gives: &[own(&MK31_HMG)], ..CHANGE }], ..BUFF },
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
// The gun shoots every 12 frames, inside the time stop its ability holds until BOOM!
const fn volley(frames: i32) -> Action {
    const LOADED: &[G] = &[&MK31_HMG];
    Action {
        cast: Cast::Liberation,
        kind: BASIC,
        cast_priority: 10,
        end_skill: Some(frames),
        timestop: Some((0, frames)),
        motion_stop: Some((0, frames)),
        holds: LOADED,
        ..REBECCA_ACTION
    }
}
static VOLLEY1: Action = Action {
    label: "Mk. 31 HMG x5",
    after: &[&PARTY_TIL_DAWN],
    bullets: &shots([0, 12, 24, 36, 48], hmg_shot("bullet 1308201002")),
    ..volley(60)
};
static VOLLEY2: Action = Action {
    label: "Mk. 31 HMG 1st Enhancement x5",
    after: &[&VOLLEY1],
    bullets: &shots([0, 12, 24, 36, 48], hmg_shot("bullet 1308202002")),
    ..volley(60)
};
static VOLLEY3: Action = Action {
    label: "Mk. 31 HMG 2nd Enhancement x10",
    after: &[&VOLLEY2],
    bullets: &shots([0, 12, 24, 36, 48, 60, 72, 84, 96, 108], hmg_shot("bullet 1308203002")),
    ..volley(109)
};
static BOOM_COOLDOWN: Gear = Gear { name: "Rebecca: BOOM! Fireworks! (Hack cooldown)", ..HACK_COOLDOWN };
const BOOM_DEF: Action = Action {
    label: "BOOM! Fireworks!",
    cast: Cast::Liberation,
    plays: &[play(M1308, "1308302 AM_BurstAttack_Ex")],
    holds: &[&MK31_HMG],
    gear: Gear {
        at_cast: &[Change { takes: &[own(&MK31_HMG)], ..CHANGE }],
        on_hit: Some(|f| hack_every_3s(f, &BOOM_COOLDOWN)),
        ..BUFF
    },
    ..REBECCA_ACTION
};
static BOOM: Action = Action { input: Input::Auto, after: &[&VOLLEY3], ..BOOM_DEF };
static BOOM_EARLY: Action = Action { input: Input::LiberationHold, form_of: Some(&BOOM), ..BOOM_DEF };

// Not in the kit: keeps her from arriving before Hot Hand has refilled.
static INTRO_COOLDOWN: Cooldown = Cooldown { frames: 60 * 24, ..COOLDOWN };
static YO_COOLDOWN: Gear = Gear { name: "Rebecca: Yo, It's Big Boomin' Time! (Hack cooldown)", ..HACK_COOLDOWN };
static YO_BIG_BOOMIN_TIME: Action = Action {
    label: "Yo, It's Big Boomin' Time!",
    cast: Cast::Intro,
    plays: &[play(M1308, "1308511 AM_QTE_S")],
    shared_cooldown: Some(&INTRO_COOLDOWN),
    lacks: &[&GUTS],
    gear: Gear { at_cast: TO_GUTS, on_hit: Some(|f| hack_every_3s(f, &YO_COOLDOWN)), ..BUFF },
    ..REBECCA_ACTION
};
static HEY_COOLDOWN: Gear = Gear { name: "Rebecca: Hey, Leadhead, Come 'n' Get Me! (Hack cooldown)", ..HACK_COOLDOWN };
static HEY_LEADHEAD: Action = Action {
    label: "Hey, Leadhead, Come 'n' Get Me!",
    cast: Cast::Intro,
    plays: &[play(M1308, "1308501 AM_QTE_M_Start01")],
    shared_cooldown: Some(&INTRO_COOLDOWN),
    gear: Gear { at_cast: TO_HUNTRESS, on_hit: Some(|f| hack_every_3s(f, &HEY_COOLDOWN)), ..BUFF },
    ..IN_GUTS
};
static COMIN_IN_HOT: Action = Action {
    label: "Comin' in Hot!: Huntress",
    plays: &[play(M1308, "1308412 AM_Dash_B_S_qte")],
    after: &[&COME_N_GET_ME, &HEY_LEADHEAD],
    cast_position: Grounded,
    ..HUNTRESS_BASIC
};

static STREET_SMARTS: Gear =
    Gear { name: "Rebecca S1: Street Smarts", max_stacks: 3, duration: Duration::Frames(60 * 12), ..BUFF };
const TACTICAL_DODGE: Action = Action {
    cast: Cast::GroundDodge,
    node: Node::Normal,
    cast_position: Grounded,
    lacks: GROUND.lacks,
    gear: Gear {
        on_cast: Some(|f| {
            if f.is_held(&STREET_SMARTS) {
                f.remove(&STREET_SMARTS, 1);
                f.add_stamina(2000.0);
            }
        }),
        ..GROUND.gear
    },
    ..REBECCA_ACTION
};
const HUNTRESS_DODGE_DEF: Action = Action {
    label: "Tactical Dodge: Huntress",
    plays: &[play(M1308, "1308411 AM_Dash_B_S")],
    holds: &[&HUNTRESS],
    after: &[
        &HBA1,
        &HBA2,
        &HBA3,
        &HHA,
        &EAT_LEAD,
        &COMIN_IN_HOT,
        &HUNTRESS_DODGE,
        &BIG_BOOMIN_TIME,
        &COME_N_GET_ME,
        &YO_BIG_BOOMIN_TIME,
        &HEY_LEADHEAD,
    ],
    ..TACTICAL_DODGE
};
static HUNTRESS_DODGE: Action = HUNTRESS_DODGE_DEF;
static HUNTRESS_DODGE_FORWARD: Action =
    Action { label: "Tactical Dodge: Huntress Forward", form_of: Some(&HUNTRESS_DODGE), ..HUNTRESS_DODGE_DEF };
const GUTS_DODGE_DEF: Action = Action {
    label: "Tactical Dodge: Guts",
    plays: &[play(M1308, "1308401 AM_Dash_B_M")],
    holds: &[&GUTS],
    after: &[&GBA1, &GBA2, &GBA3, &GUTS_DODGE, &BIG_BOOMIN_TIME, &COME_N_GET_ME, &YO_BIG_BOOMIN_TIME, &HEY_LEADHEAD],
    keeps_chain: true,
    ..TACTICAL_DODGE
};
static GUTS_DODGE: Action = GUTS_DODGE_DEF;
static GUTS_DODGE_FORWARD: Action =
    Action { label: "Tactical Dodge: Guts Forward", form_of: Some(&GUTS_DODGE), ..GUTS_DODGE_DEF };

const LUCY_NEXT: Trigger = Trigger::If(|f| f.members[f.next].resonator.id == LUCY);
static PREEM_CHOOM: Action = Action {
    label: "Preem Choom",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear {
        at_cast: &[
            Change { when: LUCY_NEXT, gives: &[team(&TURRET_LUCY).n(8)], ..CHANGE },
            Change { when: Trigger::Not(&LUCY_NEXT), gives: &[team(&TURRET).n(27)], ..CHANGE },
            Change { gives: &[qte(&EDGERUNNER_BONDS)], ..CHANGE },
        ],
        ..BUFF
    },
    ..REBECCA_ACTION
};
const TURRET_SHOT_DEF: Action = Action { label: "Outro - Preem Choom: Turret", field: true, ..REBECCA_ACTION };
const fn one_shot(play: Play) -> [Hit; 1] {
    [Hit { at: 0, ..play.hits[0] }]
}
const TURRET_PLAY: Play = play(M1308, "13080009 AM_Burst01_Sp");
const TURRET_LUCY_PLAY: Play = play(M1308, "13080009 AM_Burst01_Sp02");
static TURRET_SHOT: Action =
    Action { plays: &[Play { hits: &one_shot(TURRET_PLAY), ..TURRET_PLAY }.apart()], ..TURRET_SHOT_DEF };
static TURRET_SHOT_LUCY: Action = Action {
    label: "Outro - Preem Choom: Turret (Enhanced)",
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
static TURRET: Gear = Gear { name: "Rebecca: Outro Turret", max_stacks: 27, tick: Some(TURRET_TICK), ..BUFF };
static TURRET_LUCY: Gear = Gear {
    name: "Rebecca: Outro Turret (Lucy)",
    max_stacks: 8,
    tick: Some(Tick { fire: Fire::Play(&TURRET_SHOT_LUCY), ..TURRET_TICK }),
    ..BUFF
};
static EDGERUNNER_BONDS: Gear = Gear {
    name: "Rebecca: Outro - Edgerunner Bonds",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 15.0, ANY)],
    at_cast: &[Change {
        when: Trigger::If(|f| f.me().resonator.id == LUCY),
        gives: &[own(&OVERLIMIT).n(70)],
        ..CHANGE
    }],
    tick: Some(Tick {
        every: Every::By(|f| if f.stacks_of(&OVERLIMIT) >= 70 { 0 } else { 12 }),
        fire: Fire::Now(|f| f.apply(&OVERLIMIT, 1)),
        ..TICK
    }),
    lost_on_swap: true,
    ..BUFF
};
static OVERLIMIT: Gear = Gear {
    name: "Rebecca: Outro - Overlimit",
    max_stacks: 70,
    stats: &[(Amp, 0.5, HEAVY)],
    per_stack: true,
    lost_on_swap: true,
    ..BUFF
};

static MELTDOWN_COOLDOWN: Gear = Gear { duration: Duration::Frames(60 * 8), ..BUFF };
static MELTDOWN: Action = Action {
    label: "Meltdown",
    cast: Cast::HackResponse,
    kind: HACK,
    node: Node::Forte,
    scaling: Scaling::Tune,
    end_skill: Some(0),
    plays: &[play(M1308, "damage 1308090001").apart()],
    ..REBECCA_ACTION
};

static A_GIRL: Gear = Gear {
    name: "Rebecca: A Girl Gets What She Wants!",
    duration: Duration::Frames(60 * 12),
    pays: &[
        Pay { when: Trigger::Not(&Trigger::Held(&HUNTRESS)), stats: &[(CritDmg, 30.0, ANY)], ..PAY },
        Pay { when: Trigger::Not(&Trigger::Held(&GUTS)), stats: &[(DefIgnore, 15.0, ANY)], ..PAY },
        Pay { when: Trigger::Held(&S4), stats: &[(CritDmg, 18.0, ANY), (DefIgnore, 9.0, ANY)], ..PAY },
    ],
    on_hit: Some(|f| {
        let hot_hand = f.hit().map_or(0.0, |hit| hit.gives[Forte2]);
        if hot_hand > 0.0 {
            f.gain(&[(Forte2, -hot_hand)]);
        }
    }),
    tick: Some(Tick { every: Every::Frames(6), fire: Fire::Now(|f| f.gain(&[(Forte2, -1.0)])), ..TICK }),
    ..BUFF
};
fn refills(f: &Fight) -> bool {
    !f.is_held(&A_GIRL) && f.forte(2) < FULL_HOT_HAND
}
static HOT_HAND: Gear = Gear {
    name: "Rebecca: Hot Hand (regen)",
    tick: Some(Tick {
        every: Every::By(|f| if refills(f) { 6 } else { 0 }),
        fire: Fire::Now(|f| {
            if refills(f) {
                f.gain(&[(Forte2, 1.0)]);
            }
        }),
        ..TICK
    }),
    ..BUFF
};

static TAG_YOURE_IT: Gear = Gear {
    name: "Inherent: Tag, You're It!",
    max_stacks: 2,
    duration: Duration::Frames(60 * 12),
    stats: &[(BonusAtk, 10.0, ANY)],
    per_stack: true,
    ..BUFF
};
static TAG_YOURE_IT_TBB: Gear = Gear {
    name: "Inherent: Tag, You're It! (team)",
    duration: Duration::Frames(60 * 30),
    stats: &[(TBB, 30.0, ANY)],
    ..BUFF
};
const FORTE_HEAVIES: Trigger = Trigger::Action(&[&RAT_TAT_TAT, &BANG_BANG_BANG]);
static INHERENT_1: Gear = Gear {
    name: "Inherent: Tag, You're It!",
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
static LEFT_AN_OPENING: Gear = Gear {
    name: "Inherent: Left an Opening!",
    duration: Duration::Frames(60 * 30),
    stats: &[(BonusAtk, 20.0, ANY)],
    ..BUFF
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Left an Opening!",
    grants: &[Change { when: Trigger::Action(&[&PARTY_TIL_DAWN]), gives: &[team(&LEFT_AN_OPENING)], ..CHANGE }],
    ..PIECE
};

static S1: Gear = Gear {
    name: "Rebecca S1: Try Not to Get in the Way!",
    stats: &[(MulMv, 50.0, ANY)],
    when: Trigger::Action(&[&HBA1, &HBA2, &HBA3, &HHA, &HUNTRESS_DODGE, &GBA1, &GBA2, &GBA3, &GUTS_DODGE]),
    ..PIECE
};
static S2: Gear = Gear {
    name: "Rebecca S2: Oh, Hey Choom!",
    every_hit: Some(|f| {
        if f.applied(&HACK_SHIFTING) > 0 {
            f.apply_on(f.active, &OH_HEY_CHOOM_HACK, 1);
        }
    }),
    at_cast: &[Change {
        when: Trigger::Action(&[&YO_BIG_BOOMIN_TIME, &HEY_LEADHEAD, &PARTY_TIL_DAWN]),
        gives: &[team(&OH_HEY_CHOOM)],
        ..CHANGE
    }],
    ..PIECE
};
static OH_HEY_CHOOM: Gear = Gear {
    name: "Rebecca S2: Oh, Hey Choom! (intro/lib)",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 20.0, ANY)],
    ..BUFF
};
static OH_HEY_CHOOM_HACK: Gear = Gear {
    name: "Rebecca S2: Oh, Hey Choom! (hack)",
    duration: Duration::Frames(60 * 30),
    stats: &[(Amp, 15.0, ANY)],
    ..BUFF
};
static S3: Gear = Gear {
    name: "Rebecca S3: Don't Sweat Your Six!",
    stats: &[(MulMv, 60.0, ANY)],
    when: Trigger::Action(&[&VOLLEY1, &VOLLEY2, &VOLLEY3, &BOOM]),
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Intro]), Trigger::If(refills)]),
        gains: &[(Forte2, FULL_HOT_HAND)],
        ..CHANGE
    }],
    ..PIECE
};
static S4: Gear = Gear { name: "Rebecca S4: Got Ya Covered!", ..PIECE };
static S5: Gear = Gear {
    name: "Rebecca S5: Dreamin' on the Edge",
    grants: &[Change {
        when: Trigger::All(&[Trigger::Active, Trigger::Applied(&[&HACK_SHIFTING])]),
        gives: &[own(&DREAMIN_ON_THE_EDGE)],
        ..CHANGE
    }],
    ..PIECE
};
static DREAMIN_ON_THE_EDGE: Gear = Gear {
    name: "Rebecca S5: Dreamin' on the Edge",
    duration: Duration::Frames(60 * 8),
    stats: &[(DmgBonus, 20.0, BASIC)],
    ..BUFF
};
static S6: Gear = Gear {
    name: "Rebecca S6: Maybe, Just Maybe...",
    at_hit: &[Change {
        when: Trigger::All(&[FORTE_HEAVIES, Trigger::Not(&Trigger::Held(&A_GIRL))]),
        gains: &[(Forte2, 20.0)],
        ..CHANGE
    }],
    converts: &[Convert { from: BasicDmgBonus, per: 0.4, to: (DmgBonus, BASIC), late: true, ..CONVERT }],
    ..PIECE
};
const fn last_shot(play: Play) -> [Hit; 1] {
    [Hit { at: 0, ..play.hits[play.hits.len() - 1] }]
}
const RAT_TAT_TAT_S6: Play = play(M1308, "1308112 AM_Attack_Hold_S_Ex 5701542f");
const BANG_BANG_BANG_S6: Play = play(M1308, "1308012 AM_Attack_Hold_M_Ex 5701542f");
static RAT_TAT_TAT_STRIKE: Action = Action {
    label: "Forte Heavy - Rat-tat-tat!: Huntress (S6 Strike)",
    node: Node::Forte,
    plays: &[Play { hits: &last_shot(RAT_TAT_TAT_S6), ..RAT_TAT_TAT_S6 }.apart()],
    ..REBECCA_ACTION
};
static BANG_BANG_BANG_STRIKE: Action = Action {
    label: "Forte Heavy - Bang-bang-bang!: Guts (S6 Strike)",
    node: Node::Forte,
    plays: &[Play { hits: &last_shot(BANG_BANG_BANG_S6), ..BANG_BANG_BANG_S6 }.apart()],
    ..REBECCA_ACTION
};

pub static REBECCA_RESONATOR: Resonator = Resonator {
    id: 1308,
    name: "Rebecca",
    gear: Gear {
        name: "Rebecca",
        on_start: Some(|f| f.set_forte(2, FULL_HOT_HAND)),
        at_start: &[Change { gives: &[own(&HUNTRESS), own(&HOT_HAND), enemy(&TUNE_SHIFTABLE)], ..CHANGE }],
        on_cast: Some(|f| {
            let intro = f.casting(Cast::Intro);
            if f.forte(2) < FULL_HOT_HAND || f.is_held(&A_GIRL) || !intro && !f.casting(Cast::Skill) {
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
    inherents: [&INHERENT_1, &INHERENT_2],
    max_forte: Some([12000.0, FULL_HOT_HAND, 0.0]),
    actions: &[
        &HBA1,
        &HBA1_SWAP_IN,
        &HBA2,
        &HBA3,
        &HHA,
        &EAT_LEAD,
        &HMA,
        &HMA_SWAP_IN,
        &HUNTRESS_DODGE,
        &HUNTRESS_DODGE_FORWARD,
        &COMIN_IN_HOT,
        &GBA1,
        &GBA1_SWAP_IN,
        &GBA2,
        &GBA3,
        &GHA,
        &GMA,
        &GMA_SWAP_IN,
        &GUTS_DODGE,
        &GUTS_DODGE_FORWARD,
        &BIG_BOOMIN_TIME,
        &COME_N_GET_ME,
        &RAT_TAT_TAT,
        &BANG_BANG_BANG,
        &PARTY_TIL_DAWN,
        &VOLLEY1,
        &VOLLEY2,
        &VOLLEY3,
        &BOOM,
        &BOOM_EARLY,
        &YO_BIG_BOOMIN_TIME,
        &HEY_LEADHEAD,
        &PREEM_CHOOM,
    ],
    ..RESONATOR
};

static ADAM_SMASHER_REBECCA: Loaded<Action> = Loaded::new(|| {
    keep(Action {
        label: "Adam Smasher",
        mainslot: Some(&ADAM_SMASHER_MAINSLOT.gear),
        cooldown: Some(60 * 20),
        input_priority: 1,
        holds: const { &[&REBECCA_RESONATOR.gear] },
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
            BANG_BANG_BANG,
            GHA,
            ADAM_SMASHER_REBECCA,
            HYVATIA,
            HERON.insta().then(DODGE),
            STONEWALL_BRACER_1.insta().then(DODGE),
            PARTY_TIL_DAWN,
            VOLLEY1,
            VOLLEY2,
            VOLLEY3,
            BOOM.insta(),
            PREEM_CHOOM,
        ];
        let first = rotation![
            YO_BIG_BOOMIN_TIME.first_intro(),
            HEY_LEADHEAD.first_intro(),
            GBA1.hit(1),
            DODGE,
            GBA2,
            GBA3,
            GHA,
        ];
        let second = rotation![
            YO_BIG_BOOMIN_TIME,
            HEY_LEADHEAD.commit(0).then(JUMP),
            HMA,
            BIG_BOOMIN_TIME.commit(0).then(DODGE),
            GBA1,
        ];
        vec![[first, finish.clone(), second, finish].concat()]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
