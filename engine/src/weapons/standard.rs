use super::ranks;
use super::shared::{CONCERTO_ON_SKILL, after_tune_break, gaze};
use crate::engine::prelude::*;
use crate::gear::{loaded, only, weapon};

loaded! { [Weapon]:
    VARIATION = weapon(Rarity::FreeS0, 21050024, CONCERTO_ON_SKILL);
    MARCATO = weapon(Rarity::FreeS0, 21040024, CONCERTO_ON_SKILL);
    MARCATO_R5 = only(&MARCATO[4]);
    CADENZA = weapon(Rarity::FreeS0, 21030024, CONCERTO_ON_SKILL);
    OVERTURE = weapon(Rarity::FreeS0, 21020024, CONCERTO_ON_SKILL);
    DISCORD = weapon(Rarity::FreeS0, 21010024, CONCERTO_ON_SKILL);
    STATIC_MIST = weapon(Rarity::FreeS0, 21030015, STATIC_MIST_GEAR);
    EMERALD_OF_GENESIS = weapon(Rarity::FreeS0, 21020015, EMERALD_OF_GENESIS_GEAR);
    COSMIC_RIPPLES = weapon(Rarity::FreeS0, 21050015, COSMIC_RIPPLES_GEAR);
    ABYSS_SURGES = weapon(Rarity::FreeS0, 21040015, ABYSS_SURGES_GEAR);
    LUSTROUS_RAZOR = weapon(Rarity::FreeS0, 21010015, LUSTROUS_RAZOR_GEAR);
    RADIANCE_CLEAVER = weapon(Rarity::FreeS0, 21010045, RADIANCE_CLEAVER_GEAR);
    PULSATION_BRACER = weapon(Rarity::FreeS0, 21040045, PULSATION_BRACER_GEAR);
    LASER_SHEARER = weapon(Rarity::FreeS0, 21020045, LASER_SHEARER_GEAR);
    WANING_REDSHIFT = weapon(Rarity::FreeS0, 21010084, gaze!("Waning Redshift"));
    ENDLESS_COLLAPSE = weapon(Rarity::FreeS0, 21020084, gaze!("Endless Collapse"));
    RELATIVISTIC_JET = weapon(Rarity::FreeS0, 21030084, gaze!("Relativistic Jet"));
    CELESTIAL_SPIRAL = weapon(Rarity::FreeS0, 21040084, gaze!("Celestial Spiral"));
    CALL_OF_THE_ABYSS = weapon(Rarity::FreeS0, 21050017, CALL_OF_THE_ABYSS_GEAR);
    COMET_FLARE = weapon(Rarity::FreeS0, 21050064, COMET_FLARE_GEAR);
    FUSION_ACCRETION = weapon(Rarity::FreeS0, 21050084, gaze!("Fusion Accretion"));
    BOSON_ASTROLABE = weapon(Rarity::FreeS0, 21050045, BOSON_ASTROLABE_GEAR);
    PHASIC_HOMOGENIZER = weapon(Rarity::FreeS0, 21030045, PHASIC_HOMOGENIZER_GEAR);
    BLOODPACTS_PLEDGE = weapon(Rarity::FreeS6, 21020046, BLOODPACTS_PLEDGE_GEAR);
    BLOODPACTS_PLEDGE_R5 = only(&BLOODPACTS_PLEDGE[4]);
    OLD_FANG = weapon(Rarity::FreeS6, 21010114, OLD_FANG_GEAR);
    OLD_FANG_R5 = only(&OLD_FANG[4]);
    OCEANS_GIFT = weapon(Rarity::FreeS6, 21050027, OCEANS_GIFT_GEAR);
    OCEANS_GIFT_R5 = only(&OCEANS_GIFT[4]);
}

const BLOODPACTS_PLEDGE_GEAR: [Effect; 5] = ranks!(R => {
    static HARMONIOUS_VIBRANCY: Effect = Effect {
        name: "Bloodpact's Pledge: Harmonious Vibrancy",
        duration: Duration::Frames(60 * 6),
        stats: &[(DmgBonus, [10.0, 14.0, 18.0, 22.0, 26.0][R], SKILL)],
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Applied(&[&HEALS]), gives: &[own(&HARMONIOUS_VIBRANCY)], ..CHANGE }],
        ..PIECE
    }
});

pub static BLOODPACT_AERO_AMP: [Effect; 5] = ranks!(R => {
    Effect {
        name: "Bloodpact's Pledge: Harmonious Vibrancy",
        duration: Duration::Frames(60 * 30),
        stats: &[(Amp, [10.0, 14.0, 18.0, 22.0, 26.0][R], AERO)],
        when: Trigger::Active,
        ..BUFF
    }
});

