use crate::echoes::jinzhou::*;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::septimont::{THREAD_OF_SEVERED_FATE, THRENODIAN_LEVIATHAN, THRENODIAN_LEVIATHAN_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, NO_SET, five, mixed};
use crate::weapons::battlepass::AUTUMNTRACE;
use crate::weapons::broadblade::{KUMOKIRI, STARFIELD_CALIBRATOR, WILDFIRE_MARK};
use crate::weapons::standard::{DISCORD, LUSTROUS_RAZOR, RADIANCE_CLEAVER};

const CHISA_ACTION: Action =
    Action { element: HAVOC, scaling: Scaling::Atk, renames: &[(Kind::Forte2, None), (Kind::Forte3, None)], ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..CHISA_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static CHAINSAW_MODE: Gear = Gear { name: "Chisa: Chainsaw Mode", ..BUFF };
static RENDING_LUNGE_READY: Gear = Gear { name: "Chisa: Rending Lunge Ready", ..BUFF };
const READY_LUNGE: Gear = Gear { at_cast: &[Change { gives: &[own(&RENDING_LUNGE_READY)], ..CHANGE }], ..BUFF };
const MARK_SNARE: Gear = Gear { at_hit: &[Change { gives: &[enemy(&UNSEEN_SNARE)], ..CHANGE }], ..BUFF };
const GIVE_HEAL: &[Change] = &[Change { gives: &[own(&HEALS)], ..CHANGE }];

static INTRO_CAST: Action = Action {
    label: "Reverberance - Return",
    cast: Cast::Intro,
    plays: &[play(M1508, "1508600 AM_SkillQte")],
    ..CHISA_ACTION
};
static LAW_ZERO: Action = Action {
    label: "Unraveling - Law Zero",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[team(&RESONANT_THREAD_OF_CLOSURE)], ..CHANGE }], ..BUFF },
    ..CHISA_ACTION
};

