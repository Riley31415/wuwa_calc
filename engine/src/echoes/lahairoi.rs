use super::echo::*;
use crate::buffs::{
    B24, B25, B26, B27, B28, B29, B30, B31, B32, B39, B40, B6000189, B6000195, B6000198, B6000200, B6000244,
};
use crate::cooldowns::P30;
use crate::engine::prelude::*;
use crate::gear::{echo, echo_with, echoes, loaded, sonata};

echoes! {
    NAMELESS_EXPLORER_MAINSLOT [NAMELESS_EXPLORER] = echo(6000192);
    HYVATIA_MAINSLOT [HYVATIA] = echo_with(6000189, hyvatia);
    REACTOR_HUSK_MAINSLOT [REACTOR_HUSK] = echo(6000190);
    SPACETREK_EXPLORER_MAINSLOT [SPACETREK_EXPLORER] = echo_with(6000184, spacetrek_explorer);
    VOIDBORNE_CONSTRUCT_MAINSLOT [VOIDBORNE_CONSTRUCT] =
        echo_with(6000199, voidborne_construct);
    GLOMMOTH_MAINSLOT [GLOMMOTH] = echo_with(6000195, glommoth);
    NEBULOUS_CANNON_MAINSLOT [NEBULOUS_CANNON] = echo(6000179);
    COLLAPSAR_BLADE_MAINSLOT [COLLAPSAR_BLADE] = echo_with(6000180, collapsar_blade);
    TRICKSTER_MAINSLOT [TRICKSTER] = echo_with(6000200, trickster);
    VOIDWING_MOTH_MAINSLOT [VOIDWING_MOTH] = echo_with(6000198, voidwing_moth);
    ADAM_SMASHER_MAINSLOT [ADAM_SMASHER] = echo_with(6000201, adam_smasher);
    SIGILLUM_MAINSLOT [SIGILLUM] = echo_with(6000191, sigillum);
    POLEMOS_MAINSLOT [POLEMOS] = echo_with(6000244, polemos);
    VOW_FOR_TOMORROW_ECHO_MAINSLOT [VOW_FOR_TOMORROW_ECHO] = echo_with(6000245, vow_for_tomorrow_echo);
}

loaded! { Sonata:
    SOUND_OF_TRUE_NAME = sonata(29, SOUND_OF_TRUE_NAME_FIVE);
    QUIET_SNOWFALL = sonata(30, QUIET_SNOWFALL_FIVE);
    NEONLIGHT_LEAP = sonata(24, NEONLIGHT_LEAP_FIVE);
    STARRY_RADIANCE = sonata(25, STARRY_RADIANCE_FIVE);
    CHROMATIC_FOAM = sonata(28, CHROMATIC_FOAM_FIVE);
    TRAILBLAZING_STAR = sonata(27, TRAILBLAZING_STAR_FIVE);
    GILDED_REVELATION = sonata(26, GILDED_REVELATION_FIVE);
    REEL = sonata(31, REEL_FIVE);
    SHATTERED_DREAMS = sonata(32, SHATTERED_DREAMS_ONE);
    THORNS_OF_AMBITION = sonata(39, THORNS_OF_AMBITION_FIVE);
    VOW_FOR_TOMORROW = sonata(40, VOW_FOR_TOMORROW_FIVE);
}

fn voidborne_construct(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.effect.name = "Reminiscence: Threnodian - Voidborne";
}

fn vow_for_tomorrow_echo(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.effect.name = "Vow for Tomorrow Echo";
}

fn spacetrek_explorer(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].bullets =
        &[Bullet { at: At::Frame(154), commit: Some(0), kind: NONE, on_hit: Some(gain_shield), ..BULLET }];
}

const QUIET_SNOWFALL_FIVE: Effect = Effect {
    grants: &[
        Change { when: Trigger::Inflicts(&[&CHAFE]), gives: &[own(&QUIET_SNOWFALL_GLACIO)], ..CHANGE },
        Change {
            when: Trigger::All(&[Trigger::Inflicts(&[&CHAFE]), Trigger::Not(&Trigger::Held(&SNOWFALL_COOLDOWN))]),
            gives: &[own(&SNOWFALL), own(&SNOWFALL_COOLDOWN)],
            ..CHANGE
        },
    ],
    ..PIECE
};
static SNOWFALL_COOLDOWN: Effect =
    Effect { rows: rows(&[passive(31000030003)]), duration: P30.cooldown(31000030003), ..BUFF };
