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
pub static BELL_BORNE_SHIELD: Gear = Gear {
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
pub static HERON_HANDOFF: Gear = Gear {
    name: "Impermanence Heron: Outro",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, ANY)],
    ..BUFF
};

pub static STONEWALL_BRACER_MAINSLOT: Mainslot =
    Mainslot { gear: Gear { name: "Stonewall Bracer", ..PIECE }, cost: 3, stats: &[], actions: &[&STONEWALL_BRACER_1] };
pub static STONEWALL_BRACER_1: Action = Action {
    label: "Stonewall Bracer 1",
    mainslot: Some(&STONEWALL_BRACER_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 15),
    element: PHYSICAL,
    scaling: Scaling::Atk,
    bullets: &[blow(0, 0, 11264.0, &[(Kind::Energy, 176.0)]), blow(34, 15, 16896.0, &[(Kind::Energy, 264.0)])],
    gear: Gear { on_cast: Some(gain_shield), ..BUFF },
    ..transform(64, Some(54))
};

pub static MOONLIT_CLOUDS: Sonata = Sonata {
    five: Gear {
        name: "Moonlit Clouds 5pc",
        grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&MOONLIT_CLOUDS_HANDOFF)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Moonlit Clouds 2pc", stats: &[(ER, 10.0, ANY)], ..PIECE },
    echoes: &[&HERON_MAINSLOT, &BELL_BORNE_GEOCHELONE_MAINSLOT, &STONEWALL_BRACER_MAINSLOT],
    ..SONATA
};
pub static MOONLIT_CLOUDS_HANDOFF: Gear = Gear {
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
    echoes: &[&FALLACY_MAINSLOT, &BELL_BORNE_GEOCHELONE_MAINSLOT, &STONEWALL_BRACER_MAINSLOT],
    ..SONATA
};
pub static REJUVENATING_TEAM: Gear = Gear {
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
    echoes: &[&NM_INFERNO_RIDER_MAINSLOT, &INFERNO_RIDER_MAINSLOT],
    ..SONATA
};
pub static MOLTEN_RIFT_BUFF: Gear =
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

pub static INFERNO_RIDER_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Inferno Rider", ..PIECE },
    cost: 4,
    stats: &[],
    actions: &[&INFERNO_RIDER_1, &INFERNO_RIDER_2, &INFERNO_RIDER_3],
};
const fn inferno_rider(end: i32) -> Action {
    Action {
        mainslot: Some(&INFERNO_RIDER_MAINSLOT.gear),
        cast_position: Some(Position::Grounded),
        element: FUSION,
        scaling: Scaling::Atk,
        ..transform(end, Some(end - 10))
    }
}
pub static INFERNO_RIDER_1: Action = Action {
    label: "Inferno Rider 1",
    anim_priority: Some(&[(0, 5), (19, 4), (59, 5)]),
    cooldown: Some(60 * 20),
    bullets: &[blow(15, 0, 24240.0, &[(Kind::Energy, 378.0)])],
    ..inferno_rider(69)
};
pub static INFERNO_RIDER_2: Action = Action {
    label: "Inferno Rider 2",
    after: &[&INFERNO_RIDER_1],
    anim_priority: Some(&[(0, 5), (33, 4), (87, 5)]),
    bullets: &[blow(24, 5, 28280.0, &[(Kind::Energy, 441.0)])],
    ..inferno_rider(97)
};
pub static INFERNO_RIDER_3: Action = Action {
    label: "Inferno Rider 3",
    after: &[&INFERNO_RIDER_2],
    bullets: &[blow(59, 40, 28280.0, &[(Kind::Energy, 441.0)])],
    gear: Gear { at_end: &[Change { gives: &[own(&INFERNO_RIDER_WINDOW)], ..CHANGE }], ..BUFF },
    ..inferno_rider(110)
};
pub static INFERNO_RIDER_WINDOW: Gear = Gear {
    name: "Inferno Rider",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, FUSION), (DmgBonus, 12.0, BASIC)],
    ..BUFF
};