static BA1: Action = Action {
    label: "Reign of Silence 1",
    plays: &[play(M1508, "1508001 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: &[&CHAINSAW_MODE],
    input_priority: None,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action =
    Action { cast_position: GROUNDED, lacks: &[&CHAINSAW_MODE], ..on_input(&BA1, Input::SwapIn) };
static BA2: Action = Action {
    label: "Reign of Silence 2",
    plays: &[play(M1508, "1508002 AM_Attack02")],
    after: &[&BA1, &MA, &MOMENT_OF_NIHILITY, &INTRO_CAST],
    gear: READY_LUNGE,
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Reign of Silence 2",
    cast: Cast::DodgeCounter,
    plays: &[play(M1508, "1508011 AM_Attack02_LimitDodge")],
    gear: READY_LUNGE,
    ..CHISA_ACTION
};
static MA: Action = Action {
    label: "Reign of Silence Plunge",
    plays: &[play(M1508, "1508008 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action = Action { cast_position: MIDAIR, ..on_input(&MA, Input::SwapIn) };
static HA: Action = Action {
    label: "Reign of Silence",
    cast: Cast::Heavy,
    plays: &[play(M1508, "1508000 AM_H_Attack01")],
    end_position: MIDAIR,
    ..CHISA_ACTION
};
static SEVERED_FACET: Action = Action {
    label: "Severed Facet (Mid-Air)",
    cast: Cast::Heavy,
    plays: &[play(M1508, "1508016 AM_Attack_Ex2_Air")],
    after: &[&HA],
    cast_position: MIDAIR,
    ..CHISA_ACTION
};

static EYE_OF_UNRAVELING: Action = Action {
    label: "Eye of Unraveling",
    cast: Cast::Skill,
    plays: &[play(M1508, "1508200 AM_Skill01")],
    gear: Gear {
        at_cast: &[Change {
            when: Trigger::Not(&Trigger::Held(&CHAINSAW_MODE)),
            gives: &[own(&RENDING_LUNGE_READY)],
            ..CHANGE
        }],
        ..MARK_SNARE
    },
    ..CHISA_ACTION
};
const CHAINSAW_ENTRY: Action = Action {
    cast: Cast::Skill,
    cast_position: GROUNDED,
    needs: &[Need::Least(Bar::Forte1, 100.0)],
    gear: Gear {
        at_cast: &[Change { takes: &[own(&RENDING_LUNGE_READY)], gives: &[own(&CHAINSAW_MODE)], ..CHANGE }],
        ..MARK_SNARE
    },
    ..CHISA_ACTION
};
static SERRATED_LOOP: Action = Action {
    label: "Serrated Loop",
    plays: &[play(M1508, "1508300 AM_Skill02").first_hits(8)],
    input_priority: Some(1),
    casts: &[(Kind::Forte1, -100.0)],
    bullets: &[Bullet { at: At::Hit(8), gives: &[(Kind::Forte1, 100.0)], ..BULLET }],
    ..CHAINSAW_ENTRY
};
static SERRATED_LOOP_HOLD: Action = Action {
    label: "Serrated Loop (Hold)",
    plays: &[play(M1508, "1508300 AM_Skill02")],
    input: Some(Input::SkillHold),
    ..CHAINSAW_ENTRY
};

static MOMENT_OF_NIHILITY: Action = Action {
    label: "Moment of Nihility",
    cast: Cast::Liberation,
    plays: &[play(M1508, "1508500 AM_Burst01")],
    bullets: &[Bullet {
        at: At::Frame(170),
        element: Some(ANY),
        kind: Some(ANY),
        subtype: Some(ANY),
        at_hit: GIVE_HEAL,
        ..BULLET
    }],
    gear: Gear { at_cast: &[Change { gives: &[own(&WOVEN_MYRIAD_CONVERGENCE)], ..CHANGE }], ..BUFF },
    ..CHISA_ACTION
};
static RENDING_LUNGE: Action = Action {
    label: "Rending Lunge",
    plays: &[play(M1508, "1508007 AM_Attack_Ex3")],
    after: &[&BA2, &DC, &EYE_OF_UNRAVELING],
    holds: &[&RENDING_LUNGE_READY],
    gear: Gear { at_cast: &[Change { takes: &[own(&RENDING_LUNGE_READY)], ..CHANGE }], ..BUFF },
    ..BASIC_ATTACK
};
static HANGING_FINALITY: Action = Action {
    label: "Hanging Finality",
    plays: &[play(M1508, "1508003 AM_Attack03_Start"), play(M1508, "1508003 AM_Attack03_End midair")],
    after: &[&HA, &SEVERED_FACET, &RENDING_LUNGE],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..BASIC_ATTACK
};
static DEATH_SNIP: Action = Action {
    label: "Death Snip",
    kind: Some(LIBERATION),
    plays: &[play(M1508, "1508004 AM_Attack_Ex2_Lv1").during(0, 26)],
    after: &[&RENDING_LUNGE, &HANGING_FINALITY],
    cast_position: GROUNDED,
    ..BASIC_ATTACK
};
static SPREAD: Action = Action {
    label: "Death Snip: Spread",
    kind: Some(LIBERATION),
    plays: &[play(M1508, "1508004 AM_Attack_Ex2_Lv2").during(0, 16)],
    after: &[&DEATH_SNIP],
    ..BASIC_ATTACK
};
const SNIP_END: Action = Action {
    label: "Basic - Death Snip (End)",
    kind: Some(LIBERATION),
    node: Node::Normal,
    bullets: &[Bullet { at: At::Effect(Kind::Heal), at_hit: GIVE_HEAL, ..BULLET }],
    input: Some(Input::Auto),
    ..CHISA_ACTION
};
static DEATH_SNIP_END: Action =
    Action { plays: &[play(M1508, "1508004 AM_Attack_Ex2_Lv1").from(26)], after: &[&DEATH_SNIP], ..SNIP_END };
static SNIP_AFTER_SPREAD: Action = Action {
    plays: &[play(M1508, "1508004 AM_Attack_Ex2_Lv3")],
    input_priority: Some(1),
    after: &[&SPREAD],
    form_of: Some(&DEATH_SNIP_END),
    ..SNIP_END
};
/*
static THREAD_WITHDRAWN: Action = Action {
    label: "Basic - Thread Withdrawn",
    node: Node::Normal,
    after: &[&SPREAD],
    end_skill: Some(56),
    anim_priority: Some(&[(0, 4), (34, 2)]),
    cast_priority: Some(2),
    bullets: &[
        Bullet { at: At::Frame(6), mv: Some(1015.0), gives: WITHDRAWN_GAINS, ..BULLET },
        Bullet { at: At::Frame(15), commit: Some(6), mv: Some(1015.0), gives: WITHDRAWN_GAINS, ..BULLET },
        Bullet {
            at: At::Frame(48),
            commit: Some(6),
            mv: Some(4735.0),
            gives: &[(Kind::Energy, 100.0), (Kind::Concerto, 199.0), (Kind::Offtune, 3176.0), (Kind::Forte1, 10.0)],
            ..BULLET
        },
    ],
    ..BASIC_ATTACK
};
const WITHDRAWN_GAINS: &[(Kind, f64)] =
    &[(Kind::Energy, 22.0), (Kind::Concerto, 43.0), (Kind::Offtune, 681.0), (Kind::Forte1, 3.0)];
*/

const BLITZ: Action = Action {
    cast: Cast::Basic,
    kind: Some(LIBERATION),
    node: Node::Forte,
    holds: &[&CHAINSAW_MODE],
    gear: Gear {
        on_cast: Some(|f| {
            let spent: f64 = f.press.shots.iter().map(|s| -s.gives[Kind::Forte1.bank().unwrap()]).sum();
            f.apply(&RING_CONSUMED, spent as i32);
        }),
        ..BUFF
    },
    ..CHISA_ACTION
};
const RINGS_LEFT: &[Need] = &[Need::Least(Bar::Forte1, 1.0)];
const AFTER_PLUNGE: &[&Action] = &[&MA, &HANGING_FINALITY];
static BLITZ1: Action = Action {
    label: "Sawring Blitz 1",
    plays: &[play(M1508, "1508401 AM_Sp_Attack01")],
    cast_position: GROUNDED,
    ..BLITZ
};
static BLITZ1_SWAP_IN: Action =
    Action { cast_position: GROUNDED, holds: &[&CHAINSAW_MODE], ..on_input(&BLITZ1, Input::SwapIn) };
static BLITZ2: Action = Action {
    label: "Sawring Blitz 2",
    plays: &[play(M1508, "1508402 AM_Sp_Attack05").first_hits(8)],
    input_priority: Some(1),
    after: &[&BLITZ1, &SERRATED_LOOP],
    needs: RINGS_LEFT,
    ..BLITZ
};
static BLITZ2_DODGE_COUNTER: Action = Action {
    label: "Sawring Blitz 2",
    cast: Cast::DodgeCounter,
    plays: &[play(M1508, "1508422 AM_Sp_Attack05_LimitDodge").first_hits(8)],
    ..BLITZ
};
static BLITZ2_AFTER_PLUNGE: Action = Action {
    label: "Sawring Blitz 2 (After Plunge)",
    plays: &[play(M1508, "1508432 AM_Sp_Attack05_1").first_hits(8)],
    input_priority: Some(1),
    after: AFTER_PLUNGE,
    ..BLITZ
};
static BLITZ2_DISCORDANCE: Action = Action {
    label: "Forte Basic - Sawring Blitz 2: Discordance",
    cast: Cast::None,
    plays: &[play(M1508, "1508412 AM_Sp_Attack05_Ex_F")],
    input: Some(Input::Auto),
    ..BLITZ
};
static BLITZ2_HOLD: Action = Action {
    label: "Sawring Blitz 2 (Hold)",
    plays: &[play(M1508, "1508402 AM_Sp_Attack05")],
    input: Some(Input::BasicHold),
    input_priority: Some(1),
    ..BLITZ
};
static BLITZ2_HOLD_DODGE_COUNTER: Action = Action {
    label: "Sawring Blitz 2 (Hold)",
    cast: Cast::DodgeCounter,
    plays: &[play(M1508, "1508422 AM_Sp_Attack05_LimitDodge")],
    input: Some(Input::BasicHold),
    input_priority: Some(12),
    ..BLITZ
};
static BLITZ2_HOLD_AFTER_PLUNGE: Action = Action {
    label: "Sawring Blitz 2 (Hold After Plunge)",
    plays: &[play(M1508, "1508432 AM_Sp_Attack05_1")],
    input: Some(Input::BasicHold),
    input_priority: Some(2),
    after: AFTER_PLUNGE,
    ..BLITZ
};
const STAGE_2: &[&Action] = &[
    &BLITZ2,
    &BLITZ2_HOLD,
    &BLITZ2_AFTER_PLUNGE,
    &BLITZ2_HOLD_AFTER_PLUNGE,
    &BLITZ2_DODGE_COUNTER,
    &BLITZ2_HOLD_DODGE_COUNTER,
];
static BLITZ3: Action = Action {
    label: "Sawring Blitz 3",
    plays: &[play(M1508, "1508403 AM_Sp_Attack03").first_hits(8)],
    input_priority: Some(1),
    after: STAGE_2,
    needs: RINGS_LEFT,
    ..BLITZ
};
static BLITZ3_FALLTONE: Action = Action {
    label: "Forte Basic - Sawring Blitz 3: Falltone",
    cast: Cast::None,
    plays: &[play(M1508, "1508403 AM_Sp_Attack03_End").alone()],
    input: Some(Input::Auto),
    ..BLITZ
};
static BLITZ3_HOLD: Action = Action {
    label: "Sawring Blitz 3 (Hold)",
    plays: &[play(M1508, "1508403 AM_Sp_Attack03")],
    input: Some(Input::BasicHold),
    input_priority: Some(2),
    after: STAGE_2,
    ..BLITZ
};
static ERADICATION: Action = Action {
    label: "Sawring Eradication",
    plays: &[play(M1508, "1508404 AM_Sp_Attack03_Ex")],
    input_priority: Some(1),
    after: &[&BLITZ3, &BLITZ3_HOLD],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(gain_shield), ..BULLET }],
    gear: Gear { at_cast: &[Change { takes: &[own(&CHAINSAW_MODE)], ..CHANGE }], ..BUFF },
    ..BLITZ
};

const BLITZ_CHAIN: Trigger = Trigger::Action(&[
    &BLITZ1,
    &BLITZ2,
    &BLITZ2_DODGE_COUNTER,
    &BLITZ2_AFTER_PLUNGE,
    &BLITZ2_DISCORDANCE,
    &BLITZ2_HOLD,
    &BLITZ2_HOLD_DODGE_COUNTER,
    &BLITZ2_HOLD_AFTER_PLUNGE,
    &BLITZ3,
    &BLITZ3_FALLTONE,
    &BLITZ3_HOLD,
    &ERADICATION,
]);
static WOVEN_MYRIAD_CONVERGENCE: Gear = Gear {
    name: "Chisa: Woven Myriad - Convergence",
    duration: Duration::Frames(60 * 15),
    stats: &[(MulMv, 120.0, ANY)],
    when: BLITZ_CHAIN,
    lost_after: Some(Trigger::Action(&[&ERADICATION])),
    ..BUFF
};
static RING_CONSUMED: Gear = Gear {
    name: "Chisa: Ring of Chainsaw Consumed",
    max_stacks: 100,
    stats: &[(AddMv, 259.0, ANY)],
    per_stack: true,
    when: Trigger::Bullet(&ERADICATION, -1),
    lost_after: Some(Trigger::Action(&[&ERADICATION])),
    ..BUFF
};

// Its stack count is the fight frame the Snare can next inflict at.
static SNARE_READY: Gear = Gear { max_stacks: 1_000_000_000, ..BUFF };
static SNARE_HASTE: Gear = BUFF;
static UNSEEN_SNARE: Gear = Gear {
    name: "Chisa: Unseen Snare",
    shows: Shows::By(|f, _| {
        let finality = if f.enemy_stacks(&SNARE_FINALITY) > 0 { " - Finality" } else { "" };
        format!("Chisa: Unseen Snare{finality}")
    }),
    duration: Duration::Frames(60 * 30),
    // The Bane counts as Chisa's, not the hitter's: it takes this marker's source.
    on_hit: Some(|f| {
        if f.is_type(STATUS) || f.hit().is_some_and(|hit| hit.mv == 0.0) {
            return;
        }
        let (now, was) = (f.clock.game, f.enemy_stacks(&SNARE_READY));
        if now < was {
            return;
        }
        let every = if f.enemy_stacks(&SNARE_HASTE) > 0 { 60 } else { 120 };
        f.apply_on(f.enemy(), &HAVOC_BANE, 1);
        f.apply_on(f.enemy(), &SNARE_READY, now + every - was);
    }),
    ..BUFF
};

static RESONANT_THREAD_OF_CLOSURE: Gear = Gear {
    name: "Chisa: Outro",
    duration: Duration::Frames(60 * 20),
    every_hit: Some(|f| {
        for member in 0..f.team() {
            if NEGATIVE_STATUSES.iter().any(|status| f.applied_by(status, member) > 0) {
                f.apply_on(member, &THREAD_OF_BANE, 1);
            }
        }
        if f.is_type(STATUS) {
            f.apply(&THREAD_OF_BANE, 1);
        }
    }),
    ..BUFF
};
static CLOSURE_CAPS: Gear =
    Gear { name: "Chisa: Outro (Negative Status caps)", duration: Duration::Frames(60 * 15), ..BUFF };
static THREAD_OF_BANE: Gear = Gear {
    name: "Chisa: Thread of Bane",
    duration: Duration::Frames(60 * 15),
    pays: &[
        Pay { when: Trigger::Enemy(&UNSEEN_SNARE), stats: &[(DefIgnore, 18.0, ANY)], ..PAY },
        Pay { when: Trigger::Team(&WEB_OF_BONDS), stats: &[(DmgBonus, 50.0, ANY)], ..PAY },
    ],
    ..BUFF
};

static ALL_ENDS_HERE: Gear = Gear {
    name: "Inherent: All Ends Here",
    duration: Duration::Frames(60 * 12),
    stats: &[(DmgBonus, 20.0, HAVOC), (HealingBonus, 20.0, ANY)],
    ..BUFF
};
static INHERENT_1: Gear = Gear { name: "Inherent: Inescapable Fate", ..PIECE };
static INHERENT_2: Gear = Gear {
    name: "Inherent: All Ends Here",
    at_cast: &[Change {
        when: Trigger::Action(&[&INTRO_CAST, &MOMENT_OF_NIHILITY]),
        gives: &[own(&ALL_ENDS_HERE)],
        ..CHANGE
    }],
    ..PIECE
};

static DESOLATE_CORRIDORS: Gear = Gear {
    name: "Chisa S1: Wandering Through the Desolate Corridors",
    duration: Duration::Frames(60 * 15),
    stats: &[(BonusAtk, 30.0, ANY)],
    ..BUFF
};
static SNARE_STRIKE: Action = Action {
    label: "Basic - Unseen Snare (S1)",
    kind: Some(BASIC),
    scaling: Scaling::Fixed,
    bullets: &[Bullet { mv: Some(6180300.0), ..BULLET }],
    ..CHISA_ACTION
};
static SNARE_STRUCK: Gear = BUFF;
const SNARES: Trigger = Trigger::Inflicts(&[&UNSEEN_SNARE]);
static S1: Gear = Gear {
    name: "Chisa S1: Wandering Through the Desolate Corridors",
    at_hit: &[
        Change { when: SNARES, gives: &[own(&DESOLATE_CORRIDORS)], ..CHANGE },
        Change {
            when: Trigger::All(&[SNARES, Trigger::Not(&Trigger::Held(&SNARE_STRUCK))]),
            gives: &[own(&SNARE_STRUCK)],
            plays: &[&SNARE_STRIKE],
            ..CHANGE
        },
    ],
    ..PIECE
};
static WEB_OF_BONDS: Gear = Gear { name: "Chisa S2: Into the Web of Endless Bonds", ..BUFF };
static S2: Gear = Gear {
    name: "Chisa S2: Into the Web of Endless Bonds",
    at_start: &[Change { gives: &[team(&WEB_OF_BONDS)], ..CHANGE }],
    stats: &[(ResIgnore, 10.0, HAVOC)],
    ..PIECE
};
static S3: Gear = Gear {
    name: "Chisa S3: Across the Confusion of the Long Night",
    stats: &[(MulMv, 120.0, ANY)],
    when: BLITZ_CHAIN,
    ..PIECE
};
static S4: Gear = Gear {
    name: "Chisa S4: Severing the Endless Cycle of Tragic Fate",
    at_start: &[Change { gives: &[enemy(&SNARE_HASTE)], ..CHANGE }],
    ..PIECE
};
static S5: Gear = Gear {
    name: "Chisa S5: Thousands of Lights to Guide the Way Home",
    stats: &[(DmgBonus, 100.0, ANY)],
    when: Trigger::Action(&[&MOMENT_OF_NIHILITY]),
    ..PIECE
};
static SNARE_FINALITY: Gear = Gear {
    name: "Chisa S6: Unseen Snare - Finality",
    duration: Duration::Frames(60 * 30),
    stats: &[
        (Amp, 30.0, SPECTRO_FRAZZLE),
        (Amp, 30.0, FUSION_BURST),
        (Amp, 30.0, GLACIO_CHAFE),
        (Amp, 30.0, AERO_EROSION),
        (Amp, 30.0, ELECTRO_FLARE),
    ],
    pays: &[Pay { when: Trigger::Held(&CHISA_RESONATOR.gear), stats: &[(DamageReduce, -40.0, ANY)], ..PAY }],
    ..BUFF
};
static S6: Gear = Gear {
    name: "Chisa S6: Thus, Hope is Rekindled with the Rising Dawn",
    at_hit: &[Change {
        when: Trigger::All(&[Trigger::Enemy(&UNSEEN_SNARE), Trigger::Not(&Trigger::Enemy(&SNARE_FINALITY))]),
        gives: &[enemy(&SNARE_FINALITY)],
        ..CHANGE
    }],
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Chisa: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritRate, 8.0, ANY)], ..PIECE };
pub static CHISA_RESONATOR: Resonator = Resonator {
    id: 1508,
    name: "Chisa",
    element: HAVOC,
    weapon: WeaponType::Broadblade,
    body: Body::FemaleM,
    stats: &[(BaseHp, 10775.0, ANY), (BaseAtk, 437.5, ANY), (BaseDef, 1136.6646, ANY)],
    gear: Gear {
        name: "Chisa",
        every_hit: Some(|f| {
            if f.team_stacks(&RESONANT_THREAD_OF_CLOSURE) > 0 {
                f.apply_on(f.enemy(), &CLOSURE_CAPS, 1);
            }
            let up = f.enemy_stacks(&CLOSURE_CAPS) > 0;
            for status in NEGATIVE_STATUSES.into_iter().chain([&RAGE]) {
                if up {
                    f.raise_max(status, 3);
                } else {
                    f.drop_max(status);
                }
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [100.0, 0.0, 0.0],
    actions: &[
        &INTRO_CAST,
        &LAW_ZERO,
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &DC,
        &RENDING_LUNGE,
        &DEATH_SNIP,
        &SPREAD,
        &DEATH_SNIP_END,
        &SNIP_AFTER_SPREAD,
        &MA,
        &MA_SWAP_IN,
        &HA,
        &SEVERED_FACET,
        &HANGING_FINALITY,
        &EYE_OF_UNRAVELING,
        &SERRATED_LOOP,
        &SERRATED_LOOP_HOLD,
        &MOMENT_OF_NIHILITY,
        &BLITZ1,
        &BLITZ1_SWAP_IN,
        &BLITZ2,
        &BLITZ2_DODGE_COUNTER,
        &BLITZ2_AFTER_PLUNGE,
        &BLITZ2_HOLD,
        &BLITZ2_HOLD_DODGE_COUNTER,
        &BLITZ2_HOLD_AFTER_PLUNGE,
        &BLITZ3,
        &BLITZ3_HOLD,
        &ERADICATION,
    ],
    ..RESONATOR
};

pub static CHISA: Loadout = Loadout {
    id: 15081,
    resonator: &CHISA_RESONATOR,
    weapons: &[
        &KUMOKIRI,
        &LUSTROUS_RAZOR,
        &RADIANCE_CLEAVER,
        &DISCORD,
        &WILDFIRE_MARK,
        &AUTUMNTRACE,
        &STARFIELD_CALIBRATOR,
    ],
    sets: &[
        mixed(&THRENODIAN_LEVIATHAN_MAINSLOT, [(&THREAD_OF_SEVERED_FATE, 3), (&HAVOC_ECLIPSE, 2), NO_SET]),
        mixed(&FALLACY_MAINSLOT, [(&THREAD_OF_SEVERED_FATE, 3), (&REJUVENATING_GLOW, 2), NO_SET]),
        mixed(&HERON_MAINSLOT, [(&THREAD_OF_SEVERED_FATE, 3), (&MOONLIT_CLOUDS, 2), NO_SET]),
        mixed(&BELL_BORNE_GEOCHELONE_MAINSLOT, [(&THREAD_OF_SEVERED_FATE, 3), (&MOONLIT_CLOUDS, 2), NO_SET]),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &REJUVENATING_GLOW),
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
    ],
    mainstats: || main_options(&[Main::CD4, Main::CR4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Skill, Sub::Basic])
    },
    rotations: |_| {
        let burst = rotation![
            THRENODIAN_LEVIATHAN,
            FALLACY,
            HERON.insta().then(DODGE),
            BELL_BORNE_GEOCHELONE,
            MOMENT_OF_NIHILITY,
            SERRATED_LOOP,
        ];
        let held = [burst.clone(), rotation![BLITZ2_HOLD, BLITZ3_HOLD, ERADICATION.insta(), LAW_ZERO]].concat();
        let tapped = [burst, rotation![BLITZ2, BLITZ3, ERADICATION.insta(), LAW_ZERO]].concat();
        let snips = rotation![EYE_OF_UNRAVELING, RENDING_LUNGE, DEATH_SNIP];
        let spread = [snips.clone(), rotation![SPREAD, SNIP_AFTER_SPREAD]].concat();
        let opener = [rotation![SWAP_IN, BA1, BA2], spread.clone(), held.clone(), rotation![INTRO_CAST]].concat();
        vec![[opener.clone(), snips, rotation![DEATH_SNIP_END], held].concat(), [opener, spread, tapped].concat()]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
