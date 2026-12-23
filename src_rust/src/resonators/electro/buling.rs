use crate::echoes::jinzhou::{FALLACY, FALLACY_MAINSLOT, REJUVENATING_GLOW};
use crate::echoes::mainstats::Main;
use crate::echoes::mengzhou::{FORMRENDER, FORMRENDER_MAINSLOT, TINGED_YEARNING};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::electro::hsin::HSIN_RESONATOR;
use crate::resonators::electro::suoming::SUOMING_RESONATOR;
use crate::resonators::spectro::jinhsi::JINHSI_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::VARIATION;

const BULING_ACTION: Action = Action { element: ELECTRO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..BULING_ACTION };

static MINOR_YANG: Gear = Gear { name: "Buling: Minor Yang", ..BUFF };
static MINOR_YIN: Gear = Gear { name: "Buling: Minor Yin", ..BUFF };
static YIN_YANG_BALANCE: Gear = Gear { name: "Buling: Yin-Yang Balance", ..BUFF };

const GAINS_THUNDER: Gear = Gear { on_hit: Some(|f| gain_trigram(f, THUNDER)), ..BUFF };

static BA1: Action = Action {
    label: "Hexagram Calls, Lightning Falls 1",
    plays: &[play(M1307, "1307001 AM_Attack01")],
    cast_position: Some(Position::Grounded),
    also: &[Input::SwapIn],
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Hexagram Calls, Lightning Falls 2",
    plays: &[play(M1307, "1307002 AM_Attack02")],
    after: &[&BA1],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| gain_trigram(f, MOUNTAIN)), ..BULLET }],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Hexagram Calls, Lightning Falls 3",
    plays: &[play(M1307, "1307003 AM_Attack03")],
    after: &[&BA2],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Hexagram Calls, Lightning Falls 4",
    plays: &[play(M1307, "1307004 AM_Attack04")],
    after: &[&BA3, &IN_SHADOW_THUNDER_STIRS, &DC],
    gear: GAINS_THUNDER,
    ..BASIC_ATTACK
};
static MA: Action = Action {
    label: "Hexagram Calls, Lightning Falls Plunge",
    plays: &[play(M1307, "1307022 AM_AirSkill01_End midair")],
    cast_position: Some(Position::Midair),
    end_position: Some(Position::Grounded),
    also: &[Input::SwapIn],
    input_priority: None,
    gear: GAINS_THUNDER,
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Hexagram Calls, Lightning Falls 3",
    cast: Cast::DodgeCounter,
    plays: &[play(M1307, "1307003 AM_Attack03")],
    ..BULING_ACTION
};

static MOUNTAIN_OVER_THUNDER_READY: Gear = BUFF;
static THUNDER_OVER_MOUNTAIN_READY: Gear = BUFF;
static TWIN_MOUNTAINS_READY: Gear = BUFF;
static TWIN_THUNDERS_READY: Gear = BUFF;

const TRIGRAM_HEAVY: Action = Action {
    cast: Cast::Heavy,
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, 2.0)],
    bullets: &[Bullet { on_hit: Some(|f| bank_minor(f, &MINOR_YANG, &MINOR_YIN)), ..SPENDS_TRIGRAMS }],
    ..BULING_ACTION
};
const SPENDS_TRIGRAMS: Bullet = Bullet {
    at: At::Frame(40),
    gives: &[(Kind::Concerto, 1500.0), (Kind::Forte1, -2.0)],
    element: Some(ANY),
    kind: Some(ANY),
    ..BULLET
};
static HA_MOUNTAIN_OVER_THUNDER: Action = Action {
    label: "Mountain Over Thunder",
    plays: &[play(M1307, "1307011 AM_Attack_Hold01AB")],
    holds: &[&MOUNTAIN_OVER_THUNDER_READY],
    ..TRIGRAM_HEAVY
};
static HA_THUNDER_OVER_MOUNTAIN: Action = Action {
    label: "Thunder Over Mountain",
    plays: &[play(M1307, "1307012 AM_Attack_Hold01BA")],
    holds: &[&THUNDER_OVER_MOUNTAIN_READY],
    ..TRIGRAM_HEAVY
};
static HA_TWIN_MOUNTAINS: Action = Action {
    label: "Twin Mountains",
    kind: Some(ANY),
    plays: &[play(M1307, "1307013 AM_Attack_Hold02AA")],
    holds: &[&TWIN_MOUNTAINS_READY],
    bullets: &[Bullet {
        on_hit: Some(|f| {
            bank_minor(f, &MINOR_YIN, &MINOR_YANG);
            heal(f);
        }),
        ..SPENDS_TRIGRAMS
    }],
    ..TRIGRAM_HEAVY
};
static HA_TWIN_THUNDERS: Action = Action {
    label: "Twin Thunders",
    kind: Some(ANY),
    plays: &[play(M1307, "1307014 AM_Attack_Hold02BB")],
    holds: &[&TWIN_THUNDERS_READY],
    bullets: &[Bullet {
        on_hit: Some(|f| {
            bank_minor(f, &MINOR_YIN, &MINOR_YANG);
            heal(f);
            f.apply_on(f.team(), &TWIN_THUNDERS_HEALS, 7);
        }),
        ..SPENDS_TRIGRAMS
    }],
    ..TRIGRAM_HEAVY
};
static TWIN_THUNDERS_HEALS: Gear =
    coordinated("Buling: Twin Thunders (heals)", 7, 60, &BULING_RESONATOR, Fire::Do(heal));
