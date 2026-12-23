use crate::echoes::jinzhou::VOID_THUNDER;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::septimont::{COV, FALSE_SOVEREIGN, FALSE_SOVEREIGN_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, NO_SET, mixed};
use crate::weapons::battlepass::{AUREATE_ZENITH, AUTUMNTRACE};
use crate::weapons::broadblade::{THUNDERFLARE_DOMINION, VERDANT_SUMMIT};
use crate::weapons::standard::{LUSTROUS_RAZOR, RADIANCE_CLEAVER};

const AUGUSTA_ACTION: Action = Action { element: ELECTRO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: 1, ..AUGUSTA_ACTION };

static SPINSLASH_WINDOW: Gear = Gear { name: "Augusta: Thunderoar: Spinslash Window", ..BUFF };
static LEAP_WINDOW: Gear = Gear { name: "Augusta: Undying Sunlight: Leap Window", ..BUFF };
static PLUNGE_WINDOW: Gear = Gear { name: "Augusta: Undying Sunlight: Plunge Window", ..BUFF };

static BA1: Action = Action {
    label: "Hunter's Path 1",
    plays: &[play(M1306, "1306001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA1, Input::SwapIn) };
static BA2: Action = Action {
    label: "Hunter's Path 2",
    plays: &[play(M1306, "1306002 AM_Attack02")],
    after: &[&BA1, &HA],
    ..BASIC_ATTACK
};
static BA3: Action =
    Action { label: "Hunter's Path 3", plays: &[play(M1306, "1306003 AM_Attack03")], after: &[&BA2], ..BASIC_ATTACK };
static BA4: Action =
    Action { label: "Hunter's Path 4", plays: &[play(M1306, "1306004 AM_Attack04")], after: &[&BA3], ..BASIC_ATTACK };
static MA: Action = Action {
    label: "Hunter's Path Plunge",
    plays: &[play(M1306, "1306200 AM_AirAttack01_Start"), play(M1306, "1306200 AM_AirAttack01_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action = Action { cast_position: Midair, ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action {
    label: "Hunter's Path 2",
    cast: Cast::DodgeCounter,
    plays: &[play(M1306, "1306002 AM_Attack02")],
    ..AUGUSTA_ACTION
};
static MIDAIR_DC: Action = Action {
    label: "Hunter's Path (Mid-Air)",
    cast: Cast::DodgeCounter,
    plays: &[play(M1306, "1306730 AM_AirAttack01_Start"), play(M1306, "1306730 AM_AirAttack01_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..AUGUSTA_ACTION
};
static HA: Action = Action {
    label: "Hunter's Path",
    cast: Cast::Heavy,
    plays: &[play(M1306, "1306100 AM_Attack_HeavyHack")],
    ..AUGUSTA_ACTION
};

const FULL_PROWESS: Need = Need::Least(Forte1, 650.0);
static BACKSTEP: Action = Action {
    label: "Thunderoar: Backstep",
    cast: Cast::Heavy,
    plays: &[play(M1306, "1306210 AM_Attack_Pull")],
    input_priority: 1,
    needs: &[FULL_PROWESS],
    gear: Gear { at_cast: &[Change { gives: &[own(&SPINSLASH_WINDOW)], ..CHANGE }], ..BUFF },
    ..AUGUSTA_ACTION
};
const SPINSLASH_DEF: Action = Action {
    label: "Thunderoar: Spinslash",
    cast: Cast::Heavy,
    plays: &[play(M1306, "1306211 AM_Attack_SpeedDrive")],
    input_priority: 1,
    after: &[&BACKSTEP],
    holds: &[&SPINSLASH_WINDOW],
    lacks: &[&S6],
    gear: Gear { at_cast: &[Change { takes: &[own(&SPINSLASH_WINDOW)], ..CHANGE }], ..BUFF },
    ..AUGUSTA_ACTION
};
static SPINSLASH: Action = SPINSLASH_DEF;
const SPINSLASH_S6_PLAY: Play = play(M1306, "1306211 AM_Attack_SpeedDrive 47a2fb5d");
const SPINSLASH_HITS: &[Hit] = SPINSLASH_S6_PLAY.hits;
static SPINSLASH_S6: Action = Action {
    label: "Thunderoar: Spinslash (S6)",
    plays: &[Play { hits: &[SPINSLASH_HITS[0], SPINSLASH_HITS[2], SPINSLASH_HITS[4]], ..SPINSLASH_S6_PLAY }],
    holds: &[&SPINSLASH_WINDOW, &S6],
    lacks: &[],
    form_of: Some(&SPINSLASH),
    ..SPINSLASH_DEF
};
static SPINSLASH_RESOLVER: Action = Action {
    label: "Spinslash Resolver",
    resolve: Some(|f, _| Some(if f.is_held(&S6) { &SPINSLASH_S6 } else { &SPINSLASH })),
    ..ACTION
};
const UPPERCUT_DEF: Action = Action {
    label: "Thunderoar: Uppercut",
    cast: Cast::Heavy,
    plays: &[play(M1306, "1306311 AM_RiseKick_Zero")],
    input: Input::Jump,
    needs: &[FULL_PROWESS],
    lacks: &[&S6],
    ..AUGUSTA_ACTION
};
static UPPERCUT: Action = UPPERCUT_DEF;
const UPPERCUT_S6_PLAY: Play = play(M1306, "1306311 AM_RiseKick_Zero 47a2fb5d");
static UPPERCUT_S6: Action = Action {
    label: "Thunderoar: Uppercut (S6)",
    plays: &[UPPERCUT_S6_PLAY.first_hits(2)],
    holds: &[&S6],
    lacks: &[],
    form_of: Some(&UPPERCUT),
    ..UPPERCUT_DEF
};
static UPPERCUT_RESOLVER: Action = Action {
    label: "Uppercut Resolver",
    resolve: Some(|f, _| Some(if f.is_held(&S6) { &UPPERCUT_S6 } else { &UPPERCUT })),
    ..ACTION
};
static UPPERCUT_AFTER_HEAVY: Action = Action {
    input_priority: 2,
    after: &[&HA],
    needs: &[FULL_PROWESS],
    lacks: &[&S6],
    ..on_input(&UPPERCUT, Input::Basic)
};
static UPPERCUT_AFTER_SKILL: Action = Action {
    input_priority: 1,
    after: &[&WARRIORS_BLADE],
    needs: &[FULL_PROWESS, Need::Most(Forte2, 4999.0)],
    lacks: &[&S6],
    ..on_input(&UPPERCUT, Input::Skill)
};
static UPPERCUT_AFTER_HEAVY_S6: Action = Action {
    input_priority: 2,
    after: &[&HA],
    needs: &[FULL_PROWESS],
    holds: &[&S6],
    ..on_input(&UPPERCUT_S6, Input::Basic)
};
static UPPERCUT_AFTER_SKILL_S6: Action = Action {
    input_priority: 1,
    after: &[&WARRIORS_BLADE],
    needs: &[FULL_PROWESS, Need::Most(Forte2, 4999.0)],
    holds: &[&S6],
    ..on_input(&UPPERCUT_S6, Input::Skill)
};

static WARRIORS_BLADE: Action = Action {
    label: "Warrior's Blade",
    cast: Cast::Skill,
    plays: &[play(M1306, "1306300 AM_Skill_JumpHack")],
    end_position: Grounded,
    casts: &[(Forte2, 500.0)],
    ..AUGUSTA_ACTION
};
const UNDYING_SUNLIGHT: Action = Action { cast: Cast::Skill, node: Node::Forte, input_priority: 2, ..AUGUSTA_ACTION };
static STRIKE: Action = Action {
    label: "Undying Sunlight: Strike",
    plays: &[play(M1306, "1306400 AM_Skill_Strike")],
    end_position: Midair,
    input_priority: 1,
    needs: &[Need::Least(Forte2, 5000.0)],
    gear: Gear { at_cast: &[Change { gives: &[own(&LEAP_WINDOW)], ..CHANGE }], ..BUFF },
    ..UNDYING_SUNLIGHT
};
static LEAP: Action = Action {
    label: "Undying Sunlight: Leap",
    plays: &[play(M1306, "1306411 AM_Skill_Strike_Rise")],
    after: &[&STRIKE],
    cast_position: Midair,
    holds: &[&LEAP_WINDOW],
    gear: Gear { at_cast: &[Change { takes: &[own(&LEAP_WINDOW)], gives: &[own(&PLUNGE_WINDOW)], ..CHANGE }], ..BUFF },
    ..UNDYING_SUNLIGHT
};
static PLUNGE: Action = Action {
    label: "Undying Sunlight: Plunge",
    plays: &[play(M1306, "1306420 AM_AirAttack01_Sp_Start"), play(M1306, "1306420 AM_AirAttack01_Sp_End midair")],
    after: &[&LEAP],
    cast_position: Midair,
    holds: &[&PLUNGE_WINDOW],
    end_position: Grounded,
    bullets: &[Bullet { at: At::Hit(2), gives: &[(Forte3, 1.0)], ..BULLET }],
    gear: Gear { at_cast: &[Change { takes: &[own(&PLUNGE_WINDOW)], ..CHANGE }], ..BUFF },
    ..UNDYING_SUNLIGHT
};

static ETERNAL_OATH: Action = Action {
    label: "Sword of Eternal Oath",
    cast: Cast::Liberation,
    plays: &[play(M1306, "1306500 AM_Attack_SpSkill")],
    ..AUGUSTA_ACTION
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
    label: "Sublime is the Sun",
    cast: Cast::Liberation,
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
    input: Input::LiberationHold,
    needs: &[Need::Least(Forte3, 2.0)],
    timestop: Some((0, SUN_END)),
    motion_stop: Some((0, SUN_END)),
    casts: &[(Forte3, -2.0)],
    bullets: &[Bullet { at: At::Hit(10), on_hit: Some(Fight::send_others_off), ..BULLET }],
    gear: Gear { at_cast: &[Change { gives: &[team(&RULERS_REALM)], ..CHANGE }], ..BUFF },
    ..AUGUSTA_ACTION
};
const THUNDER_RAGE: Action = Action { label: "Heavy - Thunder Rage (S6)", node: Node::Forte, ..AUGUSTA_ACTION };
const SPINSLASH_RAGE_PLAY: Play = Play { hits: &[SPINSLASH_HITS[1], SPINSLASH_HITS[3]], ..SPINSLASH_S6_PLAY };
static SPINSLASH_RAGE: Action = Action { plays: &[SPINSLASH_RAGE_PLAY.apart()], ..THUNDER_RAGE };
const UPPERCUT_RAGE_PLAY: Play =
    Play { hits: &[UPPERCUT_S6_PLAY.hits[2], UPPERCUT_S6_PLAY.hits[3]], ..UPPERCUT_S6_PLAY };
static UPPERCUT_RAGE: Action = Action { plays: &[UPPERCUT_RAGE_PLAY.apart()], ..THUNDER_RAGE };
static STRIDE_OF_GOLDENFLARE: Action = Action {
    label: "Stride of Goldenflare",
    cast: Cast::Intro,
    plays: &[play(M1306, "1306800 AM_SkillQTE")],
    ..AUGUSTA_ACTION
};
static BATTLESONG: Action = Action {
    label: "Battlesong of the Unyielding",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[qte(&AUGUSTA_OUTRO)], ..CHANGE }], ..BUFF },
    ..AUGUSTA_ACTION
};

static CROWN_OF_WILLS: Gear = Gear {
    name: "Augusta: Crown of Wills",
    max_stacks: 4,
    stats: &[(DmgBonus, 15.0, ELECTRO)],
    per_stack: true,
    pays: &[
        Pay { when: Trigger::Held(&S1), stats: &[(CritDmg, 15.0, ANY)], per_stack: true, by: Some(&S1) },
        Pay { when: Trigger::Held(&S2), stats: &[(CritRate, 20.0, ANY)], per_stack: true, by: Some(&S2) },
    ],
    lost_after: Trigger::Action(&[&SUBLIME_IS_THE_SUN]),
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
static RULERS_REALM: Gear = Gear {
    name: "Augusta: Ruler's Realm",
    duration: Duration::Frames(60 * 30),
    on_cast: Some(|f| {
        if f.press.input == Input::Intro {
            gain_shield(f);
        }
    }),
    ..BUFF
};
static AUGUSTA_OUTRO: Gear = Gear {
    name: "Augusta: Outro",
    duration: Duration::Frames(60 * 14),
    lost_on_swap: true,
    stats: &[(Amp, 15.0, ANY)],
    ..BUFF
};

static INHERENT_1: Gear = Gear {
    name: "Inherent: Glory's Favor",
    on_hit: Some(|f| {
        if f.runs_any(&[
            &BA1,
            &BA2,
            &BA3,
            &BA4,
            &MA,
            &DC,
            &MIDAIR_DC,
            &HA,
            &BACKSTEP,
            &SPINSLASH,
            &UPPERCUT,
            &WARRIORS_BLADE,
            &STRIKE,
            &LEAP,
            &PLUNGE,
            &ETERNAL_OATH,
            &SUBLIME_IS_THE_SUN,
            &STRIDE_OF_GOLDENFLARE,
        ]) {
            gain_shield(f);
        }
    }),
    ..PIECE
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Blazing Valor",
    on_start: Some(|f| {
        f.set_forte(3, f.forte(3) + 1.0);
        gain_crown(f, 4);
    }),
    ..PIECE
};

static S1: Gear = Gear {
    name: "Augusta S1: Stained in Scorched Earth",
    on_cast: Some(|f| {
        if f.runs(&STRIDE_OF_GOLDENFLARE) {
            gain_crown(f, 1);
        }
    }),
    ..PIECE
};
const CRIT_PAST_100: Convert =
    Convert { from: CritRate, over: 100.0, per: 2.0, to: (CritDmg, ANY), late: true, ..CONVERT };
static S2: Gear = Gear {
    name: "Augusta S2: Cleansed in Crimson War",
    converts: &[Convert { most: 100.0, ..CRIT_PAST_100 }],
    ..PIECE
};
static S3: Gear = Gear {
    name: "Augusta S3: Forged in Rot and Ruin",
    stats: &[(MulMv, 25.0, ANY)],
    when: Trigger::Action(&[&BACKSTEP, &SPINSLASH, &UPPERCUT, &PLUNGE, &SUBLIME_IS_THE_SUN]),
    ..PIECE
};
static ASCENT: Gear = Gear {
    name: "Augusta S4: Ascent in Sun and Glory",
    duration: Duration::Frames(60 * 30),
    stats: &[(BonusAtk, 20.0, ANY)],
    ..BUFF
};
static S4: Gear = Gear {
    name: "Augusta S4: Ascent in Sun and Glory",
    grants: &[Change { when: Trigger::Action(&[&STRIDE_OF_GOLDENFLARE]), gives: &[team(&ASCENT)], ..CHANGE }],
    ..PIECE
};
static S5: Gear = Gear { name: "Augusta S5: Unshaken in Wrathful Tides", ..PIECE };
static S6_CROWN_COOLDOWN: Gear = Gear { duration: Duration::Frames(60), ..BUFF };
static S6: Gear = Gear {
    name: "Augusta S6: Engraved in Radiant Light",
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
    id: 1306,
    name: "Augusta",
    gear: Gear {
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
                && (f.after(&BACKSTEP) || f.after(&STRIKE) || f.after(&LEAP))
            {
                f.chain_as(last);
            }
        }),
        ..PIECE
    },
    inherents: [&INHERENT_1, &INHERENT_2],
    max_forte: Some([650.0, 5000.0, 2.0]),
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &BA4,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &MIDAIR_DC,
        &HA,
        &BACKSTEP,
        &SPINSLASH,
        &SPINSLASH_S6,
        &UPPERCUT,
        &UPPERCUT_S6,
        &UPPERCUT_AFTER_HEAVY,
        &UPPERCUT_AFTER_HEAVY_S6,
        &UPPERCUT_AFTER_SKILL,
        &UPPERCUT_AFTER_SKILL_S6,
        &WARRIORS_BLADE,
        &STRIKE,
        &LEAP,
        &PLUNGE,
        &ETERNAL_OATH,
        &SUBLIME_IS_THE_SUN,
        &STRIDE_OF_GOLDENFLARE,
        &BATTLESONG,
    ],
    ..RESONATOR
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
            BACKSTEP,
            SPINSLASH_RESOLVER,
            WARRIORS_BLADE,
            BACKSTEP,
            SPINSLASH_RESOLVER,
            HA,
            ETERNAL_OATH,
            HA,
            STRIKE,
            LEAP,
            PLUNGE,
            SUBLIME_IS_THE_SUN,
            UPPERCUT_RESOLVER,
            FALSE_SOVEREIGN.insta(),
            BATTLESONG,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
