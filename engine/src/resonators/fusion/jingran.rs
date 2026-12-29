use crate::buffs;
use crate::buffs::B1212;
use crate::cooldowns::P1212;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::{LAMP, MYRIAD_SNARE, MYRIAD_SNARE_MAINSLOT};
use crate::echoes::septimont::COV;
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, NO_SET, five, mixed};
use crate::weapons::battlepass::{AUREATE_ZENITH, AUTUMNTRACE};
use crate::weapons::broadblade::{JINGRAN_SIG, THUNDERFLARE_DOMINION, VERDANT_SUMMIT};
use crate::weapons::standard::{LUSTROUS_RAZOR, RADIANCE_CLEAVER};

const YANG: Action = Action { holds: &[&YANG_FONT], ..ACTION };
const YIN: Action = Action { holds: &[&YIN_VESSEL], ..ACTION };
const YANG_BASIC: Action = Action { input_priority: 1, ..YANG };
const YIN_BASIC: Action = Action { input_priority: 2, ..YIN };

static YANG_FONT: Effect =
    Effect { name: "Jingran: Yang Font", rows: rows(&[buff(1212000001)]), lost_with_it: &[&YANG_CLEANSE], ..BUFF };
static YIN_VESSEL: Effect = Effect {
    name: "Jingran: Yin Vessel",
    rows: rows(&[buff(1212000002), buff(1212000003)]),
    lost_with_it: &[&YIN_CLEANSE],
    ..BUFF
};
static YANG_CLEANSE: Effect = Effect {
    name: "Jingran: Cleanse of Impurity (Yang)",
    rows: rows(&[buff(1212000005), buff(1212000009)]),
    duration: B1212.lasts(1212000005),
    lost_at_cast: Trigger::Action(&[&AFTERLIFES_GUIDE]),
    lost_on_swap: true,
    ..BUFF
};
static YIN_CLEANSE: Effect = Effect {
    name: "Jingran: Cleanse of Impurity (Yin)",
    rows: rows(&[buff(1212000006), buff(1212000010)]),
    duration: B1212.lasts(1212000006),
    lost_at_cast: Trigger::Action(&[&NETHERWORLD_TRAVERSE]),
    lost_on_swap: true,
    ..BUFF
};

static BA1: Action = Action {
    label: "Devil's Bane 1",
    plays: &[play(M1212, "12120101 AM_Attack_G_01")],
    cast_position: Grounded,
    input_priority: 0,
    ..YANG_BASIC
};
static BA2: Action = Action {
    label: "Devil's Bane 2",
    plays: &[play(M1212, "12120102 AM_Attack_G_02")],
    input_priority: 2,
    after: &[&BA1, &MA, &SHADOW_STEP, &AFTERLIFES_GUIDE, &SOUL_RAID, &QUESTION_THE_TOMBS, &TUNE_BREAK],
    ..YANG_BASIC
};
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, holds: &[&YANG_FONT], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action =
    Action { label: "Devil's Bane 3", plays: &[play(M1212, "12120103 AM_Attack_G_03")], after: &[&BA2], ..YANG_BASIC };
