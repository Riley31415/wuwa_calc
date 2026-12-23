use super::ranks;
use crate::engine::prelude::*;

pub static RIME_DRAPED_SPROUTS: [Weapon; 5] = ranks!(R => {
    static OFF_FIELD: Gear = Gear {
        name: "Rime-Draped Sprouts: Panorama (outro)",
        duration: Duration::Frames(60 * 27),
        stats: &[(DmgBonus, [52.0, 65.0, 78.0, 91.0, 104.0][R], BASIC)],
        when: Trigger::Not(&Trigger::Active),
        ..BUFF
    };
    static PANORAMA: Gear = Gear {
        name: "Rime-Draped Sprouts: Panorama (skill)",
        max_stacks: 3,
        duration: Duration::Frames(60 * 6),
        stats: &[(DmgBonus, [12.0, 15.0, 18.0, 21.0, 24.0][R], BASIC)],
        per_stack: true,
        at_cast: &[Change {
            when: Trigger::All(&[Trigger::Cast(&[Cast::Outro]), Trigger::Stacks(3)]),
            takes: &[own(&PANORAMA)],
            gives: &[own(&OFF_FIELD)],
            ..CHANGE
        }],
        ..BUFF
    };
    Weapon {
        id: 21050026,
        kind: WeaponType::Rectifier,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Rime-Draped Sprouts",
            stats: &[
                (BaseAtk, 500.0, ANY),
                (CritDmg, 72.0, ANY),
                (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY),
            ],
            grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&PANORAMA)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static STRINGMASTER: [Weapon; 5] = ranks!(R => {
    const ATK: f64 = [12.0, 15.0, 18.0, 21.0, 24.0][R];
    static ELECTRIC_AMPLIFICATION: Gear = Gear {
        name: "Stringmaster: Electric Amplification",
        max_stacks: 2,
        duration: Duration::Frames(60 * 5),
        apply: Some(|f, row| {
            let share = if f.is_active() { 1.0 } else { 2.0 };
            row.add(BonusAtk, ATK * f.stacks as f64 * share, ANY);
        }),
        ..BUFF
    };
    Weapon {
        id: 21050016,
        kind: WeaponType::Rectifier,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Stringmaster",
            stats: &[(BaseAtk, 500.0, ANY), (CritRate, 36.0, ANY), (DmgBonus, ATK, ANY)],
            at_hit: &[Change { when: Trigger::Type(&[SKILL]), gives: &[own(&ELECTRIC_AMPLIFICATION)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static WHISPERS_OF_SIRENS: [Weapon; 5] = ranks!(R => {
    static GENTLE_DREAM: Gear = Gear {
        name: "Whispers of Sirens: Gentle Dream",
        max_stacks: 2,
        duration: Duration::Frames(60 * 10),
        lost_on: Some(Trigger::SwapOut),
        pays: &[
            Pay { stats: &[(DmgBonus, [40.0, 50.0, 60.0, 70.0, 80.0][R], BASIC)], ..PAY },
            Pay {
                when: Trigger::Stacks(2),
                stats: &[(ResIgnore, [12.0, 15.0, 18.0, 21.0, 24.0][R], HAVOC)],
                ..PAY
            },
        ],
        ..BUFF
    };
    static WINDOW: Gear = Gear {
        duration: Duration::Frames(60 * 10),
        lost_on: Some(Trigger::SwapOut),
        lost_with_it: &[&COUNTED, &LAST_ECHO],
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(60 * 10), ..BUFF };
    static COUNTED: Gear = Gear { max_stacks: 2, ..BUFF };
    // Its stacks number the echo: the same one doesn't count twice, and only two count at all.
    static LAST_ECHO: Gear = Gear { max_stacks: i32::MAX, ..BUFF };
    Weapon {
        id: 21050056,
        kind: WeaponType::Rectifier,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Whispers of Sirens",
            stats: &[
                (BaseAtk, 500.0, ANY),
                (CritDmg, 72.0, ANY),
                (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY),
            ],
            on_cast: Some(|f| {
                if (f.casting(Cast::Intro) || f.casting(Cast::Basic)) && !f.is_held(&GAP) {
                    f.apply(&WINDOW, 1);
                    f.apply(&GAP, 1);
                }
                let Some(echo) = f.press.action.mainslot.map(|gear| gear.index() as i32) else { return };
                let counts = f.is_held(&WINDOW) && f.stacks_of(&COUNTED) < 2 && f.stacks_of(&LAST_ECHO) != echo;
                if f.casting(Cast::Echo) && counts {
                    f.revoke(&LAST_ECHO);
                    f.apply(&LAST_ECHO, echo);
                    f.apply(&COUNTED, 1);
                    f.apply(&GENTLE_DREAM, 1);
                }
            }),
            ..PIECE
        },
    }
});

pub static LETHEAN_ELEGY: [Weapon; 5] = ranks!(R => {
    static UNDERWORLD_REQUIEM: Gear = Gear {
        name: "Lethean Elegy: Underworld Requiem",
        duration: Duration::Frames(60 * 12),
        stats: &[
            (DmgBonus, [32.0, 40.0, 48.0, 56.0, 64.0][R], SKILL),
            (Amp, [32.0, 40.0, 48.0, 56.0, 64.0][R], ECHO),
            (DefPen, [8.0, 10.0, 12.0, 14.0, 16.0][R], ANY),
        ],
        ..BUFF
    };
    Weapon {
        id: 21050066,
        kind: WeaponType::Rectifier,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Lethean Elegy",
            stats: &[
                (BaseAtk, 587.5, ANY),
                (CritRate, 24.3, ANY),
                (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY),
            ],
            at_hit: &[Change { when: Trigger::Type(&[ECHO]), gives: &[own(&UNDERWORLD_REQUIEM)], ..CHANGE }],
            ..PIECE
        },
    }
});
