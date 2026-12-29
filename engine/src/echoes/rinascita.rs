use super::echo::*;
use crate::buffs::{B10, B11, B12, B13, B16, B17};
use crate::engine::prelude::*;
use crate::gear::{echo, echo_with, echoes, loaded, sonata};

echoes! {
    SENTRY_CONSTRUCT_MAINSLOT [SENTRY_CONSTRUCT] = echo(6000083);
    NM_HERON_MAINSLOT [NM_HERON] = echo(6000087);
    LORELEI_MAINSLOT [LORELEI] = echo(6000082);
    DRAGON_OF_DIRGE_MAINSLOT [DRAGON_OF_DIRGE] = echo_with(6000084, dragon_of_dirge);
    NM_HECATE_MAINSLOT [NM_HECATE] = echo(6000115);
    NM_LAMPY_MAINSLOT [NM_LAMPY] = echo(6000105);
    HECATE_MAINSLOT [HECATE] = echo(6000085);
    NM_KELPIE_MAINSLOT [NM_KELPIE] = echo_with(6000113, nm_kelpie);
    FLEURDELYS_MAINSLOT [FLEURDELYS] = echo_with(6000106, fleurdelys);
    CAPITANEUS_MAINSLOT [CAPITANEUS] = echo(6000104);
    NM_MOURNING_AIX_MAINSLOT [NM_MOURNING_AIX] = echo_with(6000092, nm_mourning_aix);
}

loaded! { Sonata:
    FROSTY_RESOLVE = sonata(10, FROSTY_RESOLVE_FIVE);
    MIDNIGHT_VEIL = sonata(12, MIDNIGHT_VEIL_FIVE);
    TIDEBREAKING = sonata(14, TIDEBREAKING_FIVE);
    EMPYREAN_ANTHEM = sonata(13, EMPYREAN_ANTHEM_FIVE);
    GUSTS_OF_WELKIN = sonata(16, GUSTS_OF_WELKIN_FIVE);
    WINDWARD = sonata(17, WINDWARD_FIVE);
    ETERNAL_RADIANCE = sonata(11, ETERNAL_RADIANCE_FIVE);
}

const MIDNIGHT_VEIL_FIVE: Effect = Effect {
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Outro]), plays: &[&MIDNIGHT_VEIL_BURST], ..CHANGE }],
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&MIDNIGHT_VEIL_OUTRO)], ..CHANGE }],
    ..PIECE
};
static MIDNIGHT_VEIL_BURST: Action = Action {
    name: named("Outro - Midnight Veil"),
    element: HAVOC,
    scaling: Scaling::Atk,
    kind: OUTRO,
    bullets: &[blow(0, 0, 48000.0, &[])],
    ..ACTION
};
static MIDNIGHT_VEIL_OUTRO: Effect = Effect {
    name: "Midnight Veil 5pc (outro)",
    rows: rows(&[buff(31000012003)]),
    duration: B12.lasts(31000012003),
    stats: &[(DmgBonus, 15.0, HAVOC)],
    ..BUFF
};

const TIDEBREAKING_FIVE: Effect =
    Effect { converts: &[Convert { from: ER, step: 250.0, per: 30.0, most: 30.0, ..CONVERT }], ..PIECE };

const EMPYREAN_ANTHEM_FIVE: Effect = Effect {
    after_hit: &[Change { when: Trigger::Type(&[COORDINATED]), gives: &[team(&EMPYREAN_ANTHEM_TEAM)], ..CHANGE }],
    ..PIECE
};
static EMPYREAN_ANTHEM_TEAM: Effect = Effect {
    name: "Empyrean Anthem 5pc (team)",
    rows: rows(&[buff(31000013003)]),
    duration: B13.lasts(31000013003),
    sleeps: B13.sleeps(31000013003),
    stats: &[(BonusAtk, 20.0, ANY)],
    ..BUFF
};

