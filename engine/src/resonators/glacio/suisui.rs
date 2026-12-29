use crate::buffs;
use crate::buffs::B1110;
use crate::bullets::F1110;
use crate::cooldowns::K1110;
use crate::echoes::lahairoi::{SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE};
use crate::echoes::mainstats::Main;
use crate::echoes::mengzhou::{FEATHERED_TRACE, FORBIDDEN_BASTION, FORBIDDEN_BASTION_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::rectifier::FIRSTLIGHTS_HERALD;
use crate::weapons::standard::VARIATION;

const ZEPHYR_BASIC: Action = Action { input_priority: 1, ..ACTION };
const DRIZZLE: Action = Action { holds: &[&DRIZZLE_STANCE], node: Node::Forte, ..ACTION };
const DRIZZLE_BASIC: Action = Action { input_priority: 2, ..DRIZZLE };

static DRIZZLE_STANCE: Effect = Effect {
    name: "Suisui: Drizzle Stance",
    rows: rows(&[buff(1110001019)]),
    lost_at_cast: Trigger::Action(&[&RIPPLING_WATERS]),
    duration: B1110.lasts(1110001019),
    ..BUFF
};

static BA1: Action = Action {
    plays: &[play(M1110, "1110001 AM_Attack01_1")],
    cast_position: Grounded,
    lacks: &[&DRIZZLE_STANCE],
    input_priority: 0,
    ..ZEPHYR_BASIC
};
static BA2: Action = Action { plays: &[play(M1110, "1110002 AM_Attack01_2")], after: &[&BA1], ..ZEPHYR_BASIC };
static BA2_SWAP_IN: Action =
    Action { cast_position: Grounded, lacks: &[&DRIZZLE_STANCE], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action { plays: &[play(M1110, "1110003 AM_Attack01_3")], after: &[&BA2], ..ZEPHYR_BASIC };
static BA4: Action =
    Action { plays: &[play(M1110, "1110004 AM_Attack01_4_Lower")], after: &[&BA3, &DC], ..ZEPHYR_BASIC };
static PLUNGE: Action = Action {
    plays: &[play(M1110, "1110011 AM_Airattack_End midair")],
    cast_position: Midair,
    lacks: &[&DRIZZLE_STANCE],
    end_position: Grounded,
    input_priority: 0,
    ..ZEPHYR_BASIC
};
static PLUNGE_SWAP_IN: Action =
    Action { cast_position: Midair, lacks: &[&DRIZZLE_STANCE], ..on_input(&PLUNGE, Input::SwapIn) };
static DC: Action = Action { plays: &[play(M1110, "1110200 AM_SpDodge_2")], lacks: &[&DRIZZLE_STANCE], ..ACTION };
static VERNAL_SCREEN_CD: Cooldown = K1110.cooldown(1110005);
static ZEPHYR_STANCE_SKILL: Action = Action {
    plays: &[play(M1110, "1110005 AM_Skill01_Lower")],
    needs: &[Need::Most(Forte1, 119.0)],
    shared_cooldown: Some(&VERNAL_SCREEN_CD),
    bullets: &[Bullet { at: At::Effect(Forte1), ..BULLET }],
    ..ACTION
};

static SKY_OVER_WATER_CD: Cooldown = Cooldown { time: B1110.time(1110100105), ..COOLDOWN };
const ENTERS_DRIZZLE: Action = Action {
    end_position: Midair,
    effect: Effect {
        at_cast: &[Change { gives: &[own(&DRIZZLE_STANCE)], ..CHANGE }],
        at_hit: &[
            Change { gives: &[enemy(&CHAFE)], ..CHANGE },
            Change {
                when: Trigger::Not(&Trigger::Held(&ENRICHMENT_COOLDOWN)),
                gives: &[team(&ENRICHMENT).n(2), own(&ENRICHMENT_COOLDOWN)],
                ..CHANGE
            },
        ],
        ..BUFF
    },
    ..ACTION
};
const SPRING: Action = Action { needs: &[Need::Least(Forte1, 120.0)], input_priority: 1, ..ENTERS_DRIZZLE };
static AWAKENING_SPRING: Action =
    Action { plays: &[play(M1110, "1110010 AM_Skill02")], cast_position: Grounded, ..SPRING };
static AWAKENING_SPRING_SKY_OVER_WATER: Action = Action {
    name: noted("Sky Over Water"),
    plays: &[play(M1110, "1110010 AM_Skill02 ceaf58f4")],
    input_priority: 2,
    shared_cooldown: Some(&SKY_OVER_WATER_CD),
    cast_position: Grounded,
    ..SPRING
};

static DRIZZLE_STANCE1: Action = Action {
    plays: &[play(M1110, "1110006 Attack2_1_Montage")],
    cast_position: Grounded,
    input_priority: 1,
    ..DRIZZLE_BASIC
};
static DRIZZLE_STANCE1_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&DRIZZLE_STANCE], ..on_input(&DRIZZLE_STANCE1, Input::SwapIn) };
static DRIZZLE_STANCE2: Action =
    Action { plays: &[play(M1110, "1110007 Attack2_2_Montage")], after: &[&DRIZZLE_STANCE1], ..DRIZZLE_BASIC };
