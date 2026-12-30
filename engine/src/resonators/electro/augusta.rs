use crate::buffs::B1306;
use crate::echoes::jinzhou::VOID_THUNDER;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::septimont::{COV, FALSE_SOVEREIGN, FALSE_SOVEREIGN_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::shared::deals;
use crate::solve::loadout::{LOADOUT, Loadout, NO_SET, mixed};
use crate::weapons::battlepass::{AUREATE_ZENITH, AUTUMNTRACE};
use crate::weapons::broadblade::{THUNDERFLARE_DOMINION, VERDANT_SUMMIT};
use crate::weapons::standard::{LUSTROUS_RAZOR, RADIANCE_CLEAVER};

presses!(
    1306,
    tag(-289289487): Need::Least(Forte1, 650.0),
    tag(957049007): Need::Least(Forte2, 5000.0),
    tag(-1274378597): Need::Least(Forte3, 2.0),
    buff(1306004021): always,
    buff(1306004023): always,
    tag(1519720150): never,
);

static SPINSLASH_WINDOW: Effect = Effect {
    name: "Augusta: Thunderoar: Spinslash Window",
    rows: rows(&[buff(1306006100), buff(1306006101)]),
    lost_at_cast: Trigger::Action(&[&SPINSLASH]),
    ..BUFF
};
static LEAP_WINDOW: Effect = Effect {
    name: "Augusta: Undying Sunlight: Leap Window",
    rows: rows(&[buff(1306006300), buff(1306006310)]),
    ..BUFF
};
static PLUNGE_WINDOW: Effect = Effect {
    name: "Augusta: Undying Sunlight: Plunge Window",
    rows: rows(&[buff(1306006400), buff(1306006410)]),
    lost_at_cast: Trigger::Action(&[&UNDYING_SUNLIGHT_PLUNGE]),
    ..BUFF
};

const OPENS_SPINSLASH: Effect = Effect { at_cast: &[Change { gives: &[own(&SPINSLASH_WINDOW)], ..CHANGE }], ..BUFF };
static BACKSTEP_HA: Action = Action { effect: OPENS_SPINSLASH, ..presses::BACKSTEP_HA };
static BACKSTEP_DC: Action = Action { effect: OPENS_SPINSLASH, ..presses::BACKSTEP_DC };
const SPINSLASH_S6_PLAY: Play = play(M1306, "1306211 AM_Attack_SpeedDrive 47a2fb5d");
const SPINSLASH_HITS: &[Hit] = SPINSLASH_S6_PLAY.hits;
static SPINSLASH_WITH_S6: Action = Action {
    plays: &[Play { hits: &[SPINSLASH_HITS[0], SPINSLASH_HITS[2], SPINSLASH_HITS[4]], ..SPINSLASH_S6_PLAY }],
    ..presses::SPINSLASH_WITH_S6
};
static SPINSLASH_RESOLVER: Action = Action {
    name: named("Spinslash Resolver"),
    resolve: Some(|f, _| Some(if f.is_held(&S6) { &SPINSLASH_WITH_S6_OTHERWISE } else { &SPINSLASH_OTHERWISE })),
    ..ACTION
};
const UPPERCUT_S6_PLAY: Play = play(M1306, "1306311 AM_RiseKick_Zero 47a2fb5d");
static UPPERCUT_WITH_S6: Action =
    Action { plays: &[UPPERCUT_S6_PLAY.first_hits(2)], end_position: Grounded, ..presses::UPPERCUT_WITH_S6 };
static UPPERCUT: Action = Action { end_position: Grounded, ..presses::UPPERCUT };
static UPPERCUT_RESOLVER: Action = Action {
    name: named("Uppercut Resolver"),
    resolve: Some(|f, _| Some(if f.is_held(&S6) { &UPPERCUT_WITH_S6_JUMP } else { &UPPERCUT_JUMP })),
    ..ACTION
};

static WARRIORS_BLADE: Action = Action { casts: &[(Forte2, 500.0)], ..presses::WARRIORS_BLADE };
const OPENS_LEAP: Effect = Effect { at_cast: &[Change { gives: &[own(&LEAP_WINDOW)], ..CHANGE }], ..BUFF };
static STRIKE_SKILL: Action = Action { effect: OPENS_LEAP, ..presses::STRIKE_SKILL };
static STRIKE_DC: Action = Action { effect: OPENS_LEAP, end_position: Midair, ..presses::STRIKE_DC };
static LEAP: Action = Action {
    effect: Effect {
        at_cast: &[Change { takes: &[own(&LEAP_WINDOW)], gives: &[own(&PLUNGE_WINDOW)], ..CHANGE }],
        ..BUFF
    },
    ..presses::LEAP
};
static LEAP_SKILL: Action = Action {
    cast_position: Midair,
    holds: &[&LEAP_WINDOW],
    needs: &[Need::Least(Forte2, 5000.0)],
    ..on_input(&LEAP, Input::Skill)
};
static LEAP_HOLD: Action = Action {
    cast_position: Midair,
    holds: &[&LEAP_WINDOW],
    needs: &[Need::Least(Forte2, 5000.0)],
    input_priority: 1,
    hold: 17,
    ..on_input(&LEAP, Input::BasicHold)
};
static UNDYING_SUNLIGHT_PLUNGE: Action = Action {
    bullets: &[Bullet { at: At::Hit(2), gives: &[(Forte3, 1.0)], ..BULLET }],
    ..presses::UNDYING_SUNLIGHT_PLUNGE
};

const SUN_STAGES: [Play; 10] = [
    play(M1306, "1306610 AM_SpAttack01"),
    play(M1306, "1306620 AM_SpAttack02"),
    play(M1306, "1306630 AM_SpAttack03"),
    play(M1306, "1306640 AM_SpAttack04"),
    play(M1306, "1306650 AM_SpAttack05"),
    play(M1306, "1306660 AM_SpAttack06"),
    play(M1306, "1306670 AM_SpAttack07"),
    play(M1306, "1306680 AM_SpAttack08"),
    play(M1306, "1306690 AM_SpAttack09"),
    play(M1306, "1306699 AM_SpAttack_Omni"),
];
// Each stage opens the next as its window does, from the event on 92.
const fn sun_opens(stage: usize) -> i32 {
    if stage == 0 { 92 } else { sun_opens(stage - 1) + SUN_STAGES[stage - 1].chain_frame.unwrap() }
}
const fn sun(stage: usize) -> Play {
    SUN_STAGES[stage].later(sun_opens(stage))
}
const SUN_END: i32 = sun_opens(9) + SUN_STAGES[9].end_skill;
static SUBLIME_IS_THE_SUN: Action = Action {
    name: named("Sublime is the Sun"),
    plays: &[
        play(M1306, "1306600 AM_Trigger_Attack").later(0),
        sun(0),
        sun(1),
        sun(2),
        sun(3),
        sun(4),
        sun(5),
        sun(6),
        sun(7),
        sun(8),
        sun(9),
    ],
    blocks: Blocks { swap: Some(SUN_END), jump: Some(SUN_END), ..BLOCKS },
    timestop: Some((0, SUN_END)),
    motion_stop: Some((0, SUN_END)),
    casts: &[(Forte3, -2.0)],
    bullets: &[Bullet { at: At::Hit(10), on_hit: Some(Fight::send_others_off), ..BULLET }],
    effect: Effect { at_cast: &[Change { gives: &[team(&RULERS_REALM)], ..CHANGE }], ..BUFF },
    ..presses::SUBLIME_IS_THE_SUN
};
const THUNDER_RAGE: Action = Action { name: named("Heavy - Thunder Rage").note("S6"), node: Node::Normal, ..ACTION };
const SPINSLASH_RAGE_PLAY: Play = Play { hits: &[SPINSLASH_HITS[1], SPINSLASH_HITS[3]], ..SPINSLASH_S6_PLAY };
static SPINSLASH_RAGE: Action = Action { plays: &[SPINSLASH_RAGE_PLAY.apart()], ..THUNDER_RAGE };
const UPPERCUT_RAGE_PLAY: Play =
    Play { hits: &[UPPERCUT_S6_PLAY.hits[2], UPPERCUT_S6_PLAY.hits[3]], ..UPPERCUT_S6_PLAY };
static UPPERCUT_RAGE: Action = Action { plays: &[UPPERCUT_RAGE_PLAY.apart()], ..THUNDER_RAGE };
static BATTLESONG: Action = Action {
    name: named("Battlesong of the Unyielding"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&AUGUSTA_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};

static CROWN_OF_WILLS: Effect = Effect {
    name: "Augusta: Crown of Wills",
    rows: rows(&[buff(1306008001), buff(1306008002), buff(1306008003)]),
    max_stacks: 4,
    stats: &[B1306.line(1306008001)],
    per_stack: true,
    pays: &[
        Pay { when: Trigger::Held(&S1), stats: &[B1306.line(1306008002)], per_stack: true, by: Some(&S1) },
        Pay { when: Trigger::Held(&S2), stats: &[B1306.line(1306008003)], per_stack: true, by: Some(&S2) },
    ],
    lost_at_end: Trigger::Action(&[&SUBLIME_IS_THE_SUN]),
    ..BUFF
};
fn gain_crown(f: &mut Fight, n: i32) {
    let max = if f.is_held(&S6) {
        4
    } else if f.is_held(&S1) {
        2
    } else {
        1
    };
    let room = max - f.stacks_of(&CROWN_OF_WILLS);
    if room > 0 {
        f.apply(&CROWN_OF_WILLS, n.min(room));
    }
}
static RULERS_REALM: Effect = Effect {
    name: "Augusta: Ruler's Realm",
    rows: rows(&[buff(1306000113), buff(1306003034), passive(1306003034)]),
    duration: B1306.lasts(1306000113),
    on_cast: Some(|f| {
        if f.press.input == Input::Intro {
            gain_shield(f);
        }
    }),
    ..BUFF
};
static AUGUSTA_OUTRO: Effect = Effect { name: "Augusta: Outro", ..B1306.buff(1306004030) };

static INHERENT_1: Effect = Effect {
    name: "Inherent: Glory's Favor",
    rows: rows(&[buff(1306003020)]),
    on_hit: Some(|f| {
        if deals(f) {
            gain_shield(f);
        }
    }),
    ..PIECE
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Blazing Valor",
    rows: rows(&[buff(1306003024), buff(1306003025)]),
    on_start: Some(|f| {
        f.set_forte(3, f.forte(3) + 1.0);
        gain_crown(f, 4);
    }),
    ..PIECE
};

static S1: Effect = Effect {
    name: "Augusta S1: Stained in Scorched Earth",
    rows: rows(&[buff(1306008010), buff(1306008012)]),
    on_cast: Some(|f| {
        if f.runs(&STRIDE_OF_GOLDENFLARE) {
            gain_crown(f, 1);
        }
    }),
    ..PIECE
};
const CRIT_PAST_100: Convert =
    Convert { from: CritRate, over: 100.0, per: 2.0, to: (CritDmg, ANY), late: true, ..CONVERT };
static S2: Effect = Effect {
    name: "Augusta S2: Cleansed in Crimson War",
    rows: rows(&[buff(1306008020)]),
    converts: &[Convert { most: 100.0, ..CRIT_PAST_100 }],
    ..PIECE
};
static S3: Effect = Effect {
    name: "Augusta S3: Forged in Rot and Ruin",
    rows: rows(&[sequence(3)]),
    stats: &[B1306.line(sequence(3))],
    when: Trigger::Action(&[
        &BACKSTEP_HA,
        &BACKSTEP_DC,
        &SPINSLASH,
        &UPPERCUT,
        &UNDYING_SUNLIGHT_PLUNGE,
        &SUBLIME_IS_THE_SUN,
    ]),
    ..PIECE
};
static ASCENT: Effect = Effect { name: "Augusta S4: Ascent in Sun and Glory", ..B1306.buff(1306008041) };
static S4: Effect = Effect {
    name: "Augusta S4: Ascent in Sun and Glory",
    rows: rows(&[buff(1306008040)]),
    at_cast: &[Change { when: Trigger::Action(&[&STRIDE_OF_GOLDENFLARE]), gives: &[team(&ASCENT)], ..CHANGE }],
    ..PIECE
};
static S5: Effect = Effect { name: "Augusta S5: Unshaken in Wrathful Tides", ..PIECE };
static S6_CROWN_COOLDOWN: Effect =
    Effect { rows: rows(&[buff(1306008061)]), duration: B1306.cooldown(1306008061), ..BUFF };
static S6: Effect = Effect {
    name: "Augusta S6: Engraved in Radiant Light",
    rows: rows(&[buff(1306008060), buff(1306008061)]),
    on_cast: Some(|f| {
        if f.runs_any(&[&SPINSLASH, &UPPERCUT]) {
            if !f.is_held(&S6_CROWN_COOLDOWN) {
                f.apply(&S6_CROWN_COOLDOWN, 1);
                gain_crown(f, 2);
            }
            f.queue(if f.runs(&SPINSLASH) { &SPINSLASH_RAGE } else { &UPPERCUT_RAGE });
        }
    }),
    converts: &[Convert { over: 150.0, most: 50.0, ..CRIT_PAST_100 }],
    ..PIECE
};

pub static AUGUSTA_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Augusta",
        every_cast: Some(|f| {
            if f.casting(Cast::Outro) && f.stacks_on(f.active, &AUGUSTA_OUTRO) > 0 {
                f.set_forte(3, f.forte(3) + 1.0);
                gain_crown(f, 1);
            }
        }),
        on_cast: Some(|f| {
            if let Some(last) = f.me().last_press
                && f.press.cast.is_dodge()
                && (f.after(&BACKSTEP_HA)
                    || f.after(&BACKSTEP_DC)
                    || f.after(&STRIKE_DC)
                    || f.after(&STRIKE_SKILL)
                    || f.after(&LEAP))
            {
                f.chain_as(last);
            }
        }),
        ..PIECE
    },
    max_forte: Some([650.0, 5000.0, 2.0]),
    ..resonator!(1306, "Augusta")
};