pub static DREAMLESS_ABYSS: Gear =
    Gear { name: "Dreamless (Deadening Abyss)", duration: Duration::Frames(60 * 5), ..BUFF };
pub static DREAMLESS_MAINSLOT: Mainslot = Mainslot {
    gear: Gear {
        name: "Dreamless",
        grants: &[Change {
            when: Trigger::All(&[Trigger::Cast(&[Cast::Liberation]), Trigger::If(|f| f.me().resonator.id == 1604)]),
            gives: &[own(&DREAMLESS_ABYSS)],
            ..CHANGE
        }],
        ..PIECE
    },
    cost: 4,
    stats: &[],
    actions: &[&DREAMLESS],
};
pub static DREAMLESS: Action = Action {
    label: "Dreamless",
    mainslot: Some(&DREAMLESS_MAINSLOT.gear),
    end_position: Some(Position::Grounded),
    cooldown: Some(60 * 20),
    element: HAVOC,
    scaling: Scaling::Atk,
    bullets: &[
        blow(31, 12, 5408.0, &[(Kind::Energy, 84.0)]),
        blow(39, 20, 5408.0, &[(Kind::Energy, 84.0)]),
        blow(48, 29, 5408.0, &[(Kind::Energy, 84.0)]),
        blow(54, 35, 5408.0, &[(Kind::Energy, 84.0)]),
        blow(62, 43, 5408.0, &[(Kind::Energy, 84.0)]),
        blow(129, 110, 27040.0, &[(Kind::Energy, 422.0)]),
    ],
    gear: Gear { stats: &[(DmgBonus, 50.0, ANY)], when: Trigger::Held(&DREAMLESS_ABYSS), ..BUFF },
    ..transform(138, Some(128))
};

pub static NM_CROWNLESS_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Nightmare: Crownless", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, HAVOC), (DmgBonus, 12.0, BASIC)],
    actions: &[&NM_CROWNLESS],
};
static NM_CROWNLESS_FOLLOW_UP: Gear = Gear { name: "Nightmare: Crownless", duration: Duration::Frames(60 * 2), ..BUFF };
pub static NM_CROWNLESS: Action = Action {
    label: "Nightmare: Crownless",
    mainslot: Some(&NM_CROWNLESS_MAINSLOT.gear),
    end_position: Some(Position::Grounded),
    cooldown: Some(60 * 12),
    charges: 3,
    element: HAVOC,
    scaling: Scaling::Atk,
    bullets: &[blow(11, 0, 26460.0, &[(Kind::Energy, 367.0)])],
    gear: Gear {
        stats: &[(DmgBonus, 20.0, ANY)],
        when: Trigger::Held(&NM_CROWNLESS_FOLLOW_UP),
        after_hit: &[Change { gives: &[own(&NM_CROWNLESS_FOLLOW_UP)], ..CHANGE }],
        ..BUFF
    },
    ..transform(52, Some(42))
};

