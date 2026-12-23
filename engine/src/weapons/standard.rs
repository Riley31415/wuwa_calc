use super::ranks;
use super::shared::{CONCERTO_ON_SKILL, gaze};
use crate::engine::prelude::*;
use crate::gear::{loaded, only, weapon};

loaded! { [Weapon]:
    VARIATION = weapon(Rarity::FreeS0, "Variation", CONCERTO_ON_SKILL);
    MARCATO = weapon(Rarity::FreeS0, "Marcato", CONCERTO_ON_SKILL);
    MARCATO_R5 = only(&MARCATO[4]);
    CADENZA = weapon(Rarity::FreeS0, "Cadenza", CONCERTO_ON_SKILL);
    OVERTURE = weapon(Rarity::FreeS0, "Overture", CONCERTO_ON_SKILL);
    DISCORD = weapon(Rarity::FreeS0, "Discord", CONCERTO_ON_SKILL);
    STATIC_MIST = weapon(Rarity::FreeS0, "Static Mist", STATIC_MIST_GEAR);
    EMERALD_OF_GENESIS = weapon(Rarity::FreeS0, "Emerald of Genesis", EMERALD_OF_GENESIS_GEAR);
    COSMIC_RIPPLES = weapon(Rarity::FreeS0, "Cosmic Ripples", COSMIC_RIPPLES_GEAR);
    ABYSS_SURGES = weapon(Rarity::FreeS0, "Abyss Surges", ABYSS_SURGES_GEAR);
    LUSTROUS_RAZOR = weapon(Rarity::FreeS0, "Lustrous Razor", LUSTROUS_RAZOR_GEAR);
    RADIANCE_CLEAVER = weapon(Rarity::FreeS0, "Radiance Cleaver", RADIANCE_CLEAVER_GEAR);
    PULSATION_BRACER = weapon(Rarity::FreeS0, "Pulsation Bracer", PULSATION_BRACER_GEAR);
    LASER_SHEARER = weapon(Rarity::FreeS0, "Laser Shearer", LASER_SHEARER_GEAR);
    WANING_REDSHIFT = weapon(Rarity::FreeS0, "Waning Redshift", gaze!("Waning Redshift"));
    ENDLESS_COLLAPSE = weapon(Rarity::FreeS0, "Endless Collapse", gaze!("Endless Collapse"));
    RELATIVISTIC_JET = weapon(Rarity::FreeS0, "Relativistic Jet", gaze!("Relativistic Jet"));
    CELESTIAL_SPIRAL = weapon(Rarity::FreeS0, "Celestial Spiral", gaze!("Celestial Spiral"));
    CALL_OF_THE_ABYSS = weapon(Rarity::FreeS0, "Call of the Abyss", CALL_OF_THE_ABYSS_GEAR);
    COMET_FLARE = weapon(Rarity::FreeS0, "Comet Flare", COMET_FLARE_GEAR);
    FUSION_ACCRETION = weapon(Rarity::FreeS0, "Fusion Accretion", gaze!("Fusion Accretion"));
    BOSON_ASTROLABE = weapon(Rarity::FreeS0, "Boson Astrolabe", BOSON_ASTROLABE_GEAR);
    PHASIC_HOMOGENIZER = weapon(Rarity::FreeS0, "Phasic Homogenizer", PHASIC_HOMOGENIZER_GEAR);
    BLOODPACTS_PLEDGE = weapon(Rarity::FreeS6, "Bloodpact's Pledge", BLOODPACTS_PLEDGE_GEAR);
    BLOODPACTS_PLEDGE_R5 = only(&BLOODPACTS_PLEDGE[4]);
    OLD_FANG = weapon(Rarity::FreeS6, "Old Fang", OLD_FANG_GEAR);
    OLD_FANG_R5 = only(&OLD_FANG[4]);
    OCEANS_GIFT = weapon(Rarity::FreeS6, "Ocean's Gift", OCEANS_GIFT_GEAR);
    OCEANS_GIFT_R5 = only(&OCEANS_GIFT[4]);
}

const BLOODPACTS_PLEDGE_GEAR: [Gear; 5] = ranks!(R => {
    static HARMONIOUS_VIBRANCY: Gear = Gear {
        name: "Bloodpact's Pledge: Harmonious Vibrancy",
        duration: Duration::Frames(60 * 6),
        stats: &[(DmgBonus, [10.0, 14.0, 18.0, 22.0, 26.0][R], SKILL)],
        ..BUFF
    };
    Gear {
        grants: &[Change { when: Trigger::Applied(&[&HEALS]), gives: &[own(&HARMONIOUS_VIBRANCY)], ..CHANGE }],
        ..PIECE
    }
});