static BA4: Action = Action {
    label: "Devil's Bane 4",
    plays: &[play(M1212, "12120104 AM_Attack_G_04")],
    after: &[&BA3, &LIGHT_WATCH],
    ..YANG_BASIC
};
static MA: Action = Action {
    label: "Edge of Life and Death Plunge",
    plays: &[play(M1212, "12120501 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    ..ACTION
};
static DRINK_SOUL1: Action = Action {
    label: "Drink Soul 1",
    plays: &[play(M1212, "12120201 AM_Attack_N_01")],
    cast_position: Grounded,
    input_priority: 1,
    ..YIN_BASIC
};
static DRINK_SOUL2: Action = Action {
    label: "Drink Soul 2",
    plays: &[play(M1212, "12120202 AM_Attack_N_02")],
    after: &[
        &DRINK_SOUL1,
        &MA,
        &SHADOW_STEP,
        &NETHERWORLD_TRAVERSE,
        &STARDOME_MEANDER,
        &QUESTION_THE_TOMBS,
        &TUNE_BREAK,
    ],
    ..YIN_BASIC
};
static DRINK_SOUL2_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&YIN_VESSEL], ..on_input(&DRINK_SOUL2, Input::SwapIn) };
static DRINK_SOUL3: Action = Action {
    label: "Drink Soul 3",
    plays: &[play(M1212, "12120203 AM_Attack_N_03")],
    after: &[&DRINK_SOUL2],
    ..YIN_BASIC
};
static DRINK_SOUL4: Action = Action {
    label: "Drink Soul 4",
    plays: &[play(M1212, "12120204 AM_Attack_N_04")],
    after: &[&DRINK_SOUL3, &NETHER_DIVE],
    ..YIN_BASIC
};
static LIGHT_WATCH: Action =
    Action { label: "Light Watch", plays: &[play(M1212, "12120105 AM_Attack_G_03_Child")], ..YANG };
static NETHER_DIVE: Action =
    Action { label: "Nether Dive", plays: &[play(M1212, "12120205 AM_Attack_N_03_Child")], input_priority: 11, ..YIN };
static SHADOW_STEP: Action = Action {
    label: "Shadow Step",
    element: FUSION,
    kind: BASIC,
    scaling: Scaling::Fixed,
    plays: &[play(M1212, "12120901 AM_Move_F_G")],
    bullets: &[
        Bullet { at: At::Frame(4), mv: Some(3000.0), ..BULLET },
        Bullet { at: At::Frame(16), mv: Some(2500.0), ..BULLET },
    ],
    cast_position: Grounded,
    lacks: GROUND.lacks,
    effect: GROUND.effect,
    ..ACTION
};

const RISING_SKILL: Action =
    Action { plays: &[play(M1212, "12120301 AM_Skill_G_01")], cast_position: Grounded, end_position: Midair, ..ACTION };
const FALLING_SKILL: Action = Action { input_priority: 1, cast_position: Midair, end_position: Grounded, ..ACTION };
static SCORCHING_YANG: Action = Action {
    label: "Scorching Yang",
    holds: &[&YANG_FONT],
    effect: Effect { at_cast: &[Change { gives: &[own(&YANG_CLEANSE)], ..CHANGE }], ..BUFF },
    ..RISING_SKILL
};
static AFTERLIFES_GUIDE: Action = Action {
    label: "Afterlife's Guide",
    plays: &[play(M1212, "12120401 AM_Skill_G_02"), play(M1212, "12120401 AM_Skill_G_02_End midair")],
    holds: &[&YANG_CLEANSE],
    ..FALLING_SKILL
};
static ENCROACHING_YIN: Action = Action {
    label: "Encroaching Yin",
    plays: &[play(M1212, "12120302 AM_Skill_N_01")],
    holds: &[&YIN_VESSEL],
    effect: Effect { at_cast: &[Change { gives: &[own(&YIN_CLEANSE)], ..CHANGE }], ..BUFF },
    ..RISING_SKILL
};
static NETHERWORLD_TRAVERSE: Action = Action {
    label: "Netherworld Traverse",
    plays: &[play(M1212, "12120402 AM_Skill_N_02"), play(M1212, "12120402 AM_Skill_N_02_End midair")],
    holds: &[&YIN_CLEANSE],
    ..FALLING_SKILL
};

static BURIAL_OF_THOUSAND_SOULS: Action = Action {
    label: "Burial of Thousand Souls",
    plays: &[play(M1212, "12120801 AM_Burst01")],
    casts: &[(Forte1, 200.0)],
    ..ACTION
};
const CHIMEI_DEF: Action = Action {
    label: "Liberation - Chimei Wangliang",
    node: Node::Liberation,
    plays: &[play(M1212, "bullet 1212080114").later(33)],
    bullets: &[Bullet { at: At::Hit(1), commit: Some(0), ..BULLET }],
    ..ACTION
};
static CHIMEI_WANGLIANG: Action = CHIMEI_DEF;
static PARADE_CHIMEI_WANGLIANG: Action = Action { field: true, ..CHIMEI_DEF };

