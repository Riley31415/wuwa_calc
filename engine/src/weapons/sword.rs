use super::ranks;
use super::shared::stack_per_echo;
use crate::engine::prelude::*;
use crate::gear::{loaded, weapon};

loaded! { [Weapon]:
    BLAZING_BRILLIANCE = weapon(Rarity::Limited, 21020016, BLAZING_BRILLIANCE_GEAR);
    RED_SPRING = weapon(Rarity::Limited, 21020026, RED_SPRING_GEAR);
    UNFLICKERING_VALOR = weapon(Rarity::Limited, 21020036, UNFLICKERING_VALOR_GEAR);
    EMERALD_SENTENCE = weapon(Rarity::Limited, 21020066, EMERALD_SENTENCE_GEAR);
    GLINT_OF_CLOUDS = weapon(Rarity::Limited, 21020106, GLINT_OF_CLOUDS_GEAR);
    FROSTBURN = weapon(Rarity::Limited, 21020086, FROSTBURN_GEAR);
    AZURE_OATH = weapon(Rarity::Limited, 21020096, AZURE_OATH_GEAR);
    EVERBRIGHT_POLESTAR = weapon(Rarity::Limited, 21020076, EVERBRIGHT_POLESTAR_GEAR);
    DEFIERS_THORN = weapon(Rarity::Limited, 21020056, DEFIERS_THORN_GEAR);
    UNSPOKEN_RUE = weapon(Rarity::Limited, 21020107, UNSPOKEN_RUE_GEAR);
}