pub static BLOODPACT_AERO_AMP: [Gear; 5] = ranks!(R => {
    Gear {
        name: "Bloodpact's Pledge: Harmonious Vibrancy",
        duration: Duration::Frames(60 * 30),
        stats: &[(Amp, [10.0, 14.0, 18.0, 22.0, 26.0][R], AERO)],
        when: Trigger::Active,
        ..BUFF
    }
});

const BOSON_ASTROLABE_GEAR: [Gear; 5] = ranks!(R => {
    static PATH_OBSERVER: Gear = Gear {
        name: "Boson Astrolabe: Path Observer",
        duration: Duration::Frames(60 * 14),
        stats: &[
            (BonusAtk, [12.0, 13.5, 15.0, 16.5, 18.0][R], ANY),
            (DmgBonus, [12.0, 13.5, 15.0, 16.5, 18.0][R], BASIC),
        ],
        ..BUFF
    };
    Gear {
        every_hit: Some(|f| {
            if f.casting(Cast::TuneBreak) {
                f.apply(&PATH_OBSERVER, 1);
            }
        }),
        ..PIECE
    }
});

const PHASIC_HOMOGENIZER_GEAR: [Gear; 5] = ranks!(R => {
    static INSIGHT_BEARER: Gear = Gear {
        name: "Phasic Homogenizer: Insight Bearer",
        duration: Duration::Frames(60 * 14),
        stats: &[(DmgBonus, [20.0, 22.5, 25.0, 27.5, 30.0][R], ANY)],
        ..BUFF
    };
    Gear {
        every_hit: Some(|f| {
            if f.casting(Cast::TuneBreak) {
                f.apply(&INSIGHT_BEARER, 1);
            }
        }),
        ..PIECE
    }
});

const OLD_FANG_GEAR: [Gear; 5] = ranks!(R => {
    static BONE_GRIP: Gear = Gear {
        name: "Old Fang: Bone Grip",
        max_stacks: 3,
        duration: Duration::Frames(60 * 30),
        stats: &[(CritDmg, [12.0, 15.0, 18.0, 21.0, 24.0][R], LIBERATION)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(30), ..BUFF };
    // region-locked: "While in the Lawless Zone, Calcharo's Crit. DMG is increased by 100%" (CN: Crit. Rate)
    // static LAWLESS_ZONE: Gear = Gear { name: "Old Fang: Lawless Zone", stats: &[(CritRate, 100.0, ANY)], ..BUFF };
    Gear {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Type(&[LIBERATION]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&BONE_GRIP), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const LUSTROUS_RAZOR_GEAR: [Gear; 5] = ranks!(R => {
    static STORMY_RESOLUTION: Gear = Gear {
        name: "Lustrous Razor: Stormy Resolution",
        max_stacks: 3,
        duration: Duration::Frames(60 * 12),
        stats: &[(DmgBonus, [7.0, 8.75, 10.5, 12.25, 14.0][R], LIBERATION)],
        per_stack: true,
        ..BUFF
    };
    Gear {
        grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&STORMY_RESOLUTION)], ..CHANGE }],
        ..PIECE
    }
});

const RADIANCE_CLEAVER_GEAR: [Gear; 5] = ranks!(R => {
    static EDGE_BREAKER: Gear = Gear {
        name: "Radiance Cleaver: Edge Breaker",
        duration: Duration::Frames(60 * 3),
        stats: &[(DmgBonus, [24.0, 27.0, 30.0, 33.0, 36.0][R], LIBERATION)],
        ..BUFF
    };
    Gear {
        after_hit: &[Change { when: Trigger::Enemy(&STRAIN_INTERFERED), gives: &[own(&EDGE_BREAKER)], ..CHANGE }],
        ..PIECE
    }
});

const EMERALD_OF_GENESIS_GEAR: [Gear; 5] = ranks!(R => {
    static STORMY_RESOLUTION: Gear = Gear {
        name: "Emerald of Genesis: Stormy Resolution",
        max_stacks: 2,
        duration: Duration::Frames(60 * 10),
        stats: &[(BonusAtk, [6.0, 7.5, 9.0, 10.5, 12.0][R], ANY)],
        per_stack: true,
        ..BUFF
    };
    Gear {
        grants: &[Change { when: Trigger::Cast(&[Cast::Skill]), gives: &[own(&STORMY_RESOLUTION)], ..CHANGE }],
        ..PIECE
    }
});

const LASER_SHEARER_GEAR: [Gear; 5] = ranks!(R => {
    static SIGNAL_CATCHER: Gear = Gear {
        name: "Laser Shearer: Signal Catcher",
        duration: Duration::Frames(60 * 3),
        stats: &[(DmgBonus, [24.0, 27.0, 30.0, 33.0, 36.0][R], SKILL)],
        ..BUFF
    };
    Gear {
        after_hit: &[Change { when: Trigger::Enemy(&STRAIN_INTERFERED), gives: &[own(&SIGNAL_CATCHER)], ..CHANGE }],
        ..PIECE
    }
});

