use super::ranks;
use crate::engine::prelude::*;

macro_rules! concerto_weapon {
    ($id:literal, $name:literal, $kind:ident) => {
        ranks!(R => {
            static GAP: Gear = Gear { duration: Duration::Frames(60 * 20), ..BUFF };
            Weapon {
                rank: R + 1,
                id: $id,
                kind: WeaponType::$kind,
                tier: Rarity::FreeS0,
                gear: Gear {
                    name: $name,
                    stats: &[(BaseAtk, 337.5, ANY), (ER, 51.84, ANY)],
                    at_cast: &[Change {
                        when: Trigger::All(&[Trigger::Cast(&[Cast::Skill]), Trigger::Not(&Trigger::Held(&GAP))]),
                        gains: &[(Concerto, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R])],
                        gives: &[own(&GAP)],
                        ..CHANGE
                    }],
                    ..PIECE
                },
            }
        })
    };
}
pub static VARIATION: [Weapon; 5] = concerto_weapon!(21050024, "Variation", Rectifier);
pub static MARCATO: [Weapon; 5] = concerto_weapon!(21040024, "Marcato", Gauntlets);
pub static CADENZA: [Weapon; 5] = concerto_weapon!(21030024, "Cadenza", Pistols);
pub static OVERTURE: [Weapon; 5] = concerto_weapon!(21020024, "Overture", Sword);
pub static DISCORD: [Weapon; 5] = concerto_weapon!(21010024, "Discord", Broadblade);

