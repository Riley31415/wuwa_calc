use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS, STONEWALL_BRACER_1, STONEWALL_BRACER_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{EMPYREAN_ANTHEM, HECATE, HECATE_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::THUNDERBOLT;
use crate::weapons::pistol::THE_LAST_DANCE;
use crate::weapons::standard::{CADENZA, PHASIC_HOMOGENIZER, STATIC_MIST};

const MORTEFI_ACTION: Action = Action { element: FUSION, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: 1, ..MORTEFI_ACTION };

static BA1: Action = Action {
    label: "Impromptu Show 1",
    plays: &[play(M1204, "1204001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action =
    Action { label: "Impromptu Show 2", plays: &[play(M1204, "1204002 AM_Attack02")], after: &[&BA1], ..BASIC_ATTACK };
static BA3: Action =
    Action { label: "Impromptu Show 3", plays: &[play(M1204, "1204003 AM_Attack03")], after: &[&BA2], ..BASIC_ATTACK };
static BA4: Action =
    Action { label: "Impromptu Show 4", plays: &[play(M1204, "1204004 AM_Attack04")], after: &[&BA3], ..BASIC_ATTACK };
static BA4_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA4, Input::SwapIn) };
static HA: Action = Action {
    label: "Impromptu Show",
    cast: Cast::Heavy,
    kind: HEAVY,
    plays: &[play(M1204, "1204040 AimShot_Attack_Montage 瞄准蓄力完成").later(47)],
    end_skill: Some(49),
    ..MORTEFI_ACTION
};
const MIDAIR_ATTACK: Action = Action {
    kind: BASIC,
    plays: &[play(M1204, "1204050 AM_AirAttack01_FR")],
    cast_position: Midair,
    end_skill: Some(18),
    ..BASIC_ATTACK
};
static MA1: Action = Action { label: "Impromptu Show 1", input_priority: 0, ..MIDAIR_ATTACK };
static MA1_SWAP_IN: Action = Action { cast_position: Midair, ..on_input(&MA1, Input::SwapIn) };
static MA2: Action = Action { label: "Impromptu Show 2", after: &[&MA1], ..MIDAIR_ATTACK };
static DC: Action = Action {
    label: "Impromptu Show",
    cast: Cast::DodgeCounter,
    plays: &[play(M1204, "1204006 AM_Limit_Attack")],
    ..MORTEFI_ACTION
};

static PASSIONATE_VARIATION: Action = Action {
    label: "Passionate Variation",
    cast: Cast::Skill,
    plays: &[play(M1204, "1204011 AM_Skill01")],
    gear: Gear { at_cast: &[Change { gives: &[own(&PASSIONATE_TAIL)], ..CHANGE }], ..BUFF },
    ..MORTEFI_ACTION
};
static FURY_FUGUE: Action = Action {
    label: "Fury Fugue",
    cast: Cast::Skill,
    node: Node::Forte,
    plays: &[play(M1204, "1204021 AM_Skill02")],
    input_priority: 1,
    needs: &[Need::Least(Forte1, 100.0)],
    ..MORTEFI_ACTION
};
static VIOLENT_FINALE: Action = Action {
    label: "Violent Finale",
    cast: Cast::Liberation,
    plays: &[play(M1204, "1204070 AM_Burst01")],
    casts: &[(Energy, -12500.0)],
    gear: Gear {
        at_cast: &[Change { takes: &[own(&VIBRATO)], gives: &[team(&BURNING_RHAPSODY).n(28)], ..CHANGE }],
        ..BUFF
    },
    ..MORTEFI_ACTION
};
const COORDINATED_ATTACK: Action = Action { node: Node::Liberation, subtype: COORDINATED, ..MORTEFI_ACTION };
const GIVES_VIBRATO: &[Change] = &[Change { gives: &[own(&VIBRATO)], ..CHANGE }];
const MARCATO_DEF: Action =
    Action { label: "Liberation - Marcato", end_skill: Some(0), field: true, ..COORDINATED_ATTACK };
static MARCATO: Action = Action {
    plays: &[play(M1204, "bullet 1204022004").later(19)],
    gear: Gear { at_cast: GIVES_VIBRATO, ..BUFF },
    ..MARCATO_DEF
};
static MARCATO_PAIRED: Action = Action { plays: &[play(M1204, "bullet 1204020004").later(19)], ..MARCATO_DEF };
static FUNERARY_MARCATO: Action = Action {
    label: "Liberation - Marcato (S5 Funerary Quartet)",
    plays: &[play(M1204, "bullet 1204030008").apart()],
    gear: Gear { at_hit: GIVES_VIBRATO, stats: &[(DmgBonus, -50.0, ANY)], ..BUFF },
    ..COORDINATED_ATTACK
};
static DISSONANCE: Action =
    Action { label: "Dissonance", cast: Cast::Intro, plays: &[play(M1204, "1204060 AM_SkillQte")], ..MORTEFI_ACTION };
static RAGE_TRANSPOSITION: Action = Action {
    label: "Rage Transposition",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[qte(&MORTEFI_OUTRO)], ..CHANGE }], ..BUFF },
    ..MORTEFI_ACTION
};

