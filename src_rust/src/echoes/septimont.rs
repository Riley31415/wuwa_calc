use super::echo::*;
use super::rinascita::NM_HECATE_MAINSLOT;
use crate::engine::prelude::*;

pub static DREAM_OF_THE_LOST: Sonata = Sonata {
    three: Gear {
        name: "Dream of the Lost 3pc",
        stats: &[(CritRate, 20.0, ANY), (DmgBonus, 35.0, ECHO)],
        when: Trigger::If(|f| f.me().resonator.max_energy == 0.0),
        ..PIECE
    },
    echoes: &[&NM_HECATE_MAINSLOT, &FENRICO_MAINSLOT],
    ..SONATA
};

pub static FALSE_SOVEREIGN_MAINSLOT: Mainslot = Mainslot {
    gear: Gear {
        name: "False Sovereign",
        at_cast: &[Change { when: Trigger::Cast(&[Cast::Intro]), plays: &[&FALSE_SOVEREIGN_INTRO], ..CHANGE }],
        ..PIECE
    },
    cost: 4,
    stats: &[(DmgBonus, 12.0, ELECTRO), (DmgBonus, 12.0, HEAVY)],
    actions: &[&FALSE_SOVEREIGN],
};
pub static FALSE_SOVEREIGN: Action = Action {
    label: "False Sovereign",
    mainslot: Some(&FALSE_SOVEREIGN_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    field_frames: Some(70),
    blocks: Blocks { morph: Some(52), arrival: Some(60), ..BLOCKS },
    cooldown: Some(60 * 8),
    charges: 2,
    element: ELECTRO,
    scaling: Scaling::Atk,
    bullets: &[
        blow(25, 6, 5535.0, &[(Kind::Energy, 76.0)]),
        blow(31, 12, 5535.0, &[(Kind::Energy, 76.0)]),
        blow(40, 21, 5535.0, &[(Kind::Energy, 76.0)]),
        blow(48, 29, 5535.0, &[(Kind::Energy, 76.0)]),
    ],
    ..transform(52, None)
};
pub static FALSE_SOVEREIGN_INTRO: Action = Action {
    label: "Echo - False Sovereign (Intro)",
    element: ELECTRO,
    scaling: Scaling::Atk,
    kind: Some(ECHO),
    bullets: &[blow(80, 0, 40500.0, &[])],
    ..ACTION
};

pub static CROWN_STACKS: Gear = Gear {
    name: "Crown of Valor",
    max_stacks: 5,
    duration: Duration::Frames(60 * 4),
    stats: &[(BonusAtk, 6.0, ANY), (CritDmg, 4.0, ANY)],
    per_stack: true,
    ..BUFF
};
pub static COV: Sonata = Sonata {
    three: Gear {
        name: "Crown of Valor 3pc",
        grants: &[Change { when: Trigger::Applied(&[&SHIELD]), gives: &[own(&CROWN_STACKS).each()], ..CHANGE }],
        ..PIECE
    },
    echoes: &[&FALSE_SOVEREIGN_MAINSLOT, &MYA_MAINSLOT],
    ..SONATA
};

pub static MYA_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Lady of the Sea", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, LIBERATION), (DmgBonus, 12.0, AERO)],
    actions: &[&MYA],
};
pub static MYA: Action = Action {
    label: "Lady of the Sea",
    mainslot: Some(&MYA_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: AERO,
    scaling: Scaling::Atk,
    bullets: &[
        blow(44, 0, 1368.0, &[(Kind::Energy, 19.0)]),
        blow(44, 0, 1368.0, &[(Kind::Energy, 19.0)]),
        blow(56, 0, 1368.0, &[(Kind::Energy, 19.0)]),
        blow(56, 0, 1368.0, &[(Kind::Energy, 19.0)]),
        blow(68, 0, 1368.0, &[(Kind::Energy, 19.0)]),
        blow(68, 0, 1368.0, &[(Kind::Energy, 19.0)]),
        blow(80, 0, 1368.0, &[(Kind::Energy, 19.0)]),
        blow(80, 0, 1368.0, &[(Kind::Energy, 19.0)]),
        blow(92, 0, 1368.0, &[(Kind::Energy, 19.0)]),
        blow(92, 0, 1368.0, &[(Kind::Energy, 19.0)]),
        blow(104, 0, 16416.0, &[(Kind::Energy, 228.0)]),
    ],
    ..SUMMON
};

pub static LIONESS_OF_GLORY_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Lioness of Glory", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, LIBERATION), (DmgBonus, 12.0, FUSION)],
    actions: &[&LIONESS_OF_GLORY],
};
pub static LIONESS_OF_GLORY: Action = Action {
    label: "Lioness of Glory",
    mainslot: Some(&LIONESS_OF_GLORY_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: FUSION,
    scaling: Scaling::Atk,
    bullets: &[blow(67, 0, 8208.0, &[(Kind::Energy, 114.0)]), blow(154, 0, 19152.0, &[(Kind::Energy, 266.0)])],
    ..SUMMON
};

pub static CLAWPRINT_TEAM: Gear = Gear {
    name: "Flaming Clawprint 5pc (team)",
    duration: Duration::Frames(60 * 35),
    stats: &[(DmgBonus, 15.0, FUSION)],
    ..BUFF
};
pub static CLAWPRINT_LIBERATION: Gear = Gear {
    name: "Flaming Clawprint 5pc",
    duration: Duration::Frames(60 * 35),
    stats: &[(DmgBonus, 20.0, LIBERATION)],
    ..BUFF
};
pub static CLAWPRINT: Sonata = Sonata {
    five: Gear {
        name: "Flaming Clawprint 5pc",
        grants: &[Change {
            when: Trigger::Cast(&[Cast::Liberation]),
            gives: &[team(&CLAWPRINT_TEAM), own(&CLAWPRINT_LIBERATION)],
            ..CHANGE
        }],
        ..PIECE
    },
    two: Gear { name: "Flaming Clawprint 2pc", stats: &[(DmgBonus, 10.0, FUSION)], ..PIECE },
    echoes: &[&LIONESS_OF_GLORY_MAINSLOT, &CORROSAURUS_MAINSLOT],
    ..SONATA
};

pub static CORROSAURUS_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Corrosaurus", ..PIECE },
    cost: 3,
    stats: &[(DmgBonus, 12.0, FUSION), (DmgBonus, 20.0, ECHO)],
    actions: &[&CORROSAURUS],
};
pub static CORROSAURUS: Action = Action {
    label: "Corrosaurus",
    mainslot: Some(&CORROSAURUS_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: FUSION,
    scaling: Scaling::Atk,
    bullets: &[blow(66, 0, 27360.0, &[(Kind::Energy, 380.0)])],
    ..SUMMON
};

pub static FLAMEWING_SHADOW_ECHO: Gear = Gear {
    name: "Flamewing's Shadow 3pc (echo)",
    duration: Duration::Frames(60 * 6),
    stats: &[(CritRate, 20.0, HEAVY)],
    ..BUFF
};
pub static FLAMEWING_SHADOW_HEAVY: Gear = Gear {
    name: "Flamewing's Shadow 3pc (heavy)",
    duration: Duration::Frames(60 * 6),
    stats: &[(CritRate, 20.0, ECHO)],
    ..BUFF
};
pub static FLAMEWING_SHADOW: Sonata = Sonata {
    three: Gear {
        name: "Flamewing's Shadow 3pc",
        after_hit: &[
            Change { when: Trigger::Type(&[ECHO]), gives: &[own(&FLAMEWING_SHADOW_ECHO)], ..CHANGE },
            Change { when: Trigger::Type(&[HEAVY]), gives: &[own(&FLAMEWING_SHADOW_HEAVY)], ..CHANGE },
        ],
        stats: &[(DmgBonus, 16.0, FUSION)],
        when: Trigger::All(&[Trigger::Held(&FLAMEWING_SHADOW_ECHO), Trigger::Held(&FLAMEWING_SHADOW_HEAVY)]),
        ..PIECE
    },
    echoes: &[&THRENODIAN_LEVIATHAN_MAINSLOT, &CORROSAURUS_MAINSLOT],
    ..SONATA
};

pub static FENRICO_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Reminiscence: Fenrico", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, AERO), (DmgBonus, 12.0, HEAVY)],
    actions: &[&FENRICO],
};
pub static FENRICO: Action = Action {
    label: "Reminiscence: Fenrico",
    mainslot: Some(&FENRICO_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 20),
    element: AERO,
    scaling: Scaling::Atk,
    bullets: &[blow(65, 0, 27360.0, &[(Kind::Energy, 380.0)])],
    ..SUMMON
};

