use crate::echoes::jinzhou::*;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{FROSTY_RESOLVE, SENTRY_CONSTRUCT, SENTRY_CONSTRUCT_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::gauntlet::BLAZING_JUSTICE;
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

const LINGYANG_ACTION: Action =
    Action { element: GLACIO, scaling: Scaling::Atk, renames: &[(Kind::Forte1, None)], ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..LINGYANG_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);
const fn lions_spirit(n: f64) -> Option<Gain> {
    Some(Gain { forte: [n, 0.0, 0.0], ..GAIN })
}

static LIONS_SPIRIT_DRAIN: Gear = Gear {
    name: "Lingyang: Lion's Spirit (drain)",
    tick: Some(Tick {
        every: Every::Frames(6),
        fire: Fire::Now(|f| {
            let n = f.forte(1).min(if f.is_held(&LIONS_VIGOR) { 1.0 } else { 2.0 });
            if n > 0.0 {
                f.add_gain(&Gain { forte: [-n, 0.0, 0.0], concerto: 35.0 * n, ..GAIN });
            }
            if f.forte(1) <= 0.0 {
                f.revoke(&LIONS_SPIRIT_DRAIN);
            }
        }),
        ..TICK
    }),
    lost_with_it: &[&STRIDING_LION],
    ..BUFF
};
static STRIDING_LION: Gear = Gear { name: "Lingyang: Striding Lion", lost_with_it: &[&DILIGENT_WINDOW], ..BUFF };
static DILIGENT_WINDOW: Gear =
    Gear { name: "Inherent: Diligent Practice (window)", duration: Duration::Frames(60 * 3), ..BUFF };
static FURIOUS_READY: Gear = Gear { name: "Lingyang: Furious Punches Ready", ..BUFF };
static ROARS_READY: Gear = Gear { name: "Lingyang: Feral Roars Ready", ..BUFF };
static LIONS_VIGOR: Gear = Gear {
    name: "Lingyang: Lion's Vigor",
    duration: Duration::Frames(60 * 14),
    stats: &[(DmgBonus, 50.0, GLACIO)],
    ..BUFF
};
const NOT_DRAINING: Trigger = Trigger::Not(&Trigger::Held(&LIONS_SPIRIT_DRAIN));

const INTRO_HIT: Bullet = Bullet { mv: Some(6627.0), ..BULLET };
static LION_AWAKENS: Action = Action {
    label: "Lion Awakens",
    cast: Cast::Intro,
    plays: &[play(M1104, "1104091 AM_SkillQTE")],
    bullets: &[Bullet { at: At::Hit(1), ..INTRO_HIT }, Bullet { at: At::Hit(2), ..INTRO_HIT }],
    gear: Gear {
        at_cast: &[
            Change { when: NOT_DRAINING, gains: lions_spirit(40.0), ..CHANGE },
            Change {
                when: Trigger::All(&[Trigger::Held(&S2), Trigger::Not(&Trigger::Held(&S2_COOLDOWN))]),
                gives: &[own(&S2_COOLDOWN)],
                gains: energy(1000.0),
                ..CHANGE
            },
        ],
        ..BUFF
    },
    ..LINGYANG_ACTION
};
static FROSTY_MARKS: Action = Action {
    label: "Frosty Marks",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(58794.0), ..BULLET }],
    ..LINGYANG_ACTION
};

