use super::ranks;
use super::shared::{ECHO_WINDOW, stack_per_echo};
use crate::buffs::{
    B21020016, B21020026, B21020036, B21020056, B21020066, B21020076, B21020086, B21020096, B21020106, B21020107,
};
use crate::cooldowns::P21020106;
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
        rows: rows(&[buff(110006831), buff(110006841)]),
        duration: Duration::By(|_, stacks| if stacks >= FULL { B21020016.time(110006841) } else { Time::NONE }),
        stats: &[(DmgBonus, [4.0, 5.0, 6.0, 7.0, 8.0][R], SKILL)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Effect = Effect { rows: rows(&[buff(110006811)]), duration: B21020016.cooldown(110006811), ..BUFF };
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
        rows: rows(&[buff(110010002)]),
        duration: B21020026.lasts(110010002),
        stats: &[(DmgBonus, [10.0, 12.5, 15.0, 17.5, 20.0][R], BASIC)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Effect = Effect { rows: rows(&[buff(110010001)]), duration: B21020026.cooldown(110010001), ..BUFF };
    static BEYOND_THE_CYCLE_CONCERTO: Effect = Effect {
        name: "Red Spring: Beyond the Cycle (concerto)",
        rows: rows(&[buff(110010016)]),
        duration: B21020026.lasts(110010016),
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
        rows: rows(&[buff(110034015)]),
        duration: B21020066.lasts(110034015),
        stats: &[(DmgBonus, [20.0, 25.0, 30.0, 35.0, 40.0][R], ECHO)],
        ..BUFF
    };
    static BAMBOO_CLEAVER: Effect = Effect {
        name: "Emerald Sentence: Bamboo Cleaver",
        max_stacks: 2,
        rows: rows(&[buff(110034013)]),
        duration: B21020066.lasts(110034013),
        lost_on_swap: true,
        stats: &[(DmgBonus, [30.0, 37.5, 45.0, 52.5, 60.0][R], HEAVY)],
        per_stack: true,
        ..BUFF
    };
    static WINDOW: Effect = Effect {
        rows: rows(&[buff(110034012)]),
        duration: B21020066.lasts(110034012),
        ..ECHO_WINDOW
    };
    static WINDOW_GAP: Effect = Effect {
        rows: rows(&[buff(110034011)]),
        duration: B21020066.cooldown(110034011),
        ..BUFF
    };
    Effect {
        on_cast: Some(|f| stack_per_echo(f, &WINDOW, &WINDOW_GAP, &BAMBOO_CLEAVER)),
        grants: &[Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[team(&WHEN_A_HEART_SETTLES)], ..CHANGE }],
        ..PIECE
    }
});

const GLINT_OF_CLOUDS_GEAR: [Effect; 5] = ranks!(R => {
    static EVILS_SCOURGE: Effect = Effect {
        name: "Glint of Clouds: Evil's Scourge",
        max_stacks: 5,
        rows: rows(&[buff(110056102), buff(110056103), buff(110056104)]),
        duration: Duration::By(|_, stacks| {
            if stacks >= 5 { const { B21020106.time(110056103) } } else { const { B21020106.time(110056102) } }
        }),
        stats: &[(DmgBonus, [11.2, 14.0, 16.8, 19.6, 22.4][R], AERO)],
        per_stack: true,
        pays: &[Pay {
            when: Trigger::Stacks(5),
            stats: &[(DefIgnore, [10.0, 12.5, 15.0, 17.5, 20.0][R], AERO)],
            ..PAY
        }],
        ..BUFF
    };
    static GAP: Effect = Effect { rows: rows(&[passive(110056101)]), duration: P21020106.cooldown(110056101), ..BUFF };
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
        rows: rows(&[buff(110048111), buff(110048121)]),
        duration: B21020086.lasts(110048111),
        stats: &[
            (Amp, [28.0, 35.0, 42.0, 49.0, 56.0][R], GLACIO),
            (DefIgnore, [10.0, 12.5, 15.0, 17.5, 20.0][R], LIBERATION),
        ],
        ..BUFF
    };
    static SELF_NO_MORE_CHAFE: Effect = Effect {
        name: "Frostburn: Self No More (chafe)",
        rows: rows(&[buff(110048131), buff(110048136)]),
        duration: B21020086.lasts(110048136),
        stats: &[(Amp, [20.0, 25.0, 30.0, 35.0, 40.0][R], GLACIO_CHAFE)],
        sleeps: sleeps(&[GIVER_ON_FIELD]),
        ..BUFF
    };
    Effect {
        grants: &[Change {
            when: Trigger::Inflicts(&[&CHAFE]),
            gives: &[own(&SELF_NO_MORE), enemy(&SELF_NO_MORE_CHAFE)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const EVERBRIGHT_POLESTAR_GEAR: [Effect; 5] = ranks!(R => {
    static STARCHASER: Effect = Effect {
        name: "Everbright Polestar: Starchaser",
        rows: rows(&[buff(110046103), buff(110046104)]),
        duration: B21020076.lasts(110046103),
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
        rows: rows(&[buff(110025008), buff(110025009)]),
        duration: B21020056.lasts(110025008),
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
        rows: rows(&[buff(110059102)]),
        duration: B21020107.lasts(110059102),
        stats: &[(DmgBonus, [30.0, 37.5, 45.0, 52.5, 60.0][R], ELECTRO)],
        ..BUFF
    };
    static BINDING_MIND: Effect = Effect {
        name: "Unspoken Rue: Binding Mind",
        rows: rows(&[buff(110059103)]),
        duration: B21020107.lasts(110059103),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], ELECTRO)],
        ..BUFF
    };
    static YEARNING_MIND: Effect = Effect {
        name: "Unspoken Rue: Yearning Mind",
        rows: rows(&[buff(110059105)]),
        duration: B21020107.lasts(110059105),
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
        rows: rows(&[buff(110016011)]),
        duration: B21020036.lasts(110016011),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], BASIC)],
        ..BUFF
    };
    static LAUGHTER_PREVAILS_BASIC: Effect = Effect {
        name: "Unflickering Valor: Laughter Prevails (basic)",
        rows: rows(&[buff(110016013)]),
        duration: B21020036.lasts(110016013),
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
        rows: rows(&[buff(110054102), buff(110054103)]),
        duration: B21020096.lasts(110054102),
        stats: &[
            (DefIgnore, [12.0, 15.0, 18.0, 21.0, 24.0][R], HEAVY),
            (Amp, [36.0, 45.0, 54.0, 63.0, 72.0][R], HEAVY),
        ],
        ..BUFF
    };
    Effect { grants: &[Change { when: Trigger::Inflicts(&[&HAVOC_BANE]), gives: &[own(&UNBENDING)], ..CHANGE }], ..PIECE }
});
