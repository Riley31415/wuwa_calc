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

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };
const NO_FORTE: &[Need] = &[Need::Most(Forte1, 0.0)];
const A_FORTE: &[Need] = &[Need::Least(Forte1, 1.0)];
const SPEND_FORTE: &[(Kind, f64)] = &[(Forte1, -1.0)];

static BA1: Action = Action {
    label: "Cultivation 1",
    plays: &[play(M1503, "1503001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Cultivation 2", plays: &[play(M1503, "1503002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA3: Action = Action {
    label: "Cultivation 3",
    plays: &[play(M1503, "1503003 AM_Attack03")],
    after: &[&BA2],
    cast_position: Grounded,
    ..BASIC_ATTACK
};
static BA3_SWAP_IN: Action = Action {
    label: "Cultivation 3 (Swap-In)",
    plays: &[play(M1503, "1503008 AM_EnterSkill_Floor")],
    cast_position: Grounded,
    input: Input::SwapIn,
    form_of: Some(&BA3),
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Cultivation 4",
    plays: &[play(M1503, "1503004 AM_Attack05")],
    after: &[&BA3, &DC],
    ..BASIC_ATTACK
};
static BA5: Action =
    Action { label: "Cultivation 5", plays: &[play(M1503, "1503005 AM_Attack06")], after: &[&BA4], ..BASIC_ATTACK };
static HA: Action = Action {
    label: "Cultivation",
    input: Input::BasicHold,
    plays: &[play(M1503, "1503608 AM_Skill03_End")],
    casts: &[(Stamina, -3000.0)],
    needs: NO_FORTE,
    cast_position: Grounded,
    ..ACTION
};
// How many mid-air Basics since she left the ground, three at most: held from the first, and which comes next, 2 or 3.
static MIDAIR_BASICS: Effect = Effect {
    rows: rows(&[buff(1503011001)]),
    lost_at_cast: Trigger::If(|f| f.me().position != Midair),
    lost_on_swap: true,
    lost_with_it: &[&MIDAIR_NEXT[0], &MIDAIR_NEXT[1]],
    ..BUFF
};
static MIDAIR_NEXT: [Effect; 2] =
    [Effect { rows: rows(&[buff(1503011001)]), ..BUFF }, Effect { rows: rows(&[buff(1503011001)]), ..BUFF }];
const COUNTS_FIRST: Change = Change { gives: &[own(&MIDAIR_BASICS), own(&MIDAIR_NEXT[0])], ..CHANGE };
const COUNTS_SECOND: Change = Change { takes: &[own(&MIDAIR_NEXT[0])], gives: &[own(&MIDAIR_NEXT[1])], ..CHANGE };
const COUNTS_THIRD: Change = Change { takes: &[own(&MIDAIR_NEXT[1])], ..CHANGE };
const FIRST_MIDAIR: Effect = Effect { at_cast: &[COUNTS_FIRST], ..BUFF };
static MA1: Action = Action {
    label: "Cultivation 1",
    plays: &[play(M1503, "1503011 AM_AirAttack01")],
    cast_position: Midair,
    needs: NO_FORTE,
    lacks: &[&MIDAIR_BASICS],
    effect: FIRST_MIDAIR,
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA1_SWAP_IN: Action = Action {
    label: "Cultivation 1",
    plays: &[play(M1503, "1503011 AM_AirAttack01")],
    cast_position: Midair,
    input: Input::SwapIn,
    form_of: Some(&MA1),
    lacks: &[&MIDAIR_BASICS],
    effect: FIRST_MIDAIR,
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA2: Action = Action {
    label: "Cultivation 2",
    plays: &[play(M1503, "1503012 AM_AirAttack02")],
    in_window: true,
    holds: &[&MIDAIR_NEXT[0]],
    cast_position: Midair,
    needs: NO_FORTE,
    effect: Effect { at_cast: &[COUNTS_SECOND], ..BUFF },
    ..BASIC_ATTACK
};
static MA3: Action = Action {
    label: "Cultivation 3",
    plays: &[play(M1503, "1503013 AM_AirAttack03")],
    in_window: true,
    holds: &[&MIDAIR_NEXT[1]],
    cast_position: Midair,
    needs: NO_FORTE,
    effect: Effect { at_cast: &[COUNTS_THIRD], ..BUFF },
    ..BASIC_ATTACK
};
static MHA: Action = Action {
    label: "Cultivation (Mid-Air)",
    plays: &[play(M1503, "1503103 AM_AirSkill01_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..ACTION
};
static DC: Action = Action { label: "Cultivation", plays: &[play(M1503, "1503007 AM_Attack03_Limitdodge")], ..ACTION };
static BOTANY_EXPERIMENT: Action = Action {
    label: "Botany Experiment",
    plays: &[play(M1503, "1503021 AM_Skill02")],
    cast_position: Grounded,
    ..ACTION
};

const STARFLOWER_CONCERTO: &[Change] = &[Change { gains: &[(Concerto, 1200.0)], ..CHANGE }];
const STARFLOWER_MIDAIR: Action = Action {
    node: Node::Forte,
    casts: SPEND_FORTE,
    cast_position: Midair,
    needs: A_FORTE,
    effect: Effect { at_hit: STARFLOWER_CONCERTO, ..BUFF },
    ..BASIC_ATTACK
};
static STARFLOWER_HEAVY: Action = Action {
    label: "Starflower Blooms",
    input: Input::BasicHold,
    node: Node::Forte,
    plays: &[play(M1503, "1503609 AM_Skill03_End_Special")],
    bullets: &[Bullet { at: At::Hit(1), at_hit: STARFLOWER_CONCERTO, ..BULLET }],
    casts: SPEND_FORTE,
    cast_position: Grounded,
    end_position: Midair,
    needs: A_FORTE,
    ..ACTION
};
static STARFLOWER_HEAVY_TAP: Action = Action {
    after: &[&VERDANT_GROWTH, &HA, &STARFLOWER_HEAVY],
    cast_position: Grounded,
    needs: A_FORTE,
    input_priority: 1,
    ..on_input(&STARFLOWER_HEAVY, Input::Basic)
};
static STARFLOWER_MIDAIR1: Action = Action {
    label: "Starflower Blooms 1",
    plays: &[play(M1503, "1503011 AM_AirAttack01 强化空中攻击1")],
    input_priority: 0,
    lacks: &[&MIDAIR_BASICS],
    effect: Effect { at_cast: &[COUNTS_FIRST], ..STARFLOWER_MIDAIR.effect },
    ..STARFLOWER_MIDAIR
};
static STARFLOWER_MIDAIR2: Action = Action {
    label: "Starflower Blooms 2",
    plays: &[play(M1503, "1503012 AM_AirAttack02 强化空中攻击2")],
    in_window: true,
    holds: &[&MIDAIR_NEXT[0]],
    effect: Effect { at_cast: &[COUNTS_SECOND], ..STARFLOWER_MIDAIR.effect },
    ..STARFLOWER_MIDAIR
};
static STARFLOWER_MIDAIR3: Action = Action {
    label: "Starflower Blooms 3",
    plays: &[play(M1503, "1503013 AM_AirAttack03 强化空中攻击3")],
    bullets: &[Bullet { at: At::Hit(1), at_hit: STARFLOWER_CONCERTO, ..BULLET }],
    in_window: true,
    holds: &[&MIDAIR_NEXT[1]],
    effect: Effect { at_cast: &[COUNTS_THIRD], ..BUFF },
    ..STARFLOWER_MIDAIR
};
const STARFLOWERS: Trigger =
    Trigger::Action(&[&STARFLOWER_HEAVY, &STARFLOWER_MIDAIR1, &STARFLOWER_MIDAIR2, &STARFLOWER_MIDAIR3]);
const BLOSSOMS: Trigger = Trigger::Any(&[STARFLOWERS, Trigger::Action(&[&ARBOREAL_FLOURISH, &BLOSSOM])]);

const HEALS_SELF: &[Change] = &[Change { gives: &[own(&HEALS)], ..CHANGE }];
static ARBOREAL_FLOURISH: Action = Action {
    label: "Arboreal Flourish",
    plays: &[play(M1503, "1503031 AM_Burst01")],
    bullets: &[
        Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&PHOTOSYNTHESIS_MARK)], ..CHANGE }], ..BULLET },
        Bullet { at: At::Effect(Heal), at_hit: HEALS_SELF, ..BULLET },
    ],
    cast_position: Grounded,
    ..ACTION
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
    label: "Liberation - Photosynthesis Mark",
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
    label: "Liberation - Photosynthesis Mark (S6)",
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

static VERDANT_GROWTH: Action = Action {
    label: "Verdant Growth",
    plays: &[play(M1503, "1503401 AM_SkillQte"), play(M1503, "1503402 AM_Skill03_End")],
    ..ACTION
};
static BLOSSOM: Action = Action {
    label: "Blossom",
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
static INHERENT_2: Effect = Effect { name: "Inherent: Grace of Life", ..PIECE };

static S1: Effect = Effect { name: "Verina S1: Moment of Emergence", ..PIECE };
static S1_HEALS: Effect = Effect {
    rows: rows(&[buff(1503901002)]),
    ..coordinated("Verina S1: Moment of Emergence (heals)", 5, 300, &VERINA_RESONATOR, Fire::Do(heal))
};
static S2: Effect = Effect {
    name: "Verina S2: Sprouting Reflections",
    rows: rows(&[buff(1503902001)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&BOTANY_EXPERIMENT]),
        gains: &[(Concerto, 1000.0), (Forte1, 1.0)],
        ..CHANGE
    }],
    ..PIECE
};
static S3: Effect = Effect { name: "Verina S3: The Choice to Flourish", ..PIECE };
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
            Trigger::Bullet(&STARFLOWER_HEAVY, 0),
            Trigger::Bullet(&STARFLOWER_MIDAIR1, 0),
            Trigger::Bullet(&STARFLOWER_MIDAIR2, 0),
            Trigger::Bullet(&STARFLOWER_MIDAIR3, 0),
        ]),
        plays: &[&PHOTOSYNTHESIS_TICK_S6],
        ..CHANGE
    }],
    pays: &[
        Pay { when: Trigger::Action(&[&STARFLOWER_HEAVY]), stats: &[B1503.line(1503906004)], ..PAY },
        Pay {
            when: Trigger::Action(&[&STARFLOWER_MIDAIR1, &STARFLOWER_MIDAIR2, &STARFLOWER_MIDAIR3]),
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

fn after_basics(basics: Vec<Word>) -> Vec<Word> {
    let visit = rotation![
        BOTANY_EXPERIMENT.commit(0),
        JUMP,
        STARFLOWER_MIDAIR1,
        STARFLOWER_MIDAIR2,
        FALLACY,
        SPACETREK_EXPLORER,
        FORMRENDER,
        BLOSSOM,
    ];
    let liberation = || rotation![ARBOREAL_FLOURISH];
    [rotation![SWAP_IN], basics, liberation(), visit.clone(), rotation![VERDANT_GROWTH], liberation(), visit].concat()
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
        let long = after_basics(rotation![BA3, BA4, BA5]);
        if sequence < 2 { vec![long] } else { vec![after_basics(rotation![BA3]), long] }
    },
    ..LOADOUT
};