pub static LAW_OF_HARMONY_SELF: Gear =
    Gear { name: "Law of Harmony", duration: Duration::Frames(60 * 4), stats: &[(DmgBonus, 30.0, HEAVY)], ..BUFF };
pub static LAW_OF_HARMONY_TEAM: Gear = Gear {
    name: "Law of Harmony (team)",
    max_stacks: 4,
    duration: Duration::Frames(60 * 30),
    apply: Some(|f, row| row.add(DmgBonus, 4.0 * f.team_stacks(&LAW_OF_HARMONY_TEAM) as f64, ECHO)),
    lost_with_it: &[&LAW_OF_HARMONY_ECHOES],
    ..BUFF
};
static LAW_OF_HARMONY_ECHOES: Gear = BUFF;
pub static LAW_OF_HARMONY: Sonata = Sonata {
    three: Gear {
        name: "Law of Harmony 3pc",
        on_cast: Some(|f| {
            let team = f.team();
            if f.casting(Cast::Echo)
                && (f.team_stacks(&LAW_OF_HARMONY_TEAM) >= 4 || f.first_echo_on(team, &LAW_OF_HARMONY_ECHOES))
            {
                f.apply_on(team, &LAW_OF_HARMONY_TEAM, 1);
            }
        }),
        grants: &[Change { when: Trigger::Cast(&[Cast::Echo]), gives: &[own(&LAW_OF_HARMONY_SELF)], ..CHANGE }],
        ..PIECE
    },
    echoes: &[&FENRICO_MAINSLOT],
    ..SONATA
};