pub static CROWNLESS_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Crownless", ..PIECE },
    cost: 4,
    stats: &[],
    actions: &[&CROWNLESS_1, &CROWNLESS_2, &CROWNLESS_3, &CROWNLESS_4],
};
const fn crownless(end: i32) -> Action {
    Action {
        mainslot: Some(&CROWNLESS_MAINSLOT.gear),
        cast_position: Some(Position::Grounded),
        element: HAVOC,
        scaling: Scaling::Atk,
        ..transform(end, Some(end - 10))
    }
}
pub static CROWNLESS_1: Action = Action {
    label: "Crownless 1",
    anim_priority: Some(&[(0, 5), (30, 4), (76, 5)]),
    cooldown: Some(60 * 20),
    bullets: &[blow(10, 0, 13408.0, &[(Kind::Energy, 209.0)])],
    gear: Gear { at_cast: &[Change { gives: &[own(&CROWNLESS_WINDOW)], ..CHANGE }], ..BUFF },
    ..crownless(86)
};
pub static CROWNLESS_2: Action = Action {
    label: "Crownless 2",
    after: &[&CROWNLESS_1],
    anim_priority: Some(&[(0, 5), (30, 4), (97, 5)]),
    bullets: &[blow(21, 2, 13408.0, &[(Kind::Energy, 209.0)])],
    ..crownless(107)
};
pub static CROWNLESS_3: Action = Action {
    label: "Crownless 3",
    after: &[&CROWNLESS_2],
    anim_priority: Some(&[(0, 5), (27, 4), (64, 5)]),
    bullets: &[blow(8, 0, 10056.0, &[(Kind::Energy, 157.0)]), blow(20, 1, 10056.0, &[(Kind::Energy, 157.0)])],
    ..crownless(74)
};
pub static CROWNLESS_4: Action = Action {
    label: "Crownless 4",
    after: &[&CROWNLESS_3],
    bullets: &[
        blow(42, 23, 6704.0, &[(Kind::Energy, 104.0)]),
        blow(49, 30, 6704.0, &[(Kind::Energy, 104.0)]),
        blow(73, 54, 6704.0, &[(Kind::Energy, 104.0)]),
    ],
    ..crownless(105)
};
pub static CROWNLESS_WINDOW: Gear = Gear {
    name: "Crownless",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, HAVOC), (DmgBonus, 12.0, SKILL)],
    ..BUFF
};

pub static HAVOC_ECLIPSE: Sonata = Sonata {
    five: Gear {
        name: "Havoc Eclipse 5pc",
        grants: &[Change {
            when: Trigger::Cast(&[Cast::Basic, Cast::Heavy]),
            gives: &[own(&HAVOC_ECLIPSE_STACKS)],
            ..CHANGE
        }],
        ..PIECE
    },
    two: Gear { name: "Havoc Eclipse 2pc", stats: &[(DmgBonus, 10.0, HAVOC)], ..PIECE },
    echoes: &[&CROWNLESS_MAINSLOT, &DREAMLESS_MAINSLOT, &NM_CROWNLESS_MAINSLOT],
    ..SONATA
};
pub static HAVOC_ECLIPSE_STACKS: Gear = Gear {
    name: "Havoc Eclipse 5pc",
    max_stacks: 4,
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 7.5, HAVOC)],
    per_stack: true,
    ..BUFF
};

pub static LAMPYLUMEN_MYRIAD_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Lampylumen Myriad", ..PIECE },
    cost: 4,
    stats: &[],
    actions: &[&LAMPYLUMEN_MYRIAD_1, &LAMPYLUMEN_MYRIAD_2, &LAMPYLUMEN_MYRIAD_3],
};
const fn lampylumen_myriad(end: i32) -> Action {
    Action {
        mainslot: Some(&LAMPYLUMEN_MYRIAD_MAINSLOT.gear),
        cast_position: Some(Position::Grounded),
        element: GLACIO,
        scaling: Scaling::Atk,
        ..transform(end, Some(end - 10))
    }
}
pub static LAMPYLUMEN_MYRIAD_1: Action = Action {
    label: "Lampylumen Myriad 1",
    anim_priority: Some(&[(0, 5), (36, 4), (73, 5)]),
    cooldown: Some(60 * 20),
    bullets: &[blow(32, 13, 20016.0, &[(Kind::Energy, 312.0)])],
    gear: Gear { at_hit: &[Change { gives: &[own(&LAMPYLUMEN_MYRIAD_STACKS)], ..CHANGE }], ..BUFF },
    ..lampylumen_myriad(83)
};
pub static LAMPYLUMEN_MYRIAD_2: Action = Action {
    label: "Lampylumen Myriad 2",
    after: &[&LAMPYLUMEN_MYRIAD_1],
    anim_priority: Some(&[(0, 5), (48, 4), (94, 5)]),
    bullets: &[blow(46, 27, 20016.0, &[(Kind::Energy, 312.0)])],
    gear: Gear { at_hit: &[Change { gives: &[own(&LAMPYLUMEN_MYRIAD_STACKS)], ..CHANGE }], ..BUFF },
    ..lampylumen_myriad(104)
};
pub static LAMPYLUMEN_MYRIAD_3: Action = Action {
    label: "Lampylumen Myriad 3",
    after: &[&LAMPYLUMEN_MYRIAD_2],
    bullets: &[blow(48, 29, 26688.0, &[(Kind::Energy, 417.0)])],
    gear: Gear { at_hit: &[Change { gives: &[own(&LAMPYLUMEN_MYRIAD_STACKS)], ..CHANGE }], ..BUFF },
    ..lampylumen_myriad(89)
};
pub static LAMPYLUMEN_MYRIAD_STACKS: Gear = Gear {
    name: "Lampylumen Myriad",
    max_stacks: 3,
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 4.0, GLACIO), (DmgBonus, 4.0, SKILL)],
    per_stack: true,
    ..BUFF
};

