use super::ranks;
use super::shared::concerto_on;
use crate::buffs::{B21030016, B21030026, B21030036, B21030046, B21030056, B21030066, B21030076, B21030086};
use crate::cooldowns::{P21030076, P21030086};
use crate::engine::prelude::*;
use crate::gear::{loaded, weapon};

loaded! { [Weapon]:
    THE_LAST_DANCE = weapon(Rarity::Limited, 21030016, THE_LAST_DANCE_GEAR);
    LUX_UMBRA = weapon(Rarity::Limited, 21030036, LUX_UMBRA_GEAR);
    WOODLAND_ARIA = weapon(Rarity::Limited, 21030026, WOODLAND_ARIA_GEAR);
    SPECTRUM_BLASTER = weapon(Rarity::Limited, 21030046, SPECTRUM_BLASTER_GEAR);
    SKULL_THRASHER = weapon(Rarity::Limited, 21030066, SKULL_THRASHER_GEAR);
    SPECTRAL_TRIGGER = weapon(Rarity::Limited, 21030056, SPECTRAL_TRIGGER_GEAR);
    LULLABY = weapon(Rarity::Limited, 21030076, LULLABY_GEAR);
    MEOW = weapon(Rarity::Limited, 21030086, MEOW_GEAR);
}

const LUX_UMBRA_GEAR: [Effect; 5] = ranks!(R => {
    static HEAVY_AMP: Effect = Effect {
        name: "Lux & Umbra: To Fire She Returns (echo)",
        rows: rows(&[buff(110035111)]),
        duration: B21030036.lasts(110035111),
        stats: &[(Amp, [24.0, 30.0, 36.0, 42.0, 48.0][R], HEAVY)],
        ..BUFF
    };
    static ECHO_AMP: Effect = Effect {
        name: "Lux & Umbra: To Fire She Returns (heavy)",
        rows: rows(&[buff(110035121)]),
        duration: B21030036.lasts(110035121),
        stats: &[(Amp, [24.0, 30.0, 36.0, 42.0, 48.0][R], ECHO)],
        ..BUFF
    };
    Effect {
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
    }
});

const WOODLAND_ARIA_GEAR: [Effect; 5] = ranks!(R => {
    static LINGERING_SUMMER_TUNE: Effect = Effect {
        name: "Woodland Aria: Lingering Summer Tune",
        rows: rows(&[buff(110023011)]),
        duration: B21030026.lasts(110023011),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], AERO)],
        ..BUFF
    };
    static RES_SHRED: Effect = Effect {
        name: "Woodland Aria: Lingering Summer Tune (enemy)",
        rows: rows(&[buff(110023013)]),
        duration: B21030026.lasts(110023013),
        stats: &[(ResReduce, [10.0, 11.5, 13.0, 14.5, 16.0][R], AERO)],
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Inflicts(&[&EROSION]), gives: &[own(&LINGERING_SUMMER_TUNE)], ..CHANGE }],
        after_hit: &[Change { when: Trigger::Enemy(&EROSION), gives: &[enemy(&RES_SHRED)], ..CHANGE }],
        ..PIECE
    }
});

const SPECTRUM_BLASTER_GEAR: [Effect; 5] = ranks!(R => {
    static ATTENDANCE_EXEMPTION: Effect = Effect {
        name: "Spectrum Blaster: Attendance Exemption Protocol",
        rows: rows(&[buff(110037106)]),
        duration: B21030046.lasts(110037106),
        stats: &[(DmgBonus, [36.0, 45.0, 54.0, 63.0, 72.0][R], BASIC)],
        ..BUFF
    };
    static TEAM: Effect = Effect {
        name: "Spectrum Blaster: Attendance Exemption Protocol (team)",
        max_stacks: 3,
        rows: rows(&[buff(110037136)]),
        duration: B21030046.lasts(110037136),
        stats: &[(DmgBonus, [8.0, 10.0, 12.0, 14.0, 16.0][R], ANY)],
        per_stack: true,
        ..BUFF
    };
    Effect {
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
    }
});

