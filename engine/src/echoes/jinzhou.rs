use super::echo::*;
use crate::buffs::{
    B1, B2, B3, B4, B5, B6, B7, B8, B9, B6000039, B6000042, B6000043, B6000044, B6000045, B6000048, B6000052, B6000059,
    B6000060, B6000090, B390080003, B390080005, B390080007,
};
use crate::engine::prelude::*;
use crate::gear::{echo, echo_with, echoes, loaded, sonata};

echoes! {
    BELL_BORNE_GEOCHELONE_MAINSLOT [BELL_BORNE_GEOCHELONE] = echo_with(390080005, bell_borne_geochelone);
    HERON_MAINSLOT [HERON] = echo_with(6000052, heron);
    STONEWALL_BRACER_MAINSLOT [STONEWALL_BRACER_1] = echo_with(390077021, stonewall_bracer);
    NM_INFERNO_RIDER_MAINSLOT [NM_INFERNO_RIDER] = echo(6000091);
    INFERNO_RIDER_MAINSLOT [INFERNO_RIDER_1 INFERNO_RIDER_2 INFERNO_RIDER_3] = echo_with(390080007, inferno_rider);
    DREAMLESS_MAINSLOT [DREAMLESS] = echo_with(6000053, dreamless);
    NM_CROWNLESS_MAINSLOT [NM_CROWNLESS] = echo_with(6000090, nm_crownless);
    CROWNLESS_MAINSLOT [CROWNLESS_1 CROWNLESS_2 CROWNLESS_3 CROWNLESS_4] = echo_with(6000042, crownless);
    LAMPYLUMEN_MYRIAD_MAINSLOT [LAMPYLUMEN_MYRIAD_1 LAMPYLUMEN_MYRIAD_2 LAMPYLUMEN_MYRIAD_3] =
        echo_with(6000044, lampylumen_myriad);
    NM_FEILIAN_BERINGAL_MAINSLOT [NM_FEILIAN_BERINGAL] = echo_with(6000086, nm_feilian_beringal);
    FEILIAN_BERINGAL_MAINSLOT [FEILIAN_BERINGAL_1 FEILIAN_BERINGAL_2] = echo_with(6000043, feilian_beringal);
    JUE_MAINSLOT [JUE] = echo_with(6000059, jue);
    MOURNING_AIX_MAINSLOT [MOURNING_AIX] = echo_with(6000045, mourning_aix);
    MECH_ABOMINATION_MAINSLOT [MECH_ABOMINATION] = echo_with(6000048, mech_abomination);
    THUNDERING_MEPHIS_MAINSLOT [THUNDERING_MEPHIS_1 THUNDERING_MEPHIS_2 THUNDERING_MEPHIS_3 THUNDERING_MEPHIS_4 THUNDERING_MEPHIS_5 THUNDERING_MEPHIS_6] =
        echo_with(390080003, thundering_mephis);
    TEMPEST_MEPHIS_MAINSLOT [TEMPEST_MEPHIS_1 TEMPEST_MEPHIS_2] = echo_with(6000039, tempest_mephis);
    NM_MEPHIS_MAINSLOT [NM_MEPHIS] = echo(6000088);
    NM_TEMPEST_MEPHIS_MAINSLOT [NM_TEMPEST_MEPHIS] = echo(6000089);
    FALLACY_MAINSLOT [FALLACY] = echo_with(6000060, fallacy);
}

loaded! { Sonata:
    MOONLIT_CLOUDS = sonata(8, MOONLIT_CLOUDS_FIVE);
    REJUVENATING_GLOW = sonata(7, REJUVENATING_GLOW_FIVE);
    MOLTEN_RIFT = sonata(2, MOLTEN_RIFT_FIVE);
    HAVOC_ECLIPSE = sonata(6, HAVOC_ECLIPSE_FIVE);
    FREEZING_FROST = sonata(1, FREEZING_FROST_FIVE);
    SIERRA_GALE = sonata(4, SIERRA_GALE_FIVE);
    CELESTIAL_LIGHT = sonata(5, CELESTIAL_LIGHT_FIVE);
    LINGERING_TUNES = sonata(9, LINGERING_TUNES_FIVE);
    VOID_THUNDER = sonata(3, VOID_THUNDER_FIVE);
}

