use super::ranks;
use super::shared::{ECHO_WINDOW, concerto_on, stack_per_echo};
use crate::buffs::{
    B21050016, B21050026, B21050036, B21050046, B21050056, B21050066, B21050076, B21050086, B21050096, B21050116,
    B21050126,
};
use crate::cooldowns::P21050096;
use crate::engine::prelude::*;
use crate::gear::{loaded, weapon};

loaded! { [Weapon]:
    RIME_DRAPED_SPROUTS = weapon(Rarity::Limited, 21050026, RIME_DRAPED_SPROUTS_GEAR);
    STRINGMASTER = weapon(Rarity::Limited, 21050016, STRINGMASTER_GEAR);
    WHISPERS_OF_SIRENS = weapon(Rarity::Limited, 21050056, WHISPERS_OF_SIRENS_GEAR);
    LETHEAN_ELEGY = weapon(Rarity::Limited, 21050066, LETHEAN_ELEGY_GEAR);
    FREEZE_FRAME = weapon(Rarity::Limited, 21050086, FREEZE_FRAME_GEAR);
    STELLAR_SYMPHONY = weapon(Rarity::Limited, 21050036, STELLAR_SYMPHONY_GEAR);
    LUMINOUS_HYMN = weapon(Rarity::Limited, 21050046, LUMINOUS_HYMN_GEAR);
    FORGED_DWARF_STAR = weapon(Rarity::Limited, 21050076, FORGED_DWARF_STAR_GEAR);
    FIRSTLIGHTS_HERALD = weapon(Rarity::Limited, 21050096, FIRSTLIGHTS_HERALD_GEAR);
    BLOOMING_JADEHAVEN = weapon(Rarity::Limited, 21050116, BLOOMING_JADEHAVEN_GEAR);
    NIGHTMARES_DESIRE = weapon(Rarity::Limited, 21050126, NIGHTMARES_DESIRE_GEAR);
}

const RIME_DRAPED_SPROUTS_GEAR: [Effect; 5] = ranks!(R => {
    static OFF_FIELD: Effect = Effect {
        name: "Rime-Draped Sprouts: Panorama (outro)",
        rows: rows(&[buff(110007007)]),
        duration: B21050026.lasts(110007007),
        sleeps: B21050026.sleeps(110007007),
        stats: &[(DmgBonus, [52.0, 65.0, 78.0, 91.0, 104.0][R], BASIC)],
        ..BUFF
    };
    static PANORAMA: Effect = Effect {
        name: "Rime-Draped Sprouts: Panorama (skill)",
        max_stacks: 3,
        rows: rows(&[buff(110007005)]),
        duration: B21050026.lasts(110007005),
        stats: &[(DmgBonus, [12.0, 15.0, 18.0, 21.0, 24.0][R], BASIC)],
        when: B21050026.works(110007005),
        per_stack: true,
        at_cast: &[Change {
            when: Trigger::All(&[Trigger::Cast(&[Cast::Outro]), Trigger::Stacks(3)]),
            takes: &[own(&PANORAMA)],
            gives: &[own(&OFF_FIELD)],
            ..CHANGE
        }],
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&PANORAMA)], ..CHANGE }],
        ..PIECE
    }
});

const STRINGMASTER_GEAR: [Effect; 5] = ranks!(R => {
    const ATK: f64 = [12.0, 15.0, 18.0, 21.0, 24.0][R];
    static ELECTRIC_AMPLIFICATION: Effect = Effect {
        name: "Stringmaster: Electric Amplification",
        max_stacks: 2,
        rows: rows(&[buff(110004402), buff(110004403)]),
        duration: B21050016.lasts(110004402),
        stats: &[(BonusAtk, ATK, ANY)],
        per_stack: true,
        pays: &[Pay {
            when: B21050016.works(110004403),
            stats: &[(BonusAtk, ATK, ANY)],
            per_stack: true,
            ..PAY
        }],
        ..BUFF
    };
    Effect {
        after_hit: &[Change { when: Trigger::Type(&[SKILL]), gives: &[own(&ELECTRIC_AMPLIFICATION)], ..CHANGE }],
        ..PIECE
    }
});

