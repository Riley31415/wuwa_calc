use crate::buffs::B1410;
use crate::cooldowns::K1410;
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

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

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

static BA1: Action = Action {
    label: "Moonring 1",
    plays: &[play(M1410, "1410001 AM_Attack01")],
    bullets: &[sentience::<1, 5>()],
    cast_position: Grounded,
    lacks: &[&NEW_MOON],
    input_priority: 0,
    also: &[Input::SwapIn],
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Moonring 2",
    plays: &[play(M1410, "1410002 AM_Attack02")],
    bullets: &[sentience::<1, 3>(), sentience::<2, 3>(), sentience::<3, 4>()],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Moonring 3",
    plays: &[play(M1410, "1410003 AM_Attack03")],
    bullets: &[sentience::<1, 7>(), sentience::<2, 7>(), sentience::<3, 6>()],
    after: &[&BA2, &DC],
    effect: READIES_REFRAIN,
    ..BASIC_ATTACK
};
static MA: Action = Action {
    label: "Moonring Plunge",
    plays: &[play(M1410, "1410100 AM_AirAttack_Start"), play(M1410, "1410100 AM_AirAttack_End midair")],
    cast_position: Midair,
    lacks: &[&NEW_MOON],
    end_position: Grounded,
    input_priority: 0,
    bullets: &[sentience::<1, 5>(), sentience::<2, 5>()],
    also: &[Input::SwapIn],
    ..BASIC_ATTACK
};
const PAYS_NOTHING: &[(Kind, f64)] = &[(Concerto, 0.0), (Forte1, 0.0)];
static DC: Action = Action {
    label: "Moonring",
    plays: &[play(M1410, "1410500 AM_Attack02_LimitDodge")],
    casts: PAYS_NOTHING,
    bullets: &[sentience::<1, 7>(), sentience::<2, 7>(), sentience::<3, 6>()],
    ..ACTION
};

const MOONBOW: Action = Action {
    holds: &[&NEW_MOON],
    stamina_rate: NO_REGEN,
    needs: &[Need::Most(Forte1, 0.0)],
    casts: PAYS_NOTHING,
    ..BASIC_ATTACK
};
static MA1: Action = Action {
    label: "Moonbow 1",
    plays: &[play(M1410, "1410101 AM_Attack01_Ex")],
    input_priority: 0,
    also: &[Input::SwapIn],
    ..MOONBOW
};
static MA2: Action =
    Action { label: "Moonbow 2", plays: &[play(M1410, "1410102 AM_Attack02_Ex")], after: &[&MA1, &FMA1], ..MOONBOW };
static MA3: Action = Action {
    label: "Moonbow 3",
    plays: &[play(M1410, "1410103 AM_Attack03_Ex")],
    after: &[&MA2, &FMA2, &MDC],
    ..MOONBOW
};
static MDC: Action = Action {
    label: "Moonbow",
    plays: &[play(M1410, "1410500 AM_Attack02_Ex_LimitDodge")],
    input_priority: 11,
    needs: &[],
    ..MOONBOW
};
const ENHANCED_MOONBOW: Action =
    Action { node: Node::Forte, needs: &[Need::Least(Forte1, 1.0)], casts: &[], ..MOONBOW };
static FMA1: Action = Action {
    label: "Enhanced Moonbow 1",
    plays: &[play(M1410, "1410101 AM_Attack01_Ex 2ae167bf")],
    input_priority: 0,
    also: &[Input::SwapIn],
    ..ENHANCED_MOONBOW
};
static FMA2: Action = Action {
    label: "Enhanced Moonbow 2",
    plays: &[play(M1410, "1410102 AM_Attack02_Ex 2ae167bf")],
    after: &[&FMA1, &MA1],
    ..ENHANCED_MOONBOW
};
static FMA3: Action = Action {
    label: "Enhanced Moonbow 3",
    plays: &[play(M1410, "1410103 AM_Attack03_Ex 2ae167bf")],
    after: &[&FMA2, &MA2, &MDC],
    ..ENHANCED_MOONBOW
};