static QUIET_SNOWFALL_GLACIO: Effect = Effect {
    name: "Wishes of Quiet Snowfall 5pc (chafe)",
    rows: rows(&[buff(31000030002)]),
    duration: B30.lasts(31000030002),
    stats: &[(DmgBonus, 10.0, GLACIO)],
    ..BUFF
};
static SNOWFALL: Effect = Effect {
    name: "Wishes of Quiet Snowfall 5pc: Snowfall",
    rows: rows(&[buff(31000030004)]),
    duration: B30.lasts(31000030004),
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
static SNOWFALL_CRIT: Effect = Effect {
    name: "Wishes of Quiet Snowfall 5pc (liberation)",
    rows: rows(&[buff(31000030008)]),
    duration: B30.lasts(31000030008),
    stats: &[(CritRate, 25.0, ANY)],
    on_after_hit: Some(|f| {
        if f.is_type(LIBERATION) && !f.is_held(&SNOWFALL_EXTEND_GAP) && f.stacks_of(&SNOWFALL_EXTENDS) < 6 {
            f.extend(&SNOWFALL_CRIT, const { B30.extends(31000030013) });
            f.apply(&SNOWFALL_EXTENDS, 1);
            f.apply(&SNOWFALL_EXTEND_GAP, 1);
        }
    }),
    ..BUFF
};
static SNOWFALL_EXTENDS: Effect = Effect { rows: rows(&[buff(31000030013), buff(31000030014)]), max_stacks: 6, ..BUFF };
static SNOWFALL_EXTEND_GAP: Effect =
    Effect { rows: rows(&[buff(31000030012)]), duration: B30.cooldown(31000030012), ..BUFF };
static SNOWFALL_OUTRO: Effect = Effect {
    name: "Wishes of Quiet Snowfall 5pc (outro)",
    rows: rows(&[buff(31000030006)]),
    duration: B30.lasts(31000030006),
    stats: &[(DmgBonus, 25.0, GLACIO)],
    ..BUFF
};

const NEONLIGHT_LEAP_FIVE: Effect = Effect {
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&NEONLIGHT_LEAP_HANDOFF)], ..CHANGE }],
    ..PIECE
};
static NEONLIGHT_LEAP_HANDOFF: Effect = Effect {
    name: "Pact of Neonlight Leap 5pc (outro)",
    lost_on_swap: true,
    rows: rows(&[buff(31000024011), buff(31000024012)]),
    duration: B24.lasts(31000024011),
    stats: &[(BonusAtk, 15.0, ANY)],
    // Late: Denia grants Tune Break Boost from her own `convert`, which this would race.
    converts: &[Convert { from: TBB, per: 0.3, most: 15.0, to: (BonusAtk, ANY), late: true, ..CONVERT }],
    ..BUFF
};

const STARRY_RADIANCE_FIVE: Effect = Effect {
    grants: &[Change { when: Trigger::Applied(&[&HEALS]), gives: &[team(&STARRY_RADIANCE_TEAM)], ..CHANGE }],
    ..PIECE
};
static STARRY_RADIANCE_TEAM: Effect = Effect {
    name: "Halo of Starry Radiance 5pc",
    rows: rows(&[buff(31000025017)]),
    duration: B25.lasts(31000025017),
    converts: &[Convert { from: OfftuneBuildup, per: 0.2, most: 25.0, to: (BonusAtk, ANY), ..CONVERT }],
    ..BUFF
};

const CHROMATIC_FOAM_FIVE: Effect = Effect {
    grants: &[Change { when: Trigger::Inflicts(&[&BURST]), gives: &[own(&CHROMATIC_FOAM_BUFF)], ..CHANGE }],
    ..PIECE
};
static CHROMATIC_FOAM_BUFF: Effect = Effect {
    name: "Chromatic Foam 5pc",
    rows: rows(&[buff(31000028002)]),
    duration: B28.lasts(31000028002),
    stats: &[(DmgBonus, 10.0, FUSION)],
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&CHROMATIC_FOAM_HANDOFF)], ..CHANGE }],
    ..BUFF
};
static CHROMATIC_FOAM_HANDOFF: Effect = Effect {
    name: "Chromatic Foam 5pc (outro)",
    rows: rows(&[buff(31000028003)]),
    duration: B28.lasts(31000028003),
    stats: &[(DmgBonus, 25.0, FUSION)],
    ..BUFF
};

