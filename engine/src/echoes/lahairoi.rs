use super::echo::*;
use crate::engine::prelude::*;
use crate::gear::{echo, echo_with, echoes, loaded, sonata};

echoes! {
    NAMELESS_EXPLORER_MAINSLOT [NAMELESS_EXPLORER] = echo("Nameless Explorer");
    HYVATIA_MAINSLOT [HYVATIA] = echo_with("Hyvatia", hyvatia);
    REACTOR_HUSK_MAINSLOT [REACTOR_HUSK] = echo("Reactor Husk");
    SPACETREK_EXPLORER_MAINSLOT [SPACETREK_EXPLORER] = echo_with("Spacetrek Explorer", spacetrek_explorer);
    VOIDBORNE_CONSTRUCT_MAINSLOT [VOIDBORNE_CONSTRUCT] =
        echo_with("Reminiscence: Threnodian - Voidborne Construct", voidborne_construct);
    GLOMMOTH_MAINSLOT [GLOMMOTH] = echo_with("Glommoth", glommoth);
    NEBULOUS_CANNON_MAINSLOT [NEBULOUS_CANNON] = echo("Twin Nova: Nebulous Cannon");
    COLLAPSAR_BLADE_MAINSLOT [COLLAPSAR_BLADE] = echo_with("Twin Nova: Collapsar Blade", collapsar_blade);
    TRICKSTER_MAINSLOT [TRICKSTER] = echo_with("Reminiscence: Denia", trickster);
    VOIDWING_MOTH_MAINSLOT [VOIDWING_MOTH] = echo_with("Voidwing Moth", voidwing_moth);
    ADAM_SMASHER_MAINSLOT [ADAM_SMASHER] = echo_with("Reminiscence - Nightmare: Adam Smasher", adam_smasher);
    SIGILLUM_MAINSLOT [SIGILLUM] = echo_with("Sigillum", sigillum);
    POLEMOS_MAINSLOT [POLEMOS] = echo_with("Polemos", polemos);
    VOW_FOR_TOMORROW_ECHO_MAINSLOT [VOW_FOR_TOMORROW_ECHO] = echo_with("Reminiscence: Satoris", vow_for_tomorrow_echo);
}

loaded! { Sonata:
    SOUND_OF_TRUE_NAME = sonata("Sound of True Name", SOUND_OF_TRUE_NAME_FIVE);
    QUIET_SNOWFALL = sonata("Wishes of Quiet Snowfall", QUIET_SNOWFALL_FIVE);
    NEONLIGHT_LEAP = sonata("Pact of Neonlight Leap", NEONLIGHT_LEAP_FIVE);
    STARRY_RADIANCE = sonata("Halo of Starry Radiance", STARRY_RADIANCE_FIVE);
    CHROMATIC_FOAM = sonata("Chromatic Foam", CHROMATIC_FOAM_FIVE);
    TRAILBLAZING_STAR = sonata("Trailblazing Star", TRAILBLAZING_STAR_FIVE);
    GILDED_REVELATION = sonata("Rite of Gilded Revelation", GILDED_REVELATION_FIVE);
    REEL = sonata("Reel of Spliced Memories", REEL_FIVE);
    SHATTERED_DREAMS = sonata("Shadow of Shattered Dreams", SHATTERED_DREAMS_ONE);
    THORNS_OF_AMBITION = sonata("Thorns of Ambition", THORNS_OF_AMBITION_FIVE);
    VOW_FOR_TOMORROW = sonata("Vow for Tomorrow", VOW_FOR_TOMORROW_FIVE);
}

fn voidborne_construct(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.gear.name = "Reminiscence: Threnodian - Voidborne";
}

fn vow_for_tomorrow_echo(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.gear.name = "Vow for Tomorrow Echo";
}

fn spacetrek_explorer(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].bullets =
        &[Bullet { at: At::Frame(154), commit: Some(0), kind: NONE, on_hit: Some(gain_shield), ..BULLET }];
}

