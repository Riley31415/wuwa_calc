use crate::buffs;
use crate::buffs::B1213;
use crate::echoes::jinzhou::{
    HERON, HERON_MAINSLOT, MOLTEN_RIFT, MOONLIT_CLOUDS, NM_INFERNO_RIDER_MAINSLOT, STONEWALL_BRACER_1,
    STONEWALL_BRACER_MAINSLOT,
};
use crate::echoes::lahairoi::*;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::aero::qingxiao::QINGXIAO_RESONATOR;
use crate::resonators::fusion::aemeath::AEMEATH_RESONATOR;
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::resonators::shared::{NOT_CUT, PLAYS_ANOTHER, notify};
use crate::resonators::spectro::luuk::LUUK_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{AUGMENT, RADIANT_DAWN};
use crate::weapons::rectifier::{NIGHTMARES_DESIRE, STRINGMASTER, WHISPERS_OF_SIRENS};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES};

presses!(
    1213,
    tag(434985288): [Need::Least(Forte2, 100.0), !ECLIPSE_SPENT],
    tag(-1319061446): [Need::Least(Forte2, 100.0), ECLIPSE_SPENT],
    tag(-1003964011): Need::Least(Forte1, 100.0),
    tag(526680885): own,
    tag(-1922072519): own,
);
pieces!(1213);

static ECLIPSE_PHANTOM: Effect = Effect { name: "Anna: Eclipse Phantom", rows: rows(&[buff(1213201001)]), ..BUFF };
static BUD: Effect = Effect { name: "Anna: Bud of Desire", rows: rows(&[buff(1213201003)]), ..BUFF };
static BLOODTHIRST: Effect =
    Effect { name: "Anna: Bloodthirst", rows: rows(&[buff(1213602000)]), max_stacks: 100, ..BUFF };

static BA3: Action =
    Action { effect: Effect { at_cast: &[Change { gives: &[own(&BUD)], ..CHANGE }], ..BUFF }, ..presses::BA3 };
static EFFLORESCENT: Action =
    Action { effect: Effect { at_cast: &[Change { takes: &[own(&BUD)], ..CHANGE }], ..BUFF }, ..presses::EFFLORESCENT };
static EFFLORESCENT_LIBERATION: Action = Action {
    name: noted("Liberation"),
    effect: Effect { at_cast: &[Change { takes: &[own(&ECLIPSE_PHANTOM)], ..CHANGE }], ..BUFF },
    ..presses::EFFLORESCENT_1213191
};
static ROSETTE_VORACITY: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&BUD)], ..CHANGE }], ..BUFF },
    ..presses::ROSETTE_VORACITY
};

// `n` is what a hit devours while Gluttony lasts; the data's own Blood Frenzy is what it gives without.
fn devour(f: &mut Fight, n: f64, own: f64) {
    if f.forte(1) > 0.0 {
        f.gain(&[(Forte1, -n), (Forte2, n - own)]);
    }
}
const fn devours<const N: i32>(hit: i32) -> Bullet {
    let on_hit: Hook = |f| {
        let own = f.hit().map_or(0.0, |hit| hit.gives[Forte2]);
        devour(f, N as f64, own);
    };
    Bullet { at: At::Hit(hit), on_hit: Some(on_hit), ..BULLET }
}

static OVERTURE_OPEN: Effect =
    Effect { rows: rows(&[tag(526680885)]), duration: Duration::Frames(70), lost_at_cast: PLAYS_ANOTHER, ..BUFF };
static FINALE_OPEN: Effect =
    Effect { rows: rows(&[tag(-1922072519)]), duration: Duration::Frames(81), lost_at_cast: PLAYS_ANOTHER, ..BUFF };
const OPENS_OVERTURE: Bullet =
    Bullet { at_hit: &[Change { when: NOT_CUT, gives: &[own(&OVERTURE_OPEN)], ..CHANGE }], ..notify(64) };
const OPENS_FINALE: Bullet =
    Bullet { at_hit: &[Change { when: NOT_CUT, gives: &[own(&FINALE_OPEN)], ..CHANGE }], ..notify(57) };

