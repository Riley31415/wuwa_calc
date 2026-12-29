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
    duration: Duration::Frames(IMPRINT_GONE - IMPRINT_READY),
    at_cast: &[Change {
        when: Trigger::Action(&[&STROKE_OF_GENIUS, &CREATIONS_ZENITH]),
        takes: &[own(&PHANTASMIC_IMPRINT).n(1)],
        ..CHANGE
    }],
    ..BUFF
};
// Of the imprint's own montages (`AM_Att05`, `AM_Skill01_L` and the like): its tag stands between the two.
const IMPRINT_READY: i32 = 28;
const IMPRINT_GONE: i32 = 940;
static IMPRINT_CALLED: Effect =
    Effect { rows: rows(&[buff(1105001020), buff(1105001021)]), duration: Duration::Frames(60), ..BUFF };
const fn calls_imprint(at: i32, calls: &'static [Change]) -> Bullet {
    Bullet { at: At::Frame(at), at_hit: calls, ..MARK }
}
const fn imprint_stands(called_at: i32, stands: &'static [Change]) -> Bullet {
    Bullet { at: At::Frame(called_at + IMPRINT_READY), commit: Some(called_at), at_hit: stands, ..MARK }
}
const MARK: Bullet = Bullet { element: NONE, kind: NONE, subtype: NONE, ..BULLET };
const CALLS_TWO: &[Change] = &[Change {
    when: Trigger::If(|f| f.forte(1) >= 6000.0),
    gives: &[own(&IMPRINT_CALLED)],
    gains: &[(Forte1, -6000.0)],
    ..CHANGE
}];
const TWO_STAND: &[Change] = &[Change {
    when: Trigger::Held(&IMPRINT_CALLED),
    takes: &[own(&IMPRINT_CALLED)],
    gives: &[own(&PHANTASMIC_IMPRINT).n(2)],
    ..CHANGE
}];
const CALLS_ONE: &[Change] = &[Change {
    when: Trigger::If(|f| f.forte(1) >= 3000.0),
    gives: &[own(&IMPRINT_CALLED)],
    gains: &[(Forte1, -3000.0)],
    ..CHANGE
}];
const ONE_STANDS: &[Change] = &[Change {
    when: Trigger::Held(&IMPRINT_CALLED),
    takes: &[own(&IMPRINT_CALLED)],
    gives: &[own(&PHANTASMIC_IMPRINT)],
    ..CHANGE
}];

static BA1: Action = Action {
    label: "Dimming Brush 1",
    plays: &[play(M1105, "1105001 AM_Attack01")],
    cast_position: Grounded,
    ..ACTION
};
static BA1_SWAP_IN: Action = Action {
    label: "Dimming Brush 1 (Swap-In)",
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
    bullets: &[calls_imprint(18, CALLS_TWO), imprint_stands(18, TWO_STAND)],
    cast_position: Grounded,
    ..ACTION
};
static MIDAIR_MANIFESTATION: Action = Action {
    label: "Manifestation (Mid-Air)",
    plays: &[play(M1105, "1105103 AM_Skill02_Air")],
    bullets: &[calls_imprint(24, CALLS_TWO), imprint_stands(24, TWO_STAND)],
    cast_position: Midair,
    form_of: Some(&MANIFESTATION),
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
    input_priority: 1,
    ..IMPRINT_SKILL
};
static STROKE_OF_GENIUS: Action =
    Action { plays: &[play(M1105, "1105110 AM_Skill03")], cast_position: Grounded, ..STROKE };
