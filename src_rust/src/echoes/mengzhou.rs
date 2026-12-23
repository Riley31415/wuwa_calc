use super::echo::*;
use crate::engine::prelude::*;

pub static MYRIAD_SNARE_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Myriad Snare: Rustfire Chassis", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, FUSION), (DmgBonus, 12.0, HEAVY)],
    actions: &[&MYRIAD_SNARE],
};
pub static MYRIAD_SNARE: Action = Action {
    label: "Myriad Snare",
    mainslot: Some(&MYRIAD_SNARE_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: FUSION,
    scaling: Scaling::Hp,
    bullets: &[
        blow(43, 0, 1020.0, &[(Kind::Energy, 380.0)]),
        blow(43, 0, 37.0, &[]),
        blow(49, 0, 37.0, &[]),
        blow(55, 0, 37.0, &[]),
        blow(84, 0, 37.0, &[]),
        blow(86, 0, 37.0, &[]),
    ],
    ..SUMMON
};

pub static LAMP_STACKS: Gear = Gear {
    name: "Lamp of Nether Road 5pc",
    max_stacks: 4,
    duration: Duration::Frames(60 * 5),
    stats: &[(CritRate, 5.0, ANY)],
    per_stack: true,
    pays: &[Pay { when: Trigger::Stacks(4), stats: &[(DmgBonus, 15.0, FUSION)], ..PAY }],
    ..BUFF
};
pub static LAMP: Sonata = Sonata {
    five: Gear {
        name: "Lamp of Nether Road 5pc",
        grants: &[Change { when: Trigger::Applied(&[&SHIELD]), gives: &[own(&LAMP_STACKS).each()], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Lamp of Nether Road 2pc", stats: &[(BonusHp, 10.0, ANY)], ..PIECE },
    echoes: &[&MYRIAD_SNARE_MAINSLOT, &CALAMITY_EFFIGY_MAINSLOT, &FORBIDDEN_BASTION_MAINSLOT],
    ..SONATA
};

pub static CALAMITY_EFFIGY_STRAIN: Gear = Gear {
    name: "Calamity Effigy (strain)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 10.0, AERO)],
    ..BUFF
};
pub static CALAMITY_EFFIGY_MAINSLOT: Mainslot = Mainslot {
    gear: Gear {
        name: "Calamity Effigy",
        grants: &[Change {
            when: Trigger::Inflicts(&[&STRAIN_SHIFTING]),
            gives: &[own(&CALAMITY_EFFIGY_STRAIN)],
            ..CHANGE
        }],
        ..PIECE
    },
    cost: 4,
    stats: &[(DmgBonus, 10.0, AERO)],
    actions: &[&CALAMITY_EFFIGY],
};
pub static CALAMITY_EFFIGY: Action = Action {
    label: "Calamity Effigy",
    mainslot: Some(&CALAMITY_EFFIGY_MAINSLOT.gear),
    end_position: Some(Position::Grounded),
    cooldown: Some(60 * 25),
    element: AERO,
    scaling: Scaling::Atk,
    bullets: &[blow(80, 61, 40500.0, &[(Kind::Energy, 562.0)])],
    ..transform(106, Some(96))
};

pub static HEART_OF_EVILS_PURGE: Sonata = Sonata {
    five: Gear {
        name: "Heart of Evil's Purge 5pc",
        grants: &[Change {
            when: Trigger::Inflicts(&[&STRAIN_SHIFTING]),
            gives: &[own(&HEART_OF_EVILS_PURGE_BUFF)],
            ..CHANGE
        }],
        ..PIECE
    },
    two: Gear { name: "Heart of Evil's Purge 2pc", stats: &[(DmgBonus, 10.0, AERO)], ..PIECE },
    echoes: &[&MYRIAD_SNARE_MAINSLOT, &CALAMITY_EFFIGY_MAINSLOT, &FORBIDDEN_BASTION_MAINSLOT],
    ..SONATA
};
pub static HEART_OF_EVILS_PURGE_BUFF: Gear = Gear {
    name: "Heart of Evil's Purge 5pc",
    duration: Duration::Frames(60 * 15),
    stats: &[(CritDmg, 20.0, ANY), (DmgBonus, 30.0, AERO)],
    ..BUFF
};

pub static THOUSAND_PUPPET_PAVILION_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Thousand-Puppet Pavilion", ..PIECE },
    cost: 4,
    stats: &[(DmgBonus, 12.0, HAVOC), (DmgBonus, 12.0, HEAVY)],
    actions: &[&THOUSAND_PUPPET_PAVILION],
};
pub static THOUSAND_PUPPET_PAVILION: Action = Action {
    label: "Thousand-Puppet Pavilion",
    mainslot: Some(&THOUSAND_PUPPET_PAVILION_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 20),
    end_skill: Some(12),
    element: HAVOC,
    scaling: Scaling::Atk,
    bullets: &[blow(47, 0, 10944.0, &[(Kind::Energy, 152.0)])],
    gear: Gear { on_cast: Some(|f| f.hold(&BLADES_OF_THOUSAND_MEMORIES, 4)), ..BUFF },
    ..PSEUDO_TRANSFORM
};
pub static BLADE_OF_THOUSAND_MEMORIES: Action = Action {
    label: "Echo - Blade of Thousand Memories",
    element: HAVOC,
    scaling: Scaling::Atk,
    kind: Some(ECHO),
    bullets: &[blow(20, 20, 4104.0, &[(Kind::Energy, 57.0)])],
    ..ACTION
};
static BLADE_GAP: Gear = Gear { duration: Duration::Frames(60), ..BUFF };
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

pub static FEATHERED_TRACE: Sonata = Sonata {
    five: Gear {
        name: "Song of Feathered Trace 5pc",
        grants: &[
            Change { when: Trigger::Inflicts(&[&HAVOC_BANE]), gives: &[own(&XUANLINGS_FEATHER)], ..CHANGE },
            Change { when: Trigger::Inflicts(&[&CHAFE]), gives: &[team(&CHONGMINGS_FEATHER)], ..CHANGE },
        ],
        ..PIECE
    },
    two: Gear { name: "Song of Feathered Trace 2pc", stats: &[(ER, 10.0, ANY)], ..PIECE },
    echoes: &[&THOUSAND_PUPPET_PAVILION_MAINSLOT, &FORBIDDEN_BASTION_MAINSLOT],
    ..SONATA
};
pub static XUANLINGS_FEATHER: Gear = Gear {
    name: "Song of Feathered Trace 5pc: Xuanling's Feather",
    duration: Duration::Frames(60 * 15),
    stats: &[(CritRate, 20.0, ANY), (DmgBonus, 35.0, HEAVY)],
    ..BUFF
};
pub static CHONGMINGS_FEATHER: Gear = Gear {
    name: "Song of Feathered Trace 5pc: Chongming's Feather",
    duration: Duration::Frames(60 * 10),
    stats: &[(BonusAtk, 25.0, ANY)],
    ..BUFF
};

pub static FORBIDDEN_BASTION_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Forbidden Bastion", ..PIECE },
    cost: 3,
    stats: &[(HealingBonus, 10.0, ANY)],
    actions: &[&FORBIDDEN_BASTION],
};
pub static FORBIDDEN_BASTION: Action = Action {
    label: "Forbidden Bastion",
    mainslot: Some(&FORBIDDEN_BASTION_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: GLACIO,
    scaling: Scaling::Atk,
    bullets: &[blow(78, 0, 23760.0, &[(Kind::Energy, 330.0)])],
    ..SUMMON
};

const FLARE_OR_UNISON: Trigger = Trigger::Any(&[Trigger::Inflicts(&[&FLARE]), GAINED_UNISON, UNISON_RESPONDED]);
pub static SUHSIN_BUFF: Gear = Gear {
    name: "Reminiscence: Suhsin (flare/unison)",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 10.0, ELECTRO)],
    ..BUFF
};
pub static SUHSIN_MAINSLOT: Mainslot = Mainslot {
    gear: Gear {
        name: "Reminiscence: Suhsin",
        grants: &[Change { when: FLARE_OR_UNISON, gives: &[own(&SUHSIN_BUFF)], ..CHANGE }],
        ..PIECE
    },
    cost: 4,
    stats: &[(DmgBonus, 10.0, ELECTRO)],
    actions: &[&SUHSIN],
};
pub static SUHSIN: Action = Action {
    label: "Reminiscence: Suhsin",
    mainslot: Some(&SUHSIN_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: ELECTRO,
    scaling: Scaling::Atk,
    bullets: &[
        blow(58, 0, 2736.0, &[(Kind::Energy, 38.0)]),
        blow(63, 0, 2736.0, &[(Kind::Energy, 38.0)]),
        blow(67, 0, 2736.0, &[(Kind::Energy, 38.0)]),
        blow(73, 0, 2736.0, &[(Kind::Energy, 38.0)]),
        blow(93, 0, 16416.0, &[(Kind::Energy, 228.0)]),
    ],
    ..SUMMON
};

pub static SOULFRAYER_MAINSLOT: Mainslot =
    Mainslot { gear: Gear { name: "Soulfrayer", ..PIECE }, cost: 3, stats: &[], actions: &[&SOULFRAYER] };
pub static SOULFRAYER: Action = Action {
    label: "Soulfrayer",
    mainslot: Some(&SOULFRAYER_MAINSLOT.gear),
    cast_position: Some(Position::Grounded),
    cooldown: Some(60 * 20),
    element: ELECTRO,
    scaling: Scaling::Atk,
    bullets: &[
        blow(240, 0, 9118.0, &[(Kind::Energy, 126.0)]),
        blow(257, 0, 9118.0, &[(Kind::Energy, 126.0)]),
        blow(274, 0, 9118.0, &[(Kind::Energy, 126.0)]),
    ],
    gear: Gear { at_cast: &[Change { gives: &[next(&SOULFRAYER_OUTRO)], ..CHANGE }], ..BUFF },
    ..SUMMON
};
pub static SOULFRAYER_OUTRO: Gear = Gear {
    name: "Soulfrayer: Outro",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 12.0, ELECTRO)],
    ..BUFF
};