pub static FREEZING_FROST: Sonata = Sonata {
    five: Gear {
        name: "Freezing Frost 5pc",
        grants: &[Change {
            when: Trigger::Cast(&[Cast::Basic, Cast::Heavy]),
            gives: &[own(&FREEZING_FROST_STACKS)],
            ..CHANGE
        }],
        ..PIECE
    },
    two: Gear { name: "Freezing Frost 2pc", stats: &[(DmgBonus, 10.0, GLACIO)], ..PIECE },
    echoes: &[&LAMPYLUMEN_MYRIAD_MAINSLOT],
    ..SONATA
};
pub static FREEZING_FROST_STACKS: Gear = Gear {
    name: "Freezing Frost 5pc",
    max_stacks: 3,
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 10.0, GLACIO)],
    per_stack: true,
    ..BUFF
};

pub static NM_FEILIAN_BERINGAL_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Nightmare: Feilian Beringal", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, AERO), (DmgBonus, 12.0, HEAVY)],
    actions: &[&NM_FEILIAN_BERINGAL],
};
pub static NM_FEILIAN_BERINGAL: Action = Action {
    label: "Nightmare: Feilian Beringal",
    mainslot: Some(&NM_FEILIAN_BERINGAL_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: AERO,
    scaling: Scaling::Atk,
    bullets: &[
        blow(93, 0, 16416.0, &[(Kind::Energy, 228.0)]),
        blow(115, 0, 2188.0, &[(Kind::Energy, 30.0)]),
        blow(145, 0, 2188.0, &[(Kind::Energy, 30.0)]),
        blow(175, 0, 2188.0, &[(Kind::Energy, 30.0)]),
        blow(205, 0, 2188.0, &[(Kind::Energy, 30.0)]),
        blow(235, 0, 2188.0, &[(Kind::Energy, 30.0)]),
    ],
    ..SUMMON
};

pub static FEILIAN_BERINGAL_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Feilian Beringal", ..PIECE },
    cost: 4,
    stats: &[],
    actions: &[&FEILIAN_BERINGAL_1, &FEILIAN_BERINGAL_2],
};
pub static FEILIAN_BERINGAL_1: Action = Action {
    label: "Feilian Beringal 1",
    mainslot: Some(&FEILIAN_BERINGAL_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 20),
    element: AERO,
    scaling: Scaling::Atk,
    bullets: &[blow(24, 5, 23184.0, &[(Kind::Energy, 362.0)])],
    ..transform(24, Some(24))
};
pub static FEILIAN_BERINGAL_2: Action = Action {
    label: "Feilian Beringal 2",
    mainslot: Some(&FEILIAN_BERINGAL_MAINSLOT.gear),
    after: &[&FEILIAN_BERINGAL_1],
    cast_position: Some(Position::Grounded),
    element: AERO,
    scaling: Scaling::Atk,
    bullets: &[blow(84, 65, 28336.0, &[(Kind::Energy, 442.0)])],
    gear: Gear { after_hit: &[Change { gives: &[own(&FEILIAN_BERINGAL_WINDOW)], ..CHANGE }], ..BUFF },
    ..transform(136, Some(126))
};
pub static FEILIAN_BERINGAL_WINDOW: Gear = Gear {
    name: "Feilian Beringal",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, AERO), (DmgBonus, 12.0, HEAVY)],
    ..BUFF
};

