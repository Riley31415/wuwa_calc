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

static ABSOLUTION: Gear = Gear { name: "Phoebe: Absolution", ..BUFF };
static CONFESSION: Gear = Gear { name: "Phoebe: Confession", ..BUFF };
static RING_OF_MIRRORS: Gear = Gear { name: "Phoebe: Ring of Mirrors", duration: Duration::Frames(60 * 30), ..BUFF };
static RING_RISING: Gear = Gear { duration: Duration::Frames(72), ..BUFF };
static REFRACTION_COOLDOWN: Gear = Gear { duration: Duration::Frames(30), ..BUFF };
static STARFLASH_READY: Gear = Gear { name: "Phoebe: Starflash Ready", ..BUFF };
const READIES_STARFLASH: Gear = Gear {
    at_cast: &[Change { when: Trigger::If(|f| f.forte(2) > 0.0), gives: &[own(&STARFLASH_READY)], ..CHANGE }],
    ..BUFF
};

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
    gear: READIES_STARFLASH,
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "O Come Divine Light",
    plays: &[play(M1506, "1506031 AM_Move_Attack")],
    gear: READIES_STARFLASH,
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
    lacks: &[&STARFLASH_READY],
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
    ..CHAMUELS_STAR
};
static CHAMUELS_STAR3: Action = Action {
    label: "Chamuel's Star 3",
    plays: &[play(M1506, "1506006 AM_Attack03Ex")],
    after: &[&CHAMUELS_STAR2],
    gear: READIES_STARFLASH,
    ..CHAMUELS_STAR
};
static CHAMUELS_STAR_COUNTER: Action = Action {
    label: "Chamuel's Star",
    plays: &[play(M1506, "1506032 AM_Move_AttackEx")],
    holds: &[&RING_OF_MIRRORS],
    gear: READIES_STARFLASH,
    ..PHOEBE_ACTION
};

static TO_WHERE_LIGHT_SHINES: Action = Action {
    label: "To Where Light Shines",
    plays: &[play(M1506, "1506101 AM_Skill01")],
    gear: Gear { at_cast: &[Change { gives: &[own(&RING_OF_MIRRORS), own(&RING_RISING)], ..CHANGE }], ..BUFF },
    ..PHOEBE_ACTION
};
static TELEPORT: Action = Action {
    label: "To Where Light Shines (Teleport)",
    plays: &[play(M1506, "1506102 AM_Skill05")],
    input_priority: 1,
    after: &[&TO_WHERE_LIGHT_SHINES],
    holds: &[&RING_OF_MIRRORS],
    cooldown: Some(42),
    ..PHOEBE_ACTION
};

const ENTERS_MODE: Action = Action {
    node: Node::Forte,
    needs: &[Need::Most(Forte2, 0.0)],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&FRAZZLE)], ..CHANGE }], ..BULLET }],
    ..PHOEBE_ACTION
};
static ABSOLUTION_LITANY: Action = Action {
    label: "Absolution Litany",
    plays: &[play(M1506, "1506501 AM_Mode1")],
    gear: Gear { at_cast: &[Change { takes: &[own(&CONFESSION)], gives: &[own(&ABSOLUTION)], ..CHANGE }], ..BUFF },
    ..ENTERS_MODE
};
static UTTER_CONFESSION: Action = Action {
    label: "Utter Confession",
    plays: &[play(M1506, "1506502 AM_Mode2")],
    gear: Gear { at_cast: &[Change { takes: &[own(&ABSOLUTION)], gives: &[own(&CONFESSION)], ..CHANGE }], ..BUFF },
    ..ENTERS_MODE
};

