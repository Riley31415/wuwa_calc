use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::{LAMP, MYRIAD_SNARE, MYRIAD_SNARE_MAINSLOT};
use crate::echoes::septimont::COV;
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, NO_SET, five, mixed};
use crate::weapons::battlepass::{AUREATE_ZENITH, AUTUMNTRACE};
use crate::weapons::broadblade::{JINGRAN_SIG, THUNDERFLARE_DOMINION, VERDANT_SUMMIT};
use crate::weapons::standard::{LUSTROUS_RAZOR, RADIANCE_CLEAVER};

const KIT_ACTION: Action = Action { element: FUSION, scaling: Scaling::Atk, ..ACTION };
const YANG: Action = Action { holds: &[&YANG_FONT], ..KIT_ACTION };
const YIN: Action = Action { holds: &[&YIN_VESSEL], ..KIT_ACTION };
const YANG_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..YANG };
const YIN_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(2), ..YIN };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static YANG_FONT: Gear = Gear { name: "Jingran: Yang Font", lost_with_it: &[&YANG_CLEANSE], ..BUFF };
static YIN_VESSEL: Gear = Gear { name: "Jingran: Yin Vessel", lost_with_it: &[&YIN_CLEANSE], ..BUFF };
static YANG_CLEANSE: Gear = Gear {
    name: "Jingran: Cleanse of Impurity (Yang)",
    duration: Duration::Frames(60 * 4),
    lost_on_swap: true,
    ..BUFF
};
static YIN_CLEANSE: Gear =
    Gear { name: "Jingran: Cleanse of Impurity (Yin)", duration: Duration::Frames(60 * 4), lost_on_swap: true, ..BUFF };