static ECLIPSE_PHANTOM_DC: Action = Action {
    bullets: &[devours::<3>(1), devours::<3>(2), devours::<2>(3), devours::<2>(4), OPENS_OVERTURE],
    ..presses::ECLIPSE_PHANTOM_DC
};
static THORNCAGE: Action = Action {
    effect: Effect { on_cast: Some(|f| devour(f, 30.0, f.press.gives[Forte2])), ..BUFF },
    ..presses::THORNCAGE
};
static CRESCENT_MOON_WALTZ1: Action = Action { bullets: &[devours::<5>(1)], ..presses::CRESCENT_MOON_WALTZ1 };
static CRESCENT_MOON_WALTZ2: Action = Action {
    bullets: &[devours::<3>(1), devours::<3>(2), devours::<2>(3), devours::<2>(4), OPENS_OVERTURE],
    ..presses::CRESCENT_MOON_WALTZ2
};

// A tap that comes in time after Waltz 2 and 3 gives Overture and Finale: a hold stands for any other.
const IN_TIME: Action = Action { input_priority: 6, ..ACTION };
static OVERTURE: Action = Action {
    plays: &[play(M1213, "1213103 AM_AttackAlter03")],
    after: &[&CRESCENT_MOON_WALTZ2, &ECLIPSE_PHANTOM_DC],
    holds: &[&ECLIPSE_PHANTOM, &OVERTURE_OPEN],
    ..IN_TIME
};
static FINALE: Action = Action {
    plays: &[play(M1213, "1213106 AM_AttackAlter05_EX")],
    after: &[&CRESCENT_MOON_WALTZ3],
    holds: &[&ECLIPSE_PHANTOM, &FINALE_OPEN],
    bullets: &[devours::<14>(1), devours::<14>(2), devours::<16>(3)],
    ..IN_TIME
};
static CRESCENT_MOON_WALTZ3: Action = Action {
    input: Input::BasicHold,
    bullets: &[devours::<2>(1), devours::<2>(2), devours::<2>(3), devours::<2>(4), devours::<12>(5), OPENS_FINALE],
    ..presses::CRESCENT_MOON_WALTZ3
};
static CRESCENT_MOON_WALTZ3_AFTER_OVERTURE: Action =
    Action { after: &[&OVERTURE], holds: &[&ECLIPSE_PHANTOM], ..on_input(&CRESCENT_MOON_WALTZ3, Input::Basic) };
static CRESCENT_MOON_WALTZ4: Action = Action {
    input: Input::BasicHold,
    bullets: &[devours::<4>(1), devours::<4>(2), devours::<4>(3), devours::<4>(4), devours::<28>(5)],
    effect: Effect {
        on_cast: Some(|f| {
            let n = f.stacks_of(&BLOODTHIRST).min(40);
            if n > 0 {
                f.remove(&BLOODTHIRST, n);
                f.apply(&BLOODBATHED_READY, n);
            }
        }),
        ..BUFF
    },
    ..presses::CRESCENT_MOON_WALTZ4
};

static PYRE_OF_DESIRE: Action = Action {
    effect: Effect { at_cast: &[Change { takes: &[own(&BUD)], gives: &[own(&ECLIPSE_PHANTOM)], ..CHANGE }], ..BUFF },
    ..presses::PYRE_OF_DESIRE
};
static ECLIPSE_SPENT: Effect = Effect {
    name: "Anna: Eclipse Cooldown",
    rows: rows(&[buff(1213104001)]),
    duration: B1213.lasts(1213104001),
    ..BUFF
};
static ECLIPSE: Action = Action {
    lacks: &[&ECLIPSE_SPENT],
    effect: Effect {
        at_cast: &[Change { gives: &[own(&ECLIPSE_SPENT)], ..CHANGE }],
        on_cast: Some(|f| {
            let n = f.stacks_of(&BLOODTHIRST);
            if n > 0 {
                f.revoke(&BLOODTHIRST);
                f.apply(&ECLIPSE_FEAST, n);
            }
        }),
        ..BUFF
    },
    ..presses::ECLIPSE
};
static EVERNIGHT: Action =
    Action { holds: &[&ECLIPSE_PHANTOM, &ECLIPSE_SPENT], needs: &[Need::Least(Forte2, 100.0)], ..presses::EVERNIGHT };
