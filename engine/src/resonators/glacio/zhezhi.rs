use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{EMPYREAN_ANTHEM, NM_LAMPY, NM_LAMPY_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{AUGMENT, RADIANT_DAWN};
use crate::weapons::rectifier::{LETHEAN_ELEGY, RIME_DRAPED_SPROUTS, STRINGMASTER, WHISPERS_OF_SIRENS};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES, VARIATION};

const ZHEZHI_ACTION: Action = Action { element: GLACIO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, ..ZHEZHI_ACTION };

static PHANTASMIC_IMPRINT: Gear =
    Gear { name: "Zhezhi: Phantasmic Imprint", max_stacks: 3, duration: Duration::Frames(60 * 15), ..BUFF };

static BA1: Action = Action {
    label: "Dimming Brush 1",
    plays: &[play(M1105, "1105001 AM_Attack01")],
    cast_position: Grounded,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action = Action {
    label: "Dimming Brush 1",
    plays: &[play(M1105, "1105006 AM_Attack01_1")],
    cast_position: Grounded,
    input: Input::SwapIn,
    form_of: Some(&BA1),
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Dimming Brush 2",
    plays: &[play(M1105, "1105002 AM_Attack02")],
    input_priority: 1,
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Dimming Brush 3",
    plays: &[play(M1105, "1105003 AM_Attack03")],
    input_priority: 1,
    after: &[&BA2],
    ..BASIC_ATTACK
};

const MA1_DEF: Action = Action {
    label: "Dimming Brush 1",
    plays: &[play(M1105, "1105007 AM_Attack02_Air")],
    cast_position: Midair,
    ..BASIC_ATTACK
};
static MA1: Action = MA1_DEF;
static MA1_SWAP_IN: Action = Action { input: Input::SwapIn, form_of: Some(&MA1), ..MA1_DEF };
static MA2: Action = Action {
    label: "Dimming Brush 2",
    plays: &[play(M1105, "1105004 AM_Airattack_End midair")],
    input_priority: 1,
    after: &[&MA1],
    cast_position: Midair,
    end_position: Grounded,
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Dimming Brush",
    cast: Cast::DodgeCounter,
    plays: &[play(M1105, "1105005 AM_LimmitAtt")],
    casts: &[(Concerto, 1000.0)],
    ..ZHEZHI_ACTION
};
static HA: Action = Action {
    label: "Dimming Brush",
    cast: Cast::Heavy,
    plays: &[play(M1105, "1105010 AM_Attack04")],
    gear: Gear {
        on_cast: Some(|f| {
            if let Some(before) = f.me().last_press {
                f.chain_as(before);
            }
        }),
        ..BUFF
    },
    ..ZHEZHI_ACTION
};

static MANIFESTATION: Action = Action {
    label: "Manifestation",
    cast: Cast::Skill,
    plays: &[play(M1105, "1105101 AM_Skill01")],
    casts: &[(Forte1, -6000.0)],
    gear: Gear {
        at_cast: &[Change {
            when: Trigger::If(|f| f.forte(1) >= 6000.0),
            gives: &[own(&PHANTASMIC_IMPRINT).n(2)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..ZHEZHI_ACTION
};
const IMPRINT_SKILL: Action =
    Action { cast: Cast::Skill, node: Node::Forte, holds: &[&PHANTASMIC_IMPRINT], ..ZHEZHI_ACTION };
static STROKE_OF_GENIUS: Action = Action {
    label: "Stroke of Genius",
    plays: &[play(M1105, "1105110 AM_Skill03")],
    end_position: Grounded,
    casts: &[(Forte2, 1.0)],
    gear: Gear { at_cast: &[Change { takes: &[own(&PHANTASMIC_IMPRINT).n(1)], ..CHANGE }], ..BUFF },
    ..IMPRINT_SKILL
};
static CREATIONS_ZENITH: Action = Action {
    label: "Creation's Zenith",
    plays: &[play(M1105, "1105112 AM_Skill05")],
    input_priority: 1,
    needs: &[Need::Least(Forte2, 2.0)],
    casts: &[(Forte2, -2.0)],
    gear: Gear {
        at_cast: &[Change { takes: &[own(&PHANTASMIC_IMPRINT).n(1)], gives: &[own(&IVORY_HERALD)], ..CHANGE }],
        ..BUFF
    },
    ..IMPRINT_SKILL
};
static CONJURATION: Action = Action {
    label: "Conjuration",
    cast: Cast::Heavy,
    plays: &[play(M1105, "1105015 AM_Attack05")],
    input_priority: 1,
    after: &[&BA3, &MANIFESTATION, &STROKE_OF_GENIUS, &CREATIONS_ZENITH, &MA1, &MA2],
    after_casts: &[Cast::GroundDodge, Cast::AirDodge, Cast::PerfectDodge, Cast::Jump],
    node: Node::Forte,
    casts: &[(Forte1, -3000.0)],
    gear: Gear {
        at_cast: &[Change {
            when: Trigger::If(|f| f.forte(1) >= 3000.0),
            gives: &[own(&PHANTASMIC_IMPRINT)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..ZHEZHI_ACTION
};

static LIVING_CANVAS: Action = Action {
    label: "Living Canvas",
    cast: Cast::Liberation,
    plays: &[play(M1105, "1105040 AM_Burst01")],
    gear: Gear {
        on_cast: Some(|f| {
            let spirits = if f.is_held(&S2) { 27 } else { 21 };
            f.apply_on(f.team(), &INKLIT_SPIRITS, spirits);
        }),
        ..BUFF
    },
    ..ZHEZHI_ACTION
};
const COORDINATED_SPIRIT: Action =
    Action { node: Node::Liberation, kind: BASIC, subtype: COORDINATED, field: true, ..ZHEZHI_ACTION };
static INKLIT_SPIRIT: Action =
    Action { label: "Liberation - Inklit Spirit", plays: &[play(M1105, "1105042").apart()], ..COORDINATED_SPIRIT };
const SPIRIT_S5_PLAY: Play = play(M1105, "bullet 110504102");
// Its hit counts from the damage bullet, which the summoning one (110504101) puts out half a second in.
const SPIRIT_S5_HIT: Hit = Hit { at: SPIRIT_S5_PLAY.hits[0].at + 30, ..SPIRIT_S5_PLAY.hits[0] };
static INKLIT_SPIRIT_S5: Action = Action {
    label: "Liberation - Inklit Spirit (S5)",
    plays: &[Play { hits: &[SPIRIT_S5_HIT], ..SPIRIT_S5_PLAY }.apart()],
    ..COORDINATED_SPIRIT
};
const IVORY_HERALD_S6: Action =
    Action { label: "Skill - Ivory Herald (S6)", node: Node::Forte, subtype: COORDINATED, ..ZHEZHI_ACTION };
const STROKE_S6_PLAY: Play = play(M1105, "1105110 AM_Skill03 共鸣6");
const STROKE_HERALD_PLAY: Play = Play { hits: &[STROKE_S6_PLAY.hits[1]], ..STROKE_S6_PLAY };
static STROKE_HERALD: Action = Action { plays: &[STROKE_HERALD_PLAY.apart()], ..IVORY_HERALD_S6 };
const ZENITH_S6_PLAY: Play = play(M1105, "1105112 AM_Skill05 共鸣6");
const ZENITH_HERALD_PLAY: Play = Play { hits: &[ZENITH_S6_PLAY.hits[1]], ..ZENITH_S6_PLAY };
static ZENITH_HERALD: Action = Action { plays: &[ZENITH_HERALD_PLAY.apart()], ..IVORY_HERALD_S6 };
static INKLIT_SPIRITS: Gear = Gear {
    name: "Zhezhi: Inklit Spirits",
    max_stacks: 27,
    tick: Some(Tick {
        every: Every::Frames(60),
        fire: Fire::Play(&INKLIT_SPIRIT),
        then: Some(|f| {
            let zhezhi = f.member_of(&ZHEZHI_RESONATOR);
            if f.tick_nth % 3 == 0 && f.stacks_on(zhezhi, &S5) > 0 {
                f.queue_on(zhezhi, &INKLIT_SPIRIT_S5);
            }
        }),
        owner: Some(&ZHEZHI_RESONATOR),
        spends: true,
        ..TICK
    }),
    ..BUFF
}
.in_field();

static RADIANT_RUIN: Action =
    Action { label: "Radiant Ruin", cast: Cast::Intro, plays: &[play(M1105, "1105030 AM_SkillQTE")], ..ZHEZHI_ACTION };
static CARVE_AND_DRAW: Action = Action {
    label: "Carve and Draw",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[qte(&ZHEZHI_OUTRO)], ..CHANGE }], ..BUFF },
    ..ZHEZHI_ACTION
};
static ZHEZHI_OUTRO: Gear = Gear {
    name: "Zhezhi: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 20.0, GLACIO), (Amp, 25.0, SKILL)],
    lost_on_swap: true,
    ..BUFF
};

static CALLIGRAPHERS_TOUCH: Gear = Gear {
    name: "Inherent: Calligrapher's Touch",
    max_stacks: 3,
    duration: Duration::Frames(60 * 27),
    stats: &[(BonusAtk, 6.0, ANY)],
    per_stack: true,
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Calligrapher's Touch",
    at_cast: &[Change {
        when: Trigger::Action(&[&STROKE_OF_GENIUS, &CREATIONS_ZENITH]),
        gives: &[own(&CALLIGRAPHERS_TOUCH)],
        ..CHANGE
    }],
    ..PIECE
};
static IVORY_HERALD: Gear = Gear {
    name: "Zhezhi: Ivory Herald",
    duration: Duration::Frames(60 * 27),
    stats: &[(DmgBonus, 18.0, BASIC)],
    ..BUFF
};
static FLOURISH: Gear = Gear {
    name: "Inherent: Flourish",
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Intro]), gains: &[(Energy, 1500.0)], ..CHANGE }],
    lost_after: Trigger::Cast(&[Cast::Intro]),
    ..BUFF
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Flourish",
    at_cast: &[Change { when: Trigger::Action(&[&CARVE_AND_DRAW]), gives: &[next(&FLOURISH)], ..CHANGE }],
    ..PIECE
};

static S1: Gear = Gear {
    name: "Zhezhi S1: Brushwork's Finish",
    at_cast: &[Change { when: Trigger::Action(&[&CREATIONS_ZENITH]), gains: &[(Energy, 1500.0)], ..CHANGE }],
    grants: &[Change { when: Trigger::Action(&[&CREATIONS_ZENITH]), gives: &[own(&BRUSHWORKS_FINISH)], ..CHANGE }],
    ..PIECE
};
static BRUSHWORKS_FINISH: Gear = Gear {
    name: "Zhezhi S1: Brushwork's Finish",
    duration: Duration::Frames(60 * 27),
    stats: &[(CritRate, 10.0, ANY)],
    ..BUFF
};
static S2: Gear = Gear { name: "Zhezhi S2: Vivid Strokes", ..PIECE };
static S3: Gear = Gear {
    name: "Zhezhi S3: Reflection's Grace",
    at_cast: &[Change {
        when: Trigger::Action(&[&MANIFESTATION, &STROKE_OF_GENIUS, &CREATIONS_ZENITH]),
        gives: &[own(&REFLECTIONS_GRACE)],
        ..CHANGE
    }],
    ..PIECE
};
static REFLECTIONS_GRACE: Gear = Gear {
    name: "Zhezhi S3: Reflection's Grace",
    max_stacks: 3,
    duration: Duration::Frames(60 * 27),
    stats: &[(BonusAtk, 15.0, ANY)],
    per_stack: true,
    ..BUFF
};
static S4: Gear = Gear {
    name: "Zhezhi S4: Hue's Spectrum",
    grants: &[Change { when: Trigger::Action(&[&LIVING_CANVAS]), gives: &[team(&HUES_SPECTRUM)], ..CHANGE }],
    ..PIECE
};
static HUES_SPECTRUM: Gear = Gear {
    name: "Zhezhi S4: Hue's Spectrum",
    duration: Duration::Frames(60 * 30),
    stats: &[(BonusAtk, 20.0, ANY)],
    ..BUFF
};
static S5: Gear = Gear { name: "Zhezhi S5: Composition's Clue", ..PIECE };
static S6: Gear = Gear {
    name: "Zhezhi S6: Infinite Legacy",
    at_cast: &[
        Change { when: Trigger::Action(&[&STROKE_OF_GENIUS]), plays: &[&STROKE_HERALD], ..CHANGE },
        Change { when: Trigger::Action(&[&CREATIONS_ZENITH]), plays: &[&ZENITH_HERALD], ..CHANGE },
    ],
    ..PIECE
};

static MATRIX: Gear = Gear {
    name: "Zhezhi: Matrix Buff",
    stats: matrix_stats!(20.0),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&MATRIX_TEAM)], ..CHANGE }],
    ..PIECE
};
static MATRIX_TEAM: Gear = Gear {
    name: "Zhezhi: Matrix Buff",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 30.0, SKILL)],
    ..BUFF
};

