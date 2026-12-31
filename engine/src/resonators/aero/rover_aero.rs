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

presses!(
    1408,
    above(1000): never,
    tag(-1061662636): S5,
    tag(933428714): S6,
);
pieces!(1406);

const MARK: Bullet = Bullet { element: NONE, kind: NONE, ..BULLET };
const HEAL_MARK: Bullet = Bullet { at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..MARK };

static HA_AFTER_DODGE: Action = Action { input_priority: 1, form_of: Some(&HA), ..presses::HA_AFTER_DODGE };
static AWAKENING_GALE: Action = presses::AWAKENING_GALE;
static BA4_UNLESS_FULL: Action = Action {
    name: named("Wind Cutter 4 Resolver"),
    resolve: Some(|f, _| (f.forte(1) < 120.0).then_some(&BA4)),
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
    bullets: &[
        Bullet { at: At::Hit(1), ..CONVERTS_TO_EROSION },
        Bullet { at: At::Hit(2), ..CONVERTS_TO_EROSION },
        Bullet { at: At::Hit(3), ..CONVERTS_TO_EROSION },
        Bullet { at: At::Hit(4), ..CONVERTS_TO_EROSION },
    ],
    ..presses::SKYFALL_SEVERANCE
};

const OFF_FIELD_WITHOUT_S6: Trigger = Trigger::Not(&Trigger::Any(&[Trigger::Active, Trigger::Held(&S6)]));
const OFF_FIELD_WITH_S6: Trigger = Trigger::All(&[Trigger::Not(&Trigger::Active), Trigger::Held(&S6)]);
static UNBOUND_FLOW1: Action = Action {
    bullets: &[Bullet {
        at: At::Frame(67),
        at_hit: &[
            Change { when: OFF_FIELD_WITHOUT_S6, plays: &[&UNBOUND_FLOW2_SWAP], ..CHANGE },
            Change { when: OFF_FIELD_WITH_S6, plays: &[&UNBOUND_FLOW2_SWAP_WITH_S6], ..CHANGE },
        ],
        ..MARK
    }],
    ..presses::UNBOUND_FLOW1
};
static UNBOUND_FLOW1_SKILL: Action = Action { ways: &[&UNBOUND_FLOW1_WITH_S6_SKILL], ..presses::UNBOUND_FLOW1_SKILL };
static UNBOUND_FLOW1_WITH_S6_SKILL: Action = presses::UNBOUND_FLOW1_WITH_S6_SKILL;
static UNBOUND_FLOW2_SWAP: Action = form_on(&UNBOUND_FLOW2, Input::None);
static UNBOUND_FLOW2_SWAP_WITH_S6: Action = form_on(&UNBOUND_FLOW2_WITH_S6, Input::None);

static OMEGA_STORM: Action = Action { bullets: &[Bullet { at: At::Frame(151), ..HEAL_MARK }], ..presses::OMEGA_STORM };
static CLOUDBURST_DANCE1: Action = Action { bullets: &[HEAL_MARK], ..presses::CLOUDBURST_DANCE1 };
static CLOUDBURST_DANCE2: Action = Action { bullets: &[HEAL_MARK], ..presses::CLOUDBURST_DANCE2 };
static STORMS_ECHO: Action = Action {
    name: named("Storm's Echo"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    effect: Effect { at_cast: &[Change { gives: &[team(&AEOLIAN_REALM)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static TUNE_BREAK: Action = Action { timestop: Some((0, 91)), ..tune_break(90, 70, SWORD_BREAK) };

static INHERENT_2: Effect = pieces::INHERENT_2;
static AEOLIAN_REALM: Effect = Effect {
    name: "Aero Rover: Aeolian Realm",
    rows: rows(&[buff(2002203011), buff(2002203010)]),
    duration: B1406.lasts(2002203011),
    on_after_hit: Some(|f| f.raise_max(&EROSION, 3)),
    ..BUFF
};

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
static S5: Effect = pieces::S5;
static S6: Effect = pieces::S6;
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
    by_table: true,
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
            PLUNGE,
            BA4,
            FALLACY,
            BELL_BORNE_GEOCHELONE,
            HERON.insta().then(DODGE),
            FLEURDELYS,
            OMEGA_STORM,
            AWAKENING_GALE,
            CLOUDBURST_DANCE1,
            CLOUDBURST_DANCE2,
            PLUNGE,
            BA4_UNLESS_FULL,
            UNBOUND_FLOW1_SKILL.insta(),
            STORMS_ECHO,
        ]]
    },
    ..LOADOUT
};