fn bell_borne_geochelone(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].effect.at_cast = const { &[Change { gives: &[team(&BELL_BORNE_SHIELD)], ..CHANGE }] };
}
static BELL_BORNE_SHIELD: Effect = Effect {
    name: "Bell-Borne Geochelone: Bell-Borne Shield",
    rows: rows(&[buff(280003005)]),
    duration: B390080005.lasts(280003005),
    stats: &[(DmgBonus, 10.0, ANY)],
    ..BUFF
};

fn heron(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].effect.at_cast = const { &[Change { gives: &[own(&HERON_READY)], ..CHANGE }] };
    casts[0].effect.after_hit = const { &[Change { gains: &[(Energy, 1000.0)], ..CHANGE }] };
}
static HERON_READY: Effect = Effect {
    name: "Impermanence Heron",
    rows: rows(&[buff(280010001)]),
    duration: B6000052.lasts(280010001),
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&HERON_OUTRO)], ..CHANGE }],
    ..BUFF
};
static HERON_OUTRO: Effect = Effect {
    name: "Impermanence Heron (outro)",
    rows: rows(&[buff(280010002)]),
    duration: B6000052.lasts(280010002),
    stats: &[(DmgBonus, 12.0, ANY)],
    ..BUFF
};

fn stonewall_bracer(_: &mut Mainslot, casts: &mut Vec<Action>) {
    *casts = vec![Action {
        name: named("Stonewall Bracer").stage(1),
        cast_position: Grounded,
        cooldown: casts[0].cooldown,
        element: PHYSICAL,
        scaling: Scaling::Atk,
        bullets: const { &[blow(0, 0, 11264.0, &[(Energy, 176.0)]), blow(34, 15, 16896.0, &[(Energy, 264.0)])] },
        effect: Effect { on_cast: Some(gain_shield), ..BUFF },
        ..transform(64, Some(54))
    }];
}

const ROVER_HAVOC: u32 = 1604;
fn dreamless(slot: &mut Mainslot, casts: &mut Vec<Action>) {
    slot.effect.grants = const {
        &[Change {
            when: Trigger::All(&[
                Trigger::Cast(&[Cast::Liberation]),
                Trigger::If(|f| f.me().resonator.id == ROVER_HAVOC),
            ]),
            gives: &[own(&DREAMLESS_ABYSS)],
            ..CHANGE
        }]
    };
    casts[0].effect = Effect { stats: &[(DmgBonus, 50.0, ANY)], when: Trigger::Held(&DREAMLESS_ABYSS), ..BUFF };
}
static DREAMLESS_ABYSS: Effect = Effect {
    name: "Dreamless (Deadening Abyss)",
    rows: rows(&[buff(280011002)]),
    duration: Duration::Frames(60 * 5),
    ..BUFF
};

fn nm_crownless(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].effect = const {
        Effect {
            stats: &[(DmgBonus, 20.0, ANY)],
            when: Trigger::Held(&NM_CROWNLESS_FOLLOW_UP),
            after_hit: &[Change { gives: &[own(&NM_CROWNLESS_FOLLOW_UP)], ..CHANGE }],
            ..BUFF
        }
    };
}
static NM_CROWNLESS_FOLLOW_UP: Effect = Effect {
    name: "Nightmare: Crownless",
    rows: rows(&[buff(280022003)]),
    duration: B6000090.lasts(280022003),
    ..BUFF
};

