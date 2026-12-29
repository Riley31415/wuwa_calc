use crate::buffs;
use crate::buffs::B1104;
use crate::echoes::jinzhou::*;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{FROSTY_RESOLVE, SENTRY_CONSTRUCT, SENTRY_CONSTRUCT_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::shared::WHILE_IT_PLAYS;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::gauntlet::BLAZING_JUSTICE;
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

const LINGYANG_ACTION: Action = Action { renames: &[(Forte1, Kind::None)], ..ACTION };
const BASIC_ATTACK: Action = Action { input_priority: 1, ..LINGYANG_ACTION };

static LIONS_SPIRIT_DRAIN: Effect = Effect {
    name: "Lingyang: Lion's Spirit (drain)",
    rows: rows(&[buff(1104101041), buff(1104101042)]),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            f.gain(&[(Forte1, if f.is_held(&LIONS_VIGOR) { -1.0 } else { -2.0 })]);
            if f.forte(1) <= 0.0 {
                f.revoke(&LIONS_SPIRIT_DRAIN);
            }
        }),
        ..B1104.ticks(1104101041)
    }),
    lost_with_it: &[&STRIDING_LION, &LIONS_SPIRIT_CONCERTO],
    ..BUFF
};
static LIONS_SPIRIT_CONCERTO: Effect = Effect {
    name: "Lingyang: Lion's Spirit (Concerto)",
    rows: rows(&[buff(1104101040), buff(1104101043)]),
    tick: Some(Tick {
        fire: Fire::Now(|f| f.gain(&[(Concerto, if f.is_held(&LIONS_VIGOR) { 49.0 } else { 98.0 })])),
        ..B1104.ticks(1104101040)
    }),
    ..BUFF
};
static STRIDING_LION: Effect = Effect {
    name: "Lingyang: Striding Lion",
    rows: rows(&[buff(1104101001)]),
    lost_at_cast: Trigger::Action(&[&STORMY_KICKS, &DISMOUNT, &TAIL_STRIKE, &LINGYANG_BREAK]),
    lost_with_it: &[&DILIGENT_WINDOW],
    ..BUFF
};
static DILIGENT_WINDOW: Effect = Effect {
    name: "Inherent: Diligent Practice (window)",
    rows: rows(&[buff(1104011002)]),
    duration: B1104.lasts(1104011002),
    lost_at_cast: Trigger::Action(&[&ROAMER, &ROAMER_DILIGENT]),
    ..BUFF
};
static FURIOUS_READY: Effect = Effect {
    name: "Lingyang: Furious Punches Ready",
    rows: rows(&[buff(1104044001)]),
    duration: B1104.lasts(1104044001),
    lost_at_cast: Trigger::Action(&[&FURIOUS_PUNCHES]),
    ..BUFF
};
static ROARS_READY: Effect = Effect {
    name: "Lingyang: Feral Roars Ready",
    rows: rows(&[tag(-1862737472)]),
    duration: WHILE_IT_PLAYS,
    lost_at_cast: Trigger::Not(&Trigger::Action(&[&FURIOUS_PUNCHES])),
    ..BUFF
};
static LIONS_VIGOR: Effect = Effect { name: "Lingyang: Lion's Vigor", ..B1104.buff(1104101050) };
const NOT_DRAINING: Trigger = Trigger::Not(&Trigger::Held(&LIONS_SPIRIT_DRAIN));

static LION_AWAKENS: Action = Action {
    label: "Lion Awakens",
    plays: &[play(M1104, "1104091 AM_SkillQTE")],
    effect: Effect {
        at_cast: &[
            Change { when: NOT_DRAINING, gains: &[(Forte1, 40.0)], ..CHANGE },
            Change {
                when: Trigger::All(&[Trigger::Held(&S2), Trigger::Not(&Trigger::Held(&S2_COOLDOWN))]),
                gives: &[own(&S2_COOLDOWN)],
                gains: &[(Energy, 1000.0)],
                ..CHANGE
            },
        ],
        ..BUFF
    },
    ..LINGYANG_ACTION
};
static FROSTY_MARKS: Action = Action {
    label: "Frosty Marks",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    plays: &[play(M1104, "bullet 1104090001").apart()],
    ..LINGYANG_ACTION
};

