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

presses!(
    1506,
    ..PHOEBE_ACTION,
    tag(1615892223): RING_OF_MIRRORS,
    tag(-1876550146): STARFLASH_READY,
    tag(-1812350413): always,
    tag(672724995): never,
    tag(37344055): never,
    tag(-248004880): never,
    unread("GetDynamicEntity(GetCustomEntityId(EntityId,1)):tag行为状态.逻辑状态.隐身.不被子弹命中"): never,
    unread("VSize(Conv_VectorDoubleToVector(D_Subtract_VectorVector(D_K2_GetActorLocation(),D_K2_GetActorLocation())))<600"): RING_OF_MIRRORS,
    unread("D_LineTraceSingleForObjects(D_K2_GetActorLocation(),D_Add_VectorVector(D_K2_GetActorLocation(),EX_6E),[0,1,5],False,0,0,0,True,[1,0,0,1],[0,1,0,1],5)"): never,
);

const PHOEBE_ACTION: Action = Action { renames: &[(Forte1, Kind::None)], ..ACTION };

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
    lost_at_cast: Trigger::Action(&[&STARFLASH, &STARFLASH_S3, &STARFLASH_CONFESSION, &STARFLASH_CONFESSION_S3]),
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
            (&[&BA3, &CHAMUELS_STAR3, &DC, &CHAMUELS_STAR_DC], 40),
            (&[&HA], 60),
            (&[&PLUNGE], 39 + 65),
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
    &CHAMUELS_STAR_DC,
    &HA,
    &PLUNGE,
]);

static BA3: Action = Action { effect: READIES_STARFLASH, ..presses::BA3 };
static DC: Action = Action { effect: READIES_STARFLASH, ..presses::DC };
static CHAMUELS_STAR3: Action = Action { effect: READIES_STARFLASH, ..presses::CHAMUELS_STAR3 };
static CHAMUELS_STAR_DC: Action = Action { effect: READIES_STARFLASH, ..presses::CHAMUELS_STAR_DC };

static REFRACTED_HOLY_LIGHT: Action = Action {
    name: named("Ring of Mirrors: Refracted Holy Light"),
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

static TELEPORT_OPEN: Effect = Effect {
    rows: rows(&[skill(1506101)]),
    duration: Duration::Frames(K1506.stays_open(1506101)),
    lost_at_cast: Trigger::Action(&[&TO_WHERE_LIGHT_SHINES_TELEPORT]),
    ..BUFF
};

static TO_WHERE_LIGHT_SHINES: Action = Action {
    bullets: &[Bullet {
        at: At::Frame(K1506.opens(1506101)),
        commit: Some(0),
        element: NONE,
        kind: NONE,
        at_hit: &[Change { gives: &[own(&TELEPORT_OPEN)], ..CHANGE }],
        ..BULLET
    }],
    effect: Effect { at_cast: &[Change { gives: &[own(&RING_OF_MIRRORS), own(&RING_RISING)], ..CHANGE }], ..BUFF },
    ..presses::TO_WHERE_LIGHT_SHINES
};
static TO_WHERE_LIGHT_SHINES_TELEPORT: Action =
    Action { name: noted("Teleport"), ..presses::TO_WHERE_LIGHT_SHINES_MID_AIR };

const ENTERS_MODE: &[Need] = &[Need::Most(Forte2, 0.0)];
const FRAZZLES: &[Bullet] =
    &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&FRAZZLE)], ..CHANGE }], ..BULLET }];
static ABSOLUTION_LITANY: Action = Action {
    needs: ENTERS_MODE,
    bullets: FRAZZLES,
    effect: Effect { at_cast: &[Change { gives: &[own(&ABSOLUTION)], ..CHANGE }], ..BUFF },
    ..presses::ABSOLUTION_LITANY
};
static UTTER_CONFESSION: Action = Action {
    needs: ENTERS_MODE,
    bullets: FRAZZLES,
    effect: Effect { at_cast: &[Change { gives: &[own(&CONFESSION)], ..CHANGE }], ..BUFF },
    ..presses::UTTER_CONFESSION
};

const AGAINST_FRAZZLE: Effect = Effect { stats: &[B1506.line(1506200116)], when: Trigger::Enemy(&FRAZZLE), ..BUFF };
static STARFLASH: Action = Action { name: noted("Absolution"), effect: AGAINST_FRAZZLE, ..presses::STARFLASH };
static STARFLASH_S3: Action =
    Action { name: noted("S3 Absolution"), effect: AGAINST_FRAZZLE, ..presses::STARFLASH_WITH_ABSOLUTION };
const CONFESSION_LANDS: Bullet =
    Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&FRAZZLE).n(5)], ..CHANGE }], ..BULLET };
