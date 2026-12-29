use super::ranks;
use crate::buffs::{B21040016, B21040026, B21040036, B21040046, B21040056, B21040066};
use crate::engine::prelude::*;
use crate::gear::{loaded, weapon};

loaded! { [Weapon]:
    VERITYS_HANDLE = weapon(Rarity::Limited, 21040016, VERITYS_HANDLE_GEAR);
    TRAGICOMEDY = weapon(Rarity::Limited, 21040026, TRAGICOMEDY_GEAR);
    BLAZING_JUSTICE = weapon(Rarity::Limited, 21040036, BLAZING_JUSTICE_GEAR);
    SOLSWORN_CIPHERS = weapon(Rarity::Limited, 21040066, SOLSWORN_CIPHERS_GEAR);
    IUNO_SIG = weapon(Rarity::Limited, 21040046, IUNO_SIG_GEAR);
    DAYBREAKERS_SPINE = weapon(Rarity::Limited, 21040056, DAYBREAKERS_SPINE_GEAR);
}

const VERITYS_HANDLE_GEAR: [Effect; 5] = ranks!(R => {
    static AD_VERITATEM: Effect = Effect {
        name: "Verity's Handle: Ad Veritatem",
        rows: rows(&[buff(1100008002)]),
        duration: B21040016.lasts(1100008002),
        stats: &[(DmgBonus, [48.0, 60.0, 72.0, 84.0, 96.0][R], LIBERATION)],
        lost_with_it: &[&EXTENSIONS],
        ..BUFF
    };
    static EXTENSIONS: Effect = Effect { rows: rows(&[buff(1100008003), buff(1100008016)]), max_stacks: 3, ..BUFF };
    Effect {
        on_cast: Some(|f| {
            if f.casting(Cast::Skill) && f.is_held(&EXTENSIONS) {
                f.extend(&AD_VERITATEM, const { B21040016.extends(1100008016) });
                f.remove(&EXTENSIONS, 1);
            }
            if f.casting(Cast::Liberation) {
                f.apply(&AD_VERITATEM, 1);
                f.hold(&EXTENSIONS, 3);
            }
        }),
        ..PIECE
    }
});

const IUNO_SIG_GEAR: [Effect; 5] = ranks!(R => {
    const DEF_IGNORE: f64 = [7.2, 8.4, 9.6, 10.8, 12.0][R];
    static LIBERATION_DMG: Effect = Effect {
        name: "Moongazer's Sigil: Plenilune Radiance (intro/lib)",
        rows: rows(&[buff(110028016)]),
        duration: B21040046.lasts(110028016),
        stats: &[(DmgBonus, [20.0, 25.0, 30.0, 35.0, 40.0][R], LIBERATION)],
        ..BUFF
    };
    static FULL_STACKS: Effect = Effect {
        name: "Moongazer's Sigil: Plenilune Radiance (intro)",
        rows: rows(&[buff(110028036)]),
        duration: B21040046.lasts(110028036),
        stats: &[(DefIgnore, 5.0 * DEF_IGNORE, LIBERATION)],
        ..BUFF
    };
    static SHIELD_STACKS: Effect = Effect {
        name: "Moongazer's Sigil: Plenilune Radiance (shield)",
        max_stacks: 5,
        rows: rows(&[buff(110028026)]),
        duration: B21040046.lasts(110028026),
        stats: &[(DefIgnore, DEF_IGNORE, LIBERATION)],
        per_stack: true,
        when: Trigger::Not(&Trigger::Held(&FULL_STACKS)),
        ..BUFF
    };
    Effect {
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
    }
});

const TRAGICOMEDY_GEAR: [Effect; 5] = ranks!(R => {
    static FOOLS_WARBLE: Effect = Effect {
        name: "Tragicomedy: Fool's Warble",
        rows: rows(&[buff(110013011)]),
        duration: B21040026.lasts(110013011),
        stats: &[(DmgBonus, [48.0, 60.0, 72.0, 84.0, 96.0][R], HEAVY)],
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Basic, Cast::Intro]), gives: &[own(&FOOLS_WARBLE)], ..CHANGE }],
        ..PIECE
    }
});

const BLAZING_JUSTICE_GEAR: [Effect; 5] = ranks!(R => {
    static DARKNESS_BREAKER: Effect = Effect {
        name: "Blazing Justice: Darkness Breaker",
        rows: rows(&[buff(110022011), buff(110022012)]),
        duration: B21040036.lasts(110022011),
        stats: &[
            (DefPen, [8.0, 10.0, 12.0, 14.0, 16.0][R], ANY),
            (Amp, [50.0, 62.5, 75.0, 87.5, 100.0][R], SPECTRO_FRAZZLE),
        ],
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Basic]), gives: &[own(&DARKNESS_BREAKER)], ..CHANGE }],
        ..PIECE
    }
});

const DAYBREAKERS_SPINE_GEAR: [Effect; 5] = ranks!(R => {
    static SUTURING_DAYLINE_STRAIN_SHIFTING: Effect = Effect {
        name: "Daybreaker's Spine: Suturing Dayline (strain shifting)",
        rows: rows(&[buff(110044102), buff(110044105)]),
        duration: B21040056.lasts(110044102),
        stats: &[
            (Amp, [20.0, 25.0, 30.0, 35.0, 40.0][R], BASIC),
            (DefIgnore, [10.0, 12.5, 15.0, 17.5, 20.0][R], BASIC),
        ],
        ..BUFF
    };
    static SUTURING_DAYLINE_BASIC: Effect = Effect {
        name: "Daybreaker's Spine: Suturing Dayline (basic)",
        rows: rows(&[buff(110044104)]),
        duration: B21040056.lasts(110044104),
        stats: &[(DmgBonus, [20.0, 25.0, 30.0, 35.0, 40.0][R], SPECTRO)],
        ..BUFF
    };
    Effect {
        grants: &[Change {
            when: Trigger::Inflicts(&[&STRAIN_SHIFTING]),
            gives: &[own(&SUTURING_DAYLINE_STRAIN_SHIFTING)],
            ..CHANGE
        }],
        after_hit: &[Change { when: Trigger::Type(&[BASIC]), gives: &[own(&SUTURING_DAYLINE_BASIC)], ..CHANGE }],
        ..PIECE
    }
});

const SOLSWORN_CIPHERS_GEAR: [Effect; 5] = ranks!(R => {
    static SUNWARD_INTRO: Effect = Effect {
        name: "Solsworn Ciphers: Sunward (intro)",
        rows: rows(&[buff(110047103)]),
        duration: B21040066.lasts(110047103),
        stats: &[(Amp, [32.0, 40.0, 48.0, 56.0, 64.0][R], ECHO)],
        ..BUFF
    };
    static SUNWARD_ECHO: Effect = Effect {
        name: "Solsworn Ciphers: Sunward (echo)",
        rows: rows(&[buff(110047105)]),
        duration: B21040066.lasts(110047105),
        stats: &[(DefIgnore, [10.0, 12.5, 15.0, 17.5, 20.0][R], AERO)],
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Intro, Cast::Echo]), gives: &[own(&SUNWARD_INTRO)], ..CHANGE }],
        after_hit: &[Change { when: Trigger::Type(&[ECHO]), gives: &[own(&SUNWARD_ECHO)], ..CHANGE }],
        ..PIECE
    }
});
