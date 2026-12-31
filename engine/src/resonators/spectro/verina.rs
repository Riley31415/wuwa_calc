use crate::buffs::B1503;
use crate::bullets::F1503;
use crate::echoes::jinzhou::{FALLACY, FALLACY_MAINSLOT, REJUVENATING_GLOW};
use crate::echoes::lahairoi::{SPACETREK_EXPLORER, SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE};
use crate::echoes::mainstats::Main;
use crate::echoes::mengzhou::{FORMRENDER, FORMRENDER_MAINSLOT, TINGED_YEARNING};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::electro::hsin::HSIN_RESONATOR;
use crate::resonators::electro::suoming::SUOMING_RESONATOR;
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::resonators::shared::{deals, once_a_second};
use crate::resonators::spectro::jinhsi::JINHSI_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::VARIATION;

presses!(
    1503,
    skill(1503106): never,
    tag(1408565378): Need::Least(Forte1, 1.0),
    tag(1391787759): Need::Least(Forte1, 1.0),
    tag(1375010140): Need::Least(Forte1, 1.0),
    skill(1503406): never
);
pieces!(1503);
const NO_FORTE: &[Need] = &[Need::Most(Forte1, 0.0)];
const A_FORTE: &[Need] = &[Need::Least(Forte1, 1.0)];
const SPEND_FORTE: &[(Kind, f64)] = &[(Forte1, -1.0)];

static HA: Action = Action {
    input: Input::BasicHold,
    plays: &[play(M1503, "1503608 AM_Skill03_End")],
    casts: &[(Stamina, -3000.0)],
    needs: NO_FORTE,
    cast_position: Grounded,
    ..ACTION
};
// How many mid-air Basics since she left the ground, three at most.
static MIDAIR_BASICS: Effect = Effect {
    rows: rows(&[buff(1503011001)]),
    max_stacks: 3,
    lost_at_cast: Trigger::If(|f| f.me().position != Midair),
    lost_on_swap: true,
    ..BUFF
};
const COUNTS: Effect = Effect { at_cast: &[Change { gives: &[own(&MIDAIR_BASICS)], ..CHANGE }], ..BUFF };
static MA1: Action = Action { effect: COUNTS, ..presses::MA1 };
static MA1_SWAP_IN: Action = Action { effect: COUNTS, ..presses::BA1_SWAP_IN };
static MA2: Action = Action { effect: COUNTS, ..presses::MA2 };
static MA3: Action = Action { effect: COUNTS, ..presses::MA3 };
static HA_MID_AIR: Action = Action { name: noted("Mid-Air"), ..presses::HA };

const STARFLOWER_CONCERTO: &[Change] = &[Change { gains: &[(Concerto, 1200.0)], ..CHANGE }];
const STARFLOWER_MIDAIR: Effect = Effect { at_hit: STARFLOWER_CONCERTO, ..COUNTS };
static STARFLOWER_BLOOMS_HA: Action = Action {
    input: Input::BasicHold,
    node: Node::Forte,
    plays: &[play(M1503, "1503609 AM_Skill03_End_Special")],
    bullets: &[Bullet { at: At::Hit(1), at_hit: STARFLOWER_CONCERTO, ..BULLET }],
    casts: SPEND_FORTE,
    cast_position: Grounded,
    needs: A_FORTE,
    ..ACTION
};
static STARFLOWER_BLOOMS_HA_TAP: Action = Action {
    after: &[&VERDANT_GROWTH, &HA, &STARFLOWER_BLOOMS_HA],
    cast_position: Grounded,
    needs: A_FORTE,
    input_priority: 1,
    ..on_input(&STARFLOWER_BLOOMS_HA, Input::Basic)
};
static STARFLOWER_BLOOMS_MA1: Action =
    Action { casts: SPEND_FORTE, effect: STARFLOWER_MIDAIR, ..presses::MA1_WITHOUT_3_MIDAIR_BASICS };
static STARFLOWER_BLOOMS_MA1_SWAP_IN: Action = Action {
    casts: SPEND_FORTE,
    effect: STARFLOWER_MIDAIR,
    form_of: Some(&STARFLOWER_BLOOMS_MA1),
    ..presses::BA1_SWAP_IN_WITH_FORTE1
};
static STARFLOWER_BLOOMS2: Action =
    Action { casts: SPEND_FORTE, effect: STARFLOWER_MIDAIR, ..presses::MA2_WITH_MIDAIR_BASICS };