static PASSIONATE_TAIL: Gear = Gear {
    name: "Mortefi: Passionate Variation",
    duration: Duration::Frames(60 * 5),
    at_hit: &[Change { when: Trigger::Cast(&[Cast::Basic]), gains: &[(Forte1, 7.0)], ..CHANGE }],
    ..BUFF
};
static BURNING_RHAPSODY: Gear = Gear {
    name: "Mortefi: Burning Rhapsody",
    max_stacks: 48,
    // More than the Liberation's own 28 stacks means S4's 20 are in, and with them its 17s.
    duration: Duration::By(|_, stacks| 60 * if stacks > 28 { 17 } else { 10 }),
    on_cast: Some(|f| {
        let heavy = f.casting(Cast::Heavy);
        if !f.takes_time() || !heavy && !(f.casting(Cast::Basic) && !f.press.shots.is_empty()) {
            return;
        }
        let (mortefi, n) = (f.member_of(&MORTEFI_RESONATOR), f.team_stacks(&BURNING_RHAPSODY).min(3));
        for _ in 0..n {
            f.queue_on(mortefi, &MARCATO);
            if heavy {
                f.queue_on(mortefi, &MARCATO_PAIRED);
            }
        }
        f.remove_on(f.team(), &BURNING_RHAPSODY, n);
    }),
    ..BUFF
};

static HARMONIC_CONTROL: Gear = Gear {
    name: "Inherent: Harmonic Control",
    duration: Duration::Frames(60 * 8),
    stats: &[(DmgBonus, 25.0, ANY)],
    when: Trigger::Action(&[&FURY_FUGUE]),
    ..BUFF
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: Harmonic Control",
    grants: &[Change { when: Trigger::Action(&[&PASSIONATE_VARIATION]), gives: &[own(&HARMONIC_CONTROL)], ..CHANGE }],
    ..PIECE
};
static VIBRATO: Gear = Gear {
    name: "Inherent: Rhythmic Vibrato",
    max_stacks: 50,
    stats: &[(DmgBonus, 1.5, ANY)],
    per_stack: true,
    when: Trigger::Type(&[COORDINATED]),
    ..BUFF
};
static INHERENT_2: Gear = Gear { name: "Inherent: Rhythmic Vibrato", ..PIECE };

static MORTEFI_OUTRO: Gear = Gear {
    name: "Mortefi: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 38.0, HEAVY)],
    lost_on_swap: true,
    ..BUFF
};

