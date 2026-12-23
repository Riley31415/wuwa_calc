use super::ranks;
use super::shared::concerto_on;
use crate::engine::prelude::*;

pub static VERDANT_SUMMIT: [Weapon; 5] = ranks!(R => {
    static SWORDSWORN: Gear = Gear {
        name: "Verdant Summit: Swordsworn",
        max_stacks: 2,
        duration: Duration::Frames(60 * 14),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], HEAVY)],
        per_stack: true,
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21010016,
        kind: WeaponType::Broadblade,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Verdant Summit",
            stats: &[(BaseAtk, 587.5, ANY), (CritDmg, 48.6, ANY), (DmgBonus, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[Change {
                when: Trigger::Cast(&[Cast::Intro, Cast::Liberation]),
                gives: &[own(&SWORDSWORN)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static AGES_OF_HARVEST: [Weapon; 5] = ranks!(R => {
    static AGELESS_MARKING: Gear = Gear {
        name: "Ages of Harvest: Ageless Marking",
        duration: Duration::Frames(60 * 12),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], SKILL)],
        ..BUFF
    };
    static ETHEREAL_ENDOWMENT: Gear = Gear {
        name: "Ages of Harvest: Ethereal Endowment",
        duration: Duration::Frames(60 * 12),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], SKILL)],
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21010026,
        kind: WeaponType::Broadblade,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Ages of Harvest",
            stats: &[(BaseAtk, 587.5, ANY), (CritRate, 24.3, ANY), (DmgBonus, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[
                Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&AGELESS_MARKING)], ..CHANGE },
                Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&ETHEREAL_ENDOWMENT)], ..CHANGE },
            ],
            ..PIECE
        },
    }
});

pub static THUNDERFLARE_DOMINION: [Weapon; 5] = ranks!(R => {
    static HEAVY_DMG: Gear = Gear {
        name: "Thunderflare Dominion: Thunderblaze Eminence (intro/skill)",
        duration: Duration::Frames(60 * 15),
        stats: &[(DmgBonus, [20.0, 25.0, 30.0, 35.0, 40.0][R], HEAVY)],
        ..BUFF
    };
    static DEF_IGNORE: Gear = Gear {
        name: "Thunderflare Dominion: Thunderblaze Eminence (shield)",
        max_stacks: 5,
        duration: Duration::Frames(60 * 7),
        stats: &[(DefIgnore, [7.2, 8.4, 9.6, 10.8, 12.0][R], HEAVY)],
        per_stack: true,
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21010046,
        kind: WeaponType::Broadblade,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Thunderflare Dominion",
            stats: &[(BaseAtk, 675.0, ANY), (CritRate, 12.15, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[
                Change { when: Trigger::Cast(&[Cast::Intro, Cast::Skill]), gives: &[own(&HEAVY_DMG)], ..CHANGE },
                Change { when: Trigger::Applied(&[&SHIELD]), gives: &[own(&DEF_IGNORE).each()], ..CHANGE },
            ],
            ..PIECE
        },
    }
});

pub static WILDFIRE_MARK: [Weapon; 5] = ranks!(R => {
    static TEAM: Gear = Gear {
        name: "Wildfire Mark: Blazing Starfire (team)",
        duration: Duration::Frames(60 * 30),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], FUSION)],
        ..BUFF
    };
    static EXTENDED: Gear = BUFF;
    static BLAZING_STARFIRE: Gear = Gear {
        name: "Wildfire Mark: Blazing Starfire",
        duration: Duration::Frames(60 * 6),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], LIBERATION)],
        on_hit: Some(|f| {
            if f.is_type(HEAVY) && !f.is_held(&EXTENDED) {
                f.extend(&BLAZING_STARFIRE, 60 * 4);
                f.apply(&EXTENDED, 1);
                f.apply_on(f.team(), &TEAM, 1);
            }
        }),
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21010036,
        kind: WeaponType::Broadblade,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Wildfire Mark",
            stats: &[(BaseAtk, 587.5, ANY), (CritDmg, 48.6, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            at_cast: &[Change {
                when: Trigger::Cast(&[Cast::Intro, Cast::Liberation]),
                takes: &[own(&EXTENDED)],
                gives: &[own(&BLAZING_STARFIRE)],
                ..CHANGE
            }],
            ..PIECE
        },
    }
});