pub static SIERRA_GALE: Sonata = Sonata {
    five: Gear {
        name: "Sierra Gale 5pc",
        grants: &[Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&SIERRA_GALE_INTRO)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Sierra Gale 2pc", stats: &[(DmgBonus, 10.0, AERO)], ..PIECE },
    echoes: &[&FEILIAN_BERINGAL_MAINSLOT, &NM_FEILIAN_BERINGAL_MAINSLOT],
    ..SONATA
};
pub static SIERRA_GALE_INTRO: Gear =
    Gear { name: "Sierra Gale 5pc", duration: Duration::Frames(60 * 15), stats: &[(DmgBonus, 30.0, AERO)], ..BUFF };

pub static JUE_MAINSLOT: Mainslot =
    Mainslot { gear: Gear { name: "Jué", ..PIECE }, cost: 4, stats: &[], actions: &[&JUE] };
pub static JUE: Action = Action {
    label: "Jué",
    mainslot: Some(&JUE_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: SPECTRO,
    scaling: Scaling::Atk,
    bullets: &[
        blow(58, 0, 4864.0, &[(Kind::Energy, 76.0)]),
        blow(108, 0, 1946.0, &[(Kind::Energy, 30.0)]),
        blow(121, 0, 1946.0, &[(Kind::Energy, 30.0)]),
        blow(130, 0, 1946.0, &[(Kind::Energy, 30.0)]),
        blow(143, 0, 1946.0, &[(Kind::Energy, 30.0)]),
        blow(153, 0, 1946.0, &[(Kind::Energy, 30.0)]),
        blow(192, 0, 4864.0, &[(Kind::Energy, 76.0)]),
        blow(221, 0, 4864.0, &[(Kind::Energy, 76.0)]),
    ],
    gear: Gear {
        on_cast: Some(|f| f.cancel(&[&JUE_TICK])),
        at_cast: &[Change { gives: &[own(&JUE_BLESSING), own(&CAN_GLIDE)], plays: &[&JUE_TICK], ..CHANGE }],
        ..BUFF
    },
    ..SUMMON
};
pub static JUE_TICK: Action = Action {
    label: "Echo - Jué: Blessing of Time",
    element: SPECTRO,
    scaling: Scaling::Atk,
    kind: Some(SKILL),
    bullets: &{
        let mut every_second = [BULLET; 15];
        let mut k = 0;
        while k < every_second.len() {
            let at = 60 * (k as i32 + 1);
            every_second[k] = blow(at, at, 1600.0, &[]);
            k += 1;
        }
        every_second
    },
    ..ACTION
};
pub static JUE_BLESSING: Gear = Gear {
    name: "Jué: Blessing of Time",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 16.0, SKILL)],
    ..BUFF
};

pub static MOURNING_AIX_MAINSLOT: Mainslot =
    Mainslot { gear: Gear { name: "Mourning Aix", ..PIECE }, cost: 4, stats: &[], actions: &[&MOURNING_AIX] };
pub static MOURNING_AIX: Action = Action {
    label: "Mourning Aix",
    mainslot: Some(&MOURNING_AIX_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 20),
    element: SPECTRO,
    scaling: Scaling::Atk,
    bullets: &[blow(23, 4, 15744.0, &[(Kind::Energy, 246.0)]), blow(68, 49, 23616.0, &[(Kind::Energy, 369.0)])],
    gear: Gear { at_cast: &[Change { gives: &[own(&MOURNING_AIX_WINDOW)], ..CHANGE }], ..BUFF },
    ..transform(95, Some(85))
};
pub static MOURNING_AIX_WINDOW: Gear = Gear {
    name: "Mourning Aix",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, SPECTRO), (DmgBonus, 12.0, LIBERATION)],
    ..BUFF
};