pub static AUGUSTA: Loadout = Loadout {
    id: 13061,
    resonator: &AUGUSTA_RESONATOR,
    weapons: &[
        &THUNDERFLARE_DOMINION,
        &RADIANCE_CLEAVER,
        &LUSTROUS_RAZOR,
        &VERDANT_SUMMIT,
        &AUTUMNTRACE,
        &AUREATE_ZENITH,
    ],
    sets: &[mixed(&FALSE_SOVEREIGN_MAINSLOT, [(&COV, 3), (&VOID_THUNDER, 2), NO_SET])],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Electro3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::Heavy, Sub::AtkPct, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Heavy, Sub::AtkPct, Sub::FlatAtk, Sub::Skill, Sub::Basic])
    },
    rotations: |_| {
        vec![rotation![
            STRIDE_OF_GOLDENFLARE,
            BACKSTEP_HA,
            SPINSLASH_RESOLVER,
            WARRIORS_BLADE,
            BACKSTEP_HA,
            SPINSLASH_RESOLVER,
            STEELCLASH_HA,
            SWORD_OF_ETERNAL_OATH,
            STEELCLASH_HA,
            STRIKE_SKILL,
            LEAP_OTHERWISE,
            UNDYING_SUNLIGHT_PLUNGE_AFTER_LEAP,
            SUBLIME_IS_THE_SUN,
            UPPERCUT_RESOLVER,
            FALSE_SOVEREIGN.insta(),
            BATTLESONG,
        ]]
    },
    ..LOADOUT
};
