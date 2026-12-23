use super::ranks;
use crate::engine::prelude::*;
use crate::gear::{loaded, only, weapon, weapon_with};

loaded! { [Weapon]:
    VARIATION = weapon(Rarity::FreeS0, "Variation");
    MARCATO = weapon(Rarity::FreeS0, "Marcato");
    MARCATO_R5 = only(&MARCATO[4]);
    CADENZA = weapon(Rarity::FreeS0, "Cadenza");
    OVERTURE = weapon(Rarity::FreeS0, "Overture");
    DISCORD = weapon(Rarity::FreeS0, "Discord");
    STATIC_MIST = weapon(Rarity::FreeS0, "Static Mist");
    EMERALD_OF_GENESIS = weapon(Rarity::FreeS0, "Emerald of Genesis");
    COSMIC_RIPPLES = weapon(Rarity::FreeS0, "Cosmic Ripples");
    ABYSS_SURGES = weapon(Rarity::FreeS0, "Abyss Surges");
    LUSTROUS_RAZOR = weapon(Rarity::FreeS0, "Lustrous Razor");
    RADIANCE_CLEAVER = weapon(Rarity::FreeS0, "Radiance Cleaver");
    PULSATION_BRACER = weapon(Rarity::FreeS0, "Pulsation Bracer");
    LASER_SHEARER = weapon(Rarity::FreeS0, "Laser Shearer");
    BOSON_ASTROLABE = weapon_with(Rarity::FreeS0, "Boson Astrolabe", BOSON_ASTROLABE_GEAR);
    PHASIC_HOMOGENIZER = weapon_with(Rarity::FreeS0, "Phasic Homogenizer", PHASIC_HOMOGENIZER_GEAR);
    BLOODPACTS_PLEDGE = weapon_with(Rarity::FreeS6, "Bloodpact's Pledge", BLOODPACTS_PLEDGE_GEAR);
    BLOODPACTS_PLEDGE_R5 = only(&BLOODPACTS_PLEDGE[4]);
    OLD_FANG = weapon_with(Rarity::FreeS6, "Old Fang", OLD_FANG_GEAR);
    OLD_FANG_R5 = only(&OLD_FANG[4]);
    OCEANS_GIFT = weapon(Rarity::FreeS6, "Ocean's Gift");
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
