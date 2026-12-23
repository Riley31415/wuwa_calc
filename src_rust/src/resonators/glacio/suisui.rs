use crate::echoes::lahairoi::{SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE};
use crate::echoes::mainstats::Main;
use crate::echoes::mengzhou::{FEATHERED_TRACE, FORBIDDEN_BASTION, FORBIDDEN_BASTION_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::rectifier::FIRSTLIGHTS_HERALD;
use crate::weapons::standard::VARIATION;

const SUISUI_ACTION: Action = Action { element: GLACIO, scaling: Scaling::Atk, ..ACTION };
const ZEPHYR_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..SUISUI_ACTION };
const DRIZZLE: Action = Action { holds: &[&DRIZZLE_STANCE], node: Node::Forte, ..SUISUI_ACTION };
const DRIZZLE_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(2), ..DRIZZLE };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static DRIZZLE_STANCE: Gear = Gear { name: "Suisui: Drizzle Stance", duration: Duration::Frames(60 * 15), ..BUFF };

static BA1: Action = Action {
    label: "Zephyr Stance 1",
    plays: &[play(M1110, "1110001 AM_Attack01_1")],
    cast_position: GROUNDED,
    lacks: &[&DRIZZLE_STANCE],
    input_priority: None,
    ..ZEPHYR_BASIC
};
static BA2: Action =
    Action { label: "Zephyr Stance 2", plays: &[play(M1110, "1110002 AM_Attack01_2")], after: &[&BA1], ..ZEPHYR_BASIC };
