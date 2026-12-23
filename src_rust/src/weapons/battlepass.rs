use super::ranks;
use crate::engine::prelude::*;

pub static LUMINGLOSS: [Weapon; 5] = ranks!(R => {
    static PALE_GALE: Gear = Gear {
        name: "Lumingloss: Pale Gale",
        duration: Duration::Frames(60 * 10),
        stats: &[
            (DmgBonus, [20.0, 31.0, 42.0, 53.0, 64.0][R], BASIC),
            (DmgBonus, [20.0, 31.0, 42.0, 53.0, 64.0][R], HEAVY),
        ],
        ..BUFF
    };
    Weapon {
        id: 21020074,
        kind: WeaponType::Sword,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Lumingloss",
            stats: &[(BaseAtk, 387.5, ANY), (BonusAtk, 36.45, ANY)],
            grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&PALE_GALE)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static AUGMENT: [Weapon; 5] = ranks!(R => {
    static FORGIVING_RESILIENCE: Gear = Gear {
        name: "Augment: Forgiving Resilience",
        duration: Duration::Frames(60 * 15),
        stats: &[(BonusAtk, [15.0, 23.25, 31.5, 39.75, 48.0][R], ANY)],
        ..BUFF
    };
    Weapon {
        id: 21050074,
        kind: WeaponType::Rectifier,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Augment",
            stats: &[(BaseAtk, 412.5, ANY), (CritRate, 20.25, ANY)],
            grants: &[Change {
                when: Trigger::Cast(&[Cast::Liberation]),
                gives: &[own(&FORGIVING_RESILIENCE)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static FEATHER_EDGE: [Weapon; 5] = ranks!(R => {
    static TIDE_HUNTERS: Gear = Gear {
        name: "Feather Edge: Oath of Tide Hunters",
        duration: Duration::Frames(60 * 15),
        stats: &[
            (BonusAtk, [7.2, 11.1, 15.1, 19.0, 23.0][R], ANY),
            (DmgBonus, [10.8, 16.7, 22.6, 28.6, 34.5][R], LIBERATION),
        ],
        ..BUFF
    };
    Weapon {
        id: 21020104,
        kind: WeaponType::Sword,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Feather Edge",
            stats: &[(BaseAtk, 412.5, ANY), (CritRate, 20.25, ANY)],
            grants: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&TIDE_HUNTERS)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static RADIANT_DAWN: [Weapon; 5] = ranks!(R => {
    static TIDE_HUNTERS: Gear = Gear {
        name: "Radiant Dawn: Oath of Tide Hunters",
        duration: Duration::Frames(60 * 10),
        stats: &[
            (BonusAtk, [9.0, 13.9, 18.9, 23.8, 28.8][R], ANY),
            (DmgBonus, [9.0, 13.9, 18.9, 23.8, 28.8][R], BASIC),
        ],
        ..BUFF
    };
    Weapon {
        id: 21050104,
        kind: WeaponType::Rectifier,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Radiant Dawn",
            stats: &[(BaseAtk, 412.5, ANY), (CritDmg, 40.5, ANY)],
            grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&TIDE_HUNTERS)], ..CHANGE }],
            ..PIECE
        },
    }
});