static BA1: Action = Action {
    label: "Majestic Fists 1",
    plays: &[play(M1104, "1104001 AM_AttAck01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA1, Input::SwapIn) };
static BA2: Action =
    Action { label: "Majestic Fists 2", plays: &[play(M1104, "1104002 AM_AttAck02")], after: &[&BA1], ..BASIC_ATTACK };
const READIES_FURIOUS: Bullet = Bullet { at_hit: &[Change { gives: &[own(&FURIOUS_READY)], ..CHANGE }], ..BULLET };
static BA3: Action = Action {
    label: "Majestic Fists 3",
    plays: &[play(M1104, "1104003 AM_AttAck03")],
    after: &[&BA2],
    bullets: &[Bullet { at: At::Hit(2), ..READIES_FURIOUS }],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Majestic Fists 4",
    plays: &[play(M1104, "1104004 AM_AttAck04")],
    after: &[&BA3],
    bullets: &[Bullet { at: At::Hit(6), ..READIES_FURIOUS }],
    ..BASIC_ATTACK
};
static BA5: Action = Action {
    label: "Majestic Fists 5",
    plays: &[play(M1104, "1104005 AM_AttAck05")],
    after: &[&BA4],
    bullets: &[Bullet { at: At::Hit(1), ..READIES_FURIOUS }],
    ..BASIC_ATTACK
};
static FERAL_ROARS: Action = Action {
    label: "Feral Roars",
    plays: &[play(M1104, "1104000 AM_AttAck05_Pro")],
    input_priority: Some(2),
    after: &[&BA4],
    holds: &[&ROARS_READY],
    bullets: &[Bullet { at: At::Hit(2), ..READIES_FURIOUS }],
    gear: Gear { at_cast: &[Change { takes: &[own(&ROARS_READY)], ..CHANGE }], ..BUFF },
    ..BASIC_ATTACK
};
static HA: Action = Action {
    label: "Majestic Fists",
    cast: Cast::Heavy,
    plays: &[play(M1104, "1104011 AM_AttAck11")],
    ..LINGYANG_ACTION
};
static MA: Action = Action {
    label: "Majestic Fists Plunge",
    plays: &[play(M1104, "1104015 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action = Action { cast_position: MIDAIR, ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action {
    label: "Majestic Fists",
    cast: Cast::DodgeCounter,
    plays: &[play(M1104, "1104080 AM_LimitAtt")],
    ..LINGYANG_ACTION
};

static ANCIENT_ARTS: Action = Action {
    label: "Ancient Arts",
    cast: Cast::Skill,
    plays: &[play(M1104, "1104040 AM_Skill01")],
    gear: Gear {
        on_cast: Some(|f| {
            if let Some(last) = f.me().last_press {
                f.chain_as(last);
            }
        }),
        ..BUFF
    },
    ..LINGYANG_ACTION
};
static FURIOUS_PUNCHES: Action = Action {
    label: "Furious Punches",
    cast: Cast::Skill,
    plays: &[play(M1104, "1104045 AM_Skill01_Spec2")],
    input_priority: Some(1),
    holds: &[&FURIOUS_READY],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { when: NOT_DRAINING, gains: lions_spirit(20.0), ..CHANGE }],
        ..BULLET
    }],
    gear: Gear {
        on_cast: Some(|f| {
            if let Some(last) = f.me().last_press {
                f.chain_as(if f.after(&FERAL_ROARS) { BA2.press() } else { last });
            }
        }),
        at_cast: &[Change { takes: &[own(&FURIOUS_READY)], gives: &[own(&ROARS_READY)], ..CHANGE }],
        ..BUFF
    },
    ..LINGYANG_ACTION
};
static STRIVE: Action = Action {
    label: "Strive: Lion's Vigor",
    cast: Cast::Liberation,
    plays: &[play(M1104, "1104060 AM_Burst01")],
    gear: Gear {
        on_cast: Some(|f| {
            if f.is_held(&S5) {
                f.queue_after(&STRIVE_S5, 150);
            }
        }),
        at_cast: &[
            Change { when: NOT_DRAINING, gains: lions_spirit(60.0), ..CHANGE },
            Change { gives: &[own(&LIONS_VIGOR)], ..CHANGE },
        ],
        ..BUFF
    },
    ..LINGYANG_ACTION
};
static STRIVE_S5: Action = Action {
    label: "Liberation - Strive: Lion's Vigor (S5)",
    node: Node::Liberation,
    kind: Some(LIBERATION),
    bullets: &[Bullet { mv: Some(20000.0), gives: &[(Kind::Offtune, 42000.0)], ..BULLET }],
    ..LINGYANG_ACTION
};

const OPENS_WINDOW: Gear =
    Gear { at_cast: &[Change { when: Trigger::Held(&INHERENT_2), gives: &[own(&DILIGENT_WINDOW)], ..CHANGE }], ..BUFF };
static POLE_HOP: Action = Action {
    label: "Pole Hop",
    cast: Cast::Basic,
    kind: Some(ANY),
    node: Node::Forte,
    input: Some(Input::None),
    end_skill: Some(0),
    gear: OPENS_WINDOW,
    ..LINGYANG_ACTION
};
// A direction held hops him to the next pole, whatever the priority, unless a press cut the move before.
const HOP: Bullet =
    Bullet { element: Some(ANY), kind: Some(ANY), at_hit: &[Change { plays: &[&POLE_HOP], ..CHANGE }], ..BULLET };

const POLE_ENTRY: Action = Action {
    node: Node::Forte,
    needs: &[Need::Least(Bar::Forte1, 100.0)],
    end_position: MIDAIR,
    bullets: &[
        Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&LIONS_SPIRIT_DRAIN)], ..CHANGE }], ..BULLET },
        Bullet { at: At::Frame(57), ..HOP },
    ],
    gear: Gear { at_cast: &[Change { gives: &[own(&STRIDING_LION)], ..CHANGE }], ..BUFF },
    ..LINGYANG_ACTION
};
// Opens no Diligent Practice window: wuwalab says it does, and is wrong.
static GLORIOUS_PLUNGE: Action = Action {
    label: "Glorious Plunge",
    cast: Cast::Heavy,
    plays: &[play(M1104, "1104010 AM_AttAck10")],
    input_priority: Some(1),
    ..POLE_ENTRY
};
static STRIDING_LION_ENTRY: Action = Action {
    label: "Striding Lion",
    cast: Cast::Basic,
    kind: Some(HEAVY),
    plays: &[play(M1104, "1104007 AM_AttAck09")],
    input_priority: Some(2),
    after: &[&LION_AWAKENS, &STRIVE],
    ..POLE_ENTRY
};

