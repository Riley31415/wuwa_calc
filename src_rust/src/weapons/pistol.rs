use super::ranks;
use super::shared::concerto_on;
use crate::engine::prelude::*;

pub static THE_LAST_DANCE: [Weapon; 5] = ranks!(R => {
    static SILENT_EULOGY: Gear = Gear {
        name: "The Last Dance: Silent Eulogy",
        duration: Duration::Frames(60 * 5),
        stats: &[(DmgBonus, [48.0, 60.0, 72.0, 84.0, 96.0][R], SKILL)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21030016,
        kind: WeaponType::Pistols,
        tier: Rarity::Limited,
        gear: Gear {
            name: "The Last Dance",
            stats: &[(BaseAtk, 500.0, ANY), (CritDmg, 72.0, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[Change {
                when: Trigger::Cast(&[Cast::Intro, Cast::Liberation]),
                gives: &[own(&SILENT_EULOGY)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static LUX_UMBRA: [Weapon; 5] = ranks!(R => {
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
    Weapon {
        rank: R + 1,
        id: 21030036,
        kind: WeaponType::Pistols,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Lux & Umbra",
            stats: &[(BaseAtk, 587.5, ANY), (CritDmg, 48.6, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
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
        },
    }
});

pub static WOODLAND_ARIA: [Weapon; 5] = ranks!(R => {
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
    Weapon {
        rank: R + 1,
        id: 21030026,
        kind: WeaponType::Pistols,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Woodland Aria",
            stats: &[(BaseAtk, 500.0, ANY), (CritRate, 36.0, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[Change { when: Trigger::Inflicts(&[&EROSION]), gives: &[own(&LINGERING_SUMMER_TUNE)], ..CHANGE }],
            after_hit: &[Change { when: Trigger::Enemy(&EROSION), gives: &[enemy(&RES_SHRED)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static SPECTRUM_BLASTER: [Weapon; 5] = ranks!(R => {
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
    Weapon {
        rank: R + 1,
        id: 21030046,
        kind: WeaponType::Pistols,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Spectrum Blaster",
            stats: &[(BaseAtk, 587.5, ANY), (CritRate, 24.3, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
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
        },
    }
});

pub static SKULL_THRASHER: [Weapon; 5] = ranks!(R => {
    static INTRO_DMG: Gear = Gear {
        name: "Skull Thrasher: Wakeful Loner (intro)",
        duration: Duration::Frames(60 * 14),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], BASIC)],
        ..BUFF
    };
    static HACK_DMG: Gear = Gear {
        name: "Skull Thrasher: Wakeful Loner (hack)",
        duration: Duration::Frames(60 * 14),
        stats: &[(DmgBonus, [12.0, 15.0, 18.0, 21.0, 24.0][R], BASIC)],
        ..BUFF
    };
    static TEAM: Gear = Gear {
        name: "Skull Thrasher: Wakeful Loner (team)",
        duration: Duration::Frames(60 * 30),
        stats: &[(BonusAtk, [24.0, 30.0, 36.0, 42.0, 48.0][R], ANY)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21030066,
        kind: WeaponType::Pistols,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Skull Thrasher",
            stats: &[(BaseAtk, 500.0, ANY), (CritDmg, 72.0, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[
                Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&INTRO_DMG)], ..CHANGE },
                Change { when: Trigger::Inflicts(&[&HACK_SHIFTING]), gives: &[own(&HACK_DMG), team(&TEAM)], ..CHANGE },
            ],
            ..PIECE
        },
    }
});

pub static SPECTRAL_TRIGGER: [Weapon; 5] = ranks!(R => {
    static SPECTRO_DMG: Gear = Gear {
        name: "Spectral Trigger: Sunken Dream (skill)",
        max_stacks: 2,
        duration: Duration::Frames(60 * 14),
        stats: &[(DmgBonus, [20.0, 25.0, 30.0, 35.0, 40.0][R], SPECTRO)],
        per_stack: true,
        ..BUFF
    };
    static HACK: Gear = Gear {
        name: "Spectral Trigger: Sunken Dream (hack)",
        duration: Duration::Frames(60 * 14),
        stats: &[
            (Amp, [30.0, 37.5, 45.0, 52.5, 60.0][R], HEAVY),
            (DefIgnore, [10.0, 12.5, 15.0, 17.5, 20.0][R], HEAVY),
        ],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21030056,
        kind: WeaponType::Pistols,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Spectral Trigger",
            stats: &[(BaseAtk, 587.5, ANY), (CritDmg, 48.6, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[
                Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&SPECTRO_DMG)], ..CHANGE },
                Change { when: Trigger::Inflicts(&[&HACK_SHIFTING]), gives: &[own(&HACK)], ..CHANGE },
            ],
            ..PIECE
        },
    }
});

pub static LULLABY: [Weapon; 5] = ranks!(R => {
    static UNISON_ATK: Gear = Gear {
        name: "Lullaby: Dreamland Solace (unison)",
        duration: Duration::Frames(60 * 30),
        stats: &[(BonusAtk, [16.0, 20.0, 24.0, 28.0, 32.0][R], ANY)],
        when: Trigger::Team(&SOOTHED_SOUL),
        lost_on: Some(Trigger::Not(&Trigger::Team(&SOOTHED_SOUL))),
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
    Weapon {
        rank: R + 1,
        id: 21030076,
        kind: WeaponType::Pistols,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Lullaby",
            stats: &[(BaseAtk, 412.5, ANY), (ER, 77.04, ANY), (BonusHp, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            on_cast: Some(|f| concerto_on(f, Cast::Liberation, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R])),
            grants: &[Change {
                when: Trigger::All(&[Trigger::Cast(&[Cast::Heavy]), Trigger::Applied(&[&HEALS])]),
                gives: &[team(&SOOTHED_SOUL), team(&ECHO_DMG)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static MEOW: [Weapon; 5] = ranks!(R => {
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
    Weapon {
        rank: R + 1,
        id: 21030086,
        kind: WeaponType::Pistols,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Meow",
            stats: &[(BaseAtk, 412.5, ANY), (ER, 77.04, ANY), (BonusHp, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            on_cast: Some(|f| concerto_on(f, Cast::Liberation, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R])),
            grants: &[Change { when: Trigger::Applied(&[&HP_LOSS]), gives: &[own(&FINAL_BLAZE)], ..CHANGE }],
            ..PIECE
        },
    }
});