static PULSE_OF_ORIGINS: Action = Action {
    label: "Pulse of Origins",
    plays: &[play(M1410, "1410201 AM_Skill01")],
    effect: READIES_REFRAIN,
    cast_position: Grounded,
    lacks: &[&LUNAR_CYCLE],
    ..ACTION
};
static CLOSING_REFRAIN: Action = Action {
    label: "Closing Refrain",
    plays: &[play(M1410, "1410202 AM_Skill02")],
    input_priority: 1,
    cast_position: Grounded,
    holds: &[&CLOSING_REFRAIN_READY],
    effect: Effect { at_cast: &[STARTS_CYCLE], ..BUFF },
    ..ACTION
};
static CLOSING_REFRAIN_IN_CYCLE: Action = Action {
    label: "Closing Refrain (Lunar Cycle)",
    plays: &[play(M1410, "1410203 AM_Skill02")],
    cast_position: Grounded,
    holds: &[&LUNAR_CYCLE],
    lacks: &[&NEW_MOON],
    form_of: Some(&CLOSING_REFRAIN),
    ..ACTION
};
static ARC_COOLDOWN: Cooldown = K1410.cooldown(1410204);
static ARC_BEYOND_THE_EDGE: Action = Action {
    label: "Arc Beyond the Edge",
    plays: &[play(M1410, "1410204 AM_Skill03")],
    input_priority: 2,
    shared_cooldown: Some(&ARC_COOLDOWN),
    casts: &[(Forte1, 0.0)],
    ..MOONBOW
};
static ENHANCED_ARC: Action = Action {
    label: "Enhanced Arc Beyond the Edge",
    plays: &[play(M1410, "1410204 AM_Skill03 2ae167bf")],
    input_priority: 2,
    shared_cooldown: Some(&ARC_COOLDOWN),
    casts: &[(Concerto, 1800.0)],
    ..ENHANCED_MOONBOW
};

