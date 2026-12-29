use super::ranks;
use crate::buffs::{
    B21010074, B21010104, B21020074, B21020104, B21030074, B21030104, B21040074, B21040104, B21050074, B21050104,
};
use crate::engine::prelude::*;
use crate::gear::{loaded, weapon};

loaded! { [Weapon]:
    AUTUMNTRACE = weapon(Rarity::FreeS0, 21010074, AUTUMNTRACE_GEAR);
    LUMINGLOSS = weapon(Rarity::FreeS0, 21020074, LUMINGLOSS_GEAR);
    THUNDERBOLT = weapon(Rarity::FreeS0, 21030074, THUNDERBOLT_GEAR);
    STONARD = weapon(Rarity::FreeS0, 21040074, STONARD_GEAR);
    AUGMENT = weapon(Rarity::FreeS0, 21050074, AUGMENT_GEAR);
    AUREATE_ZENITH = weapon(Rarity::FreeS0, 21010104, AUREATE_ZENITH_GEAR);
    FEATHER_EDGE = weapon(Rarity::FreeS0, 21020104, FEATHER_EDGE_GEAR);
    SOLAR_FLAME = weapon(Rarity::FreeS0, 21030104, SOLAR_FLAME_GEAR);
    AETHER_STRIKE = weapon(Rarity::FreeS0, 21040104, AETHER_STRIKE_GEAR);
    RADIANT_DAWN = weapon(Rarity::FreeS0, 21050104, RADIANT_DAWN_GEAR);
}