pub static CELESTIAL_LIGHT: Sonata = Sonata {
    five: Gear {
        name: "Celestial Light 5pc",
        grants: &[Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&CELESTIAL_LIGHT_INTRO)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Celestial Light 2pc", stats: &[(DmgBonus, 10.0, SPECTRO)], ..PIECE },
    echoes: &[&MOURNING_AIX_MAINSLOT, &JUE_MAINSLOT],
    ..SONATA
};
pub static CELESTIAL_LIGHT_INTRO: Gear = Gear {
    name: "Celestial Light 5pc",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 30.0, SPECTRO)],
    ..BUFF
};

pub static MECH_ABOMINATION_MAINSLOT: Mainslot =
    Mainslot { gear: Gear { name: "Mech Abomination", ..PIECE }, cost: 4, stats: &[], actions: &[&MECH_ABOMINATION] };
pub static MECH_ABOMINATION: Action = Action {
    label: "Mech Abomination",
    mainslot: Some(&MECH_ABOMINATION_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 20),
    element: ELECTRO,
    scaling: Scaling::Atk,
    bullets: &[blow(0, 0, 4864.0, &[(Kind::Energy, 76.0)])],
    gear: Gear { at_hit: &[Change { gives: &[own(&MECH_ABOMINATION_ATK)], plays: &[&MECH_WASTE], ..CHANGE }], ..BUFF },
    ..PSEUDO_TRANSFORM
};
pub static MECH_WASTE: Action = Action {
    label: "Mech Abomination: Mech Waste",
    cast: Cast::Echo,
    element: ELECTRO,
    scaling: Scaling::Atk,
    kind: Some(OUTRO),
    bullets: &[blow(53, 53, 32000.0, &[(Kind::Energy, 152.0)]), blow(121, 121, 16000.0, &[])],
    ..ACTION
};
pub static MECH_ABOMINATION_ATK: Gear =
    Gear { name: "Mech Abomination", duration: Duration::Frames(60 * 15), stats: &[(BonusAtk, 12.0, ANY)], ..BUFF };