const LULLABY_GEAR: [Effect; 5] = ranks!(R => {
    static UNISON_ATK: Effect = Effect {
        name: "Lullaby: Dreamland Solace (unison)",
        rows: rows(&[buff(110060221)]),
        duration: B21030076.lasts(110060221),
        stats: &[(BonusAtk, [16.0, 20.0, 24.0, 28.0, 32.0][R], ANY)],
        when: Trigger::Team(&SOOTHED_SOUL),
        lost_at_cast: Trigger::Not(&Trigger::Team(&SOOTHED_SOUL)),
        ..BUFF
    };
    static SOOTHED_SOUL: Effect = Effect {
        name: "Lullaby: Soothed Soul",
        rows: rows(&[buff(110060211)]),
        duration: B21030076.lasts(110060211),
        grants: &[Change {
            when: Trigger::Any(&[GAINED_UNISON, UNISON_RESPONDED]),
            gives: &[own(&UNISON_ATK)],
            ..CHANGE
        }],
        ..BUFF
    };
    static ECHO_DMG: Effect = Effect {
        name: "Lullaby: Dreamland Solace (echo)",
        rows: rows(&[buff(110060231)]),
        duration: B21030076.lasts(110060231),
        sleeps: B21030076.sleeps(110060231),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], ECHO)],
        ..BUFF
    };
    static CONCERTO_GAP: Effect = Effect {
        rows: rows(&[passive(110060111)]),
        duration: P21030076.cooldown(110060111),
        ..BUFF
    };
    Effect {
        on_cast: Some(|f| concerto_on(f, Cast::Liberation, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R], &CONCERTO_GAP)),
        grants: &[Change {
            when: Trigger::All(&[Trigger::Cast(&[Cast::Heavy]), Trigger::Applied(&[&HEALS])]),
            gives: &[team(&SOOTHED_SOUL), team(&ECHO_DMG)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const MEOW_GEAR: [Effect; 5] = ranks!(R => {
    static TEAM: Effect = Effect {
        name: "Meow: Final Blaze (team)",
        rows: rows(&[buff(110062151)]),
        duration: B21030086.lasts(110062151),
        stats: &[(BonusAtk, [20.0, 25.0, 30.0, 35.0, 40.0][R], ANY)],
        ..BUFF
    };
    static FINAL_BLAZE: Effect = Effect {
        name: "Meow: Final Blaze",
        max_stacks: 3,
        rows: rows(&[buff(110062121)]),
        duration: B21030086.lasts(110062121),
        expires_by: 1,
        on_after_hit: Some(|f| {
            if f.stacks_of(&FINAL_BLAZE) >= 3 {
                f.revoke(&FINAL_BLAZE);
                f.apply_on(f.team(), &TEAM, 1);
            }
        }),
        ..BUFF
    };
    static CONCERTO_GAP: Effect = Effect {
        rows: rows(&[passive(110062161)]),
        duration: P21030086.cooldown(110062161),
        ..BUFF
    };
    Effect {
        on_cast: Some(|f| concerto_on(f, Cast::Liberation, [800.0, 1000.0, 1200.0, 1400.0, 1600.0][R], &CONCERTO_GAP)),
        grants: &[Change { when: Trigger::Applied(&[&HP_LOSS]), gives: &[own(&FINAL_BLAZE)], ..CHANGE }],
        ..PIECE
    }
});

const THE_LAST_DANCE_GEAR: [Effect; 5] = ranks!(R => {
    static SILENT_EULOGY: Effect = Effect {
        name: "The Last Dance: Silent Eulogy",
        rows: rows(&[buff(110012011)]),
        duration: B21030016.lasts(110012011),
        stats: &[(DmgBonus, [48.0, 60.0, 72.0, 84.0, 96.0][R], SKILL)],
        ..BUFF
    };
    Effect {
        grants: &[Change {
            when: Trigger::Cast(&[Cast::Liberation, Cast::Intro]),
            gives: &[own(&SILENT_EULOGY)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const SPECTRAL_TRIGGER_GEAR: [Effect; 5] = ranks!(R => {
    static SUNKEN_DREAM_SKILL: Effect = Effect {
        name: "Spectral Trigger: Sunken Dream (skill)",
        max_stacks: 2,
        rows: rows(&[buff(110052020)]),
        duration: B21030056.lasts(110052020),
        stats: &[(DmgBonus, [20.0, 25.0, 30.0, 35.0, 40.0][R], SPECTRO)],
        per_stack: true,
        ..BUFF
    };
    static SUNKEN_DREAM_HACK_SHIFTING: Effect = Effect {
        name: "Spectral Trigger: Sunken Dream (hack shifting)",
        rows: rows(&[buff(110052040), buff(110052050)]),
        duration: B21030056.lasts(110052040),
        stats: &[
            (Amp, [30.0, 37.5, 45.0, 52.5, 60.0][R], HEAVY),
            (DefIgnore, [10.0, 12.5, 15.0, 17.5, 20.0][R], HEAVY),
        ],
        ..BUFF
    };
    Effect {
        grants: &[
            Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&SUNKEN_DREAM_SKILL)], ..CHANGE },
            Change { when: Trigger::Inflicts(&[&HACK_SHIFTING]), gives: &[own(&SUNKEN_DREAM_HACK_SHIFTING)], ..CHANGE },
        ],
        ..PIECE
    }
});

const SKULL_THRASHER_GEAR: [Effect; 5] = ranks!(R => {
    static WAKEFUL_LONER_INTRO: Effect = Effect {
        name: "Skull Thrasher: Wakeful Loner (intro)",
        rows: rows(&[buff(110051111)]),
        duration: B21030066.lasts(110051111),
        stats: &[(DmgBonus, [24.0, 30.0, 36.0, 42.0, 48.0][R], BASIC)],
        ..BUFF
    };
    static WAKEFUL_LONER_HACK_SHIFTING: Effect = Effect {
        name: "Skull Thrasher: Wakeful Loner (hack shifting)",
        rows: rows(&[buff(110051211)]),
        duration: B21030066.lasts(110051211),
        stats: &[(DmgBonus, [12.0, 15.0, 18.0, 21.0, 24.0][R], BASIC)],
        ..BUFF
    };
    static WAKEFUL_LONER_TEAM: Effect = Effect {
        name: "Skull Thrasher: Wakeful Loner (team)",
        rows: rows(&[buff(110051221)]),
        duration: B21030066.lasts(110051221),
        stats: &[(BonusAtk, [24.0, 30.0, 36.0, 42.0, 48.0][R], ANY)],
        ..BUFF
    };
    Effect {
        grants: &[
            Change { when: Trigger::Cast(&[Cast::Intro]), gives: &[own(&WAKEFUL_LONER_INTRO)], ..CHANGE },
            Change {
                when: Trigger::Inflicts(&[&HACK_SHIFTING]),
                gives: &[own(&WAKEFUL_LONER_HACK_SHIFTING)],
                ..CHANGE
            },
            Change { when: Trigger::Inflicts(&[&HACK_SHIFTING]), gives: &[team(&WAKEFUL_LONER_TEAM)], ..CHANGE },
        ],
        ..PIECE
    }
});