pub static THRENODIAN_LEVIATHAN_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Reminiscence: Threnodian - Leviathan", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, HAVOC), (DmgBonus, 12.0, LIBERATION)],
    actions: &[&THRENODIAN_LEVIATHAN],
};
pub static THRENODIAN_LEVIATHAN: Action = Action {
    label: "Reminiscence: Leviathan",
    mainslot: Some(&THRENODIAN_LEVIATHAN_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 25),
    element: HAVOC,
    scaling: Scaling::Atk,
    bullets: &[
        Bullet {
            on_hit: Some(|f| {
                f.cancel(&[&CORE_OF_COLLAPSE]);
                f.queue(&CORE_OF_COLLAPSE);
            }),
            ..blow(19, 0, 13104.0, &[(Kind::Energy, 91.0)])
        },
        blow(91, 0, 13104.0, &[(Kind::Energy, 91.0)]),
    ],
    ..PSEUDO_TRANSFORM
};
pub static CORE_OF_COLLAPSE: Action = Action {
    label: "Echo - Core of Collapse",
    element: HAVOC,
    scaling: Scaling::Atk,
    kind: Some(ECHO),
    bullets: &[
        blow(30, 30, 2457.0, &[(Kind::Energy, 17.0)]),
        blow(60, 60, 2457.0, &[(Kind::Energy, 17.0)]),
        blow(90, 90, 2457.0, &[(Kind::Energy, 17.0)]),
        blow(120, 120, 2457.0, &[(Kind::Energy, 17.0)]),
        blow(150, 150, 2457.0, &[(Kind::Energy, 17.0)]),
        blow(180, 180, 2457.0, &[(Kind::Energy, 17.0)]),
        blow(210, 210, 2457.0, &[(Kind::Energy, 17.0)]),
        blow(240, 240, 2457.0, &[(Kind::Energy, 17.0)]),
    ],
    gear: Gear { stats: &[(DmgBonus, 100.0, ANY)], when: Trigger::Enemy(&HAVOC_BANE), ..BUFF },
    ..ACTION
};

pub static THREAD_OF_SEVERED_FATE: Sonata = Sonata {
    three: Gear {
        name: "Thread of Severed Fate 3pc",
        // No grant: those run on the wearer's own presses alone, and Chisa's Unseen Snare inflicts Bane off field too.
        every_hit: Some(|f| {
            if f.applied_by(&HAVOC_BANE, f.who) > 0 {
                f.apply(&THREAD_OF_SEVERED_FATE_BUFF, 1);
            }
        }),
        ..PIECE
    },
    echoes: &[&THRENODIAN_LEVIATHAN_MAINSLOT],
    ..SONATA
};
pub static THREAD_OF_SEVERED_FATE_BUFF: Gear = Gear {
    name: "Thread of Severed Fate",
    duration: Duration::Frames(60 * 5),
    stats: &[(BonusAtk, 20.0, ANY), (DmgBonus, 30.0, LIBERATION)],
    ..BUFF
};
