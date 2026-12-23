use super::ranks;
use crate::engine::prelude::*;

pub static AUTUMNTRACE: [Weapon; 5] = ranks!(R => {
    static EDGE_DIRECTION: Gear = Gear {
        name: "Autumntrace: Edge Direction",
        max_stacks: 5,
        duration: Duration::Frames(60 * 7),
        stats: &[(BonusAtk, [4.0, 6.2, 8.4, 10.6, 12.8][R], ANY)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(60), ..BUFF };
    Weapon {
        rank: R + 1,
        id: 21010074,
        kind: WeaponType::Broadblade,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Autumntrace",
            stats: &[(BaseAtk, 412.5, ANY), (CritRate, 20.25, ANY)],
            after_hit: &[Change {
                when: Trigger::All(&[Trigger::Type(&[BASIC, HEAVY]), Trigger::Not(&Trigger::Held(&GAP))]),
                gives: &[own(&EDGE_DIRECTION), own(&GAP)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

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
        rank: R + 1,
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

pub static THUNDERBOLT: [Weapon; 5] = ranks!(R => {
    static UNSTOPPABLE: Gear = Gear {
        name: "Thunderbolt: Unstoppable",
        max_stacks: 3,
        duration: Duration::Frames(60 * 10),
        stats: &[(DmgBonus, [7.0, 11.0, 15.0, 19.0, 23.0][R], SKILL)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(60), ..BUFF };
    Weapon {
        rank: R + 1,
        id: 21030074,
        kind: WeaponType::Pistols,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Thunderbolt",
            stats: &[(BaseAtk, 387.5, ANY), (BonusAtk, 36.45, ANY)],
            after_hit: &[Change {
                when: Trigger::All(&[Trigger::Type(&[BASIC, HEAVY]), Trigger::Not(&Trigger::Held(&GAP))]),
                gives: &[own(&UNSTOPPABLE), own(&GAP)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static STONARD: [Weapon; 5] = ranks!(R => {
    static WALLBREAKER: Gear = Gear {
        name: "Stonard: Wallbreaker",
        duration: Duration::Frames(60 * 15),
        stats: &[(DmgBonus, [18.0, 27.0, 36.0, 45.0, 54.0][R], LIBERATION)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21040074,
        kind: WeaponType::Gauntlets,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Stonard",
            stats: &[(BaseAtk, 412.5, ANY), (CritRate, 20.25, ANY)],
            grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&WALLBREAKER)], ..CHANGE }],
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
        rank: R + 1,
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

pub static AUREATE_ZENITH: [Weapon; 5] = ranks!(R => {
    static TIDE_HUNTERS: Gear = Gear {
        name: "Aureate Zenith: Oath of Tide Hunters",
        duration: Duration::Frames(60 * 15),
        stats: &[
            (BonusAtk, [7.2, 11.1, 15.1, 19.0, 23.0][R], ANY),
            (DmgBonus, [10.8, 16.7, 22.6, 28.6, 34.5][R], HEAVY),
        ],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21010104,
        kind: WeaponType::Broadblade,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Aureate Zenith",
            stats: &[(BaseAtk, 412.5, ANY), (CritDmg, 40.5, ANY)],
            grants: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&TIDE_HUNTERS)], ..CHANGE }],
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
        rank: R + 1,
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

pub static SOLAR_FLAME: [Weapon; 5] = ranks!(R => {
    static TIDE_HUNTERS: Gear = Gear {
        name: "Solar Flame: Oath of Tide Hunters",
        max_stacks: 4,
        duration: Duration::Frames(60 * 7),
        stats: &[(BonusAtk, [2.2, 3.4, 4.7, 5.9, 7.2][R], ANY), (DmgBonus, [2.2, 3.4, 4.7, 5.9, 7.2][R], HEAVY)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(60), ..BUFF };
    Weapon {
        rank: R + 1,
        id: 21030104,
        kind: WeaponType::Pistols,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Solar Flame",
            stats: &[(BaseAtk, 412.5, ANY), (CritRate, 20.25, ANY)],
            after_hit: &[Change {
                when: Trigger::All(&[Trigger::Type(&[BASIC, HEAVY]), Trigger::Not(&Trigger::Held(&GAP))]),
                gives: &[own(&TIDE_HUNTERS), own(&GAP)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static AETHER_STRIKE: [Weapon; 5] = ranks!(R => {
    static TIDE_HUNTERS: Gear = Gear {
        name: "Aether Strike: Oath of Tide Hunters",
        duration: Duration::Frames(60 * 15),
        stats: &[
            (BonusAtk, [7.2, 11.1, 15.1, 19.0, 23.0][R], ANY),
            (DmgBonus, [10.8, 16.7, 22.6, 28.6, 34.5][R], LIBERATION),
        ],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21040104,
        kind: WeaponType::Gauntlets,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Aether Strike",
            stats: &[(BaseAtk, 412.5, ANY), (CritDmg, 40.5, ANY)],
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
        rank: R + 1,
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