static STARFLASH_CONFESSION: Action = Action {
    name: noted("Confession"),
    bullets: &[Bullet { at: At::Effect(Forte2), ..BULLET }, CONFESSION_LANDS],
    ..presses::STARFLASH_1506013
};
static STARFLASH_CONFESSION_S3: Action = Action {
    name: noted("S3 Confession"),
    bullets: STARFLASH_CONFESSION.bullets,
    ..presses::STARFLASH_1506013_WITH_S3
};
static STARFLASH_RESOLVER: Action = Action {
    name: named("Starflash Resolver"),
    resolve: Some(|f, _| {
        let s3 = f.is_held(&S3);
        Some(if f.is_held(&ABSOLUTION) {
            if s3 { &STARFLASH_S3 } else { &STARFLASH }
        } else if s3 {
            &STARFLASH_CONFESSION_S3
        } else {
            &STARFLASH_CONFESSION
        })
    }),
    ..ACTION
};
static FREE_STARFLASH_ABSOLUTION: Action = Action {
    name: named("Forte Heavy - Starflash").note("Ring of Mirrors, Absolution"),
    form_of: None,
    input: Input::None,
    cast: Cast::None,
    effect: AGAINST_FRAZZLE,
    bullets: &[],
    ..presses::STARFLASH_WITH_ABSOLUTION
};
static FREE_STARFLASH_CONFESSION: Action = Action {
    name: named("Forte Heavy - Starflash").note("Ring of Mirrors, S3 Confession"),
    form_of: None,
    input: Input::None,
    cast: Cast::None,
    bullets: &[CONFESSION_LANDS],
    ..presses::STARFLASH_1506013_WITH_S3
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
static DAWN_OF_ENLIGHTENMENT: Action = Action { bullets: &[DAWN_HIT], ..presses::DAWN_OF_ENLIGHTENMENT };
static DAWN_OF_ENLIGHTENMENT_ABSOLUTION: Action = Action {
    name: noted("Absolution"),
    input_priority: 2,
    lacks: &[&S1],
    bullets: &[DAWN_HIT],
    ..presses::DAWN_OF_ENLIGHTENMENT_WITH_ABSOLUTION
};
static DAWN_OF_ENLIGHTENMENT_ABSOLUTION_S1: Action = Action {
    name: noted("Absolution S1"),
    input_priority: 2,
    holds: &[&ABSOLUTION, &S1],
    bullets: &[Bullet { mv: Some(DAWN_ABSOLUTION_S1_HIT.mv), gives: DAWN_ABSOLUTION_S1_HIT.gives, ..DAWN_HIT }],
    ..presses::DAWN_OF_ENLIGHTENMENT_WITH_ABSOLUTION
};
static DAWN_OF_ENLIGHTENMENT_CONFESSION: Action = Action {
    name: noted("Confession"),
    form_of: Some(&DAWN_OF_ENLIGHTENMENT),
    input_priority: 1,
    holds: &[&CONFESSION],
    lacks: &[&S1],
    bullets: &[DAWN_HIT],
    ..presses::DAWN_OF_ENLIGHTENMENT
};
static DAWN_CONFESSION_S1: Action = Action {
    name: noted("Confession S1"),
    form_of: Some(&DAWN_OF_ENLIGHTENMENT),
    input_priority: 1,
    holds: &[&CONFESSION, &S1],
    bullets: &[Bullet { mv: Some(DAWN_CONFESSION_S1_HIT.mv), gives: DAWN_CONFESSION_S1_HIT.gives, ..DAWN_HIT }],
    ..presses::DAWN_OF_ENLIGHTENMENT
};
static DAWN_RESOLVER: Action = Action {
    name: named("Liberation Resolver"),
    input: Input::Liberation,
    cast_priority: 10,
    cast: Cast::Liberation,
    resolve: Some(|f, _| {
        let s1 = f.is_held(&S1);
        Some(if f.is_held(&ABSOLUTION) {
            if s1 { &DAWN_OF_ENLIGHTENMENT_ABSOLUTION_S1 } else { &DAWN_OF_ENLIGHTENMENT_ABSOLUTION }
        } else if !f.is_held(&CONFESSION) {
            &DAWN_OF_ENLIGHTENMENT
        } else if s1 {
            &DAWN_CONFESSION_S1
        } else {
            &DAWN_OF_ENLIGHTENMENT_CONFESSION
        })
    }),
    ..ACTION
};

static ATTENTIVE_HEART: Action = Action {
    name: named("Attentive Heart"),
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
static INHERENT_2: Effect = Effect { name: "Inherent: Revelation", ..B1506.buff(1506000020).worn() };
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
static S3: Effect = Effect { name: "Phoebe S3: Daisy Wreaths and Dreams", rows: rows(&[buff(1506000050)]), ..PIECE };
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
            &CHAMUELS_STAR_DC,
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
        f.queue(if f.is_held(&ABSOLUTION) { &FREE_STARFLASH_ABSOLUTION } else { &FREE_STARFLASH_CONFESSION });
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
    name: named("Basic 1 Resolver"),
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