pub static LINGERING_TUNES: Sonata = Sonata {
    five: Gear {
        name: "Lingering Tunes 5pc",
        stats: &[(DmgBonus, 60.0, OUTRO)],
        grants: &[Change { when: Trigger::Active, gives: &[own(&LINGERING_TUNES_CLOCK)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Lingering Tunes 2pc", stats: &[(BonusAtk, 10.0, ANY)], ..PIECE },
    echoes: &[&MECH_ABOMINATION_MAINSLOT],
    ..SONATA
};
static LINGERING_TUNES_CLOCK: Gear = Gear {
    tick: Some(Tick { every: Every::Frames(90), fire: Fire::Now(|f| f.apply(&LINGERING_TUNES_STACKS, 1)), ..TICK }),
    lost_on_swap: true,
    ..BUFF
};
pub static LINGERING_TUNES_STACKS: Gear = Gear {
    name: "Lingering Tunes 5pc",
    shows: Shows::By(|_, stacks| format!("Lingering Tunes x{stacks}")),
    max_stacks: 4,
    stats: &[(BonusAtk, 5.0, ANY)],
    per_stack: true,
    lost_on_swap: true,
    ..BUFF
};

pub static THUNDERING_MEPHIS_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Thundering Mephis", ..PIECE },
    cost: 4,
    stats: &[],
    actions: &[
        &THUNDERING_MEPHIS_1,
        &THUNDERING_MEPHIS_2,
        &THUNDERING_MEPHIS_3,
        &THUNDERING_MEPHIS_4,
        &THUNDERING_MEPHIS_5,
        &THUNDERING_MEPHIS_6,
    ],
};
const fn thundering_mephis(end: i32) -> Action {
    Action {
        mainslot: Some(&THUNDERING_MEPHIS_MAINSLOT.gear),
        cast_position: Some(Position::Grounded),
        element: ELECTRO,
        scaling: Scaling::Atk,
        ..transform(end, Some(end - 10))
    }
}
pub static THUNDERING_MEPHIS_1: Action = Action {
    label: "Thundering Mephis 1",
    anim_priority: Some(&[(0, 5), (21, 4), (55, 5)]),
    cooldown: Some(60 * 20),
    bullets: &[blow(6, 0, 13261.0, &[(Kind::Energy, 207.0)])],
    ..thundering_mephis(65)
};
pub static THUNDERING_MEPHIS_2: Action = Action {
    label: "Thundering Mephis 2",
    after: &[&THUNDERING_MEPHIS_1],
    anim_priority: Some(&[(0, 5), (27, 4), (54, 5)]),
    bullets: &[blow(11, 0, 13261.0, &[(Kind::Energy, 207.0)])],
    ..thundering_mephis(64)
};
pub static THUNDERING_MEPHIS_3: Action = Action {
    label: "Thundering Mephis 3",
    after: &[&THUNDERING_MEPHIS_2],
    anim_priority: Some(&[(0, 5), (27, 4), (55, 5)]),
    bullets: &[blow(8, 0, 13261.0, &[(Kind::Energy, 207.0)])],
    ..thundering_mephis(65)
};
pub static THUNDERING_MEPHIS_4: Action = Action {
    label: "Thundering Mephis 4",
    after: &[&THUNDERING_MEPHIS_3],
    anim_priority: Some(&[(0, 5), (33, 4), (56, 5)]),
    bullets: &[blow(16, 0, 13261.0, &[(Kind::Energy, 207.0)])],
    ..thundering_mephis(66)
};
pub static THUNDERING_MEPHIS_5: Action = Action {
    label: "Thundering Mephis 5",
    after: &[&THUNDERING_MEPHIS_4],
    anim_priority: Some(&[(0, 5), (27, 4), (50, 5)]),
    bullets: &[blow(11, 0, 13261.0, &[(Kind::Energy, 207.0)])],
    ..thundering_mephis(60)
};
pub static THUNDERING_MEPHIS_6: Action = Action {
    label: "Thundering Mephis 6",
    after: &[&THUNDERING_MEPHIS_5],
    bullets: &[
        blow(42, 23, 18944.0, &[(Kind::Energy, 296.0)]),
        blow(55, 36, 3156.0, &[(Kind::Energy, 49.0)]),
        blow(59, 40, 3156.0, &[(Kind::Energy, 49.0)]),
        blow(65, 46, 3156.0, &[(Kind::Energy, 49.0)]),
    ],
    gear: Gear {
        after_hit: &[Change { when: Trigger::If(Fight::last_hit), gives: &[own(&THUNDERING_MEPHIS_WINDOW)], ..CHANGE }],
        ..BUFF
    },
    ..thundering_mephis(104)
};
pub static THUNDERING_MEPHIS_WINDOW: Gear = Gear {
    name: "Thundering Mephis",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, ELECTRO), (DmgBonus, 12.0, LIBERATION)],
    ..BUFF
};

pub static TEMPEST_MEPHIS_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Tempest Mephis", ..PIECE },
    cost: 4,
    stats: &[],
    actions: &[&TEMPEST_MEPHIS_1, &TEMPEST_MEPHIS_2],
};
pub static TEMPEST_MEPHIS_1: Action = Action {
    label: "Tempest Mephis 1",
    mainslot: Some(&TEMPEST_MEPHIS_MAINSLOT.gear),
    anim_priority: Some(&[(0, 5), (60, 4), (107, 5)]),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 20),
    element: ELECTRO,
    scaling: Scaling::Atk,
    bullets: &[
        blow(46, 27, 10248.0, &[(Kind::Energy, 160.0)]),
        blow(64, 27, 10248.0, &[(Kind::Energy, 160.0)]),
        blow(82, 27, 10248.0, &[(Kind::Energy, 160.0)]),
        blow(100, 27, 10248.0, &[(Kind::Energy, 160.0)]),
    ],
    ..transform(117, Some(107))
};
pub static TEMPEST_MEPHIS_2: Action = Action {
    label: "Tempest Mephis 2",
    mainslot: Some(&TEMPEST_MEPHIS_MAINSLOT.gear),
    after: &[&TEMPEST_MEPHIS_1],
    cast_position: Some(Position::Grounded),
    element: ELECTRO,
    scaling: Scaling::Atk,
    bullets: &[blow(28, 9, 17568.0, &[(Kind::Energy, 274.0)])],
    gear: Gear { after_hit: &[Change { gives: &[own(&TEMPEST_MEPHIS_WINDOW)], ..CHANGE }], ..BUFF },
    ..transform(60, Some(50))
};
pub static TEMPEST_MEPHIS_WINDOW: Gear = Gear {
    name: "Tempest Mephis",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, ELECTRO), (DmgBonus, 12.0, HEAVY)],
    ..BUFF
};

