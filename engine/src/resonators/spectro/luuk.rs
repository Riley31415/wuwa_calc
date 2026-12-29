use crate::buffs::{B1510, buff, line};
use crate::echoes::lahairoi::{GILDED_REVELATION, NEBULOUS_CANNON_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::gauntlet::DAYBREAKERS_SPINE;
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };
const DISSECTION: Action = Action { cast_position: Midair, ..BASIC_ATTACK };
const RESECTION: Action = Action { input_priority: 0, ..DISSECTION };
const AUREOLE_OF_EXECUTION: Action = Action { input_priority: 1, ..ACTION };

const UNTIL_SWAP: Gear = Gear { lost_on_swap: true, ..BUFF };
static BREACH_NEXT: Gear = Gear {
    name: "Luuk: Aureole Breach Next",
    rows: rows(&["1510001019"]),
    lost_on: Trigger::Action(&[&BREACH]),
    ..UNTIL_SWAP
};
static GLARE_NEXT: Gear = Gear {
    name: "Luuk: Aureole Glare Next",
    rows: rows(&["1510001019"]),
    lost_on: Trigger::Action(&[&GLARE]),
    ..UNTIL_SWAP
};
static RING_READY: Gear = Gear {
    name: "Luuk: Aureole Ring Ready",
    rows: rows(&["1510001016"]),
    lost_on: Trigger::Action(&[&RING]),
    ..UNTIL_SWAP
};
static BREACH_READY: Gear = Gear {
    name: "Luuk: Aureole Breach Ready",
    rows: rows(&["1510001015"]),
    lost_on: Trigger::Action(&[&BREACH]),
    ..UNTIL_SWAP
};
static GLARE_READY: Gear = Gear {
    name: "Luuk: Aureole Glare Ready",
    rows: rows(&["1510001116"]),
    lost_on: Trigger::Action(&[&GLARE]),
    ..UNTIL_SWAP
};
static IMPALE_READY: Gear = Gear {
    name: "Luuk: Golden Impale Ready",
    rows: rows(&["1510001102"]),
    lost_on: Trigger::Action(&[&GOLDEN_IMPALE, &MDC]),
    ..UNTIL_SWAP
};
static GAVEL_READY: Gear = Gear {
    name: "Luuk: Gavel of Earthshaker Ready",
    rows: rows(&["1510001101"]),
    duration: Duration::Frames(60 * 5),
    lost_on: Trigger::Action(&[&GAVEL_OF_EARTHSHAKER, &WINTERS_MARGINS]),
    ..UNTIL_SWAP
};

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