const GILDED_REVELATION_FIVE: Effect = Effect {
    after_hit: &[Change { when: Trigger::Type(&[BASIC]), gives: &[own(&GILDED_REVELATION_STACKS)], ..CHANGE }],
    ..PIECE
};
static GILDED_REVELATION_STACKS: Effect = Effect {
    name: "Rite of Gilded Revelation 5pc",
    max_stacks: 3,
    rows: rows(&[buff(31000026011)]),
    duration: B26.lasts(31000026011),
    stats: &[(DmgBonus, 10.0, SPECTRO)],
    per_stack: true,
    pays: &[Pay {
        when: Trigger::All(&[Trigger::Stacks(3), Trigger::Cast(&[Cast::Liberation])]),
        stats: &[(DmgBonus, 40.0, BASIC)],
        ..PAY
    }],
    ..BUFF
};

fn collapsar_blade(slot: &mut Mainslot, casts: &mut Vec<Action>) {
    slot.stats = &[(DmgBonus, 12.0, ELECTRO), (DmgBonus, 12.0, BASIC)];
    *casts = vec![Action {
        name: named("Twin Nova: Collapsar Blade"),
        anim_priority: &[(0, 0), (300, 5)],
        cooldown: casts[0].cooldown,
        element: ELECTRO,
        scaling: Scaling::Atk,
        bullets: &COLLAPSAR_SHOTS,
        ..transform(310, Some(0))
    }];
}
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

const LUCY: u32 = 1511;
const REBECCA: u32 = 1308;
fn adam_smasher(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.effect.name = "Nightmare: Adam Smasher";
    slot.effect.stats = &[(CritRate, 15.0, ANY)];
    slot.effect.when = Trigger::If(|f| matches!(f.me().resonator.id, LUCY | REBECCA));
}

const AEMEATH: u32 = 1210;
fn sigillum(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.effect.stats = &[(DmgBonus, 25.0, LIBERATION)];
    slot.effect.when = Trigger::If(|f| f.me().resonator.id == AEMEATH);
}

const THORNS_OF_AMBITION_FIVE: Effect = Effect {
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
};
static THORNS_TRUCE: Effect = Effect {
    name: "Thorns of Ambition: Truce",
    rows: rows(&[buff(31000039005)]),
    duration: B39.lasts(31000039005),
    ..BUFF
};
static THORNS_GREED: Effect = Effect {
    name: "Thorns of Ambition: Greed",
    rows: rows(&[buff(31000039004)]),
    duration: B39.lasts(31000039004),
    ..BUFF
};
static THORNS_OF_AMBITION_HANDOFF: Effect = Effect {
    name: "Thorns of Ambition 5pc (outro)",
    lost_on_swap: true,
    rows: rows(&[buff(31000039003)]),
    duration: B39.lasts(31000039003),
    stats: &[(BonusAtk, 40.0, ANY)],
    ..BUFF
};

const VOW_FOR_TOMORROW_FIVE: Effect = Effect {
    grants: &[
        Change { when: Trigger::Applied(&[&HEALS]), gives: &[own(&VOW_DUSK)], ..CHANGE },
        Change { when: Trigger::Applied(&[&HP_LOSS]), gives: &[own(&VOW_DAWN)], ..CHANGE },
        Change {
            when: Trigger::All(&[
                Trigger::Applied(&[&HEALS, &HP_LOSS]),
                Trigger::Held(&VOW_DUSK),
                Trigger::Held(&VOW_DAWN),
            ]),
            takes: &[own(&VOW_DUSK), own(&VOW_DAWN)],
            gives: &[team(&VOW_FOR_TOMORROW_TEAM)],
            ..CHANGE
        },
    ],
    ..PIECE
};
static VOW_DUSK: Effect = Effect {
    name: "Vow for Tomorrow: Dusk",
    rows: rows(&[buff(31000040003)]),
    duration: B40.lasts(31000040003),
    ..BUFF
};
static VOW_DAWN: Effect = Effect {
    name: "Vow for Tomorrow: Dawn",
    rows: rows(&[buff(31000040004)]),
    duration: B40.lasts(31000040004),
    ..BUFF
};
static VOW_FOR_TOMORROW_TEAM: Effect = Effect {
    name: "Vow for Tomorrow 5pc",
    rows: rows(&[
        buff(31000040006),
        buff(31000040007),
        buff(31000040008),
        buff(31000040009),
        buff(31000040010),
        buff(31000040011),
    ]),
    duration: B40.lasts(31000040006),
    stats: &[(DmgBonus, 25.0, ANY)],
    ..BUFF
};

