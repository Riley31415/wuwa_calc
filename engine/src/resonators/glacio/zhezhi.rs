use crate::buffs;
use crate::buffs::B1105;
use crate::bullets::F1105;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{EMPYREAN_ANTHEM, NM_LAMPY, NM_LAMPY_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::resonators::shared::{answer_field, answering};
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{AUGMENT, RADIANT_DAWN};
use crate::weapons::rectifier::{LETHEAN_ELEGY, RIME_DRAPED_SPROUTS, STRINGMASTER, WHISPERS_OF_SIRENS};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES, VARIATION};

static PHANTASMIC_IMPRINT: Effect = Effect {
    name: "Zhezhi: Phantasmic Imprint",
    rows: rows(&[tag(-1285044114)]),
    max_stacks: 3,
    duration: Duration::Frames(60 * 15),
    at_cast: &[Change {
        when: Trigger::Action(&[&STROKE_OF_GENIUS, &CREATIONS_ZENITH]),
        takes: &[own(&PHANTASMIC_IMPRINT).n(1)],
        ..CHANGE
    }],
    ..BUFF
};

static BA1: Action = Action {
    label: "Dimming Brush 1",
    plays: &[play(M1105, "1105001 AM_Attack01")],
    cast_position: Grounded,
    ..ACTION
};
static BA1_SWAP_IN: Action = Action {
    label: "Dimming Brush 1",
    plays: &[play(M1105, "1105006 AM_Attack01_1")],
    cast_position: Grounded,
    input: Input::SwapIn,
    form_of: Some(&BA1),
    ..ACTION
};
static BA2: Action = Action {
    label: "Dimming Brush 2",
    plays: &[play(M1105, "1105002 AM_Attack02")],
    input_priority: 1,
    after: &[&BA1, &STROKE_OF_GENIUS, &CREATIONS_ZENITH],
    ..ACTION
};
static BA3: Action = Action {
    label: "Dimming Brush 3",
    plays: &[play(M1105, "1105003 AM_Attack03")],
    input_priority: 1,
    after: &[&BA2, &DC],
    ..ACTION
};

static MA1: Action = Action {
    label: "Dimming Brush 1",
    plays: &[play(M1105, "1105007 AM_Attack02_Air")],
    cast_position: Midair,
    also: &[Input::SwapIn],
    ..ACTION
};
static MA2: Action = Action {
    label: "Dimming Brush 2",
    plays: &[play(M1105, "1105004 AM_Airattack_End midair")],
    input_priority: 1,
    after: &[&MA1],
    cast_position: Midair,
    end_position: Grounded,
    ..ACTION
};
static DC: Action = Action {
    label: "Dimming Brush",
    plays: &[play(M1105, "1105005 AM_LimmitAtt")],
    casts: &[(Concerto, 1000.0)],
    ..ACTION
};
static HA: Action = Action {
    label: "Dimming Brush",
    plays: &[play(M1105, "1105010 AM_Attack04")],
    cast_position: Grounded,
    effect: Effect {
        on_cast: Some(|f| {
            if let Some(before) = f.me().last_press {
                f.chain_as(before);
            }
        }),
        ..BUFF
    },
    ..ACTION
};

