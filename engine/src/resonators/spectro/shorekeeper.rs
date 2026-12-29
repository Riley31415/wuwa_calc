use crate::buffs::B1505;
use crate::bullets::F1505;
use crate::echoes::jinzhou::{FALLACY, FALLACY_MAINSLOT, REJUVENATING_GLOW};
use crate::echoes::lahairoi::{SPACETREK_EXPLORER, SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE};
use crate::echoes::mainstats::Main;
use crate::echoes::mengzhou::{FORMRENDER, FORMRENDER_MAINSLOT, TINGED_YEARNING};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::electro::hsin::HSIN_RESONATOR;
use crate::resonators::electro::suoming::SUOMING_RESONATOR;
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::resonators::spectro::jinhsi::JINHSI_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::rectifier::STELLAR_SYMPHONY;
use crate::weapons::standard::VARIATION;

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static REALM_LIFE: Effect = Effect { rows: rows(&[buff(1505402004)]), duration: B1505.lasts(1505402004), ..BUFF };
static REALM_LIFE_S1: Effect = Effect { rows: rows(&[buff(1505402044)]), duration: B1505.lasts(1505402044), ..BUFF };
static OUTER_REALM: Effect = Effect { name: "Shorekeeper: Outer Stellarealm", rows: rows(&[buff(1505401001)]), ..BUFF };
static INNER_REALM: Effect = Effect {
    name: "Shorekeeper: Inner Stellarealm",
    rows: rows(&[buff(1505401002), buff(1505402120)]),
    stats: &[(CritRate, 12.5, ANY)],
    ..BUFF
};
static SUPERNAL_REALM: Effect = Effect {
    name: "Shorekeeper: Supernal Stellarealm",
    rows: rows(&[buff(1505401003), buff(1505402120), buff(1505402130)]),
    stats: &[(CritRate, 12.5, ANY), (CritDmg, 25.0, ANY)],
    ..BUFF
};
const REALMS: [E; 3] = [&OUTER_REALM, &INNER_REALM, &SUPERNAL_REALM];
fn realm_stage(f: &Fight) -> usize {
    REALMS.iter().position(|realm| f.team_stacks(realm) > 0).map_or(0, |i| i + 1)
}
fn end_realm(f: &mut Fight) {
    for buff in [&REALM_LIFE, &REALM_LIFE_S1].into_iter().chain(REALMS).chain([&S2_TEAM]) {
        f.revoke_on(f.team(), buff);
    }
}
static REALM_HEALS: Effect = Effect {
    name: "Shorekeeper: Stellarealm (heals)",
    rows: rows(&[buff(1505009005)]),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            if realm_stage(f) == 0 {
                f.revoke_on(f.team(), &REALM_HEALS);
            } else {
                f.do_as(f.member_of(&SHOREKEEPER_RESONATOR), heal);
            }
        }),
        owner: Some(&SHOREKEEPER_RESONATOR),
        ..B1505.ticks(1505009005)
    }),
    ..BUFF
};

const STAR_HIT: Hit = play(M1505, "bullet 1505009980").hits[0];
const FLARE_STAR: Bullet = Bullet { commit: Some(0), mv: Some(STAR_HIT.mv), gives: STAR_HIT.gives, ..BULLET };
const fn butterfly(label: &'static str, bullets: &'static [Bullet]) -> Action {
    Action { label, element: SPECTRO, scaling: Scaling::Atk, node: Node::Forte, kind: BASIC, bullets, ..ACTION }
}
static BUTTERFLY: Action = butterfly("Forte - Flare Star Butterfly", &[Bullet { at: At::Frame(36), ..FLARE_STAR }]);
static CONSUMED_STARS: [Action; 5] = [
    butterfly("Forte - Flare Star Butterfly 1", &[Bullet { at: At::Frame(42), ..FLARE_STAR }]),
    butterfly("Forte - Flare Star Butterfly 2", &[Bullet { at: At::Frame(45), ..FLARE_STAR }]),
    butterfly("Forte - Flare Star Butterfly 3", &[Bullet { at: At::Frame(48), ..FLARE_STAR }]),
    butterfly("Forte - Flare Star Butterfly 4", &[Bullet { at: At::Frame(53), ..FLARE_STAR }]),
    butterfly("Forte - Flare Star Butterfly 5", &[Bullet { at: At::Frame(56), ..FLARE_STAR }]),
];