const STATIC_MIST_GEAR: [Gear; 5] = ranks!(R => {
    static STORMY_RESOLUTION_OUTRO: Gear = Gear {
        name: "Static Mist: Stormy Resolution (outro)",
        duration: Duration::Frames(60 * 14),
        stats: &[(BonusAtk, [10.0, 12.5, 15.0, 17.5, 20.0][R], ANY)],
        ..BUFF
    };
    Gear {
        grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&STORMY_RESOLUTION_OUTRO)], ..CHANGE }],
        ..PIECE
    }
});

const ABYSS_SURGES_GEAR: [Gear; 5] = ranks!(R => {
    static STORMY_RESOLUTION_SKILL: Gear = Gear {
        name: "Abyss Surges: Stormy Resolution (skill)",
        duration: Duration::Frames(60 * 8),
        stats: &[(DmgBonus, [10.0, 12.5, 15.0, 17.5, 20.0][R], BASIC)],
        ..BUFF
    };
    static STORMY_RESOLUTION_BASIC: Gear = Gear {
        name: "Abyss Surges: Stormy Resolution (basic)",
        duration: Duration::Frames(60 * 8),
        stats: &[(DmgBonus, [10.0, 12.5, 15.0, 17.5, 20.0][R], SKILL)],
        ..BUFF
    };
    Gear {
        after_hit: &[
            Change { when: Trigger::Type(&[SKILL]), gives: &[own(&STORMY_RESOLUTION_SKILL)], ..CHANGE },
            Change { when: Trigger::Type(&[BASIC]), gives: &[own(&STORMY_RESOLUTION_BASIC)], ..CHANGE },
        ],
        ..PIECE
    }
});

const PULSATION_BRACER_GEAR: [Gear; 5] = ranks!(R => {
    static BARRIER_BREACHER: Gear = Gear {
        name: "Pulsation Bracer: Barrier Breacher",
        max_stacks: 4,
        duration: Duration::Frames(60 * 3),
        stats: &[(DmgBonus, [6.0, 6.75, 7.5, 8.25, 9.0][R], BASIC)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(30), ..BUFF };
    Gear {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Enemy(&STRAIN_INTERFERED), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&BARRIER_BREACHER), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const COSMIC_RIPPLES_GEAR: [Gear; 5] = ranks!(R => {
    static STORMY_RESOLUTION: Gear = Gear {
        name: "Cosmic Ripples: Stormy Resolution",
        max_stacks: 5,
        duration: Duration::Frames(60 * 8),
        stats: &[(DmgBonus, [3.2, 4.0, 4.8, 5.6, 6.4][R], BASIC)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(30), ..BUFF };
    Gear {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Type(&[BASIC]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&STORMY_RESOLUTION), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const CALL_OF_THE_ABYSS_GEAR: [Gear; 5] = ranks!(R => {
    static POLE_OF_THE_CELESTIAL_DOME: Gear = Gear {
        name: "Call of the Abyss: Pole of the Celestial Dome",
        duration: Duration::Frames(60 * 15),
        stats: &[(HealingBonus, [16.0, 20.0, 24.0, 28.0, 32.0][R], ANY)],
        ..BUFF
    };
    Gear {
        grants: &[Change {
            when: Trigger::Cast(&[Cast::Liberation]),
            gives: &[own(&POLE_OF_THE_CELESTIAL_DOME)],
            ..CHANGE
        }],
        ..PIECE
    }
});

const OCEANS_GIFT_GEAR: [Gear; 5] = ranks!(R => {
    static FISH_CATCH: Gear = Gear {
        name: "Ocean's Gift: Fish Catch",
        max_stacks: 4,
        duration: Duration::Frames(60 * 6),
        stats: &[(DmgBonus, [6.0, 7.0, 8.0, 9.0, 10.0][R], SPECTRO)],
        per_stack: true,
        ..BUFF
    };
    Gear { after_hit: &[Change { when: Trigger::Enemy(&FRAZZLE), gives: &[own(&FISH_CATCH)], ..CHANGE }], ..PIECE }
});

const COMET_FLARE_GEAR: [Gear; 5] = ranks!(R => {
    static LUMINOUS_PROTECTION: Gear = Gear {
        name: "Comet Flare: Luminous Protection",
        max_stacks: 3,
        duration: Duration::Frames(60 * 8),
        stats: &[(HealingBonus, [3.0, 3.75, 4.5, 5.25, 6.0][R], ANY)],
        per_stack: true,
        ..BUFF
    };
    static GAP: Gear = Gear { duration: Duration::Frames(36), ..BUFF };
    Gear {
        after_hit: &[Change {
            when: Trigger::All(&[Trigger::Type(&[BASIC, HEAVY]), Trigger::Not(&Trigger::Held(&GAP))]),
            gives: &[own(&LUMINOUS_PROTECTION), own(&GAP)],
            ..CHANGE
        }],
        ..PIECE
    }
});