static STARFLOWER_BLOOMS3: Action = Action {
    casts: SPEND_FORTE,
    bullets: &[Bullet { at: At::Hit(1), at_hit: STARFLOWER_CONCERTO, ..BULLET }],
    effect: COUNTS,
    ..presses::MA3_WITH_2_MIDAIR_BASICS
};
const STARFLOWERS: Trigger =
    Trigger::Action(&[&STARFLOWER_BLOOMS_HA, &STARFLOWER_BLOOMS_MA1, &STARFLOWER_BLOOMS2, &STARFLOWER_BLOOMS3]);
const BLOSSOMS: Trigger = Trigger::Any(&[STARFLOWERS, Trigger::Action(&[&ARBOREAL_FLOURISH, &BLOSSOM])]);

const HEALS_SELF: &[Change] = &[Change { gives: &[own(&HEALS)], ..CHANGE }];
static ARBOREAL_FLOURISH: Action = Action {
    bullets: &[
        Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&PHOTOSYNTHESIS_MARK)], ..CHANGE }], ..BULLET },
        Bullet { at: At::Effect(Heal), at_hit: HEALS_SELF, ..BULLET },
    ],
    ..presses::ARBOREAL_FLOURISH
};
static PHOTOSYNTHESIS_MARK: Effect = Effect {
    name: "Verina: Photosynthesis Mark",
    rows: rows(&[buff(1503031001)]),
    duration: B1503.lasts(1503031001),
    every_hit: Some(|f| {
        if deals(f) && !f.is_type(STATUS) && once_a_second(f) {
            f.queue_on_applier(f.effect, &PHOTOSYNTHESIS_TICK);
        }
    }),
    ..BUFF
};
const MARK_HIT: Hit = play(M1503, "bullet 1503031112").hits[0];
static PHOTOSYNTHESIS_TICK: Action = Action {
    name: named("Liberation - Photosynthesis Mark"),
    element: SPECTRO,
    scaling: Scaling::Atk,
    node: Node::Liberation,
    kind: LIBERATION,
    subtype: COORDINATED,
    bullets: &[Bullet {
        at: At::Frame(F1503.after(1503031111, 1503031112)),
        mv: Some(MARK_HIT.mv),
        at_hit: HEALS_SELF,
        ..BULLET
    }],
    field: true,
    ..ACTION
};
static PHOTOSYNTHESIS_TICK_S6: Action = Action {
    name: named("Liberation - Photosynthesis Mark").note("S6"),
    element: SPECTRO,
    scaling: Scaling::Atk,
    node: Node::Liberation,
    kind: LIBERATION,
    subtype: COORDINATED,
    bullets: &[Bullet {
        at: At::Frame(F1503.after(1503031121, 1503031122)),
        commit: Some(0),
        mv: Some(MARK_HIT.mv),
        at_hit: HEALS_SELF,
        ..BULLET
    }],
    ..ACTION
};

static VERDANT_GROWTH: Action =
    Action { plays: &[play(M1503, "1503401 AM_SkillQte"), play(M1503, "1503402 AM_Skill03_End")], ..ACTION };