pub static NM_MEPHIS_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Nightmare: Thundering Mephis", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, ELECTRO), (DmgBonus, 12.0, LIBERATION)],
    actions: &[&NM_MEPHIS],
};
pub static NM_MEPHIS: Action = Action {
    label: "Nightmare: Thundering Mephis",
    mainslot: Some(&NM_MEPHIS_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 25),
    element: ELECTRO,
    scaling: Scaling::Atk,
    bullets: &[blow(59, 40, 40500.0, &[(Kind::Energy, 562.0)])],
    ..transform(93, Some(83))
};

pub static NM_TEMPEST_MEPHIS_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Nightmare: Tempest Mephis", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, ELECTRO), (DmgBonus, 12.0, SKILL)],
    actions: &[&NM_TEMPEST_MEPHIS],
};
pub static NM_TEMPEST_MEPHIS: Action = Action {
    label: "Nightmare: Tempest Mephis",
    mainslot: Some(&NM_TEMPEST_MEPHIS_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 25),
    element: ELECTRO,
    scaling: Scaling::Atk,
    bullets: &[blow(138, 119, 40500.0, &[(Kind::Energy, 562.0)])],
    ..transform(212, Some(202))
};

pub static VOID_THUNDER: Sonata = Sonata {
    five: Gear {
        name: "Void Thunder 5pc",
        grants: &[
            Change { when: Trigger::Cast(&[Cast::Heavy]), gives: &[own(&VOID_THUNDER_HEAVY)], ..CHANGE },
            Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&VOID_THUNDER_SKILL)], ..CHANGE },
        ],
        ..PIECE
    },
    two: Gear { name: "Void Thunder 2pc", stats: &[(DmgBonus, 10.0, ELECTRO)], ..PIECE },
    echoes: &[&TEMPEST_MEPHIS_MAINSLOT, &NM_MEPHIS_MAINSLOT, &NM_TEMPEST_MEPHIS_MAINSLOT, &THUNDERING_MEPHIS_MAINSLOT],
    ..SONATA
};
static VOID_THUNDER_HEAVY: Gear = Gear {
    name: "Void Thunder 5pc (heavy)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 15.0, ELECTRO)],
    ..BUFF
};
static VOID_THUNDER_SKILL: Gear = Gear {
    name: "Void Thunder 5pc (skill)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 15.0, ELECTRO)],
    ..BUFF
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
pub static FALLACY_TEAM: Gear =
    Gear { name: "Fallacy of No Return", duration: Duration::Frames(60 * 20), stats: &[(BonusAtk, 10.0, ANY)], ..BUFF };