const ETERNAL_RADIANCE_FIVE: Effect = Effect {
    grants: &[Change { when: Trigger::Inflicts(&[&FRAZZLE, &EMBER]), gives: &[own(&ETERNAL_RADIANCE_CRIT)], ..CHANGE }],
    after_hit: &[Change {
        when: Trigger::If(|f| f.enemy_stacks(&FRAZZLE) >= 10 || f.enemy_stacks(&EMBER) >= 10),
        gives: &[own(&ETERNAL_RADIANCE_SPECTRO)],
        ..CHANGE
    }],
    ..PIECE
};
static ETERNAL_RADIANCE_CRIT: Effect = Effect {
    name: "Eternal Radiance 5pc (frazzle)",
    rows: rows(&[buff(31000011002)]),
    duration: B11.lasts(31000011002),
    stats: &[(CritRate, 20.0, ANY)],
    ..BUFF
};
static ETERNAL_RADIANCE_SPECTRO: Effect = Effect {
    name: "Eternal Radiance 5pc (10 stacks)",
    rows: rows(&[buff(31000011004)]),
    duration: B11.lasts(31000011004),
    stats: &[(DmgBonus, 15.0, SPECTRO)],
    ..BUFF
};

fn nm_kelpie(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.effect.at_cast =
        const { &[Change { when: Trigger::Cast(&[Cast::Outro]), plays: &[&NM_KELPIE_OUTRO], ..CHANGE }] };
}
static NM_KELPIE_OUTRO: Action = Action {
    name: named("Echo - Nightmare: Kelpie").note("Outro"),
    element: AERO,
    scaling: Scaling::Atk,
    kind: ECHO,
    bullets: &[blow(79, 0, 40500.0, &[(Energy, 281.0)])],
    ..ACTION
};

const ROVER_AERO: u32 = 1406;
const CARTETHYIA: u32 = 1409;
fn fleurdelys(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.effect.stats = &[(DmgBonus, 10.0, AERO)];
    slot.effect.when = Trigger::If(|f| matches!(f.me().resonator.id, ROVER_AERO | CARTETHYIA));
}

fn dragon_of_dirge(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].end_skill = Some(108);
    casts[0].end_position = Midair;
}

fn nm_mourning_aix(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].effect = Effect { stats: &[(DmgBonus, 100.0, ANY)], when: Trigger::Enemy(&FRAZZLE), ..BUFF };
}

const FROSTY_RESOLVE_FIVE: Effect = Effect {
    grants: &[
        Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&FROSTY_RESOLVE_LIBERATION)], ..CHANGE },
        Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&FROSTY_RESOLVE_SKILL)], ..CHANGE },
    ],
    ..PIECE
};
static FROSTY_RESOLVE_LIBERATION: Effect = Effect {
    name: "Frosty Resolve 5pc (liberation)",
    max_stacks: 2,
    rows: rows(&[buff(31000010002)]),
    duration: B10.lasts(31000010002),
    stats: &[(DmgBonus, 18.0, SKILL)],
    per_stack: true,
    ..BUFF
};
static FROSTY_RESOLVE_SKILL: Effect = Effect {
    name: "Frosty Resolve 5pc (skill)",
    rows: rows(&[buff(31000010004)]),
    duration: B10.lasts(31000010004),
    stats: &[(DmgBonus, 22.5, GLACIO)],
    ..BUFF
};

const GUSTS_OF_WELKIN_FIVE: Effect = Effect {
    grants: &[
        Change { when: Trigger::Inflicts(&[&EROSION]), gives: &[own(&GUSTS_OF_WELKIN_BUFF)], ..CHANGE },
        Change { when: Trigger::Inflicts(&[&EROSION]), gives: &[team(&GUSTS_OF_WELKIN_TEAM)], ..CHANGE },
    ],
    ..PIECE
};
static GUSTS_OF_WELKIN_BUFF: Effect = Effect {
    name: "Gusts of Welkin 5pc",
    rows: rows(&[buff(31000016002)]),
    duration: B16.lasts(31000016002),
    stats: &[(DmgBonus, 15.0, AERO)],
    ..BUFF
};
static GUSTS_OF_WELKIN_TEAM: Effect = Effect {
    name: "Gusts of Welkin 5pc (team)",
    rows: rows(&[buff(31000016003)]),
    duration: B16.lasts(31000016003),
    stats: &[(DmgBonus, 15.0, AERO)],
    ..BUFF
};

const WINDWARD_FIVE: Effect = Effect {
    after_hit: &[Change { when: Trigger::Enemy(&EROSION), gives: &[own(&WINDWARD_BUFF)], ..CHANGE }],
    ..PIECE
};
static WINDWARD_BUFF: Effect = Effect {
    name: "Windward Pilgrimage 5pc",
    rows: rows(&[buff(31000017002), buff(31000017003)]),
    duration: B17.lasts(31000017002),
    stats: &[(CritRate, 10.0, ANY), (DmgBonus, 30.0, AERO)],
    ..BUFF
};