static GHOST_GATE_OMEN: Action = Action {
    label: "Ghost Gate Omen",
    cast: Cast::Heavy,
    casts: &[(Kind::Stamina, -2000.0)],
    cast_priority: Some(2),
    empties: [true, false, false],
    gear: Gear { on_cast: Some(|f| set_trigrams(f, NO_TRIGRAMS)), ..BUFF },
    ..BULING_ACTION
};
static HA: Action = Action {
    label: "Heavy - Trigram",
    resolve: Some(|f, _| {
        let word = f.stacks_of(&TRIGRAMS);
        Some(match (word & 3, word >> 2 & 3) {
            (0, _) | (_, 0) => &GHOST_GATE_OMEN,
            (MOUNTAIN, MOUNTAIN) => &HA_TWIN_MOUNTAINS,
            (MOUNTAIN, _) => &HA_MOUNTAIN_OVER_THUNDER,
            (_, MOUNTAIN) => &HA_THUNDER_OVER_MOUNTAIN,
            _ => &HA_TWIN_THUNDERS,
        })
    }),
    ..ACTION
};

static IN_SHADOW_THUNDER_STIRS: Action = Action {
    label: "In Shadow Thunder Stirs",
    cast: Cast::Skill,
    plays: &[play(M1307, "1307041 AM_Skill01")],
    gear: Gear { on_cast: Some(|f| gain_trigram(f, THUNDER)), ..BUFF },
    ..BULING_ACTION
};

static LIBERATION_CD: Cooldown = Cooldown { frames: 60 * 24, ..COOLDOWN };
static HARMONY: Action = Action {
    label: "Flashing Thunder Spell - Harmony",
    cast: Cast::Liberation,
    plays: &[play(M1307, "1307051 AM_Burst01 c01fa921").first_hits(1)],
    input_priority: Some(1),
    holds: &[&YIN_YANG_BALANCE],
    shared_cooldown: Some(&LIBERATION_CD),
    bullets: &[Bullet {
        element: Some(ANY),
        kind: Some(ANY),
        on_hit: Some(|f| {
            if f.is_held(&S5) {
                inflict_flare(f, 6);
            }
        }),
        ..BULLET
    }],
    gear: Gear {
        on_cast: Some(|f| f.cancel(&[&ARRAY_PULLS])),
        at_cast: &[Change {
            takes: &[team(&PRIMORDIAL_QI), team(&YIN_AND_YANG), team(&HEAVEN_EARTH_MIND), own(&YIN_YANG_BALANCE)],
            gives: &[team(&PRIMORDIAL_QI), team(&FIVE_THUNDERS_SPELL_ARRAY)],
            plays: &[&ARRAY_PULLS],
            ..CHANGE
        }],
        ..BUFF
    },
    ..BULING_ACTION
};
static FLASHING_THUNDER_SPELL: Action = Action {
    label: "Flashing Thunder Spell",
    cast: Cast::Liberation,
    plays: &[play(M1307, "1307051 AM_Burst01")],
    shared_cooldown: Some(&LIBERATION_CD),
    ..BULING_ACTION
};
static LIB: Action = Action {
    label: "Lib",
    resolve: Some(|f, _| Some(if f.is_held(&YIN_YANG_BALANCE) { &HARMONY } else { &FLASHING_THUNDER_SPELL })),
    ..ACTION
};

const fn pull(nth: i32) -> Bullet {
    Bullet { at: At::Frame(271 + 120 * nth), mv: Some(1989.0), on_hit: Some(|f| inflict_flare(f, 2)), ..BULLET }
}
static ARRAY_PULLS: Action = Action {
    label: "Liberation - Five Thunders Spell Array",
    node: Node::Forte,
    kind: Some(LIBERATION),
    field: true,
    bullets: &[
        pull(0),
        pull(1),
        pull(2),
        pull(3),
        pull(4),
        pull(5),
        pull(6),
        pull(7),
        pull(8),
        pull(9),
        pull(10),
        Bullet {
            on_hit: Some(|f| {
                inflict_flare(f, 2);
                f.revoke_on(f.team(), &FIVE_THUNDERS_SPELL_ARRAY);
            }),
            ..pull(11)
        },
    ],
    ..BULING_ACTION
};
static FIVE_THUNDERS_SPELL_ARRAY: Gear = Gear { name: "Buling: Five Thunders Spell Array", ..BUFF };