const SPIRIT_LEFT: &[Need] = &[Need::Least(Bar::Forte1, 10.0)];
const FERAL_GYRATE: Action = Action {
    cast: Cast::Basic,
    node: Node::Forte,
    cast_position: MIDAIR,
    needs: SPIRIT_LEFT,
    holds: &[&STRIDING_LION],
    gear: OPENS_WINDOW,
    ..LINGYANG_ACTION
};
static FERAL_GYRATE1: Action = Action {
    label: "Feral Gyrate 1",
    plays: &[play(M1104, "1104021 AM_AirAttack01")],
    input_priority: Some(2),
    ..FERAL_GYRATE
};
static FERAL_GYRATE2: Action = Action {
    label: "Feral Gyrate 2",
    plays: &[play(M1104, "1104022 AM_AirAttack02")],
    input_priority: Some(3),
    after: &[&FERAL_GYRATE1],
    ..FERAL_GYRATE
};
const LEAVES_LION: &[Change] = &[Change { takes: &[own(&STRIDING_LION)], ..CHANGE }];
static STORMY_KICKS: Action = Action {
    label: "Stormy Kicks",
    node: Node::Forte,
    plays: &[play(M1104, "1104026 AM_AirAttack03")],
    cast_position: MIDAIR,
    holds: &[&STRIDING_LION],
    needs: &[Need::Most(Bar::Forte1, 9.0)],
    gear: Gear { at_cast: LEAVES_LION, ..BUFF },
    ..BASIC_ATTACK
};
static DISMOUNT: Action = Action {
    label: "Dismount",
    cast: Cast::Jump,
    node: Node::Forte,
    holds: &[&STRIDING_LION],
    end_position: GROUNDED,
    end_skill: Some(20),
    anim_priority: Some(&[(0, 9)]),
    cast_priority: Some(8),
    gear: Gear { at_cast: LEAVES_LION, ..BUFF },
    ..LINGYANG_ACTION
};
static TAIL_STRIKE: Action = Action {
    label: "Tail Strike",
    node: Node::Forte,
    plays: &[play(M1104, "1104016 AM_AirAttck_End_Pro")],
    after: &[&HA, &STORMY_KICKS],
    end_position: GROUNDED,
    gear: Gear { at_cast: LEAVES_LION, ..BUFF },
    ..BASIC_ATTACK
};