const QUIET_SNOWFALL_FIVE: Gear = Gear {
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
static SNOWFALL_COOLDOWN: Gear = Gear { duration: Duration::Frames(60 * 25), ..BUFF };
static QUIET_SNOWFALL_GLACIO: Gear = Gear {
    name: "Wishes of Quiet Snowfall 5pc (chafe)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 10.0, GLACIO)],
    ..BUFF
};
static SNOWFALL: Gear = Gear {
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
static SNOWFALL_CRIT: Gear = Gear {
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
static SNOWFALL_OUTRO: Gear = Gear {
    name: "Wishes of Quiet Snowfall 5pc (outro)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 25.0, GLACIO)],
    ..BUFF
};

const NEONLIGHT_LEAP_FIVE: Gear = Gear {
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&NEONLIGHT_LEAP_HANDOFF)], ..CHANGE }],
    ..PIECE
};
static NEONLIGHT_LEAP_HANDOFF: Gear = Gear {
    name: "Pact of Neonlight Leap 5pc (outro)",
    lost_on_swap: true,
    duration: Duration::Frames(60 * 15),
    stats: &[(BonusAtk, 15.0, ANY)],
    // Late: Denia grants Tune Break Boost from her own `convert`, which this would race.
    converts: &[Convert { from: TBB, per: 0.3, most: 15.0, to: (BonusAtk, ANY), late: true, ..CONVERT }],
    ..BUFF
};

const STARRY_RADIANCE_FIVE: Gear = Gear {
    grants: &[Change { when: Trigger::Applied(&[&HEALS]), gives: &[team(&STARRY_RADIANCE_TEAM)], ..CHANGE }],
    ..PIECE
};
static STARRY_RADIANCE_TEAM: Gear = Gear {
    name: "Halo of Starry Radiance 5pc",
    duration: Duration::Frames(60 * 4),
    converts: &[Convert { from: OfftuneBuildup, per: 0.2, most: 25.0, to: (BonusAtk, ANY), ..CONVERT }],
    ..BUFF
};

const CHROMATIC_FOAM_FIVE: Gear = Gear {
    grants: &[Change { when: Trigger::Inflicts(&[&BURST]), gives: &[own(&CHROMATIC_FOAM_BUFF)], ..CHANGE }],
    ..PIECE
};
static CHROMATIC_FOAM_BUFF: Gear = Gear {
    name: "Chromatic Foam 5pc",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 10.0, FUSION)],
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&CHROMATIC_FOAM_HANDOFF)], ..CHANGE }],
    ..BUFF
};
static CHROMATIC_FOAM_HANDOFF: Gear = Gear {
    name: "Chromatic Foam 5pc (outro)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 25.0, FUSION)],
    ..BUFF
};

