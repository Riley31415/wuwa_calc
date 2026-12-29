use super::ranks;
use crate::engine::prelude::*;
use crate::gear::{loaded, weapon};

loaded! { [Weapon]:
    VERDANT_SUMMIT = weapon(Rarity::Limited, 21010016, VERDANT_SUMMIT_GEAR);
    AGES_OF_HARVEST = weapon(Rarity::Limited, 21010026, AGES_OF_HARVEST_GEAR);
    THUNDERFLARE_DOMINION = weapon(Rarity::Limited, 21010046, THUNDERFLARE_DOMINION_GEAR);
    WILDFIRE_MARK = weapon(Rarity::Limited, 21010036, WILDFIRE_MARK_GEAR);
    JINGRAN_SIG = weapon(Rarity::Limited, 21010076, JINGRAN_SIG_GEAR);
    STARFIELD_CALIBRATOR = weapon(Rarity::Limited, 21010066, STARFIELD_CALIBRATOR_GEAR);
    KUMOKIRI = weapon(Rarity::Limited, 21010056, KUMOKIRI_GEAR);
}

const THUNDERFLARE_DOMINION_GEAR: [Effect; 5] = ranks!(R => {
    static HEAVY_DMG: Effect = Effect {
        name: "Thunderflare Dominion: Thunderblaze Eminence (intro/skill)",
        duration: Duration::Frames(60 * 15),
        stats: &[(DmgBonus, [20.0, 25.0, 30.0, 35.0, 40.0][R], HEAVY)],
        ..BUFF
    };
    static DEF_IGNORE: Effect = Effect {
        name: "Thunderflare Dominion: Thunderblaze Eminence (shield)",
        max_stacks: 5,
        duration: Duration::Frames(60 * 7),
        stats: &[(DefIgnore, [7.2, 8.4, 9.6, 10.8, 12.0][R], HEAVY)],
        per_stack: true,
        ..BUFF
    };
    Effect {
        grants: &[
            Change { when: Trigger::Cast(&[Cast::Intro, Cast::Skill]), gives: &[own(&HEAVY_DMG)], ..CHANGE },
            Change { when: Trigger::Applied(&[&SHIELD]), gives: &[own(&DEF_IGNORE).each()], ..CHANGE },
        ],
        ..PIECE
    }
});

const WILDFIRE_MARK_GEAR: [Effect; 5] = ranks!(R => {
    static TEAM: Effect = Effect {
        name: "Wildfire Mark: Blazing Starfire (team)",
        duration: Duration::Frames(60 * 30),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], FUSION)],
        ..BUFF
    };
    static EXTENDED: Effect = BUFF;
    static BLAZING_STARFIRE: Effect = Effect {
        name: "Wildfire Mark: Blazing Starfire",
        duration: Duration::Frames(60 * 6),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], LIBERATION)],
        on_hit: Some(|f| {
            if f.is_type(HEAVY) && !f.is_held(&EXTENDED) {
                f.extend(&BLAZING_STARFIRE, Time::frames(60 * 4));
                f.apply(&EXTENDED, 1);
                f.apply_on(f.team(), &TEAM, 1);
            }
        }),
        ..BUFF
    };
    Effect {
        at_cast: &[Change {
            when: Trigger::Cast(&[Cast::Intro, Cast::Liberation]),
            takes: &[own(&EXTENDED)],
            gives: &[own(&BLAZING_STARFIRE)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const JINGRAN_SIG_GEAR: [Effect; 5] = ranks!(R => {
    static NATURES_ORDER: Effect = Effect {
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
    static CRADLE_SPENT: Effect = Effect {
        name: "Thousandfold Deliverance: Cradle of Life (spent)",
        max_stacks: 2,
        duration: Duration::Frames(60 * 2),
        stats: &[(DefIgnore, [15.0, 17.5, 20.0, 22.5, 25.0][R], HEAVY)],
        per_stack: true,
        ..BUFF
    };
    static CRADLE_OF_LIFE: Effect = Effect {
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
    Effect {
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
    }
});

const KUMOKIRI_GEAR: [Effect; 5] = ranks!(R => {
    fn inflicted_by(f: &Fight, who: usize) -> bool {
        NEGATIVE_STATUSES.iter().any(|g| f.applied_by(g, who) > 0)
    }
    static TEAM: Effect = Effect {
        name: "Kumokiri: Thread of Fate (team)",
        duration: Duration::Frames(60 * 15),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], ANY)],
        ..BUFF
    };
    static THREAD_OF_FATE: Effect = Effect {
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
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&THREAD_OF_FATE)], ..CHANGE }],
        every_hit: Some(|f| {
            if inflicted_by(f, f.who) {
                f.apply(&THREAD_OF_FATE, 1);
            }
        }),
        ..PIECE
    }
});

const VERDANT_SUMMIT_GEAR: [Effect; 5] = ranks!(R => {
    static SWORDSWORN: Effect = Effect {
        name: "Verdant Summit: Swordsworn",
        max_stacks: 2,
        duration: Duration::Frames(60 * 14),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], HEAVY)],
        per_stack: true,
        ..BUFF
    };
    Effect {
        grants: &[Change {
            when: Trigger::Cast(&[Cast::Liberation, Cast::Intro]),
            gives: &[own(&SWORDSWORN)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const AGES_OF_HARVEST_GEAR: [Effect; 5] = ranks!(R => {
    static DIVINE_BLESSING_INTRO: Effect = Effect {
        name: "Ages of Harvest: Divine Blessing (intro)",
        duration: Duration::Frames(60 * 12),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], SKILL)],
        ..BUFF
    };
    static DIVINE_BLESSING_SKILL: Effect = Effect {
        name: "Ages of Harvest: Divine Blessing (skill)",
        duration: Duration::Frames(60 * 12),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], SKILL)],
        ..BUFF
    };
    Effect {
        grants: &[
            Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&DIVINE_BLESSING_INTRO)], ..CHANGE },
            Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&DIVINE_BLESSING_SKILL)], ..CHANGE },
        ],
        ..PIECE
    }
});

const STARFIELD_CALIBRATOR_GEAR: [Effect; 5] = ranks!(R => {
    static DEFINITE_SOLUTION_TEAM: Effect = Effect {
        name: "Starfield Calibrator: Definite Solution (team)",
        duration: Duration::Frames(60 * 4),
        stats: &[(CritDmg, [20.0, 25.0, 30.0, 35.0, 40.0][R], ANY)],
        ..BUFF
    };
    static GAP: Effect = Effect { duration: Duration::Frames(60 * 20), ..BUFF };
    Effect {
        grants: &[
            Change { when: Trigger::Applied(&[&HEALS]), gives: &[team(&DEFINITE_SOLUTION_TEAM)], ..CHANGE },
            Change {
                when: Trigger::All(&[Trigger::Cast(&[Cast::Skill]), Trigger::Not(&Trigger::Held(&GAP))]),
                gives: &[own(&GAP)],
                gains: &[(Concerto, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R])],
                ..CHANGE
            },
        ],
        ..PIECE
    }
});