static MOONLIT_KISS: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&BLOODTHIRST).n(40)], ..CHANGE }], ..BUFF },
    ..presses::MOONLIT_KISS
};
static THORNROSE_BLOODRITE: Action = Action {
    empties: &[Forte1],
    casts: &[(Forte1, 70.0)],
    effect: Effect { at_cast: &[Change { takes: &[own(&ECLIPSE_PHANTOM)], ..CHANGE }], ..BUFF },
    ..presses::THORNROSE_BLOODRITE
};
static ANNA_BREAK: Action = Action { end_skill: Some(91), ..tune_break(90, 54, &[break_hit(76, 76, 160000.0)]) };

const HANDS_A_STACK: &[Change] = &[
    Change { gives: &[next(&BLOODBATHED)], ..CHANGE },
    Change {
        when: Trigger::All(&[Trigger::Held(&S2), Trigger::Held(&MODE_RUPTURE)]),
        gives: &[next(&BLOODBATHED_S2)],
        ..CHANGE
    },
];
static LINGERING_SCENT: Action = Action {
    name: named("Lingering Scent"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect {
        on_cast: Some(|f| {
            for _ in 0..f.stacks_of(&BLOODBATHED_READY) {
                f.change(HANDS_A_STACK);
            }
        }),
        at_cast: &[
            Change {
                when: Trigger::All(&[Trigger::Held(&S6), Trigger::Held(&BLOODBATHED_READY)]),
                gives: &[next(&EVERNIGHT_REVELRY_AMP)],
                ..CHANGE
            },
            Change { takes: &[own(&BLOODBATHED_READY)], ..CHANGE },
            Change { when: Trigger::Held(&MODE_CONCORD), gives: &[qte(&LINGERING_CONCORD)], ..CHANGE },
            Change { when: Trigger::Held(&MODE_RUPTURE), gives: &[qte(&LINGERING_RUPTURE)], ..CHANGE },
        ],
        ..BUFF
    },
    ..ACTION
};

const BLOOM_OF_VORACITY: Action = Action {
    name: named("Bloom of Voracity"),
    input: Input::None,
    element: FUSION,
    end_skill: Some(0),
    node: Node::Forte,
    field: true,
    ..ACTION
};
static BLOOM_CONCORD: Action = Action {
    cast: Cast::ConcordResponse,
    scaling: Scaling::Concord,
    plays: &[play(M1213, "damage 1213601002").apart()],
    ..BLOOM_OF_VORACITY
};
static BLOOM_RUPTURE: Action = Action {
    cast: Cast::RuptureResponse,
    scaling: Scaling::Tune,
    plays: &[play(M1213, "damage 1213601003").apart()],
    ..BLOOM_OF_VORACITY
};

fn shifts(f: &Fight) -> bool {
    let shifters = [
        &THORNROSE_BLOODRITE,
        &CRESCENT_MOON_WALTZ3,
        &CRESCENT_MOON_WALTZ4,
        &PYRE_OF_DESIRE,
        &THORNCAGE,
        &ECLIPSE,
        &EVERNIGHT,
        &MOONLIT_KISS,
    ];
    f.runs_any(&shifters) && f.hit().is_some_and(|hit| hit.mv > 0.0)
}
static MODE_CONCORD: Effect = Effect {
    name: "Resonance Mode - Tune Concord",
    rows: rows(&[buff(1001009001), buff(1213601001), buff(1213601015), buff(1213602003)]),
    at_start: &[Change { gives: &[enemy(&TUNE_SHIFTABLE), own(&CONCORD_RESPONDER)], ..CHANGE }],
    on_hit: Some(|f| {
        if shifts(f) {
            lay_shifting(f, &CONCORD_SHIFTING);
        }
    }),
    every_hit: Some(|f| {
        concord_response(f, &BLOOM_CONCORD);
        if f.casting(Cast::ConcordResponse) && f.on_bullet(0) {
            f.apply(&BLOODTHIRST, 2);
        }
    }),
    ..PIECE
};
static MODE_RUPTURE: Effect = Effect {
    name: "Resonance Mode - Tune Rupture",
    rows: rows(&[buff(1001009002), buff(1213601008), buff(1213601016), buff(1213602004)]),
    at_start: &[Change { gives: &[enemy(&TUNE_SHIFTABLE)], ..CHANGE }],
    on_hit: Some(|f| {
        if shifts(f) {
            lay_shifting(f, &RUPTURE_SHIFTING);
        }
    }),
    every_hit: Some(|f| {
        if broke_into(f, &RUPTURE_INTERFERED) {
            f.queue(&BLOOM_RUPTURE);
        }
        if f.casting(Cast::RuptureResponse) && f.on_bullet(0) {
            f.apply(&BLOODTHIRST, 10);
        }
    }),
    ..PIECE
};

const CASTS_ECLIPSE: Trigger = Trigger::Action(&[&ECLIPSE]);
const FEAST: Pay = Pay { when: CASTS_ECLIPSE, stats: &[(DmgBonus, 2.0, ANY)], per_stack: true, ..PAY };
static ECLIPSE_FEAST: Effect = Effect {
    name: "Anna: Voracity: Eclipse (Bloodthirst)",
    rows: rows(&[buff(1213602021), buff(1213602024), passive(1213602022), buff(1213604011)]),
    max_stacks: 100,
    pays: &[FEAST, Pay { when: Trigger::All(&[CASTS_ECLIPSE, Trigger::Held(&S6)]), by: Some(&S6), ..FEAST }],
    lost_at_end: CASTS_ECLIPSE,
    ..BUFF
};

static BLOODBATHED_READY: Effect = Effect {
    name: "Anna: Bloodbathed Ready",
    rows: rows(&[buff(1213602010)]),
    max_stacks: 40,
    duration: B1213.lasts(1213602010),
    ..BUFF
};
fn anna_stacks(f: &Fight, effect: E) -> i32 {
    f.stacks_on(f.member_of(&ANNA_RESONATOR), effect)
}
static BLOODBATHED: Effect = Effect {
    name: "Anna: Bloodbathed",
    rows: rows(&[buff(1213602017), buff(1213602011), buff(1213602012)]),
    lost_with_it: &[&BLOODBATHED_SHIFTED],
    at_hit: &[Change {
        when: Trigger::If(|f| {
            let concord = anna_stacks(f, &MODE_CONCORD) > 0;
            let shifting = if concord { &CONCORD_SHIFTING } else { &RUPTURE_SHIFTING };
            !f.is_held(&BLOODBATHED_SHIFTED) && f.applied_by(shifting, f.who) > 0
        }),
        gives: &[own(&BLOODBATHED_SHIFTED), own(&BLOODBATHED_TBB)],
        ..CHANGE
    }],
    ..B1213.buff(1213602017)
};
static BLOODBATHED_SHIFTED: Effect = Effect { rows: rows(&[buff(1213602020)]), ..BUFF };
const FROM_BUILDUP: Convert = Convert { from: OfftuneBuildup, over: 100.0, step: 10.0, to: (TBB, ANY), ..CONVERT };
static BLOODBATHED_TBB: Effect = Effect {
    name: "Anna: Bloodbathed (Tune Break Boost)",
    rows: rows(&[buff(1213602019), buff(1213604005)]),
    duration: B1213.lasts(1213602019),
    // After every Buildup Rate source, ahead of what reads Tune Break Boost late.
    converts: &[
        Convert { per: 8.0, most: 40.0, ..FROM_BUILDUP },
        Convert {
            when: Trigger::If(|f| anna_stacks(f, &S2) > 0 && anna_stacks(f, &MODE_CONCORD) > 0),
            per: 12.0,
            most: 60.0,
            by: Some(&S2),
            ..FROM_BUILDUP
        },
    ],
    ..BUFF
};

static LINGERING_CONCORD: Effect = Effect { name: "Anna: Outro", ..buffs!(B1213, 2002205703, 2002205702) };
const SHIFTED: Trigger = Trigger::Held(&LINGERING_SHIFTED);
static LINGERING_RUPTURE: Effect = Effect {
    name: "Anna: Outro",
    rows: rows(&[buff(2002205704), buff(2002205708), buff(2002205705)]),
    duration: B1213.lasts(2002205704),
    lost_on_swap: true,
    lost_with_it: &[&LINGERING_SHIFTED],
    at_hit: &[Change { when: Trigger::Inflicts(&[&RUPTURE_SHIFTING]), gives: &[own(&LINGERING_SHIFTED)], ..CHANGE }],
    pays: &[
        Pay { when: SHIFTED, stats: &[B1213.line(2002205708)], ..PAY },
        Pay { when: Trigger::Not(&SHIFTED), stats: &[B1213.line(2002205704)], ..PAY },
    ],
    ..BUFF
};
static LINGERING_SHIFTED: Effect = Effect { rows: rows(&[buff(2002205706)]), ..BUFF };

static ABLOOM_TBB: Effect = Effect { name: "Inherent: Abloom (Tune Break Boost)", ..B1213.buff(1213603002) };
static ABLOOM_BASIC: Effect = Effect { name: "Inherent: Abloom", ..B1213.buff(1213603001) };
static ABLOOM_WINDOW: Effect = Effect {
    name: "Inherent: Abloom (window)",
    rows: rows(&[buff(1213603000), buff(1213603008)]),
    duration: B1213.lasts(1213603000),
    ..BUFF
};
const CASTS_LIBERATION: Trigger = Trigger::Action(&[&MOONLIT_KISS]);
const CASTS_PYRE: Trigger = Trigger::Action(&[&PYRE_OF_DESIRE]);
const IN_PHANTOM: Trigger = Trigger::Held(&ECLIPSE_PHANTOM);
const BLOOM: &[Stacks] = &[own(&ABLOOM_TBB), own(&ABLOOM_BASIC)];
static INHERENT_1: Effect = Effect {
    name: "Inherent: Abloom",
    rows: rows(&[buff(1213001003), passive(1213603000)]),
    at_cast: &[
        Change { when: Trigger::All(&[CASTS_LIBERATION, IN_PHANTOM]), gives: BLOOM, ..CHANGE },
        Change {
            when: Trigger::All(&[CASTS_LIBERATION, Trigger::Not(&IN_PHANTOM)]),
            gives: &[own(&ABLOOM_WINDOW)],
            ..CHANGE
        },
        Change {
            when: Trigger::All(&[CASTS_PYRE, Trigger::Held(&ABLOOM_WINDOW)]),
            takes: &[own(&ABLOOM_WINDOW)],
            gives: BLOOM,
            ..CHANGE
        },
    ],
    ..PIECE
};
static FIRST_EMBRACE_LOCK: Effect =
    Effect { rows: rows(&[buff(1213603007)]), duration: B1213.lasts(1213603007), ..BUFF };
static INHERENT_2: Effect = Effect {
    name: "Inherent: First Embrace",
    rows: rows(&[buff(1213603003), buff(1213603004)]),
    at_cast: &[
        Change { when: CASTS_LIBERATION, gives: &[own(&HEALS)], ..CHANGE },
        Change {
            when: Trigger::All(&[CASTS_PYRE, Trigger::Not(&Trigger::Held(&FIRST_EMBRACE_LOCK))]),
            gives: &[own(&FIRST_EMBRACE_LOCK), own(&HEALS)],
            ..CHANGE
        },
    ],
    ..PIECE
};

static S2: Effect = pieces::S2;
static BLOODBATHED_S2: Effect = Effect { name: "Anna S2: New Moon Eclipsed", ..B1213.buff(1213604004) };
static S3: Effect = Effect {
    name: "Anna S3: Full Moon Crowned",
    rows: rows(&[sequence(3), buff(1213604008)]),
    at_cast: &[Change { when: Trigger::Action(&[&FINALE]), gives: &[own(&BLOODTHIRST).n(20)], ..CHANGE }],
    stats: &[B1213.line(sequence(3))],
    when: Trigger::Action(&[&ECLIPSE, &EVERNIGHT]),
    ..PIECE
};
static S6: Effect = pieces::S6;
static EVERNIGHT_REVELRY_AMP: Effect =
    Effect { name: "Anna S6: Evernight Revelry (Bloodbathed)", ..B1213.buff(1213604012) };

pub static ANNA_RESONATOR: Resonator = Resonator { by_table: true, ..resonator!(1213, "Anna") };

const ANNA_SUBDPS: Loadout = Loadout {
    resonator: &ANNA_RESONATOR,
    weapons: &[
        &NIGHTMARES_DESIRE,
        &COSMIC_RIPPLES,
        &BOSON_ASTROLABE,
        &WHISPERS_OF_SIRENS,
        &STRINGMASTER,
        &AUGMENT,
        &RADIANT_DAWN,
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Fusion3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation, Sub::Skill])
    },
    rotations: |_| {
        vec![rotation![
            SWAP_IN,
            BA2,
            BA3,
            THORNROSE_BLOODRITE,
            ROSETTE_VORACITY.hit(1),
            POLEMOS,
            HYVATIA,
            HERON.insta().then(DODGE),
            STONEWALL_BRACER_1.insta().then(DODGE),
            VOIDWING_MOTH.insta().then(DODGE),
            MOONLIT_KISS,
            PYRE_OF_DESIRE,
            THORNCAGE,
            CRESCENT_MOON_WALTZ2,
            CRESCENT_MOON_WALTZ3,
            CRESCENT_MOON_WALTZ4,
            ECLIPSE.wait_for(gone(&ECLIPSE_SPENT)),
            LINGERING_SCENT,
        ]]
    },
    ..LOADOUT
};
pub static ANNA_RUPTURE: Loadout = Loadout {
    id: 12131,
    sets: &[
        five(&COLLAPSAR_BLADE_MAINSLOT, &TRAILBLAZING_STAR),
        five(&VOIDWING_MOTH_MAINSLOT, &REEL).requires(&[&AEMEATH_RESONATOR, &LUUK_RESONATOR, &QINGXIAO_RESONATOR]),
        five(&HYVATIA_MAINSLOT, &NEONLIGHT_LEAP),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&STONEWALL_BRACER_MAINSLOT, &MOONLIT_CLOUDS).requires(&[&JINGRAN_RESONATOR]),
    ],
    mode: Some(&MODE_RUPTURE),
    ..ANNA_SUBDPS
};
pub static ANNA_CONCORD: Loadout = Loadout {
    id: 12132,
    sets: &[
        five(&NM_INFERNO_RIDER_MAINSLOT, &MOLTEN_RIFT),
        five(&POLEMOS_MAINSLOT, &THORNS_OF_AMBITION),
        five(&HYVATIA_MAINSLOT, &NEONLIGHT_LEAP),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
    ],
    mode: Some(&MODE_CONCORD),
    ..ANNA_SUBDPS
};
pub static ANNA_RUPTURE_MDPS: Loadout = Loadout {
    id: 12133,
    weapons: &[&NIGHTMARES_DESIRE, &COSMIC_RIPPLES, &WHISPERS_OF_SIRENS, &STRINGMASTER, &AUGMENT, &RADIANT_DAWN],
    sets: &[five(&COLLAPSAR_BLADE_MAINSLOT, &TRAILBLAZING_STAR)],
    rotations: |_| {
        vec![rotation![
            THORNROSE_BLOODRITE,
            ROSETTE_VORACITY.hit(1),
            MOONLIT_KISS,
            PYRE_OF_DESIRE,
            THORNCAGE,
            CRESCENT_MOON_WALTZ2,
            CRESCENT_MOON_WALTZ3,
            FINALE,
            ECLIPSE.wait_for(gone(&ECLIPSE_SPENT)),
            CRESCENT_MOON_WALTZ1,
            CRESCENT_MOON_WALTZ2,
            OVERTURE,
            CRESCENT_MOON_WALTZ3,
            FINALE,
            LINGERING_SCENT,
        ]]
    },
    mode: Some(&MODE_RUPTURE),
    ..ANNA_SUBDPS
};
