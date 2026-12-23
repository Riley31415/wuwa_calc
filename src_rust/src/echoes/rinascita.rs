use super::echo::*;
use super::jinzhou::NM_TEMPEST_MEPHIS_MAINSLOT;
use crate::engine::prelude::*;

pub static SENTRY_CONSTRUCT_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Sentry Construct", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, GLACIO), (DmgBonus, 12.0, SKILL)],
    actions: &[&SENTRY_CONSTRUCT],
};
pub static SENTRY_CONSTRUCT: Action = Action {
    label: "Sentry Construct",
    mainslot: Some(&SENTRY_CONSTRUCT_MAINSLOT.gear),
    end_position: Some(Position::Grounded),
    cooldown: Some(60 * 25),
    element: GLACIO,
    scaling: Scaling::Atk,
    bullets: &[blow(50, 31, 40500.0, &[(Kind::Energy, 562.0)])],
    ..transform(94, Some(84))
};

pub static FROSTY_RESOLVE_GLACIO: Gear = Gear {
    name: "Frosty Resolve 5pc: Glacio",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 22.5, GLACIO)],
    ..BUFF
};
pub static FROSTY_RESOLVE_SKILL_DMG: Gear = Gear {
    name: "Frosty Resolve 5pc: Resonance Skill",
    max_stacks: 2,
    duration: Duration::Frames(60 * 5),
    stats: &[(DmgBonus, 18.0, SKILL)],
    per_stack: true,
    ..BUFF
};
pub static FROSTY_RESOLVE: Sonata = Sonata {
    five: Gear {
        name: "Frosty Resolve 5pc",
        grants: &[
            Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&FROSTY_RESOLVE_GLACIO)], ..CHANGE },
            Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&FROSTY_RESOLVE_SKILL_DMG)], ..CHANGE },
        ],
        ..PIECE
    },
    two: Gear { name: "Frosty Resolve 2pc", stats: &[(DmgBonus, 12.0, SKILL)], ..PIECE },
    echoes: &[&SENTRY_CONSTRUCT_MAINSLOT, &NM_LAMPY_MAINSLOT],
    ..SONATA
};

pub static NM_HERON_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Nightmare: Impermanence Heron", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, HAVOC), (DmgBonus, 12.0, HEAVY)],
    actions: &[&NM_HERON],
};
pub static NM_HERON: Action = Action {
    label: "Nightmare: Impermanence Heron",
    mainslot: Some(&NM_HERON_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 25),
    element: HAVOC,
    scaling: Scaling::Atk,
    bullets: &[
        nm_heron_blow(11, 0),
        nm_heron_blow(17, 0),
        nm_heron_blow(23, 4),
        nm_heron_blow(29, 10),
        nm_heron_blow(35, 16),
        nm_heron_blow(41, 22),
        nm_heron_blow(47, 28),
        nm_heron_blow(53, 34),
        nm_heron_blow(59, 40),
        nm_heron_blow(65, 46),
    ],
    ..transform(123, Some(113))
};
const fn nm_heron_blow(at: i32, commit: i32) -> Bullet {
    blow(at, commit, 4050.0, &[(Kind::Energy, 56.0)])
}

pub static LORELEI_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Lorelei", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, HAVOC), (DmgBonus, 12.0, BASIC)],
    actions: &[&LORELEI],
};
pub static LORELEI: Action = Action {
    label: "Lorelei",
    mainslot: Some(&LORELEI_MAINSLOT.gear),
    end_position: Some(Position::Grounded),
    cooldown: Some(60 * 25),
    element: HAVOC,
    scaling: Scaling::Atk,
    bullets: &[blow(49, 30, 40500.0, &[(Kind::Energy, 562.0)])],
    ..transform(122, Some(112))
};

pub static MIDNIGHT_VEIL_BURST: Action = Action {
    label: "Outro - Midnight Veil",
    element: HAVOC,
    scaling: Scaling::Atk,
    kind: Some(OUTRO),
    bullets: &[blow(0, 0, 48000.0, &[])],
    ..ACTION
};
pub static MIDNIGHT_VEIL_HANDOFF: Gear = Gear {
    name: "Midnight Veil 5pc (outro)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 15.0, HAVOC)],
    ..BUFF
};
pub static MIDNIGHT_VEIL: Sonata = Sonata {
    five: Gear {
        name: "Midnight Veil 5pc",
        at_cast: &[Change {
            when: Trigger::Cast(&[Cast::Outro]),
            gives: &[next(&MIDNIGHT_VEIL_HANDOFF)],
            plays: &[&MIDNIGHT_VEIL_BURST],
            ..CHANGE
        }],
        ..PIECE
    },
    two: Gear { name: "Midnight Veil 2pc", stats: &[(DmgBonus, 10.0, HAVOC)], ..PIECE },
    echoes: &[&LORELEI_MAINSLOT, &NM_HERON_MAINSLOT],
    ..SONATA
};

