use crate::echoes::lahairoi::{GILDED_REVELATION, NEBULOUS_CANNON_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::gauntlet::DAYBREAKERS_SPINE;
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

const LUUK_ACTION: Action = Action { element: SPECTRO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..LUUK_ACTION };
const DISSECTION: Action = Action { cast_position: MIDAIR, ..BASIC_ATTACK };
const RESECTION: Action = Action { input: Some(Input::Jump), input_priority: None, ..DISSECTION };
const AUREOLE_OF_EXECUTION: Action =
    Action { cast: Cast::Skill, kind: Some(BASIC), input_priority: Some(1), ..LUUK_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

const UNTIL_SWAP: Gear = Gear { lost_on_swap: true, ..BUFF };
static BREACH_NEXT: Gear = Gear { name: "Luuk: Aureole Breach Next", ..UNTIL_SWAP };
static GLARE_NEXT: Gear = Gear { name: "Luuk: Aureole Glare Next", ..UNTIL_SWAP };
static RING_READY: Gear = Gear { name: "Luuk: Aureole Ring Ready", ..UNTIL_SWAP };
static BREACH_READY: Gear = Gear { name: "Luuk: Aureole Breach Ready", ..UNTIL_SWAP };
static GLARE_READY: Gear = Gear { name: "Luuk: Aureole Glare Ready", ..UNTIL_SWAP };
static IMPALE_READY: Gear = Gear { name: "Luuk: Golden Impale Ready", ..UNTIL_SWAP };
static GAVEL_READY: Gear = Gear { name: "Luuk: Gavel of Earthshaker Ready", ..UNTIL_SWAP };

const NO_GLARE: Trigger = Trigger::Not(&Trigger::Held(&GLARE_NEXT));
const ARM_AUREOLE: &[Change] = &[
    Change { when: Trigger::Held(&GLARE_NEXT), gives: &[own(&GLARE_READY)], ..CHANGE },
    Change { when: Trigger::All(&[NO_GLARE, Trigger::Held(&BREACH_NEXT)]), gives: &[own(&BREACH_READY)], ..CHANGE },
    Change {
        when: Trigger::All(&[NO_GLARE, Trigger::Not(&Trigger::Held(&BREACH_NEXT))]),
        gives: &[own(&RING_READY)],
        ..CHANGE
    },
];
const STRAIN: Gear = Gear { on_hit: Some(|f| lay_shifting(f, &STRAIN_SHIFTING)), ..BUFF };
const SPEND_AUREOLE: Change = Change {
    takes: &[own(&RING_READY), own(&BREACH_READY), own(&GLARE_READY), own(&BREACH_NEXT), own(&GLARE_NEXT)],
    ..CHANGE
};

static BA1: Action = Action {
    label: "Such is Light 1",
    plays: &[play(M1510, "1510001 AM_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Such is Light 2", plays: &[play(M1510, "1510002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Such is Light 3",
    plays: &[play(M1510, "1510003 AM_Attack03")],
    after: &[&BA2, &DC],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Such is Light 4",
    plays: &[play(M1510, "1510004 AM_Attack04")],
    after: &[&BA3],
    gear: Gear { at_cast: ARM_AUREOLE, ..BUFF },
    ..BASIC_ATTACK
};
static HA: Action = Action {
    label: "Such is Light",
    cast: Cast::Heavy,
    plays: &[play(M1510, "1510010 AM_AttackL")],
    cast_position: GROUNDED,
    end_position: MIDAIR,
    ..LUUK_ACTION
};
static DC: Action = Action {
    label: "Such is Light",
    cast: Cast::DodgeCounter,
    plays: &[play(M1510, "1510504 AM_Attack02_DodgeAttack")],
    cast_position: GROUNDED,
    ..LUUK_ACTION
};
static MDC: Action = Action {
    label: "Such is Light (Mid-Air)",
    cast: Cast::DodgeCounter,
    plays: &[play(M1510, "1510504 AM_Skill01_Normal_DodgeAttack")],
    cast_position: MIDAIR,
    gear: Gear { at_cast: &[Change { takes: &[own(&IMPALE_READY)], ..CHANGE }], ..BUFF },
    ..LUUK_ACTION
};

static MA1: Action = Action {
    label: "Such is Light 1",
    plays: &[play(M1510, "1510101 AM_Weapon01_Attack01")],
    lacks: &[&IMPALE_READY],
    input_priority: None,
    ..DISSECTION
};
static MA2: Action = Action {
    label: "Scythe: Dissection 2",
    plays: &[play(M1510, "1510102 AM_Weapon01_Attack02_Start")],
    after: &[&MA1, &BEFORE_INJECTION_OF_DAWN],
    ..DISSECTION
};
static MA2_SWAP_IN: Action = Action { cast_position: MIDAIR, ..on_input(&MA2, Input::SwapIn) };
static MA3: Action = Action {
    label: "Scythe: Dissection 3",
    plays: &[play(M1510, "1510103 AM_Weapon01_Attack03 ca655b52")],
    after: &[&MA2, &MA2R],
    gear: Gear { at_cast: ARM_AUREOLE, ..BUFF },
    ..DISSECTION
};
static MA2R: Action = Action {
    label: "Scythe: Resection 2",
    plays: &[play(M1510, "1510111 AM_Weapon02_Attack01")],
    after: &[&MA1, &BEFORE_INJECTION_OF_DAWN],
    gear: STRAIN,
    ..RESECTION
};
static MA3R: Action = Action {
    label: "Scythe: Resection 3",
    plays: &[play(M1510, "1510112 AM_Weapon02_Attack02")],
    after: &[&MA2, &MA2R],
    gear: Gear { at_cast: ARM_AUREOLE, ..STRAIN },
    ..RESECTION
};
static MA4: Action = Action {
    label: "Such is Light 4 Plunge",
    plays: &[play(M1510, "1510401 AM_AirAttack_End midair")],
    after: &[&MA3, &MA3R],
    end_position: GROUNDED,
    ..DISSECTION
};
static MA4_HOLD: Action = Action { cast_position: MIDAIR, ..on_input(&MA4, Input::BasicHold) };
const MIDAIR_CYCLE: &[&Action] = &[&MA1, &MA2, &MA3, &MA2R, &MA3R];

static GOLDEN_REFLUX_COOLDOWN: Cooldown = Cooldown { frames: 60 * 8, charges: 2, upgrade: Some((&S5, 60 * 6, 3)) };
static GOLDEN_REFLUX: Action = Action {
    label: "Golden Reflux",
    cast: Cast::Skill,
    plays: &[play(M1510, "1510601 AM_Skill01_Normal")],
    cooldown: Some(0),
    shared_cooldown: Some(&GOLDEN_REFLUX_COOLDOWN),
    end_position: MIDAIR,
    gear: STRAIN,
    ..LUUK_ACTION
};
static RING: Action = Action {
    label: "Aureole of Execution: Ring",
    plays: &[play(M1510, "1510104 AM_Weapon02_Skill01_Start")],
    holds: &[&RING_READY],
    gear: Gear {
        at_cast: &[Change { gives: &[own(&ENDNOTES), own(&BREACH_NEXT), own(&IMPALE_READY)], ..SPEND_AUREOLE }],
        ..STRAIN
    },
    ..AUREOLE_OF_EXECUTION
};
static BREACH: Action = Action {
    label: "Aureole of Execution: Breach",
    plays: &[play(M1510, "1510204 AM_Weapon01_Skill01")],
    holds: &[&BREACH_READY],
    gear: Gear {
        at_cast: &[Change { gives: &[own(&ENDNOTES), own(&GLARE_NEXT), own(&IMPALE_READY)], ..SPEND_AUREOLE }],
        ..STRAIN
    },
    ..AUREOLE_OF_EXECUTION
};
static GLARE: Action = Action {
    label: "Aureole of Execution: Glare",
    plays: &[play(M1510, "1510304 AM_Weapon02_Skill02").first_hits(1)],
    holds: &[&GLARE_READY],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&GAVEL_READY)], ..CHANGE }], ..BULLET }],
    gear: Gear { at_cast: &[Change { gives: &[own(&ENDNOTES)], ..SPEND_AUREOLE }], ..STRAIN },
    ..AUREOLE_OF_EXECUTION
};
static GOLDEN_IMPALE: Action = Action {
    label: "Golden Impale",
    cast: Cast::Skill,
    kind: Some(BASIC),
    plays: &[play(M1510, "1510601 AM_Skill01_Normal 5f7e078f")],
    cooldown: Some(0),
    input: Some(Input::Basic),
    input_priority: Some(11),
    holds: &[&IMPALE_READY],
    gear: Gear { at_cast: &[Change { takes: &[own(&IMPALE_READY)], ..CHANGE }], ..BUFF },
    ..LUUK_ACTION
};
static GAVEL_OF_EARTHSHAKER: Action = Action {
    label: "Gavel of Earthshaker",
    cast: Cast::Basic,
    node: Node::Forte,
    plays: &[play(M1510, "1510305 AM_Weapon01_Attack04_End midair")],
    input_priority: Some(11),
    cast_position: MIDAIR,
    end_position: GROUNDED,
    holds: &[&GAVEL_READY],
    gear: Gear {
        on_cast: Some(|f| f.add_stamina(STAMINA_MAX)),
        at_cast: &[Change { takes: &[own(&GAVEL_READY)], ..CHANGE }],
        at_hit: &[Change { plays: &[&ICHOR_DEPOSIT], ..CHANGE }],
        ..BUFF
    },
    ..LUUK_ACTION
};
static ICHOR_DEPOSIT: Action = Action {
    label: "Skill - Ichor Deposit",
    end_skill: Some(0),
    node: Node::Skill,
    kind: Some(BASIC),
    bullets: &[Bullet { mv: Some(15345.0), ..BULLET }],
    ..LUUK_ACTION
};
const AUREOLES: &[&Action] = &[&RING, &BREACH, &GLARE];
const AUREATE: Trigger = Trigger::Action(&[&RING, &BREACH, &GLARE, &GAVEL_OF_EARTHSHAKER, &ICHOR_DEPOSIT]);