const COLLAPSED_CORE: Effect = Effect {
    rows: rows(&[bullet(1505099001)]),
    duration: F1505.lasts(1505099001),
    tick: Some(Tick {
        every: Every::Frames(F1505.after(1505099001, 1505009980)),
        fire: Fire::Play(&BUTTERFLY),
        ..TICK
    }),
    ..BUFF
};
static CORES: [Effect; 5] = [
    Effect { name: "Collapsed Core 1", ..COLLAPSED_CORE },
    Effect { name: "Collapsed Core 2", ..COLLAPSED_CORE },
    Effect { name: "Collapsed Core 3", ..COLLAPSED_CORE },
    Effect { name: "Collapsed Core 4", ..COLLAPSED_CORE },
    Effect { name: "Collapsed Core 5", ..COLLAPSED_CORE },
];
fn collapse_core(f: &mut Fight) {
    match CORES.iter().find(|core| !f.is_held(core)) {
        Some(free) => f.apply(free, 1),
        None => f.queue(&BUTTERFLY),
    }
}
const TURNS_CORES: Effect = Effect {
    on_cast: Some(|f| {
        let mut stars = CONSUMED_STARS.iter();
        for core in &CORES {
            if f.is_held(core) {
                f.queue(stars.next().unwrap());
                f.revoke(core);
            }
        }
    }),
    ..BUFF
};
const COLLAPSES: Bullet = Bullet { on_hit: Some(collapse_core), ..BULLET };
const FIRST_COLLAPSES: Bullet = Bullet { at: At::Hit(1), ..COLLAPSES };
const SECOND_COLLAPSES: Bullet = Bullet { at: At::Hit(2), ..COLLAPSES };