const ROAMER_HIT: Bullet = Bullet {
    mv: Some(8288.0),
    gives: &[(Kind::Energy, 166.0), (Kind::Concerto, 166.0), (Kind::Offtune, 2680.0)],
    ..BULLET
};
const ROAMER_HIT1: Bullet = Bullet {
    at: At::Hit(1),
    at_hit: &[Change { when: Trigger::Held(&S6), gives: &[own(&DEMONS_TREMBLE)], ..CHANGE }],
    ..ROAMER_HIT
};
const MOUNTAIN_ROAMER: Action = Action {
    cast: Cast::Skill,
    node: Node::Forte,
    cast_position: MIDAIR,
    needs: SPIRIT_LEFT,
    gear: Gear {
        on_cast: Some(|f| {
            if f.after(&FERAL_GYRATE1) {
                f.chain_as(FERAL_GYRATE1.press());
            }
        }),
        at_cast: &[Change { takes: &[own(&DILIGENT_WINDOW)], ..CHANGE }],
        ..BUFF
    },
    ..LINGYANG_ACTION
};
static ROAMER: Action = Action {
    label: "Mountain Roamer",
    plays: &[play(M1104, "1104033 AM_AirSkill05")],
    input_priority: Some(1),
    holds: &[&STRIDING_LION],
    bullets: &[ROAMER_HIT1, Bullet { at: At::Hit(2), ..ROAMER_HIT }, Bullet { at: At::Frame(56), ..HOP }],
    ..MOUNTAIN_ROAMER
};
static ROAMER_DILIGENT: Action = Action {
    label: "Mountain Roamer (Diligent Practice)",
    plays: &[play(M1104, "1104033 AM_AirSkill05 被动充能激活")],
    input_priority: Some(2),
    holds: &[&DILIGENT_WINDOW],
    bullets: &[ROAMER_HIT1, Bullet { at: At::Hit(3), ..ROAMER_HIT }, Bullet { at: At::Frame(56), ..HOP }],
    ..MOUNTAIN_ROAMER
};
static ANY_ROAMER: Action = Action {
    label: "Mountain Roamer Resolver",
    cast: Cast::Skill,
    resolve: Some(|f, _| Some(if f.is_held(&DILIGENT_WINDOW) { &ROAMER_DILIGENT } else { &ROAMER })),
    ..ACTION
};

static INHERENT_1: Gear = Gear { name: "Inherent: Lion's Pride", stats: &[(DmgBonus, 50.0, INTRO)], ..PIECE };
static INHERENT_2: Gear = Gear { name: "Inherent: Diligent Practice", ..PIECE };

static S1: Gear = Gear { name: "Lingyang S1: Lion of Light, Blessings Abound", ..PIECE };
static S2_COOLDOWN: Gear = Gear { name: "Lingyang S2: cooldown", duration: Duration::Frames(60 * 20), ..BUFF };
static S2: Gear = Gear { name: "Lingyang S2: Dominant and Fierce, Power Unbound", ..PIECE };
static S3: Gear = Gear {
    name: "Lingyang S3: Jaw-Dropping Feats, Loud and Wide",
    stats: &[(DmgBonus, 20.0, BASIC), (DmgBonus, 10.0, SKILL)],
    when: Trigger::Held(&LIONS_VIGOR),
    ..PIECE
};
static IMMORTALS_BOW: Gear = Gear {
    name: "Lingyang S4: Immortals Bow, in Reverence Flawed",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 20.0, GLACIO)],
    ..BUFF
};
static S4: Gear = Gear {
    name: "Lingyang S4: Immortals Bow, in Reverence Flawed",
    grants: &[Change { when: Trigger::Action(&[&FROSTY_MARKS]), gives: &[team(&IMMORTALS_BOW)], ..CHANGE }],
    ..PIECE
};
static S5: Gear = Gear { name: "Lingyang S5: Seven Stars Shine, Stepped upon High", ..PIECE };
static DEMONS_TREMBLE: Gear = Gear {
    name: "Lingyang S6: Demons Tremble, Divine Power Nigh",
    duration: Duration::Frames(60 * 3),
    // Meant to miss what lands past frames 53, 48 and 90 of Feral Gyrate 1, 2 and Stormy Kicks: the TS pays every hit.
    stats: &[(DmgBonus, 100.0, BASIC)],
    lost_after: Some(Trigger::All(&[Trigger::Cast(&[Cast::Basic]), Trigger::Not(&Trigger::Action(&[&POLE_HOP]))])),
    ..BUFF
};
static S6: Gear = Gear { name: "Lingyang S6: Demons Tremble, Divine Power Nigh", ..PIECE };