pub static STATIC_MIST: [Weapon; 5] = ranks!(R => {
    static STORMY_RESOLUTION: Gear = Gear {
        name: "Static Mist: Stormy Resolution",
        duration: Duration::Frames(60 * 14),
        stats: &[(BonusAtk, [10.0, 12.5, 15.0, 17.5, 20.0][R], ANY)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21030015,
        kind: WeaponType::Pistols,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Static Mist",
            stats: &[(BaseAtk, 587.5, ANY), (CritRate, 24.3, ANY), (ER, [12.8, 16.0, 19.2, 22.4, 25.6][R], ANY)],
            grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&STORMY_RESOLUTION)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static EMERALD_OF_GENESIS: [Weapon; 5] = ranks!(R => {
    static STORMY_RESOLUTION: Gear = Gear {
        name: "Emerald of Genesis: Stormy Resolution",
        max_stacks: 2,
        duration: Duration::Frames(60 * 10),
        stats: &[(BonusAtk, [6.0, 7.5, 9.0, 10.5, 12.0][R], ANY)],
        per_stack: true,
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21020015,
        kind: WeaponType::Sword,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Emerald of Genesis",
            stats: &[(BaseAtk, 587.5, ANY), (CritRate, 24.3, ANY), (ER, [12.8, 16.0, 19.2, 22.4, 25.6][R], ANY)],
            grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&STORMY_RESOLUTION)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static COSMIC_RIPPLES: [Weapon; 5] = ranks!(R => {
    static STORMY_RESOLUTION: Gear = Gear {
        name: "Cosmic Ripples: Stormy Resolution",
        max_stacks: 5,
        duration: Duration::Frames(60 * 8),
        stats: &[(DmgBonus, [3.2, 4.0, 4.8, 5.6, 6.4][R], BASIC)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(30), ..BUFF };
    Weapon {
        rank: R + 1,
        id: 21050015,
        kind: WeaponType::Rectifier,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Cosmic Ripples",
            stats: &[(BaseAtk, 500.0, ANY), (BonusAtk, 54.0, ANY), (ER, [12.8, 16.0, 19.2, 22.4, 25.6][R], ANY)],
            after_hit: &[Change {
                when: Trigger::All(&[Trigger::Not(&Trigger::Held(&GAP)), Trigger::Type(&[BASIC])]),
                gives: &[own(&STORMY_RESOLUTION), own(&GAP)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static ABYSS_SURGES: [Weapon; 5] = ranks!(R => {
    static STORMY_RESOLUTION_SKILL: Gear = Gear {
        name: "Abyss Surges: Stormy Resolution (skill)",
        duration: Duration::Frames(60 * 8),
        stats: &[(DmgBonus, [10.0, 12.5, 15.0, 17.5, 20.0][R], BASIC)],
        ..BUFF
    };
    static STORMY_RESOLUTION_BASIC: Gear = Gear {
        name: "Abyss Surges: Stormy Resolution (basic)",
        duration: Duration::Frames(60 * 8),
        stats: &[(DmgBonus, [10.0, 12.5, 15.0, 17.5, 20.0][R], SKILL)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21040015,
        kind: WeaponType::Gauntlets,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Abyss Surges",
            stats: &[(BaseAtk, 587.5, ANY), (BonusAtk, 36.45, ANY), (ER, [12.8, 16.0, 19.2, 22.4, 25.6][R], ANY)],
            after_hit: &[
                Change { when: Trigger::Type(&[SKILL]), gives: &[own(&STORMY_RESOLUTION_SKILL)], ..CHANGE },
                Change { when: Trigger::Type(&[BASIC]), gives: &[own(&STORMY_RESOLUTION_BASIC)], ..CHANGE },
            ],
            ..PIECE
        },
    }
});

pub static LUSTROUS_RAZOR: [Weapon; 5] = ranks!(R => {
    static STORMY_RESOLUTION: Gear = Gear {
        name: "Lustrous Razor: Stormy Resolution",
        max_stacks: 3,
        duration: Duration::Frames(60 * 12),
        stats: &[(DmgBonus, [7.0, 8.75, 10.5, 12.25, 14.0][R], LIBERATION)],
        per_stack: true,
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21010015,
        kind: WeaponType::Broadblade,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Lustrous Razor",
            stats: &[(BaseAtk, 587.5, ANY), (BonusAtk, 36.45, ANY), (ER, [12.8, 16.0, 19.2, 22.4, 25.6][R], ANY)],
            grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&STORMY_RESOLUTION)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static RADIANCE_CLEAVER: [Weapon; 5] = ranks!(R => {
    static EDGE_BREAKER: Gear = Gear {
        name: "Radiance Cleaver: Edge Breaker",
        duration: Duration::Frames(60 * 3),
        stats: &[(DmgBonus, [24.0, 27.0, 30.0, 33.0, 36.0][R], LIBERATION)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21010045,
        kind: WeaponType::Broadblade,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Radiance Cleaver",
            stats: &[(BaseAtk, 587.5, ANY), (CritDmg, 48.6, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            after_hit: &[Change { when: Trigger::Enemy(&STRAIN_INTERFERED), gives: &[own(&EDGE_BREAKER)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static PULSATION_BRACER: [Weapon; 5] = ranks!(R => {
    static BARRIER_BREACHER: Gear = Gear {
        name: "Pulsation Bracer: Barrier Breacher",
        max_stacks: 4,
        duration: Duration::Frames(60 * 3),
        stats: &[(DmgBonus, [6.0, 6.7, 7.5, 8.2, 9.0][R], BASIC)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(30), ..BUFF };
    Weapon {
        rank: R + 1,
        id: 21040045,
        kind: WeaponType::Gauntlets,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Pulsation Bracer",
            stats: &[(BaseAtk, 587.5, ANY), (CritRate, 24.3, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            after_hit: &[Change {
                when: Trigger::All(&[Trigger::Not(&Trigger::Held(&GAP)), Trigger::Enemy(&STRAIN_INTERFERED)]),
                gives: &[own(&BARRIER_BREACHER), own(&GAP)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static LASER_SHEARER: [Weapon; 5] = ranks!(R => {
    static SIGNAL_CATCHER: Gear = Gear {
        name: "Laser Shearer: Signal Catcher",
        duration: Duration::Frames(60 * 3),
        stats: &[(DmgBonus, [24.0, 27.0, 30.0, 33.0, 36.0][R], SKILL)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21020045,
        kind: WeaponType::Sword,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Laser Shearer",
            stats: &[(BaseAtk, 587.5, ANY), (ER, 38.88, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            after_hit: &[Change { when: Trigger::Enemy(&STRAIN_INTERFERED), gives: &[own(&SIGNAL_CATCHER)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static BLOODPACTS_PLEDGE: [Weapon; 5] = ranks!(R => {
    static HARMONIOUS_VIBRANCY: Gear = Gear {
        name: "Bloodpact's Pledge: Harmonious Vibrancy",
        duration: Duration::Frames(60 * 6),
        stats: &[(DmgBonus, [10.0, 14.0, 18.0, 22.0, 26.0][R], SKILL)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21020046,
        kind: WeaponType::Sword,
        tier: Rarity::FreeS6,
        gear: Gear {
            name: "Bloodpact's Pledge",
            stats: &[(BaseAtk, 587.5, ANY), (ER, 38.88, ANY)],
            grants: &[Change { when: Trigger::Applied(&[&HEALS]), gives: &[own(&HARMONIOUS_VIBRANCY)], ..CHANGE }],
            ..PIECE
        },
    }
});
pub static BLOODPACT_AERO_AMP: [Gear; 5] = ranks!(R => {
    Gear {
        name: "Bloodpact's Pledge: Harmonious Vibrancy",
        duration: Duration::Frames(60 * 30),
        stats: &[(Amp, [10.0, 14.0, 18.0, 22.0, 26.0][R], AERO)],
        when: Trigger::Active,
        ..BUFF
    }
});

pub static BOSON_ASTROLABE: [Weapon; 5] = ranks!(R => {
    static PATH_OBSERVER: Gear = Gear {
        name: "Boson Astrolabe: Path Observer",
        duration: Duration::Frames(60 * 14),
        stats: &[
            (BonusAtk, [12.0, 13.5, 15.0, 16.5, 18.0][R], ANY),
            (DmgBonus, [12.0, 13.5, 15.0, 16.5, 18.0][R], BASIC),
        ],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21050045,
        kind: WeaponType::Rectifier,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Boson Astrolabe",
            stats: &[(BaseAtk, 525.0, ANY), (ER, 38.88, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            every_hit: Some(|f| {
                if f.casting(Cast::TuneBreak) {
                    f.apply(&PATH_OBSERVER, 1);
                }
            }),
            ..PIECE
        },
    }
});

pub static PHASIC_HOMOGENIZER: [Weapon; 5] = ranks!(R => {
    static INSIGHT_BEARER: Gear = Gear {
        name: "Phasic Homogenizer: Insight Bearer",
        duration: Duration::Frames(60 * 14),
        stats: &[(DmgBonus, [20.0, 22.5, 25.0, 27.5, 30.0][R], ANY)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21030045,
        kind: WeaponType::Pistols,
        tier: Rarity::FreeS0,
        gear: Gear {
            name: "Phasic Homogenizer",
            stats: &[(BaseAtk, 587.5, ANY), (CritDmg, 48.6, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            every_hit: Some(|f| {
                if f.casting(Cast::TuneBreak) {
                    f.apply(&INSIGHT_BEARER, 1);
                }
            }),
            ..PIECE
        },
    }
});

pub static OLD_FANG: [Weapon; 5] = ranks!(R => {
    static BONE_GRIP: Gear = Gear {
        name: "Old Fang: Bone Grip",
        max_stacks: 3,
        duration: Duration::Frames(60 * 30),
        stats: &[(CritDmg, [12.0, 15.0, 18.0, 21.0, 24.0][R], LIBERATION)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(30), ..BUFF };
    // region-locked: "While in the Lawless Zone, Calcharo's Crit. DMG is increased by 100%" (CN: Crit. Rate)
    // static LAWLESS_ZONE: Gear = Gear { name: "Old Fang: Lawless Zone", stats: &[(CritRate, 100.0, ANY)], ..BUFF };
    Weapon {
        rank: R + 1,
        id: 21010114,
        kind: WeaponType::Broadblade,
        tier: Rarity::FreeS6,
        gear: Gear {
            name: "Old Fang",
            stats: &[
                (BaseAtk, 462.5, ANY),
                (CritRate, 12.15, ANY),
                (DmgBonus, [12.0, 15.0, 18.0, 21.0, 24.0][R], LIBERATION),
            ],
            after_hit: &[Change {
                when: Trigger::All(&[Trigger::Type(&[LIBERATION]), Trigger::Not(&Trigger::Held(&GAP))]),
                gives: &[own(&BONE_GRIP), own(&GAP)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static OCEANS_GIFT: [Weapon; 5] = ranks!(R => {
    static FISH_CATCH: Gear = Gear {
        name: "Ocean's Gift: Fish Catch",
        max_stacks: 4,
        duration: Duration::Frames(60 * 6),
        stats: &[(DmgBonus, [6.0, 7.0, 8.0, 9.0, 10.0][R], SPECTRO)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(60), ..BUFF };
    Weapon {
        rank: R + 1,
        id: 21050027,
        kind: WeaponType::Rectifier,
        tier: Rarity::FreeS6,
        gear: Gear {
            name: "Ocean's Gift",
            stats: &[(BaseAtk, 462.5, ANY), (BonusAtk, 18.225, ANY)],
            after_hit: &[Change {
                when: Trigger::All(&[Trigger::Enemy(&FRAZZLE), Trigger::Not(&Trigger::Held(&GAP))]),
                gives: &[own(&FISH_CATCH), own(&GAP)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});