static BA1: Action = Action {
    label: "Majestic Fists 1",
    plays: &[play(M1104, "1104001 AM_AttAck01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA1, Input::SwapIn) };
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
    after: &[&BA3, &DC],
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
    input_priority: 2,
    after: &[&BA4],
    holds: &[&ROARS_READY],
    bullets: &[Bullet { at: At::Hit(2), ..READIES_FURIOUS }],
    ..BASIC_ATTACK
};
static HA: Action = Action {
    label: "Majestic Fists",
    plays: &[play(M1104, "1104011 AM_AttAck11")],
    cast_position: Grounded,
    ..LINGYANG_ACTION
};
static MA: Action = Action {
    label: "Majestic Fists Plunge",
    plays: &[play(M1104, "1104015 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action = Action { cast_position: Midair, ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action {
    label: "Majestic Fists",
    plays: &[play(M1104, "1104080 AM_LimitAtt")],
    bullets: &[Bullet { at: At::Hit(2), ..READIES_FURIOUS }],
    ..LINGYANG_ACTION
};

const ANCIENT_ARTS_DEF: Action = Action {
    label: "Ancient Arts",
    plays: &[play(M1104, "1104044 AM_Skill01")],
    cast_position: Grounded,
    effect: Effect {
        on_cast: Some(|f| {
            if let Some(last) = f.me().last_press {
                f.chain_as(last);
            }
        }),
        ..BUFF
    },
    ..LINGYANG_ACTION
};
static ANCIENT_ARTS: Action = ANCIENT_ARTS_DEF;
static ANCIENT_ARTS_AFTER_BASIC: Action = Action {
    label: "Ancient Arts (After Basic)",
    plays: &[play(M1104, "1104040 AM_Skill01")],
    input_priority: 1,
    after: &[&BA1, &BA2, &BA3, &BA4],
    form_of: Some(&ANCIENT_ARTS),
    ..ANCIENT_ARTS_DEF
};
static FURIOUS_PUNCHES: Action = Action {
    label: "Furious Punches",
    plays: &[play(M1104, "1104045 AM_Skill01_Spec2")],
    input_priority: 2,
    cast_position: Grounded,
    holds: &[&FURIOUS_READY],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { when: NOT_DRAINING, gains: &[(Forte1, 20.0)], ..CHANGE }],
        ..BULLET
    }],
    effect: Effect {
        on_cast: Some(|f| {
            if let Some(last) = f.me().last_press {
                f.chain_as(if f.after(&FERAL_ROARS) { BA2.press() } else { last });
            }
        }),
        at_cast: &[Change { when: Trigger::If(|f| f.after(&BA4)), gives: &[own(&ROARS_READY)], ..CHANGE }],
        ..BUFF
    },
    ..LINGYANG_ACTION
};
static STRIVE: Action = Action {
    label: "Strive: Lion's Vigor",
    plays: &[play(M1104, "1104060 AM_Burst01")],
    effect: Effect {
        on_cast: Some(|f| {
            if f.is_held(&S5) {
                f.queue(&STRIVE_S5);
            }
        }),
        at_cast: &[
            Change { when: NOT_DRAINING, gains: &[(Forte1, 60.0)], ..CHANGE },
            Change { gives: &[own(&LIONS_VIGOR)], ..CHANGE },
        ],
        ..BUFF
    },
    cast_position: Grounded,
    ..LINGYANG_ACTION
};
const STRIVE_S5_PLAY: Play = play(M1104, "1104060 AM_Burst01 共鸣5");
const STRIVE_S5_HIT: Play = Play { hits: &[STRIVE_S5_PLAY.hits[1]], ..STRIVE_S5_PLAY };
static STRIVE_S5: Action = Action {
    label: "Liberation - Strive: Lion's Vigor (S5)",
    node: Node::Liberation,
    plays: &[STRIVE_S5_HIT.apart()],
    ..LINGYANG_ACTION
};

const OPENS_WINDOW: Effect = Effect {
    at_cast: &[Change { when: Trigger::Held(&INHERENT_2), gives: &[own(&DILIGENT_WINDOW)], ..CHANGE }],
    ..BUFF
};
static POLE_HOP: Action = Action {
    label: "Pole Hop",
    cast: Cast::Basic,
    node: Node::Forte,
    input: Input::None,
    end_skill: Some(0),
    effect: OPENS_WINDOW,
    ..LINGYANG_ACTION
};
// A direction held hops him to the next pole, whatever the priority, unless a press cut the move before.
const HOP: Bullet = Bullet { element: NONE, kind: NONE, at_hit: &[Change { plays: &[&POLE_HOP], ..CHANGE }], ..BULLET };

const POLE_ENTRY: Action = Action {
    node: Node::Forte,
    needs: &[Need::Least(Forte1, 100.0)],
    end_position: Midair,
    bullets: &[
        Bullet {
            at: At::Hit(1),
            at_hit: &[Change {
                takes: &[own(&FURIOUS_READY)],
                gives: &[own(&LIONS_SPIRIT_CONCERTO), own(&LIONS_SPIRIT_DRAIN)],
                ..CHANGE
            }],
            ..BULLET
        },
        Bullet { at: At::Frame(57), ..HOP },
    ],
    effect: Effect { at_cast: &[Change { gives: &[own(&STRIDING_LION)], ..CHANGE }], ..BUFF },
    ..LINGYANG_ACTION
};
// Opens no Diligent Practice window: wuwalab says it does, and is wrong.
static GLORIOUS_PLUNGE: Action = Action {
    label: "Glorious Plunge",
    plays: &[play(M1104, "1104010 AM_AttAck10")],
    input_priority: 1,
    cast_position: Grounded,
    ..POLE_ENTRY
};
static STRIDING_LION_ENTRY: Action = Action {
    label: "Striding Lion",
    plays: &[play(M1104, "1104007 AM_AttAck09")],
    input_priority: 2,
    after: &[&LION_AWAKENS, &STRIVE],
    ..POLE_ENTRY
};

const SPIRIT_LEFT: &[Need] = &[Need::Least(Forte1, 10.0)];
const FERAL_GYRATE: Action = Action {
    node: Node::Forte,
    cast_position: Midair,
    needs: SPIRIT_LEFT,
    holds: &[&STRIDING_LION],
    effect: OPENS_WINDOW,
    ..LINGYANG_ACTION
};
static FERAL_GYRATE1: Action = Action {
    label: "Feral Gyrate 1",
    plays: &[play(M1104, "1104021 AM_AirAttack01")],
    input_priority: 2,
    ..FERAL_GYRATE
};
static FERAL_GYRATE2: Action = Action {
    label: "Feral Gyrate 2",
    plays: &[play(M1104, "1104022 AM_AirAttack02")],
    input_priority: 3,
    after: &[&FERAL_GYRATE1],
    ..FERAL_GYRATE
};
static STORMY_KICKS: Action = Action {
    label: "Stormy Kicks",
    node: Node::Forte,
    plays: &[play(M1104, "1104026 AM_AirAttack03")],
    also: &[Input::Skill],
    cast_position: Midair,
    holds: &[&STRIDING_LION],
    needs: &[Need::Most(Forte1, 9.0)],
    ..BASIC_ATTACK
};
static DISMOUNT: Action = Action {
    label: "Dismount",
    input: Input::Jump,
    cast: Cast::Jump,
    node: Node::Forte,
    holds: &[&STRIDING_LION],
    end_position: Grounded,
    end_skill: Some(20),
    anim_priority: &[(0, 9)],
    cast_priority: 8,
    ..LINGYANG_ACTION
};
static TAIL_STRIKE: Action = Action {
    label: "Tail Strike",
    node: Node::Forte,
    plays: &[play(M1104, "1104016 AM_AirAttck_End_Pro")],
    after: &[&HA, &STORMY_KICKS],
    end_position: Grounded,
    ..BASIC_ATTACK
};

const ROAMER_HIT1: Bullet = Bullet {
    at: At::Hit(1),
    at_hit: &[Change { when: Trigger::Held(&S6), gives: &[own(&DEMONS_TREMBLE)], ..CHANGE }],
    ..BULLET
};
const MOUNTAIN_ROAMER: Action = Action {
    node: Node::Forte,
    cast_position: Midair,
    needs: SPIRIT_LEFT,
    effect: Effect {
        on_cast: Some(|f| {
            if f.after(&FERAL_GYRATE1) {
                f.chain_as(FERAL_GYRATE1.press());
            }
        }),
        ..BUFF
    },
    ..LINGYANG_ACTION
};
static ROAMER: Action = Action {
    label: "Mountain Roamer",
    plays: &[play(M1104, "1104033 AM_AirSkill05")],
    input_priority: 1,
    holds: &[&STRIDING_LION],
    bullets: &[ROAMER_HIT1, Bullet { at: At::Frame(56), ..HOP }],
    ..MOUNTAIN_ROAMER
};
static ROAMER_DILIGENT: Action = Action {
    label: "Mountain Roamer (Diligent Practice)",
    plays: &[play(M1104, "1104033 AM_AirSkill05 被动充能激活")],
    input_priority: 2,
    holds: &[&DILIGENT_WINDOW],
    bullets: &[ROAMER_HIT1, Bullet { at: At::Frame(56), ..HOP }],
    ..MOUNTAIN_ROAMER
};
static ANY_ROAMER: Action = Action {
    label: "Mountain Roamer Resolver",
    input: Input::Skill,
    cast: Cast::Skill,
    resolve: Some(|f, _| Some(if f.is_held(&DILIGENT_WINDOW) { &ROAMER_DILIGENT } else { &ROAMER })),
    ..ACTION
};

static INHERENT_1: Effect = Effect {
    name: "Inherent: Lion's Pride",
    rows: rows(&[buff(1104010001)]),
    stats: &[B1104.line(1104010001)],
    ..PIECE
};
static INHERENT_2: Effect = Effect { name: "Inherent: Diligent Practice", ..PIECE };

static S1: Effect = Effect { name: "Lingyang S1: Lion of Light, Blessings Abound", ..PIECE };
static S2_COOLDOWN: Effect = Effect {
    name: "Lingyang S2: cooldown",
    rows: rows(&[buff(1104002001)]),
    duration: B1104.cooldown(1104002001),
    ..BUFF
};
static S2: Effect = Effect { name: "Lingyang S2: Dominant and Fierce, Power Unbound", ..PIECE };
static S3: Effect = Effect {
    name: "Lingyang S3: Jaw-Dropping Feats, Loud and Wide",
    when: Trigger::Held(&LIONS_VIGOR),
    ..buffs!(B1104, 1104003001, 1104003002).worn()
};
static IMMORTALS_BOW: Effect =
    Effect { name: "Lingyang S4: Immortals Bow, in Reverence Flawed", ..B1104.buff(1104004002) };
static S4: Effect = Effect {
    name: "Lingyang S4: Immortals Bow, in Reverence Flawed",
    rows: rows(&[buff(1104004001)]),
    at_cast: &[Change { when: Trigger::Action(&[&FROSTY_MARKS]), gives: &[team(&IMMORTALS_BOW)], ..CHANGE }],
    ..PIECE
};
static S5: Effect = Effect { name: "Lingyang S5: Seven Stars Shine, Stepped upon High", ..PIECE };
static DEMONS_TREMBLE: Effect = Effect {
    name: "Lingyang S6: Demons Tremble, Divine Power Nigh",
    lost_at_end: Trigger::Action(&[
        &BA1,
        &BA2,
        &BA3,
        &BA4,
        &BA5,
        &FERAL_ROARS,
        &FERAL_GYRATE1,
        &FERAL_GYRATE2,
        &STORMY_KICKS,
    ]),
    ..B1104.buff(1104006012)
};
static S6: Effect = Effect { name: "Lingyang S6: Demons Tremble, Divine Power Nigh", ..PIECE };

static LINGYANG_BREAK: Action = tune_break(94, 70, &[break_hit(72, 72, 160000.0)]);
pub static LINGYANG_RESONATOR: Resonator = Resonator { tier: Rarity::FreeS0, ..resonator!(1104, "Lingyang") };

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
    ..LOADOUT
};