static BA1: Action = Action {
    label: "Origin Calculus 1",
    plays: &[play(M1505, "1505001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    bullets: &[FIRST_COLLAPSES],
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA1, Input::SwapIn) };
static BA2: Action = Action {
    label: "Origin Calculus 2",
    plays: &[play(M1505, "1505002 AM_Attack02")],
    after: &[&BA1, &MA, &TRANSMUTATION, &CHAOS_THEORY],
    cast_position: Grounded,
    bullets: &[FIRST_COLLAPSES, SECOND_COLLAPSES],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Origin Calculus 3",
    plays: &[play(M1505, "1505003 AM_Attack03")],
    after: &[&BA2, &DC],
    bullets: &[FIRST_COLLAPSES],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Origin Calculus 4",
    plays: &[play(M1505, "1505004 AM_Attack04")],
    after: &[&BA3],
    bullets: &[FIRST_COLLAPSES],
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Origin Calculus",
    plays: &[play(M1505, "1505012 AM_Attack02_limitdodge")],
    bullets: &[FIRST_COLLAPSES, SECOND_COLLAPSES],
    ..ACTION
};
const PLUNGE: Action = Action {
    plays: &[play(M1505, "1505202 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..ACTION
};
static MA: Action = Action {
    label: "Origin Calculus Plunge",
    needs: &[Need::Most(Forte1, 4.0)],
    bullets: &[FIRST_COLLAPSES],
    also: &[Input::SwapIn],
    ..PLUNGE
};

const FULL_SEGMENTS: &[Need] = &[Need::Least(Forte1, 5.0)];
static ILLATION: Action = Action {
    label: "Illation",
    plays: &[play(M1505, "1505211 AM_AttackL02")],
    needs: FULL_SEGMENTS,
    node: Node::Forte,
    effect: TURNS_CORES,
    cast_position: Grounded,
    ..ACTION
};
static TRANSMUTATION: Action = Action {
    label: "Transmutation",
    plays: &[play(M1505, "1505212 AM_AirAttack_End midair")],
    needs: FULL_SEGMENTS,
    node: Node::Forte,
    effect: TURNS_CORES,
    also: &[Input::SwapIn],
    ..PLUNGE
};

const HEALS_SELF: Change = Change { gives: &[own(&HEALS)], ..CHANGE };
const HEALING: &[Bullet] = &[Bullet { at: At::Effect(Heal), at_hit: &[HEALS_SELF], ..BULLET }];
static CHAOS_THEORY: Action = Action {
    label: "Chaos Theory",
    plays: &[play(M1505, "1505301 AM_Skill01")],
    bullets: HEALING,
    cast_position: Grounded,
    ..ACTION
};
static END_LOOP: Action = Action {
    label: "End Loop",
    plays: &[play(M1505, "1505401 AM_Burst01")],
    cast_position: Grounded,
    effect: Effect {
        on_cast: Some(|f| {
            let team = f.team();
            end_realm(f);
            f.apply_on(team, if f.is_held(&S1) { &REALM_LIFE_S1 } else { &REALM_LIFE }, 1);
            f.apply_on(team, &OUTER_REALM, 1);
            if f.is_held(&S2) {
                f.apply_on(team, &S2_TEAM, 1);
            }
            f.revoke_on(team, &REALM_HEALS);
            f.apply_on(team, &REALM_HEALS, 1);
        }),
        ..BUFF
    },
    ..ACTION
};

fn rover_on_team(f: &Fight) -> Option<usize> {
    f.members.iter().position(|m| m.resonator.name.ends_with(" Rover"))
}
static ENLIGHTENMENT: Action =
    Action { label: "Enlightenment", plays: &[play(M1505, "1505505 AM_SkillQte01")], bullets: HEALING, ..ACTION };
static DISCERNMENT: Action = Action {
    label: "Discernment",
    plays: &[play(M1505, "1505505 AM_Burst02")],
    input_priority: 1,
    holds: &[&SUPERNAL_REALM],
    bullets: HEALING,
    effect: Effect {
        stats: &[B1505.line(1505402141)],
        on_cast: Some(|f| {
            if f.is_held(&S1) {
                return;
            }
            end_realm(f);
            if let Some(rover) = rover_on_team(f) {
                f.revoke_on(rover, &ROVER_GRAVITATION);
            }
        }),
        ..BUFF
    },
    ..ACTION
};
static BINARY_BUTTERFLY: Action = Action {
    label: "Binary Butterfly",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[team(&SHOREKEEPER_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static SHOREKEEPER_OUTRO: Effect = Effect { name: "Shorekeeper: Outro", ..B1505.buff(2002202312) };

static INHERENT_1: Effect = Effect { name: "Inherent: Life Entwined", ..PIECE };

const IN_REALM: Trigger = Trigger::If(|f| realm_stage(f) > 0);
static ROVER_GRAVITATION: Effect = Effect {
    name: "Inherent: Self Gravitation",
    duration: Duration::Frames(0),
    when: IN_REALM,
    ..B1505.buff(1505701003)
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Self Gravitation",
    duration: Duration::Frames(0),
    when: IN_REALM,
    every_cast: Some(|f| {
        if realm_stage(f) > 0
            && let Some(rover) = rover_on_team(f)
        {
            f.apply_on(rover, &ROVER_GRAVITATION, 1);
        }
    }),
    ..B1505.buff(1505701002).worn()
};

static S1: Effect = Effect { name: "Shorekeeper S1: Unspoken Conjecture", ..PIECE };
static S2: Effect = Effect { name: "Shorekeeper S2: Night's Gift and Refusal", ..PIECE };
static S2_TEAM: Effect = Effect { name: "Shorekeeper S2: Night's Gift and Refusal", ..B1505.buff(1505402140) };
static S3: Effect = Effect {
    name: "Shorekeeper S3: Infinity Awaits Me",
    rows: rows(&[buff(1505702004)]),
    at_cast: &[Change { when: Trigger::Action(&[&END_LOOP]), gains: &[(Concerto, 2000.0)], ..CHANGE }],
    ..PIECE
};
static S4: Effect = Effect {
    name: "Shorekeeper S4: Overflowing Quietude",
    duration: Duration::Frames(0),
    when: Trigger::Action(&[&CHAOS_THEORY]),
    ..B1505.buff(1505402143).worn()
};
static S5: Effect = Effect { name: "Shorekeeper S5: Echoes in Silence", ..PIECE };
static S6: Effect = Effect {
    name: "Shorekeeper S6: To the New World",
    rows: rows(&[sequence(6), buff(1505402142)]),
    stats: &[B1505.line(sequence(6)), B1505.line(1505402142)],
    when: Trigger::Action(&[&DISCERNMENT]),
    ..PIECE
};

pub static SHOREKEEPER_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Shorekeeper",
        at_cast: &[Change { when: Trigger::Action(&[&END_LOOP]), ..HEALS_SELF }],
        every_cast: Some(|f| {
            let (team, stage) = (f.team(), realm_stage(f));
            if stage == 0 {
                return;
            }
            if f.team_stacks(&REALM_LIFE) + f.team_stacks(&REALM_LIFE_S1) == 0 {
                end_realm(f);
            } else if f.casting(Cast::Outro) && stage < REALMS.len() {
                f.revoke_on(team, REALMS[stage - 1]);
                f.apply_on(team, REALMS[stage], 1);
            }
        }),
        ..PIECE
    },
    max_forte: Some([5.0, 0.0, 0.0]),
    ..resonator!(1505, "Shorekeeper")
};

fn visits(opener_end: Vec<Word>, intro_end: Vec<Word>) -> Vec<Word> {
    let echoes = || rotation![FALLACY, SPACETREK_EXPLORER, FORMRENDER];
    [
        rotation![SWAP_IN_OPENER, BA1, BA2, BA3, END_LOOP, CHAOS_THEORY, BA2, BA3, ILLATION.commit(0), DODGE],
        echoes(),
        opener_end,
        rotation![
            SWAP_IN,
            BA1,
            BA2,
            CHAOS_THEORY.commit(0),
            DODGE,
            BA1,
            BA2,
            BA3.no_break(),
            ILLATION.commit(0),
            DODGE
        ],
        rotation![BA1, BA2, BA3, ILLATION.commit(0), DODGE],
        echoes(),
        rotation![END_LOOP, JUMP, MA.insta(), BINARY_BUTTERFLY, ENLIGHTENMENT, DISCERNMENT, BA1, BA2, CHAOS_THEORY],
        echoes(),
        rotation![END_LOOP],
        intro_end.clone(),
        rotation![ENLIGHTENMENT.first_intro(), BA1, BA2, BA3, CHAOS_THEORY],
        echoes(),
        rotation![END_LOOP],
        intro_end,
    ]
    .concat()
}
pub static SHOREKEEPER: Loadout = Loadout {
    id: 15051,
    resonator: &SHOREKEEPER_RESONATOR,
    weapons: &[&STELLAR_SYMPHONY, &VARIATION],
    sets: &[
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
        five(&SPACETREK_EXPLORER_MAINSLOT, &STARRY_RADIANCE).requires(&[&JINGRAN_RESONATOR]),
        five(&FORMRENDER_MAINSLOT, &TINGED_YEARNING).requires(&[
            &JINHSI_RESONATOR,
            &SUOMING_RESONATOR,
            &HSIN_RESONATOR,
        ]),
        // five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &MOONLIT_CLOUDS),
        // five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
    ],
    mainstats: || vec![vec![Main::HP4, Main::ER3, Main::ER3, Main::HP1, Main::HP1]],
    substats: || substats([Sub::Er, Sub::CritDmg, Sub::CritRate, Sub::Liberation, Sub::HpPct, Sub::Heavy]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Er, Sub::Liberation, Sub::HpPct, Sub::Heavy, Sub::Basic])
    },
    rotations: |sequence| {
        let outro = || rotation![BINARY_BUTTERFLY];
        let plunge = || rotation![ILLATION.commit(0), JUMP, MA.insta(), BINARY_BUTTERFLY];
        let after_liberation = || [rotation![BA1, BA2], plunge()].concat();
        let long = visits([rotation![BA1, BA2, BA3], plunge()].concat(), after_liberation());
        if sequence < 3 {
            vec![long]
        } else {
            vec![visits(outro(), after_liberation()), visits(outro(), outro()), long]
        }
    },
    min_er: 240.0,
    ..LOADOUT
};
