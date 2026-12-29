use crate::buffs::B1406;
use crate::echoes::jinzhou::{
    BELL_BORNE_GEOCHELONE, BELL_BORNE_GEOCHELONE_MAINSLOT, FALLACY, FALLACY_MAINSLOT, HERON, HERON_MAINSLOT,
    MOONLIT_CLOUDS, REJUVENATING_GLOW,
};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{FLEURDELYS, FLEURDELYS_MAINSLOT, WINDWARD};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::FEATHER_EDGE;
use crate::weapons::standard::{BLOODPACT_AERO_AMP, BLOODPACTS_PLEDGE, BLOODPACTS_PLEDGE_R5};

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };
const MARK: Bullet = Bullet { element: NONE, kind: NONE, ..BULLET };
const HEAL_MARK: Bullet = Bullet { at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..MARK };

static BA1: Action = Action {
    name: named("Wind Cutter").stage(1),
    plays: &[play(M1408, "1408001 AM_W_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    name: named("Wind Cutter").stage(2),
    plays: &[play(M1408, "1408002 AM_W_Attack02")],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA2, Input::SwapIn) };
static HA: Action = Action {
    name: named("Wind Cutter"),
    plays: &[play(M1408, "1408101 AM_W_Attack10")],
    cast_position: Grounded,
    ..ACTION
};
static HA_AFTER_DODGE: Action = Action {
    name: named("Wind Cutter").note("After Dodge"),
    plays: &[play(M1408, "1408009 AM_W_Attack10_Child")],
    input_priority: 10,
    after_casts: &[Cast::PerfectDodge],
    form_of: Some(&HA),
    ..ACTION
};
static BA3: Action = Action {
    name: named("Wind Cutter").stage(3),
    plays: &[play(M1408, "1408003 AM_W_Attack03")],
    after: &[&BA2, &HA],
    ..BASIC_ATTACK
};
static MA: Action = Action {
    name: named("Wind Cutter Plunge"),
    plays: &[play(M1408, "1408007 AM_AirAttack_End02 midair")],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    name: named("Wind Cutter").stage(4),
    plays: &[play(M1408, "1408004 AM_W_Attack04")],
    after: &[&BA3, &MA],
    ..BASIC_ATTACK
};
static BA4_UNLESS_FULL: Action = Action {
    name: named("Wind Cutter 4 Resolver"),
    resolve: Some(|f, _| (f.forte(1) < 120.0).then_some(&BA4)),
    ..ACTION
};
static DC: Action =
    Action { name: named("Wind Cutter"), plays: &[play(M1408, "1408010 AM_W_Attack03_Child")], ..ACTION };
const RAZOR_WIND_DEF: Action = Action {
    name: named("Razor Wind"),
    in_window: true,
    cast_position: Grounded,
    end_position: Midair,
    input_priority: 1,
    ..ACTION
};
static RAZOR_WIND: Action =
    Action { plays: &[play(M1408, "1408103 AM_W_Attack04_1")], after: &[&BA3, &DC], ..RAZOR_WIND_DEF };
static RAZOR_WIND_AFTER_HEAVY: Action = Action {
    name: named("Razor Wind").note("After Heavy"),
    plays: &[play(M1408, "1408105 AM_W_Attack04_1EX2")],
    after: &[&HA],
    form_of: Some(&RAZOR_WIND),
    ..RAZOR_WIND_DEF
};

static AWAKENING_GALE: Action = Action {
    name: named("Awakening Gale"),
    plays: &[play(M1408, "1408201 AM_Skill01")],
    cast_position: Grounded,
    end_position: Midair,
    ..ACTION
};
const CONVERTS_TO_EROSION: Bullet = Bullet {
    on_hit: Some(|f| {
        let mut removed = 0;
        for status in [&FRAZZLE, &HAVOC_BANE, &BURST, &CHAFE, &FLARE] {
            removed += f.enemy_stacks(status);
            f.revoke_on(f.enemy(), status);
        }
        if removed > 0 {
            f.apply_on(f.enemy(), &EROSION, removed);
        }
    }),
    ..BULLET
};
static SKYFALL_SEVERANCE: Action = Action {
    name: named("Skyfall Severance"),
    plays: &[play(M1408, "1408204 AM_W_Attack11")],
    cast_position: Midair,
    bullets: &[
        Bullet { at: At::Hit(1), ..CONVERTS_TO_EROSION },
        Bullet { at: At::Hit(2), ..CONVERTS_TO_EROSION },
        Bullet { at: At::Hit(3), ..CONVERTS_TO_EROSION },
        Bullet { at: At::Hit(4), ..CONVERTS_TO_EROSION },
    ],
    ..ACTION
};

const FULL_WINDSTRINGS: &[Need] = &[Need::Least(Forte1, 120.0)];
static UNBOUND_FLOW1: Action = Action {
    name: named("Unbound Flow").stage(1),
    input: Input::Skill,
    node: Node::Forte,
    plays: &[play(M1408, "1408202 AM_Skill02")],
    input_priority: 1,
    cast_position: Grounded,
    needs: FULL_WINDSTRINGS,
    bullets: &[Bullet {
        at: At::Frame(67),
        at_hit: &[Change { when: Trigger::Not(&Trigger::Active), plays: &[&UNBOUND_FLOW2_SWAP], ..CHANGE }],
        ..MARK
    }],
    ..ACTION
};
static UNBOUND_FLOW1_AFTER_PLUNGE: Action = Action {
    input_priority: 2,
    after: &[&MA],
    cast_position: Grounded,
    needs: FULL_WINDSTRINGS,
    ..on_input(&UNBOUND_FLOW1, Input::Basic)
};
const UNBOUND_FLOW2_DEF: Action = Action {
    name: named("Unbound Flow").stage(2),
    node: Node::Forte,
    plays: &[play(M1408, "1408203 AM_Skill03")],
    input_priority: 2,
    after: &[&UNBOUND_FLOW1],
    ..ACTION
};
static UNBOUND_FLOW2: Action =
    Action { input: Input::Skill, cast_position: Grounded, also: &[Input::Basic], ..UNBOUND_FLOW2_DEF };
static UNBOUND_FLOW2_SWAP: Action = Action { input: Input::None, form_of: Some(&UNBOUND_FLOW2), ..UNBOUND_FLOW2_DEF };

static OMEGA_STORM: Action = Action {
    name: named("Omega Storm"),
    plays: &[play(M1408, "1408301 AM_Burst01")],
    bullets: &[Bullet { at: At::Frame(151), ..HEAL_MARK }],
    ..ACTION
};
static RELENTLESS_SQUALL: Action = Action {
    name: named("Relentless Squall"),
    plays: &[play(M1408, "1408401 AM_SkillQTE")],
    end_position: Midair,
    ..ACTION
};
const CLOUDBURST_DANCE: Action =
    Action { node: Node::Forte, cast_position: Midair, bullets: &[HEAL_MARK], ..BASIC_ATTACK };
static CLOUDBURST_DANCE1: Action = Action {
    name: named("Cloudburst Dance").stage(1),
    plays: &[play(M1408, "1408005 AM_W_Attack05")],
    after: &[&AWAKENING_GALE, &RELENTLESS_SQUALL, &RAZOR_WIND],
    ..CLOUDBURST_DANCE
};
static CLOUDBURST_DANCE2: Action = Action {
    name: named("Cloudburst Dance").stage(2),
    plays: &[play(M1408, "1408006 AM_W_Attack06")],
    input_priority: 2,
    after: &[&CLOUDBURST_DANCE1],
    ..CLOUDBURST_DANCE
};
static STORMS_ECHO: Action = Action {
    name: named("Storm's Echo"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    effect: Effect { at_cast: &[Change { gives: &[team(&AEOLIAN_REALM)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static TUNE_BREAK: Action = Action { timestop: Some((0, 91)), ..tune_break(90, 70, SWORD_BREAK) };

static SAND_IN_THE_STORM: Effect = Effect { name: "Inherent: Sand in the Storm", ..B1406.buff(1406107002) };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Sand in the Storm",
    rows: rows(&[buff(1406107001)]),
    at_cast: &[Change { when: Trigger::Action(&[&RELENTLESS_SQUALL]), gives: &[own(&SAND_IN_THE_STORM)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Effect = Effect { name: "Inherent: Boundless Winds", ..PIECE };
static AEOLIAN_REALM: Effect = Effect {
    name: "Aero Rover: Aeolian Realm",
    rows: rows(&[buff(2002203011), buff(2002203010)]),
    duration: B1406.lasts(2002203011),
    on_after_hit: Some(|f| f.raise_max(&EROSION, 3)),
    ..BUFF
};

static S1: Effect = Effect { name: "Aero Rover S1: Storm Subsides in the Void", ..PIECE };
static S2_HEALS: Effect = Effect {
    rows: rows(&[buff(1406102002)]),
    sleeps: B1406.sleeps(1406102002),
    ..coordinated(
        "Aero Rover S2: Glimmers Fade into the Dark (heals)",
        10,
        60 * 3,
        &ROVER_AERO_RESONATOR,
        Fire::Do(heal),
    )
};
static S2: Effect = Effect {
    name: "Aero Rover S2: Glimmers Fade into the Dark",
    rows: rows(&[buff(1406102001)]),
    at_cast: &[Change {
        when: Trigger::Action(UNBOUND_FLOW),
        takes: &[team(&S2_HEALS)],
        gives: &[own(&HEALS), team(&S2_HEALS).n(10)],
        ..CHANGE
    }],
    ..PIECE
};
static S3: Effect = Effect { name: "Aero Rover S3: Illusions Collapse in a Grip", ..B1406.buff(1406103001).worn() };
static S4: Effect = Effect {
    name: "Aero Rover S4: Boundaries Shatter in an Instant",
    rows: rows(&[buff(1406104001)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&CLOUDBURST_DANCE1, &CLOUDBURST_DANCE2]),
        gives: &[own(&S4_SKILL_BONUS)],
        ..CHANGE
    }],
    ..PIECE
};
static S4_SKILL_BONUS: Effect =
    Effect { name: "Aero Rover S4: Boundaries Shatter in an Instant", ..B1406.buff(1406104002) };
static S5: Effect = Effect {
    name: "Aero Rover S5: Life and Death Intertwine",
    rows: rows(&[sequence(5)]),
    stats: &[(MulMv, 20.0, ANY)],
    when: Trigger::Action(&[&OMEGA_STORM]),
    ..PIECE
};
static S6: Effect = Effect {
    name: "Aero Rover S6: All Crumble in the Wind",
    rows: rows(&[sequence(6)]),
    stats: &[(MulMv, 30.0, ANY)],
    when: Trigger::Action(UNBOUND_FLOW),
    ..PIECE
};
const UNBOUND_FLOW: &[&Action] = &[&UNBOUND_FLOW1, &UNBOUND_FLOW2];

pub static ROVER_AERO_RESONATOR: Resonator = Resonator {
    tier: Rarity::FreeS6,
    effect: Effect {
        name: "Aero Rover",
        on_cast: Some(|f| {
            if !f.runs_any(UNBOUND_FLOW) {
                return;
            }
            if let Some(rank) = BLOODPACTS_PLEDGE.iter().position(|w| f.is_held(&w.effect)) {
                let amp = &BLOODPACT_AERO_AMP[rank];
                f.as_gear(&BLOODPACTS_PLEDGE[rank].effect, |f| f.apply_on(f.team(), amp, 1));
            }
        }),
        ..PIECE
    },
    ..resonator!(1406, "Aero Rover")
};

pub static ROVER_AERO: Loadout = Loadout {
    id: 14061,
    resonator: &ROVER_AERO_RESONATOR,
    weapons: &[&BLOODPACTS_PLEDGE_R5, &FEATHER_EDGE],
    sets: &[
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
        five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &REJUVENATING_GLOW),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &MOONLIT_CLOUDS),
        five(&FLEURDELYS_MAINSLOT, &WINDWARD),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Aero3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::Skill, Sub::AtkPct, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Skill, Sub::AtkPct, Sub::FlatAtk, Sub::Liberation, Sub::Basic])
    },
    rotations: |_| {
        vec![rotation![
            SWAP_IN,
            BA2,
            AWAKENING_GALE,
            RELENTLESS_SQUALL,
            CLOUDBURST_DANCE1,
            CLOUDBURST_DANCE2,
            SKYFALL_SEVERANCE,
            MA,
            BA4,
            FALLACY,
            BELL_BORNE_GEOCHELONE,
            HERON.insta().then(DODGE),
            FLEURDELYS,
            OMEGA_STORM,
            AWAKENING_GALE,
            CLOUDBURST_DANCE1,
            CLOUDBURST_DANCE2,
            MA,
            BA4_UNLESS_FULL,
            UNBOUND_FLOW1.insta(),
            STORMS_ECHO,
        ]]
    },
    ..LOADOUT
};
