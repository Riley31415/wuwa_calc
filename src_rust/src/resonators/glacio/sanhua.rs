use crate::echoes::jinzhou::*;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::{EMERALD_OF_GENESIS, OVERTURE};
use crate::weapons::sword::BLAZING_BRILLIANCE;

const SANHUA_ACTION: Action = Action { element: GLACIO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..SANHUA_ACTION };

static FREEZING_THORNS: Action = Action {
    label: "Freezing Thorns",
    cast: Cast::Intro,
    plays: &[play(M1102, "1102040 AM_SkillQte")],
    gear: Gear { at_cast: &[Change { gives: &[own(&THORN)], ..CHANGE }], ..BUFF },
    ..SANHUA_ACTION
};
static SILVERSNOW: Action = Action {
    label: "Silversnow",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[qte(&SANHUA_OUTRO)], ..CHANGE }], ..BUFF },
    ..SANHUA_ACTION
};
static ETERNAL_FROST: Action = Action {
    label: "Eternal Frost",
    cast: Cast::Skill,
    plays: &[play(M1102, "1102020 AM_Skill02")],
    gear: Gear { at_cast: &[Change { gives: &[own(&PRISM)], ..CHANGE }], ..BUFF },
    ..SANHUA_ACTION
};
static GLACIAL_GAZE: Action = Action {
    label: "Glacial Gaze",
    cast: Cast::Liberation,
    plays: &[play(M1102, "1102030 AM_Burst01")],
    gear: Gear { at_cast: &[Change { gives: &[own(&GLACIER)], ..CHANGE }], ..BUFF },
    ..SANHUA_ACTION
};

static BA1: Action = Action {
    label: "Frigid Light 1",
    plays: &[play(M1102, "1102001 AM_Attack01")],
    cast_position: Some(Position::Grounded),
    input_priority: None,
    ..BASIC_ATTACK
};
const BA2_DEF: Action = Action {
    label: "Frigid Light 2",
    plays: &[play(M1102, "1102002 AM_Attack02")],
    after: &[&BA1],
    cast_position: Some(Position::Grounded),
    ..BASIC_ATTACK
};
static BA2: Action = BA2_DEF;
static BA2_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&BA2), ..BA2_DEF };
static BA3: Action =
    Action { label: "Frigid Light 3", plays: &[play(M1102, "1102003 AM_Attack03")], after: &[&BA2], ..BASIC_ATTACK };
static BA4: Action =
    Action { label: "Frigid Light 4", plays: &[play(M1102, "1102004 AM_Attack04")], after: &[&BA3], ..BASIC_ATTACK };
static BA5: Action =
    Action { label: "Frigid Light 5", plays: &[play(M1102, "1102005 AM_Attack05")], after: &[&BA4], ..BASIC_ATTACK };
static HA: Action =
    Action { label: "Frigid Light", cast: Cast::Heavy, plays: &[play(M1102, "1102010 AM_Skill01_2")], ..SANHUA_ACTION };
const MA_DEF: Action = Action {
    label: "Frigid Light Plunge",
    cast: Cast::Basic,
    plays: &[play(M1102, "1102007 AM_AirAttack_End midair")],
    cast_position: Some(Position::Midair),
    end_position: Some(Position::Grounded),
    ..SANHUA_ACTION
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };

static DETONATE: Action = Action {
    label: "Detonate",
    cast: Cast::Heavy,
    plays: &[play(M1102, "1102011 AM_Skill01_1")],
    input_priority: Some(1),
    after: &[&BA5, &ETERNAL_FROST, &FREEZING_THORNS, &GLACIAL_GAZE],
    bullets: &[Bullet {
        at: At::Hit(1),
        on_hit: Some(|f| {
            for (ice, burst) in [(&THORN, &BURST_THORN), (&PRISM, &BURST_PRISM), (&GLACIER, &BURST_GLACIER)] {
                for _ in 0..f.stacks_of(ice) {
                    f.queue(burst);
                }
                f.revoke(ice);
            }
        }),
        ..BULLET
    }],
    gear: Gear {
        on_cast: Some(|f| {
            if f.is_held(&S2) {
                f.stamina.add(f.clock.game, 1000.0);
            }
        }),
        ..BUFF
    },
    ..SANHUA_ACTION
};
const ICE_BURST: Action = Action { node: Node::Normal, kind: Some(SKILL), ..SANHUA_ACTION };
const BURST_GAINS: &[(Kind, f64)] = &[(Kind::Energy, 700.0), (Kind::Concerto, 1500.0)];
static BURST_THORN: Action = Action {
    label: "Forte - Ice Burst (Thorn)",
    bullets: &[Bullet { at: At::Frame(75), mv: Some(5965.0), gives: &[(Kind::Energy, 200.0)], ..BULLET }],
    ..ICE_BURST
};
static BURST_PRISM: Action = Action {
    label: "Forte - Ice Burst (Prism)",
    bullets: &[Bullet { at: At::Frame(62), mv: Some(7953.0), gives: BURST_GAINS, ..BULLET }],
    ..ICE_BURST
};
static BURST_GLACIER: Action = Action {
    label: "Forte - Ice Burst (Glacier)",
    bullets: &[Bullet { at: At::Frame(75), mv: Some(13917.0), gives: BURST_GAINS, ..BULLET }],
    ..ICE_BURST
};
const BURSTS: Trigger = Trigger::Action(&[&BURST_THORN, &BURST_PRISM, &BURST_GLACIER]);
static THORN: Gear = Gear { name: "Sanhua: Ice Thorn", ..BUFF };
static PRISM: Gear = Gear { name: "Sanhua: Ice Prism", ..BUFF };
static GLACIER: Gear = Gear { name: "Sanhua: Glacier", max_stacks: 2, duration: Duration::Frames(60 * 5), ..BUFF };