pub static DRAGON_OF_DIRGE_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Dragon of Dirge", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, FUSION), (DmgBonus, 12.0, BASIC)],
    actions: &[&DRAGON_OF_DIRGE],
};
pub static DRAGON_OF_DIRGE: Action = Action {
    label: "Dragon of Dirge",
    mainslot: Some(&DRAGON_OF_DIRGE_MAINSLOT.gear),
    end_position: Some(Position::Midair),
    cooldown: Some(60 * 25),
    element: FUSION,
    scaling: Scaling::Atk,
    bullets: &[
        dragon_of_dirge_blow(46),
        dragon_of_dirge_blow(76),
        dragon_of_dirge_blow(106),
        dragon_of_dirge_blow(137),
        dragon_of_dirge_blow(167),
        dragon_of_dirge_blow(197),
        dragon_of_dirge_blow(226),
        dragon_of_dirge_blow(256),
        dragon_of_dirge_blow(287),
        dragon_of_dirge_blow(317),
        dragon_of_dirge_blow(346),
    ],
    ..transform(108, Some(108))
};
const fn dragon_of_dirge_blow(at: i32) -> Bullet {
    blow(at, 27, 3681.0, &[(Kind::Energy, 51.0)])
}

pub static TIDEBREAKING: Sonata = Sonata {
    five: Gear {
        name: "Tidebreaking Courage 5pc",
        stats: &[(BonusAtk, 15.0, ANY)],
        convert: Some(|_, row| {
            if row.get(ER) >= 250.0 {
                row.add(DmgBonus, 30.0, ANY);
            }
        }),
        ..PIECE
    },
    two: Gear { name: "Tidebreaking Courage 2pc", stats: &[(ER, 10.0, ANY)], ..PIECE },
    echoes: &[&DRAGON_OF_DIRGE_MAINSLOT],
    ..SONATA
};

pub static NM_HECATE_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Nightmare: Hecate", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, HAVOC), (DmgBonus, 20.0, ECHO)],
    actions: &[&NM_HECATE],
};
pub static NM_HECATE: Action = Action {
    label: "Nightmare: Hecate",
    mainslot: Some(&NM_HECATE_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 25),
    field_frames: Some(69),
    blocks: Blocks { morph: Some(43), arrival: Some(59), ..BLOCKS },
    element: HAVOC,
    scaling: Scaling::Atk,
    bullets: &[
        blow(7, 0, 15239.0, &[(Kind::Energy, 105.0)]),
        blow(35, 16, 15239.0, &[(Kind::Energy, 105.0)]),
        blow(40, 21, 15239.0, &[(Kind::Energy, 105.0)]),
    ],
    ..transform(43, None)
};

