use super::echo::*;
use crate::engine::prelude::*;
use crate::gear::{echo, echo_with, echoes, loaded, sonata};

echoes! {
    MYRIAD_SNARE_MAINSLOT [MYRIAD_SNARE] = echo_with("Myriad Snare: Rustfire Chassis", myriad_snare);
    CALAMITY_EFFIGY_MAINSLOT [CALAMITY_EFFIGY] = echo_with("Calamity Effigy", calamity_effigy);
    THOUSAND_PUPPET_PAVILION_MAINSLOT [THOUSAND_PUPPET_PAVILION] =
        echo_with("Thousand-Puppet Pavilion", thousand_puppet_pavilion);
    FORBIDDEN_BASTION_MAINSLOT [FORBIDDEN_BASTION] = echo("Forbidden Bastion");
    SUHSIN_MAINSLOT [SUHSIN] = echo_with("Reminiscence: Suhsin the Inevitable", suhsin);
    SOULFRAYER_MAINSLOT [SOULFRAYER] = echo_with("Soulfrayer", soulfrayer);
    FORMRENDER_MAINSLOT [FORMRENDER] = echo("Formrender");
}

loaded! { Sonata:
    LAMP = sonata("Lamp of Nether Road", LAMP_FIVE);
    HEART_OF_EVILS_PURGE = sonata("Heart of Evil's Purge", HEART_OF_EVILS_PURGE_FIVE);
    FEATHERED_TRACE = sonata("Song of Feathered Trace", FEATHERED_TRACE_FIVE);
    SWORN_VIGIL = sonata("Heart of Sworn Vigil", SWORN_VIGIL_FIVE);
    ELECTRIC_REFLECTION = sonata("Flash of Electric Reflection", ELECTRIC_REFLECTION_FIVE);
    TINGED_YEARNING = sonata("Flower of Tinged Yearning", TINGED_YEARNING_FIVE);
}

fn myriad_snare(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].bullets = const {
        &[
            blow(43, 0, 1020.0, &[(Energy, 380.0)]),
            blow(43, 0, 37.0, &[]),
            blow(49, 0, 37.0, &[]),
            blow(55, 0, 37.0, &[]),
            blow(84, 0, 37.0, &[]),
            blow(86, 0, 37.0, &[]),
        ]
    };
}

const LAMP_FIVE: Gear = Gear {
    grants: &[Change { when: Trigger::Applied(&[&SHIELD]), gives: &[own(&LAMP_STACKS).each()], ..CHANGE }],
    ..PIECE
};
static LAMP_STACKS: Gear = Gear {
    name: "Lamp of Nether Road 5pc",
    max_stacks: 4,
    duration: Duration::Frames(60 * 5),
    expires_by: 1,
    stats: &[(CritRate, 5.0, ANY)],
    per_stack: true,
    pays: &[Pay { when: Trigger::Stacks(4), stats: &[(DmgBonus, 15.0, FUSION)], ..PAY }],
    ..BUFF
};

fn thousand_puppet_pavilion(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].gear.on_cast = Some(|f| f.hold(&BLADES_OF_THOUSAND_MEMORIES, 4));
    casts[0].end_skill = Some(12);
}
static BLADES_OF_THOUSAND_MEMORIES: Gear = Gear {
    name: "Blades of Thousand Memories",
    max_stacks: 4,
    duration: Duration::Frames(60 * 15),
    every_hit: Some(|f| {
        if f.is_active() && !f.is_held(&BLADE_GAP) && f.applied(&HAVOC_BANE) > 0 {
            f.remove(&BLADES_OF_THOUSAND_MEMORIES, 1);
            f.apply(&BLADE_GAP, 1);
            f.queue(&BLADE_OF_THOUSAND_MEMORIES);
        }
    }),
    ..BUFF
};
static BLADE_GAP: Gear = Gear { duration: Duration::Frames(60), ..BUFF };
static BLADE_OF_THOUSAND_MEMORIES: Action = Action {
    label: "Echo - Blade of Thousand Memories",
    element: HAVOC,
    scaling: Scaling::Atk,
    kind: ECHO,
    bullets: &[blow(20, 20, 4104.0, &[(Energy, 57.0)])],
    ..ACTION
};

const FEATHERED_TRACE_FIVE: Gear = Gear {
    grants: &[
        Change { when: Trigger::Inflicts(&[&HAVOC_BANE]), gives: &[own(&XUANLINGS_FEATHER)], ..CHANGE },
        Change { when: Trigger::Inflicts(&[&CHAFE]), gives: &[team(&CHONGMINGS_FEATHER)], ..CHANGE },
    ],
    ..PIECE
};
static XUANLINGS_FEATHER: Gear = Gear {
    name: "Song of Feathered Trace 5pc: Xuanling's Feather",
    duration: Duration::Frames(60 * 15),
    stats: &[(CritRate, 20.0, ANY), (DmgBonus, 35.0, HEAVY)],
    ..BUFF
};
static CHONGMINGS_FEATHER: Gear = Gear {
    name: "Song of Feathered Trace 5pc: Chongming's Feather",
    duration: Duration::Frames(60 * 10),
    stats: &[(BonusAtk, 25.0, ANY)],
    ..BUFF
};

