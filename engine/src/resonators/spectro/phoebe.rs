use crate::buffs::B1506;
use crate::cooldowns::K1506;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{CAPITANEUS, CAPITANEUS_MAINSLOT, ETERNAL_RADIANCE};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{AUGMENT, RADIANT_DAWN};
use crate::weapons::rectifier::{LUMINOUS_HYMN, STRINGMASTER};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES, OCEANS_GIFT_R5};

const PHOEBE_ACTION: Action = Action { renames: &[(Forte1, Kind::None)], ..ACTION };
const BASIC_ATTACK: Action = Action { input_priority: 1, ..PHOEBE_ACTION };

static ABSOLUTION: Effect = Effect {
    name: "Phoebe: Absolution",
    rows: rows(&[buff(1506200112)]),
    lost_at_cast: Trigger::Action(&[&UTTER_CONFESSION]),
    ..BUFF
};
static CONFESSION: Effect = Effect {
    name: "Phoebe: Confession",
    rows: rows(&[buff(1506200122)]),
    lost_at_cast: Trigger::Action(&[&ABSOLUTION_LITANY]),
    ..BUFF
};
static RING_OF_MIRRORS: Effect = Effect {
    name: "Phoebe: Ring of Mirrors",
    rows: rows(&[buff(1506100224), buff(1506100223)]),
    duration: Duration::Frames(72 + 60 * 30),
    ..BUFF
};
static RING_RISING: Effect = Effect { rows: rows(&[buff(1506100224)]), duration: B1506.lasts(1506100224), ..BUFF };
static REFRACTION_COOLDOWN: Effect =
    Effect { rows: rows(&[buff(1506100210)]), duration: B1506.lasts(1506100210), ..BUFF };
static STARFLASH_READY: Effect = Effect {
    name: "Phoebe: Starflash Ready",
    rows: rows(&[buff(1506200113), buff(1506200115)]),
    lost_at_cast: Trigger::Action(&[&STARFLASH, &STARFLASH_ABSOLUTION, &STARFLASH_CONFESSION, &STARFLASH_S3]),
    ..BUFF
};
const READIES_STARFLASH: Effect = Effect {
    at_cast: &[Change { when: Trigger::If(|f| f.forte(2) > 0.0), gives: &[own(&STARFLASH_READY)], ..CHANGE }],
    ..BUFF
};