static WINTERS_MARGINS: Action = Action {
    label: "Rewritten in Winter's Margins",
    cast: Cast::Liberation,
    kind: Some(BASIC),
    plays: &[play(M1510, "1510801 AM_Burst01")],
    end_position: MIDAIR,
    gear: Gear { at_cast: &[Change { takes: &[own(&GAVEL_READY)], ..CHANGE }], ..BUFF },
    ..LUUK_ACTION
};
static BEFORE_INJECTION_OF_DAWN: Action = Action {
    label: "Before Injection of Dawn",
    cast: Cast::Intro,
    plays: &[play(M1510, "1510701 AM_QTE")],
    end_position: MIDAIR,
    gear: STRAIN,
    ..LUUK_ACTION
};
static BOW_TO_THE_LAST_LIGHT: Action = Action {
    label: "Bow to the Last Light",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(50000.0), ..BULLET }],
    gear: Gear { at_cast: &[Change { gives: &[own(&GOLDEN_RULE)], ..CHANGE }], ..BUFF },
    ..LUUK_ACTION
};
static MIDAIR_BREAK: Action = Action {
    end_position: MIDAIR,
    anim_priority: Some(&[(0, 11), (90, 0)]),
    ..tune_break(94, 70, &[break_hit(72, 72, 160000.0)])
};

