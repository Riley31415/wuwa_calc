use super::echo::*;
use crate::engine::prelude::*;

const AEMEATH: u32 = 1210;
const REBECCA: u32 = 1308;
const LUCY: u32 = 1511;

pub static NAMELESS_EXPLORER_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Nameless Explorer", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, AERO), (DmgBonus, 20.0, ECHO)],
    actions: &[&NAMELESS_EXPLORER],
};
pub static NAMELESS_EXPLORER: Action = Action {
    label: "Nameless Explorer",
    mainslot: Some(&NAMELESS_EXPLORER_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: AERO,
    scaling: Scaling::Atk,
    bullets: &[blow(70, 0, 27360.0, &[(Kind::Energy, 380.0)])],
    ..SUMMON
};

pub static SOUND_OF_TRUE_NAME: Sonata = Sonata {
    five: Gear {
        name: "Sound of True Name 5pc",
        after_hit: &[Change { when: Trigger::Type(&[ECHO]), gives: &[own(&SOUND_OF_TRUE_NAME_BUFF)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Sound of True Name 2pc", stats: &[(DmgBonus, 10.0, AERO)], ..PIECE },
    echoes: &[&NAMELESS_EXPLORER_MAINSLOT, &SPACETREK_EXPLORER_MAINSLOT, &COLLAPSAR_BLADE_MAINSLOT],
    ..SONATA
};
pub static SOUND_OF_TRUE_NAME_BUFF: Gear = Gear {
    name: "Sound of True Name 5pc",
    duration: Duration::Frames(60 * 5),
    stats: &[(CritRate, 20.0, ECHO), (DmgBonus, 15.0, AERO)],
    ..BUFF
};

pub static HYVATIA_MAINSLOT: Mainslot =
    Mainslot { gear: Gear { name: "Hyvatia", ..PIECE }, cost: 4, stats: &[], actions: &[&HYVATIA] };
pub static HYVATIA: Action = Action {
    label: "Hyvatia",
    mainslot: Some(&HYVATIA_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: SPECTRO,
    scaling: Scaling::Atk,
    bullets: &[
        blow(227, 0, 2736.0, &[(Kind::Energy, 3.0)]),
        blow(234, 0, 2736.0, &[(Kind::Energy, 3.0)]),
        blow(240, 0, 2736.0, &[(Kind::Energy, 3.0)]),
        blow(246, 0, 2736.0, &[(Kind::Energy, 3.0)]),
        blow(251, 0, 2736.0, &[(Kind::Energy, 3.0)]),
        blow(258, 0, 2736.0, &[(Kind::Energy, 3.0)]),
        blow(263, 0, 2736.0, &[(Kind::Energy, 3.0)]),
        blow(276, 0, 2736.0, &[(Kind::Energy, 3.0)]),
        blow(282, 0, 2736.0, &[(Kind::Energy, 3.0)]),
        blow(287, 0, 2736.0, &[(Kind::Energy, 3.0)]),
    ],
    gear: Gear { at_cast: &[Change { gives: &[next(&HYVATIA_HANDOFF)], ..CHANGE }], ..BUFF },
    ..SUMMON
};
pub static HYVATIA_HANDOFF: Gear =
    Gear { name: "Hyvatia: Outro", duration: Duration::Frames(60 * 15), stats: &[(DmgBonus, 10.0, ANY)], ..BUFF };

pub static REACTOR_HUSK_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Reactor Husk", ..PIECE },
    cost: 4,
    stats: &[(ER, 10.0, ANY)],
    actions: &[&REACTOR_HUSK],
};
pub static REACTOR_HUSK: Action = Action {
    label: "Reactor Husk",
    mainslot: Some(&REACTOR_HUSK_MAINSLOT.gear),
    end_position: Some(Position::Grounded),
    cooldown: Some(60 * 20),
    element: FUSION,
    scaling: Scaling::Atk,
    bullets: &[blow(49, 30, 35100.0, &[(Kind::Energy, 487.0)])],
    ..transform(76, Some(66))
};

pub static SPACETREK_EXPLORER_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Spacetrek Explorer", ..PIECE },
    cost: 3,
    stats: &[],
    actions: &[&SPACETREK_EXPLORER],
};
pub static SPACETREK_EXPLORER: Action = Action {
    label: "Spacetrek Explorer",
    mainslot: Some(&SPACETREK_EXPLORER_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    bullets: &[Bullet { at: At::Frame(154), commit: Some(0), kind: Some(ANY), on_hit: Some(gain_shield), ..BULLET }],
    ..SUMMON
};

pub static VOIDBORNE_CONSTRUCT_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Reminiscence: Threnodian - Voidborne", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, GLACIO), (DmgBonus, 12.0, LIBERATION)],
    actions: &[&VOIDBORNE_CONSTRUCT],
};
pub static VOIDBORNE_CONSTRUCT: Action = Action {
    label: "Reminiscence: Voidborne Construct",
    mainslot: Some(&VOIDBORNE_CONSTRUCT_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: GLACIO,
    scaling: Scaling::Atk,
    bullets: &[
        blow(77, 0, 2188.0, &[(Kind::Energy, 12.0)]),
        blow(86, 0, 2188.0, &[(Kind::Energy, 12.0)]),
        blow(95, 0, 2188.0, &[(Kind::Energy, 12.0)]),
        blow(104, 0, 2188.0, &[(Kind::Energy, 12.0)]),
        blow(113, 0, 2188.0, &[(Kind::Energy, 12.0)]),
        blow(133, 0, 16416.0, &[(Kind::Energy, 136.0)]),
    ],
    ..SUMMON
};

pub static GLOMMOTH_MAINSLOT: Mainslot =
    Mainslot { gear: Gear { name: "Glommoth", ..PIECE }, cost: 3, stats: &[], actions: &[&GLOMMOTH] };
pub static GLOMMOTH: Action = Action {
    label: "Glommoth",
    mainslot: Some(&GLOMMOTH_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 20),
    element: GLACIO,
    scaling: Scaling::Atk,
    bullets: &[blow(99, 0, 27360.0, &[(Kind::Energy, 380.0)])],
    gear: Gear { at_cast: &[Change { gives: &[next(&GLOMMOTH_HANDOFF)], ..CHANGE }], ..BUFF },
    ..SUMMON
};
pub static GLOMMOTH_HANDOFF: Gear =
    Gear { name: "Glommoth: Outro", duration: Duration::Frames(60 * 15), stats: &[(DmgBonus, 12.0, GLACIO)], ..BUFF };

pub static QUIET_SNOWFALL: Sonata = Sonata {
    five: Gear {
        name: "Wishes of Quiet Snowfall 5pc",
        grants: &[
            Change { when: Trigger::Inflicts(&[&CHAFE]), gives: &[own(&QUIET_SNOWFALL_GLACIO)], ..CHANGE },
            Change {
                when: Trigger::All(&[Trigger::Inflicts(&[&CHAFE]), Trigger::Not(&Trigger::Held(&SNOWFALL_COOLDOWN))]),
                gives: &[own(&SNOWFALL), own(&SNOWFALL_COOLDOWN)],
                ..CHANGE
            },
        ],
        ..PIECE
    },
    two: Gear { name: "Wishes of Quiet Snowfall 2pc", stats: &[(DmgBonus, 10.0, GLACIO)], ..PIECE },
    echoes: &[&VOIDBORNE_CONSTRUCT_MAINSLOT, &GLOMMOTH_MAINSLOT],
    ..SONATA
};
static SNOWFALL_COOLDOWN: Gear = Gear { duration: Duration::Frames(60 * 25), ..BUFF };
pub static QUIET_SNOWFALL_GLACIO: Gear = Gear {
    name: "Wishes of Quiet Snowfall 5pc (chafe)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 10.0, GLACIO)],
    ..BUFF
};
pub static SNOWFALL: Gear = Gear {
    name: "Wishes of Quiet Snowfall 5pc: Snowfall",
    duration: Duration::Frames(60 * 15),
    at_cast: &[Change {
        when: Trigger::Cast(&[Cast::Outro]),
        takes: &[own(&SNOWFALL)],
        gives: &[next(&SNOWFALL_OUTRO)],
        ..CHANGE
    }],
    after_hit: &[Change {
        when: Trigger::Type(&[LIBERATION]),
        takes: &[own(&SNOWFALL), own(&SNOWFALL_EXTENDS)],
        gives: &[own(&SNOWFALL_CRIT)],
        ..CHANGE
    }],
    ..BUFF
};
pub static SNOWFALL_CRIT: Gear = Gear {
    name: "Wishes of Quiet Snowfall 5pc (liberation)",
    duration: Duration::Frames(60 * 6),
    stats: &[(CritRate, 25.0, ANY)],
    on_dealt: Some(|f| {
        if f.is_type(LIBERATION) && !f.is_held(&SNOWFALL_EXTEND_GAP) && f.stacks_of(&SNOWFALL_EXTENDS) < 6 {
            f.extend(&SNOWFALL_CRIT, 60 * 4);
            f.apply(&SNOWFALL_EXTENDS, 1);
            f.apply(&SNOWFALL_EXTEND_GAP, 1);
        }
    }),
    ..BUFF
};
static SNOWFALL_EXTENDS: Gear = Gear { max_stacks: 6, ..BUFF };
static SNOWFALL_EXTEND_GAP: Gear = Gear { duration: Duration::Frames(30), ..BUFF };
pub static SNOWFALL_OUTRO: Gear = Gear {
    name: "Wishes of Quiet Snowfall 5pc (outro)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 25.0, GLACIO)],
    ..BUFF
};

pub static NEONLIGHT_LEAP: Sonata = Sonata {
    five: Gear {
        name: "Pact of Neonlight Leap 5pc",
        grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&NEONLIGHT_LEAP_HANDOFF)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Pact of Neonlight Leap 2pc", stats: &[(DmgBonus, 10.0, SPECTRO)], ..PIECE },
    echoes: &[&HYVATIA_MAINSLOT],
    ..SONATA
};
pub static NEONLIGHT_LEAP_HANDOFF: Gear = Gear {
    name: "Pact of Neonlight Leap 5pc (outro)",
    lost_on_swap: true,
    duration: Duration::Frames(60 * 15),
    stats: &[(BonusAtk, 15.0, ANY)],
    // Late: Denia grants Tune Break Boost from her own `convert`, which this would race.
    convert_late: Some(|_, row| row.add(BonusAtk, (0.3 * row.get(TBB)).min(15.0), ANY)),
    ..BUFF
};

pub static STARRY_RADIANCE: Sonata = Sonata {
    five: Gear {
        name: "Halo of Starry Radiance 5pc",
        grants: &[Change { when: Trigger::Applied(&[&HEALS]), gives: &[team(&STARRY_RADIANCE_TEAM)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Halo of Starry Radiance 2pc", stats: &[(HealingBonus, 10.0, ANY)], ..PIECE },
    echoes: &[&REACTOR_HUSK_MAINSLOT, &SPACETREK_EXPLORER_MAINSLOT],
    ..SONATA
};
pub static STARRY_RADIANCE_TEAM: Gear = Gear {
    name: "Halo of Starry Radiance 5pc",
    duration: Duration::Frames(60 * 4),
    convert: Some(|_, row| row.add(BonusAtk, (0.2 * row.get(OfftuneBuildup)).min(25.0), ANY)),
    ..BUFF
};

pub static CHROMATIC_FOAM: Sonata = Sonata {
    five: Gear {
        name: "Chromatic Foam 5pc",
        grants: &[Change { when: Trigger::Inflicts(&[&BURST]), gives: &[own(&CHROMATIC_FOAM_BUFF)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Chromatic Foam 2pc", stats: &[(DmgBonus, 10.0, FUSION)], ..PIECE },
    echoes: &[&REACTOR_HUSK_MAINSLOT, &TRICKSTER_MAINSLOT, &NEBULOUS_CANNON_MAINSLOT, &SPACETREK_EXPLORER_MAINSLOT],
    ..SONATA
};
pub static CHROMATIC_FOAM_BUFF: Gear = Gear {
    name: "Chromatic Foam 5pc",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 10.0, FUSION)],
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&CHROMATIC_FOAM_HANDOFF)], ..CHANGE }],
    ..BUFF
};
pub static CHROMATIC_FOAM_HANDOFF: Gear = Gear {
    name: "Chromatic Foam 5pc (outro)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 25.0, FUSION)],
    ..BUFF
};

pub static TRAILBLAZING_STAR: Sonata = Sonata {
    five: Gear {
        name: "Trailblazing Star 5pc",
        grants: &[Change {
            when: Trigger::Inflicts(&[&BURST, &RUPTURE_SHIFTING]),
            gives: &[own(&TRAILBLAZING_STAR_BUFF)],
            ..CHANGE
        }],
        ..PIECE
    },
    two: Gear { name: "Trailblazing Star 2pc", stats: &[(DmgBonus, 10.0, FUSION)], ..PIECE },
    echoes: &[&SIGILLUM_MAINSLOT, &GLOMMOTH_MAINSLOT, &COLLAPSAR_BLADE_MAINSLOT],
    ..SONATA
};
pub static TRAILBLAZING_STAR_BUFF: Gear = Gear {
    name: "Trailblazing Star 5pc",
    duration: Duration::Frames(60 * 8),
    stats: &[(CritRate, 20.0, ANY), (DmgBonus, 20.0, FUSION)],
    ..BUFF
};

pub static GILDED_REVELATION: Sonata = Sonata {
    five: Gear {
        name: "Rite of Gilded Revelation 5pc",
        after_hit: &[Change { when: Trigger::Type(&[BASIC]), gives: &[own(&GILDED_REVELATION_STACKS)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Rite of Gilded Revelation 2pc", stats: &[(DmgBonus, 10.0, SPECTRO)], ..PIECE },
    echoes: &[&HYVATIA_MAINSLOT, &NEBULOUS_CANNON_MAINSLOT, &COLLAPSAR_BLADE_MAINSLOT],
    ..SONATA
};
pub static GILDED_REVELATION_STACKS: Gear = Gear {
    name: "Rite of Gilded Revelation 5pc",
    max_stacks: 3,
    duration: Duration::Frames(60 * 5),
    stats: &[(DmgBonus, 10.0, SPECTRO)],
    per_stack: true,
    pays: &[Pay {
        when: Trigger::All(&[Trigger::Stacks(3), Trigger::Cast(&[Cast::Liberation])]),
        stats: &[(DmgBonus, 40.0, BASIC)],
        ..PAY
    }],
    ..BUFF
};

pub static NEBULOUS_CANNON_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Twin Nova: Nebulous Cannon", ..PIECE },
    cost: 3,
    stats: &[(DmgBonus, 12.0, SPECTRO), (DmgBonus, 12.0, BASIC)],
    actions: &[&NEBULOUS_CANNON],
};
pub static NEBULOUS_CANNON: Action = Action {
    label: "Twin Nova: Nebulous Cannon",
    mainslot: Some(&NEBULOUS_CANNON_MAINSLOT.gear),
    end_position: Some(Position::Grounded),
    field_frames: Some(50),
    blocks: Blocks { morph: Some(34), arrival: Some(40), ..BLOCKS },
    cooldown: Some(60 * 8),
    charges: 2,
    element: SPECTRO,
    scaling: Scaling::Atk,
    bullets: &[blow(11, 0, 8051.0, &[(Kind::Energy, 55.0)]), blow(32, 13, 8051.0, &[(Kind::Energy, 55.0)])],
    ..transform(34, None)
};

pub static COLLAPSAR_BLADE_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Twin Nova: Collapsar Blade", ..PIECE },
    cost: 3,
    stats: &[(DmgBonus, 12.0, ELECTRO), (DmgBonus, 12.0, BASIC)],
    actions: &[&COLLAPSAR_BLADE],
};
const COLLAPSAR_SHOTS: [Bullet; 61] = {
    let mut shots = [BULLET; 61];
    let mut i = 0;
    while i < shots.len() {
        let at = i as i32 / 8 * 40 + [0, 5, 11, 16, 22, 27, 32, 38][i % 8];
        shots[i] = blow(at + 2, if at > 18 { at - 18 } else { 0 }, 201.0, &[]);
        i += 1;
    }
    shots
};
pub static COLLAPSAR_BLADE: Action = Action {
    label: "Twin Nova: Collapsar Blade",
    mainslot: Some(&COLLAPSAR_BLADE_MAINSLOT.gear),
    anim_priority: Some(&[(0, 0), (300, 5)]),
    cooldown: Some(60 * 8),
    element: ELECTRO,
    scaling: Scaling::Atk,
    bullets: &COLLAPSAR_SHOTS,
    ..transform(310, Some(0))
};

pub static TRICKSTER_MAINSLOT: Mainslot =
    Mainslot { gear: Gear { name: "Reminiscence: Denia", ..PIECE }, cost: 4, stats: &[], actions: &[&TRICKSTER] };
pub static TRICKSTER: Action = Action {
    label: "Trickster",
    mainslot: Some(&TRICKSTER_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: FUSION,
    scaling: Scaling::Atk,
    bullets: &[blow(79, 0, 27360.0, &[(Kind::Energy, 380.0)])],
    gear: Gear { at_cast: &[Change { gives: &[next(&TRICKSTER_HANDOFF)], ..CHANGE }], ..BUFF },
    ..SUMMON
};
pub static TRICKSTER_HANDOFF: Gear =
    Gear { name: "Trickster: Outro", duration: Duration::Frames(60 * 15), stats: &[(DmgBonus, 12.0, FUSION)], ..BUFF };

pub static VOIDWING_MOTH_MAINSLOT: Mainslot =
    Mainslot { gear: Gear { name: "Voidwing Moth", ..PIECE }, cost: 3, stats: &[], actions: &[&VOIDWING_MOTH] };
pub static VOIDWING_MOTH: Action = Action {
    label: "Voidwing Moth",
    mainslot: Some(&VOIDWING_MOTH_MAINSLOT.gear),
    end_position: Some(Position::Grounded),
    cooldown: Some(60 * 25),
    element: SPECTRO,
    scaling: Scaling::Atk,
    bullets: &[blow(39, 20, 40500.0, &[(Kind::Energy, 562.0)])],
    gear: Gear { at_cast: &[Change { gives: &[next(&VOIDWING_HANDOFF)], ..CHANGE }], ..BUFF },
    ..transform(67, Some(57))
};
pub static VOIDWING_HANDOFF: Gear =
    Gear { name: "Voidwing Moth: Outro", duration: Duration::Frames(60 * 15), stats: &[(BonusAtk, 12.0, ANY)], ..BUFF };

pub static REEL: Sonata = Sonata {
    five: Gear {
        name: "Reel of Spliced Memories 5pc",
        grants: &[Change {
            when: Trigger::Inflicts(&[&RUPTURE_SHIFTING, &STRAIN_SHIFTING]),
            gives: &[team(&REEL_TEAM)],
            ..CHANGE
        }],
        ..PIECE
    },
    two: Gear { name: "Reel of Spliced Memories 2pc", stats: &[(BonusAtk, 10.0, ANY)], ..PIECE },
    echoes: &[&NAMELESS_EXPLORER_MAINSLOT, &VOIDWING_MOTH_MAINSLOT],
    ..SONATA
};
pub static REEL_TEAM: Gear = Gear {
    name: "Reel of Spliced Memories 5pc",
    duration: Duration::Frames(60 * 30),
    stats: &[(TBB, 20.0, ANY)],
    ..BUFF
};

pub static SHATTERED_DREAMS_BUFF: Gear = Gear {
    name: "Shadow of Shattered Dreams",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 35.0, BASIC), (DmgBonus, 35.0, HEAVY)],
    ..BUFF
};
pub static SHATTERED_DREAMS: Sonata = Sonata {
    one: Gear {
        name: "Shadow of Shattered Dreams 1pc",
        grants: &[Change {
            when: Trigger::Inflicts(&[&HACK_SHIFTING]),
            gives: &[own(&SHATTERED_DREAMS_BUFF)],
            ..CHANGE
        }],
        ..PIECE
    },
    echoes: &[&ADAM_SMASHER_MAINSLOT],
    ..SONATA
};

pub static ADAM_SMASHER_MAINSLOT: Mainslot = Mainslot {
    gear: Gear {
        name: "Nightmare: Adam Smasher",
        stats: &[(CritRate, 15.0, ANY)],
        when: Trigger::If(|f| matches!(f.me().resonator.id, LUCY | REBECCA)),
        ..PIECE
    },
    cost: 4,
    stats: &[],
    actions: &[&ADAM_SMASHER],
};
pub static ADAM_SMASHER: Action = Action {
    label: "Adam Smasher",
    mainslot: Some(&ADAM_SMASHER_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: PHYSICAL,
    scaling: Scaling::Atk,
    bullets: &[
        blow(85, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(85, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(92, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(92, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(97, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(97, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(104, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(104, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(110, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(110, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(116, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(116, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(122, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(122, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(128, 0, 1026.0, &[(Kind::Energy, 14.0)]),
        blow(128, 0, 1026.0, &[(Kind::Energy, 14.0)]),
    ],
    ..INSTA_SUMMON
};

pub static SIGILLUM_MAINSLOT: Mainslot = Mainslot {
    gear: Gear {
        name: "Sigillum",
        stats: &[(DmgBonus, 25.0, LIBERATION)],
        when: Trigger::If(|f| f.me().resonator.id == AEMEATH),
        ..PIECE
    },
    cost: 4,
    stats: &[],
    actions: &[&SIGILLUM],
};
pub static SIGILLUM: Action = Action {
    label: "Sigillum",
    mainslot: Some(&SIGILLUM_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: FUSION,
    scaling: Scaling::Atk,
    bullets: &[blow(45, 0, 6840.0, &[(Kind::Energy, 23.0)]), blow(75, 0, 20520.0, &[(Kind::Energy, 213.0)])],
    ..SUMMON
};

pub static POLEMOS_MAINSLOT: Mainslot =
    Mainslot { gear: Gear { name: "Polemos", ..PIECE }, cost: 4, stats: &[], actions: &[&POLEMOS] };
pub static POLEMOS: Action = Action {
    label: "Polemos",
    mainslot: Some(&POLEMOS_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: FUSION,
    scaling: Scaling::Atk,
    bullets: &[
        blow(50, 0, 4104.0, &[(Kind::Energy, 57.0)]),
        blow(75, 0, 1094.0, &[(Kind::Energy, 15.0)]),
        blow(81, 0, 1094.0, &[(Kind::Energy, 15.0)]),
        blow(87, 0, 1094.0, &[(Kind::Energy, 15.0)]),
        blow(93, 0, 1094.0, &[(Kind::Energy, 15.0)]),
        blow(99, 0, 1094.0, &[(Kind::Energy, 15.0)]),
        blow(105, 0, 1094.0, &[(Kind::Energy, 15.0)]),
        blow(134, 0, 17784.0, &[(Kind::Energy, 247.0)]),
    ],
    gear: Gear { at_cast: &[Change { gives: &[next(&POLEMOS_HANDOFF)], ..CHANGE }], ..BUFF },
    ..SUMMON
};
pub static POLEMOS_HANDOFF: Gear =
    Gear { name: "Polemos: Outro", duration: Duration::Frames(60 * 15), stats: &[(BonusAtk, 10.0, ANY)], ..BUFF };

static THORNS_TRUCE: Gear = Gear { name: "Thorns of Ambition: Truce", duration: Duration::Frames(60 * 10), ..BUFF };
static THORNS_GREED: Gear = Gear { name: "Thorns of Ambition: Greed", duration: Duration::Frames(60 * 10), ..BUFF };
pub static THORNS_OF_AMBITION: Sonata = Sonata {
    five: Gear {
        name: "Thorns of Ambition 5pc",
        at_cast: &[Change {
            when: Trigger::All(&[
                Trigger::Cast(&[Cast::Outro]),
                Trigger::Held(&THORNS_TRUCE),
                Trigger::Held(&THORNS_GREED),
            ]),
            takes: &[own(&THORNS_TRUCE), own(&THORNS_GREED)],
            gives: &[next(&THORNS_OF_AMBITION_HANDOFF)],
            ..CHANGE
        }],
        grants: &[
            Change { when: Trigger::Applied(&[&HEALS]), gives: &[own(&THORNS_TRUCE)], ..CHANGE },
            Change { when: Trigger::Inflicts(&[&CONCORD_SHIFTING]), gives: &[own(&THORNS_GREED)], ..CHANGE },
        ],
        ..PIECE
    },
    two: Gear { name: "Thorns of Ambition 2pc", stats: &[(DmgBonus, 10.0, FUSION)], ..PIECE },
    echoes: &[&POLEMOS_MAINSLOT],
    ..SONATA
};
pub static THORNS_OF_AMBITION_HANDOFF: Gear = Gear {
    name: "Thorns of Ambition 5pc (outro)",
    lost_on_swap: true,
    duration: Duration::Frames(60 * 15),
    stats: &[(BonusAtk, 40.0, ANY)],
    ..BUFF
};

pub static VOW_FOR_TOMORROW_ECHO_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Vow for Tomorrow Echo", ..PIECE },
    cost: 4,
    stats: &[(ER, 10.0, ANY)],
    actions: &[&VOW_FOR_TOMORROW_ECHO],
};
pub static VOW_FOR_TOMORROW_ECHO: Action = Action {
    label: "Vow for Tomorrow Echo",
    mainslot: Some(&VOW_FOR_TOMORROW_ECHO_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: SPECTRO,
    scaling: Scaling::Hp,
    bullets: &[
        blow(0, 0, 940.0, &[(Kind::Energy, 209.0)]),
        blow(15, 0, 128.0, &[(Kind::Energy, 28.0)]),
        blow(29, 0, 128.0, &[(Kind::Energy, 28.0)]),
        blow(40, 0, 128.0, &[(Kind::Energy, 28.0)]),
        blow(54, 0, 128.0, &[(Kind::Energy, 28.0)]),
        blow(62, 0, 128.0, &[(Kind::Energy, 28.0)]),
        blow(69, 0, 128.0, &[(Kind::Energy, 28.0)]),
    ],
    ..INSTA_SUMMON
};

static VOW_DUSK: Gear = Gear { name: "Vow for Tomorrow: Dusk", duration: Duration::Frames(60 * 3), ..BUFF };
static VOW_DAWN: Gear = Gear { name: "Vow for Tomorrow: Dawn", duration: Duration::Frames(60 * 3), ..BUFF };
pub static VOW_FOR_TOMORROW_TEAM: Gear =
    Gear { name: "Vow for Tomorrow 5pc", duration: Duration::Frames(60 * 30), stats: &[(DmgBonus, 25.0, ANY)], ..BUFF };
const VOW_DAWN_AND_DUSK: Change = Change {
    when: Trigger::All(&[Trigger::Held(&VOW_DUSK), Trigger::Held(&VOW_DAWN)]),
    takes: &[own(&VOW_DUSK), own(&VOW_DAWN)],
    gives: &[team(&VOW_FOR_TOMORROW_TEAM)],
    ..CHANGE
};
pub static VOW_FOR_TOMORROW: Sonata = Sonata {
    five: Gear {
        name: "Vow for Tomorrow 5pc",
        grants: &[
            Change { when: Trigger::Applied(&[&HEALS]), gives: &[own(&VOW_DUSK)], ..CHANGE },
            Change { when: Trigger::Applied(&[&HP_LOSS]), gives: &[own(&VOW_DAWN)], ..CHANGE },
        ],
        after_hit: &[VOW_DAWN_AND_DUSK],
        at_end: &[VOW_DAWN_AND_DUSK],
        ..PIECE
    },
    two: Gear { name: "Vow for Tomorrow 2pc", stats: &[(HealingBonus, 10.0, ANY)], ..PIECE },
    echoes: &[&VOW_FOR_TOMORROW_ECHO_MAINSLOT],
    ..SONATA
};