const FLARE_OR_UNISON: Trigger = Trigger::Any(&[Trigger::Inflicts(&[&FLARE]), GAINED_UNISON, UNISON_RESPONDED]);
fn suhsin(slot: &mut Mainslot, casts: &mut Vec<Action>) {
    slot.gear.name = "Reminiscence: Suhsin";
    slot.gear.grants = const { &[Change { when: FLARE_OR_UNISON, gives: &[own(&SUHSIN_BUFF)], ..CHANGE }] };
    let last = casts.pop().unwrap();
    *casts = vec![Action { label: "Reminiscence: Suhsin", cooldown: Some(60 * 20), ..last }];
}
static SUHSIN_BUFF: Gear = Gear {
    name: "Reminiscence: Suhsin (flare/unison)",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 10.0, ELECTRO)],
    ..BUFF
};

const SWORN_VIGIL_FIVE: Gear =
    Gear { grants: &[Change { when: FLARE_OR_UNISON, gives: &[own(&SWORN_VIGIL_BUFF)], ..CHANGE }], ..PIECE };
static SWORN_VIGIL_BUFF: Gear = Gear {
    name: "Heart of Sworn Vigil 5pc",
    duration: Duration::Frames(60 * 30),
    stats: &[(CritRate, 15.0, ANY), (DmgBonus, 22.5, ELECTRO)],
    ..BUFF
};

const ELECTRIC_REFLECTION_FIVE: Gear = Gear {
    grants: &[Change { when: Trigger::Inflicts(&[&FLARE]), gives: &[own(&ELECTRIC_REFLECTION_BUFF)], ..CHANGE }],
    ..PIECE
};
static ELECTRIC_REFLECTION_BUFF: Gear = Gear {
    name: "Flash of Electric Reflection 5pc",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 10.0, ELECTRO)],
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&ELECTRIC_REFLECTION_OUTRO)], ..CHANGE }],
    ..BUFF
};
static ELECTRIC_REFLECTION_OUTRO: Gear = Gear {
    name: "Flash of Electric Reflection 5pc (outro)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 25.0, ELECTRO)],
    ..BUFF
};

const TINGED_YEARNING_FIVE: Gear = Gear {
    grants: &[Change { when: Trigger::Applied(&[&HEALS]), gives: &[team(&TINGED_YEARNING_TEAM)], ..CHANGE }],
    ..PIECE
};
static TINGED_YEARNING_TEAM: Gear = Gear {
    name: "Flower of Tinged Yearning 5pc (team)",
    duration: Duration::Frames(60 * 30),
    stats: &[(BonusAtk, 10.0, ANY)],
    grants: &[Change {
        when: Trigger::Any(&[GAINED_UNISON, UNISON_RESPONDED]),
        gives: &[own(&TINGED_YEARNING_UNISON)],
        ..CHANGE
    }],
    ..BUFF
};
static TINGED_YEARNING_UNISON: Gear = Gear {
    name: "Flower of Tinged Yearning 5pc (unison)",
    stats: &[(BonusAtk, 15.0, ANY)],
    when: Trigger::Team(&TINGED_YEARNING_TEAM),
    lost_on: Trigger::Not(&Trigger::Team(&TINGED_YEARNING_TEAM)),
    ..BUFF
};

const HEART_OF_EVILS_PURGE_FIVE: Gear = Gear {
    grants: &[Change {
        when: Trigger::Inflicts(&[&STRAIN_SHIFTING]),
        gives: &[own(&HEART_OF_EVILS_PURGE_BUFF)],
        ..CHANGE
    }],
    ..PIECE
};
static HEART_OF_EVILS_PURGE_BUFF: Gear = Gear {
    name: "Heart of Evil's Purge 5pc",
    duration: Duration::Frames(60 * 15),
    stats: &[(CritDmg, 20.0, ANY), (DmgBonus, 30.0, AERO)],
    ..BUFF
};

fn calamity_effigy(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.gear.grants = const {
        &[Change { when: Trigger::Inflicts(&[&STRAIN_SHIFTING]), gives: &[own(&CALAMITY_EFFIGY_BUFF)], ..CHANGE }]
    };
}
static CALAMITY_EFFIGY_BUFF: Gear =
    Gear { name: "Calamity Effigy", duration: Duration::Frames(60 * 15), stats: &[(DmgBonus, 10.0, AERO)], ..BUFF };

readies_outro! { soulfrayer, "Soulfrayer", (DmgBonus, 12.0, ELECTRO) }
