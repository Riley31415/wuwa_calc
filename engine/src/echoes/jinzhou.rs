use super::echo::*;
use crate::engine::prelude::*;
use crate::gear::{echo, echo_with, echoes, loaded, sonata};

echoes! {
    BELL_BORNE_GEOCHELONE_MAINSLOT [BELL_BORNE_GEOCHELONE] = echo_with("Bell-Borne Geochelone", bell_borne_geochelone);
    HERON_MAINSLOT [HERON] = echo_with("Impermanence Heron", heron);
    STONEWALL_BRACER_MAINSLOT [STONEWALL_BRACER_1] = echo_with("Stonewall Bracer", stonewall_bracer);
    NM_INFERNO_RIDER_MAINSLOT [NM_INFERNO_RIDER] = echo("Nightmare: Inferno Rider");
    INFERNO_RIDER_MAINSLOT [INFERNO_RIDER_1 INFERNO_RIDER_2 INFERNO_RIDER_3] = echo_with("Inferno Rider", inferno_rider);
    DREAMLESS_MAINSLOT [DREAMLESS] = echo_with("Dreamless", dreamless);
    NM_CROWNLESS_MAINSLOT [NM_CROWNLESS] = echo_with("Nightmare: Crownless", nm_crownless);
    CROWNLESS_MAINSLOT [CROWNLESS_1 CROWNLESS_2 CROWNLESS_3 CROWNLESS_4] = echo_with("Crownless", crownless);
    LAMPYLUMEN_MYRIAD_MAINSLOT [LAMPYLUMEN_MYRIAD_1 LAMPYLUMEN_MYRIAD_2 LAMPYLUMEN_MYRIAD_3] =
        echo_with("Lampylumen Myriad", lampylumen_myriad);
    NM_FEILIAN_BERINGAL_MAINSLOT [NM_FEILIAN_BERINGAL] = echo_with("Nightmare: Feilian Beringal", nm_feilian_beringal);
    FEILIAN_BERINGAL_MAINSLOT [FEILIAN_BERINGAL_1 FEILIAN_BERINGAL_2] = echo_with("Feilian Beringal", feilian_beringal);
    JUE_MAINSLOT [JUE] = echo_with("Jué", jue);
    MOURNING_AIX_MAINSLOT [MOURNING_AIX] = echo_with("Mourning Aix", mourning_aix);
    MECH_ABOMINATION_MAINSLOT [MECH_ABOMINATION] = echo_with("Mech Abomination", mech_abomination);
    THUNDERING_MEPHIS_MAINSLOT [THUNDERING_MEPHIS_1 THUNDERING_MEPHIS_2 THUNDERING_MEPHIS_3 THUNDERING_MEPHIS_4 THUNDERING_MEPHIS_5 THUNDERING_MEPHIS_6] =
        echo_with("Thundering Mephis", thundering_mephis);
    TEMPEST_MEPHIS_MAINSLOT [TEMPEST_MEPHIS_1 TEMPEST_MEPHIS_2] = echo_with("Tempest Mephis", tempest_mephis);
    NM_MEPHIS_MAINSLOT [NM_MEPHIS] = echo("Nightmare: Thundering Mephis");
    NM_TEMPEST_MEPHIS_MAINSLOT [NM_TEMPEST_MEPHIS] = echo("Nightmare: Tempest Mephis");
    FALLACY_MAINSLOT [FALLACY] = echo_with("Fallacy of No Return", fallacy);
}

loaded! { Sonata:
    MOONLIT_CLOUDS = sonata("Moonlit Clouds", MOONLIT_CLOUDS_FIVE);
    REJUVENATING_GLOW = sonata("Rejuvenating Glow", REJUVENATING_GLOW_FIVE);
    MOLTEN_RIFT = sonata("Molten Rift", MOLTEN_RIFT_FIVE);
    HAVOC_ECLIPSE = sonata("Havoc Eclipse", HAVOC_ECLIPSE_FIVE);
    FREEZING_FROST = sonata("Freezing Frost", FREEZING_FROST_FIVE);
    SIERRA_GALE = sonata("Sierra Gale", SIERRA_GALE_FIVE);
    CELESTIAL_LIGHT = sonata("Celestial Light", CELESTIAL_LIGHT_FIVE);
    LINGERING_TUNES = sonata("Lingering Tunes", LINGERING_TUNES_FIVE);
    VOID_THUNDER = sonata("Void Thunder", VOID_THUNDER_FIVE);
}

