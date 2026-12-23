use super::ranks;
use crate::engine::prelude::*;

macro_rules! concerto_weapon {
    ($id:literal, $name:literal, $kind:ident) => {
        ranks!(R => {
            static GAP: Gear = Gear { duration: Duration::Frames(60 * 20), ..BUFF };
            Weapon {
                id: $id,
                kind: WeaponType::$kind,
                tier: Rarity::FreeS0,
                gear: Gear {
                    name: $name,
                    stats: &[(BaseAtk, 337.5, ANY), (ER, 51.84, ANY)],
                    at_cast: &[Change {
                        when: Trigger::All(&[Trigger::Cast(&[Cast::Skill]), Trigger::Not(&Trigger::Held(&GAP))]),
                        gains: concerto([800.0, 1000.0, 1200.0, 1400.0, 1600.0][R]),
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
pub static OVERTURE: [Weapon; 5] = concerto_weapon!(21020024, "Overture", Sword);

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