static BLOSSOM: Action = Action {
    name: named("Blossom"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect {
        at_cast: &[
            Change { gives: &[team(&VERINA_OUTRO), team(&BLOSSOM_HEALS).n(5)], ..CHANGE },
            Change { when: Trigger::Held(&S1), gives: &[own(&HEALS), team(&S1_HEALS).n(5)], ..CHANGE },
        ],
        ..BUFF
    },
    ..ACTION
};
static VERINA_OUTRO: Effect = Effect { name: "Verina: Blossom", ..B1503.buff(2002201011) };
static BLOSSOM_HEALS: Effect = Effect {
    rows: rows(&[buff(2002201012)]),
    ..coordinated("Verina: Blossom (heals)", 5, 60, &VERINA_RESONATOR, Fire::Do(heal))
};

static GIFT_OF_NATURE: Effect = Effect { name: "Inherent: Gift of Nature", ..B1503.buff(1503031011) };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Gift of Nature",
    rows: rows(&[buff(1503031012), buff(1503031013)]),
    at_cast: &[Change { when: BLOSSOMS, gives: &[team(&GIFT_OF_NATURE)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Effect = pieces::INHERENT_2;

static S1: Effect = Effect { name: "Verina S1: Moment of Emergence", ..PIECE };
static S1_HEALS: Effect = Effect {
    rows: rows(&[buff(1503901002)]),
    sleeps: B1503.sleeps(1503901002),
    ..coordinated("Verina S1: Moment of Emergence (heals)", 5, 300, &VERINA_RESONATOR, Fire::Do(heal))
};
static S3: Effect = pieces::S3;
static S4: Effect = Effect {
    name: "Verina S4: Blossoming Embrace",
    rows: rows(&[buff(1503904001), buff(1503904003)]),
    at_cast: &[Change { when: BLOSSOMS, gives: &[team(&S4_TEAM)], ..CHANGE }],
    ..PIECE
};
static S4_TEAM: Effect = Effect { name: "Verina S4: Blossoming Embrace", ..B1503.buff(1503904002) };
static S5: Effect = Effect { name: "Verina S5: Miraculous Blooms", ..PIECE };
static S6: Effect = Effect {
    name: "Verina S6: Joyous Harvest",
    rows: rows(&[buff(1503906001), buff(1503906002), buff(1503906004), buff(1503906008)]),
    at_hit: &[Change {
        when: Trigger::Any(&[
            Trigger::Bullet(&STARFLOWER_BLOOMS_HA, 0),
            Trigger::Bullet(&STARFLOWER_BLOOMS_MA1, 0),
            Trigger::Bullet(&STARFLOWER_BLOOMS2, 0),
            Trigger::Bullet(&STARFLOWER_BLOOMS3, 0),
        ]),
        plays: &[&PHOTOSYNTHESIS_TICK_S6],
        ..CHANGE
    }],
    pays: &[
        Pay { when: Trigger::Action(&[&STARFLOWER_BLOOMS_HA]), stats: &[B1503.line(1503906004)], ..PAY },
        Pay {
            when: Trigger::Action(&[&STARFLOWER_BLOOMS_MA1, &STARFLOWER_BLOOMS2, &STARFLOWER_BLOOMS3]),
            stats: &[B1503.line(1503906008)],
            ..PAY
        },
    ],
    ..PIECE
};

pub static VERINA_RESONATOR: Resonator = Resonator {
    tier: Rarity::FreeS0,
    effect: Effect {
        name: "Verina",
        at_cast: &[Change { when: Trigger::Any(&[STARFLOWERS, Trigger::Action(&[&BLOSSOM])]), ..HEALS_SELF[0] }],
        ..PIECE
    },
    ..resonator!(1503, "Verina")
};

fn after_basics(basics: Vec<Word>, landed: Vec<Word>) -> Vec<Word> {
    let visit = rotation![
        BOTANY_EXPERIMENT.commit(0),
        JUMP,
        STARFLOWER_BLOOMS_MA1,
        STARFLOWER_BLOOMS2,
        FALLACY,
        SPACETREK_EXPLORER,
        FORMRENDER,
        BLOSSOM,
    ];
    let liberation = || rotation![ARBOREAL_FLOURISH];
    let from_swap = |first: Vec<Word>| [rotation![SWAP_IN], first, liberation(), visit.clone()].concat();
    [
        from_swap([rotation![MA1, HA_MID_AIR], landed].concat()),
        from_swap(rotation![STARFLOWER_BLOOMS_MA1, HA_MID_AIR]),
        from_swap(basics),
        rotation![VERDANT_GROWTH],
        liberation(),
        visit.clone(),
    ]
    .concat()
}
pub static VERINA: Loadout = Loadout {
    id: 15031,
    resonator: &VERINA_RESONATOR,
    weapons: &[&VARIATION],
    sets: &[
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
        five(&SPACETREK_EXPLORER_MAINSLOT, &STARRY_RADIANCE).requires(&[&JINGRAN_RESONATOR]),
        five(&FORMRENDER_MAINSLOT, &TINGED_YEARNING).requires(&[
            &JINHSI_RESONATOR,
            &SUOMING_RESONATOR,
            &HSIN_RESONATOR,
        ]),
        // five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &MOONLIT_CLOUDS),
        // five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
    ],
    mainstats: || vec![vec![Main::ATK4, Main::ER3, Main::ER3, Main::ATK1, Main::ATK1]],
    substats: || substats([Sub::Er, Sub::CritRate, Sub::CritDmg, Sub::Liberation, Sub::AtkPct, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Er, Sub::Liberation, Sub::AtkPct, Sub::Basic, Sub::Heavy])
    },
    rotations: |sequence| {
        let long = |landed| after_basics(rotation![BA3, BA4, BA5], landed);
        if sequence < 2 {
            // the petal of Basic 5 is what the second Starflower is cast with
            vec![long(rotation![BA1, BA2, BA3, BA4, BA5])]
        } else {
            vec![after_basics(rotation![BA3], Vec::new()), long(Vec::new())]
        }
    },
    ..LOADOUT
};