static AUREATE_JUDGE: Gear = Gear {
    name: "Luuk: Aureate Judge",
    on_cast: Some(|f| {
        if f.forte(1) <= 0.0 && !f.runs_any(&[&GAVEL_OF_EARTHSHAKER, &ICHOR_DEPOSIT, &TUNE_BREAK]) {
            f.revoke(&AUREATE_JUDGE);
        } else if f.runs_any(AUREOLES) {
            f.add_gain(&forte(-10000.0));
        }
    }),
    on_hit: Some(|f| {
        let gained = f.hit().map_or(0.0, |hit| hit.gives[Kind::Forte1.bank().unwrap()]);
        if gained > 0.0 {
            f.add_gain(&forte(-gained));
        }
        if f.on_bullet(0) && (f.runs_any(AUREOLES) || f.runs(&GAVEL_OF_EARTHSHAKER)) {
            f.add_gain(&Gain { offtune: 25200.0, ..GAIN });
        }
    }),
    stats: &[(MulMv, 110.0, ANY)],
    when: AUREATE,
    ..BUFF
};
const fn forte(n: f64) -> Gain {
    Gain { forte: [n, 0.0, 0.0], ..GAIN }
}
static ENDNOTES: Gear = Gear {
    name: "Luuk: Endnotes on the Endgame",
    max_stacks: 3,
    stats: &[(MulMv, 25.0, ANY)],
    per_stack: true,
    when: Trigger::Action(&[&WINTERS_MARGINS]),
    lost_after: Some(Trigger::Action(&[&WINTERS_MARGINS])),
    ..UNTIL_SWAP
};
static GOLDEN_RULE: Gear = Gear {
    name: "Luuk: Golden Rule",
    at_cast: &[Change {
        when: Trigger::Cast(&[Cast::Intro]),
        takes: &[own(&GOLDEN_RULE)],
        gains: Some(Gain { concerto: 1200.0, ..forte(20000.0) }),
        ..CHANGE
    }],
    ..BUFF
};