pub static ZHEZHI_RESONATOR: Resonator = Resonator {
    id: 1105,
    name: "Zhezhi",
    gear: Gear { name: "Zhezhi", ..PIECE },
    matrix: Some(&MATRIX),
    inherents: [&INHERENT_1, &INHERENT_2],
    max_forte: Some([9000.0, 2.0, 0.0]),
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &MA1,
        &MA1_SWAP_IN,
        &MA2,
        &DC,
        &HA,
        &MANIFESTATION,
        &CONJURATION,
        &STROKE_OF_GENIUS,
        &CREATIONS_ZENITH,
        &LIVING_CANVAS,
        &RADIANT_RUIN,
        &CARVE_AND_DRAW,
    ],
    ..RESONATOR
};

pub static ZHEZHI: Loadout = Loadout {
    id: 11051,
    resonator: &ZHEZHI_RESONATOR,
    weapons: &[
        &RIME_DRAPED_SPROUTS,
        &COSMIC_RIPPLES,
        &VARIATION,
        &BOSON_ASTROLABE,
        &STRINGMASTER,
        &LETHEAN_ELEGY,
        &WHISPERS_OF_SIRENS,
        &AUGMENT,
        &RADIANT_DAWN,
    ],
    sets: &[five(&NM_LAMPY_MAINSLOT, &EMPYREAN_ANTHEM), five(&HERON_MAINSLOT, &MOONLIT_CLOUDS)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Glacio3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::Basic, Sub::AtkPct, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Basic, Sub::AtkPct, Sub::FlatAtk, Sub::Skill, Sub::Heavy])
    },
    rotations: |_| {
        vec![rotation![
            SWAP_IN,
            BA1,
            BA2,
            BA3,
            RADIANT_RUIN,
            BA1,
            BA2,
            BA3,
            NM_LAMPY,
            HERON.insta().then(DODGE),
            LIVING_CANVAS,
            MANIFESTATION,
            CONJURATION,
            STROKE_OF_GENIUS.commit(0),
            JUMP,
            STROKE_OF_GENIUS.commit(0),
            JUMP,
            CREATIONS_ZENITH.insta(),
            CARVE_AND_DRAW,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