static QUESTION_THE_TOMBS: Action = Action {
    label: "Question the Tombs",
    plays: &[play(M1212, "12121001 AM_Skill_Qte_G")],
    effect: Effect {
        on_cast: Some(|f| {
            let shroud = f.team_stacks(&GHOST_SHROUD);
            if shroud > 0 {
                f.revoke_on(f.team(), &GHOST_SHROUD);
                f.apply(&FORTUNE_IN_DISGUISE, shroud);
            }
        }),
        ..BUFF
    },
    ..ACTION
};
static RISING_FORTUNE: Action = Action {
    label: "Rising Fortune and Ebbing Evil",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    plays: &[play(M1212, "damage 1212201001").apart()],
    empties: &[Forte2],
    ..ACTION
};

fn burn_life(f: &mut Fight) {
    let essence = f.forte(2);
    if essence <= 0.0 {
        return;
    }
    f.apply(&FIRE_OF_LIFE, 1);
    let refund = if essence > 2500.0 { 200.0 } else { 0.0 };
    f.gain(&[(Forte1, refund), (Forte2, -2500.0)]);
}
const LAUNCHES_CHIMEI: &[Change] =
    &[Change { when: Trigger::Held(&FIRE_OF_LIFE), plays: &[&CHIMEI_WANGLIANG], ..CHANGE }];
const FORTE_HEAVY: Action = Action {
    node: Node::Forte,
    needs: &[Need::Least(Forte1, 300.0)],
    casts: &[(Forte2, 0.0), (Energy, 0.0)],
    bullets: &[Bullet { at: At::Hit(1), at_hit: LAUNCHES_CHIMEI, ..BULLET }],
    ..ACTION
};
static STARDOME_MEANDER: Action = Action {
    label: "Stardome Meander",
    plays: &[play(M1212, "12120601 AM_Skill_G_SP")],
    holds: &[&YANG_FONT],
    effect: Effect {
        on_cast: Some(burn_life),
        at_end: &[Change { takes: &[own(&YANG_FONT)], gives: &[own(&YIN_VESSEL)], ..CHANGE }],
        ..BUFF
    },
    ..FORTE_HEAVY
};
static SOUL_RAID: Action = Action {
    label: "Soul Raid",
    plays: &[play(M1212, "12120701 AM_Skill_N_SP")],
    holds: &[&YIN_VESSEL],
    effect: Effect {
        on_cast: Some(burn_life),
        at_end: &[Change { takes: &[own(&YIN_VESSEL)], gives: &[own(&YANG_FONT)], ..CHANGE }],
        ..BUFF
    },
    cast_position: Grounded,
    ..FORTE_HEAVY
};
const FORTE_HEAVIES: Trigger = Trigger::Action(&[&STARDOME_MEANDER, &SOUL_RAID]);