static INHERENT_1: Gear = Gear { name: "Inherent: Pulses Under the Snow", ..PIECE };
static INHERENT_2: Gear = Gear {
    name: "Inherent: Uncaused Diagnosis",
    every_hit: Some(|f| {
        if f.applied(&STRAIN_SHIFTING) > 0 || f.runs(&TUNE_BREAK) {
            f.apply(&UNCAUSED_DIAGNOSIS, 1);
        }
    }),
    convert_late: Some(strain_amp),
    ..PIECE
};
static UNCAUSED_DIAGNOSIS: Gear = Gear {
    name: "Inherent: Uncaused Diagnosis",
    duration: Duration::Frames(60 * 20),
    stats: &[(BonusAtk, 25.0, ANY)],
    ..BUFF
};
// Late: a teammate's Tune Break Boost can itself come from a `convert` (Denia's).
fn strain_amp(f: &Fight, row: &mut Row) {
    if f.enemy_stacks(&STRAIN_INTERFERED) > 0 {
        row.add(Amp, (5.0 * floored(row.get(TBB) / 10.0)).min(30.0), ANY);
    }
}

static S1: Gear = Gear {
    name: "Luuk S1: Gold Kindled in Ash",
    stats: &[(DmgBonus, 150.0, ANY)],
    when: Trigger::Action(&[&MA1, &MA2, &MA3, &MA2R, &MA3R, &MA4, &GAVEL_OF_EARTHSHAKER]),
    ..PIECE
};
static S2: Gear = Gear {
    name: "Luuk S2: Avalanche Roaring in Eyes",
    stats: &[(MulMv, 60.0, ANY)],
    when: Trigger::Action(&[&WINTERS_MARGINS]),
    convert_late: Some(strain_amp),
    ..PIECE
};
static S3: Gear = Gear {
    name: "Luuk S3: Spine Tempered by Golden Rain",
    stats: &[(MulMv, 136.0, ANY)],
    when: Trigger::All(&[Trigger::Held(&AUREATE_JUDGE), AUREATE]),
    ..PIECE
};
static S4: Gear = Gear {
    name: "Luuk S4: Pulse Thrumming Under Rime",
    every_hit: Some(|f| {
        if f.runs(&TUNE_BREAK) {
            f.apply_on(f.team(), &PULSE_UNDER_RIME, 1);
        }
    }),
    ..PIECE
};
static PULSE_UNDER_RIME: Gear = Gear {
    name: "Luuk S4: Pulse Thrumming Under Rime",
    duration: Duration::Frames(60 * 20),
    stats: &[(DmgBonus, 20.0, ANY)],
    ..BUFF
};
static S5: Gear = Gear {
    name: "Luuk S5: Through the Stillness of Snowstorm",
    pays: &[
        Pay {
            when: Trigger::Action(&[&BEFORE_INJECTION_OF_DAWN, &BOW_TO_THE_LAST_LIGHT]),
            stats: &[(DmgBonus, 80.0, ANY)],
            ..PAY
        },
        Pay { when: Trigger::Action(&[&GOLDEN_REFLUX]), stats: &[(MulMv, 50.0, ANY)], ..PAY },
    ],
    ..PIECE
};
static S6: Gear = Gear {
    name: "Luuk S6: Dawn Unfurling over Frostlands",
    on_start: Some(|f| f.raise_max(&STRAIN_INTERFERED, 2)),
    every_hit: Some(|f| {
        if f.runs(&TUNE_BREAK) {
            f.apply(&DAWN_UNFURLING, 1);
        }
    }),
    at_end: &[Change {
        when: Trigger::All(&[Trigger::Enemy(&STRAIN_INTERFERED), Trigger::If(|f| !f.press.shots.is_empty())]),
        gives: &[enemy(&STRAIN_INTERFERED).n(2)],
        ..CHANGE
    }],
    apply: Some(|f, row| {
        if f.runs(&WINTERS_MARGINS) {
            row.add(DmgBonus, (40.0 * f.stacks_of(&ENDNOTES) as f64).min(120.0), ANY);
        }
    }),
    ..PIECE
};
static DAWN_UNFURLING: Gear = Gear {
    name: "Luuk S6: Dawn Unfurling over Frostlands",
    duration: Duration::Frames(60 * 25),
    stats: &[(DamageReduce, -30.0, ANY)],
    when: AUREATE,
    ..BUFF
};

