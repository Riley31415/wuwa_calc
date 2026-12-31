use crate::buffs::B1410;
use crate::echoes::jinzhou::{
    FALLACY, FALLACY_MAINSLOT, HERON, HERON_MAINSLOT, MOONLIT_CLOUDS, REJUVENATING_GLOW, SIERRA_GALE,
};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{NM_KELPIE, NM_KELPIE_MAINSLOT, WINDWARD};
use crate::echoes::septimont::{COV, MYA, MYA_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::aero::cartethyia::CARTETHYIA_RESONATOR;
use crate::resonators::aero::ciaccona::CIACCONA_RESONATOR;
use crate::resonators::aero::rover_aero::ROVER_AERO_RESONATOR;
use crate::solve::loadout::{EchoSet, LOADOUT, Loadout, NO_SET, five, mixed};
use crate::weapons::battlepass::{AETHER_STRIKE, STONARD};
use crate::weapons::gauntlet::{IUNO_SIG, VERITYS_HANDLE};
use crate::weapons::standard::{ABYSS_SURGES, MARCATO, PULSATION_BRACER};

presses!(
    1410,
    tag(471629370): Need::Least(Forte1, 1.0),
    tag(19058783): Need::Least(Concerto, 10000.0),
    tag(603138836): never,
    tag(324586812): never,
);
pieces!(1410);

static LUNAR_CYCLE: Effect = Effect {
    name: "Iuno: Lunar Cycle",
    rows: rows(&[buff(1410100002)]),
    duration: B1410.lasts(1410100002),
    lost_with_it: &[&NEW_MOON],
    ..BUFF
};
static NEW_MOON: Effect = Effect {
    name: "Iuno: New Moon",
    rows: rows(&[buff(1410100004)]),
    lost_at_cast: Trigger::Action(&[&FLUX_MOONRING]),
    ..BUFF
};
static CLOSING_REFRAIN_READY: Effect = Effect {
    name: "Iuno: Closing Refrain Ready",
    rows: rows(&[buff(1410100001)]),
    duration: B1410.lasts(1410100001),
    ..BUFF
};
const OUT_OF_CYCLE: Trigger = Trigger::Not(&Trigger::Held(&LUNAR_CYCLE));
const READIES_REFRAIN: Effect =
    Effect { at_cast: &[Change { when: OUT_OF_CYCLE, gives: &[own(&CLOSING_REFRAIN_READY)], ..CHANGE }], ..BUFF };
const STARTS_CYCLE: Change = Change { takes: &[own(&CLOSING_REFRAIN_READY)], gives: &[own(&LUNAR_CYCLE)], ..CHANGE };

const fn sentience<const HIT: i32, const N: i32>() -> Bullet {
    Bullet {
        at: At::Hit(HIT),
        gives: &[(Forte1, 0.0)],
        at_hit: const { &[Change { when: Trigger::Held(&LUNAR_CYCLE), gains: const { &[(Forte1, N as f64)] }, ..CHANGE }] },
        ..BULLET
    }
}

static BA1: Action = Action { bullets: &[sentience::<1, 5>()], ..presses::BA1 };
static BA2: Action =
    Action { bullets: &[sentience::<1, 3>(), sentience::<2, 3>(), sentience::<3, 4>()], ..presses::BA2 };
static BA3: Action = Action {
    bullets: &[sentience::<1, 7>(), sentience::<2, 7>(), sentience::<3, 6>()],
    effect: READIES_REFRAIN,
    ..presses::BA3
};
static DC: Action = Action {
    ways: &[],
    casts: PAYS_NOTHING,
    bullets: &[sentience::<1, 7>(), sentience::<2, 7>(), sentience::<3, 6>()],
    ..presses::MOONBOW_DC
};
static PLUNGE: Action = Action { bullets: &[sentience::<1, 5>(), sentience::<2, 5>()], ..presses::PLUNGE };

const PAYS_NOTHING: &[(Kind, f64)] = &[(Concerto, 0.0), (Forte1, 0.0)];
const fn moonbow(of: Action) -> Action {
    Action { stamina_rate: NO_REGEN, ..of }
}
static MOONBOW1: Action = Action { casts: PAYS_NOTHING, ..moonbow(presses::MOONBOW1) };
static MOONBOW2: Action = Action { casts: PAYS_NOTHING, ..moonbow(presses::MOONBOW2) };
static MOONBOW3: Action = Action { casts: PAYS_NOTHING, ..moonbow(presses::MOONBOW3) };
static MOONBOW1_WITH_NEW_MOON: Action = moonbow(presses::MOONBOW1_WITH_NEW_MOON);
static MOONBOW2_WITH_NEW_MOON: Action = moonbow(presses::MOONBOW2_WITH_NEW_MOON);
static MOONBOW3_WITH_NEW_MOON: Action = moonbow(presses::MOONBOW3_WITH_NEW_MOON);
static MOONBOW_DC: Action = Action {
    plays: &[play(M1410, "1410500 AM_Attack02_Ex_LimitDodge")],
    holds: &[&NEW_MOON],
    input_priority: 11,
    casts: PAYS_NOTHING,
    ..moonbow(ACTION)
};
static ARC_BEYOND_THE_EDGE: Action = Action { casts: &[(Forte1, 0.0)], ..moonbow(presses::ARC_BEYOND_THE_EDGE) };
static ARC_BEYOND_THE_EDGE_WITH_NEW_MOON: Action =
    Action { casts: &[(Concerto, 1800.0)], ..moonbow(presses::ARC_BEYOND_THE_EDGE_WITH_NEW_MOON) };

static PULSE_OF_ORIGINS: Action = Action { effect: READIES_REFRAIN, ..presses::PULSE_OF_ORIGINS };
static CLOSING_REFRAIN: Action =
    Action { effect: Effect { at_cast: &[STARTS_CYCLE], ..BUFF }, ..presses::CLOSING_REFRAIN };
static BENEATH_LUNAR_TIDES: Action =
    Action { effect: Effect { at_cast: &[STARTS_CYCLE], ..BUFF }, ..presses::BENEATH_LUNAR_TIDES };
static ILLUMINATED_MANIFESTATION: Action = Action { effect: READIES_REFRAIN, ..presses::ILLUMINATED_MANIFESTATION };
static FROM_GLOOM_TO_GLEAM: Action = Action {
    name: named("From Gloom to Gleam"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    after: &[&ABSOLUTE_FULLNESS],
    ways: &[&FROM_GLOOM_TO_GLEAM_OUTSIDE_FULLNESS],
    effect: Effect {
        at_cast: &[
            Change { gives: &[qte(&IUNO_OUTRO)], ..CHANGE },
            Change { at: HANDOFF, plays: &[&FROM_GLOOM_TO_GLEAM_HIT], ..CHANGE },
        ],
        ..BUFF
    },
    ..ACTION
};
static FROM_GLOOM_TO_GLEAM_HIT: Action =
    Action { name: named("From Gloom to Gleam"), plays: &[play(M1410, "bullet 1410701004").apart()], ..ACTION };
static FROM_GLOOM_TO_GLEAM_OUTSIDE_FULLNESS: Action = Action {
    name: named("From Gloom to Gleam"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    form_of: Some(&FROM_GLOOM_TO_GLEAM),
    plays: &[play(M1410, "1410701 AM_ExitSkill")],
    effect: Effect { at_cast: &[Change { gives: &[qte(&IUNO_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};

static FLUX_MOONBOW: Action = Action {
    stamina_rate: NO_REGEN,
    effect: Effect { at_cast: &[Change { gives: &[own(&NEW_MOON)], ..CHANGE }], ..BUFF },
    ..presses::FLUX_MOONBOW
};
static FULLNESS_SPENT: Effect = Effect {
    name: "Iuno: Absolute Fullness Cooldown",
    rows: rows(&[buff(1410100014)]),
    duration: B1410.lasts(1410100014),
    ..BUFF
};
static ABSOLUTE_FULLNESS: Action = Action {
    lacks: &[&FULLNESS_SPENT],
    effect: Effect {
        at_cast: &[
            Change {
                takes: &[team(&FULL_MOON_DOMAIN)],
                gives: &[team(&FULL_MOON_DOMAIN), own(&FULLNESS_SPENT)],
                ..CHANGE
            },
            Change { takes: &[own(&LUNAR_CYCLE), own(&NEW_MOON)], ..CHANGE },
            Change { when: Trigger::Held(&S6), gives: &[own(&LUNAR_CYCLE), own(&NEW_MOON)], ..CHANGE },
        ],
        ..BUFF
    },
    ..presses::ABSOLUTE_FULLNESS
};

static BLESSING_OF_THE_WAN_LIGHT: Effect = Effect {
    name: "Iuno: Blessing of the Wan Light",
    rows: rows(&[buff(1410010101), buff(1410010321)]),
    pays: &[Pay {
        when: Trigger::All(&[Trigger::Stacks(10), Trigger::If(|f| f.stacks_on(f.member_of(&IUNO_RESONATOR), &S2) > 0)]),
        stats: &[B1410.line(1410010321)],
        by: Some(&S2),
        ..PAY
    }],
    ..B1410.buff(1410010101)
};
static FULL_MOON_DOMAIN: Effect = Effect {
    name: "Iuno: Full Moon Domain",
    rows: rows(&[buff(1410100019), buff(1410010100), buff(1410010103)]),
    duration: B1410.lasts(1410100019),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            if f.is_active() {
                f.add_stamina(2000.0);
            }
        }),
        ..B1410.ticks(1410010103)
    }),
    grants: &[Change {
        when: Trigger::Applied(&[&SHIELD]),
        gives: &[own(&BLESSING_OF_THE_WAN_LIGHT).each()],
        ..CHANGE
    }],
    ..BUFF
};
static IUNO_OUTRO: Effect = Effect { name: "Iuno: Outro", ..B1410.buff(1410100023) };

static INHERENT_1: Effect = pieces::INHERENT_1;
static INHERENT_2: Effect = Effect {
    name: "Inherent: Derivation",
    rows: rows(&[buff(1410010210), buff(1410010211)]),
    at_cast: &[Change {
        when: Trigger::Cast(&[Cast::Intro, Cast::Liberation]),
        gives: &[own(&BLESSING_OF_THE_WAN_LIGHT).n(5)],
        ..CHANGE
    }],
    ..PIECE
};

static S1_REGEN: Effect = Effect {
    name: "Iuno S1: Wax or Wane, All Gild the Bough (Energy)",
    rows: rows(&[buff(1410010314)]),
    duration: Duration::By(|f, _| f.left(f.team(), &FULL_MOON_DOMAIN)),
    tick: Some(Tick { fire: Fire::Now(|f| f.gain(&[(Energy, 100.0)])), ..B1410.ticks(1410010314) }),
    lost_on_swap: true,
    ..BUFF
};
static S1: Effect = Effect {
    name: "Iuno S1: Wax or Wane, All Gild the Bough",
    rows: rows(&[buff(1410010311), buff(1410010313)]),
    at_cast: &[
        Change {
            when: Trigger::All(&[
                Trigger::Team(&FULL_MOON_DOMAIN),
                Trigger::Not(&Trigger::Held(&S1_REGEN)),
                Trigger::If(|f| !f.triggered),
            ]),
            gives: &[own(&S1_REGEN)],
            ..CHANGE
        },
        Change { when: FULLNESS, gives: &[own(&S1_REGEN)], ..CHANGE },
    ],
    when: Trigger::Held(&LUNAR_CYCLE),
    sleeps: SLEEPLESS,
    ..B1410.buff(1410010311).worn()
};
static S2: Effect = pieces::S2;
const MOONBOWS: [&Action; 4] = [&MOONBOW1, &MOONBOW2, &MOONBOW3, &MOONBOW_DC];
static S3: Effect = Effect {
    name: "Iuno S3: I Drink Deep of Their Forgetting",
    on_cast: Some(|f| {
        if !f.runs(&ARC_BEYOND_THE_EDGE) {
            return;
        }
        if let Some(stage) = MOONBOWS.into_iter().find(|a| f.after(a)) {
            f.chain_as(stage.press());
        }
    }),
    when: Trigger::All(&[
        Trigger::Any(&[Trigger::Action(&MOONBOWS), Trigger::Action(&[&ARC_BEYOND_THE_EDGE])]),
        Trigger::Held(&NEW_MOON),
    ]),
    sleeps: SLEEPLESS,
    ..B1410.buff(1410010330).worn()
};
static S4: Effect = pieces::S4;
const FULLNESS: Trigger = Trigger::Action(&[&ABSOLUTE_FULLNESS]);
static S6: Effect = Effect {
    name: "Iuno S6: I Am the Constant in the Chaos",
    rows: rows(&[sequence(6), buff(1410010360)]),
    stats: &[(AddMv, 160000.0, ANY)],
    when: FULLNESS,
    on_cast: Some(|f| {
        if f.runs(&ABSOLUTE_FULLNESS) {
            f.reset_cooldown(&ARC_BEYOND_THE_EDGE, i32::MAX / 2);
        }
    }),
    at_cast: &[Change { when: FULLNESS, gains: &[(Forte1, 100.0)], ..CHANGE }],
    ..PIECE
};

static AIR_DASH: Action = Action { input_priority: 0, plays: &[play(M1410, "1410811 AM_Move_B_Air_EX")], ..AIR };
pub static IUNO_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Iuno",
        on_cast: Some(|f| {
            if f.runs_any(&[
                &BA1,
                &BA2,
                &BA3,
                &DC,
                &MOONBOW1,
                &MOONBOW2,
                &MOONBOW3,
                &MOONBOW_DC,
                &PULSE_OF_ORIGINS,
                &CLOSING_REFRAIN,
                &ARC_BEYOND_THE_EDGE,
                &BENEATH_LUNAR_TIDES,
                &ILLUMINATED_MANIFESTATION,
                &FLUX_MOONBOW,
                &FLUX_MOONRING,
                &ABSOLUTE_FULLNESS,
            ]) {
                gain_shield(f);
            }
        }),
        ..PIECE
    },
    ..resonator!(1410, "Iuno")
};

const MA123: Group = Group(&[&MOONBOW1, &MOONBOW2, &MOONBOW3]);
const MYA_SET: EchoSet = mixed(&MYA_MAINSLOT, [(&COV, 3), (&SIERRA_GALE, 2), NO_SET]);
const BUILD: Loadout = Loadout {
    resonator: &IUNO_RESONATOR,
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Aero3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::Liberation, Sub::AtkPct, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Liberation, Sub::AtkPct, Sub::FlatAtk, Sub::Skill, Sub::Basic])
    },
    ..LOADOUT
};
pub static IUNO: Loadout = Loadout {
    id: 14101,
    weapons: &[&IUNO_SIG, &PULSATION_BRACER, &MARCATO, &ABYSS_SURGES, &VERITYS_HANDLE, &STONARD, &AETHER_STRIKE],
    sets: &[MYA_SET, five(&HERON_MAINSLOT, &MOONLIT_CLOUDS), five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW)],
    rotations: |_| {
        vec![rotation![
            ILLUMINATED_MANIFESTATION,
            MYA,
            HERON.insta().then(DODGE),
            FALLACY,
            NM_KELPIE.insta().then(DODGE),
            BENEATH_LUNAR_TIDES,
            FLUX_MOONBOW,
            MA123,
            ARC_BEYOND_THE_EDGE.commit(0),
            DODGE,
            ARC_BEYOND_THE_EDGE,
            ABSOLUTE_FULLNESS.insta().wait_for(gone(&FULLNESS_SPENT)),
            FROM_GLOOM_TO_GLEAM,
        ]]
    },
    ..BUILD
};
pub static IUNO_MDPS: Loadout = Loadout {
    id: 14102,
    weapons: &[&IUNO_SIG, &PULSATION_BRACER, &ABYSS_SURGES, &VERITYS_HANDLE, &STONARD, &AETHER_STRIKE],
    sets: &[
        MYA_SET,
        five(&NM_KELPIE_MAINSLOT, &WINDWARD).requires(&[
            &CARTETHYIA_RESONATOR,
            &CIACCONA_RESONATOR,
            &ROVER_AERO_RESONATOR,
        ]),
    ],
    rotations: |sequence| {
        if sequence < 6 {
            return vec![rotation![
                ILLUMINATED_MANIFESTATION,
                CLOSING_REFRAIN,
                FLUX_MOONBOW,
                ARC_BEYOND_THE_EDGE.commit(0),
                DODGE,
                MA123,
                MYA,
                BENEATH_LUNAR_TIDES,
                MA123,
                ARC_BEYOND_THE_EDGE,
                MA123,
                ABSOLUTE_FULLNESS.insta().wait_for(gone(&FULLNESS_SPENT)),
                FROM_GLOOM_TO_GLEAM,
            ]];
        }
        vec![rotation![
            ILLUMINATED_MANIFESTATION,
            BENEATH_LUNAR_TIDES,
            FLUX_MOONBOW,
            ARC_BEYOND_THE_EDGE.commit(0),
            DODGE,
            MA123,
            ARC_BEYOND_THE_EDGE,
            ABSOLUTE_FULLNESS.wait_for(gone(&FULLNESS_SPENT)),
            MYA,
            ARC_BEYOND_THE_EDGE,
            MA123,
            ARC_BEYOND_THE_EDGE,
            FROM_GLOOM_TO_GLEAM,
        ]]
    },
    ..BUILD
};