// For every 1000 HP, up to 50000.
const fn per_hp(per: f64, to: (Stat, Tag)) -> Convert {
    Convert { from: BaseHp, step: 1000.0, per, most: 50.0 * per, to, ..CONVERT }
}
static NETHER_TO_LIGHT: Effect = Effect {
    name: "Jingran: Nether to Light",
    rows: rows(&[buff(1212900750), buff(1212900752), buff(1212900754)]),
    converts: &[
        Convert { from: BaseDef, per: -1.0, to: (FlatDef, ANY), ..CONVERT },
        per_hp(6.2, (HealingReceived, ANY)),
        per_hp(1.5, (DmgBonus, FUSION)),
    ],
    ..BUFF
};
static YANG_CHANGES_YIN_UNITES: Effect = Effect {
    name: "Jingran: Yang Changes, Yin Unites",
    rows: rows(&[buff(1212900751), buff(1212900707)]),
    converts: &[
        per_hp(36.0, (FlatAtk, ANY)),
        Convert { when: Trigger::Held(&YIN_YANG_EVERFLOW), by: Some(&S3), ..per_hp(14.0, (FlatAtk, ANY)) },
    ],
    ..BUFF
};
// What one of a heavy's hits gains for every 1000 HP past 25000, up to 50000.
const fn fire(heavy: &'static Action, hit: i32, per: f64) -> Convert {
    let when = Trigger::Bullet(heavy, hit);
    Convert { when, from: BaseHp, over: 25000.0, step: 1000.0, per, most: 25.0 * per, to: (AddMv, ANY), ..CONVERT }
}
static FIRE_OF_LIFE: Effect = Effect {
    name: "Jingran: Fire of Life",
    rows: rows(&[buff(1212200021)]),
    converts: &[
        fire(&STARDOME_MEANDER, 0, 217.0),
        fire(&STARDOME_MEANDER, 1, 217.0),
        fire(&STARDOME_MEANDER, 2, 433.0),
        fire(&STARDOME_MEANDER, 3, 1298.0),
        fire(&SOUL_RAID, 0, 148.0),
        fire(&SOUL_RAID, 1, 148.0),
        fire(&SOUL_RAID, 2, 190.0),
        fire(&SOUL_RAID, 3, 190.0),
        fire(&SOUL_RAID, 4, 190.0),
        fire(&SOUL_RAID, 5, 1244.0),
    ],
    lost_at_end: FORTE_HEAVIES,
    ..BUFF
};

static GHOST_SHROUD: Effect =
    Effect { name: "Jingran: Ghost Shroud", rows: rows(&[buff(1212900800)]), max_stacks: 50, ..BUFF };
static EARTH_CHARM: Effect =
    Effect { name: "Jingran: Earth Charm", rows: rows(&[buff(1212900702)]), duration: B1212.lasts(1212900702), ..BUFF };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Hark the Dust",
    rows: rows(&[buff(1212900701)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&QUESTION_THE_TOMBS, &SCORCHING_YANG, &ENCROACHING_YIN]),
        gives: &[own(&EARTH_CHARM)],
        ..CHANGE
    }],
    ..PIECE
};
static FORTUNE_IN_DISGUISE: Effect = Effect {
    name: "Jingran: Fortune in Disguise",
    rows: rows(&[buff(1212900806)]),
    max_stacks: 50,
    duration: B1212.lasts(1212900806),
    lost_on_swap: true,
    converts: &[Convert { each: Some(&FORTUNE_IN_DISGUISE), ..per_hp(0.05, (DmgBonus, FUSION)) }],
    ..BUFF
};
static FIXATION: Effect =
    Effect { name: "Jingran: Fixation", rows: rows(&[buff(1212900803), buff(1212900801)]), ..BUFF };
static VESTIGE_COOLDOWN: Effect =
    Effect { rows: rows(&[passive(1212900820)]), duration: Duration::Time(P1212.cooldown(1212900820)), ..BUFF };
static VESTIGE: Effect = Effect {
    rows: rows(&[buff(1212900820), buff(1212900821)]),
    on_cast: Some(leave_vestige),
    every_hit: Some(leave_vestige),
    ..BUFF
};
fn leave_vestige(f: &mut Fight) {
    let team = f.team();
    if f.active == f.member_of(&JINGRAN_RESONATOR) || f.applied(&SHIELD) == 0 || f.team_stacks(&VESTIGE_COOLDOWN) > 0 {
        return;
    }
    f.apply_on(team, &VESTIGE_COOLDOWN, 1);
    f.apply_on(team, &GHOST_SHROUD, 2);
    if f.team_stacks(&FIXATION) > 0 {
        f.revoke_on(team, &FIXATION);
        f.apply_on(team, &GHOST_SHROUD, 15);
    }
}
static INHERENT_2: Effect = Effect {
    name: "Inherent: Trace the Vestige",
    rows: rows(&[buff(1212900102), buff(1212900104), buff(1212900814)]),
    at_start: &[Change { gives: &[team(&VESTIGE), team(&FIXATION), team(&GHOST_SHROUD).n(25)], ..CHANGE }],
    at_cast: &[Change { when: Trigger::Action(&[&RISING_FORTUNE]), gives: &[team(&FIXATION)], ..CHANGE }],
    ..PIECE
};