pub static JINGRAN_SIG: [Weapon; 5] = ranks!(R => {
    static NATURES_ORDER: Gear = Gear {
        name: "Thousandfold Deliverance: Nature's Order",
        max_stacks: 6,
        duration: Duration::Frames(60 * 7),
        lost_on_swap: true,
        stats: &[(CritDmg, [4.0, 5.0, 6.0, 7.0, 8.0][R], ANY)],
        per_stack: true,
        pays: &[Pay {
            when: Trigger::Stacks(6),
            stats: &[(CritRate, [12.0, 15.0, 18.0, 21.0, 24.0][R], HEAVY)],
            ..PAY
        }],
        ..BUFF
    };
    // Not a stat on the press: the summons the heavy queues get the same DEF ignore.
    static CRADLE_SPENT: Gear = Gear {
        name: "Thousandfold Deliverance: Cradle of Life (spent)",
        max_stacks: 2,
        duration: Duration::Frames(60 * 2),
        stats: &[(DefIgnore, [15.0, 17.5, 20.0, 22.5, 25.0][R], HEAVY)],
        per_stack: true,
        ..BUFF
    };
    static CRADLE_OF_LIFE: Gear = Gear {
        name: "Thousandfold Deliverance: Cradle of Life",
        max_stacks: 6,
        duration: Duration::Frames(60 * 7),
        lost_on_swap: true,
        on_cast: Some(|f| {
            if f.casting(Cast::Heavy) {
                let spent = f.stacks.min(2);
                f.remove(&CRADLE_OF_LIFE, spent);
                f.hold(&CRADLE_SPENT, spent);
            }
        }),
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21010076,
        kind: WeaponType::Broadblade,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Thousandfold Deliverance",
            stats: &[(BaseAtk, 412.5, ANY), (BonusHp, 72.225, ANY), (DmgBonus, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[
                Change {
                    when: Trigger::Cast(&[Cast::Intro]),
                    gives: &[own(&NATURES_ORDER), own(&CRADLE_OF_LIFE)],
                    ..CHANGE
                },
                Change {
                    when: Trigger::Applied(&[&SHIELD]),
                    gives: &[own(&NATURES_ORDER).each(), own(&CRADLE_OF_LIFE).each()],
                    ..CHANGE
                },
            ],
            ..PIECE
        },
    }
});

pub static STARFIELD_CALIBRATOR: [Weapon; 5] = ranks!(R => {
    static DEFINITE_SOLUTION: Gear = Gear {
        name: "Starfield Calibrator: Definite Solution (team)",
        duration: Duration::Frames(60 * 4),
        stats: &[(CritDmg, [20.0, 25.0, 30.0, 35.0, 40.0][R], ANY)],
        when: Trigger::Active,
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21010066,
        kind: WeaponType::Broadblade,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Starfield Calibrator",
            stats: &[(BaseAtk, 412.5, ANY), (ER, 77.04, ANY), (BonusDef, [16.0, 20.0, 24.0, 28.0, 32.0][R], ANY)],
            on_cast: Some(|f| concerto_on(f, Cast::Skill, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R])),
            grants: &[Change { when: Trigger::Applied(&[&HEALS]), gives: &[team(&DEFINITE_SOLUTION)], ..CHANGE }],
            ..PIECE
        },
    }
});

pub static KUMOKIRI: [Weapon; 5] = ranks!(R => {
    fn inflicted_by(f: &Fight, who: usize) -> bool {
        NEGATIVE_STATUSES.iter().any(|g| f.applied_by(g, who) > 0)
    }
    static TEAM: Gear = Gear {
        name: "Kumokiri: Thread of Fate (team)",
        duration: Duration::Frames(60 * 15),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], ANY)],
        ..BUFF
    };
    static THREAD_OF_FATE: Gear = Gear {
        name: "Kumokiri: Thread of Fate",
        max_stacks: 3,
        duration: Duration::Frames(60 * 15),
        stats: &[(DmgBonus, [8.0, 10.0, 12.0, 14.0, 16.0][R], LIBERATION)],
        per_stack: true,
        every_hit: Some(|f| {
            if f.stacks >= 3 {
                for who in 0..f.team() {
                    if inflicted_by(f, who) {
                        f.apply_on(who, &TEAM, 1);
                    }
                }
            }
        }),
        ..BUFF
    };
    Weapon {
        rank: R + 1,
        id: 21010056,
        kind: WeaponType::Broadblade,
        tier: Rarity::Limited,
        gear: Gear {
            name: "Kumokiri",
            stats: &[(BaseAtk, 500.0, ANY), (CritRate, 36.0, ANY), (BonusAtk, [12.0, 15.0, 18.0, 21.0, 24.0][R], ANY)],
            grants: &[Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&THREAD_OF_FATE)], ..CHANGE }],
            every_hit: Some(|f| {
                if inflicted_by(f, f.who) {
                    f.apply(&THREAD_OF_FATE, 1);
                }
            }),
            ..PIECE
        },
    }
});