static BA1: Action = Action {
    label: "Such is Light 1",
    plays: &[play(M1510, "1510001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Such is Light 2", plays: &[play(M1510, "1510002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA2, Input::SwapIn) };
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
    plays: &[play(M1510, "1510010 AM_AttackL")],
    cast_position: Grounded,
    end_position: Midair,
    ..ACTION
};
static DC: Action = Action {
    label: "Such is Light",
    plays: &[play(M1510, "1510504 AM_Attack02_DodgeAttack")],
    cast_position: Grounded,
    ..ACTION
};
static MDC: Action = Action {
    label: "Such is Light (Mid-Air)",
    plays: &[play(M1510, "1510504 AM_Skill01_Normal_DodgeAttack")],
    cast_position: Midair,
    ..ACTION
};

static MA1: Action = Action {
    label: "Such is Light 1",
    plays: &[play(M1510, "1510101 AM_Weapon01_Attack01")],
    lacks: &[&IMPALE_READY],
    input_priority: 0,
    ..DISSECTION
};
static MA2: Action = Action {
    label: "Scythe: Dissection 2",
    plays: &[play(M1510, "1510102 AM_Weapon01_Attack02_Start")],
    after: &[&MA1, &BEFORE_INJECTION_OF_DAWN],
    ..DISSECTION
};
static MA2_SWAP_IN: Action = Action { cast_position: Midair, ..on_input(&MA2, Input::SwapIn) };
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
    end_position: Grounded,
    ..DISSECTION
};
static MA4_HOLD: Action = Action { cast_position: Midair, ..on_input(&MA4, Input::BasicHold) };
const MIDAIR_CYCLE: &[&Action] = &[&MA1, &MA2, &MA3, &MA2R, &MA3R];

static GOLDEN_REFLUX_COOLDOWN: Cooldown = Cooldown { frames: 60 * 8, charges: 2, upgrade: Some((&S5, 60 * 6, 3)) };
static GOLDEN_REFLUX: Action = Action {
    label: "Golden Reflux",
    plays: &[play(M1510, "1510601 AM_Skill01_Normal")],
    cooldown: Some(0),
    shared_cooldown: Some(&GOLDEN_REFLUX_COOLDOWN),
    end_position: Midair,
    gear: STRAIN,
    ..ACTION
};
static RING: Action = Action {
    label: "Aureole of Execution: Ring",
    input: Input::Skill,
    plays: &[play(M1510, "1510104 AM_Weapon02_Skill01_Start")],
    holds: &[&RING_READY],
    gear: Gear {
        at_cast: &[Change { gives: &[own(&ENDNOTES), own(&BREACH_NEXT), own(&IMPALE_READY)], ..CHANGE }],
        ..STRAIN
    },
    ..AUREOLE_OF_EXECUTION
};
static BREACH: Action = Action {
    label: "Aureole of Execution: Breach",
    plays: &[play(M1510, "1510204 AM_Weapon01_Skill01")],
    holds: &[&BREACH_READY],
    gear: Gear {
        at_cast: &[Change { gives: &[own(&ENDNOTES), own(&GLARE_NEXT), own(&IMPALE_READY)], ..CHANGE }],
        ..STRAIN
    },
    ..AUREOLE_OF_EXECUTION
};
static GLARE: Action = Action {
    label: "Aureole of Execution: Glare",
    plays: &[play(M1510, "1510304 AM_Weapon02_Skill02").first_hits(1)],
    holds: &[&GLARE_READY],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&GAVEL_READY)], ..CHANGE }], ..BULLET }],
    gear: Gear { at_cast: &[Change { gives: &[own(&ENDNOTES)], ..CHANGE }], ..STRAIN },
    ..AUREOLE_OF_EXECUTION
};
static GOLDEN_IMPALE: Action = Action {
    label: "Golden Impale",
    plays: &[play(M1510, "1510602 AM_Skill01_Normal")],
    node: Node::Skill,
    input_priority: 11,
    holds: &[&IMPALE_READY],
    ..ACTION
};
static GAVEL_OF_EARTHSHAKER: Action = Action {
    label: "Gavel of Earthshaker",
    node: Node::Forte,
    plays: &[play(M1510, "1510305 AM_Weapon01_Attack04_End midair")],
    input_priority: 11,
    cast_position: Midair,
    end_position: Grounded,
    holds: &[&GAVEL_READY],
    gear: Gear {
        on_cast: Some(|f| f.add_stamina(STAMINA_MAX)),
        at_hit: &[Change { plays: &[&ICHOR_DEPOSIT], ..CHANGE }],
        ..BUFF
    },
    ..ACTION
};
static ICHOR_DEPOSIT: Action = Action {
    label: "Skill - Ichor Deposit",
    end_skill: Some(0),
    node: Node::Skill,
    plays: &[play(M1510, "bullet 151030452").apart()],
    ..ACTION
};
const AUREOLES: &[&Action] = &[&RING, &BREACH, &GLARE];
const AUREATE: Trigger = Trigger::Action(&[&RING, &BREACH, &GLARE, &GAVEL_OF_EARTHSHAKER, &ICHOR_DEPOSIT]);

static WINTERS_MARGINS: Action = Action {
    label: "Rewritten in Winter's Margins",
    plays: &[play(M1510, "1510801 AM_Burst01")],
    end_position: Midair,
    ..ACTION
};
static BEFORE_INJECTION_OF_DAWN: Action = Action {
    label: "Before Injection of Dawn",
    plays: &[play(M1510, "1510701 AM_QTE")],
    end_position: Midair,
    gear: STRAIN,
    ..ACTION
};
static BOW_TO_THE_LAST_LIGHT: Action = Action {
    label: "Bow to the Last Light",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    plays: &[play(M1510, "bullet 151070301").apart()],
    ..ACTION
};
static MIDAIR_BREAK: Action = Action {
    end_position: Midair,
    anim_priority: &[(0, 11), (90, 0)],
    ..tune_break(94, 70, &[break_hit(72, 72, 160000.0)])
};