static BENEATH_LUNAR_TIDES: Action = Action {
    label: "Beneath Lunar Tides",
    plays: &[play(M1410, "1410300 AM_Burst01")],
    effect: Effect { at_cast: &[STARTS_CYCLE], ..BUFF },
    ..ACTION
};
static ILLUMINATED_MANIFESTATION: Action = Action {
    label: "Illuminated Manifestation",
    plays: &[play(M1410, "1410600 AM_SkillQte")],
    effect: READIES_REFRAIN,
    ..ACTION
};
static FROM_GLOOM_TO_GLEAM: Action = Action {
    label: "From Gloom to Gleam",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    plays: &[play(M1410, "bullet 1410701004").apart()],
    effect: Effect { at_cast: &[Change { gives: &[qte(&IUNO_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};

const FLUX: Action = Action { node: Node::Forte, ..ACTION };
static FLUX_MOONBOW: Action = Action {
    label: "Flux: Moonbow",
    plays: &[play(M1410, "1410004 AM_Attack04_Ex")],
    holds: &[&LUNAR_CYCLE],
    stamina_rate: NO_REGEN,
    end_position: Midair,
    effect: Effect { at_cast: &[Change { gives: &[own(&NEW_MOON)], ..CHANGE }], ..BUFF },
    ..FLUX
};
static FLUX_MOONRING: Action = Action {
    label: "Flux: Moonring",
    plays: &[play(M1410, "1410005 AM_Attack04")],
    input_priority: 1,
    holds: &[&NEW_MOON],
    ..FLUX
};
static ABSOLUTE_FULLNESS: Action = Action {
    label: "Absolute Fullness",
    input: Input::BasicHold,
    node: Node::Forte,
    plays: &[play(M1410, "1410205 AM_Skill04")],
    cooldown: Some(B1410.time(1410100014)),
    input_priority: 2,
    needs: &[Need::Least(Concerto, 10000.0)],
    effect: Effect {
        at_cast: &[
            Change { takes: &[team(&FULL_MOON_DOMAIN)], gives: &[team(&FULL_MOON_DOMAIN)], ..CHANGE },
            Change { takes: &[own(&LUNAR_CYCLE), own(&NEW_MOON)], ..CHANGE },
            Change { when: Trigger::Held(&S6), gives: &[own(&LUNAR_CYCLE), own(&NEW_MOON)], ..CHANGE },
        ],
        ..BUFF
    },
    ..ACTION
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

static INHERENT_1: Effect = Effect { name: "Inherent: Waxing Ascent", ..PIECE };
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
            when: Trigger::All(&[Trigger::Team(&FULL_MOON_DOMAIN), Trigger::Not(&Trigger::Held(&S1_REGEN))]),
            gives: &[own(&S1_REGEN)],
            ..CHANGE
        },
        Change { when: FULLNESS, gives: &[own(&S1_REGEN)], ..CHANGE },
    ],
    when: Trigger::Held(&LUNAR_CYCLE),
    ..B1410.buff(1410010311).worn()
};
static S2: Effect =
    Effect { name: "Iuno S2: Day or Night, Let This Be Eternal", rows: rows(&[buff(1410010320)]), ..PIECE };
const MOONBOWS: [&Action; 7] = [&MA1, &MA2, &MA3, &MDC, &FMA1, &FMA2, &FMA3];
const ARCS: &[&Action] = &[&ARC_BEYOND_THE_EDGE, &ENHANCED_ARC];
static S3: Effect = Effect {
    name: "Iuno S3: I Drink Deep of Their Forgetting",
    on_cast: Some(|f| {
        if !f.runs_any(ARCS) {
            return;
        }
        if let Some(stage) = MOONBOWS.into_iter().find(|a| f.after(a)) {
            f.chain_as(stage.press());
        }
    }),
    when: Trigger::All(&[Trigger::Any(&[Trigger::Action(&MOONBOWS), Trigger::Action(ARCS)]), Trigger::Held(&NEW_MOON)]),
    ..B1410.buff(1410010330).worn()
};
static S4: Effect = Effect { name: "Iuno S4: Rainy Season Dwell in My Eyes", ..PIECE };
static S5: Effect = Effect { name: "Iuno S5: A Thousand Futile Glimpses", ..B1410.buff(1410010350).worn() };
const FULLNESS: Trigger = Trigger::Action(&[&ABSOLUTE_FULLNESS]);
static S6: Effect = Effect {
    name: "Iuno S6: I Am the Constant in the Chaos",
    rows: rows(&[sequence(6), buff(1410010360)]),
    stats: &[(AddMv, 160000.0, ANY)],
    when: FULLNESS,
    on_cast: Some(|f| {
        if f.runs(&ABSOLUTE_FULLNESS) {
            f.reset_cooldown(&ENHANCED_ARC, i32::MAX / 2);
        }
    }),
    at_cast: &[Change { when: FULLNESS, gains: &[(Forte1, 100.0)], ..CHANGE }],
    ..PIECE
};

pub static IUNO_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Iuno",
        on_cast: Some(|f| {
            if f.runs_any(&[
                &BA1,
                &BA2,
                &BA3,
                &DC,
                &MA1,
                &MA2,
                &MA3,
                &MDC,
                &PULSE_OF_ORIGINS,
                &CLOSING_REFRAIN,
                &ARC_BEYOND_THE_EDGE,
                &BENEATH_LUNAR_TIDES,
                &ILLUMINATED_MANIFESTATION,
                &FLUX_MOONBOW,
                &FLUX_MOONRING,
                &FMA1,
                &FMA2,
                &FMA3,
                &ENHANCED_ARC,
                &ABSOLUTE_FULLNESS,
            ]) {
                gain_shield(f);
            }
        }),
        ..PIECE
    },
    ..resonator!(1410, "Iuno")
};

const MA123: Group = Group(&[&MA1, &MA2, &MA3]);
const FMA123: Group = Group(&[&FMA1, &FMA2, &FMA3]);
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
            FMA123,
            ENHANCED_ARC.commit(0),
            DODGE,
            ENHANCED_ARC,
            ABSOLUTE_FULLNESS.insta(),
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
                ENHANCED_ARC.commit(0),
                DODGE,
                FMA123,
                MYA,
                BENEATH_LUNAR_TIDES,
                FMA123,
                ENHANCED_ARC,
                MA123,
                ABSOLUTE_FULLNESS.insta(),
                FROM_GLOOM_TO_GLEAM,
            ]];
        }
        vec![rotation![
            ILLUMINATED_MANIFESTATION,
            BENEATH_LUNAR_TIDES,
            FLUX_MOONBOW,
            ENHANCED_ARC.commit(0),
            DODGE,
            FMA123,
            ENHANCED_ARC,
            ABSOLUTE_FULLNESS,
            MYA,
            ENHANCED_ARC,
            FMA123,
            ENHANCED_ARC,
            FROM_GLOOM_TO_GLEAM,
        ]]
    },
    ..BUILD
};