static DRIZZLE_STANCE3: Action =
    Action { plays: &[play(M1110, "1110008 AM_Attack2_3")], after: &[&DRIZZLE_STANCE2], ..DRIZZLE_BASIC };
static DRIZZLE_STANCE4: Action = Action {
    plays: &[play(M1110, "1110009 Attack2_4_Montage")],
    after: &[&DRIZZLE_STANCE3],
    effect: Effect { at_hit: &[Change { gives: &[enemy(&CHAFE)], ..CHANGE }], ..BUFF },
    ..DRIZZLE_BASIC
};
const DRIZZLE_STRING: Trigger =
    Trigger::Action(&[&DRIZZLE_STANCE1, &DRIZZLE_STANCE2, &DRIZZLE_STANCE3, &DRIZZLE_STANCE4]);
// The tag stands to the window of each stage, and the fourth has none.
static HEAVY_SHUT: Effect = Effect {
    rows: rows(&[tag(20964148)]),
    duration: Duration::By(|f, _| Time::frames(if f.runs(&DRIZZLE_STANCE4) { 62 } else { f.press.chain_frame })),
    lost_at_cast: Trigger::If(|f| {
        f.press.cast.is_dodge() || matches!(f.press.cast, Cast::Skill | Cast::Liberation | Cast::TuneBreak)
    }),
    ..BUFF
};
static DRIZZLE_STANCE_HA: Action =
    Action { plays: &[play(M1110, "1110014 AM_HAttack2_3")], lacks: &[&HEAVY_SHUT], end_position: Midair, ..DRIZZLE };
static ILLUMINATING_DEW: Action = Action {
    plays: &[play(M1110, "1110015 AM_Airattack_2_End")],
    input_priority: 1,
    after: &[&DRIZZLE_STANCE_HA],
    end_position: Grounded,
    ..DRIZZLE_BASIC
};
static SWALLOWS_CUT: Action = Action {
    plays: &[play(M1110, "1110111 AM_Airattack_2_End_Lower midair")],
    cast_position: Midair,
    input_priority: 1,
    end_position: Grounded,
    ..DRIZZLE_BASIC
};
static SWALLOWS_CUT_SWAP_IN: Action =
    Action { cast_position: Midair, holds: &[&DRIZZLE_STANCE], ..on_input(&SWALLOWS_CUT, Input::SwapIn) };
static DRIZZLE_STANCE_SKILL: Action = Action {
    plays: &[play(M1110, "1110105 AM_Skill01")],
    holds: &[&DRIZZLE_STANCE],
    end_position: Grounded,
    input_priority: 3,
    shared_cooldown: Some(&VERNAL_SCREEN_CD),
    ..ACTION
};