static SUMMON_AND_SMITE: Action = Action {
    label: "Summon and Smite",
    cast: Cast::Intro,
    plays: &[play(M1307, "1307061 AM_SkillQte")],
    bullets: &[
        Bullet { at: At::Hit(1), on_hit: Some(|f| inflict_flare(f, 4)), ..BULLET },
        Bullet { element: Some(ANY), kind: Some(ANY), at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BULLET },
    ],
    ..BULING_ACTION
};
static EXORCISM_SPELL: Action = Action {
    label: "Exorcism Spell",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[team(&BULING_OUTRO), team(&EXORCISM_HEALS).n(16)], ..CHANGE }], ..BUFF },
    ..BULING_ACTION
};
static EXORCISM_HEALS: Gear = coordinated("Buling: Outro (heals)", 16, 60, &BULING_RESONATOR, Fire::Do(heal));
static BULING_OUTRO: Gear =
    Gear { name: "Buling: Outro", duration: Duration::Frames(60 * 30), stats: &[(Amp, 15.0, ANY)], ..BUFF };

fn turn_spell(f: &mut Fight, next: Option<G>) {
    if f.team_stacks(&FIVE_THUNDERS_SPELL_ARRAY) == 0 {
        f.revoke_on(f.team(), f.gear);
    } else if let Some(next) = next
        && f.press.input == Input::Intro
    {
        f.revoke_on(f.team(), f.gear);
        f.apply_on(f.team(), next, 1);
    }
}
static PRIMORDIAL_QI: Gear = Gear {
    name: "Buling: Thunder Spell - Primordial Qi",
    every_cast: Some(|f| turn_spell(f, Some(&YIN_AND_YANG))),
    ..BUFF
};
static YIN_AND_YANG: Gear = Gear {
    name: "Buling: Thunder Spell - Yin and Yang",
    every_cast: Some(|f| turn_spell(f, Some(&HEAVEN_EARTH_MIND))),
    stats: &[(DmgBonus, 10.0, SKILL)],
    when: Trigger::Active,
    ..BUFF
};
static HEAVEN_EARTH_MIND: Gear = Gear {
    name: "Buling: Thunder Spell - Heaven, Earth, Mind",
    every_cast: Some(|f| turn_spell(f, None)),
    stats: &[(DmgBonus, 25.0, SKILL)],
    when: Trigger::Active,
    pays: &[Pay {
        when: Trigger::All(&[Trigger::Active, Trigger::If(|f| f.holds(f.member_of(&BULING_RESONATOR), &S6))]),
        stats: &[(DmgBonus, 25.0, SKILL)],
        by: Some(&S6),
        ..PAY
    }],
    ..BUFF
};

const MOUNTAIN: i32 = 1;
const THUNDER: i32 = 2;
// Four 2-bit slots, oldest first, under a ninth bit that is always set: an empty store is still held.
static TRIGRAMS: Gear = Gear { name: "Buling: Trigrams", shows: Shows::Slots("-MT", 4), max_stacks: 0x1ff, ..BUFF };
const NO_TRIGRAMS: i32 = 1 << 8;

fn gain_trigram(f: &mut Fight, kind: i32) {
    let mut trigrams = f.stacks_of(&TRIGRAMS) & 0xff;
    let mut n = (0..4).find(|n| trigrams >> (2 * n) & 3 == 0).unwrap_or(4);
    if n == 4 {
        trigrams >>= 2;
        n = 3;
    } else {
        f.add_gain(&Gain { forte: [1.0, 0.0, 0.0], ..GAIN });
    }
    set_trigrams(f, NO_TRIGRAMS | trigrams | kind << (2 * n));
}
fn set_trigrams(f: &mut Fight, word: i32) {
    f.hold(&TRIGRAMS, word);
    let pairs: [(i32, G); 4] = [
        (MOUNTAIN | THUNDER << 2, &MOUNTAIN_OVER_THUNDER_READY),
        (THUNDER | MOUNTAIN << 2, &THUNDER_OVER_MOUNTAIN_READY),
        (MOUNTAIN | MOUNTAIN << 2, &TWIN_MOUNTAINS_READY),
        (THUNDER | THUNDER << 2, &TWIN_THUNDERS_READY),
    ];
    for (pair, ready) in pairs {
        f.hold(ready, i32::from(pair == word & 15));
    }
}
fn bank_minor(f: &mut Fight, minor: G, other: G) {
    set_trigrams(f, NO_TRIGRAMS | (f.stacks_of(&TRIGRAMS) & 0xff) >> 4);
    f.apply(minor, 1);
    if f.is_held(other) {
        f.revoke(&MINOR_YANG);
        f.revoke(&MINOR_YIN);
        f.apply(&YIN_YANG_BALANCE, 1);
    }
}