static MANIFESTATION: Action = Action {
    label: "Manifestation",
    plays: &[play(M1105, "1105101 AM_Skill01")],
    casts: &[(Forte1, -6000.0)],
    effect: Effect {
        at_cast: &[Change {
            when: Trigger::If(|f| f.forte(1) >= 6000.0),
            gives: &[own(&PHANTASMIC_IMPRINT).n(2)],
            ..CHANGE
        }],
        ..BUFF
    },
    cast_position: Grounded,
    ..ACTION
};
const IMPRINT_SKILL: Action = Action { node: Node::Forte, holds: &[&PHANTASMIC_IMPRINT], ..ACTION };
const DELIGHT_STACK: Effect = Effect { rows: rows(&[buff(1105120001)]), duration: B1105.lasts(1105120001), ..BUFF };
// Held at one stack or more, and at two.
static PAINTERS_DELIGHT: [Effect; 2] = [DELIGHT_STACK, DELIGHT_STACK];
const STROKE: Action = Action {
    label: "Stroke of Genius",
    end_position: Grounded,
    effect: Effect { at_cast: &[Change { gives: &[own(&PAINTERS_DELIGHT[0])], ..CHANGE }], ..BUFF },
    ..IMPRINT_SKILL
};
static STROKE_OF_GENIUS: Action = Action { plays: &[play(M1105, "1105110 AM_Skill03")], ..STROKE };
static STROKE_OF_GENIUS2: Action = Action {
    plays: &[play(M1105, "1105111 AM_Skill04")],
    input_priority: 1,
    holds: &[&PHANTASMIC_IMPRINT, &PAINTERS_DELIGHT[0]],
    effect: Effect {
        at_cast: &[Change { gives: &[own(&PAINTERS_DELIGHT[0]), own(&PAINTERS_DELIGHT[1])], ..CHANGE }],
        ..BUFF
    },
    form_of: Some(&STROKE_OF_GENIUS),
    ..STROKE
};
static CREATIONS_ZENITH: Action = Action {
    label: "Creation's Zenith",
    plays: &[play(M1105, "1105112 AM_Skill05")],
    input_priority: 2,
    holds: &[&PHANTASMIC_IMPRINT, &PAINTERS_DELIGHT[1]],
    effect: Effect {
        at_cast: &[Change {
            takes: &[own(&PAINTERS_DELIGHT[0]), own(&PAINTERS_DELIGHT[1])],
            gives: &[own(&IVORY_HERALD)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..IMPRINT_SKILL
};
static CONJURATION: Action = Action {
    label: "Conjuration",
    input: Input::BasicHold,
    plays: &[play(M1105, "1105015 AM_Attack05")],
    input_priority: 1,
    after: &[&BA3, &MANIFESTATION, &STROKE_OF_GENIUS, &CREATIONS_ZENITH, &MA1, &MA2],
    after_casts: &[Cast::AirDodge, Cast::PerfectDodge, Cast::Jump],
    node: Node::Forte,
    casts: &[(Forte1, -3000.0)],
    effect: Effect {
        at_cast: &[Change {
            when: Trigger::If(|f| f.forte(1) >= 3000.0),
            gives: &[own(&PHANTASMIC_IMPRINT)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..ACTION
};
static CONJURATION_TAP: Action =
    Action { after: &[&MANIFESTATION], in_window: true, ..on_input(&CONJURATION, Input::Basic) };

static LIVING_CANVAS: Action = Action {
    label: "Living Canvas",
    plays: &[play(M1105, "1105040 AM_Burst01")],
    effect: Effect {
        on_cast: Some(|f| {
            let spirits = if f.is_held(&S2) { 27 } else { 21 };
            f.hold_on(f.team(), &INKLIT_SPIRITS, spirits);
        }),
        ..BUFF
    },
    ..ACTION
};
const COORDINATED_SPIRIT: Action = Action { node: Node::Liberation, field: true, ..ACTION };
static INKLIT_SPIRIT: Action =
    Action { label: "Liberation - Inklit Spirit", plays: &[play(M1105, "1105042").apart()], ..COORDINATED_SPIRIT };
const SPIRIT_S5_PLAY: Play = play(M1105, "bullet 110504102");
// Its hit counts from the damage bullet, which the summoning one (110504101) puts out half a second in.
const SPIRIT_S5_HIT: Hit =
    Hit { at: SPIRIT_S5_PLAY.hits[0].at + F1105.after(110504101, 110504102), ..SPIRIT_S5_PLAY.hits[0] };
static INKLIT_SPIRIT_S5: Action = Action {
    label: "Liberation - Inklit Spirit (S5)",
    plays: &[Play { hits: &[SPIRIT_S5_HIT], ..SPIRIT_S5_PLAY }.apart()],
    ..COORDINATED_SPIRIT
};
const IVORY_HERALD_S6: Action = Action { label: "Skill - Ivory Herald (S6)", node: Node::Forte, ..ACTION };
const STROKE_S6_PLAY: Play = play(M1105, "1105110 AM_Skill03 共鸣6");
const STROKE_HERALD_PLAY: Play = Play { hits: &[STROKE_S6_PLAY.hits[1]], ..STROKE_S6_PLAY };
static STROKE_HERALD: Action = Action { plays: &[STROKE_HERALD_PLAY.apart()], ..IVORY_HERALD_S6 };
const ZENITH_S6_PLAY: Play = play(M1105, "1105112 AM_Skill05 共鸣6");
const ZENITH_HERALD_PLAY: Play = Play { hits: &[ZENITH_S6_PLAY.hits[1]], ..ZENITH_S6_PLAY };
static ZENITH_HERALD: Action = Action { plays: &[ZENITH_HERALD_PLAY.apart()], ..IVORY_HERALD_S6 };
static INKLIT_SPIRITS: Effect = Effect {
    name: "Zhezhi: Inklit Spirits",
    rows: rows(&[buff(1105040011), buff(1105040014)]),
    max_stacks: 27,
    duration: B1105.lasts(1105040011),
    every_hit: Some(|f| answer_field(f, &SPIRIT_ANSWERS, &[&INKLIT_SPIRIT, &INKLIT_SPIRIT_S5])),
    lost_with_it: &[&SPIRIT_ANSWERS],
    ..BUFF
};
static SPIRIT_ANSWERS: Effect = Effect {
    rows: rows(&[buff(1105040013)]),
    ..answering(B1105, 1105040013, &ZHEZHI_RESONATOR, &INKLIT_SPIRIT, |f| {
        f.remove_on(f.team(), &INKLIT_SPIRITS, 1);
        let zhezhi = f.member_of(&ZHEZHI_RESONATOR);
        if f.team_stacks(&INKLIT_SPIRITS) % 3 == 0 && f.stacks_on(zhezhi, &S5) > 0 {
            f.queue_on(zhezhi, &INKLIT_SPIRIT_S5);
        }
    })
};

static RADIANT_RUIN: Action = Action { label: "Radiant Ruin", plays: &[play(M1105, "1105030 AM_SkillQTE")], ..ACTION };
static CARVE_AND_DRAW: Action = Action {
    label: "Carve and Draw",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&ZHEZHI_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static ZHEZHI_OUTRO: Effect = Effect { name: "Zhezhi: Outro", ..buffs!(B1105, 2002202111, 2002202112) };

static CALLIGRAPHERS_TOUCH: Effect = Effect { name: "Inherent: Calligrapher's Touch", ..B1105.buff(1105001028) };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Calligrapher's Touch",
    rows: rows(&[buff(1105001027)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&STROKE_OF_GENIUS, &CREATIONS_ZENITH]),
        gives: &[own(&CALLIGRAPHERS_TOUCH)],
        ..CHANGE
    }],
    ..PIECE
};
static IVORY_HERALD: Effect = Effect { name: "Zhezhi: Ivory Herald", ..B1105.buff(1105001033) };
static FLOURISH: Effect = Effect {
    name: "Inherent: Flourish",
    rows: rows(&[buff(1105001031)]),
    at_cast: &[Change {
        when: Trigger::Cast(&[Cast::Intro]),
        takes: &[own(&FLOURISH)],
        gains: &[(Energy, 1500.0)],
        ..CHANGE
    }],
    ..BUFF
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Flourish",
    rows: rows(&[buff(2002202110)]),
    at_cast: &[Change { when: Trigger::Action(&[&CARVE_AND_DRAW]), gives: &[next(&FLOURISH)], ..CHANGE }],
    ..PIECE
};

static S1: Effect = Effect {
    name: "Zhezhi S1: Brushwork's Finish",
    rows: rows(&[buff(1105009201)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&CREATIONS_ZENITH]),
        gives: &[own(&BRUSHWORKS_FINISH)],
        gains: &[(Energy, 1500.0)],
        ..CHANGE
    }],
    ..PIECE
};
static BRUSHWORKS_FINISH: Effect = Effect { name: "Zhezhi S1: Brushwork's Finish", ..B1105.buff(1105009220) };
static S2: Effect = Effect { name: "Zhezhi S2: Vivid Strokes", ..PIECE };
static S3: Effect = Effect {
    name: "Zhezhi S3: Reflection's Grace",
    rows: rows(&[buff(1105009301)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&MANIFESTATION, &STROKE_OF_GENIUS, &CREATIONS_ZENITH]),
        gives: &[own(&REFLECTIONS_GRACE)],
        ..CHANGE
    }],
    ..PIECE
};
static REFLECTIONS_GRACE: Effect = Effect { name: "Zhezhi S3: Reflection's Grace", ..B1105.buff(1105009310) };
static S4: Effect = Effect {
    name: "Zhezhi S4: Hue's Spectrum",
    rows: rows(&[buff(1105009401)]),
    at_cast: &[Change { when: Trigger::Action(&[&LIVING_CANVAS]), gives: &[team(&HUES_SPECTRUM)], ..CHANGE }],
    ..PIECE
};
static HUES_SPECTRUM: Effect = Effect { name: "Zhezhi S4: Hue's Spectrum", ..B1105.buff(1105009410) };
static S5: Effect = Effect { name: "Zhezhi S5: Composition's Clue", ..PIECE };
static S6: Effect = Effect {
    name: "Zhezhi S6: Infinite Legacy",
    rows: rows(&[buff(1105009601)]),
    at_cast: &[
        Change { when: Trigger::Action(&[&STROKE_OF_GENIUS]), plays: &[&STROKE_HERALD], ..CHANGE },
        Change { when: Trigger::Action(&[&CREATIONS_ZENITH]), plays: &[&ZENITH_HERALD], ..CHANGE },
    ],
    ..PIECE
};

static MATRIX: Effect = Effect {
    name: "Zhezhi: Matrix Buff",
    rows: rows(&[buff(9102000102), buff(9102000301)]),
    stats: matrix_stats!(20.0),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&MATRIX_TEAM)], ..CHANGE }],
    ..PIECE
};
static MATRIX_TEAM: Effect = Effect {
    name: "Zhezhi: Matrix Buff",
    rows: rows(&[buff(9102000302)]),
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 30.0, SKILL)],
    ..BUFF
};

pub static ZHEZHI_RESONATOR: Resonator =
    Resonator { matrix: Some(&MATRIX), max_forte: Some([9000.0, 0.0, 0.0]), ..resonator!(1105, "Zhezhi") };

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
            STROKE_OF_GENIUS2.commit(0),
            JUMP,
            CREATIONS_ZENITH.insta(),
            CARVE_AND_DRAW,
        ]]
    },
    ..LOADOUT
};