const TRAILBLAZING_STAR_FIVE: Effect = Effect {
    grants: &[Change {
        when: Trigger::Inflicts(&[&BURST, &RUPTURE_SHIFTING]),
        gives: &[own(&TRAILBLAZING_STAR_BUFF)],
        ..CHANGE
    }],
    ..PIECE
};
static TRAILBLAZING_STAR_BUFF: Effect = Effect {
    name: "Trailblazing Star 5pc",
    rows: rows(&[buff(31000027003), buff(31000027004)]),
    duration: B27.lasts(31000027003),
    stats: &[(CritRate, 20.0, ANY), (DmgBonus, 20.0, FUSION)],
    ..BUFF
};

const SOUND_OF_TRUE_NAME_FIVE: Effect = Effect {
    after_hit: &[Change { when: Trigger::Type(&[ECHO]), gives: &[own(&SOUND_OF_TRUE_NAME_BUFF)], ..CHANGE }],
    ..PIECE
};
static SOUND_OF_TRUE_NAME_BUFF: Effect = Effect {
    name: "Sound of True Name 5pc",
    rows: rows(&[buff(31000029002), buff(31000029003)]),
    duration: B29.lasts(31000029002),
    stats: &[(CritRate, 20.0, ECHO), (DmgBonus, 15.0, AERO)],
    ..BUFF
};

const REEL_FIVE: Effect = Effect {
    grants: &[Change {
        when: Trigger::Inflicts(&[&RUPTURE_SHIFTING, &STRAIN_SHIFTING]),
        gives: &[team(&REEL_TEAM)],
        ..CHANGE
    }],
    ..PIECE
};
static REEL_TEAM: Effect = Effect {
    name: "Reel of Spliced Memories 5pc (team)",
    rows: rows(&[buff(31000031002)]),
    duration: B31.lasts(31000031002),
    stats: &[(TBB, 20.0, ANY)],
    ..BUFF
};

const SHATTERED_DREAMS_ONE: Effect = Effect {
    grants: &[Change { when: Trigger::Inflicts(&[&HACK_SHIFTING]), gives: &[own(&SHATTERED_DREAMS_BUFF)], ..CHANGE }],
    ..PIECE
};
static SHATTERED_DREAMS_BUFF: Effect = Effect {
    name: "Shadow of Shattered Dreams 1pc",
    rows: rows(&[buff(31000032003), buff(31000032004)]),
    duration: B32.lasts(31000032003),
    stats: &[(DmgBonus, 35.0, BASIC), (DmgBonus, 35.0, HEAVY)],
    ..BUFF
};

readies_outro! {
    hyvatia, "Hyvatia", B6000189,
    280036001 => 280036002, 280036003, 280036004, 280036005, 280036006, 280036007;
    (DmgBonus, 10.0, ANY)
}

readies_outro! { glommoth, "Glommoth", B6000195, 200131001 => 200131002; (DmgBonus, 12.0, GLACIO) }

readies_outro! { voidwing_moth, "Voidwing Moth", B6000198, 200134001 => 200134002; (BonusAtk, 12.0, ANY) }

readies_outro! { trickster, "Reminiscence: Denia", B6000200, 280040001 => 280040002; (DmgBonus, 12.0, FUSION) }

readies_outro! { polemos, "Polemos", B6000244, 280047001 => 280047002; (BonusAtk, 10.0, ANY) }
