use crate::buffs;
use crate::buffs::B1104;
use crate::echoes::jinzhou::*;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{FROSTY_RESOLVE, SENTRY_CONSTRUCT, SENTRY_CONSTRUCT_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::gauntlet::BLAZING_JUSTICE;
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

const NO_FORTE: &[(Kind, Kind)] = &[(Forte1, Kind::None)];
presses!(
    1104,
    tag(-722938309): LIONS_SPIRIT_DRAIN,
    tag(-1862737472): own,
    tag(-1848698762): own,
    tag(-850705126): never,
    tag(93326985): never,
);
pieces!(1104);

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
    lost_at_cast: Trigger::Action(&[
        &MOUNTAIN_ROAMER,
        &MOUNTAIN_ROAMER_AFTER_FERAL_GYRATE,
        &MOUNTAIN_ROAMER_AFTER_FERAL_GYRATE_1104034,
    ]),
    ..BUFF
};
static FURIOUS_READY: Effect = Effect {
    name: "Lingyang: Furious Punches Ready",
    rows: rows(&[buff(1104044001)]),
    duration: B1104.lasts(1104044001),
    lost_at_cast: Trigger::Action(FURIOUS),
    ..BUFF
};
static LIONS_VIGOR: Effect = Effect { name: "Lingyang: Lion's Vigor", ..B1104.buff(1104101050) };
const NOT_DRAINING: Trigger = Trigger::Not(&Trigger::Held(&LIONS_SPIRIT_DRAIN));