pub static SWORN_VIGIL: Sonata = Sonata {
    five: Gear {
        name: "Heart of Sworn Vigil 5pc",
        grants: &[Change { when: FLARE_OR_UNISON, gives: &[own(&SWORN_VIGIL_BUFF)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Heart of Sworn Vigil 2pc", stats: &[(DmgBonus, 10.0, ELECTRO)], ..PIECE },
    echoes: &[&SUHSIN_MAINSLOT, &FORMRENDER_MAINSLOT, &SOULFRAYER_MAINSLOT],
    ..SONATA
};
pub static SWORN_VIGIL_BUFF: Gear = Gear {
    name: "Heart of Sworn Vigil 5pc",
    duration: Duration::Frames(60 * 30),
    stats: &[(CritRate, 15.0, ANY), (DmgBonus, 22.5, ELECTRO)],
    ..BUFF
};

pub static ELECTRIC_REFLECTION: Sonata = Sonata {
    five: Gear {
        name: "Flash of Electric Reflection 5pc",
        grants: &[Change { when: Trigger::Inflicts(&[&FLARE]), gives: &[own(&ELECTRIC_REFLECTION_BUFF)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Flash of Electric Reflection 2pc", stats: &[(DmgBonus, 10.0, ELECTRO)], ..PIECE },
    echoes: &[&SUHSIN_MAINSLOT, &SOULFRAYER_MAINSLOT],
    ..SONATA
};
pub static ELECTRIC_REFLECTION_BUFF: Gear = Gear {
    name: "Flash of Electric Reflection 5pc",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 10.0, ELECTRO)],
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&ELECTRIC_REFLECTION_HANDOFF)], ..CHANGE }],
    ..BUFF
};
pub static ELECTRIC_REFLECTION_HANDOFF: Gear = Gear {
    name: "Flash of Electric Reflection 5pc (outro)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 25.0, ELECTRO)],
    ..BUFF
};

pub static FORMRENDER_MAINSLOT: Mainslot = Mainslot {
    gear: Gear { name: "Formrender", ..PIECE },
    cost: 3,
    stats: &[(ER, 10.0, ANY)],
    actions: &[&FORMRENDER],
};
pub static FORMRENDER: Action = Action {
    label: "Formrender",
    mainslot: Some(&FORMRENDER_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    element: FUSION,
    scaling: Scaling::Atk,
    bullets: &[blow(68, 0, 27360.0, &[(Kind::Energy, 380.0)])],
    ..SUMMON
};

pub static TINGED_YEARNING: Sonata = Sonata {
    five: Gear {
        name: "Flower of Tinged Yearning 5pc",
        grants: &[Change { when: Trigger::Applied(&[&HEALS]), gives: &[team(&TINGED_YEARNING_TEAM)], ..CHANGE }],
        ..PIECE
    },
    two: Gear { name: "Flower of Tinged Yearning 2pc", stats: &[(HealingBonus, 10.0, ANY)], ..PIECE },
    echoes: &[&THOUSAND_PUPPET_PAVILION_MAINSLOT, &FORMRENDER_MAINSLOT],
    ..SONATA
};
pub static TINGED_YEARNING_TEAM: Gear = Gear {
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
pub static TINGED_YEARNING_UNISON: Gear = Gear {
    name: "Flower of Tinged Yearning 5pc (unison)",
    stats: &[(BonusAtk, 15.0, ANY)],
    when: Trigger::Team(&TINGED_YEARNING_TEAM),
    lost_on: Some(Trigger::Not(&Trigger::Team(&TINGED_YEARNING_TEAM))),
    ..BUFF
};