const WHISPERS_OF_SIRENS_GEAR: [Effect; 5] = ranks!(R => {
    static GENTLE_DREAM: Effect = Effect {
        name: "Whispers of Sirens: Gentle Dream",
        max_stacks: 2,
        rows: rows(&[buff(110021013)]),
        duration: B21050056.lasts(110021013),
        lost_at_cast: Trigger::SwapOut,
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
    static WINDOW: Effect = Effect {
        rows: rows(&[buff(110021012)]),
        duration: B21050056.lasts(110021012),
        ..ECHO_WINDOW
    };
    static WINDOW_GAP: Effect = Effect {
        rows: rows(&[buff(110021010)]),
        duration: B21050056.cooldown(110021010),
        ..BUFF
    };
    Effect {
        on_cast: Some(|f| stack_per_echo(f, &WINDOW, &WINDOW_GAP, &GENTLE_DREAM)),
        ..PIECE
    }
});

const STELLAR_SYMPHONY_GEAR: [Effect; 5] = ranks!(R => {
    static ASTRAL_EVOLVEMENT: Effect = Effect {
        name: "Stellar Symphony: Astral Evolvement (team)",
        rows: rows(&[buff(110009006)]),
        duration: B21050036.lasts(110009006),
        stats: &[(BonusAtk, [14.0, 17.5, 21.0, 24.5, 28.0][R], ANY)],
        ..BUFF
    };
    static CONCERTO_GAP: Effect = Effect {
        rows: rows(&[buff(110009024)]),
        duration: B21050036.cooldown(110009024),
        ..BUFF
    };
    Effect {
        on_cast: Some(|f| concerto_on(f, Cast::Liberation, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R], &CONCERTO_GAP)),
        grants: &[Change {
            when: Trigger::All(&[Trigger::Cast(&[Cast::Skill]), Trigger::Applied(&[&HEALS])]),
            gives: &[team(&ASTRAL_EVOLVEMENT)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const LUMINOUS_HYMN_GEAR: [Effect; 5] = ranks!(R => {
    static HOMEBUILDERS_ANTHEM: Effect = Effect {
        name: "Luminous Hymn: Homebuilder's Anthem",
        max_stacks: 3,
        rows: rows(&[buff(110017011), buff(110017012)]),
        duration: B21050046.lasts(110017011),
        stats: &[
            (DmgBonus, [14.0, 17.5, 21.0, 24.5, 28.0][R], BASIC),
            (DmgBonus, [14.0, 17.5, 21.0, 24.5, 28.0][R], HEAVY),
        ],
        per_stack: true,
        ..BUFF
    };
    static HOMEBUILDERS_FRAZZLE: Effect = Effect {
        name: "Luminous Hymn: Homebuilder's Anthem (frazzle)",
        rows: rows(&[buff(110017014)]),
        duration: B21050046.lasts(110017014),
        stats: &[(Amp, [30.0, 37.5, 45.0, 52.5, 60.0][R], SPECTRO_FRAZZLE)],
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[enemy(&HOMEBUILDERS_FRAZZLE)], ..CHANGE }],
        after_hit: &[Change { when: Trigger::Enemy(&FRAZZLE), gives: &[own(&HOMEBUILDERS_ANTHEM)], ..CHANGE }],
        ..PIECE
    }
});

const FORGED_DWARF_STAR_GEAR: [Effect; 5] = ranks!(R => {
    static DISSOLUTION_TEAM: Effect = Effect {
        name: "Forged Dwarf Star: Dissolution (team)",
        rows: rows(&[buff(110049104)]),
        duration: B21050076.lasts(110049104),
        stats: &[(BonusAtk, [24.0, 30.0, 36.0, 42.0, 48.0][R], ANY)],
        ..BUFF
    };
    static DISSOLUTION: Effect = Effect {
        name: "Forged Dwarf Star: Dissolution",
        rows: rows(&[buff(110049102)]),
        duration: B21050076.lasts(110049102),
        stats: &[(DmgBonus, [36.0, 45.0, 54.0, 63.0, 72.0][R], LIBERATION)],
        asks_given: true,
        every_hit: Some(|f| {
            for who in 0..f.team() {
                if f.applied_by(&BURST, who) > 0 || f.applied_by(&STRAIN_SHIFTING, who) > 0 {
                    f.apply_on(who, &DISSOLUTION_TEAM, 1);
                }
            }
        }),
        ..BUFF
    };
    Effect {
        grants: &[Change {
            when: Trigger::Inflicts(&[&BURST, &STRAIN_SHIFTING]),
            gives: &[own(&DISSOLUTION)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const FIRSTLIGHTS_HERALD_GEAR: [Effect; 5] = ranks!(R => {
    static SNOW_TAINT: Effect = Effect {
        name: "Firstlight's Herald: Snow Taint",
        rows: rows(&[buff(110055191)]),
        duration: B21050096.lasts(110055191),
        ..BUFF
    };
    static RIPPLES: Effect = Effect {
        name: "Firstlight's Herald: Ripples",
        rows: rows(&[buff(110055201)]),
        duration: B21050096.lasts(110055201),
        ..BUFF
    };
    static SPRING_WREATH: Effect = Effect {
        name: "Firstlight's Herald: Spring Wreath (team)",
        rows: rows(&[buff(110055151)]),
        duration: B21050096.lasts(110055151),
        stats: &[(BonusAtk, [20.0, 25.0, 30.0, 35.0, 40.0][R], ANY)],
        when: Trigger::If(|f| (0..f.team()).any(|who| f.holds(who, &SNOW_TAINT) && f.holds(who, &RIPPLES))),
        ..BUFF
    };
    static TAINTED_ON_FIELD: Effect = Effect { rows: rows(&[buff(110055241)]), ..BUFF };
    static HEALED_ON_FIELD: Effect = Effect { rows: rows(&[buff(110055251)]), ..BUFF };
    const INFLICTS: Trigger = Trigger::Inflicts(&[&CHAFE]);
    const HEALING: Trigger = Trigger::Applied(&[&HEALS]);
    static CONCERTO_GAP: Effect = Effect {
        rows: rows(&[passive(110055111)]),
        duration: P21050096.cooldown(110055111),
        ..BUFF
    };
    Effect {
        on_cast: Some(|f| concerto_on(f, Cast::Liberation, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R], &CONCERTO_GAP)),
        grants: &[
            Change { when: INFLICTS, gives: &[own(&SNOW_TAINT), team(&SPRING_WREATH)], ..CHANGE },
            Change { when: HEALING, gives: &[own(&RIPPLES), team(&SPRING_WREATH)], ..CHANGE },
            Change {
                when: Trigger::All(&[INFLICTS, Trigger::Active]),
                gives: &[own(&TAINTED_ON_FIELD)],
                ..CHANGE
            },
            Change { when: Trigger::All(&[HEALING, Trigger::Active]), gives: &[own(&HEALED_ON_FIELD)], ..CHANGE },
            Change {
                when: Trigger::All(&[
                    Trigger::Cast(&[Cast::Outro]),
                    Trigger::Held(&TAINTED_ON_FIELD),
                    Trigger::Held(&HEALED_ON_FIELD),
                ]),
                takes: &[own(&TAINTED_ON_FIELD), own(&HEALED_ON_FIELD)],
                gives: &[own(&SNOW_TAINT), own(&RIPPLES), team(&SPRING_WREATH)],
                ..CHANGE
            },
        ],
        ..PIECE
    }
});

const BLOOMING_JADEHAVEN_GEAR: [Effect; 5] = ranks!(R => {
    static HUNDREDFOLD_ARTIFICE: Effect = Effect {
        name: "Blooming Jadehaven: Hundredfold Artifice",
        rows: rows(&[buff(110058102), buff(110058103)]),
        duration: B21050116.lasts(110058102),
        stats: &[(Amp, [36.0, 45.0, 54.0, 63.0, 72.0][R], SKILL)],
        pays: &[Pay {
            when: Trigger::Type(&[SKILL]),
            stats: &[(ResIgnore, [10.0, 13.5, 17.0, 20.5, 24.0][R], ELECTRO)],
            ..PAY
        }],
        ..BUFF
    };
    static HUNDREDFOLD_ARTIFICE_FLARE: Effect = Effect {
        name: "Blooming Jadehaven: Hundredfold Artifice (flare)",
        rows: rows(&[buff(110058107), buff(110058108)]),
        duration: B21050116.lasts(110058108),
        stats: &[(Amp, [30.0, 37.5, 45.0, 52.5, 60.0][R], ELECTRO_FLARE)],
        sleeps: sleeps(&[GIVER_ON_FIELD]),
        ..BUFF
    };
    Effect {
        grants: &[Change {
            when: Trigger::Any(&[Trigger::Inflicts(&[&FLARE]), UNISON_RESPONDED]),
            gives: &[own(&HUNDREDFOLD_ARTIFICE), enemy(&HUNDREDFOLD_ARTIFICE_FLARE)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const LETHEAN_ELEGY_GEAR: [Effect; 5] = ranks!(R => {
    static UNDERWORLD_REQUIEM: Effect = Effect {
        name: "Lethean Elegy: Underworld Requiem",
        rows: rows(&[buff(110026102), buff(110026103), buff(110026104)]),
        duration: B21050066.lasts(110026102),
        stats: &[
            (DmgBonus, [32.0, 40.0, 48.0, 56.0, 64.0][R], SKILL),
            (Amp, [32.0, 40.0, 48.0, 56.0, 64.0][R], ECHO),
            (DefPen, [8.0, 10.0, 12.0, 14.0, 16.0][R], ANY),
        ],
        ..BUFF
    };
    Effect {
        after_hit: &[Change { when: Trigger::Type(&[ECHO]), gives: &[own(&UNDERWORLD_REQUIEM)], ..CHANGE }],
        ..PIECE
    }
});

const FREEZE_FRAME_GEAR: [Effect; 5] = ranks!(R => {
    static LIGHTS_OFFERING: Effect = Effect {
        name: "Freeze Frame: Light's Offering",
        rows: rows(&[buff(110050111)]),
        duration: B21050086.lasts(110050111),
        stats: &[(DmgBonus, [30.0, 37.5, 45.0, 52.5, 60.0][R], GLACIO)],
        ..BUFF
    };
    static LIGHTS_OFFERING_TEAM: Effect = Effect {
        name: "Freeze Frame: Light's Offering (team)",
        rows: rows(&[buff(110050121)]),
        duration: B21050086.lasts(110050121),
        stats: &[(BonusAtk, [24.0, 30.0, 36.0, 42.0, 48.0][R], ANY)],
        ..BUFF
    };
    Effect {
        grants: &[
            Change { when: Trigger::Inflicts(&[&CHAFE]), gives: &[own(&LIGHTS_OFFERING)], ..CHANGE },
            Change { when: Trigger::Inflicts(&[&CHAFE]), gives: &[team(&LIGHTS_OFFERING_TEAM)], ..CHANGE },
        ],
        ..PIECE
    }
});

const NIGHTMARES_DESIRE_GEAR: [Effect; 5] = ranks!(R => {
    static BLOOMING_DESIRES_SKILL: Effect = Effect {
        name: "Nightmare's Desire: Blooming Desires (skill)",
        rows: rows(&[buff(110061111)]),
        duration: B21050126.lasts(110061111),
        stats: &[(DmgBonus, [12.0, 15.0, 18.0, 21.0, 24.0][R], BASIC)],
        ..BUFF
    };
    static BLOOMING_DESIRES_CONCORD_SHIFTING: Effect = Effect {
        name: "Nightmare's Desire: Blooming Desires (concord shifting)",
        rows: rows(&[buff(110061211)]),
        duration: B21050126.lasts(110061211),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], FUSION)],
        ..BUFF
    };
    static BLOOMING_DESIRES_TEAM: Effect = Effect {
        name: "Nightmare's Desire: Blooming Desires (team)",
        rows: rows(&[buff(110061221)]),
        duration: B21050126.lasts(110061221),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], ANY)],
        ..BUFF
    };
    Effect {
        grants: &[
            Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&BLOOMING_DESIRES_SKILL)], ..CHANGE },
            Change {
                when: Trigger::Inflicts(&[&CONCORD_SHIFTING, &RUPTURE_SHIFTING]),
                gives: &[own(&BLOOMING_DESIRES_CONCORD_SHIFTING)],
                ..CHANGE
            },
            Change {
                when: Trigger::Inflicts(&[&CONCORD_SHIFTING, &RUPTURE_SHIFTING]),
                gives: &[team(&BLOOMING_DESIRES_TEAM)],
                ..CHANGE
            },
        ],
        ..PIECE
    }
});