const AUTUMNTRACE_GEAR: [Effect; 5] = ranks!(R => {
    static EDGE_DIRECTION: Effect = Effect {
        name: "Autumntrace: Edge Direction",
        max_stacks: 5,
        rows: rows(&[buff(110005706)]),
        duration: B21010074.lasts(110005706),
        stats: &[(BonusAtk, [4.0, 6.2, 8.4, 10.6, 12.8][R], ANY)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Effect = Effect { rows: rows(&[buff(110005701)]), duration: B21010074.cooldown(110005701), ..BUFF };
    Effect {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Type(&[BASIC, HEAVY]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&EDGE_DIRECTION), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const AUREATE_ZENITH_GEAR: [Effect; 5] = ranks!(R => {
    static OATH_OF_TIDE_HUNTERS: Effect = Effect {
        name: "Aureate Zenith: Oath of Tide Hunters",
        rows: rows(&[buff(110029006), buff(110029011)]),
        duration: B21010104.lasts(110029006),
        stats: &[
            (BonusAtk, [7.2, 11.16, 15.12, 19.08, 23.04][R], ANY),
            (DmgBonus, [10.8, 16.74, 22.68, 28.62, 34.56][R], HEAVY),
        ],
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&OATH_OF_TIDE_HUNTERS)], ..CHANGE }],
        ..PIECE
    }
});

const LUMINGLOSS_GEAR: [Effect; 5] = ranks!(R => {
    static PALE_GALE: Effect = Effect {
        name: "Lumingloss: Pale Gale",
        rows: rows(&[buff(110005806), buff(110005811)]),
        duration: B21020074.lasts(110005806),
        stats: &[
            (DmgBonus, [20.0, 31.0, 42.0, 53.0, 64.0][R], BASIC),
            (DmgBonus, [20.0, 31.0, 42.0, 53.0, 64.0][R], HEAVY),
        ],
        ..BUFF
    };
    static GAP: Effect = Effect { rows: rows(&[buff(110005801)]), duration: B21020074.cooldown(110005801), ..BUFF };
    Effect {
        grants: &[Change {
            when: Trigger::All(&[Trigger::Cast(&[Cast::Skill]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&PALE_GALE), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const FEATHER_EDGE_GEAR: [Effect; 5] = ranks!(R => {
    static OATH_OF_TIDE_HUNTERS: Effect = Effect {
        name: "Feather Edge: Oath of Tide Hunters",
        rows: rows(&[buff(110030006), buff(110030011)]),
        duration: B21020104.lasts(110030006),
        stats: &[
            (BonusAtk, [7.2, 11.16, 15.12, 19.08, 23.04][R], ANY),
            (DmgBonus, [10.8, 16.74, 22.68, 28.62, 34.56][R], LIBERATION),
        ],
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&OATH_OF_TIDE_HUNTERS)], ..CHANGE }],
        ..PIECE
    }
});

const THUNDERBOLT_GEAR: [Effect; 5] = ranks!(R => {
    static UNSTOPPABLE: Effect = Effect {
        name: "Thunderbolt: Unstoppable",
        max_stacks: 3,
        rows: rows(&[buff(110005906)]),
        duration: B21030074.lasts(110005906),
        stats: &[(DmgBonus, [7.0, 11.0, 15.0, 19.0, 23.0][R], SKILL)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Effect = Effect { rows: rows(&[buff(110005901)]), duration: B21030074.cooldown(110005901), ..BUFF };
    Effect {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Type(&[BASIC, HEAVY]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&UNSTOPPABLE), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const SOLAR_FLAME_GEAR: [Effect; 5] = ranks!(R => {
    static OATH_OF_TIDE_HUNTERS: Effect = Effect {
        name: "Solar Flame: Oath of Tide Hunters",
        max_stacks: 4,
        rows: rows(&[buff(110031006), buff(110031011)]),
        duration: B21030104.lasts(110031006),
        stats: &[
            (BonusAtk, [2.25, 3.48, 4.72, 5.96, 7.2][R], ANY),
            (DmgBonus, [2.25, 3.48, 4.72, 5.96, 7.2][R], HEAVY),
        ],
        per_stack: true,
        ..BUFF
    };
    static GAP: Effect = Effect { rows: rows(&[buff(110031001)]), duration: B21030104.cooldown(110031001), ..BUFF };
    Effect {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Type(&[BASIC, HEAVY]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&OATH_OF_TIDE_HUNTERS), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const STONARD_GEAR: [Effect; 5] = ranks!(R => {
    static WALLBREAKER: Effect = Effect {
        name: "Stonard: Wallbreaker",
        rows: rows(&[buff(110006006)]),
        duration: B21040074.lasts(110006006),
        stats: &[(DmgBonus, [18.0, 27.0, 36.0, 45.0, 54.0][R], LIBERATION)],
        ..BUFF
    };
    Effect { grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&WALLBREAKER)], ..CHANGE }], ..PIECE }
});

const AETHER_STRIKE_GEAR: [Effect; 5] = ranks!(R => {
    static OATH_OF_TIDE_HUNTERS: Effect = Effect {
        name: "Aether Strike: Oath of Tide Hunters",
        rows: rows(&[buff(110032006), buff(110032011)]),
        duration: B21040104.lasts(110032006),
        stats: &[
            (BonusAtk, [7.2, 11.16, 15.12, 19.08, 23.04][R], ANY),
            (DmgBonus, [10.8, 16.74, 22.68, 28.62, 34.56][R], LIBERATION),
        ],
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&OATH_OF_TIDE_HUNTERS)], ..CHANGE }],
        ..PIECE
    }
});

const AUGMENT_GEAR: [Effect; 5] = ranks!(R => {
    static FORGIVING_RESILIENCE: Effect = Effect {
        name: "Augment: Forgiving Resilience",
        rows: rows(&[buff(110006106)]),
        duration: B21050074.lasts(110006106),
        stats: &[(BonusAtk, [15.0, 23.25, 31.5, 39.75, 48.0][R], ANY)],
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&FORGIVING_RESILIENCE)], ..CHANGE }],
        ..PIECE
    }
});

const RADIANT_DAWN_GEAR: [Effect; 5] = ranks!(R => {
    static OATH_OF_TIDE_HUNTERS: Effect = Effect {
        name: "Radiant Dawn: Oath of Tide Hunters",
        rows: rows(&[buff(110033006), buff(110033011)]),
        duration: B21050104.lasts(110033006),
        stats: &[
            (BonusAtk, [9.0, 13.95, 18.9, 23.85, 28.8][R], ANY),
            (DmgBonus, [9.0, 13.95, 18.9, 23.85, 28.8][R], BASIC),
        ],
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&OATH_OF_TIDE_HUNTERS)], ..CHANGE }],
        ..PIECE
    }
});
