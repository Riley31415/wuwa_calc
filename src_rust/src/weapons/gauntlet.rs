use super::ranks;
use crate::engine::prelude::*;
use crate::gear::{loaded, weapon, weapon_with};

loaded! { [Weapon]:
    VERITYS_HANDLE = weapon_with(Rarity::Limited, "Verity's Handle", VERITYS_HANDLE_GEAR);
    TRAGICOMEDY = weapon(Rarity::Limited, "Tragicomedy");
    BLAZING_JUSTICE = weapon(Rarity::Limited, "Blazing Justice");
    SOLSWORN_CIPHERS = weapon(Rarity::Limited, "Solsworn Ciphers");
    IUNO_SIG = weapon_with(Rarity::Limited, "Moongazer's Sigil", IUNO_SIG_GEAR);
    DAYBREAKERS_SPINE = weapon(Rarity::Limited, "Daybreaker's Spine");
}

const VERITYS_HANDLE_GEAR: [Gear; 5] = ranks!(R => {
    static AD_VERITATEM: Gear = Gear {
        name: "Verity's Handle: Ad Veritatem",
        duration: Duration::Frames(60 * 8),
        stats: &[(DmgBonus, [48.0, 60.0, 72.0, 84.0, 96.0][R], LIBERATION)],
        lost_with_it: &[&EXTENSIONS],
        ..BUFF
    };
    static EXTENSIONS: Gear = Gear { max_stacks: 3, ..BUFF };
    Gear {
        on_cast: Some(|f| {
            if f.casting(Cast::Skill) && f.is_held(&EXTENSIONS) {
                f.extend(&AD_VERITATEM, 60 * 5);
                f.remove(&EXTENSIONS, 1);
            }
            if f.casting(Cast::Liberation) {
                f.apply(&AD_VERITATEM, 1);
                f.hold(&EXTENSIONS, 3);
            }
        }),
        ..PIECE
    }
});

const IUNO_SIG_GEAR: [Gear; 5] = ranks!(R => {
    const DEF_IGNORE: f64 = [7.2, 8.4, 9.6, 10.8, 12.0][R];
    static LIBERATION_DMG: Gear = Gear {
        name: "Moongazer's Sigil: Plenilune Radiance (intro/lib)",
        duration: Duration::Frames(60 * 15),
        stats: &[(DmgBonus, [20.0, 25.0, 30.0, 35.0, 40.0][R], LIBERATION)],
        ..BUFF
    };
    static FULL_STACKS: Gear = Gear {
        name: "Moongazer's Sigil: Plenilune Radiance (intro)",
        duration: Duration::Frames(60 * 3),
        stats: &[(DefIgnore, 5.0 * DEF_IGNORE, LIBERATION)],
        ..BUFF
    };
    static SHIELD_STACKS: Gear = Gear {
        name: "Moongazer's Sigil: Plenilune Radiance (shield)",
        max_stacks: 5,
        duration: Duration::Frames(60 * 7),
        stats: &[(DefIgnore, DEF_IGNORE, LIBERATION)],
        per_stack: true,
        when: Trigger::Not(&Trigger::Held(&FULL_STACKS)),
        ..BUFF
    };
    Gear {
        grants: &[
            Change {
                when: Trigger::Cast(&[Cast::Intro, Cast::Liberation]),
                gives: &[own(&LIBERATION_DMG)],
                ..CHANGE
            },
            Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&FULL_STACKS)], ..CHANGE },
            Change { when: Trigger::Applied(&[&SHIELD]), gives: &[own(&SHIELD_STACKS).each()], ..CHANGE },
        ],
        ..PIECE
    }
});
