use super::ranks;
use crate::engine::prelude::*;

pub static VERITYS_HANDLE: [Weapon; 5] = ranks!(R => {
    static AD_VERITATEM: Gear = Gear {
        name: "Verity's Handle: Ad Veritatem",
        duration: Duration::Frames(60 * 8),
        stats: &[(DmgBonus, [48.0, 60.0, 72.0, 84.0, 96.0][R], LIBERATION)],
        lost_with_it: &[&EXTENSIONS],
        ..BUFF
    };
    static EXTENSIONS: Gear = Gear { max_stacks: 3, ..BUFF };
    Weapon {
        rank: R + 1,
        id: 21040016,
        kind: WeaponType::Gauntlets,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Verity's Handle",
            stats: &[(BaseAtk, 587.5, ANY), (CritRate, 24.3, ANY), (DmgBonus, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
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
        },
    }
});

pub static TRAGICOMEDY: [Weapon; 5] = ranks!(R => {
    static FOOLS_WARBLE: Gear = Gear {
        name: "Tragicomedy: Fool's Warble",
        duration: Duration::Frames(60 * 3),
        stats: &[(DmgBonus, [48.0, 60.0, 72.0, 84.0, 96.0][R], HEAVY)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21040026,
        kind: WeaponType::Gauntlets,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Tragicomedy",
            stats: &[(BaseAtk, 587.5, ANY), (CritRate, 24.3, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[Change {
                when: Trigger::Cast(&[Cast::Basic, Cast::Intro]),
                gives: &[own(&FOOLS_WARBLE)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static BLAZING_JUSTICE: [Weapon; 5] = ranks!(R => {
    static DARKNESS_BREAKER: Gear = Gear {
        name: "Blazing Justice: Darkness Breaker",
        duration: Duration::Frames(60 * 6),
        stats: &[
            (DefPen, [8.0, 10.0, 12.0, 14.0, 16.0][R], ANY),
            (Amp, [50.0, 62.5, 75.0, 87.5, 100.0][R], SPECTRO_FRAZZLE),
        ],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21040036,
        kind: WeaponType::Gauntlets,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Blazing Justice",
            stats: &[(BaseAtk, 587.5, ANY), (CritDmg, 48.6, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[Change { when: Trigger::Cast(&[Cast::Basic]), gives: &[own(&DARKNESS_BREAKER)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static SOLSWORN_CIPHERS: [Weapon; 5] = ranks!(R => {
    static ECHO_AMP: Gear = Gear {
        name: "Solsworn Ciphers: Sunward (intro/echo)",
        duration: Duration::Frames(60 * 15),
        stats: &[(Amp, [32.0, 40.0, 48.0, 56.0, 64.0][R], ECHO)],
        ..BUFF
    };
    static DEF_IGNORE: Gear = Gear {
        name: "Solsworn Ciphers: Sunward (echo dmg)",
        duration: Duration::Frames(60 * 6),
        stats: &[(DefIgnore, [10.0, 12.5, 15.0, 17.5, 20.0][R], AERO)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21040066,
        kind: WeaponType::Gauntlets,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Solsworn Ciphers",
            stats: &[(BaseAtk, 587.5, ANY), (CritDmg, 48.6, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[Change { when: Trigger::Cast(&[Cast::Intro, Cast::Echo]), gives: &[own(&ECHO_AMP)], ..CHANGE }],
            after_hit: &[Change { when: Trigger::Type(&[ECHO]), gives: &[own(&DEF_IGNORE)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static IUNO_SIG: [Weapon; 5] = ranks!(R => {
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
    Weapon {
        rank: R + 1,
        id: 21040046,
        kind: WeaponType::Gauntlets,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Moongazer's Sigil",
            stats: &[(BaseAtk, 500.0, ANY), (CritRate, 36.0, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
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
        },
    }
});

pub static DAYBREAKERS_SPINE: [Weapon; 5] = ranks!(R => {
    static SPECTRO_DMG: Gear = Gear {
        name: "Daybreaker's Spine: Suturing Dayline (basic)",
        duration: Duration::Frames(60 * 4),
        stats: &[(DmgBonus, [20.0, 25.0, 30.0, 35.0, 40.0][R], SPECTRO)],
        ..BUFF
    };
    static STRAIN: Gear = Gear {
        name: "Daybreaker's Spine: Suturing Dayline (strain)",
        duration: Duration::Frames(60 * 6),
        stats: &[
            (Amp, [20.0, 25.0, 30.0, 35.0, 40.0][R], BASIC),
            (DefIgnore, [10.0, 12.5, 15.0, 17.5, 20.0][R], BASIC),
        ],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21040056,
        kind: WeaponType::Gauntlets,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Daybreaker's Spine",
            stats: &[(BaseAtk, 587.5, ANY), (CritRate, 24.3, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[Change { when: Trigger::Inflicts(&[&STRAIN_SHIFTING]), gives: &[own(&STRAIN)], ..CHANGE }],
            after_hit: &[Change { when: Trigger::Type(&[BASIC]), gives: &[own(&SPECTRO_DMG)], ..CHANGE }],
            ..PIECE
        },
    }
});