static SANHUA_OUTRO: Gear = Gear {
    name: "Sanhua: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 38.0, BASIC)],
    lost_on: Some(Trigger::SwapOut),
    ..BUFF
};

static CONDENSATION: Gear = Gear {
    name: "Inherent: Condensation",
    duration: Duration::Frames(60 * 8),
    stats: &[(DmgBonus, 20.0, SKILL)],
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Condensation",
    grants: &[Change { when: Trigger::Action(&[&FREEZING_THORNS]), gives: &[own(&CONDENSATION)], ..CHANGE }],
    ..PIECE
};
static AVALANCHE: Gear = Gear {
    name: "Inherent: Avalanche",
    duration: Duration::Frames(60 * 8),
    stats: &[(DmgBonus, 20.0, ANY)],
    when: BURSTS,
    ..BUFF
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Avalanche",
    grants: &[Change { when: Trigger::Action(&[&BA5]), gives: &[own(&AVALANCHE)], ..CHANGE }],
    ..PIECE
};

static S1: Gear = Gear {
    name: "Sanhua S1: Solitude's Embrace",
    grants: &[Change { when: Trigger::Action(&[&BA5]), gives: &[own(&S1_CRIT)], ..CHANGE }],
    ..PIECE
};
static S1_CRIT: Gear = Gear {
    name: "Sanhua S1: Solitude's Embrace",
    duration: Duration::Frames(60 * 10),
    stats: &[(CritRate, 15.0, ANY)],
    ..BUFF
};
static S2: Gear = Gear { name: "Sanhua S2: Snowy Clarity", ..PIECE };
static S3: Gear = Gear { name: "Sanhua S3: Anomalous Vision", stats: &[(DmgBonus, 24.5, ANY)], ..PIECE };
static S4: Gear = Gear {
    name: "Sanhua S4: Blade Mastery",
    grants: &[Change { when: Trigger::Action(&[&GLACIAL_GAZE]), gives: &[own(&S4_WINDOW)], ..CHANGE }],
    ..PIECE
};
static S4_WINDOW: Gear = Gear {
    name: "Sanhua S4: Blade Mastery",
    duration: Duration::Frames(60 * 5),
    stats: &[(DmgBonus, 120.0, ANY)],
    when: Trigger::Action(&[&DETONATE]),
    lost_after: Some(Trigger::Action(&[&DETONATE])),
    ..BUFF
};
static S5: Gear = Gear {
    name: "Sanhua S5: Unraveling Fate",
    stats: &[(CritDmg, 100.0, ANY)],
    when: BURSTS,
    grants: &[Change { when: Trigger::Action(&[&GLACIAL_GAZE]), gives: &[own(&GLACIER)], ..CHANGE }],
    ..PIECE
};
static S6: Gear = Gear {
    name: "Sanhua S6: Daybreak Radiance",
    at_cast: &[Change { when: Trigger::Action(&[&BURST_PRISM, &BURST_GLACIER]), gives: &[team(&S6_ATK)], ..CHANGE }],
    ..PIECE
};
const HERSELF: Trigger = Trigger::Held(&SANHUA_RESONATOR.gear);
static S6_ATK: Gear = Gear {
    name: "Sanhua S6: Daybreak Radiance",
    max_stacks: 2,
    duration: Duration::Frames(60 * 20),
    stats: &[(BonusAtk, 10.0, ANY)],
    per_stack: true,
    when: Trigger::Not(&HERSELF),
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Intro]), HERSELF]),
        takes: &[team(&S6_ATK)],
        ..CHANGE
    }],
    ..BUFF
};

static TALENTS: Gear =
    Gear { name: "Sanhua: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (DmgBonus, 12.0, GLACIO)], ..PIECE };
static SANHUA_BREAK: Action = tune_break(92, 70, SWORD_BREAK);
pub static SANHUA_RESONATOR: Resonator = Resonator {
    id: 1102,
    name: "Sanhua",
    element: GLACIO,
    weapon: WeaponType::Sword,
    body: Body::FemaleM,
    tier: Rarity::FreeS6,
    stats: &[(BaseHp, 10062.5, ANY), (BaseAtk, 275.0, ANY), (BaseDef, 941.1094, ANY)],
    gear: Gear { name: "Sanhua", ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 10000.0,
    max_forte: [0.0; 3],
    actions: &[
        &FREEZING_THORNS,
        &SILVERSNOW,
        &ETERNAL_FROST,
        &GLACIAL_GAZE,
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &BA5,
        &HA,
        &MA,
        &MA_SWAP_IN,
        &DETONATE,
        &SANHUA_BREAK,
    ],
    ..RESONATOR
};

pub static SANHUA: Loadout = Loadout {
    id: 11021,
    resonator: &SANHUA_RESONATOR,
    weapons: &[&EMERALD_OF_GENESIS, &BLAZING_BRILLIANCE, &OVERTURE, &LUMINGLOSS, &FEATHER_EDGE],
    sets: &[
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &MOONLIT_CLOUDS),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Glacio3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation, Sub::Heavy])
    },
    rotations: |sequence| {
        let visit = rotation![ETERNAL_FROST, GLACIAL_GAZE, DETONATE, HERON.insta(), BELL_BORNE_GEOCHELONE, SILVERSNOW,];
        vec![if sequence < 5 {
            let opener = [rotation![SWAP_IN, BA2, BA3, BA4], visit.clone()].concat();
            [opener, rotation![FREEZING_THORNS, DETONATE], visit].concat()
        } else {
            [rotation![SWAP_IN, BA2, BA3, FREEZING_THORNS], visit].concat()
        }]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