static BA1: Action = Action {
    label: "Devil's Bane 1",
    plays: &[play(M1212, "12120101 AM_Attack_G_01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..YANG_BASIC
};
static BA2: Action = Action {
    label: "Devil's Bane 2",
    plays: &[play(M1212, "12120102 AM_Attack_G_02")],
    input_priority: Some(2),
    after: &[&BA1, &MA, &SHADOW_STEP, &AFTERLIFES_GUIDE, &SOUL_RAID, &QUESTION_THE_TOMBS, &TUNE_BREAK],
    ..YANG_BASIC
};
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, holds: &[&YANG_FONT], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Devil's Bane 3",
    kind: Some(HEAVY),
    plays: &[play(M1212, "12120103 AM_Attack_G_03")],
    after: &[&BA2],
    ..YANG_BASIC
};
static BA4: Action = Action {
    label: "Devil's Bane 4",
    kind: Some(HEAVY),
    plays: &[play(M1212, "12120104 AM_Attack_G_04")],
    after: &[&BA3, &LIGHT_WATCH],
    ..YANG_BASIC
};
const MA_DEF: Action = Action {
    label: "Edge of Life and Death Plunge",
    cast: Cast::Basic,
    plays: &[play(M1212, "12120501 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..KIT_ACTION
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };
static DRINK_SOUL1: Action = Action {
    label: "Drink Soul 1",
    plays: &[play(M1212, "12120201 AM_Attack_N_01")],
    cast_position: GROUNDED,
    input_priority: Some(1),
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
    Action { cast_position: GROUNDED, holds: &[&YIN_VESSEL], ..on_input(&DRINK_SOUL2, Input::SwapIn) };
static DRINK_SOUL3: Action = Action {
    label: "Drink Soul 3",
    kind: Some(HEAVY),
    plays: &[play(M1212, "12120203 AM_Attack_N_03")],
    after: &[&DRINK_SOUL2],
    ..YIN_BASIC
};
static DRINK_SOUL4: Action = Action {
    label: "Drink Soul 4",
    kind: Some(HEAVY),
    plays: &[play(M1212, "12120204 AM_Attack_N_04")],
    after: &[&DRINK_SOUL3, &NETHER_DIVE],
    ..YIN_BASIC
};
static LIGHT_WATCH: Action = Action {
    label: "Light Watch",
    cast: Cast::DodgeCounter,
    kind: Some(HEAVY),
    plays: &[play(M1212, "12120105 AM_Attack_G_03_Child")],
    ..YANG
};
static NETHER_DIVE: Action = Action {
    label: "Nether Dive",
    cast: Cast::DodgeCounter,
    kind: Some(HEAVY),
    plays: &[play(M1212, "12120205 AM_Attack_N_03_Child")],
    input_priority: Some(11),
    ..YIN
};
static SHADOW_STEP: Action = Action {
    label: "Shadow Step",
    cast: Cast::GroundDodge,
    kind: Some(BASIC),
    scaling: Scaling::Fixed,
    plays: &[play(M1212, "12120901 AM_Move_F_G")],
    bullets: &[
        Bullet { at: At::Frame(4), mv: Some(3000.0), ..BULLET },
        Bullet { at: At::Frame(16), mv: Some(2500.0), ..BULLET },
    ],
    cast_position: GROUNDED,
    lacks: GROUND.lacks,
    gear: GROUND.gear,
    ..KIT_ACTION
};

const RISING_SKILL: Action = Action {
    cast: Cast::Skill,
    plays: &[play(M1212, "12120301 AM_Skill_G_01")],
    cast_position: GROUNDED,
    end_position: MIDAIR,
    ..KIT_ACTION
};
const FALLING_SKILL: Action = Action {
    cast: Cast::Skill,
    kind: Some(HEAVY),
    input_priority: Some(1),
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..KIT_ACTION
};
static SCORCHING_YANG: Action = Action {
    label: "Scorching Yang",
    holds: &[&YANG_FONT],
    gear: Gear { at_cast: &[Change { gives: &[own(&YANG_CLEANSE)], ..CHANGE }], ..BUFF },
    ..RISING_SKILL
};
static AFTERLIFES_GUIDE: Action = Action {
    label: "Afterlife's Guide",
    plays: &[play(M1212, "12120401 AM_Skill_G_02"), play(M1212, "12120401 AM_Skill_G_02_End midair")],
    holds: &[&YANG_CLEANSE],
    gear: Gear { at_cast: &[Change { takes: &[own(&YANG_CLEANSE)], ..CHANGE }], ..BUFF },
    ..FALLING_SKILL
};
static ENCROACHING_YIN: Action = Action {
    label: "Encroaching Yin",
    holds: &[&YIN_VESSEL],
    gear: Gear { at_cast: &[Change { gives: &[own(&YIN_CLEANSE)], ..CHANGE }], ..BUFF },
    ..RISING_SKILL
};
static NETHERWORLD_TRAVERSE: Action = Action {
    label: "Netherworld Traverse",
    plays: &[play(M1212, "12120402 AM_Skill_N_02"), play(M1212, "12120402 AM_Skill_N_02_End midair")],
    holds: &[&YIN_CLEANSE],
    gear: Gear { at_cast: &[Change { takes: &[own(&YIN_CLEANSE)], ..CHANGE }], ..BUFF },
    ..FALLING_SKILL
};

static BURIAL_OF_THOUSAND_SOULS: Action = Action {
    label: "Burial of Thousand Souls",
    cast: Cast::Liberation,
    kind: Some(HEAVY),
    plays: &[play(M1212, "12120801 AM_Burst01")],
    casts: &[(Kind::Forte1, 200.0)],
    ..KIT_ACTION
};
const CHIMEI_DEF: Action = Action {
    label: "Liberation - Chimei Wangliang",
    kind: Some(HEAVY),
    node: Node::Liberation,
    end_skill: Some(54),
    bullets: &[Bullet { at: At::Frame(54), commit: Some(0), mv: Some(8351.0), ..BULLET }],
    ..KIT_ACTION
};
static CHIMEI_WANGLIANG: Action = CHIMEI_DEF;
static PARADE_CHIMEI_WANGLIANG: Action = Action { field: true, ..CHIMEI_DEF };

static QUESTION_THE_TOMBS: Action = Action {
    label: "Question the Tombs",
    cast: Cast::Intro,
    plays: &[play(M1212, "12121001 AM_Skill_Qte_G")],
    gear: Gear {
        on_cast: Some(|f| {
            let shroud = f.team_stacks(&GHOST_SHROUD);
            if shroud > 0 {
                f.revoke_on(f.team(), &GHOST_SHROUD);
                f.apply(&FORTUNE_IN_DISGUISE, shroud);
            }
        }),
        ..BUFF
    },
    ..KIT_ACTION
};
static RISING_FORTUNE: Action = Action {
    label: "Rising Fortune and Ebbing Evil",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(79500.0), ..BULLET }],
    empties: [false, true, false],
    gear: Gear { at_cast: &[Change { takes: &[own(&FORTUNE_IN_DISGUISE)], ..CHANGE }], ..BUFF },
    ..KIT_ACTION
};

fn burn_life(f: &mut Fight) {
    let essence = f.forte(2);
    if essence <= 0.0 {
        return;
    }
    f.apply(&FIRE_OF_LIFE, 1);
    f.queue(&CHIMEI_WANGLIANG);
    let refund = if essence > 2500.0 { 200.0 } else { 0.0 };
    f.add_gain(&Gain { forte: [refund, -2500.0, 0.0], ..GAIN });
}
const FORTE_HEAVY: Action = Action {
    cast: Cast::Heavy,
    node: Node::Forte,
    needs: &[Need::Least(Bar::Forte1, 300.0)],
    casts: &[(Kind::Forte2, 0.0), (Kind::Energy, 0.0)],
    ..KIT_ACTION
};
static STARDOME_MEANDER: Action = Action {
    label: "Stardome Meander",
    plays: &[play(M1212, "12120601 AM_Skill_G_SP")],
    holds: &[&YANG_FONT],
    gear: Gear {
        on_cast: Some(|f| {
            f.revoke(&YANG_FONT);
            f.apply(&YIN_VESSEL, 1);
            burn_life(f);
        }),
        ..BUFF
    },
    ..FORTE_HEAVY
};
static SOUL_RAID: Action = Action {
    label: "Soul Raid",
    plays: &[play(M1212, "12120701 AM_Skill_N_SP")],
    holds: &[&YIN_VESSEL],
    gear: Gear {
        on_cast: Some(|f| {
            f.revoke(&YIN_VESSEL);
            f.apply(&YANG_FONT, 1);
            burn_life(f);
        }),
        ..BUFF
    },
    ..FORTE_HEAVY
};
const FORTE_HEAVIES: Trigger = Trigger::Action(&[&STARDOME_MEANDER, &SOUL_RAID]);

fn hp(row: &Row) -> f64 {
    row.fold(BaseHp).min(50000.0)
}
fn hp_steps(row: &Row) -> f64 {
    (hp(row) / 1000.0).floor()
}
static NETHER_TO_LIGHT: Gear = Gear {
    name: "Jingran: Nether to Light",
    convert: Some(|_, row| {
        row.add(FlatDef, -row.fold(BaseDef), ANY);
        let steps = hp_steps(row);
        row.add(HealingReceived, 6.2 * steps, ANY);
        row.add(DmgBonus, 1.5 * steps, FUSION);
    }),
    ..BUFF
};
static YANG_CHANGES_YIN_UNITES: Gear = Gear {
    name: "Jingran: Yang Changes, Yin Unites",
    convert: Some(|f, row| {
        let steps = hp_steps(row);
        row.add(FlatAtk, 36.0 * steps, ANY);
        if f.is_held(&YIN_YANG_EVERFLOW) {
            row.credit(&S3, |row| row.add(FlatAtk, 14.0 * steps, ANY));
        }
    }),
    ..BUFF
};
const FIRE_MV: [(&Action, &[f64]); 2] =
    [(&STARDOME_MEANDER, &[217.0, 217.0, 433.0, 1298.0]), (&SOUL_RAID, &[148.0, 148.0, 190.0, 190.0, 190.0, 1244.0])];
static FIRE_OF_LIFE: Gear = Gear {
    name: "Jingran: Fire of Life",
    convert: Some(|f, row| {
        let steps = ((hp(row) - 25000.0) / 1000.0).floor().max(0.0);
        for (heavy, per_step) in FIRE_MV {
            for (i, mv) in per_step.iter().enumerate() {
                if f.runs(heavy) && f.on_bullet(i as i32) {
                    row.add(AddMv, mv * steps, ANY);
                }
            }
        }
    }),
    lost_after: Some(FORTE_HEAVIES),
    ..BUFF
};

static GHOST_SHROUD: Gear = Gear { name: "Jingran: Ghost Shroud", max_stacks: 50, ..BUFF };
static EARTH_CHARM: Gear = Gear { name: "Jingran: Earth Charm", duration: Duration::Frames(60 * 15), ..BUFF };
static HARK_THE_DUST: Gear = Gear {
    name: "Inherent: Hark the Dust",
    at_cast: &[Change {
        when: Trigger::Action(&[&QUESTION_THE_TOMBS, &SCORCHING_YANG, &ENCROACHING_YIN]),
        gives: &[own(&EARTH_CHARM)],
        ..CHANGE
    }],
    ..PIECE
};
static FORTUNE_IN_DISGUISE: Gear = Gear {
    name: "Jingran: Fortune in Disguise",
    max_stacks: 50,
    duration: Duration::Frames(60 * 15),
    convert: Some(|f, row| row.add(DmgBonus, (0.05 * hp_steps(row)).min(2.5) * f.stacks as f64, FUSION)),
    ..BUFF
};
static FIXATION: Gear = Gear { name: "Jingran: Fixation", ..BUFF };
static VESTIGE_COOLDOWN: Gear = Gear { duration: Duration::Frames(30), ..BUFF };
static VESTIGE: Gear = Gear { on_cast: Some(leave_vestige), every_hit: Some(leave_vestige), ..BUFF };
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
static TRACE_THE_VESTIGE: Gear = Gear {
    name: "Inherent: Trace the Vestige",
    at_start: &[Change { gives: &[team(&VESTIGE), team(&FIXATION), team(&GHOST_SHROUD).n(25)], ..CHANGE }],
    grants: &[Change { when: Trigger::Action(&[&RISING_FORTUNE]), gives: &[team(&FIXATION)], ..CHANGE }],
    ..PIECE
};

const ON_LIBERATION: Trigger = Trigger::Action(&[&BURIAL_OF_THOUSAND_SOULS]);
static S1: Gear = Gear {
    name: "Jingran S1: Yin and Yang in Harmony, the Ultimate Law of Being",
    stats: &[(MulMv, 80.0, ANY)],
    when: Trigger::Action(&[&SCORCHING_YANG, &AFTERLIFES_GUIDE, &ENCROACHING_YIN, &NETHERWORLD_TRAVERSE]),
    ..PIECE
};
static NETHERWORLDS_BOON: Gear = Gear {
    name: "Jingran S2: Netherworld's Boon",
    at_cast: &[Change { when: FORTE_HEAVIES, gains: energy(3125.0), ..CHANGE }],
    stats: &[(Amp, 180.0, ANY)],
    when: FORTE_HEAVIES,
    lost_after: Some(FORTE_HEAVIES),
    ..BUFF
};
static S2: Gear = Gear {
    name: "Jingran S2: A Solitary Lantern, Across Lands Shade-Trodden",
    on_start: Some(|f| f.set_forte(1, f.forte(1) + 300.0)),
    at_start: &[Change { gives: &[own(&NETHERWORLDS_BOON)], ..CHANGE }],
    stats: &[(MulMv, 46.0, ANY)],
    when: FORTE_HEAVIES,
    ..PIECE
};
static YIN_YANG_EVERFLOW: Gear =
    Gear { name: "Jingran S3: Yin-Yang Everflow", duration: Duration::Frames(60 * 15), ..BUFF };
static S3: Gear = Gear {
    name: "Jingran S3: World's Course Shifts, Each to Their Rightful Paths",
    at_cast: &[Change { when: FORTE_HEAVIES, gives: &[team(&GHOST_SHROUD).n(5)], ..CHANGE }],
    grants: &[Change { when: ON_LIBERATION, gives: &[own(&YIN_YANG_EVERFLOW)], ..CHANGE }],
    ..PIECE
};
static WHERE_REALITY_MEETS: Gear = Gear {
    name: "Jingran S4: Where Reality Meets Illusion, Where Living Meet Dead",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 20.0, ANY)],
    ..BUFF
};
static S4: Gear = Gear {
    name: "Jingran S4: Where Reality Meets Illusion, Where Living Meet Dead",
    every_hit: Some(|f| {
        if f.applied(&SHIELD) > 0 {
            f.apply_on(f.team(), &WHERE_REALITY_MEETS, 1);
        }
    }),
    ..PIECE
};
static S5: Gear = Gear { name: "Jingran S5: Ends Return to Beginnings, Truth of Life Laid Bare", ..PIECE };
static PARADE_OF_THOUSAND_SOULS: Gear = Gear {
    name: "Jingran S6: Parade of Thousand Souls",
    max_stacks: 8,
    duration: Duration::Frames(60 * 15),
    at_cast: &[Change {
        when: Trigger::All(&[
            Trigger::Not(&Trigger::Action(&[&BURIAL_OF_THOUSAND_SOULS, &CHIMEI_WANGLIANG, &PARADE_CHIMEI_WANGLIANG])),
            Trigger::If(|f| !f.press.shots.is_empty()),
        ]),
        takes: &[own(&PARADE_OF_THOUSAND_SOULS).n(1)],
        plays: &[&PARADE_CHIMEI_WANGLIANG],
        ..CHANGE
    }],
    ..BUFF
};
static S6: Gear = Gear {
    name: "Jingran S6: As Favors and Feuds Fade, New Stories Await",
    grants: &[Change { when: ON_LIBERATION, gives: &[own(&PARADE_OF_THOUSAND_SOULS).n(8)], ..CHANGE }],
    pays: &[
        Pay { stats: &[(DamageReduce, -40.0, HEAVY)], ..PAY },
        Pay {
            when: Trigger::Action(&[&CHIMEI_WANGLIANG, &PARADE_CHIMEI_WANGLIANG]),
            stats: &[(MulMv, 80.0, ANY)],
            ..PAY
        },
    ],
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Jingran: Talents", stats: &[(CritRate, 8.0, ANY), (BonusHp, 11.9999997, ANY)], ..PIECE };
static JINGRAN_BREAK: Action =
    tune_break(94, 64, &[break_hit(4, 4, 17334.0), break_hit(26, 26, 22666.0), break_hit(80, 80, 120000.0)]);
pub static JINGRAN_RESONATOR: Resonator = Resonator {
    id: 1212,
    name: "Jingran",
    element: FUSION,
    weapon: WeaponType::Broadblade,
    body: Body::MaleM,
    stats: &[(BaseHp, 15375.0, ANY), (BaseAtk, 312.5, ANY)],
    gear: Gear {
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
    talent: &TALENTS,
    inherents: [&HARK_THE_DUST, &TRACE_THE_VESTIGE],
    max_energy: 12500.0,
    max_forte: [300.0, 10000.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &MA,
        &MA_SWAP_IN,
        &DRINK_SOUL1,
        &DRINK_SOUL2,
        &DRINK_SOUL2_SWAP_IN,
        &DRINK_SOUL3,
        &DRINK_SOUL4,
        &LIGHT_WATCH,
        &NETHER_DIVE,
        &SCORCHING_YANG,
        &AFTERLIFES_GUIDE,
        &ENCROACHING_YIN,
        &NETHERWORLD_TRAVERSE,
        &BURIAL_OF_THOUSAND_SOULS,
        &QUESTION_THE_TOMBS,
        &RISING_FORTUNE,
        &STARDOME_MEANDER,
        &SOUL_RAID,
        &SHADOW_STEP,
        &JINGRAN_BREAK,
    ],
    ..RESONATOR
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
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