const GILDED_REVELATION_FIVE: Gear = Gear {
    after_hit: &[Change { when: Trigger::Type(&[BASIC]), gives: &[own(&GILDED_REVELATION_STACKS)], ..CHANGE }],
    ..PIECE
};
static GILDED_REVELATION_STACKS: Gear = Gear {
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

fn collapsar_blade(slot: &mut Mainslot, casts: &mut Vec<Action>) {
    slot.stats = &[(DmgBonus, 12.0, ELECTRO), (DmgBonus, 12.0, BASIC)];
    *casts = vec![Action {
        label: "Twin Nova: Collapsar Blade",
        anim_priority: &[(0, 0), (300, 5)],
        cooldown: Some(60 * 8),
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
    slot.gear.name = "Nightmare: Adam Smasher";
    slot.gear.stats = &[(CritRate, 15.0, ANY)];
    slot.gear.when = Trigger::If(|f| matches!(f.me().resonator.id, LUCY | REBECCA));
}

const AEMEATH: u32 = 1210;
fn sigillum(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.gear.stats = &[(DmgBonus, 25.0, LIBERATION)];
    slot.gear.when = Trigger::If(|f| f.me().resonator.id == AEMEATH);
}

const THORNS_OF_AMBITION_FIVE: Gear = Gear {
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
static THORNS_TRUCE: Gear = Gear { name: "Thorns of Ambition: Truce", duration: Duration::Frames(60 * 10), ..BUFF };
static THORNS_GREED: Gear = Gear { name: "Thorns of Ambition: Greed", duration: Duration::Frames(60 * 10), ..BUFF };
static THORNS_OF_AMBITION_HANDOFF: Gear = Gear {
    name: "Thorns of Ambition 5pc (outro)",
    lost_on_swap: true,
    duration: Duration::Frames(60 * 15),
    stats: &[(BonusAtk, 40.0, ANY)],
    ..BUFF
};

const VOW_FOR_TOMORROW_FIVE: Gear = Gear {
    grants: &[
        Change { when: Trigger::Applied(&[&HEALS]), gives: &[own(&VOW_DUSK)], ..CHANGE },
        Change { when: Trigger::Applied(&[&HP_LOSS]), gives: &[own(&VOW_DAWN)], ..CHANGE },
    ],
    after_hit: &[VOW_DAWN_AND_DUSK],
    at_end: &[VOW_DAWN_AND_DUSK],
    ..PIECE
};
const VOW_DAWN_AND_DUSK: Change = Change {
    when: Trigger::All(&[Trigger::Held(&VOW_DUSK), Trigger::Held(&VOW_DAWN)]),
    takes: &[own(&VOW_DUSK), own(&VOW_DAWN)],
    gives: &[team(&VOW_FOR_TOMORROW_TEAM)],
    ..CHANGE
};
static VOW_DUSK: Gear = Gear { name: "Vow for Tomorrow: Dusk", duration: Duration::Frames(60 * 3), ..BUFF };
static VOW_DAWN: Gear = Gear { name: "Vow for Tomorrow: Dawn", duration: Duration::Frames(60 * 3), ..BUFF };
static VOW_FOR_TOMORROW_TEAM: Gear =
    Gear { name: "Vow for Tomorrow 5pc", duration: Duration::Frames(60 * 30), stats: &[(DmgBonus, 25.0, ANY)], ..BUFF };

const TRAILBLAZING_STAR_FIVE: Gear = Gear {
    grants: &[Change {
        when: Trigger::Inflicts(&[&BURST, &RUPTURE_SHIFTING]),
        gives: &[own(&TRAILBLAZING_STAR_BUFF)],
        ..CHANGE
    }],
    ..PIECE
};
static TRAILBLAZING_STAR_BUFF: Gear = Gear {
    name: "Trailblazing Star 5pc",
    duration: Duration::Frames(60 * 8),
    stats: &[(CritRate, 20.0, ANY), (DmgBonus, 20.0, FUSION)],
    ..BUFF
};

const SOUND_OF_TRUE_NAME_FIVE: Gear = Gear {
    after_hit: &[Change { when: Trigger::Type(&[ECHO]), gives: &[own(&SOUND_OF_TRUE_NAME_BUFF)], ..CHANGE }],
    ..PIECE
};
static SOUND_OF_TRUE_NAME_BUFF: Gear = Gear {
    name: "Sound of True Name 5pc",
    duration: Duration::Frames(60 * 5),
    stats: &[(CritRate, 20.0, ECHO), (DmgBonus, 15.0, AERO)],
    ..BUFF
};

const REEL_FIVE: Gear = Gear {
    grants: &[Change {
        when: Trigger::Inflicts(&[&RUPTURE_SHIFTING, &STRAIN_SHIFTING]),
        gives: &[team(&REEL_TEAM)],
        ..CHANGE
    }],
    ..PIECE
};
static REEL_TEAM: Gear = Gear {
    name: "Reel of Spliced Memories 5pc (team)",
    duration: Duration::Frames(60 * 30),
    stats: &[(TBB, 20.0, ANY)],
    ..BUFF
};

const SHATTERED_DREAMS_ONE: Gear = Gear {
    grants: &[Change { when: Trigger::Inflicts(&[&HACK_SHIFTING]), gives: &[own(&SHATTERED_DREAMS_BUFF)], ..CHANGE }],
    ..PIECE
};
static SHATTERED_DREAMS_BUFF: Gear = Gear {
    name: "Shadow of Shattered Dreams 1pc",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 35.0, BASIC), (DmgBonus, 35.0, HEAVY)],
    ..BUFF
};

readies_outro! { hyvatia, "Hyvatia", (DmgBonus, 10.0, ANY) }

readies_outro! { glommoth, "Glommoth", (DmgBonus, 12.0, GLACIO) }

readies_outro! { voidwing_moth, "Voidwing Moth", (BonusAtk, 12.0, ANY) }

readies_outro! { trickster, "Reminiscence: Denia", (DmgBonus, 12.0, FUSION) }

readies_outro! { polemos, "Polemos", (BonusAtk, 10.0, ANY) }