fn nm_feilian_beringal(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].bullets = const {
        &[
            blow(93, 0, 16416.0, &[(Energy, 228.0)]),
            blow(107, 0, 2188.0, &[(Energy, 30.0)]),
            blow(228, 0, 2188.0, &[(Energy, 30.0)]),
            blow(347, 0, 2188.0, &[(Energy, 30.0)]),
            blow(466, 0, 2188.0, &[(Energy, 30.0)]),
            blow(588, 0, 2188.0, &[(Energy, 30.0)]),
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
    casts[1].effect.after_hit = const { &[Change { gives: &[own(&FEILIAN_BERINGAL_BUFF)], ..CHANGE }] };
}
static FEILIAN_BERINGAL_BUFF: Effect = Effect {
    name: "Feilian Beringal",
    rows: rows(&[buff(280006001), buff(280006002)]),
    duration: B6000043.lasts(280006001),
    stats: &[(DmgBonus, 12.0, AERO), (DmgBonus, 12.0, HEAVY)],
    ..BUFF
};

fn jue(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].effect.at_cast = const { &[Change { gives: &[own(&CAN_GLIDE)], ..CHANGE }] };
    gives_at(&mut casts[0], 44, const { &[Change { gives: &[own(&JUE_BLESSING)], ..CHANGE }] });
}
static JUE_TICK: Action = Action {
    name: named("Echo - Jué: Blessing of Time"),
    element: SPECTRO,
    scaling: Scaling::Atk,
    kind: SKILL,
    bullets: &[blow(0, 0, 1600.0, &[])],
    ..ACTION
};
static JUE_THUNDER: Effect = Effect {
    rows: rows(&[buff(280012002)]),
    duration: B6000059.lasts(280012002),
    tick: Some(Tick { fire: Fire::Play(&JUE_TICK), ..B6000059.ticks(280012002) }),
    ..BUFF
};
static JUE_BLESSING: Effect = Effect {
    name: "Jué: Blessing of Time",
    rows: rows(&[buff(280012001)]),
    duration: B6000059.lasts(280012001),
    stats: &[(DmgBonus, 16.0, SKILL)],
    after_hit: &[Change {
        when: Trigger::Cast(&[Cast::Skill]),
        takes: &[own(&JUE_THUNDER)],
        gives: &[own(&JUE_THUNDER)],
        ..CHANGE
    }],
    ..BUFF
};

fn mech_abomination(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].effect.at_cast = const { &[Change { gives: &[own(&MECH_ABOMINATION_ATK)], ..CHANGE }] };
    casts[0].effect.at_hit = const { &[Change { plays: &[&MECH_WASTE], ..CHANGE }] };
}
static MECH_WASTE: Action = Action {
    name: named("Mech Abomination: Mech Waste"),
    cast: Cast::Echo,
    input: Input::None,
    element: ELECTRO,
    scaling: Scaling::Atk,
    kind: OUTRO,
    bullets: &[blow(53, 53, 32000.0, &[(Energy, 152.0)]), blow(121, 121, 16000.0, &[])],
    ..ACTION
};
static MECH_ABOMINATION_ATK: Effect = Effect {
    name: "Mech Abomination",
    rows: rows(&[buff(280009007)]),
    duration: B6000048.lasts(280009007),
    stats: &[(BonusAtk, 12.0, ANY)],
    ..BUFF
};

const LINGERING_TUNES_FIVE: Effect =
    Effect { at_start: &[Change { gives: &[own(&LINGERING_TUNES_CLOCK)], ..CHANGE }], ..PIECE };
static LINGERING_TUNES_CLOCK: Effect = Effect {
    rows: rows(&[buff(30000009001)]),
    sleeps: B9.sleeps(30000009001),
    tick: Some(Tick { fire: Fire::Now(|f| f.apply(&LINGERING_TUNES_STACKS, 1)), ..B9.ticks(30000009001) }),
    ..BUFF
};
static LINGERING_TUNES_STACKS: Effect = Effect {
    name: "Lingering Tunes 5pc",
    rows: rows(&[buff(30000009002)]),
    shows: Shows::By(|_, stacks| format!("Lingering Tunes x{stacks}")),
    max_stacks: 4,
    stats: &[(BonusAtk, 5.0, ANY)],
    per_stack: true,
    lost_on_swap: true,
    ..BUFF
};

fn tempest_mephis(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[1].effect.after_hit = const { &[Change { gives: &[own(&TEMPEST_MEPHIS_BUFF)], ..CHANGE }] };
}
static TEMPEST_MEPHIS_BUFF: Effect = Effect {
    name: "Tempest Mephis",
    rows: rows(&[buff(280004001), buff(280004002)]),
    duration: B6000039.lasts(280004001),
    stats: &[(DmgBonus, 12.0, ELECTRO), (DmgBonus, 12.0, HEAVY)],
    ..BUFF
};

