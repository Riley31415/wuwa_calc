use crate::buffs::B1204;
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

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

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
    plays: &[play(M1204, "1204040 AimShot_Attack_Montage 瞄准蓄力完成").later(47)],
    end_skill: Some(49),
    cast_position: Grounded,
    ..ACTION
};
const MIDAIR_ATTACK: Action = Action {
    plays: &[play(M1204, "1204050 AM_AirAttack01_FR")],
    cast_position: Midair,
    end_skill: Some(18),
    ..BASIC_ATTACK
};
static MA1: Action = Action { label: "Impromptu Show 1", input_priority: 0, ..MIDAIR_ATTACK };
static MA1_SWAP_IN: Action = Action { cast_position: Midair, ..on_input(&MA1, Input::SwapIn) };
static MA2: Action = Action { label: "Impromptu Show 2", after: &[&MA1], ..MIDAIR_ATTACK };
static DC: Action = Action { label: "Impromptu Show", plays: &[play(M1204, "1204006 AM_Limit_Attack")], ..ACTION };

static PASSIONATE_VARIATION: Action = Action {
    label: "Passionate Variation",
    plays: &[play(M1204, "1204011 AM_Skill01")],
    effect: Effect { at_cast: &[Change { gives: &[own(&PASSIONATE_TAIL)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ACTION
};
static FURY_FUGUE: Action = Action {
    label: "Fury Fugue",
    input: Input::Skill,
    node: Node::Forte,
    plays: &[play(M1204, "1204021 AM_Skill02")],
    input_priority: 1,
    needs: &[Need::Least(Forte1, 100.0)],
    cast_position: Grounded,
    ..ACTION
};
static VIOLENT_FINALE: Action = Action {
    label: "Violent Finale",
    plays: &[play(M1204, "1204070 AM_Burst01")],
    casts: &[(Energy, -12500.0)],
    effect: Effect { at_cast: &[Change { gives: &[team(&BURNING_RHAPSODY)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ACTION
};
const COORDINATED_ATTACK: Action = Action { node: Node::Liberation, ..ACTION };
const GIVES_VIBRATO: &[Change] =
    &[Change { when: Trigger::Team(&BURNING_RHAPSODY), gives: &[own(&VIBRATO)], ..CHANGE }];
const MARCATO_DEF: Action = Action {
    label: "Liberation - Marcato",
    end_skill: Some(0),
    field: true,
    effect: Effect { at_hit: GIVES_VIBRATO, ..BUFF },
    ..COORDINATED_ATTACK
};
static MARCATO: Action = Action { plays: &[play(M1204, "bullet 1204022002").apart()], ..MARCATO_DEF };
static HEAVY_MARCATO_RIGHT: Action = Action { plays: &[play(M1204, "bullet 1204030007").apart()], ..MARCATO_DEF };
static HEAVY_MARCATO_LEFT: Action = Action { plays: &[play(M1204, "bullet 1204030002").apart()], ..MARCATO_DEF };
static S1_MARCATO_RIGHT: Action = Action { plays: &[play(M1204, "bullet 1204022004").apart()], ..MARCATO_DEF };
static S1_MARCATO_LEFT: Action = Action { plays: &[play(M1204, "bullet 1204020004").apart()], ..MARCATO_DEF };
static FUNERARY_MARCATO: Action = Action {
    label: "Liberation - Marcato (S5 Funerary Quartet)",
    plays: &[play(M1204, "bullet 1204030008").apart()],
    effect: Effect { at_hit: GIVES_VIBRATO, ..BUFF },
    ..COORDINATED_ATTACK
};
const MARCATOS: Trigger = Trigger::Action(&[
    &MARCATO,
    &HEAVY_MARCATO_RIGHT,
    &HEAVY_MARCATO_LEFT,
    &S1_MARCATO_RIGHT,
    &S1_MARCATO_LEFT,
    &FUNERARY_MARCATO,
]);
static DISSONANCE: Action = Action { label: "Dissonance", plays: &[play(M1204, "1204060 AM_SkillQte")], ..ACTION };
static RAGE_TRANSPOSITION: Action = Action {
    label: "Rage Transposition",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&MORTEFI_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};

static PASSIONATE_TAIL: Effect = Effect {
    name: "Mortefi: Passionate Variation",
    rows: rows(&[buff(1204100003), buff(1204100004), buff(1204100005)]),
    duration: B1204.lasts(1204100004),
    after_hit: &[Change { when: Trigger::Cast(&[Cast::Basic]), gains: &[(Forte1, 7.0)], ..CHANGE }],
    ..BUFF
};
static MARCATO_GAP: Effect = Effect {
    rows: rows(&[buff(1204070011), buff(1204070012), buff(1204070013), buff(1204070006)]),
    duration: B1204.lasts_in_turn(&[1204070011, 1204070006]),
    ..BUFF
};
static BURNING_RHAPSODY: Effect = Effect {
    name: "Mortefi: Burning Rhapsody",
    rows: rows(&[buff(1204070000), buff(1204040002)]),
    duration: Duration::By(|f, _| {
        Time::frames(60 * if f.holds(f.member_of(&MORTEFI_RESONATOR), &S4) { 17 } else { 10 })
    }),
    on_after_hit: Some(|f| {
        let shots: &[&'static Action] = if f.is_type(HEAVY) {
            &[&HEAVY_MARCATO_RIGHT, &HEAVY_MARCATO_LEFT]
        } else if f.is_type(BASIC) {
            &[&MARCATO]
        } else {
            return;
        };
        if !f.is_active() || f.team_stacks(&MARCATO_GAP) > 0 {
            return;
        }
        let mortefi = f.member_of(&MORTEFI_RESONATOR);
        for shot in shots {
            f.queue_on(mortefi, shot);
        }
        f.apply_on(f.team(), &MARCATO_GAP, 1);
    }),
    ..BUFF
};

static HARMONIC_CONTROL: Effect =
    Effect { name: "Inherent: Harmonic Control", when: Trigger::Action(&[&FURY_FUGUE]), ..B1204.buff(1204080003) };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Harmonic Control",
    rows: rows(&[buff(1204080001)]),
    at_cast: &[Change { when: Trigger::Action(&[&PASSIONATE_VARIATION]), gives: &[own(&HARMONIC_CONTROL)], ..CHANGE }],
    ..PIECE
};
static VIBRATO: Effect = Effect {
    name: "Inherent: Rhythmic Vibrato",
    duration: Duration::By(|f, _| f.left(f.team(), &BURNING_RHAPSODY)),
    when: MARCATOS,
    ..B1204.buff(1204090002)
};
static INHERENT_2: Effect = Effect { name: "Inherent: Rhythmic Vibrato", ..PIECE };

static MORTEFI_OUTRO: Effect = Effect { name: "Mortefi: Outro", ..B1204.buff(2002200811) };

static S1_GAP: Effect = Effect { rows: rows(&[buff(1204010002)]), duration: B1204.cooldown(1204010002), ..BUFF };
static S1: Effect = Effect {
    name: "Mortefi S1: Solitary Etude",
    rows: rows(&[buff(1204010001), buff(1204010002), buff(1204010004)]),
    every_cast: Some(|f| {
        if f.casting(Cast::Skill) && f.team_stacks(&BURNING_RHAPSODY) > 0 && !f.is_held(&S1_GAP) {
            f.queue(&S1_MARCATO_RIGHT);
            f.queue(&S1_MARCATO_LEFT);
            f.apply(&S1_GAP, 1);
        }
    }),
    ..PIECE
};
static S2_GAP: Effect = Effect {
    name: "Mortefi S2: Hypocritical Hymn (cooldown)",
    rows: rows(&[buff(1204020001)]),
    duration: B1204.cooldown(1204020001),
    ..BUFF
};
static S2: Effect = Effect {
    name: "Mortefi S2: Hypocritical Hymn",
    rows: rows(&[buff(1204020001), buff(1204020002)]),
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Echo]), Trigger::Not(&Trigger::Held(&S2_GAP))]),
        gives: &[own(&S2_GAP)],
        gains: &[(Energy, 1000.0)],
        ..CHANGE
    }],
    ..PIECE
};
static S3: Effect = Effect {
    name: "Mortefi S3: Flaming Recitativo",
    rows: rows(&[buff(1204030002), buff(1204030003)]),
    stats: &[B1204.line(1204030003)],
    when: Trigger::All(&[MARCATOS, Trigger::Team(&BURNING_RHAPSODY)]),
    ..PIECE
};
static S4: Effect = Effect { name: "Mortefi S4: Cathartic Waltz", ..PIECE };
static S5: Effect = Effect {
    name: "Mortefi S5: Funerary Quartet",
    rows: rows(&[buff(1204050001), buff(1204050002)]),
    at_hit: &[Change {
        when: Trigger::Action(&[&PASSIONATE_VARIATION, &FURY_FUGUE]),
        plays: &[&FUNERARY_MARCATO],
        ..CHANGE
    }],
    stats: &[B1204.line(1204050002)],
    when: Trigger::Action(&[&FUNERARY_MARCATO]),
    ..PIECE
};
static S6: Effect = Effect {
    name: "Mortefi S6: Apoplectic Instrumental",
    rows: rows(&[buff(1204060001)]),
    at_cast: &[Change { when: Trigger::Action(&[&VIOLENT_FINALE]), gives: &[team(&S6_TEAM_ATK)], ..CHANGE }],
    ..PIECE
};
static S6_TEAM_ATK: Effect = Effect { name: "Mortefi S6: Apoplectic Instrumental", ..B1204.buff(1204060002) };

pub static MORTEFI_RESONATOR: Resonator = Resonator { tier: Rarity::FreeS6, ..resonator!(1204, "Mortefi") };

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
    ..LOADOUT
};
