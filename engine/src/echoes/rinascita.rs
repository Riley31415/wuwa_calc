use super::echo::*;
use crate::engine::prelude::*;
use crate::gear::{echo, echo_with, echoes, loaded, sonata};

echoes! {
    SENTRY_CONSTRUCT_MAINSLOT [SENTRY_CONSTRUCT] = echo("Sentry Construct");
    NM_HERON_MAINSLOT [NM_HERON] = echo("Nightmare: Impermanence Heron");
    LORELEI_MAINSLOT [LORELEI] = echo("Lorelei");
    DRAGON_OF_DIRGE_MAINSLOT [DRAGON_OF_DIRGE] = echo_with("Dragon of Dirge", dragon_of_dirge);
    NM_HECATE_MAINSLOT [NM_HECATE] = echo("Nightmare: Hecate");
    NM_LAMPY_MAINSLOT [NM_LAMPY] = echo("Nightmare: Lampylumen Myriad");
    HECATE_MAINSLOT [HECATE] = echo("Hecate");
    NM_KELPIE_MAINSLOT [NM_KELPIE] = echo_with("Nightmare: Kelpie", nm_kelpie);
    FLEURDELYS_MAINSLOT [FLEURDELYS] = echo_with("Reminiscence: Fleurdelys", fleurdelys);
    CAPITANEUS_MAINSLOT [CAPITANEUS] = echo_with("Capitaneus", capitaneus);
    NM_MOURNING_AIX_MAINSLOT [NM_MOURNING_AIX] = echo_with("Nightmare: Mourning Aix", nm_mourning_aix);
}

loaded! { Sonata:
    FROSTY_RESOLVE = sonata("Frosty Resolve", FROSTY_RESOLVE_FIVE);
    MIDNIGHT_VEIL = sonata("Midnight Veil", MIDNIGHT_VEIL_FIVE);
    TIDEBREAKING = sonata("Tidebreaking Courage", TIDEBREAKING_FIVE);
    EMPYREAN_ANTHEM = sonata("Empyrean Anthem", EMPYREAN_ANTHEM_FIVE);
    GUSTS_OF_WELKIN = sonata("Gusts of Welkin", GUSTS_OF_WELKIN_FIVE);
    WINDWARD = sonata("Windward Pilgrimage", WINDWARD_FIVE);
    ETERNAL_RADIANCE = sonata("Eternal Radiance", ETERNAL_RADIANCE_FIVE);
}

const MIDNIGHT_VEIL_FIVE: Gear = Gear {
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Outro]), plays: &[&MIDNIGHT_VEIL_BURST], ..CHANGE }],
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&MIDNIGHT_VEIL_OUTRO)], ..CHANGE }],
    ..PIECE
};
static MIDNIGHT_VEIL_BURST: Action = Action {
    label: "Outro - Midnight Veil",
    element: HAVOC,
    scaling: Scaling::Atk,
    kind: OUTRO,
    bullets: &[blow(0, 0, 48000.0, &[])],
    ..ACTION
};
static MIDNIGHT_VEIL_OUTRO: Gear = Gear {
    name: "Midnight Veil 5pc (outro)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 15.0, HAVOC)],
    ..BUFF
};

const TIDEBREAKING_FIVE: Gear =
    Gear { converts: &[Convert { from: ER, step: 250.0, per: 30.0, most: 30.0, ..CONVERT }], ..PIECE };

const EMPYREAN_ANTHEM_FIVE: Gear = Gear {
    after_hit: &[Change { when: Trigger::Type(&[COORDINATED]), gives: &[team(&EMPYREAN_ANTHEM_TEAM)], ..CHANGE }],
    ..PIECE
};
static EMPYREAN_ANTHEM_TEAM: Gear = Gear {
    name: "Empyrean Anthem 5pc (team)",
    duration: Duration::Frames(60 * 4),
    stats: &[(BonusAtk, 20.0, ANY)],
    when: Trigger::Active,
    ..BUFF
};