static INHERENT_1: Gear = Gear { name: "Inherent: Time Arrives, Evil Declines", ..PIECE };
static INHERENT_2: Gear = Gear { name: "Inherent: Earthly Immortal is Here!", ..PIECE };

static S1: Gear =
    Gear { name: "Buling S1", stats: &[(CritRate, 20.0, ANY)], when: Trigger::Action(&[&HARMONY]), ..PIECE };
static S2: Gear = Gear {
    name: "Buling S2",
    at_hit: &[Change {
        when: Trigger::All(&[
            Trigger::Any(&[
                Trigger::Bullet(&HA_MOUNTAIN_OVER_THUNDER, 0),
                Trigger::Bullet(&HA_THUNDER_OVER_MOUNTAIN, 0),
                Trigger::Bullet(&HA_TWIN_MOUNTAINS, 0),
                Trigger::Bullet(&HA_TWIN_THUNDERS, 0),
            ]),
            Trigger::Held(&YIN_YANG_BALANCE),
            Trigger::Not(&Trigger::Held(&MINOR_YANG)),
            Trigger::Not(&Trigger::Held(&MINOR_YIN)),
        ]),
        gains: energy(2500.0),
        ..CHANGE
    }],
    ..PIECE
};
static S3: Gear = Gear { name: "Buling S3", ..PIECE };
static S4: Gear = Gear { name: "Buling S4", stats: &[(HealingBonus, 20.0, ANY)], ..PIECE };
static S5: Gear = Gear { name: "Buling S5", ..PIECE };
static S6: Gear = Gear { name: "Buling S6", ..PIECE };

static TALENTS: Gear =
    Gear { name: "Buling: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (HealingBonus, 12.0, ANY)], ..PIECE };
pub static BULING_RESONATOR: Resonator = Resonator {
    id: 1307,
    name: "Buling",
    element: ELECTRO,
    weapon: WeaponType::Rectifier,
    body: Body::FemaleMS,
    tier: Rarity::FreeS6,
    stats: &[(BaseHp, 10625.0, ANY), (BaseAtk, 225.0, ANY), (BaseDef, 1258.8866, ANY)],
    gear: Gear { name: "Buling", at_start: &[Change { gives: &[own(&TRIGRAMS).n(NO_TRIGRAMS)], ..CHANGE }], ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 15000.0,
    max_forte: [4.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA3,
        &BA4,
        &MA,
        &DC,
        &HA_MOUNTAIN_OVER_THUNDER,
        &HA_THUNDER_OVER_MOUNTAIN,
        &HA_TWIN_MOUNTAINS,
        &HA_TWIN_THUNDERS,
        &GHOST_GATE_OMEN,
        &IN_SHADOW_THUNDER_STIRS,
        &HARMONY,
        &FLASHING_THUNDER_SPELL,
        &SUMMON_AND_SMITE,
        &EXORCISM_SPELL,
    ],
    ..RESONATOR
};

pub static BULING: Loadout = Loadout {
    id: 13071,
    resonator: &BULING_RESONATOR,
    weapons: &[&VARIATION],
    sets: &[
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
        five(&FORMRENDER_MAINSLOT, &TINGED_YEARNING).requires(&[
            &JINHSI_RESONATOR,
            &SUOMING_RESONATOR,
            &HSIN_RESONATOR,
        ]),
    ],
    mainstats: || vec![vec![Main::CD4, Main::ER3, Main::ER3, Main::ATK1, Main::ATK1]],
    substats: || substats([Sub::Er, Sub::CritRate, Sub::CritDmg, Sub::Liberation, Sub::AtkPct, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Er, Sub::Liberation, Sub::AtkPct, Sub::Basic, Sub::Heavy])
    },
    rotations: |_| {
        vec![rotation![
            SWAP_IN,
            BA1,
            SUMMON_AND_SMITE,
            IN_SHADOW_THUNDER_STIRS,
            BA4.commit(0),
            JUMP,
            MA,
            BA1,
            BA2,
            HA,
            HA,
            FALLACY,
            FORMRENDER,
            LIB,
            EXORCISM_SPELL,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