static TALENTS: Gear =
    Gear { name: "Luuk: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritRate, 8.0, ANY)], ..PIECE };
static LUUK_STRAIN_PAYOUT: Gear = STRAIN_PAYOUT;

pub static LUUK_RESONATOR: Resonator = Resonator {
    id: 1510,
    name: "Luuk Herssen",
    element: SPECTRO,
    weapon: WeaponType::Gauntlets,
    body: Body::MaleXL,
    stats: &[(BaseHp, 10300.0, ANY), (BaseAtk, 462.5, ANY), (BaseDef, 1112.2202, ANY), (TBB, 10.0, ANY)],
    gear: Gear {
        name: "Luuk Herssen",
        on_start: Some(|f| f.raise_max(&STRAIN_INTERFERED, 1)),
        at_start: &[Change { gives: &[own(&GOLDEN_RULE), own(&LUUK_STRAIN_PAYOUT), enemy(&TUNE_SHIFTABLE)], ..CHANGE }],
        on_cast: Some(|f| {
            if f.forte(1) >= 30000.0 {
                f.apply(&AUREATE_JUDGE, 1);
            }
            if f.me().position != MIDAIR || f.runs_any(MIDAIR_CYCLE) || f.runs_any(&[&RING, &BREACH]) {
                return;
            }
            if let Some(last) = f.me().last_press.filter(|p| MIDAIR_CYCLE.iter().any(|a| p.is(a))) {
                f.chain_as(last);
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [30000.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &HA,
        &DC,
        &MA1,
        &MA2,
        &MA2_SWAP_IN,
        &MA3,
        &MA2R,
        &MA3R,
        &MA4,
        &MA4_HOLD,
        &MDC,
        &GOLDEN_REFLUX,
        &RING,
        &BREACH,
        &GLARE,
        &GOLDEN_IMPALE,
        &GAVEL_OF_EARTHSHAKER,
        &WINTERS_MARGINS,
        &BEFORE_INJECTION_OF_DAWN,
        &BOW_TO_THE_LAST_LIGHT,
        &MIDAIR_BREAK,
    ],
    ..RESONATOR
};

pub static LUUK: Loadout = Loadout {
    id: 15101,
    resonator: &LUUK_RESONATOR,
    weapons: &[&DAYBREAKERS_SPINE, &PULSATION_BRACER, &ABYSS_SURGES],
    sets: &[five(&NEBULOUS_CANNON_MAINSLOT, &GILDED_REVELATION)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Spectro3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::Basic, Sub::AtkPct, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Basic, Sub::AtkPct, Sub::FlatAtk, Sub::Skill, Sub::Heavy])
    },
    rotations: |_| {
        let dissection = rotation![MA1, MA2, MA3.hit(2), DODGE];
        let judge = [
            rotation![BEFORE_INJECTION_OF_DAWN, MA2, MA3.hit(2), DODGE, RING, GOLDEN_IMPALE],
            dissection.clone(),
            rotation![BREACH.commit(0), DODGE, GOLDEN_IMPALE],
            dissection.clone(),
            rotation![GLARE, GAVEL_OF_EARTHSHAKER, WINTERS_MARGINS],
        ]
        .concat();
        let opener = rotation![START, BA1.insta(), WINTERS_MARGINS, GOLDEN_REFLUX, GOLDEN_REFLUX, MA4_HOLD, SWAP];
        vec![
            [judge.clone(), rotation![GOLDEN_REFLUX.insta(), BOW_TO_THE_LAST_LIGHT]].concat(),
            [opener, judge, dissection, rotation![RING.insta(), BOW_TO_THE_LAST_LIGHT]].concat(),
        ]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