fn bell_borne_geochelone(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].gear.at_cast = const { &[Change { gives: &[team(&BELL_BORNE_SHIELD)], ..CHANGE }] };
}
static BELL_BORNE_SHIELD: Gear = Gear {
    name: "Bell-Borne Geochelone: Bell-Borne Shield",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 10.0, ANY)],
    ..BUFF
};

fn heron(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].gear.at_cast = const { &[Change { gives: &[own(&HERON_READY)], ..CHANGE }] };
    casts[0].gear.after_hit = const { &[Change { gains: &[(Energy, 1000.0)], ..CHANGE }] };
}
static HERON_READY: Gear = Gear {
    name: "Impermanence Heron",
    duration: Duration::Frames(60 * 15),
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&HERON_OUTRO)], ..CHANGE }],
    ..BUFF
};
static HERON_OUTRO: Gear = Gear {
    name: "Impermanence Heron (outro)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, ANY)],
    ..BUFF
};

fn stonewall_bracer(_: &mut Mainslot, casts: &mut Vec<Action>) {
    *casts = vec![Action {
        label: "Stonewall Bracer 1",
        cast_position: Grounded,
        cooldown: Some(60 * 15),
        element: PHYSICAL,
        scaling: Scaling::Atk,
        bullets: const { &[blow(0, 0, 11264.0, &[(Energy, 176.0)]), blow(34, 15, 16896.0, &[(Energy, 264.0)])] },
        gear: Gear { on_cast: Some(gain_shield), ..BUFF },
        ..transform(64, Some(54))
    }];
}

const ROVER_HAVOC: u32 = 1604;
fn dreamless(slot: &mut Mainslot, casts: &mut Vec<Action>) {
    slot.gear.grants = const {
        &[Change {
            when: Trigger::All(&[
                Trigger::Cast(&[Cast::Liberation]),
                Trigger::If(|f| f.me().resonator.id == ROVER_HAVOC),
            ]),
            gives: &[own(&DREAMLESS_ABYSS)],
            ..CHANGE
        }]
    };
    casts[0].gear = Gear { stats: &[(DmgBonus, 50.0, ANY)], when: Trigger::Held(&DREAMLESS_ABYSS), ..BUFF };
}
static DREAMLESS_ABYSS: Gear = Gear { name: "Dreamless (Deadening Abyss)", duration: Duration::Frames(60 * 5), ..BUFF };

fn nm_crownless(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].gear = const {
        Gear {
            stats: &[(DmgBonus, 20.0, ANY)],
            when: Trigger::Held(&NM_CROWNLESS_FOLLOW_UP),
            after_hit: &[Change { gives: &[own(&NM_CROWNLESS_FOLLOW_UP)], ..CHANGE }],
            ..BUFF
        }
    };
}
static NM_CROWNLESS_FOLLOW_UP: Gear = Gear { name: "Nightmare: Crownless", duration: Duration::Frames(60 * 2), ..BUFF };

fn nm_feilian_beringal(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].bullets = const {
        &[
            blow(93, 0, 16416.0, &[(Energy, 228.0)]),
            blow(115, 0, 2188.0, &[(Energy, 30.0)]),
            blow(145, 0, 2188.0, &[(Energy, 30.0)]),
            blow(175, 0, 2188.0, &[(Energy, 30.0)]),
            blow(205, 0, 2188.0, &[(Energy, 30.0)]),
            blow(235, 0, 2188.0, &[(Energy, 30.0)]),
        ]
    };
}

fn feilian_beringal(_: &mut Mainslot, casts: &mut Vec<Action>) {
    let [first, second] = &mut casts[..] else { unreachable!() };
    first.bullets = const { &[blow(24, 5, 23184.0, &[(Energy, 362.0)])] };
    first.end_skill = Some(24);
    first.field_frames = Some(34);
    first.blocks = transform(24, Some(24)).blocks;
    second.bullets = const { &[blow(84, 65, 28336.0, &[(Energy, 442.0)])] };
    second.end_skill = Some(136);
    second.field_frames = Some(136);
    second.blocks = transform(136, Some(126)).blocks;
    casts[1].gear.after_hit = const { &[Change { gives: &[own(&FEILIAN_BERINGAL_BUFF)], ..CHANGE }] };
}
static FEILIAN_BERINGAL_BUFF: Gear = Gear {
    name: "Feilian Beringal",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, AERO), (DmgBonus, 12.0, HEAVY)],
    ..BUFF
};