const BOSON_ASTROLABE_GEAR: [Effect; 5] = ranks!(R => {
    static PATH_OBSERVER: Effect = Effect {
        name: "Boson Astrolabe: Path Observer",
        duration: Duration::Frames(60 * 14),
        stats: &[
            (BonusAtk, [12.0, 13.5, 15.0, 16.5, 18.0][R], ANY),
            (DmgBonus, [12.0, 13.5, 15.0, 16.5, 18.0][R], BASIC),
        ],
        ..BUFF
    };
    after_tune_break!(PATH_OBSERVER)
});

const PHASIC_HOMOGENIZER_GEAR: [Effect; 5] = ranks!(R => {
    static INSIGHT_BEARER: Effect = Effect {
        name: "Phasic Homogenizer: Insight Bearer",
        duration: Duration::Frames(60 * 14),
        stats: &[(DmgBonus, [20.0, 22.5, 25.0, 27.5, 30.0][R], ANY)],
        ..BUFF
    };
    after_tune_break!(INSIGHT_BEARER)
});

const OLD_FANG_GEAR: [Effect; 5] = ranks!(R => {
    static BONE_GRIP: Effect = Effect {
        name: "Old Fang: Bone Grip",
        max_stacks: 3,
        duration: Duration::Frames(60 * 30),
        stats: &[(CritDmg, [12.0, 15.0, 18.0, 21.0, 24.0][R], LIBERATION)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Effect = Effect { duration: Duration::Frames(30), ..BUFF };
    // region-locked: "While in the Lawless Zone, Calcharo's Crit. DMG is increased by 100%" (CN: Crit. Rate)
    // static LAWLESS_ZONE: Effect = Effect { name: "Old Fang: Lawless Zone", stats: &[(CritRate, 100.0, ANY)], ..BUFF };
    Effect {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Type(&[LIBERATION]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&BONE_GRIP), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const LUSTROUS_RAZOR_GEAR: [Effect; 5] = ranks!(R => {
    static STORMY_RESOLUTION: Effect = Effect {
        name: "Lustrous Razor: Stormy Resolution",
        max_stacks: 3,
        duration: Duration::Frames(60 * 12),
        stats: &[(DmgBonus, [7.0, 8.75, 10.5, 12.25, 14.0][R], LIBERATION)],
        per_stack: true,
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&STORMY_RESOLUTION)], ..CHANGE }],
        ..PIECE
    }
});

const RADIANCE_CLEAVER_GEAR: [Effect; 5] = ranks!(R => {
    static EDGE_BREAKER: Effect = Effect {
        name: "Radiance Cleaver: Edge Breaker",
        duration: Duration::Frames(60 * 3),
        stats: &[(DmgBonus, [24.0, 27.0, 30.0, 33.0, 36.0][R], LIBERATION)],
        ..BUFF
    };
    Effect {
        after_hit: &[Change { when: Trigger::Enemy(&STRAIN_INTERFERED), gives: &[own(&EDGE_BREAKER)], ..CHANGE }],
        ..PIECE
    }
});

const EMERALD_OF_GENESIS_GEAR: [Effect; 5] = ranks!(R => {
    static STORMY_RESOLUTION: Effect = Effect {
        name: "Emerald of Genesis: Stormy Resolution",
        max_stacks: 2,
        duration: Duration::Frames(60 * 10),
        stats: &[(BonusAtk, [6.0, 7.5, 9.0, 10.5, 12.0][R], ANY)],
        per_stack: true,
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&STORMY_RESOLUTION)], ..CHANGE }],
        ..PIECE
    }
});

const LASER_SHEARER_GEAR: [Effect; 5] = ranks!(R => {
    static SIGNAL_CATCHER: Effect = Effect {
        name: "Laser Shearer: Signal Catcher",
        duration: Duration::Frames(60 * 3),
        stats: &[(DmgBonus, [24.0, 27.0, 30.0, 33.0, 36.0][R], SKILL)],
        ..BUFF
    };
    Effect {
        after_hit: &[Change { when: Trigger::Enemy(&STRAIN_INTERFERED), gives: &[own(&SIGNAL_CATCHER)], ..CHANGE }],
        ..PIECE
    }
});