const BLAZING_BRILLIANCE_GEAR: [Effect; 5] = ranks!(R => {
    const FULL: i32 = 14;
    // Reaching the full 14 starts its 12s, and no stack lands while they run.
    static SEARING_FEATHER: Effect = Effect {
        name: "Blazing Brilliance: Crimson Phoenix",
        max_stacks: FULL,
        duration: Duration::By(|_, stacks| Time::frames(if stacks >= FULL { 60 * 12 } else { 0 })),
        stats: &[(DmgBonus, [4.0, 5.0, 6.0, 7.0, 8.0][R], SKILL)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Effect = Effect { duration: Duration::Frames(30), ..BUFF };
    fn gain(f: &mut Fight, n: i32) {
        if f.stacks_of(&SEARING_FEATHER) < FULL {
            f.apply(&SEARING_FEATHER, n);
        }
    }
    Effect {
        on_cast: Some(|f| {
            if f.casting(Cast::Skill) {
                gain(f, 5);
            }
        }),
        on_after_hit: Some(|f| {
            if !f.is_held(&GAP) {
                gain(f, 1);
                f.apply(&GAP, 1);
            }
        }),
        ..PIECE
    }
});

const RED_SPRING_GEAR: [Effect; 5] = ranks!(R => {
    static BEYOND_THE_CYCLE: Effect = Effect {
        name: "Red Spring: Beyond the Cycle",
        max_stacks: 3,
        duration: Duration::Frames(60 * 14),
        stats: &[(DmgBonus, [10.0, 12.5, 15.0, 17.5, 20.0][R], BASIC)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Effect = Effect { duration: Duration::Frames(60), ..BUFF };
    static BEYOND_THE_CYCLE_CONCERTO: Effect = Effect {
        name: "Red Spring: Beyond the Cycle (concerto)",
        duration: Duration::Frames(60 * 10),
        lost_on_swap: true,
        stats: &[(DmgBonus, [40.0, 50.0, 60.0, 70.0, 80.0][R], BASIC)],
        ..BUFF
    };
    Effect {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Not(&Trigger::Held(&GAP)), Trigger::Type(&[BASIC])]),
            gives: &[own(&BEYOND_THE_CYCLE), own(&GAP)],
            ..CHANGE
        }],
        grants: &[Change {
            when: Trigger::If(consumed_concerto),
            gives: &[own(&BEYOND_THE_CYCLE_CONCERTO)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const EMERALD_SENTENCE_GEAR: [Effect; 5] = ranks!(R => {
    static WHEN_A_HEART_SETTLES: Effect = Effect {
        name: "Emerald Sentence: When A Heart Settles",
        duration: Duration::Frames(60 * 30),
        stats: &[(DmgBonus, [20.0, 25.0, 30.0, 35.0, 40.0][R], ECHO)],
        ..BUFF
    };
    static BAMBOO_CLEAVER: Effect = Effect {
        name: "Emerald Sentence: Bamboo Cleaver",
        max_stacks: 2,
        duration: Duration::Frames(60 * 12),
        lost_on_swap: true,
        stats: &[(DmgBonus, [30.0, 37.5, 45.0, 52.5, 60.0][R], HEAVY)],
        per_stack: true,
        ..BUFF
    };
    Effect {
        on_cast: Some(|f| stack_per_echo(f, &BAMBOO_CLEAVER)),
        grants: &[Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[team(&WHEN_A_HEART_SETTLES)], ..CHANGE }],
        ..PIECE
    }
});

const GLINT_OF_CLOUDS_GEAR: [Effect; 5] = ranks!(R => {
    static EVILS_SCOURGE: Effect = Effect {
        name: "Glint of Clouds: Evil's Scourge",
        max_stacks: 5,
        duration: Duration::By(|_, stacks| Time::frames(if stacks >= 5 { 60 * 30 } else { 60 * 2 })),
        stats: &[(DmgBonus, [11.2, 14.0, 16.8, 19.6, 22.4][R], AERO)],
        per_stack: true,
        pays: &[Pay {
            when: Trigger::Stacks(5),
            stats: &[(DefIgnore, [10.0, 12.5, 15.0, 17.5, 20.0][R], AERO)],
            ..PAY
        }],
        ..BUFF
    };
    static GAP: Effect = Effect { duration: Duration::Frames(30), ..BUFF };
    Effect {
        grants: &[Change {
            when: Trigger::All(&[Trigger::Inflicts(&[&STRAIN_SHIFTING]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&EVILS_SCOURGE), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const FROSTBURN_GEAR: [Effect; 5] = ranks!(R => {
    static SELF_NO_MORE: Effect = Effect {
        name: "Frostburn: Self No More",
        duration: Duration::Frames(60 * 6),
        stats: &[
            (Amp, [28.0, 35.0, 42.0, 49.0, 56.0][R], GLACIO),
            (DefIgnore, [10.0, 12.5, 15.0, 17.5, 20.0][R], LIBERATION),
        ],
        ..BUFF
    };
    static SELF_NO_MORE_CHAFE: Effect = Effect {
        name: "Frostburn: Self No More (chafe)",
        duration: Duration::Frames(60 * 6),
        stats: &[(Amp, [20.0, 25.0, 30.0, 35.0, 40.0][R], GLACIO_CHAFE)],
        when: Trigger::Active,
        ..BUFF
    };
    Effect {
        grants: &[Change {
            when: Trigger::Inflicts(&[&CHAFE]),
            gives: &[own(&SELF_NO_MORE), own(&SELF_NO_MORE_CHAFE)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const EVERBRIGHT_POLESTAR_GEAR: [Effect; 5] = ranks!(R => {
    static STARCHASER: Effect = Effect {
        name: "Everbright Polestar: Starchaser",
        duration: Duration::Frames(60 * 8),
        stats: &[(DefIgnore, [32.0, 40.0, 48.0, 56.0, 64.0][R], LIBERATION)],
        pays: &[Pay {
            when: Trigger::Type(&[LIBERATION]),
            stats: &[(ResIgnore, [10.0, 15.0, 20.0, 25.0, 30.0][R], FUSION)],
            ..PAY
        }],
        ..BUFF
    };
    Effect {
        grants: &[Change {
            when: Trigger::Inflicts(&[&RUPTURE_SHIFTING, &BURST]),
            gives: &[own(&STARCHASER)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const DEFIERS_THORN_GEAR: [Effect; 5] = ranks!(R => {
    static FREE_KNIGHTS_TARANTELLA: Effect = Effect {
        name: "Defier's Thorn: A Free Knight's Tarantella",
        duration: Duration::Frames(60 * 15),
        stats: &[(DefPen, [8.0, 10.0, 12.0, 14.0, 16.0][R], ANY)],
        pays: &[Pay { when: Trigger::Enemy(&EROSION), stats: &[(Amp, [20.0, 25.0, 30.0, 35.0, 40.0][R], ANY)], ..PAY }],
        ..BUFF
    };
    Effect {
        grants: &[Change {
            when: Trigger::Cast(&[Cast::Intro, Cast::Basic]),
            gives: &[own(&FREE_KNIGHTS_TARANTELLA)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const UNSPOKEN_RUE_GEAR: [Effect; 5] = ranks!(R => {
    static LOCKED_THUNDER: Effect = Effect {
        name: "Unspoken Rue: Locked Thunder, Trapped Rain",
        duration: Duration::Frames(60 * 30),
        stats: &[(DmgBonus, [30.0, 37.5, 45.0, 52.5, 60.0][R], ELECTRO)],
        ..BUFF
    };
    static BINDING_MIND: Effect = Effect {
        name: "Unspoken Rue: Binding Mind",
        duration: Duration::Frames(60 * 30),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], ELECTRO)],
        ..BUFF
    };
    static YEARNING_MIND: Effect = Effect {
        name: "Unspoken Rue: Yearning Mind",
        duration: Duration::Frames(60 * 14),
        lost_on_swap: true,
        stats: &[(DmgBonus, [40.0, 50.0, 60.0, 70.0, 80.0][R], ELECTRO)],
        ..BUFF
    };
    Effect {
        at_cast: &[
            Change {
                when: GAINED_UNISON,
                takes: &[own(&YEARNING_MIND)],
                gives: &[own(&LOCKED_THUNDER), team(&BINDING_MIND)],
                ..CHANGE
            },
            Change {
                when: Trigger::If(consumed_concerto),
                takes: &[team(&BINDING_MIND)],
                gives: &[own(&YEARNING_MIND)],
                ..CHANGE
            },
        ],
        ..PIECE
    }
});

const UNFLICKERING_VALOR_GEAR: [Effect; 5] = ranks!(R => {
    static LAUGHTER_PREVAILS_LIBERATION: Effect = Effect {
        name: "Unflickering Valor: Laughter Prevails (liberation)",
        duration: Duration::Frames(60 * 10),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], BASIC)],
        ..BUFF
    };
    static LAUGHTER_PREVAILS_BASIC: Effect = Effect {
        name: "Unflickering Valor: Laughter Prevails (basic)",
        duration: Duration::Frames(60 * 4),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], BASIC)],
        ..BUFF
    };
    Effect {
        grants: &[Change {
            when: Trigger::Cast(&[Cast::Liberation]),
            gives: &[own(&LAUGHTER_PREVAILS_LIBERATION)],
            ..CHANGE
        }],
        after_hit: &[Change { when: Trigger::Type(&[BASIC]), gives: &[own(&LAUGHTER_PREVAILS_BASIC)], ..CHANGE }],
        ..PIECE
    }
});

const AZURE_OATH_GEAR: [Effect; 5] = ranks!(R => {
    static UNBENDING: Effect = Effect {
        name: "Azure Oath: Unbending",
        duration: Duration::Frames(60 * 8),
        stats: &[
            (DefIgnore, [12.0, 15.0, 18.0, 21.0, 24.0][R], HEAVY),
            (Amp, [36.0, 45.0, 54.0, 63.0, 72.0][R], HEAVY),
        ],
        ..BUFF
    };
    Effect { grants: &[Change { when: Trigger::Inflicts(&[&HAVOC_BANE]), gives: &[own(&UNBENDING)], ..CHANGE }], ..PIECE }
});