static LINGYANG_BREAK: Action = Action {
    gear: Gear { at_cast: LEAVES_LION, ..ANY_BREAK.gear },
    ..tune_break(94, 70, &[break_hit(72, 72, 160000.0)])
};
static TALENTS: Gear =
    Gear { name: "Lingyang: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (DmgBonus, 12.0, GLACIO)], ..PIECE };
pub static LINGYANG_RESONATOR: Resonator = Resonator {
    id: 1104,
    name: "Lingyang",
    element: GLACIO,
    weapon: WeaponType::Gauntlets,
    body: Body::MaleS,
    tier: Rarity::FreeS0,
    stats: &[(BaseHp, 10387.5, ANY), (BaseAtk, 437.5, ANY), (BaseDef, 1209.9978, ANY)],
    gear: Gear { name: "Lingyang", ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [100.0, 0.0, 0.0],
    actions: &[
        &LION_AWAKENS,
        &FROSTY_MARKS,
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &BA4,
        &BA5,
        &FERAL_ROARS,
        &HA,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &ANCIENT_ARTS,
        &FURIOUS_PUNCHES,
        &STRIVE,
        &GLORIOUS_PLUNGE,
        &STRIDING_LION_ENTRY,
        &FERAL_GYRATE1,
        &FERAL_GYRATE2,
        &STORMY_KICKS,
        &DISMOUNT,
        &TAIL_STRIKE,
        &ROAMER,
        &ROAMER_DILIGENT,
        &LINGYANG_BREAK,
    ],
    ..RESONATOR
};

// need to check better s6 rot
pub static LINGYANG: Loadout = Loadout {
    id: 11041,
    resonator: &LINGYANG_RESONATOR,
    weapons: &[&BLAZING_JUSTICE, &PULSATION_BRACER, &ABYSS_SURGES],
    sets: &[
        five(&LAMPYLUMEN_MYRIAD_MAINSLOT, &FREEZING_FROST),
        five(&SENTRY_CONSTRUCT_MAINSLOT, &FROSTY_RESOLVE),
        five(&MECH_ABOMINATION_MAINSLOT, &LINGERING_TUNES),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::Glacio3, Main::ATK3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::Skill, Sub::FlatAtk]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::Skill, Sub::FlatAtk, Sub::Liberation])
    },
    rotations: |_| {
        vec![rotation![
            LION_AWAKENS,
            MECH_ABOMINATION,
            SENTRY_CONSTRUCT.commit(0).then(DODGE),
            LAMPYLUMEN_MYRIAD_1,
            LAMPYLUMEN_MYRIAD_2,
            LAMPYLUMEN_MYRIAD_3.commit(0).then(DODGE),
            STRIVE,
            STRIDING_LION_ENTRY,
            ANY_ROAMER,
            ANY_ROAMER,
            ANY_ROAMER,
            ANY_ROAMER,
            ANY_ROAMER,
            ANY_ROAMER,
            ANY_ROAMER,
            ANY_ROAMER,
            // FERAL_GYRATE2.insta(), ANY_ROAMER, // best is 9 skill in practice?
            STORMY_KICKS.insta(),
            FROSTY_MARKS,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
