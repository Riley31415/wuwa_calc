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

const SHOREKEEPER_ACTION: Action = Action { element: SPECTRO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..SHOREKEEPER_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

const fn realm_life(seconds: i32) -> Gear {
    Gear { duration: Duration::Frames(60 * seconds), ..BUFF }
}
static REALM_LIFE: Gear = realm_life(30);
static REALM_LIFE_S1: Gear = realm_life(40);
static OUTER_REALM: Gear = Gear { name: "Shorekeeper: Outer Stellarealm", ..BUFF };
static INNER_REALM: Gear = Gear { name: "Shorekeeper: Inner Stellarealm", stats: &[(CritRate, 12.5, ANY)], ..BUFF };
static SUPERNAL_REALM: Gear =
    Gear { name: "Shorekeeper: Supernal Stellarealm", stats: &[(CritRate, 12.5, ANY), (CritDmg, 25.0, ANY)], ..BUFF };
const REALMS: [G; 3] = [&OUTER_REALM, &INNER_REALM, &SUPERNAL_REALM];
fn realm_stage(f: &Fight) -> usize {
    REALMS.iter().position(|realm| f.team_stacks(realm) > 0).map_or(0, |i| i + 1)
}
fn end_realm(f: &mut Fight) {
    for buff in [&REALM_LIFE, &REALM_LIFE_S1].into_iter().chain(REALMS).chain([&S2_TEAM]) {
        f.revoke_on(f.team(), buff);
    }
}
static REALM_HEALS: Gear = Gear {
    name: "Shorekeeper: Stellarealm (heals)",
    tick: Some(Tick {
        every: Every::Frames(60 * 3),
        fire: Fire::Now(|f| {
            if realm_stage(f) == 0 {
                f.revoke_on(f.team(), &REALM_HEALS);
            } else {
                f.do_as(f.member_of(&SHOREKEEPER_RESONATOR), heal);
            }
        }),
        owner: Some(&SHOREKEEPER_RESONATOR),
        ..TICK
    }),
    ..BUFF
};

const FLARE_STAR: Bullet =
    Bullet { commit: Some(0), mv: Some(3729.0), gives: &[(Kind::Energy, 59.0), (Kind::Concerto, 100.0)], ..BULLET };
const fn butterfly(label: &'static str, bullets: &'static [Bullet]) -> Action {
    Action { label, node: Node::Forte, kind: Some(BASIC), bullets, ..SHOREKEEPER_ACTION }
}
static BUTTERFLY: Action = butterfly("Forte - Flare Star Butterfly", &[Bullet { at: At::Frame(36), ..FLARE_STAR }]);
static CONSUMED_STARS: [Action; 5] = [
    butterfly("Forte - Flare Star Butterfly 1", &[Bullet { at: At::Frame(42), ..FLARE_STAR }]),
    butterfly("Forte - Flare Star Butterfly 2", &[Bullet { at: At::Frame(45), ..FLARE_STAR }]),
    butterfly("Forte - Flare Star Butterfly 3", &[Bullet { at: At::Frame(48), ..FLARE_STAR }]),
    butterfly("Forte - Flare Star Butterfly 4", &[Bullet { at: At::Frame(53), ..FLARE_STAR }]),
    butterfly("Forte - Flare Star Butterfly 5", &[Bullet { at: At::Frame(56), ..FLARE_STAR }]),
];

const fn collapsed_core(name: &'static str) -> Gear {
    let tick = Tick { every: Every::Frames(60 * 6), fire: Fire::Play(&BUTTERFLY), ..TICK };
    Gear { name, duration: Duration::Frames(60 * 6), tick: Some(tick), ..BUFF }
}
static CORES: [Gear; 5] = [
    collapsed_core("Collapsed Core 1"),
    collapsed_core("Collapsed Core 2"),
    collapsed_core("Collapsed Core 3"),
    collapsed_core("Collapsed Core 4"),
    collapsed_core("Collapsed Core 5"),
];
fn collapse_core(f: &mut Fight) {
    match CORES.iter().find(|core| !f.is_held(core)) {
        Some(free) => f.apply(free, 1),
        None => f.queue(&BUTTERFLY),
    }
}
const TURNS_CORES: Gear = Gear {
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
    cast_position: GROUNDED,
    input_priority: None,
    bullets: &[FIRST_COLLAPSES],
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA1, Input::SwapIn) };
static BA2: Action = Action {
    label: "Origin Calculus 2",
    plays: &[play(M1505, "1505002 AM_Attack02")],
    after: &[&BA1, &MA, &TRANSMUTATION, &CHAOS_THEORY],
    cast_position: GROUNDED,
    bullets: &[FIRST_COLLAPSES, SECOND_COLLAPSES],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Origin Calculus 3",
    plays: &[play(M1505, "1505003 AM_Attack03")],
    after: &[&BA2],
    bullets: &[FIRST_COLLAPSES, Bullet { at: At::Hit(3), gives: &[(Kind::Forte1, 1.0)], ..BULLET }],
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
    cast: Cast::DodgeCounter,
    plays: &[play(M1505, "1505012 AM_Attack02_limitdodge")],
    bullets: &[FIRST_COLLAPSES, SECOND_COLLAPSES],
    ..SHOREKEEPER_ACTION
};
const PLUNGE: Action = Action {
    cast: Cast::Basic,
    plays: &[play(M1505, "1505202 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..SHOREKEEPER_ACTION
};
const MA_DEF: Action = Action {
    label: "Origin Calculus Plunge",
    needs: &[Need::Most(Bar::Forte1, 4.0)],
    bullets: &[FIRST_COLLAPSES],
    ..PLUNGE
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };

const FULL_SEGMENTS: &[Need] = &[Need::Least(Bar::Forte1, 5.0)];
static ILLATION: Action = Action {
    label: "Illation",
    cast: Cast::Heavy,
    plays: &[play(M1505, "1505211 AM_AttackL02")],
    needs: FULL_SEGMENTS,
    node: Node::Forte,
    gear: TURNS_CORES,
    ..SHOREKEEPER_ACTION
};
const TRANSMUTATION_DEF: Action = Action {
    label: "Transmutation",
    plays: &[play(M1505, "1505212 AM_AirAttack_End midair")],
    needs: FULL_SEGMENTS,
    node: Node::Forte,
    gear: TURNS_CORES,
    ..PLUNGE
};
static TRANSMUTATION: Action = TRANSMUTATION_DEF;
static TRANSMUTATION_SWAP_IN: Action =
    Action { input: Some(Input::SwapIn), form_of: Some(&TRANSMUTATION), ..TRANSMUTATION_DEF };

const HEALS_SELF: Change = Change { gives: &[own(&HEALS)], ..CHANGE };
const HEALING: &[Bullet] = &[Bullet { at: At::Effect(Kind::Heal), at_hit: &[HEALS_SELF], ..BULLET }];
static CHAOS_THEORY: Action = Action {
    label: "Chaos Theory",
    cast: Cast::Skill,
    plays: &[play(M1505, "1505301 AM_Skill01")],
    bullets: HEALING,
    ..SHOREKEEPER_ACTION
};
static END_LOOP: Action = Action {
    label: "End Loop",
    cast: Cast::Liberation,
    plays: &[play(M1505, "1505401 AM_Burst01")],
    gear: Gear {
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
    ..SHOREKEEPER_ACTION
};

fn rover_on_team(f: &Fight) -> Option<usize> {
    f.members.iter().position(|m| m.resonator.name.ends_with(" Rover"))
}
static ENLIGHTENMENT: Action = Action {
    label: "Enlightenment",
    cast: Cast::Intro,
    kind: Some(SKILL),
    plays: &[play(M1505, "1505505 AM_SkillQte01")],
    bullets: HEALING,
    ..SHOREKEEPER_ACTION
};
static DISCERNMENT: Action = Action {
    label: "Discernment",
    cast: Cast::Intro,
    kind: Some(LIBERATION),
    scaling: Scaling::Hp,
    plays: &[play(M1505, "1505505 AM_Burst02")],
    input_priority: Some(1),
    holds: &[&SUPERNAL_REALM],
    bullets: HEALING,
    gear: Gear {
        stats: &[(CritRate, 100.0, ANY)],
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
    ..SHOREKEEPER_ACTION
};
static BINARY_BUTTERFLY: Action = Action {
    label: "Binary Butterfly",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[team(&SHOREKEEPER_OUTRO)], ..CHANGE }], ..BUFF },
    ..SHOREKEEPER_ACTION
};
static SHOREKEEPER_OUTRO: Gear =
    Gear { name: "Shorekeeper: Outro", duration: Duration::Frames(60 * 30), stats: &[(Amp, 15.0, ANY)], ..BUFF };

static INHERENT_1: Gear = Gear { name: "Inherent: Life Entwined", ..PIECE };
const SELF_GRAVITATION: Gear = Gear {
    name: "Inherent: Self Gravitation",
    stats: &[(ER, 10.0, ANY)],
    when: Trigger::If(|f| realm_stage(f) > 0),
    ..BUFF
};
static ROVER_GRAVITATION: Gear = SELF_GRAVITATION;
static INHERENT_2: Gear = Gear {
    worn: true,
    every_cast: Some(|f| {
        if realm_stage(f) > 0
            && let Some(rover) = rover_on_team(f)
        {
            f.apply_on(rover, &ROVER_GRAVITATION, 1);
        }
    }),
    ..SELF_GRAVITATION
};

static S1: Gear = Gear { name: "Shorekeeper S1: Unspoken Conjecture", ..PIECE };
static S2: Gear = Gear { name: "Shorekeeper S2: Night's Gift and Refusal", ..PIECE };
static S2_TEAM: Gear =
    Gear { name: "Shorekeeper S2: Night's Gift and Refusal", stats: &[(BonusAtk, 40.0, ANY)], ..BUFF };
static S3: Gear = Gear {
    name: "Shorekeeper S3: Infinity Awaits Me",
    at_cast: &[Change { when: Trigger::Action(&[&END_LOOP]), gains: concerto(2000.0), ..CHANGE }],
    ..PIECE
};
static S4: Gear = Gear {
    name: "Shorekeeper S4: Overflowing Quietude",
    stats: &[(HealingBonus, 70.0, ANY)],
    when: Trigger::Action(&[&CHAOS_THEORY]),
    ..PIECE
};
static S5: Gear = Gear { name: "Shorekeeper S5: Echoes in Silence", ..PIECE };
static S6: Gear = Gear {
    name: "Shorekeeper S6: To the New World",
    stats: &[(MulMv, 42.0, ANY), (CritDmg, 500.0, ANY)],
    when: Trigger::Action(&[&DISCERNMENT]),
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Shorekeeper: Talents", stats: &[(BonusHp, 11.9999997, ANY), (HealingBonus, 12.0, ANY)], ..PIECE };
pub static SHOREKEEPER_RESONATOR: Resonator = Resonator {
    id: 1505,
    name: "Shorekeeper",
    element: SPECTRO,
    weapon: WeaponType::Rectifier,
    body: Body::FemaleM,
    stats: &[(BaseHp, 16712.5, ANY), (BaseAtk, 287.5, ANY), (BaseDef, 1099.998, ANY)],
    gear: Gear {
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
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 17500.0,
    max_forte: [5.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &BA4,
        &DC,
        &MA,
        &MA_SWAP_IN,
        &CHAOS_THEORY,
        &ILLATION,
        &TRANSMUTATION,
        &TRANSMUTATION_SWAP_IN,
        &END_LOOP,
        &ENLIGHTENMENT,
        &DISCERNMENT,
        &BINARY_BUTTERFLY,
    ],
    ..RESONATOR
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
        rotation![BA1, BA2, BA3, ILLATION.commit(0), JUMP],
        echoes(),
        rotation![END_LOOP, MA.insta(), BINARY_BUTTERFLY, ENLIGHTENMENT, DISCERNMENT, BA1, BA2, CHAOS_THEORY],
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
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    min_er: 240.0,
    ..LOADOUT
};