static AUREATE_JUDGE: Gear = Gear {
    name: "Luuk: Aureate Judge",
    rows: rows(&["1510001071", "1510001072", "1510001081", "1510001104"]),
    on_cast: Some(|f| {
        if f.forte(1) <= 0.0 && !f.runs_any(&[&GAVEL_OF_EARTHSHAKER, &ICHOR_DEPOSIT, &TUNE_BREAK]) {
            f.revoke(&AUREATE_JUDGE);
        } else if f.runs_any(AUREOLES) {
            f.gain(&[(Forte1, -10000.0)]);
        }
    }),
    on_hit: Some(|f| {
        let gained = f.hit().map_or(0.0, |hit| hit.gives[Forte1]);
        if gained > 0.0 {
            f.gain(&[(Forte1, -gained)]);
        }
        if f.on_bullet(0) && (f.runs_any(AUREOLES) || f.runs(&GAVEL_OF_EARTHSHAKER)) {
            f.gain(&[(Offtune, 25200.0)]);
        }
    }),
    stats: &[(MulMv, 110.0, ANY)],
    when: AUREATE,
    ..BUFF
};
static ENDNOTES: Gear = Gear {
    name: "Luuk: Endnotes on the Endgame",
    rows: rows(&["1510001121"]),
    max_stacks: 3,
    stats: &[(MulMv, 25.0, ANY)],
    per_stack: true,
    when: Trigger::Action(&[&WINTERS_MARGINS]),
    lost_after: Trigger::Action(&[&WINTERS_MARGINS]),
    ..UNTIL_SWAP
};
static GOLDEN_RULE: Gear = Gear {
    name: "Luuk: Golden Rule",
    rows: rows(&["1510020001", "1510020002", "1510020003", "1510020006", "1510020008"]),
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Intro]), Trigger::Not(&Trigger::Held(&GOLDEN_RULE_COOLDOWN))]),
        gives: &[own(&GOLDEN_RULE_COOLDOWN)],
        gains: &[(Concerto, 1200.0), (Forte1, 20000.0)],
        ..CHANGE
    }],
    ..BUFF
};
static GOLDEN_RULE_COOLDOWN: Gear = Gear {
    name: "Luuk: Golden Rule Cooldown",
    rows: rows(&["1510020004"]),
    duration: Duration::Frames(60 * 24),
    ..BUFF
};

static INHERENT_1: Gear = Gear { name: "Inherent: Pulses Under the Snow", ..PIECE };
static INHERENT_2: Gear = Gear {
    name: "Inherent: Uncaused Diagnosis",
    rows: rows(&["1510010056", "1510010050", "1510010055"]),
    every_hit: Some(|f| {
        if f.applied(&STRAIN_SHIFTING) > 0 || f.runs(&TUNE_BREAK) {
            f.apply(&UNCAUSED_DIAGNOSIS, 1);
        }
    }),
    converts: &[Convert { per: line(B1510, "1510010050").1, most: line(B1510, "1510010055").1, ..STRAIN_AMP }],
    ..PIECE
};
static UNCAUSED_DIAGNOSIS: Gear = Gear { name: "Inherent: Uncaused Diagnosis", ..buff(B1510, "1510010057") };
// Late: a teammate's Tune Break Boost can itself come from a `convert` (Denia's).
const STRAIN_AMP: Convert = Convert {
    when: Trigger::Enemy(&STRAIN_INTERFERED),
    from: TBB,
    step: 10.0,
    per: 5.0,
    most: 30.0,
    to: (Amp, ANY),
    late: true,
    ..CONVERT
};