fn thundering_mephis(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[5].effect.after_hit = const {
        &[Change { when: Trigger::If(|f| f.bullet == Some(0)), gives: &[own(&THUNDERING_MEPHIS_WINDOW)], ..CHANGE }]
    };
}
static THUNDERING_MEPHIS_WINDOW: Effect = Effect {
    name: "Thundering Mephis",
    rows: rows(&[buff(280001001), buff(280001002)]),
    duration: B390080003.lasts(280001001),
    stats: &[(DmgBonus, 12.0, ELECTRO), (DmgBonus, 12.0, LIBERATION)],
    ..BUFF
};

fn fallacy(slot: &mut Mainslot, casts: &mut Vec<Action>) {
    slot.effect = const {
        Effect { name: "Fallacy of No Return", stats: &[(ER, 10.0, ANY)], when: Trigger::Team(&FALLACY_TEAM), ..PIECE }
    };
    casts[0].effect.at_cast = const { &[Change { gives: &[team(&FALLACY_TEAM)], ..CHANGE }] };
}
static FALLACY_TEAM: Effect = Effect {
    name: "Fallacy of No Return",
    rows: rows(&[buff(280013010), buff(280013020)]),
    duration: B6000060.lasts(280013010),
    stats: &[(BonusAtk, 10.0, ANY)],
    ..BUFF
};

const FREEZING_FROST_FIVE: Effect = Effect {
    grants: &[Change {
        when: Trigger::Cast(&[Cast::Basic, Cast::Heavy]),
        gives: &[own(&FREEZING_FROST_BUFF)],
        ..CHANGE
    }],
    ..PIECE
};
static FREEZING_FROST_BUFF: Effect = Effect {
    name: "Freezing Frost 5pc",
    max_stacks: 3,
    rows: rows(&[buff(30000001002)]),
    duration: B1.lasts(30000001002),
    stats: &[(DmgBonus, 10.0, GLACIO)],
    per_stack: true,
    ..BUFF
};

const MOLTEN_RIFT_FIVE: Effect = Effect {
    grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&MOLTEN_RIFT_BUFF)], ..CHANGE }],
    ..PIECE
};
static MOLTEN_RIFT_BUFF: Effect = Effect {
    name: "Molten Rift 5pc",
    rows: rows(&[buff(30000002002)]),
    duration: B2.lasts(30000002002),
    stats: &[(DmgBonus, 30.0, FUSION)],
    ..BUFF
};

const VOID_THUNDER_FIVE: Effect = Effect {
    grants: &[
        Change { when: Trigger::Cast(&[Cast::Heavy]), gives: &[own(&VOID_THUNDER_HEAVY)], ..CHANGE },
        Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&VOID_THUNDER_SKILL)], ..CHANGE },
    ],
    ..PIECE
};
static VOID_THUNDER_HEAVY: Effect = Effect {
    name: "Void Thunder 5pc (heavy)",
    rows: rows(&[buff(30000003003)]),
    duration: B3.lasts(30000003003),
    stats: &[(DmgBonus, 15.0, ELECTRO)],
    ..BUFF
};
static VOID_THUNDER_SKILL: Effect = Effect {
    name: "Void Thunder 5pc (skill)",
    rows: rows(&[buff(30000003004)]),
    duration: B3.lasts(30000003004),
    stats: &[(DmgBonus, 15.0, ELECTRO)],
    ..BUFF
};

const SIERRA_GALE_FIVE: Effect = Effect {
    grants: &[Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&SIERRA_GALE_BUFF)], ..CHANGE }],
    ..PIECE
};
static SIERRA_GALE_BUFF: Effect = Effect {
    name: "Sierra Gale 5pc",
    rows: rows(&[buff(30000004002)]),
    duration: B4.lasts(30000004002),
    stats: &[(DmgBonus, 30.0, AERO)],
    ..BUFF
};

const CELESTIAL_LIGHT_FIVE: Effect = Effect {
    grants: &[Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&CELESTIAL_LIGHT_BUFF)], ..CHANGE }],
    ..PIECE
};
static CELESTIAL_LIGHT_BUFF: Effect = Effect {
    name: "Celestial Light 5pc",
    rows: rows(&[buff(30000005002)]),
    duration: B5.lasts(30000005002),
    stats: &[(DmgBonus, 30.0, SPECTRO)],
    ..BUFF
};

