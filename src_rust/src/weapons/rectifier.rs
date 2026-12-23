use super::ranks;
use super::shared::{concerto_on, stack_per_echo};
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
        rank: R + 1,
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
        rank: R + 1,
        id: 21050016,
        kind: WeaponType::Rectifier,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Stringmaster",
            stats: &[(BaseAtk, 500.0, ANY), (CritRate, 36.0, ANY), (DmgBonus, ATK, ANY)],
            after_hit: &[Change { when: Trigger::Type(&[SKILL]), gives: &[own(&ELECTRIC_AMPLIFICATION)], ..CHANGE }],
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
    Weapon {
        rank: R + 1,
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
            on_cast: Some(|f| stack_per_echo(f, &GENTLE_DREAM)),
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
        rank: R + 1,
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
            after_hit: &[Change { when: Trigger::Type(&[ECHO]), gives: &[own(&UNDERWORLD_REQUIEM)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static FREEZE_FRAME: [Weapon; 5] = ranks!(R => {
    static LIGHTS_OFFERING: Gear = Gear {
        name: "Freeze Frame: Light's Offering",
        duration: Duration::Frames(60 * 12),
        stats: &[(DmgBonus, [30.0, 37.5, 45.0, 52.5, 60.0][R], GLACIO)],
        ..BUFF
    };
    static LIGHTS_OFFERING_TEAM: Gear = Gear {
        name: "Freeze Frame: Light's Offering (team)",
        duration: Duration::Frames(60 * 30),
        stats: &[(BonusAtk, [24.0, 30.0, 36.0, 42.0, 48.0][R], ANY)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21050086,
        kind: WeaponType::Rectifier,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Freeze Frame",
            stats: &[(BaseAtk, 587.5, ANY), (CritRate, 24.3, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[Change {
                when: Trigger::Inflicts(&[&CHAFE]),
                gives: &[own(&LIGHTS_OFFERING), team(&LIGHTS_OFFERING_TEAM)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static STELLAR_SYMPHONY: [Weapon; 5] = ranks!(R => {
    static ASTRAL_EVOLVEMENT: Gear = Gear {
        name: "Stellar Symphony: Astral Evolvement (team)",
        duration: Duration::Frames(60 * 30),
        stats: &[(BonusAtk, [14.0, 17.5, 21.0, 24.5, 28.0][R], ANY)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21050036,
        kind: WeaponType::Rectifier,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Stellar Symphony",
            stats: &[(BaseAtk, 412.5, ANY), (ER, 77.04, ANY), (BonusHp, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            on_cast: Some(|f| concerto_on(f, Cast::Liberation, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R])),
            grants: &[Change {
                when: Trigger::All(&[Trigger::Cast(&[Cast::Skill]), Trigger::Applied(&[&HEALS])]),
                gives: &[team(&ASTRAL_EVOLVEMENT)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static LUMINOUS_HYMN: [Weapon; 5] = ranks!(R => {
    static HOMEBUILDERS_ANTHEM: Gear = Gear {
        name: "Luminous Hymn: Homebuilder's Anthem",
        max_stacks: 3,
        duration: Duration::Frames(60 * 6),
        stats: &[
            (DmgBonus, [14.0, 17.5, 21.0, 24.5, 28.0][R], BASIC),
            (DmgBonus, [14.0, 17.5, 21.0, 24.5, 28.0][R], HEAVY),
        ],
        per_stack: true,
        ..BUFF
    };
    static HOMEBUILDERS_FRAZZLE: Gear = Gear {
        name: "Luminous Hymn: Homebuilder's Anthem (frazzle)",
        duration: Duration::Frames(60 * 30),
        stats: &[(Amp, [30.0, 37.5, 45.0, 52.5, 60.0][R], SPECTRO_FRAZZLE)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21050046,
        kind: WeaponType::Rectifier,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Luminous Hymn",
            stats: &[(BaseAtk, 500.0, ANY), (CritRate, 36.0, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[enemy(&HOMEBUILDERS_FRAZZLE)], ..CHANGE }],
            after_hit: &[Change { when: Trigger::Enemy(&FRAZZLE), gives: &[own(&HOMEBUILDERS_ANTHEM)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static FORGED_DWARF_STAR: [Weapon; 5] = ranks!(R => {
    static DISSOLUTION_TEAM: Gear = Gear {
        name: "Forged Dwarf Star: Dissolution (team)",
        duration: Duration::Frames(60 * 15),
        stats: &[(BonusAtk, [24.0, 30.0, 36.0, 42.0, 48.0][R], ANY)],
        ..BUFF
    };
    static DISSOLUTION: Gear = Gear {
        name: "Forged Dwarf Star: Dissolution",
        duration: Duration::Frames(60 * 5),
        stats: &[(DmgBonus, [36.0, 45.0, 54.0, 63.0, 72.0][R], LIBERATION)],
        every_hit: Some(|f| {
            for who in 0..f.team() {
                if f.applied_by(&BURST, who) > 0 || f.applied_by(&STRAIN_SHIFTING, who) > 0 {
                    f.apply_on(who, &DISSOLUTION_TEAM, 1);
                }
            }
        }),
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21050076,
        kind: WeaponType::Rectifier,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Forged Dwarf Star",
            stats: &[(BaseAtk, 500.0, ANY), (CritRate, 36.0, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[Change {
                when: Trigger::Inflicts(&[&BURST, &STRAIN_SHIFTING]),
                gives: &[own(&DISSOLUTION)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static FIRSTLIGHTS_HERALD: [Weapon; 5] = ranks!(R => {
    static SNOW_TAINT: Gear =
        Gear { name: "Firstlight's Herald: Snow Taint", duration: Duration::Frames(60 * 6), ..BUFF };
    static RIPPLES: Gear = Gear { name: "Firstlight's Herald: Ripples", duration: Duration::Frames(60 * 6), ..BUFF };
    static SPRING_WREATH: Gear = Gear {
        name: "Firstlight's Herald: Spring Wreath (team)",
        duration: Duration::Frames(60 * 6),
        stats: &[(BonusAtk, [20.0, 25.0, 30.0, 35.0, 40.0][R], ANY)],
        ..BUFF
    };
    const BOTH_MARKS: Trigger = Trigger::All(&[Trigger::Held(&SNOW_TAINT), Trigger::Held(&RIPPLES)]);
    Weapon {
        rank: R + 1,
        id: 21050096,
        kind: WeaponType::Rectifier,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Firstlight's Herald",
            stats: &[(BaseAtk, 412.5, ANY), (ER, 77.04, ANY), (BonusHp, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            on_cast: Some(|f| concerto_on(f, Cast::Liberation, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R])),
            grants: &[
                Change { when: Trigger::Inflicts(&[&CHAFE]), gives: &[own(&SNOW_TAINT)], ..CHANGE },
                Change { when: Trigger::Applied(&[&HEALS]), gives: &[own(&RIPPLES)], ..CHANGE },
                Change {
                    when: Trigger::Inflicting(|f| f.is_held(&SNOW_TAINT) && f.is_held(&RIPPLES)),
                    gives: &[team(&SPRING_WREATH)],
                    ..CHANGE
                },
                Change {
                    when: Trigger::All(&[Trigger::Cast(&[Cast::Outro]), BOTH_MARKS]),
                    gives: &[own(&SNOW_TAINT), own(&RIPPLES)],
                    ..CHANGE
                },
            ],
            ..PIECE
        },
    }
});

pub static BLOOMING_JADEHAVEN: [Weapon; 5] = ranks!(R => {
    static HUNDREDFOLD_ARTIFICE: Gear = Gear {
        name: "Blooming Jadehaven: Hundredfold Artifice",
        duration: Duration::Frames(60 * 30),
        stats: &[(Amp, [36.0, 45.0, 54.0, 63.0, 72.0][R], SKILL)],
        pays: &[Pay {
            when: Trigger::Type(&[SKILL]),
            stats: &[(ResIgnore, [10.0, 13.5, 17.0, 20.5, 24.0][R], ELECTRO)],
            ..PAY
        }],
        ..BUFF
    };
    static HUNDREDFOLD_ARTIFICE_FLARE: Gear = Gear {
        name: "Blooming Jadehaven: Hundredfold Artifice (flare)",
        duration: Duration::Frames(60 * 30),
        stats: &[(Amp, [30.0, 37.5, 45.0, 52.5, 60.0][R], ELECTRO_FLARE)],
        when: Trigger::Active,
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21050116,
        kind: WeaponType::Rectifier,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Blooming Jadehaven",
            stats: &[(BaseAtk, 587.5, ANY), (CritRate, 24.3, ANY), (DmgBonus, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[Change {
                when: Trigger::Any(&[Trigger::Inflicts(&[&FLARE]), UNISON_RESPONDED]),
                gives: &[own(&HUNDREDFOLD_ARTIFICE), own(&HUNDREDFOLD_ARTIFICE_FLARE)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static NIGHTMARES_DESIRE: [Weapon; 5] = ranks!(R => {
    static BASIC_BONUS: Gear = Gear {
        name: "Nightmare's Desire: Basic",
        duration: Duration::Frames(60 * 8),
        stats: &[(DmgBonus, [12.0, 15.0, 18.0, 21.0, 24.0][R], BASIC)],
        ..BUFF
    };
    static FUSION_BONUS: Gear = Gear {
        name: "Nightmare's Desire: Fusion",
        duration: Duration::Frames(60 * 30),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], FUSION)],
        ..BUFF
    };
    static TEAM_BONUS: Gear = Gear {
        name: "Nightmare's Desire: Team",
        duration: Duration::Frames(60 * 30),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], ANY)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21050126,
        kind: WeaponType::Rectifier,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Nightmare's Desire",
            stats: &[(BaseAtk, 587.5, ANY), (CritRate, 24.3, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[
                Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&BASIC_BONUS)], ..CHANGE },
                Change {
                    when: Trigger::Inflicts(&[&CONCORD_SHIFTING, &RUPTURE_SHIFTING]),
                    gives: &[own(&FUSION_BONUS), team(&TEAM_BONUS)],
                    ..CHANGE
                },
            ],
            ..PIECE
        },
    }
});