fn jue(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].gear = const {
        Gear {
            on_cast: Some(|f| f.cancel(&[&JUE_TICK])),
            at_cast: &[Change { gives: &[own(&JUE_BLESSING), own(&CAN_GLIDE)], plays: &[&JUE_TICK], ..CHANGE }],
            ..BUFF
        }
    };
}
static JUE_TICK: Action = Action {
    label: "Echo - Jué: Blessing of Time",
    element: SPECTRO,
    scaling: Scaling::Atk,
    kind: SKILL,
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
static JUE_BLESSING: Gear = Gear {
    name: "Jué: Blessing of Time",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 16.0, SKILL)],
    ..BUFF
};

fn mech_abomination(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].gear.at_hit =
        const { &[Change { gives: &[own(&MECH_ABOMINATION_ATK)], plays: &[&MECH_WASTE], ..CHANGE }] };
}
static MECH_WASTE: Action = Action {
    label: "Mech Abomination: Mech Waste",
    cast: Cast::Echo,
    element: ELECTRO,
    scaling: Scaling::Atk,
    kind: OUTRO,
    bullets: &[blow(53, 53, 32000.0, &[(Energy, 152.0)]), blow(121, 121, 16000.0, &[])],
    ..ACTION
};
static MECH_ABOMINATION_ATK: Gear =
    Gear { name: "Mech Abomination", duration: Duration::Frames(60 * 15), stats: &[(BonusAtk, 12.0, ANY)], ..BUFF };

const LINGERING_TUNES_FIVE: Gear =
    Gear { grants: &[Change { when: Trigger::Active, gives: &[own(&LINGERING_TUNES_CLOCK)], ..CHANGE }], ..PIECE };
static LINGERING_TUNES_CLOCK: Gear = Gear {
    tick: Some(Tick { every: Every::Frames(90), fire: Fire::Now(|f| f.apply(&LINGERING_TUNES_STACKS, 1)), ..TICK }),
    lost_on_swap: true,
    ..BUFF
};
static LINGERING_TUNES_STACKS: Gear = Gear {
    name: "Lingering Tunes 5pc",
    shows: Shows::By(|_, stacks| format!("Lingering Tunes x{stacks}")),
    max_stacks: 4,
    stats: &[(BonusAtk, 5.0, ANY)],
    per_stack: true,
    lost_on_swap: true,
    ..BUFF
};

fn tempest_mephis(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].bullets = const {
        &[
            blow(46, 27, 10248.0, &[(Energy, 160.0)]),
            blow(64, 27, 10248.0, &[(Energy, 160.0)]),
            blow(82, 27, 10248.0, &[(Energy, 160.0)]),
            blow(100, 27, 10248.0, &[(Energy, 160.0)]),
        ]
    };
    casts[1].gear.after_hit = const { &[Change { gives: &[own(&TEMPEST_MEPHIS_BUFF)], ..CHANGE }] };
}
static TEMPEST_MEPHIS_BUFF: Gear = Gear {
    name: "Tempest Mephis",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, ELECTRO), (DmgBonus, 12.0, HEAVY)],
    ..BUFF
};

fn thundering_mephis(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[5].gear.after_hit = const {
        &[Change { when: Trigger::If(|f| f.bullet == Some(0)), gives: &[own(&THUNDERING_MEPHIS_WINDOW)], ..CHANGE }]
    };
}
static THUNDERING_MEPHIS_WINDOW: Gear = Gear {
    name: "Thundering Mephis",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, ELECTRO), (DmgBonus, 12.0, LIBERATION)],
    ..BUFF
};

fn fallacy(slot: &mut Mainslot, casts: &mut Vec<Action>) {
    slot.gear = const {
        Gear {
            name: "Fallacy of No Return",
            at_cast: &[Change { when: Trigger::Cast(&[Cast::Intro]), takes: &[team(&FALLACY_TEAM)], ..CHANGE }],
            stats: &[(ER, 10.0, ANY)],
            when: Trigger::Team(&FALLACY_TEAM),
            ..PIECE
        }
    };
    casts[0].gear.at_cast = const { &[Change { gives: &[team(&FALLACY_TEAM)], ..CHANGE }] };
}
static FALLACY_TEAM: Gear =
    Gear { name: "Fallacy of No Return", duration: Duration::Frames(60 * 20), stats: &[(BonusAtk, 10.0, ANY)], ..BUFF };

const FREEZING_FROST_FIVE: Gear = Gear {
    grants: &[Change {
        when: Trigger::Cast(&[Cast::Basic, Cast::Heavy]),
        gives: &[own(&FREEZING_FROST_BUFF)],
        ..CHANGE
    }],
    ..PIECE
};
static FREEZING_FROST_BUFF: Gear = Gear {
    name: "Freezing Frost 5pc",
    max_stacks: 3,
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 10.0, GLACIO)],
    per_stack: true,
    ..BUFF
};