const HAVOC_ECLIPSE_FIVE: Effect = Effect {
    grants: &[Change {
        when: Trigger::Cast(&[Cast::Basic, Cast::Heavy]),
        gives: &[own(&HAVOC_ECLIPSE_BUFF)],
        ..CHANGE
    }],
    ..PIECE
};
static HAVOC_ECLIPSE_BUFF: Effect = Effect {
    name: "Havoc Eclipse 5pc",
    max_stacks: 4,
    rows: rows(&[buff(30000006002)]),
    duration: B6.lasts(30000006002),
    stats: &[(DmgBonus, 7.5, HAVOC)],
    per_stack: true,
    ..BUFF
};

const REJUVENATING_GLOW_FIVE: Effect = Effect {
    grants: &[Change { when: Trigger::Applied(&[&HEALS]), gives: &[team(&REJUVENATING_GLOW_TEAM)], ..CHANGE }],
    ..PIECE
};
static REJUVENATING_GLOW_TEAM: Effect = Effect {
    name: "Rejuvenating Glow 5pc (team)",
    rows: rows(&[buff(30000007002)]),
    duration: B7.lasts(30000007002),
    stats: &[(BonusAtk, 15.0, ANY)],
    ..BUFF
};

const MOONLIT_CLOUDS_FIVE: Effect = Effect {
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&MOONLIT_CLOUDS_OUTRO)], ..CHANGE }],
    ..PIECE
};
static MOONLIT_CLOUDS_OUTRO: Effect = Effect {
    name: "Moonlit Clouds 5pc (outro)",
    rows: rows(&[buff(30000008002)]),
    duration: B8.lasts(30000008002),
    stats: &[(BonusAtk, 22.5, ANY)],
    ..BUFF
};

fn crownless(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].effect.at_cast = const { &[Change { gives: &[own(&CROWNLESS_BUFF)], ..CHANGE }] };
}
static CROWNLESS_BUFF: Effect = Effect {
    name: "Crownless",
    rows: rows(&[buff(280005001), buff(280005002)]),
    duration: B6000042.lasts(280005001),
    stats: &[(DmgBonus, 12.0, HAVOC), (DmgBonus, 12.0, SKILL)],
    ..BUFF
};

fn lampylumen_myriad(_: &mut Mainslot, casts: &mut Vec<Action>) {
    for cast in casts {
        cast.effect.after_hit = const { &[Change { gives: &[own(&LAMPYLUMEN_MYRIAD_BUFF)], ..CHANGE }] };
    }
}
static LAMPYLUMEN_MYRIAD_BUFF: Effect = Effect {
    name: "Lampylumen Myriad",
    max_stacks: 3,
    rows: rows(&[buff(280007001), buff(280007002)]),
    duration: B6000044.lasts(280007001),
    stats: &[(DmgBonus, 4.0, GLACIO), (DmgBonus, 4.0, SKILL)],
    per_stack: true,
    ..BUFF
};

fn mourning_aix(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].effect.at_cast = const { &[Change { gives: &[own(&MOURNING_AIX_BUFF)], ..CHANGE }] };
}
static MOURNING_AIX_BUFF: Effect = Effect {
    name: "Mourning Aix",
    rows: rows(&[buff(280008001), buff(280008002)]),
    duration: B6000045.lasts(280008001),
    stats: &[(DmgBonus, 12.0, SPECTRO), (DmgBonus, 12.0, LIBERATION)],
    ..BUFF
};

fn inferno_rider(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[2].effect.after_hit = const { &[Change { gives: &[own(&INFERNO_RIDER_BUFF)], ..CHANGE }] };
}
static INFERNO_RIDER_BUFF: Effect = Effect {
    name: "Inferno Rider",
    rows: rows(&[buff(280002001), buff(280002002)]),
    duration: B390080007.lasts(280002001),
    stats: &[(DmgBonus, 12.0, FUSION), (DmgBonus, 12.0, BASIC)],
    ..BUFF
};