const ON_LIBERATION: Trigger = Trigger::Action(&[&BURIAL_OF_THOUSAND_SOULS]);
static S1: Effect = Effect {
    name: "Jingran S1: Yin and Yang in Harmony, the Ultimate Law of Being",
    rows: rows(&[sequence(1)]),
    stats: &[B1212.line(sequence(1))],
    when: Trigger::Action(&[&SCORCHING_YANG, &AFTERLIFES_GUIDE, &ENCROACHING_YIN, &NETHERWORLD_TRAVERSE]),
    ..PIECE
};
static NETHERWORLDS_BOON: Effect = Effect {
    name: "Jingran S2: Netherworld's Boon",
    rows: rows(&[buff(1212900207), buff(1212900208), buff(1212900209)]),
    at_cast: &[Change { when: FORTE_HEAVIES, gains: &[(Energy, 3125.0)], ..CHANGE }],
    when: FORTE_HEAVIES,
    ..B1212.buff(1212900207)
};
static S2: Effect = Effect {
    name: "Jingran S2: A Solitary Lantern, Across Lands Shade-Trodden",
    rows: rows(&[sequence(2), buff(1212900204), buff(1212900206)]),
    on_start: Some(|f| f.set_forte(1, f.forte(1) + 300.0)),
    at_start: &[Change { gives: &[own(&NETHERWORLDS_BOON)], ..CHANGE }],
    stats: &[B1212.line(sequence(2))],
    when: FORTE_HEAVIES,
    ..PIECE
};
static YIN_YANG_EVERFLOW: Effect = Effect {
    name: "Jingran S3: Yin-Yang Everflow",
    rows: rows(&[buff(1212900707)]),
    duration: B1212.lasts(1212900707),
    ..BUFF
};
static S3: Effect = Effect {
    name: "Jingran S3: World's Course Shifts, Each to Their Rightful Paths",
    rows: rows(&[buff(1212900302), buff(1212900303), buff(1212900706)]),
    at_cast: &[
        Change { when: FORTE_HEAVIES, gives: &[team(&GHOST_SHROUD).n(5)], ..CHANGE },
        Change { when: ON_LIBERATION, gives: &[own(&YIN_YANG_EVERFLOW)], ..CHANGE },
    ],
    ..PIECE
};
static WHERE_REALITY_MEETS: Effect = Effect {
    name: "Jingran S4: Where Reality Meets Illusion, Where Living Meet Dead",
    ..buffs!(B1212, 1212900403, 1212900404, 1212900405, 1212900406, 1212900407, 1212900408)
};
static S4: Effect = Effect {
    name: "Jingran S4: Where Reality Meets Illusion, Where Living Meet Dead",
    rows: rows(&[buff(1212900402)]),
    every_hit: Some(|f| {
        if f.applied(&SHIELD) > 0 {
            f.apply_on(f.team(), &WHERE_REALITY_MEETS, 1);
        }
    }),
    ..PIECE
};
static S5: Effect = Effect { name: "Jingran S5: Ends Return to Beginnings, Truth of Life Laid Bare", ..PIECE };
static PARADE_GAP: Effect =
    Effect { rows: rows(&[passive(1212000023)]), duration: Duration::Time(P1212.cooldown(1212000023)), ..BUFF };