const MOLTEN_RIFT_FIVE: Gear = Gear {
    grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&MOLTEN_RIFT_BUFF)], ..CHANGE }],
    ..PIECE
};
static MOLTEN_RIFT_BUFF: Gear =
    Gear { name: "Molten Rift 5pc", duration: Duration::Frames(60 * 15), stats: &[(DmgBonus, 30.0, FUSION)], ..BUFF };

const VOID_THUNDER_FIVE: Gear = Gear {
    grants: &[
        Change { when: Trigger::Cast(&[Cast::Heavy]), gives: &[own(&VOID_THUNDER_HEAVY)], ..CHANGE },
        Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&VOID_THUNDER_SKILL)], ..CHANGE },
    ],
    ..PIECE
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

const SIERRA_GALE_FIVE: Gear = Gear {
    grants: &[Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&SIERRA_GALE_BUFF)], ..CHANGE }],
    ..PIECE
};
static SIERRA_GALE_BUFF: Gear =
    Gear { name: "Sierra Gale 5pc", duration: Duration::Frames(60 * 15), stats: &[(DmgBonus, 30.0, AERO)], ..BUFF };

const CELESTIAL_LIGHT_FIVE: Gear = Gear {
    grants: &[Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&CELESTIAL_LIGHT_BUFF)], ..CHANGE }],
    ..PIECE
};
static CELESTIAL_LIGHT_BUFF: Gear = Gear {
    name: "Celestial Light 5pc",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 30.0, SPECTRO)],
    ..BUFF
};

const HAVOC_ECLIPSE_FIVE: Gear = Gear {
    grants: &[Change {
        when: Trigger::Cast(&[Cast::Basic, Cast::Heavy]),
        gives: &[own(&HAVOC_ECLIPSE_BUFF)],
        ..CHANGE
    }],
    ..PIECE
};
static HAVOC_ECLIPSE_BUFF: Gear = Gear {
    name: "Havoc Eclipse 5pc",
    max_stacks: 4,
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 7.5, HAVOC)],
    per_stack: true,
    ..BUFF
};

const REJUVENATING_GLOW_FIVE: Gear = Gear {
    grants: &[Change { when: Trigger::Applied(&[&HEALS]), gives: &[team(&REJUVENATING_GLOW_TEAM)], ..CHANGE }],
    ..PIECE
};
static REJUVENATING_GLOW_TEAM: Gear = Gear {
    name: "Rejuvenating Glow 5pc (team)",
    duration: Duration::Frames(60 * 30),
    stats: &[(BonusAtk, 15.0, ANY)],
    ..BUFF
};

const MOONLIT_CLOUDS_FIVE: Gear = Gear {
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&MOONLIT_CLOUDS_OUTRO)], ..CHANGE }],
    ..PIECE
};
static MOONLIT_CLOUDS_OUTRO: Gear = Gear {
    name: "Moonlit Clouds 5pc (outro)",
    duration: Duration::Frames(60 * 15),
    stats: &[(BonusAtk, 22.5, ANY)],
    ..BUFF
};

fn crownless(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].gear.at_cast = const { &[Change { gives: &[own(&CROWNLESS_BUFF)], ..CHANGE }] };
}
static CROWNLESS_BUFF: Gear = Gear {
    name: "Crownless",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, HAVOC), (DmgBonus, 12.0, SKILL)],
    ..BUFF
};

fn lampylumen_myriad(_: &mut Mainslot, casts: &mut Vec<Action>) {
    for cast in casts {
        cast.gear.after_hit = const { &[Change { gives: &[own(&LAMPYLUMEN_MYRIAD_BUFF)], ..CHANGE }] };
    }
}
static LAMPYLUMEN_MYRIAD_BUFF: Gear = Gear {
    name: "Lampylumen Myriad",
    max_stacks: 3,
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 4.0, GLACIO), (DmgBonus, 4.0, SKILL)],
    per_stack: true,
    ..BUFF
};

fn mourning_aix(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].gear.at_cast = const { &[Change { gives: &[own(&MOURNING_AIX_BUFF)], ..CHANGE }] };
}
static MOURNING_AIX_BUFF: Gear = Gear {
    name: "Mourning Aix",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, SPECTRO), (DmgBonus, 12.0, LIBERATION)],
    ..BUFF
};

fn inferno_rider(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[2].gear.after_hit = const { &[Change { gives: &[own(&INFERNO_RIDER_BUFF)], ..CHANGE }] };
}
static INFERNO_RIDER_BUFF: Gear = Gear {
    name: "Inferno Rider",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, FUSION), (DmgBonus, 12.0, BASIC)],
    ..BUFF
};