const STATIC_MIST_GEAR: [Effect; 5] = ranks!(R => {
    static STORMY_RESOLUTION_OUTRO: Effect = Effect {
        name: "Static Mist: Stormy Resolution (outro)",
        duration: Duration::Frames(60 * 14),
        stats: &[(BonusAtk, [10.0, 12.5, 15.0, 17.5, 20.0][R], ANY)],
        ..BUFF
    };
    Effect {
        grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&STORMY_RESOLUTION_OUTRO)], ..CHANGE }],
        ..PIECE
    }
});

const ABYSS_SURGES_GEAR: [Effect; 5] = ranks!(R => {
    static STORMY_RESOLUTION_SKILL: Effect = Effect {
        name: "Abyss Surges: Stormy Resolution (skill)",
        duration: Duration::Frames(60 * 8),
        stats: &[(DmgBonus, [10.0, 12.5, 15.0, 17.5, 20.0][R], BASIC)],
        ..BUFF
    };
    static STORMY_RESOLUTION_BASIC: Effect = Effect {
        name: "Abyss Surges: Stormy Resolution (basic)",
        duration: Duration::Frames(60 * 8),
        stats: &[(DmgBonus, [10.0, 12.5, 15.0, 17.5, 20.0][R], SKILL)],
        ..BUFF
    };
    Effect {
        after_hit: &[
            Change { when: Trigger::Type(&[SKILL]), gives: &[own(&STORMY_RESOLUTION_SKILL)], ..CHANGE },
            Change { when: Trigger::Type(&[BASIC]), gives: &[own(&STORMY_RESOLUTION_BASIC)], ..CHANGE },
        ],
        ..PIECE
    }
});

const PULSATION_BRACER_GEAR: [Effect; 5] = ranks!(R => {
    static BARRIER_BREACHER: Effect = Effect {
        name: "Pulsation Bracer: Barrier Breacher",
        max_stacks: 4,
        duration: Duration::Frames(60 * 3),
        stats: &[(DmgBonus, [6.0, 6.75, 7.5, 8.25, 9.0][R], BASIC)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Effect = Effect { duration: Duration::Frames(30), ..BUFF };
    Effect {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Enemy(&STRAIN_INTERFERED), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&BARRIER_BREACHER), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const COSMIC_RIPPLES_GEAR: [Effect; 5] = ranks!(R => {
    static STORMY_RESOLUTION: Effect = Effect {
        name: "Cosmic Ripples: Stormy Resolution",
        max_stacks: 5,
        duration: Duration::Frames(60 * 8),
        stats: &[(DmgBonus, [3.2, 4.0, 4.8, 5.6, 6.4][R], BASIC)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Effect = Effect { duration: Duration::Frames(30), ..BUFF };
    Effect {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Type(&[BASIC]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&STORMY_RESOLUTION), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const CALL_OF_THE_ABYSS_GEAR: [Effect; 5] = ranks!(R => {
    static POLE_OF_THE_CELESTIAL_DOME: Effect = Effect {
        name: "Call of the Abyss: Pole of the Celestial Dome",
        duration: Duration::Frames(60 * 15),
        stats: &[(HealingBonus, [16.0, 20.0, 24.0, 28.0, 32.0][R], ANY)],
        ..BUFF
    };
    Effect {
        grants: &[Change {
            when: Trigger::Cast(&[Cast::Liberation]),
            gives: &[own(&POLE_OF_THE_CELESTIAL_DOME)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const OCEANS_GIFT_GEAR: [Effect; 5] = ranks!(R => {
    static FISH_CATCH: Effect = Effect {
        name: "Ocean's Gift: Fish Catch",
        max_stacks: 4,
        duration: Duration::Frames(60 * 6),
        expires_by: 1,
        stats: &[(DmgBonus, [6.0, 7.0, 8.0, 9.0, 10.0][R], SPECTRO)],
        per_stack: true,
        ..BUFF
    };
    Effect { after_hit: &[Change { when: Trigger::Enemy(&FRAZZLE), gives: &[own(&FISH_CATCH)], ..CHANGE }], ..PIECE }
});

const COMET_FLARE_GEAR: [Effect; 5] = ranks!(R => {
    static LUMINOUS_PROTECTION: Effect = Effect {
        name: "Comet Flare: Luminous Protection",
        max_stacks: 3,
        duration: Duration::Frames(60 * 8),
        stats: &[(HealingBonus, [3.0, 3.75, 4.5, 5.25, 6.0][R], ANY)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Effect = Effect { duration: Duration::Frames(36), ..BUFF };
    Effect {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Type(&[BASIC, HEAVY]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&LUMINOUS_PROTECTION), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});
