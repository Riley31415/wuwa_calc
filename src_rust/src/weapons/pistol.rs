use super::ranks;
use super::shared::concerto_on;
use crate::engine::prelude::*;
use crate::gear::{loaded, weapon, weapon_with};

loaded! { [Weapon]:
    THE_LAST_DANCE = weapon(Rarity::Limited, "The Last Dance");
    LUX_UMBRA = weapon_with(Rarity::Limited, "Lux & Umbra", LUX_UMBRA_GEAR);
    WOODLAND_ARIA = weapon_with(Rarity::Limited, "Woodland Aria", WOODLAND_ARIA_GEAR);
    SPECTRUM_BLASTER = weapon_with(Rarity::Limited, "Spectrum Blaster", SPECTRUM_BLASTER_GEAR);
    SKULL_THRASHER = weapon(Rarity::Limited, "Skull Thrasher");
    SPECTRAL_TRIGGER = weapon(Rarity::Limited, "Spectral Trigger");
    LULLABY = weapon_with(Rarity::Limited, "Lullaby", LULLABY_GEAR);
    MEOW = weapon_with(Rarity::Limited, "Meow", MEOW_GEAR);
}

const LUX_UMBRA_GEAR: [Gear; 5] = ranks!(R => {
    static HEAVY_AMP: Gear = Gear {
        name: "Lux & Umbra: To Fire She Returns (echo)",
        duration: Duration::Frames(60 * 6),
        stats: &[(Amp, [24.0, 30.0, 36.0, 42.0, 48.0][R], HEAVY)],
        ..BUFF
    };
    static ECHO_AMP: Gear = Gear {
        name: "Lux & Umbra: To Fire She Returns (heavy)",
        duration: Duration::Frames(60 * 6),
        stats: &[(Amp, [24.0, 30.0, 36.0, 42.0, 48.0][R], ECHO)],
        ..BUFF
    };
    Gear {
        pays: &[Pay {
            when: Trigger::All(&[Trigger::Held(&HEAVY_AMP), Trigger::Held(&ECHO_AMP)]),
            stats: &[(DefIgnore, [8.0, 10.0, 12.0, 14.0, 16.0][R], ANY)],
            ..PAY
        }],
        after_hit: &[
            Change { when: Trigger::Type(&[ECHO]), gives: &[own(&HEAVY_AMP)], ..CHANGE },
            Change { when: Trigger::Type(&[HEAVY]), gives: &[own(&ECHO_AMP)], ..CHANGE },
        ],
        ..PIECE
    }
});

const WOODLAND_ARIA_GEAR: [Gear; 5] = ranks!(R => {
    static LINGERING_SUMMER_TUNE: Gear = Gear {
        name: "Woodland Aria: Lingering Summer Tune",
        duration: Duration::Frames(60 * 10),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], AERO)],
        ..BUFF
    };
    static RES_SHRED: Gear = Gear {
        name: "Woodland Aria: Lingering Summer Tune (enemy)",
        duration: Duration::Frames(60 * 20),
        stats: &[(ResReduce, [10.0, 11.5, 13.0, 14.5, 16.0][R], AERO)],
        ..BUFF
    };
    Gear {
        grants: &[Change { when: Trigger::Inflicts(&[&EROSION]), gives: &[own(&LINGERING_SUMMER_TUNE)], ..CHANGE }],
        after_hit: &[Change { when: Trigger::Enemy(&EROSION), gives: &[enemy(&RES_SHRED)], ..CHANGE }],
        ..PIECE
    }
});

const SPECTRUM_BLASTER_GEAR: [Gear; 5] = ranks!(R => {
    static ATTENDANCE_EXEMPTION: Gear = Gear {
        name: "Spectrum Blaster: Attendance Exemption Protocol",
        duration: Duration::Frames(60 * 4),
        stats: &[(DmgBonus, [36.0, 45.0, 54.0, 63.0, 72.0][R], BASIC)],
        ..BUFF
    };
    static TEAM: Gear = Gear {
        name: "Spectrum Blaster: Attendance Exemption Protocol (team)",
        max_stacks: 3,
        duration: Duration::Frames(60 * 30),
        stats: &[(DmgBonus, [8.0, 10.0, 12.0, 14.0, 16.0][R], ANY)],
        per_stack: true,
        ..BUFF
    };
    Gear {
        grants: &[
            Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&ATTENDANCE_EXEMPTION)], ..CHANGE },
            Change {
                when: Trigger::All(&[
                    Trigger::Cast(&[Cast::Basic]),
                    Trigger::Inflicts(&[&RUPTURE_SHIFTING, &STRAIN_SHIFTING]),
                ]),
                gives: &[team(&TEAM)],
                ..CHANGE
            },
        ],
        after_hit: &[Change { when: Trigger::Type(&[BASIC]), gives: &[own(&ATTENDANCE_EXEMPTION)], ..CHANGE }],
        ..PIECE
    }
});

const LULLABY_GEAR: [Gear; 5] = ranks!(R => {
    static UNISON_ATK: Gear = Gear {
        name: "Lullaby: Dreamland Solace (unison)",
        duration: Duration::Frames(60 * 30),
        stats: &[(BonusAtk, [16.0, 20.0, 24.0, 28.0, 32.0][R], ANY)],
        when: Trigger::Team(&SOOTHED_SOUL),
        lost_on: Trigger::Not(&Trigger::Team(&SOOTHED_SOUL)),
        ..BUFF
    };
    static SOOTHED_SOUL: Gear = Gear {
        name: "Lullaby: Soothed Soul",
        duration: Duration::Frames(60 * 30),
        grants: &[Change {
            when: Trigger::Any(&[GAINED_UNISON, UNISON_RESPONDED]),
            gives: &[own(&UNISON_ATK)],
            ..CHANGE
        }],
        ..BUFF
    };
    static ECHO_DMG: Gear = Gear {
        name: "Lullaby: Dreamland Solace (echo)",
        duration: Duration::Frames(60 * 30),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], ECHO)],
        when: Trigger::Active,
        ..BUFF
    };
    Gear {
        on_cast: Some(|f| concerto_on(f, Cast::Liberation, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R])),
        grants: &[Change {
            when: Trigger::All(&[Trigger::Cast(&[Cast::Heavy]), Trigger::Applied(&[&HEALS])]),
            gives: &[team(&SOOTHED_SOUL), team(&ECHO_DMG)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const MEOW_GEAR: [Gear; 5] = ranks!(R => {
    static TEAM: Gear = Gear {
        name: "Meow: Final Blaze (team)",
        duration: Duration::Frames(60 * 30),
        stats: &[(BonusAtk, [20.0, 25.0, 30.0, 35.0, 40.0][R], ANY)],
        ..BUFF
    };
    static FINAL_BLAZE: Gear = Gear {
        name: "Meow: Final Blaze",
        max_stacks: 3,
        duration: Duration::Frames(60 * 10),
        on_dealt: Some(|f| {
            if f.stacks_of(&FINAL_BLAZE) >= 3 {
                f.revoke(&FINAL_BLAZE);
                f.apply_on(f.team(), &TEAM, 1);
            }
        }),
        ..BUFF
    };
    Gear {
        on_cast: Some(|f| concerto_on(f, Cast::Liberation, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R])),
        grants: &[Change { when: Trigger::Applied(&[&HP_LOSS]), gives: &[own(&FINAL_BLAZE)], ..CHANGE }],
        ..PIECE
    }
});