static LION_AWAKENS: Action = Action {
    renames: NO_FORTE,
    effect: Effect { at_cast: &[Change { when: NOT_DRAINING, gains: &[(Forte1, 40.0)], ..CHANGE }], ..BUFF },
    ..presses::LION_AWAKENS
};
static FROSTY_MARKS: Action = Action {
    name: named("Frosty Marks"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    plays: &[play(M1104, "bullet 1104090001").apart()],
    ..ACTION
};

const READIES_FURIOUS: Bullet = Bullet { at_hit: &[Change { gives: &[own(&FURIOUS_READY)], ..CHANGE }], ..BULLET };
static BA3: Action = Action { bullets: &[Bullet { at: At::Hit(2), ..READIES_FURIOUS }], ..presses::BA3 };
static BA4: Action = Action { bullets: &[Bullet { at: At::Hit(6), ..READIES_FURIOUS }], ..presses::BA4 };
static BA5: Action = Action { bullets: &[Bullet { at: At::Hit(1), ..READIES_FURIOUS }], ..presses::BA5 };
static FERAL_ROARS: Action =
    Action { bullets: &[Bullet { at: At::Hit(2), ..READIES_FURIOUS }], ..presses::FERAL_ROARS };
static DC: Action = Action { bullets: &[Bullet { at: At::Hit(2), ..READIES_FURIOUS }], ..presses::DC };

const fn furious(of: Action) -> Action {
    Action {
        renames: NO_FORTE,
        bullets: &[Bullet {
            at: At::Hit(1),
            at_hit: &[Change { when: NOT_DRAINING, gains: &[(Forte1, 20.0)], ..CHANGE }],
            ..BULLET
        }],
        ..of
    }
}
static FURIOUS_PUNCHES: Action = furious(presses::FURIOUS_PUNCHES);
static FURIOUS_PUNCHES_1104046: Action = furious(presses::FURIOUS_PUNCHES_1104046);
static FURIOUS_PUNCHES_1104047: Action = furious(presses::FURIOUS_PUNCHES_1104047);
static FURIOUS_PUNCHES_1104048: Action = furious(presses::FURIOUS_PUNCHES_1104048);
static FURIOUS_PUNCHES_1104049: Action = furious(presses::FURIOUS_PUNCHES_1104049);
const FURIOUS: &[&Action] = &[
    &FURIOUS_PUNCHES,
    &FURIOUS_PUNCHES_1104046,
    &FURIOUS_PUNCHES_1104047,
    &FURIOUS_PUNCHES_1104048,
    &FURIOUS_PUNCHES_1104049,
];
static STRIVE: Action = Action {
    renames: NO_FORTE,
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
    ..presses::LIONS_VIGOR
};
const STRIVE_S5_PLAY: Play = play(M1104, "1104060 AM_Burst01 共鸣5");
const STRIVE_S5_HIT: Play = Play { hits: &[STRIVE_S5_PLAY.hits[1]], ..STRIVE_S5_PLAY };
static STRIVE_S5: Action = Action {
    name: named("Liberation - Strive: Lion's Vigor").note("S5"),
    node: Node::Liberation,
    plays: &[STRIVE_S5_HIT.apart()],
    ..ACTION
};

const OPENS_WINDOW: Effect = Effect {
    at_cast: &[Change { when: Trigger::Held(&INHERENT_2), gives: &[own(&DILIGENT_WINDOW)], ..CHANGE }],
    ..BUFF
};
static POLE_HOP: Action = Action {
    name: named("Pole Hop"),
    cast: Cast::Basic,
    node: Node::Forte,
    input: Input::None,
    end_skill: Some(0),
    effect: OPENS_WINDOW,
    ..ACTION
};
// A direction held hops him to the next pole, whatever the priority, unless a press cut the move before.
const HOP: Bullet = Bullet { element: NONE, kind: NONE, at_hit: &[Change { plays: &[&POLE_HOP], ..CHANGE }], ..BULLET };

const ENTERS_POLES: &[Bullet] = &[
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
];
const STRIDES: Effect = Effect { at_cast: &[Change { gives: &[own(&STRIDING_LION)], ..CHANGE }], ..BUFF };
// Opens no Diligent Practice window: wuwalab says it does, and is wrong.
const fn pole_entry(of: Action) -> Action {
    Action { bullets: ENTERS_POLES, effect: STRIDES, ..of }
}
static GLORIOUS_PLUNGE: Action = pole_entry(presses::GLORIOUS_PLUNGE);
static GLORIOUS_PLUNGE_1104010: Action = pole_entry(presses::GLORIOUS_PLUNGE_1104010);
static GLORIOUS_PLUNGE_AFTER_LIBERATION: Action = pole_entry(presses::GLORIOUS_PLUNGE_AFTER_LIBERATION);

static FERAL_GYRATE1: Action = Action { effect: OPENS_WINDOW, ..presses::FERAL_GYRATE1 };
static FERAL_GYRATE2: Action = Action { effect: OPENS_WINDOW, ..presses::FERAL_GYRATE2 };
static DISMOUNT: Action = Action {
    name: named("Dismount"),
    input: Input::Jump,
    cast: Cast::Jump,
    node: Node::Forte,
    holds: &[&STRIDING_LION],
    end_skill: Some(20),
    anim_priority: &[(0, 9)],
    cast_priority: 8,
    ..ACTION
};

const ROAMER_HIT1: Bullet = Bullet {
    at: At::Hit(1),
    at_hit: &[Change { when: Trigger::Held(&S6), gives: &[own(&DEMONS_TREMBLE)], ..CHANGE }],
    ..BULLET
};
const fn roams(of: Action) -> Action {
    Action { bullets: &[ROAMER_HIT1, Bullet { at: At::Frame(56), ..HOP }], ..of }
}
static MOUNTAIN_ROAMER: Action = roams(presses::MOUNTAIN_ROAMER);
static MOUNTAIN_ROAMER_WITH_DILIGENT_WINDOW: Action = roams(presses::MOUNTAIN_ROAMER_WITH_DILIGENT_WINDOW);
static MOUNTAIN_ROAMER_AFTER_FERAL_GYRATE: Action = roams(presses::MOUNTAIN_ROAMER_AFTER_FERAL_GYRATE);
static MOUNTAIN_ROAMER_AFTER_FERAL_GYRATE_WITH_DILIGENT_WINDOW: Action =
    roams(presses::MOUNTAIN_ROAMER_AFTER_FERAL_GYRATE_WITH_DILIGENT_WINDOW);
static MOUNTAIN_ROAMER_AFTER_FERAL_GYRATE_1104034: Action = roams(presses::MOUNTAIN_ROAMER_AFTER_FERAL_GYRATE_1104034);
static MOUNTAIN_ROAMER_AFTER_FERAL_GYRATE_1104034_WITH_DILIGENT_WINDOW: Action =
    roams(presses::MOUNTAIN_ROAMER_AFTER_FERAL_GYRATE_1104034_WITH_DILIGENT_WINDOW);

static INHERENT_2: Effect = Effect { name: "Inherent: Diligent Practice", ..PIECE };

static S1: Effect = pieces::S1;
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
static S6: Effect = pieces::S6;

static LINGYANG_BREAK: Action = tune_break(94, 70, &[break_hit(72, 72, 160000.0)]);
pub static LINGYANG_RESONATOR: Resonator =
    Resonator { tier: Rarity::FreeS0, by_table: true, ..resonator!(1104, "Lingyang") };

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
        let on = rotation![
            MECH_ABOMINATION,
            SENTRY_CONSTRUCT.commit(0).then(DODGE),
            LAMPYLUMEN_MYRIAD_1,
            LAMPYLUMEN_MYRIAD_2,
            LAMPYLUMEN_MYRIAD_3.commit(0).then(DODGE),
            STRIVE,
            GLORIOUS_PLUNGE_AFTER_LIBERATION,
            MOUNTAIN_ROAMER,
            MOUNTAIN_ROAMER,
            MOUNTAIN_ROAMER,
            MOUNTAIN_ROAMER,
            MOUNTAIN_ROAMER,
            MOUNTAIN_ROAMER,
            MOUNTAIN_ROAMER,
            MOUNTAIN_ROAMER,
            // FERAL_GYRATE2.insta(), MOUNTAIN_ROAMER_AFTER_FERAL_GYRATE_1104034, // best is 9 skill in practice?
            STORMY_KICKS.insta(),
            FROSTY_MARKS,
        ];
        vec![[rotation![LION_AWAKENS], on.clone()].concat(), [rotation![LION_AWAKENS, BA1, ANCIENT_ARTS], on].concat()]
    },
    ..LOADOUT
};
