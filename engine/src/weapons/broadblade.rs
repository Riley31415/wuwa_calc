use super::ranks;
use crate::buffs::{B21010016, B21010026, B21010036, B21010046, B21010056, B21010066, B21010076};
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
        rows: rows(&[buff(110027016)]),
        duration: B21010046.lasts(110027016),
        stats: &[(DmgBonus, [20.0, 25.0, 30.0, 35.0, 40.0][R], HEAVY)],
        ..BUFF
    };
    static DEF_IGNORE: Effect = Effect {
        name: "Thunderflare Dominion: Thunderblaze Eminence (shield)",
        max_stacks: 5,
        rows: rows(&[buff(110027026)]),
        duration: B21010046.lasts(110027026),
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
        rows: rows(&[buff(110024014)]),
        duration: B21010036.lasts(110024014),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], FUSION)],
        ..BUFF
    };
    static EXTENDED: Effect = Effect { rows: rows(&[buff(110024012), buff(110024013)]), ..BUFF };
    static BLAZING_STARFIRE: Effect = Effect {
        name: "Wildfire Mark: Blazing Starfire",
        rows: rows(&[buff(110024011)]),
        duration: B21010036.lasts(110024011),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], LIBERATION)],
        on_hit: Some(|f| {
            if f.is_type(HEAVY) && !f.is_held(&EXTENDED) {
                f.extend(&BLAZING_STARFIRE, const { B21010036.extends(110024013) });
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
        rows: rows(&[buff(110053105)]),
        duration: B21010076.lasts(110053105),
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
        rows: rows(&[buff(110053103)]),
        duration: B21010076.lasts(110053103),
        stats: &[(DefIgnore, [15.0, 17.5, 20.0, 22.5, 25.0][R], HEAVY)],
        per_stack: true,
        ..BUFF
    };
    static CRADLE_OF_LIFE: Effect = Effect {
        name: "Thousandfold Deliverance: Cradle of Life",
        max_stacks: 6,
        rows: rows(&[buff(110053003)]),
        duration: B21010076.lasts(110053003),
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
        rows: rows(&[buff(110036109), buff(110036110), buff(110036111), buff(110036112), buff(110036113), buff(110036114)]),
        duration: B21010056.lasts(110036109),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], ANY)],
        ..BUFF
    };
    static THREAD_OF_FATE: Effect = Effect {
        name: "Kumokiri: Thread of Fate",
        max_stacks: 3,
        rows: rows(&[buff(110036104)]),
        duration: B21010056.lasts(110036104),
        stats: &[(DmgBonus, [8.0, 10.0, 12.0, 14.0, 16.0][R], LIBERATION)],
        per_stack: true,
        asks_given: true,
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
        asks_given: true,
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
        rows: rows(&[buff(110004211)]),
        duration: B21010016.lasts(110004211),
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
        rows: rows(&[buff(110006906)]),
        duration: B21010026.lasts(110006906),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], SKILL)],
        ..BUFF
    };
    static DIVINE_BLESSING_SKILL: Effect = Effect {
        name: "Ages of Harvest: Divine Blessing (skill)",
        rows: rows(&[buff(110006921)]),
        duration: B21010026.lasts(110006921),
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
        rows: rows(&[buff(110038111)]),
        duration: B21010066.lasts(110038111),
        stats: &[(CritDmg, [20.0, 25.0, 30.0, 35.0, 40.0][R], ANY)],
        ..BUFF
    };
    static GAP: Effect = Effect { rows: rows(&[buff(110038210)]), duration: B21010066.cooldown(110038210), ..BUFF };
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