static PARADE_OF_THOUSAND_SOULS: Effect = Effect {
    name: "Jingran S6: Parade of Thousand Souls",
    rows: rows(&[buff(1212000021), buff(1212000023), buff(1212000030)]),
    max_stacks: 8,
    duration: B1212.lasts(1212000021),
    on_after_hit: Some(|f| {
        let ghost = f.runs_any(&[&BURIAL_OF_THOUSAND_SOULS, &CHIMEI_WANGLIANG, &PARADE_CHIMEI_WANGLIANG]);
        if ghost || !f.is_active() || f.is_held(&PARADE_GAP) {
            return;
        }
        f.queue(&PARADE_CHIMEI_WANGLIANG);
        f.apply(&PARADE_GAP, 1);
        f.remove(&PARADE_OF_THOUSAND_SOULS, 1);
    }),
    ..BUFF
};
static S6: Effect = Effect {
    name: "Jingran S6: As Favors and Feuds Fade, New Stories Await",
    rows: rows(&[sequence(6), buff(1212000024), buff(1212900602)]),
    at_cast: &[Change { when: ON_LIBERATION, gives: &[own(&PARADE_OF_THOUSAND_SOULS).n(8)], ..CHANGE }],
    pays: &[
        Pay { stats: &[B1212.line(1212900602)], ..PAY },
        Pay {
            when: Trigger::Action(&[&CHIMEI_WANGLIANG, &PARADE_CHIMEI_WANGLIANG]),
            stats: &[B1212.line(sequence(6))],
            ..PAY
        },
    ],
    ..PIECE
};

static JINGRAN_BREAK: Action =
    tune_break(94, 64, &[break_hit(4, 4, 17334.0), break_hit(26, 26, 22666.0), break_hit(80, 80, 120000.0)]);
pub static JINGRAN_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Jingran",
        at_start: &[Change {
            gives: &[own(&NETHER_TO_LIGHT), own(&YANG_CHANGES_YIN_UNITES), own(&YANG_FONT)],
            ..CHANGE
        }],
        on_hit: Some(|f| {
            if f.is_active() && f.is_held(&EARTH_CHARM) {
                gain_shield(f);
            }
        }),
        grants: &[Change { when: Trigger::Applied(&[&SHIELD]), gives: &[team(&GHOST_SHROUD).each()], ..CHANGE }],
        ..PIECE
    },
    ..resonator!(1212, "Jingran")
};

pub static JINGRAN: Loadout = Loadout {
    id: 12121,
    resonator: &JINGRAN_RESONATOR,
    weapons: &[
        &JINGRAN_SIG,
        &RADIANCE_CLEAVER,
        &THUNDERFLARE_DOMINION,
        &LUSTROUS_RAZOR,
        &VERDANT_SUMMIT,
        &AUTUMNTRACE,
        &AUREATE_ZENITH,
    ],
    sets: &[five(&MYRIAD_SNARE_MAINSLOT, &LAMP), mixed(&MYRIAD_SNARE_MAINSLOT, [(&COV, 3), (&LAMP, 2), NO_SET])],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::HP4, Main::Fusion3, Main::ATK1, Main::HP1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::HpPct, Sub::Heavy, Sub::AtkPct, Sub::FlatAtk]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::HpPct, Sub::Heavy, Sub::AtkPct, Sub::FlatHp, Sub::FlatAtk])
    },
    rotations: |sequence| {
        vec![if sequence >= 2 {
            rotation![
                START,
                BA1.insta(),
                STARDOME_MEANDER.insta(),
                SWAP,
                QUESTION_THE_TOMBS,
                BURIAL_OF_THOUSAND_SOULS,
                SOUL_RAID,
                BA2,
                BA3,
                BA4,
                STARDOME_MEANDER,
                ENCROACHING_YIN,
                NETHERWORLD_TRAVERSE,
                SOUL_RAID,
                SCORCHING_YANG,
                AFTERLIFES_GUIDE,
                STARDOME_MEANDER,
                MYRIAD_SNARE,
                RISING_FORTUNE,
            ]
        } else {
            rotation![
                QUESTION_THE_TOMBS,
                BURIAL_OF_THOUSAND_SOULS,
                STARDOME_MEANDER,
                DRINK_SOUL2,
                DRINK_SOUL3,
                DRINK_SOUL4,
                SOUL_RAID,
                SCORCHING_YANG,
                AFTERLIFES_GUIDE,
                STARDOME_MEANDER,
                ENCROACHING_YIN,
                NETHERWORLD_TRAVERSE,
                SOUL_RAID,
                MYRIAD_SNARE,
                RISING_FORTUNE,
            ]
        }]
    },
    ..LOADOUT
};
