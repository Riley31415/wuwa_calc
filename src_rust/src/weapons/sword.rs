use super::ranks;
use crate::engine::prelude::*;

pub static BLAZING_BRILLIANCE: [Weapon; 5] = ranks!(R => {
    const FULL: i32 = 14;
    // Reaching the full 14 starts its 12s, and no stack lands while they run.
    static SEARING_FEATHER: Gear = Gear {
        name: "Blazing Brilliance: Crimson Phoenix",
        max_stacks: FULL,
        duration: Duration::By(|_, stacks| if stacks >= FULL { 60 * 12 } else { 0 }),
        stats: &[(DmgBonus, [4.0, 5.0, 6.0, 7.0, 8.0][R], SKILL)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(30), ..BUFF };
    fn gain(f: &mut Fight, n: i32) {
        if f.stacks_of(&SEARING_FEATHER) < FULL {
            f.apply(&SEARING_FEATHER, n);
        }
    }
    Weapon {
        id: 21020016,
        kind: WeaponType::Sword,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Blazing Brilliance",
            stats: &[
                (BaseAtk, 587.5, ANY),
                (CritDmg, 48.6, ANY),
                (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY),
            ],
            on_cast: Some(|f| {
                if f.casting(Cast::Skill) {
                    gain(f, 5);
                }
            }),
            on_dealt: Some(|f| {
                if !f.is_held(&GAP) {
                    gain(f, 1);
                    f.apply(&GAP, 1);
                }
            }),
            ..PIECE
        },
    }
});