// Her heavies and Utter Confession are refused through the start of these.
static WIND_UP: Effect = Effect {
    rows: rows(&[tag(691571478)]),
    duration: Duration::By(|f, _| {
        let lasts: [(&[&'static Action], i32); 6] = [
            (&[&BA1], 24),
            (&[&CHAMUELS_STAR1], 22),
            (&[&BA2, &CHAMUELS_STAR2], 32),
            (&[&BA3, &CHAMUELS_STAR3, &DC, &CHAMUELS_STAR_COUNTER], 40),
            (&[&HA], 60),
            (&[&MA], 39 + 65),
        ];
        Time::frames(lasts.iter().find(|(of, _)| f.runs_any(of)).map_or(0, |of| of.1))
    }),
    lost_at_cast: Trigger::Not(&WINDS_UP),
    ..BUFF
};
const WINDS_UP: Trigger = Trigger::Action(&[
    &BA1,
    &BA2,
    &BA3,
    &CHAMUELS_STAR1,
    &CHAMUELS_STAR2,
    &CHAMUELS_STAR3,
    &DC,
    &CHAMUELS_STAR_COUNTER,
    &HA,
    &MA,
]);

static BA1: Action = Action {
    label: "O Come Divine Light 1",
    plays: &[play(M1506, "1506001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&RING_OF_MIRRORS],
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action =
    Action { cast_position: Grounded, lacks: &[&RING_OF_MIRRORS], ..on_input(&BA1, Input::SwapIn) };
static BA2: Action = Action {
    label: "O Come Divine Light 2",
    plays: &[play(M1506, "1506002 AM_Attack02")],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "O Come Divine Light 3",
    plays: &[play(M1506, "1506003 AM_Attack03")],
    after: &[&BA2],
    effect: READIES_STARFLASH,
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "O Come Divine Light",
    plays: &[play(M1506, "1506031 AM_Move_Attack")],
    effect: READIES_STARFLASH,
    ..PHOEBE_ACTION
};
static MA: Action = Action {
    label: "O Come Divine Light",
    plays: &[play(M1506, "1506020 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action = Action { cast_position: Midair, ..on_input(&MA, Input::SwapIn) };
const HAS_PRAYER: &[Need] = &[Need::Least(Forte2, 1.0)];
static HA: Action = Action {
    label: "O Come Divine Light",
    plays: &[play(M1506, "1506011 AM_Attack_Hold")],
    needs: HAS_PRAYER,
    lacks: &[&WIND_UP, &STARFLASH_READY],
    cast_position: Grounded,
    ..PHOEBE_ACTION
};

static REFRACTED_HOLY_LIGHT: Action = Action {
    label: "Ring of Mirrors: Refracted Holy Light",
    node: Node::Skill,
    plays: &[play(M1506, "1506600").apart()],
    ..PHOEBE_ACTION
};
const REFRACTS: Change = Change {
    when: Trigger::All(&[
        Trigger::Action(&[&BA1, &BA2, &BA3, &DC]),
        Trigger::Held(&RING_OF_MIRRORS),
        Trigger::Not(&Trigger::Held(&RING_RISING)),
        Trigger::Not(&Trigger::Held(&REFRACTION_COOLDOWN)),
    ]),
    gives: &[own(&REFRACTION_COOLDOWN)],
    plays: &[&REFRACTED_HOLY_LIGHT],
    ..CHANGE
};

const CHAMUELS_STAR: Action = Action { holds: &[&RING_OF_MIRRORS], ..BASIC_ATTACK };
static CHAMUELS_STAR1: Action = Action {
    label: "Chamuel's Star 1",
    plays: &[play(M1506, "1506004 AM_Attack01Ex")],
    cast_position: Grounded,
    input_priority: 0,
    ..CHAMUELS_STAR
};
static CHAMUELS_STAR1_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&RING_OF_MIRRORS], ..on_input(&CHAMUELS_STAR1, Input::SwapIn) };
static CHAMUELS_STAR2: Action = Action {
    label: "Chamuel's Star 2",
    plays: &[play(M1506, "1506005 AM_Attack02Ex")],
    after: &[&CHAMUELS_STAR1],
    holds: &[],
    ..CHAMUELS_STAR
};
static CHAMUELS_STAR3: Action = Action {
    label: "Chamuel's Star 3",
    plays: &[play(M1506, "1506006 AM_Attack03Ex")],
    after: &[&CHAMUELS_STAR2],
    holds: &[],
    effect: READIES_STARFLASH,
    ..CHAMUELS_STAR
};
static CHAMUELS_STAR_COUNTER: Action = Action {
    label: "Chamuel's Star",
    plays: &[play(M1506, "1506032 AM_Move_AttackEx")],
    input_priority: 11,
    holds: &[&RING_OF_MIRRORS],
    effect: READIES_STARFLASH,
    ..PHOEBE_ACTION
};

static TELEPORT_OPEN: Effect = Effect {
    rows: rows(&[skill(1506101)]),
    duration: Duration::Frames(K1506.stays_open(1506101)),
    lost_at_cast: Trigger::Action(&[&TELEPORT]),
    ..BUFF
};
static TO_WHERE_LIGHT_SHINES: Action = Action {
    label: "To Where Light Shines",
    plays: &[play(M1506, "1506101 AM_Skill01")],
    bullets: &[Bullet {
        at: At::Frame(K1506.opens(1506101)),
        commit: Some(0),
        element: NONE,
        kind: NONE,
        at_hit: &[Change { gives: &[own(&TELEPORT_OPEN)], ..CHANGE }],
        ..BULLET
    }],
    effect: Effect { at_cast: &[Change { gives: &[own(&RING_OF_MIRRORS), own(&RING_RISING)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..PHOEBE_ACTION
};
static TELEPORT: Action = Action {
    label: "To Where Light Shines (Teleport)",
    plays: &[play(M1506, "1506102 AM_Skill05")],
    input_priority: 1,
    holds: &[&TELEPORT_OPEN],
    ..PHOEBE_ACTION
};

const ENTERS_MODE: Action = Action {
    node: Node::Forte,
    needs: &[Need::Most(Forte2, 0.0)],
    lacks: &[&WIND_UP],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&FRAZZLE)], ..CHANGE }], ..BULLET }],
    ..PHOEBE_ACTION
};
static ABSOLUTION_LITANY: Action = Action {
    label: "Absolution Litany",
    plays: &[play(M1506, "1506501 AM_Mode1")],
    effect: Effect { at_cast: &[Change { gives: &[own(&ABSOLUTION)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ENTERS_MODE
};
static UTTER_CONFESSION: Action = Action {
    label: "Utter Confession",
    plays: &[play(M1506, "1506502 AM_Mode2")],
    effect: Effect { at_cast: &[Change { gives: &[own(&CONFESSION)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ENTERS_MODE
};

const STARFLASH_DEF: Action = Action {
    label: "Starflash",
    cast_position: Grounded,
    node: Node::Forte,
    plays: &[play(M1506, "1506012 AM_Attack_HoldEx1")],
    casts: &[(Forte2, -30.0)],
    holds: &[&STARFLASH_READY],
    lacks: &[&WIND_UP],
    needs: HAS_PRAYER,
    ..PHOEBE_ACTION
};
static STARFLASH: Action = STARFLASH_DEF;
const AGAINST_FRAZZLE: Effect = Effect { stats: &[B1506.line(1506200116)], when: Trigger::Enemy(&FRAZZLE), ..BUFF };
static STARFLASH_ABSOLUTION: Action = Action {
    label: "Starflash (Absolution)",
    input_priority: 2,
    holds: &[&ABSOLUTION, &STARFLASH_READY],
    casts: &[(Forte2, -15.0)],
    effect: AGAINST_FRAZZLE,
    ..STARFLASH_DEF
};
const STARFLASH_CONFESSION_DEF: Action = Action {
    label: "Starflash (Confession)",
    plays: &[play(M1506, "1506013 AM_Attack_HoldEx2")],
    input_priority: 1,
    holds: &[&CONFESSION, &STARFLASH_READY],
    lacks: &[&WIND_UP, &S3],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&FRAZZLE).n(5)], ..CHANGE }], ..BULLET }],
    ..STARFLASH_DEF
};
static STARFLASH_CONFESSION: Action = STARFLASH_CONFESSION_DEF;
const STARFLASH_S3_DEF: Action = Action {
    label: "Starflash (S3 Confession)",
    plays: &[play(M1506, "1506013 AM_Attack_HoldEx2 共鸣3")],
    holds: &[&CONFESSION, &S3, &STARFLASH_READY],
    lacks: &[&WIND_UP],
    ..STARFLASH_CONFESSION_DEF
};
static STARFLASH_S3: Action = STARFLASH_S3_DEF;
static STARFLASH_RESOLVER: Action = Action {
    label: "Starflash Resolver",
    resolve: Some(|f, _| {
        Some(if f.is_held(&ABSOLUTION) {
            &STARFLASH_ABSOLUTION
        } else if !f.is_held(&CONFESSION) {
            &STARFLASH
        } else if f.is_held(&S3) {
            &STARFLASH_S3
        } else {
            &STARFLASH_CONFESSION
        })
    }),
    ..ACTION
};
const FREE: &[(Kind, f64)] = &[(Forte2, 0.0)];
static FREE_STARFLASH_ABSOLUTION: Action = Action {
    label: "Forte Heavy - Starflash (Ring of Mirrors, Absolution)",
    input: Input::None,
    cast: Cast::None,
    casts: FREE,
    effect: AGAINST_FRAZZLE,
    ..STARFLASH_DEF
};
static FREE_STARFLASH_CONFESSION: Action = Action {
    label: "Forte Heavy - Starflash (Ring of Mirrors, Confession)",
    input: Input::None,
    cast: Cast::None,
    casts: FREE,
    effect: BUFF,
    ..STARFLASH_CONFESSION_DEF
};
static FREE_STARFLASH_S3: Action = Action {
    label: "Forte Heavy - Starflash (Ring of Mirrors, S3 Confession)",
    input: Input::None,
    cast: Cast::None,
    casts: FREE,
    effect: BUFF,
    ..STARFLASH_S3_DEF
};

const DAWN_HIT: Bullet = Bullet {
    at: At::Hit(1),
    on_hit: Some(|f| {
        if f.is_held(&CONFESSION) {
            let frazzle = if f.is_held(&S1) { f.enemy_max(&FRAZZLE) } else { 8 };
            f.apply_on(f.enemy(), &FRAZZLE, frazzle);
        }
    }),
    ..BULLET
};
const DAWN_ABSOLUTION_S1_HIT: Hit = play(M1506, "bullet 1506202005").hits[0];
const DAWN_CONFESSION_S1_HIT: Hit = play(M1506, "bullet 1506202006").hits[0];
static DAWN_COOLDOWN: Cooldown = K1506.cooldown(1506200);
const DAWN_DEF: Action = Action {
    label: "Dawn of Enlightenment",
    plays: &[play(M1506, "1506200 AM_Burst")],
    cast_position: Grounded,
    bullets: &[DAWN_HIT],
    shared_cooldown: Some(&DAWN_COOLDOWN),
    ..PHOEBE_ACTION
};
static DAWN: Action = DAWN_DEF;
static DAWN_ABSOLUTION: Action = Action {
    label: "Dawn of Enlightenment (Absolution)",
    plays: &[play(M1506, "1506200 AM_Burst 65bec1d9")],
    input_priority: 2,
    holds: &[&ABSOLUTION],
    lacks: &[&S1],
    ..DAWN_DEF
};
static DAWN_ABSOLUTION_S1: Action = Action {
    label: "Dawn of Enlightenment (Absolution S1)",
    plays: &[play(M1506, "1506200 AM_Burst 65bec1d9")],
    input_priority: 2,
    holds: &[&ABSOLUTION, &S1],
    bullets: &[Bullet { mv: Some(DAWN_ABSOLUTION_S1_HIT.mv), gives: DAWN_ABSOLUTION_S1_HIT.gives, ..DAWN_HIT }],
    ..DAWN_DEF
};
static DAWN_CONFESSION: Action = Action {
    label: "Dawn of Enlightenment (Confession)",
    input_priority: 1,
    holds: &[&CONFESSION],
    lacks: &[&S1],
    ..DAWN_DEF
};
static DAWN_CONFESSION_S1: Action = Action {
    label: "Dawn of Enlightenment (Confession S1)",
    input_priority: 1,
    holds: &[&CONFESSION, &S1],
    bullets: &[Bullet { mv: Some(DAWN_CONFESSION_S1_HIT.mv), gives: DAWN_CONFESSION_S1_HIT.gives, ..DAWN_HIT }],
    ..DAWN_DEF
};
static DAWN_RESOLVER: Action = Action {
    label: "Liberation Resolver",
    input: Input::Liberation,
    cast_priority: 10,
    cast: Cast::Liberation,
    resolve: Some(|f, _| {
        let s1 = f.is_held(&S1);
        Some(if f.is_held(&ABSOLUTION) {
            if s1 { &DAWN_ABSOLUTION_S1 } else { &DAWN_ABSOLUTION }
        } else if !f.is_held(&CONFESSION) {
            &DAWN
        } else if s1 {
            &DAWN_CONFESSION_S1
        } else {
            &DAWN_CONFESSION
        })
    }),
    ..ACTION
};

static GOLDEN_GRACE: Action =
    Action { label: "Golden Grace", plays: &[play(M1506, "1506300 AM_SkillQte")], ..PHOEBE_ACTION };
static ATTENTIVE_HEART: Action = Action {
    label: "Attentive Heart",
    input: Input::SwapOut,
    cast: Cast::Outro,
    plays: &[play(M1506, "1506400 AM_ExitSkill")],
    effect: Effect {
        pays: &[
            Pay { when: Trigger::Held(&ABSOLUTION), stats: &[(MulMv, 255.0, ANY)], ..PAY },
            Pay {
                when: Trigger::All(&[Trigger::Held(&S2), Trigger::Held(&ABSOLUTION), Trigger::Enemy(&FRAZZLE)]),
                stats: &[B1506.line(1506000040)],
                ..PAY
            },
        ],
        at_cast: &[
            Change {
                when: Trigger::Held(&CONFESSION),
                gives: &[team(&SILENT_PRAYER), enemy(&FRAZZLE_SLOWED)],
                ..CHANGE
            },
            Change {
                when: Trigger::All(&[Trigger::Held(&CONFESSION), Trigger::Held(&S2)]),
                gives: &[team(&SILENT_PRAYER_S2)],
                ..CHANGE
            },
        ],
        ..BUFF
    },
    ..PHOEBE_ACTION
};

const IN_MODE: Trigger = Trigger::Any(&[Trigger::Held(&ABSOLUTION), Trigger::Held(&CONFESSION)]);
static INHERENT_1: Effect = Effect { name: "Inherent: Presence", ..PIECE };
static INHERENT_2: Effect = Effect { name: "Inherent: Revelation", when: IN_MODE, ..B1506.buff(1506000020).worn() };
static SILENT_PRAYER: Effect = Effect {
    name: "Phoebe: Silent Prayer",
    rows: rows(&[buff(1506000111), buff(1506000112), buff(1506000113)]),
    duration: B1506.lasts(1506000111),
    stats: &[B1506.line(1506000113)],
    pays: &[Pay { stats: &[B1506.line(1506000112)], ..PAY }],
    ..BUFF
};
static SILENT_PRAYER_S2: Effect = Effect {
    name: "Phoebe S2: A Boat Adrift in Tears",
    rows: rows(&[buff(1506000114)]),
    duration: Duration::Frames(60 * 30),
    stats: &[(Amp, B1506.line(1506000114).1 - B1506.line(1506000113).1, SPECTRO_FRAZZLE)],
    ..BUFF
};

static S1: Effect = Effect { name: "Phoebe S1: Warm Light and Bedside Wishes", ..PIECE };
static S2: Effect = Effect { name: "Phoebe S2: A Boat Adrift in Tears", ..PIECE };
static S3: Effect = Effect {
    name: "Phoebe S3: Daisy Wreaths and Dreams",
    rows: rows(&[buff(1506000050)]),
    stats: &[(MulMv, 91.0, ANY)],
    when: Trigger::Action(&[&STARFLASH_ABSOLUTION, &FREE_STARFLASH_ABSOLUTION]),
    ..PIECE
};
static RINGING_BELLS: Effect = Effect { name: "Phoebe S4: Ringing Bells on Wings Aloft", ..B1506.buff(1506000061) };
static S4: Effect = Effect {
    name: "Phoebe S4: Ringing Bells on Wings Aloft",
    rows: rows(&[buff(1506000060)]),
    after_hit: &[Change {
        when: Trigger::Action(&[
            &BA1,
            &BA2,
            &BA3,
            &DC,
            &CHAMUELS_STAR1,
            &CHAMUELS_STAR2,
            &CHAMUELS_STAR3,
            &CHAMUELS_STAR_COUNTER,
        ]),
        gives: &[enemy(&RINGING_BELLS)],
        ..CHANGE
    }],
    ..PIECE
};
static PRAYER_TO_THE_DISTANT_LIGHT: Effect =
    Effect { name: "Phoebe S5: Prayer to the Distant Light", ..B1506.buff(1506000071) };
static S5: Effect = Effect {
    name: "Phoebe S5: Prayer to the Distant Light",
    rows: rows(&[buff(1506000070)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&GOLDEN_GRACE]),
        gives: &[own(&PRAYER_TO_THE_DISTANT_LIGHT)],
        ..CHANGE
    }],
    ..PIECE
};
static WHISPERING_CHIRPS: Effect = Effect { name: "Phoebe S6: Whispering Chirps in Silence", ..B1506.buff(1506000081) };
static S6: Effect = Effect {
    name: "Phoebe S6: Whispering Chirps in Silence",
    rows: rows(&[buff(1506000080)]),
    on_cast: Some(|f| {
        if !f.runs(&TO_WHERE_LIGHT_SHINES) || !IN_MODE.met(f) {
            return;
        }
        f.apply(&WHISPERING_CHIRPS, 1);
        f.queue(if f.is_held(&ABSOLUTION) {
            &FREE_STARFLASH_ABSOLUTION
        } else if f.is_held(&S3) {
            &FREE_STARFLASH_S3
        } else {
            &FREE_STARFLASH_CONFESSION
        });
    }),
    ..PIECE
};

static PHOEBE_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Phoebe",
        at_cast: &[Change { when: WINDS_UP, gives: &[own(&WIND_UP)], ..CHANGE }],
        at_hit: &[REFRACTS],
        ..PIECE
    },
    max_forte: Some([0.0, 60.0, 0.0]),
    ..resonator!(1506, "Phoebe")
};

static BASIC1_RESOLVER: Action = Action {
    label: "Basic 1 Resolver",
    input: Input::Basic,
    cast_priority: 2,
    cast: Cast::Basic,
    resolve: Some(|f, _| Some(if f.is_held(&RING_OF_MIRRORS) { &CHAMUELS_STAR1 } else { &BA1 })),
    ..ACTION
};
fn chamuels_starflash() -> Vec<Word> {
    rotation![CHAMUELS_STAR1, CHAMUELS_STAR2, CHAMUELS_STAR3.commit(0), DODGE, STARFLASH_RESOLVER]
}

const PHOEBE_BUILD: Loadout = Loadout {
    resonator: &PHOEBE_RESONATOR,
    weapons: &[
        &LUMINOUS_HYMN,
        &COSMIC_RIPPLES,
        &BOSON_ASTROLABE,
        &STRINGMASTER,
        &AUGMENT,
        &RADIANT_DAWN,
        &OCEANS_GIFT_R5,
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Spectro3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Heavy, Sub::Basic, Sub::FlatAtk]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Basic, Sub::Liberation])
    },
    ..LOADOUT
};
pub static PHOEBE_CONFESSION: Loadout = Loadout {
    id: 15061,
    sets: &[five(&HERON_MAINSLOT, &MOONLIT_CLOUDS), five(&CAPITANEUS_MAINSLOT, &ETERNAL_RADIANCE)],
    rotations: |_| {
        let ending = || [chamuels_starflash(), rotation![HERON.insta(), ATTENTIVE_HEART]].concat();
        let swap_in = [
            rotation![SWAP_IN, BASIC1_RESOLVER, UTTER_CONFESSION, DAWN_RESOLVER],
            rotation![TO_WHERE_LIGHT_SHINES.commit(0), DODGE],
            chamuels_starflash(),
            rotation![CHAMUELS_STAR1, CHAMUELS_STAR2, CHAMUELS_STAR3.commit(0), DODGE],
            ending(),
        ];
        let intro = [
            rotation![GOLDEN_GRACE, DAWN_RESOLVER, UTTER_CONFESSION.commit(0), DODGE],
            rotation![TO_WHERE_LIGHT_SHINES.commit(0), DODGE],
            chamuels_starflash(),
            ending(),
        ];
        vec![[swap_in.concat(), intro.concat()].concat()]
    },
    ..PHOEBE_BUILD
};
pub static PHOEBE_ABSOLUTION: Loadout = Loadout {
    id: 15062,
    sets: &[five(&CAPITANEUS_MAINSLOT, &ETERNAL_RADIANCE)],
    rotations: |_| {
        vec![
            [
                rotation![GOLDEN_GRACE, CAPITANEUS, DAWN_RESOLVER, ABSOLUTION_LITANY.commit(0), DODGE],
                rotation![TO_WHERE_LIGHT_SHINES.commit(0), DODGE],
                chamuels_starflash(),
                chamuels_starflash(),
                chamuels_starflash(),
                chamuels_starflash(),
                rotation![ATTENTIVE_HEART],
            ]
            .concat(),
        ]
    },
    ..PHOEBE_BUILD
};