const ETERNAL_RADIANCE_FIVE: Gear = Gear {
    grants: &[Change { when: Trigger::Inflicts(&[&FRAZZLE, &EMBER]), gives: &[own(&ETERNAL_RADIANCE_CRIT)], ..CHANGE }],
    after_hit: &[Change {
        when: Trigger::If(|f| f.enemy_stacks(&FRAZZLE) >= 10 || f.enemy_stacks(&EMBER) >= 10),
        gives: &[own(&ETERNAL_RADIANCE_SPECTRO)],
        ..CHANGE
    }],
    ..PIECE
};
static ETERNAL_RADIANCE_CRIT: Gear = Gear {
    name: "Eternal Radiance 5pc (frazzle)",
    duration: Duration::Frames(60 * 15),
    stats: &[(CritRate, 20.0, ANY)],
    ..BUFF
};
static ETERNAL_RADIANCE_SPECTRO: Gear = Gear {
    name: "Eternal Radiance 5pc (10 stacks)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 15.0, SPECTRO)],
    ..BUFF
};

fn nm_kelpie(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.gear.at_cast =
        const { &[Change { when: Trigger::Cast(&[Cast::Outro]), plays: &[&NM_KELPIE_OUTRO], ..CHANGE }] };
}
static NM_KELPIE_OUTRO: Action = Action {
    label: "Echo - Nightmare: Kelpie (Outro)",
    element: AERO,
    scaling: Scaling::Atk,
    kind: ECHO,
    bullets: &[blow(0, 0, 40500.0, &[(Energy, 281.0)])],
    ..ACTION
};

const ROVER_AERO: u32 = 1406;
const CARTETHYIA: u32 = 1409;
fn fleurdelys(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.gear.stats = &[(DmgBonus, 10.0, AERO)];
    slot.gear.when = Trigger::If(|f| matches!(f.me().resonator.id, ROVER_AERO | CARTETHYIA));
}

fn capitaneus(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].bullets = const {
        &[
            blow(86, 0, 11880.0, &[(Energy, 165.0)]),
            blow(87, 0, 5940.0, &[(Energy, 82.0)]),
            blow(87, 0, 5940.0, &[(Energy, 82.0)]),
            blow(87, 0, 5940.0, &[(Energy, 82.0)]),
            blow(87, 0, 5940.0, &[(Energy, 82.0)]),
        ]
    };
}

fn dragon_of_dirge(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].end_skill = Some(108);
    casts[0].end_position = Midair;
}

fn nm_mourning_aix(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].gear = Gear { stats: &[(DmgBonus, 100.0, ANY)], when: Trigger::Enemy(&FRAZZLE), ..BUFF };
}

const FROSTY_RESOLVE_FIVE: Gear = Gear {
    grants: &[
        Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&FROSTY_RESOLVE_LIBERATION)], ..CHANGE },
        Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&FROSTY_RESOLVE_SKILL)], ..CHANGE },
    ],
    ..PIECE
};
static FROSTY_RESOLVE_LIBERATION: Gear = Gear {
    name: "Frosty Resolve 5pc (liberation)",
    max_stacks: 2,
    duration: Duration::Frames(60 * 5),
    stats: &[(DmgBonus, 18.0, SKILL)],
    per_stack: true,
    ..BUFF
};
static FROSTY_RESOLVE_SKILL: Gear = Gear {
    name: "Frosty Resolve 5pc (skill)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 22.5, GLACIO)],
    ..BUFF
};

const GUSTS_OF_WELKIN_FIVE: Gear = Gear {
    grants: &[
        Change { when: Trigger::Inflicts(&[&EROSION]), gives: &[own(&GUSTS_OF_WELKIN_BUFF)], ..CHANGE },
        Change { when: Trigger::Inflicts(&[&EROSION]), gives: &[team(&GUSTS_OF_WELKIN_TEAM)], ..CHANGE },
    ],
    ..PIECE
};
static GUSTS_OF_WELKIN_BUFF: Gear =
    Gear { name: "Gusts of Welkin 5pc", duration: Duration::Frames(60 * 20), stats: &[(DmgBonus, 15.0, AERO)], ..BUFF };
static GUSTS_OF_WELKIN_TEAM: Gear = Gear {
    name: "Gusts of Welkin 5pc (team)",
    duration: Duration::Frames(60 * 20),
    stats: &[(DmgBonus, 15.0, AERO)],
    ..BUFF
};

const WINDWARD_FIVE: Gear =
    Gear { after_hit: &[Change { when: Trigger::Enemy(&EROSION), gives: &[own(&WINDWARD_BUFF)], ..CHANGE }], ..PIECE };
static WINDWARD_BUFF: Gear = Gear {
    name: "Windward Pilgrimage 5pc",
    duration: Duration::Frames(60 * 10),
    stats: &[(CritRate, 10.0, ANY), (DmgBonus, 30.0, AERO)],
    ..BUFF
};