static SONG_OF_THOROUGHFARE: Action = Action {
    plays: &[play(M1110, "1110016 AM_Burst01")],
    end_position: Midair,
    effect: Effect { at_cast: &[Change { gives: &[team(&CEASELESS_LANDSCAPE)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static TINKLING_JADE: Action = Action { plays: &[play(M1110, "1110022 AM_QTE")], ..ENTERS_DRIZZLE };
static TINKLING_JADE_SKY_OVER_WATER: Action = Action {
    name: noted("Sky Over Water"),
    plays: &[play(M1110, "1110022 AM_QTE ceaf58f4")],
    input_priority: 1,
    shared_cooldown: Some(&SKY_OVER_WATER_CD),
    ..ENTERS_DRIZZLE
};

static ENRICHMENT: Effect = Effect {
    name: "Suisui: Enrichment",
    rows: rows(&[buff(1110100101)]),
    sleeps: B1110.sleeps(1110100101),
    max_stacks: 2,
    every_cast: Some(|f| {
        let suisui = f.member_of(&SUISUI_RESONATOR);
        if f.press.input != Input::Intro || f.who == suisui {
            return;
        }
        f.remove_on(f.team(), &ENRICHMENT, 1);
        f.do_as(suisui, heal);
        f.apply(&SPRINGS_BIRTH, SPRINGS_BIRTH.max_stacks);
    }),
    ..BUFF
};
static ENRICHMENT_COOLDOWN: Effect =
    Effect { rows: rows(&[buff(1110100105)]), duration: B1110.lasts(1110100105), ..BUFF };
static SPRINGS_BIRTH: Effect = Effect {
    rows: rows(&[buff(1110100104)]),
    ..coordinated("Suisui: Spring's Birth", 10, 120, &SUISUI_RESONATOR, Fire::Do(heal))
};

static RIPPLING_WATERS: Action = Action {
    name: named("Rippling Waters"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    empties: &[Forte2],
    effect: Effect {
        at_cast: &[Change {
            takes: &[team(&TRANSCENDENT_DANCE)],
            gives: &[team(&SUISUI_OUTRO), team(&ROAMING_TRANSCENDENT), team(&TRANSCENDENT_DANCE)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..ACTION
};
static SUISUI_OUTRO: Effect = Effect { name: "Suisui: Outro", ..B1110.buff(2002204902) };

const LANDSCAPE_CAP: Effect = Effect { duration: B1110.lasts(1110100601), ..BUFF };
static FRAZZLE_CAP: Effect = Effect {
    name: "Suisui: Ceaseless Landscape (Spectro Frazzle cap)",
    rows: rows(&[buff(1110100601)]),
    ..LANDSCAPE_CAP
};
static BURST_CAP: Effect =
    Effect { name: "Suisui: Ceaseless Landscape (Fusion Burst cap)", rows: rows(&[buff(1110100611)]), ..LANDSCAPE_CAP };
static CHAFE_CAP: Effect =
    Effect { name: "Suisui: Ceaseless Landscape (Glacio Chafe cap)", rows: rows(&[buff(1110100621)]), ..LANDSCAPE_CAP };
static EROSION_CAP: Effect =
    Effect { name: "Suisui: Ceaseless Landscape (Aero Erosion cap)", rows: rows(&[buff(1110100631)]), ..LANDSCAPE_CAP };
static FLARE_CAP: Effect = Effect {
    name: "Suisui: Ceaseless Landscape (Electro Flare cap)",
    rows: rows(&[buff(1110100641)]),
    ..LANDSCAPE_CAP
};
struct RaisedCap {
    status: E,
    tag: Tag,
    raises: &'static [E],
    window: E,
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

static CEASELESS_LANDSCAPE: Effect = Effect {
    name: "Suisui: Ceaseless Landscape",
    rows: rows(&[bullet(1110010111), passive(1110100650)]),
    duration: F1110.lasts(1110010111),
    every_hit: Some(void_tide),
    ..BUFF
};
fn void_tide(f: &mut Fight) {
    if f.consumed_by(&HAVOC_BANE, f.active) > 0 {
        f.apply_on(f.active, &VOID_TIDE, 1);
    }
}
static VOID_TIDE: Effect = Effect {
    name: "Suisui: Ceaseless Landscape (bane)",
    rows: rows(&[buff(1110100651), buff(1110100652)]),
    stats: &[B1110.line(1110100651), B1110.line(1110100652)],
    ..B1110.buff(1110100651)
};

static ROAMING_TRANSCENDENT: Effect = Effect {
    name: "Suisui: Roaming Transcendent",
    rows: rows(&[buff(1110100730), bullet(1110010111)]),
    duration: F1110.lasts(1110010111),
    sleeps: B1110.sleeps(1110100730),
    stats: &[(DmgBonus, 12.0, ANY)],
    ..BUFF
};
static PLUME_STEP: Action = Action {
    name: named("Outro - Plume Step"),
    end_skill: Some(0),
    bullets: &[Bullet { at_hit: &[Change { gives: &[enemy(&CHAFE), own(&HEALS)], ..CHANGE }], ..BULLET }],
    ..ACTION
};
static TRANSCENDENT_DANCE: Effect = Effect {
    name: "Suisui: Transcendent Dance",
    rows: rows(&[buff(1110001044), buff(1110100740)]),
    duration: B1110.lasts(1110100740),
    tick: Some(Tick {
        every: Every::By(|f| {
            if f.on_field == Some(f.member_of(&SUISUI_RESONATOR)) {
                Time::NONE
            } else {
                const { B1110.period(1110001044) }
            }
        }),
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
static UNDULATING_MIST: Effect = Effect {
    name: "Suisui: Undulating Mist",
    rows: rows(&[buff(1110100744)]),
    duration: B1110.lasts(1110100744),
    every_hit: Some(|f| {
        if f.active == f.who && mist_earned(f) {
            f.apply(&MIST_CONSUMED, 1);
        }
    }),
    lost_on_swap: true,
    lost_with_it: &[&MIST_CONSUMED],
    ..BUFF
};
static MIST_CONSUMED: Effect = Effect {
    name: "Suisui: Undulating Mist (consumed)",
    rows: rows(&[buff(1110100742), buff(1110100743)]),
    duration: B1110.lasts(1110100743),
    stats: &[(BonusAtk, 50.0, ANY)],
    ..BUFF
};

static MOUNTAINS_WASHED: Effect = Effect {
    name: "Suisui S1: Mountains Washed Into Paintings",
    rows: rows(&[buff(1110100800), buff(1110100801), buff(1110100802)]),
    ..BUFF
};
static S1: Effect = Effect {
    name: "Suisui S1: Mountains Washed Into Paintings",
    rows: rows(&[buff(1110100001)]),
    at_start: &[Change { gives: &[team(&MOUNTAINS_WASHED)], ..CHANGE }],
    ..PIECE
};
static CLOUDS_POUR: Effect = Effect { name: "Suisui S2: Clouds Pour Like Molten Gold", ..B1110.buff(1110100901) };
static CLOUDS_POUR_WATCH: Effect = Effect {
    rows: rows(&[buff(1110100900)]),
    every_hit: Some(|f| {
        let inflicts = |cap: &RaisedCap| f.applied_by(cap.status, f.active) > 0 || f.is_type(cap.tag);
        let earned = LANDSCAPE_CAPS.iter().any(inflicts) || f.consumed_by(&HAVOC_BANE, f.active) > 0;
        if earned && f.team_stacks(&CEASELESS_LANDSCAPE) > 0 {
            f.apply_on(f.active, &CLOUDS_POUR, 1);
        }
    }),
    ..BUFF
};
static S2: Effect = Effect {
    name: "Suisui S2: Clouds Pour Like Molten Gold",
    rows: rows(&[buff(1110100002)]),
    at_start: &[Change { gives: &[team(&CLOUDS_POUR_WATCH)], ..CHANGE }],
    ..PIECE
};
static KINGFISHER: Effect = Effect {
    name: "Suisui S3: Kingfisher",
    rows: rows(&[buff(1110101001), buff(1110101002)]),
    lost_on_swap: true,
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Action(&[&DRIZZLE_STANCE4]), Trigger::Not(&Trigger::Held(&KINGFISHER_COOLDOWN))]),
        takes: &[own(&KINGFISHER)],
        gives: &[own(&KINGFISHER_COOLDOWN)],
        gains: &[(Concerto, 2000.0), (Forte2, 350.0)],
        ..CHANGE
    }],
    ..BUFF
};
static KINGFISHER_COOLDOWN: Effect =
    Effect { rows: rows(&[buff(1110101003)]), duration: B1110.lasts(1110101003), ..BUFF };
static S3: Effect = Effect {
    name: "Suisui S3: Sparse Curtains Invite Evening Glow",
    rows: rows(&[buff(1110101000)]),
    on_cast: Some(|f| {
        if f.runs(&DRIZZLE_STANCE_SKILL) {
            f.chain_as(DRIZZLE_STANCE3.press());
        }
    }),
    at_cast: &[Change { when: Trigger::Action(&[&DRIZZLE_STANCE_SKILL]), gives: &[own(&KINGFISHER)], ..CHANGE }],
    ..PIECE
};
static S4: Effect = Effect { name: "Suisui S4: Autumn Mountains in Choir Sing", ..PIECE };
static S5: Effect = Effect {
    name: "Suisui S5: I Long To Ride The Eastern Wind",
    when: Trigger::Action(&[
        &DRIZZLE_STANCE1,
        &DRIZZLE_STANCE2,
        &DRIZZLE_STANCE3,
        &DRIZZLE_STANCE4,
        &DRIZZLE_STANCE_HA,
    ]),
    ..B1110.buff(sequence(5)).worn()
};
static S6: Effect = Effect {
    name: "Suisui S6: Staying True To This Splendid Realm",
    when: Trigger::Action(&[&AWAKENING_SPRING_SKY_OVER_WATER, &TINKLING_JADE_SKY_OVER_WATER, &AWAKENING_SPRING]),
    ..B1110.buff(1110101300).worn()
};

static INHERENT_1: Effect = Effect {
    name: "Inherent: Sky Over Water",
    when: Trigger::Action(&[&AWAKENING_SPRING_SKY_OVER_WATER, &TINKLING_JADE_SKY_OVER_WATER]),
    ..buffs!(B1110, 1110100402, 1110100403).worn()
};
static INHERENT_2: Effect = Effect { name: "Inherent: Glimmering Gold", ..PIECE };

static SUISUI_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Suisui",
        at_cast: &[Change { when: DRIZZLE_STRING, gives: &[own(&HEAVY_SHUT)], ..CHANGE }],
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
    ..resonator!(1110, "Suisui")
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
        let opener = || rotation![SWAP_IN, BA2, BA3, BA4, AWAKENING_SPRING_SKY_OVER_WATER];
        let ending = || rotation![FORBIDDEN_BASTION, SONG_OF_THOROUGHFARE, RIPPLING_WATERS];
        if sequence < 3 {
            let drizzle = || {
                rotation![
                    DRIZZLE_STANCE_HA.hit(1),
                    DRIZZLE_STANCE_SKILL,
                    DRIZZLE_STANCE1,
                    DRIZZLE_STANCE2,
                    DRIZZLE_STANCE_HA.hit(1)
                ]
            };
            let finish = || rotation![SONG_OF_THOROUGHFARE, FORBIDDEN_BASTION, RIPPLING_WATERS];
            return vec![
                [
                    opener(),
                    drizzle(),
                    finish(),
                    // DRIZZLE_STANCE_HA.hit_cancel(), DRIZZLE_STANCE_SKILL, DRIZZLE_STANCE1, DRIZZLE_STANCE2.commit(), DRIZZLE_STANCE_HA.hit_cancel(),
                    // needs r3 weapon, 4.33s loop
                    rotation![TINKLING_JADE_SKY_OVER_WATER],
                    drizzle(),
                    rotation![SWALLOWS_CUT],
                    finish(),
                ]
                .concat(),
            ];
        }
        // DRIZZLE_STANCE_SKILL, DRIZZLE_STANCE4.cancel(),
        let kingfisher = || rotation![TINKLING_JADE_SKY_OVER_WATER, DRIZZLE_STANCE_SKILL, DRIZZLE_STANCE4];
        vec![
            [opener(), kingfisher(), rotation![DRIZZLE_STANCE_HA.hit(1)], ending()].concat(),
            [opener(), kingfisher(), rotation![DRIZZLE_STANCE1, DRIZZLE_STANCE2, DRIZZLE_STANCE3], ending()].concat(),
        ]
    },
    ..LOADOUT
};