static BA2_SWAP_IN: Action =
    Action { cast_position: GROUNDED, lacks: &[&DRIZZLE_STANCE], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action =
    Action { label: "Zephyr Stance 3", plays: &[play(M1110, "1110003 AM_Attack01_3")], after: &[&BA2], ..ZEPHYR_BASIC };
static BA4: Action = Action {
    label: "Zephyr Stance 4",
    plays: &[play(M1110, "1110004 AM_Attack01_4_Lower")],
    after: &[&BA3, &DC],
    ..ZEPHYR_BASIC
};
static MA: Action = Action {
    label: "Zephyr Stance Plunge",
    plays: &[play(M1110, "1110011 AM_Airattack_End midair")],
    cast_position: MIDAIR,
    lacks: &[&DRIZZLE_STANCE],
    end_position: GROUNDED,
    input_priority: None,
    ..ZEPHYR_BASIC
};
static MA_SWAP_IN: Action = Action { cast_position: MIDAIR, lacks: &[&DRIZZLE_STANCE], ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action {
    label: "Zephyr Stance 3",
    cast: Cast::DodgeCounter,
    plays: &[play(M1110, "1110200 AM_SpDodge_2")],
    ..SUISUI_ACTION
};
static VERNAL_SCREEN_CD: Cooldown = Cooldown { frames: 60 * 6, ..COOLDOWN };
static VERNAL_SCREEN_ZEPHYR: Action = Action {
    label: "Vernal Screen: Zephyr Stance",
    cast: Cast::Skill,
    plays: &[play(M1110, "1110005 AM_Skill01_Lower")],
    shared_cooldown: Some(&VERNAL_SCREEN_CD),
    bullets: &[Bullet { at: At::Effect(Kind::Forte1), ..BULLET }],
    ..SUISUI_ACTION
};

static SKY_OVER_WATER_CD: Cooldown = Cooldown { frames: 60 * 25, ..COOLDOWN };
const ENTERS_DRIZZLE: Action = Action {
    end_position: MIDAIR,
    scaling: Scaling::Hp,
    gear: Gear {
        at_cast: &[Change { gives: &[own(&DRIZZLE_STANCE)], ..CHANGE }],
        at_hit: &[Change { gives: &[enemy(&CHAFE), team(&ENRICHMENT).n(2)], ..CHANGE }],
        ..BUFF
    },
    ..SUISUI_ACTION
};
const SPRING: Action =
    Action { cast: Cast::Skill, needs: &[Need::Least(Bar::Forte1, 120.0)], input_priority: Some(1), ..ENTERS_DRIZZLE };
static AWAKENING_SPRING: Action =
    Action { label: "Awakening Spring", plays: &[play(M1110, "1110010 AM_Skill02")], ..SPRING };
static AWAKENING_SPRING_SKY: Action = Action {
    label: "Awakening Spring (Sky Over Water)",
    plays: &[play(M1110, "1110010 AM_Skill02 ceaf58f4")],
    input_priority: Some(2),
    shared_cooldown: Some(&SKY_OVER_WATER_CD),
    ..SPRING
};

static FBA1: Action = Action {
    label: "Drizzle Stance 1",
    plays: &[play(M1110, "1110006 Attack2_1_Montage")],
    cast_position: GROUNDED,
    input_priority: Some(1),
    ..DRIZZLE_BASIC
};
static FBA1_SWAP_IN: Action =
    Action { cast_position: GROUNDED, holds: &[&DRIZZLE_STANCE], ..on_input(&FBA1, Input::SwapIn) };
static FBA2: Action = Action {
    label: "Drizzle Stance 2",
    plays: &[play(M1110, "1110007 Attack2_2_Montage")],
    after: &[&FBA1],
    ..DRIZZLE_BASIC
};
static FBA3: Action = Action {
    label: "Drizzle Stance 3",
    plays: &[play(M1110, "1110008 AM_Attack2_3")],
    after: &[&FBA2],
    ..DRIZZLE_BASIC
};
static FBA4: Action = Action {
    label: "Drizzle Stance 4",
    plays: &[play(M1110, "1110009 Attack2_4_Montage")],
    after: &[&FBA3],
    gear: Gear { at_hit: &[Change { gives: &[enemy(&CHAFE)], ..CHANGE }], ..BUFF },
    ..DRIZZLE_BASIC
};
static FHA: Action = Action {
    label: "Drizzle Stance",
    cast: Cast::Heavy,
    plays: &[play(M1110, "1110014 AM_HAttack2_3")],
    end_position: MIDAIR,
    ..DRIZZLE
};
static ILLUMINATING_DEW: Action = Action {
    label: "Illuminating Dew",
    plays: &[play(M1110, "1110015 AM_Airattack_2_End")],
    input: Some(Input::BasicHold),
    input_priority: Some(1),
    after: &[&FHA],
    end_position: GROUNDED,
    ..DRIZZLE_BASIC
};
static SWALLOWS_CUT: Action = Action {
    label: "Swallow's Cut",
    plays: &[play(M1110, "1110111 AM_Airattack_2_End_Lower midair")],
    cast_position: MIDAIR,
    input_priority: Some(1),
    end_position: GROUNDED,
    ..DRIZZLE_BASIC
};
static SWALLOWS_CUT_SWAP_IN: Action =
    Action { cast_position: MIDAIR, holds: &[&DRIZZLE_STANCE], ..on_input(&SWALLOWS_CUT, Input::SwapIn) };
static VERNAL_SCREEN_DRIZZLE: Action = Action {
    label: "Vernal Screen: Drizzle Stance",
    cast: Cast::Skill,
    plays: &[play(M1110, "1110105 AM_Skill01")],
    holds: &[&DRIZZLE_STANCE],
    end_position: GROUNDED,
    input_priority: Some(3),
    shared_cooldown: Some(&VERNAL_SCREEN_CD),
    ..SUISUI_ACTION
};

static SONG_OF_THOROUGHFARE: Action = Action {
    label: "Song of Thoroughfare",
    cast: Cast::Liberation,
    plays: &[play(M1110, "1110016 AM_Burst01")],
    end_position: MIDAIR,
    gear: Gear { at_cast: &[Change { gives: &[team(&CEASELESS_LANDSCAPE)], ..CHANGE }], ..BUFF },
    ..SUISUI_ACTION
};
static TINKLING_JADE: Action =
    Action { label: "Tinkling Jade", cast: Cast::Intro, plays: &[play(M1110, "1110022 AM_QTE")], ..ENTERS_DRIZZLE };
static TINKLING_JADE_SKY: Action = Action {
    label: "Tinkling Jade (Sky Over Water)",
    cast: Cast::Intro,
    plays: &[play(M1110, "1110022 AM_QTE ceaf58f4")],
    input_priority: Some(1),
    shared_cooldown: Some(&SKY_OVER_WATER_CD),
    ..ENTERS_DRIZZLE
};

static ENRICHMENT: Gear = Gear {
    name: "Suisui: Enrichment",
    max_stacks: 2,
    every_cast: Some(|f| {
        if f.press.input != Input::Intro || f.who == f.member_of(&SUISUI_RESONATOR) {
            return;
        }
        let team = f.team();
        f.remove_on(team, &ENRICHMENT, 1);
        f.apply_on(team, &SPRINGS_BIRTH, SPRINGS_BIRTH.max_stacks);
    }),
    ..BUFF
};
static SPRINGS_BIRTH: Gear = coordinated("Suisui: Spring's Birth", 10, 120, &SUISUI_RESONATOR, Fire::Do(heal));

static RIPPLING_WATERS: Action = Action {
    label: "Rippling Waters",
    cast: Cast::Outro,
    end_skill: Some(0),
    empties: [false, true, false],
    gear: Gear {
        at_cast: &[Change {
            takes: &[own(&DRIZZLE_STANCE), team(&TRANSCENDENT_DANCE)],
            gives: &[team(&SUISUI_OUTRO), team(&ROAMING_TRANSCENDENT), team(&TRANSCENDENT_DANCE)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..SUISUI_ACTION
};
static SUISUI_OUTRO: Gear =
    Gear { name: "Suisui: Outro", duration: Duration::Frames(60 * 30), stats: &[(Amp, 25.0, ANY)], ..BUFF };

const LANDSCAPE_CAP: Gear = Gear { duration: Duration::Frames(60 * 15), ..BUFF };
static FRAZZLE_CAP: Gear = Gear { name: "Suisui: Ceaseless Landscape (Spectro Frazzle cap)", ..LANDSCAPE_CAP };
static BURST_CAP: Gear = Gear { name: "Suisui: Ceaseless Landscape (Fusion Burst cap)", ..LANDSCAPE_CAP };
static CHAFE_CAP: Gear = Gear { name: "Suisui: Ceaseless Landscape (Glacio Chafe cap)", ..LANDSCAPE_CAP };
static EROSION_CAP: Gear = Gear { name: "Suisui: Ceaseless Landscape (Aero Erosion cap)", ..LANDSCAPE_CAP };
static FLARE_CAP: Gear = Gear { name: "Suisui: Ceaseless Landscape (Electro Flare cap)", ..LANDSCAPE_CAP };
struct RaisedCap {
    status: G,
    tag: Tag,
    raises: &'static [G],
    window: G,
}
static LANDSCAPE_CAPS: [RaisedCap; 5] = [
    RaisedCap { status: &FRAZZLE, tag: SPECTRO_FRAZZLE, raises: &[&FRAZZLE], window: &FRAZZLE_CAP },
    RaisedCap { status: &BURST, tag: FUSION_BURST, raises: &[&BURST], window: &BURST_CAP },
    RaisedCap { status: &CHAFE, tag: GLACIO_CHAFE, raises: &[&CHAFE], window: &CHAFE_CAP },
    RaisedCap { status: &EROSION, tag: AERO_EROSION, raises: &[&EROSION], window: &EROSION_CAP },
    RaisedCap { status: &FLARE, tag: ELECTRO_FLARE, raises: &[&FLARE, &RAGE], window: &FLARE_CAP },
];
fn landscape_caps(f: &mut Fight) {
    let landscape = f.team_stacks(&CEASELESS_LANDSCAPE) > 0;
    for cap in &LANDSCAPE_CAPS {
        if landscape && (f.applied(cap.status) > 0 || f.is_type(cap.tag)) {
            f.apply_on(f.enemy(), cap.window, 1);
            cap.raises.iter().for_each(|status| f.raise_max(status, 3));
        } else if f.enemy_stacks(cap.window) == 0 {
            cap.raises.iter().for_each(|status| f.drop_max(status));
        }
    }
}

static CEASELESS_LANDSCAPE: Gear = Gear {
    name: "Suisui: Ceaseless Landscape",
    duration: Duration::Frames(60 * 30),
    every_hit: Some(void_tide),
    on_end: Some(void_tide),
    ..BUFF
};
fn void_tide(f: &mut Fight) {
    if f.consumed_by(&HAVOC_BANE, f.active) > 0 {
        f.apply_on(f.active, &VOID_TIDE, 1);
    }
}
static VOID_TIDE: Gear = Gear {
    name: "Suisui: Ceaseless Landscape (bane)",
    duration: Duration::Frames(60 * 30),
    stats: &[(DefIgnore, 6.0, HAVOC), (ResIgnore, 12.0, HAVOC)],
    ..BUFF
};

static ROAMING_TRANSCENDENT: Gear = Gear {
    name: "Suisui: Roaming Transcendent",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 12.0, ANY)],
    when: Trigger::Active,
    ..BUFF
};
static PLUME_STEP: Action = Action {
    label: "Outro - Plume Step",
    end_skill: Some(0),
    bullets: &[Bullet { at_hit: &[Change { gives: &[enemy(&CHAFE), own(&HEALS)], ..CHANGE }], ..BULLET }],
    ..ACTION
};
static TRANSCENDENT_DANCE: Gear = Gear {
    name: "Suisui: Transcendent Dance",
    duration: Duration::Frames(60 * 30),
    tick: Some(Tick {
        every: Every::By(|f| if f.on_field == Some(f.member_of(&SUISUI_RESONATOR)) { 0 } else { 60 * 6 }),
        fire: Fire::Now(|f| {
            if f.tick_nth <= 3 {
                f.queue_on(f.member_of(&SUISUI_RESONATOR), &PLUME_STEP);
            }
        }),
        ..TICK
    }),
    at_cast: &[Change {
        when: Trigger::If(|f| {
            f.active != f.member_of(&SUISUI_RESONATOR)
                && f.casting(Cast::Outro)
                && f.held(f.team(), &TRANSCENDENT_DANCE).is_some_and(|dance| dance.ticks > 0)
        }),
        gives: &[next(&UNDULATING_MIST)],
        ..CHANGE
    }],
    ..BUFF
};

fn mist_earned(f: &Fight) -> bool {
    f.consumed_any() > 0
        || f.team_stacks(&MOUNTAINS_WASHED) > 0
            && (NEGATIVE_STATUSES.iter().any(|status| f.applied_by(status, f.active) > 0)
                || LANDSCAPE_CAPS.iter().any(|cap| f.is_type(cap.tag)))
}
fn consume_mist(f: &mut Fight) {
    f.revoke(&UNDULATING_MIST);
    f.apply(&MIST_CONSUMED, 1);
}
// Asked at the press's end too, for what it spends as it ends.
static UNDULATING_MIST: Gear = Gear {
    name: "Suisui: Undulating Mist",
    duration: Duration::Frames(60 * 14),
    on_cast: Some(|f| {
        if f.is_held(&MIST_CONSUMED) {
            consume_mist(f);
        }
    }),
    every_hit: Some(|f| {
        if f.active == f.who && mist_earned(f) {
            consume_mist(f);
        }
    }),
    on_end: Some(|f| {
        if mist_earned(f) {
            consume_mist(f);
        }
    }),
    lost_on_swap: true,
    ..BUFF
};
static MIST_CONSUMED: Gear = Gear {
    name: "Suisui: Undulating Mist (consumed)",
    duration: Duration::Frames(60 * 14),
    stats: &[(BonusAtk, 50.0, ANY)],
    every_hit: Some(|f| {
        if f.active == f.who && mist_earned(f) {
            f.apply(&MIST_CONSUMED, 1);
        }
    }),
    at_end: &[Change { when: Trigger::If(mist_earned), gives: &[own(&MIST_CONSUMED)], ..CHANGE }],
    lost_on_swap: true,
    ..BUFF
};

static MOUNTAINS_WASHED: Gear = Gear { name: "Suisui S1: Mountains Washed Into Paintings", ..BUFF };
static S1: Gear = Gear {
    name: "Suisui S1: Mountains Washed Into Paintings",
    at_start: &[Change { gives: &[team(&MOUNTAINS_WASHED)], ..CHANGE }],
    ..PIECE
};
static CLOUDS_POUR: Gear = Gear {
    name: "Suisui S2: Clouds Pour Like Molten Gold",
    duration: Duration::Frames(60 * 30),
    stats: &[(CritDmg, 50.0, ANY)],
    ..BUFF
};
fn clouds_pour(f: &mut Fight, inflicted: bool) {
    if f.team_stacks(&CEASELESS_LANDSCAPE) > 0 && (inflicted || f.consumed_by(&HAVOC_BANE, f.active) > 0) {
        f.apply_on(f.active, &CLOUDS_POUR, 1);
    }
}
static CLOUDS_POUR_WATCH: Gear = Gear {
    every_hit: Some(|f| {
        let inflicts = |cap: &RaisedCap| f.applied_by(cap.status, f.active) > 0 || f.is_type(cap.tag);
        let inflicted = LANDSCAPE_CAPS.iter().any(inflicts);
        clouds_pour(f, inflicted);
    }),
    on_end: Some(|f| clouds_pour(f, false)),
    ..BUFF
};
static S2: Gear = Gear {
    name: "Suisui S2: Clouds Pour Like Molten Gold",
    at_start: &[Change { gives: &[team(&CLOUDS_POUR_WATCH)], ..CHANGE }],
    ..PIECE
};
static KINGFISHER: Gear = Gear {
    name: "Suisui S3: Kingfisher",
    lost_on_swap: true,
    at_hit: &[Change {
        when: Trigger::Action(&[&FBA4]),
        gains: Some(Gain { concerto: 2000.0, forte: [0.0, 350.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    lost_after: Some(Trigger::Action(&[&FBA4])),
    ..BUFF
};
static S3: Gear = Gear {
    name: "Suisui S3: Sparse Curtains Invite Evening Glow",
    on_cast: Some(|f| {
        if f.runs(&VERNAL_SCREEN_DRIZZLE) {
            f.chain_as(FBA3.press());
        }
    }),
    grants: &[Change { when: Trigger::Action(&[&VERNAL_SCREEN_DRIZZLE]), gives: &[own(&KINGFISHER)], ..CHANGE }],
    ..PIECE
};
static S4: Gear = Gear { name: "Suisui S4: Autumn Mountains in Choir Sing", ..PIECE };
static S5: Gear = Gear {
    name: "Suisui S5: I Long To Ride The Eastern Wind",
    stats: &[(MulMv, 100.0, ANY)],
    when: Trigger::Action(&[&FBA1, &FBA2, &FBA3, &FBA4, &FHA]),
    ..PIECE
};
static S6: Gear = Gear {
    name: "Suisui S6: Staying True To This Splendid Realm",
    stats: &[(CritDmg, 500.0, ANY)],
    when: Trigger::Action(&[&AWAKENING_SPRING_SKY, &TINKLING_JADE_SKY, &AWAKENING_SPRING]),
    ..PIECE
};

static INHERENT_1: Gear = Gear {
    name: "Inherent: Sky Over Water",
    stats: &[(CritRate, 80.0, ANY), (DmgBonus, 240.0, GLACIO)],
    when: Trigger::Action(&[&AWAKENING_SPRING_SKY, &TINKLING_JADE_SKY]),
    ..PIECE
};
static INHERENT_2: Gear = Gear { name: "Inherent: Glimmering Gold", ..PIECE };

static TALENTS: Gear =
    Gear { name: "Suisui: Talents", stats: &[(BonusHp, 11.9999997, ANY), (HealingBonus, 12.0, ANY)], ..PIECE };
static SUISUI_RESONATOR: Resonator = Resonator {
    id: 1110,
    name: "Suisui",
    element: GLACIO,
    weapon: WeaponType::Rectifier,
    body: Body::FemaleM,
    stats: &[(BaseHp, 16712.5, ANY), (BaseAtk, 287.5, ANY), (BaseDef, 1099.998, ANY)],
    gear: Gear {
        name: "Suisui",
        on_cast: Some(|f| {
            if f.runs(&PERFECT_DODGE)
                && f.is_held(&DRIZZLE_STANCE)
                && let Some(last) = f.me().last_press
            {
                f.chain_as(last);
            }
        }),
        every_hit: Some(landscape_caps),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 17500.0,
    max_forte: [120.0, 600.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &VERNAL_SCREEN_ZEPHYR,
        &AWAKENING_SPRING,
        &AWAKENING_SPRING_SKY,
        &FBA1,
        &FBA1_SWAP_IN,
        &FBA2,
        &FBA3,
        &FBA4,
        &FHA,
        &ILLUMINATING_DEW,
        &SWALLOWS_CUT,
        &SWALLOWS_CUT_SWAP_IN,
        &VERNAL_SCREEN_DRIZZLE,
        &SONG_OF_THOROUGHFARE,
        &TINKLING_JADE,
        &TINKLING_JADE_SKY,
        &RIPPLING_WATERS,
    ],
    ..RESONATOR
};

pub static SUISUI: Loadout = Loadout {
    id: 11101,
    resonator: &SUISUI_RESONATOR,
    weapons: &[&FIRSTLIGHTS_HERALD, &VARIATION],
    sets: &[
        five(&FORBIDDEN_BASTION_MAINSLOT, &FEATHERED_TRACE),
        five(&SPACETREK_EXPLORER_MAINSLOT, &STARRY_RADIANCE).requires(&[&JINGRAN_RESONATOR]),
    ],
    mainstats: || vec![vec![Main::HP4, Main::ER3, Main::ER3, Main::HP1, Main::HP1]],
    substats: || substats([Sub::Er, Sub::CritDmg, Sub::CritRate, Sub::Skill, Sub::HpPct, Sub::FlatHp]),
    high_substats: || {
        high_subs([Sub::CritDmg, Sub::CritRate, Sub::Er, Sub::Skill, Sub::HpPct, Sub::FlatHp, Sub::Basic])
    },
    rotations: |sequence| {
        let opener = || rotation![SWAP_IN, BA2, BA3, BA4, AWAKENING_SPRING_SKY];
        let ending = || rotation![FORBIDDEN_BASTION, SONG_OF_THOROUGHFARE, RIPPLING_WATERS];
        if sequence < 3 {
            let drizzle = || rotation![FHA.hit(1), VERNAL_SCREEN_DRIZZLE, FBA1, FBA2, FHA.hit(1)];
            let finish = || rotation![SONG_OF_THOROUGHFARE, FORBIDDEN_BASTION, RIPPLING_WATERS];
            return vec![
                [
                    opener(),
                    drizzle(),
                    finish(),
                    // FHA.hit_cancel(), VERNAL_SCREEN_DRIZZLE, FBA1, FBA2.commit(), FHA.hit_cancel(),
                    // needs r3 weapon, 4.33s loop
                    rotation![TINKLING_JADE_SKY],
                    drizzle(),
                    rotation![SWALLOWS_CUT],
                    finish(),
                ]
                .concat(),
            ];
        }
        // VERNAL_SCREEN_DRIZZLE, FBA4.cancel(),
        let kingfisher = || rotation![TINKLING_JADE_SKY, VERNAL_SCREEN_DRIZZLE, FBA4];
        vec![
            [opener(), kingfisher(), rotation![FHA.hit(1)], ending()].concat(),
            [opener(), kingfisher(), rotation![FBA1, FBA2, FBA3], ending()].concat(),
        ]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