static MIDAIR_STROKE: Action = Action {
    label: "Stroke of Genius (Mid-Air)",
    plays: &[play(M1105, "1105120 AM_Skill03_Air")],
    cast_position: Midair,
    form_of: Some(&STROKE_OF_GENIUS),
    ..STROKE
};
const SECOND_STROKE: Action = Action {
    input_priority: 2,
    holds: &[&PHANTASMIC_IMPRINT, &PAINTERS_DELIGHT[0]],
    effect: Effect {
        at_cast: &[Change { gives: &[own(&PAINTERS_DELIGHT[0]), own(&PAINTERS_DELIGHT[1])], ..CHANGE }],
        ..BUFF
    },
    form_of: Some(&STROKE_OF_GENIUS),
    ..STROKE
};
static STROKE_OF_GENIUS2: Action = Action {
    label: "Stroke of Genius (Painter's Delight)",
    plays: &[play(M1105, "1105111 AM_Skill04")],
    cast_position: Grounded,
    ..SECOND_STROKE
};
static MIDAIR_STROKE2: Action = Action {
    label: "Stroke of Genius (Mid-Air, Painter's Delight)",
    plays: &[play(M1105, "1105121 AM_Skill04_Air")],
    cast_position: Midair,
    ..SECOND_STROKE
};
const ZENITH: Action = Action {
    input_priority: 3,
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
static CREATIONS_ZENITH: Action = Action {
    label: "Creation's Zenith",
    plays: &[play(M1105, "1105112 AM_Skill05")],
    cast_position: Grounded,
    ..ZENITH
};
static MIDAIR_ZENITH: Action = Action {
    label: "Creation's Zenith (Mid-Air)",
    plays: &[play(M1105, "1105122 AM_Skill05_Air")],
    cast_position: Midair,
    form_of: Some(&CREATIONS_ZENITH),
    ..ZENITH
};
static CONJURATION: Action = Action {
    label: "Conjuration",
    input: Input::BasicHold,
    plays: &[play(M1105, "1105015 AM_Attack05")],
    bullets: &[calls_imprint(28, CALLS_ONE), imprint_stands(28, ONE_STANDS)],
    input_priority: 1,
    after: &[&BA3, &MANIFESTATION, &STROKE_OF_GENIUS, &CREATIONS_ZENITH, &MA1, &MA2],
    after_casts: &[Cast::PerfectDodge],
    cast_position: Grounded,
    node: Node::Forte,
    ..ACTION
};
static CONJURATION_TAP: Action = Action {
    after: &[&MANIFESTATION],
    cast_position: Grounded,
    in_window: true,
    ..on_input(&CONJURATION, Input::Basic)
};
static MIDAIR_CONJURATION: Action = Action {
    label: "Conjuration (Mid-Air)",
    input: Input::BasicHold,
    plays: &[play(M1105, "1105016 AM_Attack05_Air")],
    bullets: &[calls_imprint(30, CALLS_ONE), imprint_stands(30, ONE_STANDS)],
    cast_position: Midair,
    node: Node::Forte,
    form_of: Some(&CONJURATION),
    ..ACTION
};
static MIDAIR_CONJURATION_TAP: Action = Action {
    after: &[&MIDAIR_MANIFESTATION],
    input_priority: 2,
    cast_position: Midair,
    ..on_input(&MIDAIR_CONJURATION, Input::Basic)
};

const CANVAS: Action = Action {
    effect: Effect {
        on_cast: Some(|f| {
            let spirits = if f.is_held(&S2) { 27 } else { 21 };
            f.hold_on(f.team(), &INKLIT_SPIRITS, spirits);
        }),
        ..BUFF
    },
    ..ACTION
};
static LIVING_CANVAS: Action =
    Action { label: "Living Canvas", plays: &[play(M1105, "1105040 AM_Burst01")], cast_position: Grounded, ..CANVAS };
static MIDAIR_CANVAS: Action = Action {
    label: "Living Canvas (Mid-Air)",
    plays: &[play(M1105, "1105041 AM_Burst01_Air")],
    cast_position: Midair,
    form_of: Some(&LIVING_CANVAS),
    ..CANVAS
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
    duration: Duration::Frames(1),
    tick: Some(Tick { every: Every::Frames(1), fire: Fire::Now(|f| f.gain(&[(Energy, 1500.0)])), ..TICK }),
    ..BUFF
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Flourish",
    rows: rows(&[buff(2002202110)]),
    at_cast: &[Change { when: Trigger::Action(&[&CARVE_AND_DRAW]), gives: &[qte(&FLOURISH)], ..CHANGE }],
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
            MIDAIR_STROKE2.commit(0),
            JUMP,
            MIDAIR_ZENITH.insta(),
            CARVE_AND_DRAW,
        ]]
    },
    ..LOADOUT
};