pub static NM_LAMPY_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Nightmare: Lampylumen Myriad", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, GLACIO), (DmgBonus, 30.0, COORDINATED)],
    actions: &[&NM_LAMPY],
};
pub static NM_LAMPY: Action = Action {
    label: "Nightmare: Lampylumen Myriad",
    mainslot: Some(&NM_LAMPY_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: GLACIO,
    scaling: Scaling::Atk,
    bullets: &[blow(110, 0, 27360.0, &[(Kind::Energy, 380.0)])],
    ..SUMMON
};

pub static HECATE_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Hecate", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 40.0, COORDINATED)],
    actions: &[&HECATE],
};
pub static HECATE: Action = Action {
    label: "Hecate",
    mainslot: Some(&HECATE_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: HAVOC,
    scaling: Scaling::Atk,
    bullets: &[
        hecate_blow(0),
        hecate_blow(0),
        hecate_blow(0),
        hecate_blow(30),
        hecate_blow(30),
        hecate_blow(30),
        hecate_blow(60),
        hecate_blow(60),
        hecate_blow(60),
    ],
    ..INSTA_SUMMON
};
const fn hecate_blow(at: i32) -> Bullet {
    blow(at, 0, 4559.0, &[(Kind::Energy, 63.0)])
}

pub static EMPYREAN_ANTHEM: Sonata = Sonata {
    five: Gear {
        name: "Empyrean Anthem 5pc",
        stats: &[(DmgBonus, 80.0, COORDINATED)],
        // It takes a Coordinated crit: full uptime is assumed, so every Coordinated hit gives it.
        after_hit: &[Change { when: Trigger::Type(&[COORDINATED]), gives: &[team(&EMPYREAN_ANTHEM_TEAM)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Empyrean Anthem 2pc", stats: &[(ER, 10.0, ANY)], ..PIECE },
    echoes: &[&HECATE_MAINSLOT, &NM_TEMPEST_MEPHIS_MAINSLOT, &NM_LAMPY_MAINSLOT],
    ..SONATA
};
pub static EMPYREAN_ANTHEM_TEAM: Gear = Gear {
    name: "Empyrean Anthem 5pc",
    duration: Duration::Frames(60 * 4),
    stats: &[(BonusAtk, 20.0, ANY)],
    when: Trigger::Active,
    ..BUFF
};

pub static NM_KELPIE_MAINSLOT: Mainslot = Mainslot {
    gear: Gear {
        name: "Nightmare: Kelpie",
        at_cast: &[Change { when: Trigger::Cast(&[Cast::Outro]), plays: &[&NM_KELPIE_OUTRO], ..CHANGE }],
        ..PIECE
    },
    cost: 4,
    stats: &[(DmgBonus, 12.0, GLACIO), (DmgBonus, 12.0, AERO)],
    actions: &[&NM_KELPIE],
};
pub static NM_KELPIE: Action = Action {
    label: "Nightmare: Kelpie",
    mainslot: Some(&NM_KELPIE_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 25),
    element: GLACIO,
    scaling: Scaling::Atk,
    bullets: &[blow(91, 72, 40500.0, &[(Kind::Energy, 281.0)])],
    ..transform(139, Some(129))
};
pub static NM_KELPIE_OUTRO: Action = Action {
    label: "Echo - Nightmare: Kelpie (Outro)",
    element: AERO,
    scaling: Scaling::Atk,
    kind: Some(ECHO),
    bullets: &[blow(0, 0, 40500.0, &[(Kind::Energy, 281.0)])],
    ..ACTION
};

pub static GUSTS_OF_WELKIN_TEAM: Gear = Gear {
    name: "Gusts of Welkin 5pc (team)",
    duration: Duration::Frames(60 * 20),
    stats: &[(DmgBonus, 15.0, AERO)],
    ..BUFF
};
pub static GUSTS_OF_WELKIN_SELF: Gear =
    Gear { name: "Gusts of Welkin 5pc", duration: Duration::Frames(60 * 20), stats: &[(DmgBonus, 15.0, AERO)], ..BUFF };
pub static GUSTS_OF_WELKIN: Sonata = Sonata {
    five: Gear {
        name: "Gusts of Welkin 5pc",
        grants: &[Change {
            when: Trigger::Inflicts(&[&EROSION]),
            gives: &[team(&GUSTS_OF_WELKIN_TEAM), own(&GUSTS_OF_WELKIN_SELF)],
            ..CHANGE
        }],
        ..PIECE
    },
    two: Gear { name: "Gusts of Welkin 2pc", stats: &[(DmgBonus, 10.0, AERO)], ..PIECE },
    echoes: &[&FLEURDELYS_MAINSLOT, &NM_KELPIE_MAINSLOT, &CAPITANEUS_MAINSLOT],
    ..SONATA
};

const ROVER_AERO: u32 = 1406;
const CARTETHYIA: u32 = 1409;
pub static FLEURDELYS_MAINSLOT: Mainslot = Mainslot {
    gear: Gear {
        name: "Reminiscence: Fleurdelys",
        stats: &[(DmgBonus, 10.0, AERO)],
        when: Trigger::If(|f| matches!(f.me().resonator.id, ROVER_AERO | CARTETHYIA)),
        ..PIECE
    },
    cost: 4,
    stats: &[(DmgBonus, 10.0, AERO)],
    actions: &[&FLEURDELYS],
};
pub static FLEURDELYS: Action = Action {
    label: "Reminiscence: Fleurdelys",
    mainslot: Some(&FLEURDELYS_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: AERO,
    scaling: Scaling::Atk,
    bullets: &[
        fleurdelys_blow(68),
        fleurdelys_blow(77),
        fleurdelys_blow(86),
        fleurdelys_blow(95),
        fleurdelys_blow(104),
        fleurdelys_blow(113),
        fleurdelys_blow(122),
        fleurdelys_blow(131),
        blow(152, 0, 13680.0, &[(Kind::Energy, 190.0)]),
    ],
    ..SUMMON
};
const fn fleurdelys_blow(at: i32) -> Bullet {
    blow(at, 0, 2736.0, &[(Kind::Energy, 38.0)])
}

pub static WINDWARD: Sonata = Sonata {
    five: Gear {
        name: "Windward Pilgrimage 5pc",
        after_hit: &[Change { when: Trigger::Enemy(&EROSION), gives: &[own(&WINDWARD_BUFF)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Windward Pilgrimage 2pc", stats: &[(DmgBonus, 10.0, AERO)], ..PIECE },
    echoes: &[&FLEURDELYS_MAINSLOT, &NM_KELPIE_MAINSLOT, &CAPITANEUS_MAINSLOT],
    ..SONATA
};
pub static WINDWARD_BUFF: Gear = Gear {
    name: "Windward Pilgrimage 5pc",
    duration: Duration::Frames(60 * 10),
    stats: &[(CritRate, 10.0, ANY), (DmgBonus, 30.0, AERO)],
    ..BUFF
};

pub static CAPITANEUS_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Capitaneus", ..PIECE },
    cost: 3,
    stats: &[(DmgBonus, 12.0, SPECTRO), (DmgBonus, 12.0, HEAVY)],
    actions: &[&CAPITANEUS],
};
pub static CAPITANEUS: Action = Action {
    label: "Capitaneus",
    mainslot: Some(&CAPITANEUS_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 20),
    element: SPECTRO,
    scaling: Scaling::Atk,
    bullets: &[
        blow(86, 0, 11880.0, &[(Kind::Energy, 165.0)]),
        blow(87, 0, 5940.0, &[(Kind::Energy, 82.0)]),
        blow(87, 0, 5940.0, &[(Kind::Energy, 82.0)]),
        blow(87, 0, 5940.0, &[(Kind::Energy, 82.0)]),
        blow(87, 0, 5940.0, &[(Kind::Energy, 82.0)]),
    ],
    ..SUMMON
};

pub static NM_MOURNING_AIX_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Nightmare: Mourning Aix", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, SPECTRO)],
    actions: &[&NM_MOURNING_AIX],
};
pub static NM_MOURNING_AIX: Action = Action {
    label: "Nightmare: Mourning Aix",
    mainslot: Some(&NM_MOURNING_AIX_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: SPECTRO,
    scaling: Scaling::Atk,
    bullets: &[blow(125, 0, 27360.0, &[(Kind::Energy, 380.0)])],
    gear: Gear { stats: &[(DmgBonus, 100.0, ANY)], when: Trigger::Enemy(&FRAZZLE), ..BUFF },
    ..SUMMON
};

pub static ETERNAL_RADIANCE_CRIT: Gear = Gear {
    name: "Eternal Radiance 5pc (frazzle)",
    duration: Duration::Frames(60 * 15),
    stats: &[(CritRate, 20.0, ANY)],
    ..BUFF
};
pub static ETERNAL_RADIANCE_SPECTRO: Gear = Gear {
    name: "Eternal Radiance 5pc (10 stacks)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 15.0, SPECTRO)],
    ..BUFF
};
pub static ETERNAL_RADIANCE: Sonata = Sonata {
    five: Gear {
        name: "Eternal Radiance 5pc",
        grants: &[
            Change { when: Trigger::Applied(&[&FRAZZLE, &EMBER]), gives: &[own(&ETERNAL_RADIANCE_CRIT)], ..CHANGE },
            Change {
                when: Trigger::Inflicting(|f| {
                    f.bullet.is_some() && f.enemy_stacks(&FRAZZLE).max(f.enemy_stacks(&EMBER)) >= 10
                }),
                gives: &[own(&ETERNAL_RADIANCE_SPECTRO)],
                ..CHANGE
            },
        ],
        ..PIECE
    },
    two: Gear { name: "Eternal Radiance 2pc", stats: &[(DmgBonus, 10.0, SPECTRO)], ..PIECE },
    echoes: &[&NM_MOURNING_AIX_MAINSLOT, &CAPITANEUS_MAINSLOT],
    ..SONATA
};