static S1: Gear = Gear {
    name: "Luuk S1: Gold Kindled in Ash",
    when: Trigger::Action(&[&MA1, &MA2, &MA3, &MA2R, &MA3R, &MA4]),
    ..buff(B1510, "1510010072").worn()
};
static S2: Gear = Gear {
    name: "Luuk S2: Avalanche Roaring in Eyes",
    rows: rows(&[
        "1510010100",
        "15100100500",
        "15100100510",
        "15100100520",
        "15100100530",
        "15100100540",
        "15100100550",
    ]),
    stats: &[(MulMv, 60.0, ANY)],
    when: Trigger::Action(&[&WINTERS_MARGINS]),
    converts: &[STRAIN_AMP],
    ..PIECE
};
static S3: Gear = Gear {
    name: "Luuk S3: Spine Tempered by Golden Rain",
    stats: &[(MulMv, 136.0, ANY)],
    when: Trigger::All(&[Trigger::Held(&AUREATE_JUDGE), AUREATE]),
    ..buff(B1510, "S3").worn()
};
static S4: Gear = Gear {
    name: "Luuk S4: Pulse Thrumming Under Rime",
    rows: rows(&["1510010080"]),
    every_hit: Some(|f| {
        if f.runs(&TUNE_BREAK) {
            f.apply_on(f.team(), &PULSE_UNDER_RIME, 1);
        }
    }),
    ..PIECE
};
static PULSE_UNDER_RIME: Gear = Gear { name: "Luuk S4: Pulse Thrumming Under Rime", ..buff(B1510, "1510010081") };
static S5: Gear = Gear {
    name: "Luuk S5: Through the Stillness of Snowstorm",
    rows: rows(&["S5", "1510010090", "1510010091", "1510010092"]),
    pays: &[
        Pay {
            when: Trigger::Action(&[&BEFORE_INJECTION_OF_DAWN, &BOW_TO_THE_LAST_LIGHT]),
            stats: &[line(B1510, "1510010092")],
            ..PAY
        },
        Pay { when: Trigger::Action(&[&GOLDEN_REFLUX]), stats: &[line(B1510, "S5")], ..PAY },
    ],
    ..PIECE
};
static S6: Gear = Gear {
    name: "Luuk S6: Dawn Unfurling over Frostlands",
    rows: rows(&["1510010120", "1510010122", "1510010123", "1510010124", "1510010131", "1510010132"]),
    every_hit: Some(|f| {
        if f.runs(&TUNE_BREAK) {
            f.apply(&DAWN_UNFURLING, 1);
        }
    }),
    converts: &[Convert {
        when: Trigger::All(&[Trigger::Enemy(&STRAIN_INTERFERED), STRAIN_CONVERT.when]),
        per: 2.0 * STRAIN_CONVERT.per,
        each: None,
        ..STRAIN_CONVERT
    }],
    pays: &[
        Pay {
            when: Trigger::If(|f| f.runs(&WINTERS_MARGINS) && f.stacks_of(&ENDNOTES) == 1),
            stats: &[line(B1510, "1510010122")],
            ..PAY
        },
        Pay {
            when: Trigger::If(|f| f.runs(&WINTERS_MARGINS) && f.stacks_of(&ENDNOTES) == 2),
            stats: &[line(B1510, "1510010123")],
            ..PAY
        },
        Pay {
            when: Trigger::If(|f| f.runs(&WINTERS_MARGINS) && f.stacks_of(&ENDNOTES) == 3),
            stats: &[line(B1510, "1510010124")],
            ..PAY
        },
    ],
    ..PIECE
};
static DAWN_UNFURLING: Gear = Gear {
    name: "Luuk S6: Dawn Unfurling over Frostlands",
    rows: rows(&["1510010121"]),
    duration: Duration::Frames(60 * 25),
    stats: &[line(B1510, "1510010121")],
    when: AUREATE,
    ..BUFF
};

static LUUK_STRAIN_PAYOUT: Gear = Gear { rows: rows(&["1510010130"]), ..STRAIN_PAYOUT };

pub static LUUK_RESONATOR: Resonator = Resonator {
    gear: Gear {
        name: "Luuk Herssen",
        on_start: Some(|f| f.raise_max(&STRAIN_INTERFERED, 1)),
        at_start: &[Change { gives: &[own(&GOLDEN_RULE), own(&LUUK_STRAIN_PAYOUT), enemy(&TUNE_SHIFTABLE)], ..CHANGE }],
        on_cast: Some(|f| {
            if f.forte(1) >= 30000.0 {
                f.apply(&AUREATE_JUDGE, 1);
            }
            if f.me().position != Midair || f.runs_any(MIDAIR_CYCLE) || f.runs_any(&[&RING, &BREACH]) {
                return;
            }
            if let Some(last) = f.me().last_press.filter(|p| MIDAIR_CYCLE.iter().any(|a| p.is(a))) {
                f.chain_as(last);
            }
        }),
        ..PIECE
    },
    ..resonator!(1510, "Luuk Herssen")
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
    ..LOADOUT
};