static S1: Gear = Gear {
    name: "Mortefi S1: Solitary Etude",
    every_cast: Some(|f| {
        if f.casting(Cast::Skill) && f.team_stacks(&BURNING_RHAPSODY) > 0 {
            f.queue(&MARCATO);
            f.queue(&MARCATO_PAIRED);
        }
    }),
    ..PIECE
};
static S2_GAP: Gear =
    Gear { name: "Mortefi S2: Hypocritical Hymn (cooldown)", duration: Duration::Frames(60 * 20), ..BUFF };
static S2: Gear = Gear {
    name: "Mortefi S2: Hypocritical Hymn",
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Echo]), Trigger::Not(&Trigger::Held(&S2_GAP))]),
        gives: &[own(&S2_GAP)],
        gains: &[(Energy, 1000.0)],
        ..CHANGE
    }],
    ..PIECE
};
static S3: Gear = Gear { name: "Mortefi S3: Flaming Recitativo", stats: &[(CritDmg, 30.0, COORDINATED)], ..PIECE };
static S4: Gear = Gear {
    name: "Mortefi S4: Cathartic Waltz",
    grants: &[Change { when: Trigger::Action(&[&VIOLENT_FINALE]), gives: &[team(&BURNING_RHAPSODY).n(20)], ..CHANGE }],
    ..PIECE
};
static S5: Gear = Gear {
    name: "Mortefi S5: Funerary Quartet",
    at_hit: &[Change {
        when: Trigger::Action(&[&PASSIONATE_VARIATION, &FURY_FUGUE]),
        plays: &[&FUNERARY_MARCATO],
        ..CHANGE
    }],
    ..PIECE
};
static S6: Gear = Gear {
    name: "Mortefi S6: Apoplectic Instrumental",
    grants: &[Change { when: Trigger::Action(&[&VIOLENT_FINALE]), gives: &[team(&S6_TEAM_ATK)], ..CHANGE }],
    ..PIECE
};
static S6_TEAM_ATK: Gear = Gear {
    name: "Mortefi S6: Apoplectic Instrumental",
    duration: Duration::Frames(60 * 20),
    stats: &[(BonusAtk, 20.0, ANY)],
    at_end: &[Change { when: Trigger::Action(&[&DISSONANCE]), takes: &[team(&S6_TEAM_ATK)], ..CHANGE }],
    ..BUFF
};

pub static MORTEFI_RESONATOR: Resonator = Resonator {
    id: 1204,
    name: "Mortefi",
    tier: Rarity::FreeS6,
    gear: Gear { name: "Mortefi", ..PIECE },
    inherents: [&INHERENT_1, &INHERENT_2],
    actions: &[
        &BA1,
        &BA2,
        &BA3,
        &BA4,
        &BA4_SWAP_IN,
        &HA,
        &MA1,
        &MA1_SWAP_IN,
        &MA2,
        &DC,
        &PASSIONATE_VARIATION,
        &FURY_FUGUE,
        &VIOLENT_FINALE,
        &DISSONANCE,
        &RAGE_TRANSPOSITION,
    ],
    ..RESONATOR
};

pub static MORTEFI: Loadout = Loadout {
    id: 12041,
    resonator: &MORTEFI_RESONATOR,
    weapons: &[&STATIC_MIST, &CADENZA, &PHASIC_HOMOGENIZER, &THE_LAST_DANCE, &THUNDERBOLT],
    sets: &[
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&STONEWALL_BRACER_MAINSLOT, &MOONLIT_CLOUDS).requires(&[&JINGRAN_RESONATOR]),
        five(&HECATE_MAINSLOT, &EMPYREAN_ANTHEM),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Fusion3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation, Sub::Skill])
    },
    rotations: |_| {
        vec![rotation![
            DISSONANCE,
            PASSIONATE_VARIATION,
            FURY_FUGUE.commit(0),
            DODGE,
            BA1,
            BA2,
            BA3,
            BA4,
            FURY_FUGUE,
            VIOLENT_FINALE,
            HERON.insta(),
            STONEWALL_BRACER_1.insta(),
            HECATE,
            RAGE_TRANSPOSITION,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
