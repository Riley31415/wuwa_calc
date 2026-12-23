use super::echo::*;
use crate::engine::prelude::*;

pub static BELL_BORNE_GEOCHELONE_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Bell-Borne Geochelone", ..PIECE },
    cost: 4,
    stats: &[],
    actions: &[&BELL_BORNE_GEOCHELONE],
};
pub static BELL_BORNE_GEOCHELONE: Action = Action {
    label: "Bell-Borne Geochelone",
    mainslot: Some(&BELL_BORNE_GEOCHELONE_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 20),
    element: GLACIO,
    scaling: Scaling::Def,
    bullets: &[blow(21, 0, 14592.0, &[(Kind::Energy, 455.0)])],
    gear: Gear { at_cast: &[Change { gives: &[team(&BELL_BORNE_SHIELD)], ..CHANGE }], ..BUFF },
    ..PSEUDO_TRANSFORM
};
static BELL_BORNE_SHIELD: Gear = Gear {
    name: "Bell-Borne Geochelone: Bell-Borne Shield",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 10.0, ANY)],
    ..BUFF
};

pub static HERON_MAINSLOT: Mainslot =
    Mainslot { gear: Gear { name: "Impermanence Heron", ..PIECE }, cost: 4, stats: &[], actions: &[&HERON] };
pub static HERON: Action = Action {
    label: "Impermanence Heron",
    mainslot: Some(&HERON_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 20),
    element: HAVOC,
    scaling: Scaling::Atk,
    bullets: &[Bullet {
        at_hit: &[Change { gains: energy(1000.0), ..CHANGE }],
        ..blow(78, 59, 31056.0, &[(Kind::Energy, 485.0)])
    }],
    gear: Gear { at_cast: &[Change { gives: &[next(&HERON_HANDOFF)], ..CHANGE }], ..BUFF },
    ..transform(102, Some(92))
};
static HERON_HANDOFF: Gear = Gear {
    name: "Impermanence Heron: Outro",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, ANY)],
    ..BUFF
};

pub static MOONLIT_CLOUDS: Sonata = Sonata {
    five: Gear {
        name: "Moonlit Clouds 5pc",
        grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&MOONLIT_CLOUDS_HANDOFF)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Moonlit Clouds 2pc", stats: &[(ER, 10.0, ANY)], ..PIECE },
    ..SONATA
};
static MOONLIT_CLOUDS_HANDOFF: Gear = Gear {
    name: "Moonlit Clouds 5pc (outro)",
    duration: Duration::Frames(60 * 15),
    stats: &[(BonusAtk, 22.5, ANY)],
    ..BUFF
};

pub static REJUVENATING_GLOW: Sonata = Sonata {
    five: Gear {
        name: "Rejuvenating Glow 5pc",
        grants: &[Change { when: Trigger::Applied(&[&HEALS]), gives: &[team(&REJUVENATING_TEAM)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Rejuvenating Glow 2pc", stats: &[(HealingBonus, 10.0, ANY)], ..PIECE },
    ..SONATA
};
static REJUVENATING_TEAM: Gear = Gear {
    name: "Rejuvenating Glow 5pc",
    duration: Duration::Frames(60 * 30),
    stats: &[(BonusAtk, 15.0, ANY)],
    ..BUFF
};

pub static MOLTEN_RIFT: Sonata = Sonata {
    five: Gear {
        name: "Molten Rift 5pc",
        grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&MOLTEN_RIFT_BUFF)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Molten Rift 2pc", stats: &[(DmgBonus, 10.0, FUSION)], ..PIECE },
    ..SONATA
};
static MOLTEN_RIFT_BUFF: Gear =
    Gear { name: "Molten Rift 5pc", duration: Duration::Frames(60 * 15), stats: &[(DmgBonus, 30.0, FUSION)], ..BUFF };

pub static NM_INFERNO_RIDER_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Nightmare: Inferno Rider", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, FUSION), (DmgBonus, 12.0, SKILL)],
    actions: &[&NM_INFERNO_RIDER],
};
pub static NM_INFERNO_RIDER: Action = Action {
    label: "Nightmare: Inferno Rider",
    mainslot: Some(&NM_INFERNO_RIDER_MAINSLOT.gear),
    end_position: Some(Position::Grounded),
    cooldown: Some(60 * 25),
    element: FUSION,
    scaling: Scaling::Atk,
    bullets: &[blow(64, 45, 40500.0, &[(Kind::Energy, 562.0)])],
    ..transform(120, Some(110))
};

pub static FALLACY_MAINSLOT: Mainslot = Mainslot {
    gear: Gear {
        name: "Fallacy of No Return",
        at_cast: &[Change { when: Trigger::Cast(&[Cast::Intro]), takes: &[team(&FALLACY_TEAM)], ..CHANGE }],
        stats: &[(ER, 10.0, ANY)],
        when: Trigger::Team(&FALLACY_TEAM),
        ..PIECE
    },
    cost: 4,
    stats: &[],
    actions: &[&FALLACY],
};
pub static FALLACY: Action = Action {
    label: "Fallacy of No Return",
    mainslot: Some(&FALLACY_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: SPECTRO,
    scaling: Scaling::Hp,
    bullets: &[blow(50, 0, 1585.0, &[(Kind::Energy, 304.0)])],
    gear: Gear { at_cast: &[Change { gives: &[team(&FALLACY_TEAM)], ..CHANGE }], ..BUFF },
    ..SUMMON
};
static FALLACY_TEAM: Gear =
    Gear { name: "Fallacy of No Return", duration: Duration::Frames(60 * 20), stats: &[(BonusAtk, 10.0, ANY)], ..BUFF };
