use super::ranks;
use crate::engine::prelude::*;
use crate::gear::{loaded, weapon};

loaded! { [Weapon]:
    AUTUMNTRACE = weapon(Rarity::FreeS0, "Autumntrace", AUTUMNTRACE_GEAR);
    LUMINGLOSS = weapon(Rarity::FreeS0, "Lumingloss", LUMINGLOSS_GEAR);
    THUNDERBOLT = weapon(Rarity::FreeS0, "Thunderbolt", THUNDERBOLT_GEAR);
    STONARD = weapon(Rarity::FreeS0, "Stonard", STONARD_GEAR);
    AUGMENT = weapon(Rarity::FreeS0, "Augment", AUGMENT_GEAR);
    AUREATE_ZENITH = weapon(Rarity::FreeS0, "Aureate Zenith", AUREATE_ZENITH_GEAR);
    FEATHER_EDGE = weapon(Rarity::FreeS0, "Feather Edge", FEATHER_EDGE_GEAR);
    SOLAR_FLAME = weapon(Rarity::FreeS0, "Solar Flame", SOLAR_FLAME_GEAR);
    AETHER_STRIKE = weapon(Rarity::FreeS0, "Aether Strike", AETHER_STRIKE_GEAR);
    RADIANT_DAWN = weapon(Rarity::FreeS0, "Radiant Dawn", RADIANT_DAWN_GEAR);
}

const AUTUMNTRACE_GEAR: [Gear; 5] = ranks!(R => {
    static EDGE_DIRECTION: Gear = Gear {
        name: "Autumntrace: Edge Direction",
        max_stacks: 5,
        duration: Duration::Frames(60 * 7),
        stats: &[(BonusAtk, [4.0, 6.2, 8.4, 10.6, 12.8][R], ANY)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(60 * 1), ..BUFF };
    Gear {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Type(&[BASIC, HEAVY]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&EDGE_DIRECTION), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const AUREATE_ZENITH_GEAR: [Gear; 5] = ranks!(R => {
    static OATH_OF_TIDE_HUNTERS: Gear = Gear {
        name: "Aureate Zenith: Oath of Tide Hunters",
        duration: Duration::Frames(60 * 15),
        stats: &[
            (BonusAtk, [7.2, 11.16, 15.12, 19.08, 23.04][R], ANY),
            (DmgBonus, [10.8, 16.74, 22.68, 28.62, 34.56][R], HEAVY),
        ],
        ..BUFF
    };
    Gear {
        grants: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&OATH_OF_TIDE_HUNTERS)], ..CHANGE }],
        ..PIECE
    }
});

const LUMINGLOSS_GEAR: [Gear; 5] = ranks!(R => {
    static PALE_GALE: Gear = Gear {
        name: "Lumingloss: Pale Gale",
        duration: Duration::Frames(60 * 10),
        stats: &[
            (DmgBonus, [20.0, 31.0, 42.0, 53.0, 64.0][R], BASIC),
            (DmgBonus, [20.0, 31.0, 42.0, 53.0, 64.0][R], HEAVY),
        ],
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(60 * 1), ..BUFF };
    Gear {
        grants: &[Change {
            when: Trigger::All(&[Trigger::Cast(&[Cast::Skill]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&PALE_GALE), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const FEATHER_EDGE_GEAR: [Gear; 5] = ranks!(R => {
    static OATH_OF_TIDE_HUNTERS: Gear = Gear {
        name: "Feather Edge: Oath of Tide Hunters",
        duration: Duration::Frames(60 * 15),
        stats: &[
            (BonusAtk, [7.2, 11.16, 15.12, 19.08, 23.04][R], ANY),
            (DmgBonus, [10.8, 16.74, 22.68, 28.62, 34.56][R], LIBERATION),
        ],
        ..BUFF
    };
    Gear {
        grants: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&OATH_OF_TIDE_HUNTERS)], ..CHANGE }],
        ..PIECE
    }
});

const THUNDERBOLT_GEAR: [Gear; 5] = ranks!(R => {
    static UNSTOPPABLE: Gear = Gear {
        name: "Thunderbolt: Unstoppable",
        max_stacks: 3,
        duration: Duration::Frames(60 * 10),
        stats: &[(DmgBonus, [7.0, 11.0, 15.0, 19.0, 23.0][R], SKILL)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(60 * 1), ..BUFF };
    Gear {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Type(&[BASIC, HEAVY]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&UNSTOPPABLE), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const SOLAR_FLAME_GEAR: [Gear; 5] = ranks!(R => {
    static OATH_OF_TIDE_HUNTERS: Gear = Gear {
        name: "Solar Flame: Oath of Tide Hunters",
        max_stacks: 4,
        duration: Duration::Frames(60 * 7),
        stats: &[
            (BonusAtk, [2.25, 3.48, 4.72, 5.96, 7.2][R], ANY),
            (DmgBonus, [2.25, 3.48, 4.72, 5.96, 7.2][R], HEAVY),
        ],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(60 * 1), ..BUFF };
    Gear {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Type(&[BASIC, HEAVY]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&OATH_OF_TIDE_HUNTERS), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const STONARD_GEAR: [Gear; 5] = ranks!(R => {
    static WALLBREAKER: Gear = Gear {
        name: "Stonard: Wallbreaker",
        duration: Duration::Frames(60 * 15),
        stats: &[(DmgBonus, [18.0, 27.0, 36.0, 45.0, 54.0][R], LIBERATION)],
        ..BUFF
    };
    Gear { grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&WALLBREAKER)], ..CHANGE }], ..PIECE }
});

const AETHER_STRIKE_GEAR: [Gear; 5] = ranks!(R => {
    static OATH_OF_TIDE_HUNTERS: Gear = Gear {
        name: "Aether Strike: Oath of Tide Hunters",
        duration: Duration::Frames(60 * 15),
        stats: &[
            (BonusAtk, [7.2, 11.16, 15.12, 19.08, 23.04][R], ANY),
            (DmgBonus, [10.8, 16.74, 22.68, 28.62, 34.56][R], LIBERATION),
        ],
        ..BUFF
    };
    Gear {
        grants: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&OATH_OF_TIDE_HUNTERS)], ..CHANGE }],
        ..PIECE
    }
});

const AUGMENT_GEAR: [Gear; 5] = ranks!(R => {
    static FORGIVING_RESILIENCE: Gear = Gear {
        name: "Augment: Forgiving Resilience",
        duration: Duration::Frames(60 * 15),
        stats: &[(BonusAtk, [15.0, 23.25, 31.5, 39.75, 48.0][R], ANY)],
        ..BUFF
    };
    Gear {
        grants: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&FORGIVING_RESILIENCE)], ..CHANGE }],
        ..PIECE
    }
});

const RADIANT_DAWN_GEAR: [Gear; 5] = ranks!(R => {
    static OATH_OF_TIDE_HUNTERS: Gear = Gear {
        name: "Radiant Dawn: Oath of Tide Hunters",
        duration: Duration::Frames(60 * 10),
        stats: &[
            (BonusAtk, [9.0, 13.95, 18.9, 23.85, 28.8][R], ANY),
            (DmgBonus, [9.0, 13.95, 18.9, 23.85, 28.8][R], BASIC),
        ],
        ..BUFF
    };
    Gear {
        grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&OATH_OF_TIDE_HUNTERS)], ..CHANGE }],
        ..PIECE
    }
});