const STARFLASH_GEAR: Gear = Gear { at_cast: &[Change { takes: &[own(&STARFLASH_READY)], ..CHANGE }], ..BUFF };
const STARFLASH_DEF: Action = Action {
    label: "Starflash",
    node: Node::Forte,
    plays: &[play(M1506, "1506012 AM_Attack_HoldEx1")],
    casts: &[(Forte2, -30.0)],
    holds: &[&STARFLASH_READY],
    needs: HAS_PRAYER,
    gear: STARFLASH_GEAR,
    ..PHOEBE_ACTION
};
static STARFLASH: Action = STARFLASH_DEF;
const AGAINST_FRAZZLE: Gear = Gear { stats: &[(Amp, 256.0, ANY)], when: Trigger::Enemy(&FRAZZLE), ..BUFF };
static STARFLASH_ABSOLUTION: Action = Action {
    label: "Starflash (Absolution)",
    input_priority: 2,
    holds: &[&ABSOLUTION, &STARFLASH_READY],
    casts: &[(Forte2, -15.0)],
    gear: Gear { at_cast: STARFLASH_GEAR.at_cast, ..AGAINST_FRAZZLE },
    ..STARFLASH_DEF
};
const STARFLASH_CONFESSION_DEF: Action = Action {
    label: "Starflash (Confession)",
    input_priority: 1,
    holds: &[&CONFESSION, &STARFLASH_READY],
    lacks: &[&S3],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&FRAZZLE).n(5)], ..CHANGE }], ..BULLET }],
    ..STARFLASH_DEF
};
static STARFLASH_CONFESSION: Action = STARFLASH_CONFESSION_DEF;
const STARFLASH_S3_DEF: Action = Action {
    label: "Starflash (S3 Confession)",
    plays: &[play(M1506, "1506013 AM_Attack_HoldEx2 共鸣3")],
    holds: &[&CONFESSION, &S3, &STARFLASH_READY],
    lacks: &[],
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
    gear: AGAINST_FRAZZLE,
    ..STARFLASH_DEF
};
static FREE_STARFLASH_CONFESSION: Action = Action {
    label: "Forte Heavy - Starflash (Ring of Mirrors, Confession)",
    input: Input::None,
    cast: Cast::None,
    casts: FREE,
    gear: BUFF,
    ..STARFLASH_CONFESSION_DEF
};
static FREE_STARFLASH_S3: Action = Action {
    label: "Forte Heavy - Starflash (Ring of Mirrors, S3 Confession)",
    input: Input::None,
    cast: Cast::None,
    casts: FREE,
    gear: BUFF,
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
static DAWN_COOLDOWN: Cooldown = Cooldown { frames: 60 * 25, ..COOLDOWN };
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
    gear: Gear {
        pays: &[
            Pay { when: Trigger::Held(&ABSOLUTION), stats: &[(MulMv, 255.0, ANY)], ..PAY },
            Pay {
                when: Trigger::All(&[Trigger::Held(&S2), Trigger::Held(&ABSOLUTION), Trigger::Enemy(&FRAZZLE)]),
                stats: &[(Amp, 120.0, ANY)],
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
static INHERENT_1: Gear = Gear { name: "Inherent: Presence", ..PIECE };
static INHERENT_2: Gear =
    Gear { name: "Inherent: Revelation", stats: &[(DmgBonus, 12.0, SPECTRO)], when: IN_MODE, ..PIECE };
static SILENT_PRAYER: Gear = Gear {
    name: "Phoebe: Silent Prayer",
    duration: Duration::Frames(60 * 30),
    stats: &[(Amp, 100.0, SPECTRO_FRAZZLE)],
    pays: &[Pay { stats: &[(ResReduce, 10.0, SPECTRO)], ..PAY }],
    ..BUFF
};
static SILENT_PRAYER_S2: Gear = Gear {
    name: "Phoebe S2: A Boat Adrift in Tears",
    duration: Duration::Frames(60 * 30),
    stats: &[(Amp, 120.0, SPECTRO_FRAZZLE)],
    ..BUFF
};

static S1: Gear = Gear { name: "Phoebe S1: Warm Light and Bedside Wishes", ..PIECE };
static S2: Gear = Gear { name: "Phoebe S2: A Boat Adrift in Tears", ..PIECE };
static S3: Gear = Gear {
    name: "Phoebe S3: Daisy Wreaths and Dreams",
    stats: &[(MulMv, 91.0, ANY)],
    when: Trigger::Action(&[&STARFLASH_ABSOLUTION, &FREE_STARFLASH_ABSOLUTION]),
    ..PIECE
};
static RINGING_BELLS: Gear =
    Gear { name: "Phoebe S4: Ringing Bells on Wings Aloft", stats: &[(ResReduce, 10.0, SPECTRO)], ..BUFF };
static S4: Gear = Gear {
    name: "Phoebe S4: Ringing Bells on Wings Aloft",
    grants: &[Change {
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
static PRAYER_TO_THE_DISTANT_LIGHT: Gear = Gear {
    name: "Phoebe S5: Prayer to the Distant Light",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, SPECTRO)],
    ..BUFF
};
static S5: Gear = Gear {
    name: "Phoebe S5: Prayer to the Distant Light",
    grants: &[Change {
        when: Trigger::Action(&[&GOLDEN_GRACE]),
        gives: &[own(&PRAYER_TO_THE_DISTANT_LIGHT)],
        ..CHANGE
    }],
    ..PIECE
};
static WHISPERING_CHIRPS: Gear = Gear {
    name: "Phoebe S6: Whispering Chirps in Silence",
    duration: Duration::Frames(60 * 20),
    stats: &[(BonusAtk, 10.0, ANY)],
    ..BUFF
};
static S6: Gear = Gear {
    name: "Phoebe S6: Whispering Chirps in Silence",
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
    id: 1506,
    name: "Phoebe",
    gear: Gear { name: "Phoebe", at_hit: &[REFRACTS], ..PIECE },
    inherents: [&INHERENT_1, &INHERENT_2],
    max_forte: Some([0.0, 60.0, 0.0]),
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &DC,
        &MA,
        &MA_SWAP_IN,
        &HA,
        &CHAMUELS_STAR1,
        &CHAMUELS_STAR1_SWAP_IN,
        &CHAMUELS_STAR2,
        &CHAMUELS_STAR3,
        &CHAMUELS_STAR_COUNTER,
        &TO_WHERE_LIGHT_SHINES,
        &TELEPORT,
        &ABSOLUTION_LITANY,
        &UTTER_CONFESSION,
        &STARFLASH,
        &DAWN,
        &GOLDEN_GRACE,
        &ATTENTIVE_HEART,
        &STARFLASH_CONFESSION,
        &STARFLASH_ABSOLUTION,
        &STARFLASH_S3,
        &DAWN_ABSOLUTION,
        &DAWN_ABSOLUTION_S1,
        &DAWN_CONFESSION,
        &DAWN_CONFESSION_S1,
    ],
    ..RESONATOR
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
    rotation![CHAMUELS_STAR1, CHAMUELS_STAR2, CHAMUELS_STAR3, STARFLASH_RESOLVER]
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
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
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
