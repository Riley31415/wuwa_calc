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
use crate::resonators::spectro::luuk::LUUK_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{AUGMENT, RADIANT_DAWN};
use crate::weapons::rectifier::{NIGHTMARES_DESIRE, STRINGMASTER, WHISPERS_OF_SIRENS};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES};

const ANNA_ACTION: Action = Action { element: FUSION, scaling: Scaling::Atk, ..ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static ECLIPSE_PHANTOM: Gear = Gear { name: "Anna: Eclipse Phantom", ..BUFF };
static BUD: Gear = Gear { name: "Anna: Bud of Desire", ..BUFF };
static BLOODTHIRST: Gear = Gear { name: "Anna: Bloodthirst", max_stacks: 100, ..BUFF };
const PHANTOM: &[G] = &[&ECLIPSE_PHANTOM];

const PRELUDE: Action = Action { cast: Cast::Basic, input_priority: Some(1), lacks: PHANTOM, ..ANNA_ACTION };
static DC: Action = Action {
    label: "Rosed Silverthorn",
    cast: Cast::DodgeCounter,
    plays: &[play(M1213, "1213009 AM_Attack02_LimitDodge")],
    lacks: PHANTOM,
    ..ANNA_ACTION
};
static BA1: Action = Action {
    label: "Thornrose Prelude 1",
    plays: &[play(M1213, "1213001 AM_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..PRELUDE
};
static BA2: Action =
    Action { label: "Thornrose Prelude 2", plays: &[play(M1213, "1213002 AM_Attack02")], after: &[&BA1], ..PRELUDE };
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, lacks: PHANTOM, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Thornrose Prelude 3",
    plays: &[play(M1213, "1213003 AM_Attack03")],
    after: &[&BA2, &DC],
    gear: Gear { at_cast: &[Change { gives: &[own(&BUD)], ..CHANGE }], ..BUFF },
    ..PRELUDE
};
static EFFLORESCENT: Action = Action {
    label: "Thornrose Prelude: Efflorescent",
    cast: Cast::Basic,
    plays: &[play(M1213, "1213004 AM_Attack04")],
    input_priority: Some(2),
    cast_position: GROUNDED,
    holds: &[&BUD],
    gear: Gear { at_cast: &[Change { takes: &[own(&BUD)], ..CHANGE }], ..BUFF },
    ..ANNA_ACTION
};
static EFFLORESCENT_RETURN: Action = Action {
    label: "Thornrose Prelude: Efflorescent (Liberation)",
    cast: Cast::Basic,
    plays: &[play(M1213, "1213191 AM_Attack04_Return")],
    input: Some(Input::LiberationHold),
    holds: PHANTOM,
    gear: Gear { at_cast: &[Change { takes: &[own(&ECLIPSE_PHANTOM)], ..CHANGE }], ..BUFF },
    ..ANNA_ACTION
};
static MA: Action = Action {
    label: "Rosed Silverthorn Plunge",
    plays: &[play(M1213, "1213005 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    input_priority: None,
    ..PRELUDE
};
static MA_SWAP_IN: Action = Action { cast_position: MIDAIR, lacks: PHANTOM, ..on_input(&MA, Input::SwapIn) };
static ROSETTE_VORACITY: Action = Action {
    label: "Rosette Voracity",
    cast: Cast::Skill,
    plays: &[play(M1213, "1213011 AM_Skill01")],
    lacks: PHANTOM,
    needs: &[Need::Most(Bar::Forte1, 99.0)],
    gear: Gear { at_cast: &[Change { gives: &[own(&BUD)], ..CHANGE }], ..BUFF },
    ..ANNA_ACTION
};

// `n` is what a hit devours while Gluttony lasts; the data's own Blood Frenzy is what it gives without.
fn devour(f: &mut Fight, n: f64, own: f64) {
    if f.forte(1) > 0.0 {
        f.add_gain(&Gain { forte: [-n, n - own, 0.0], ..GAIN });
    }
}
const FORTE2: usize = Kind::Forte2.bank().unwrap();
const fn devours<const N: i32>(hit: i32) -> Bullet {
    let on_hit: Hook = |f| {
        let own = f.hit().map_or(0.0, |hit| hit.gives[FORTE2]);
        devour(f, N as f64, own);
    };
    Bullet { at: At::Hit(hit), on_hit: Some(on_hit), ..BULLET }
}

const WALTZ: Action = Action { cast: Cast::Basic, input_priority: Some(1), holds: PHANTOM, ..ANNA_ACTION };
static PHANTOM_DODGE_COUNTER: Action = Action {
    label: "Eclipse Phantom",
    cast: Cast::DodgeCounter,
    plays: &[play(M1213, "1213109 AM_AttackAlter02_LimitDodge")],
    holds: PHANTOM,
    bullets: &[devours::<3>(1), devours::<3>(2), devours::<2>(3), devours::<2>(4)],
    ..ANNA_ACTION
};
static THORNCAGE: Action = Action {
    label: "Voracity: Thorncage",
    cast: Cast::Skill,
    plays: &[play(M1213, "1213111 AM_SkillAlter01")],
    holds: PHANTOM,
    gear: Gear { on_cast: Some(|f| devour(f, 30.0, f.press.gives[FORTE2])), ..BUFF },
    ..ANNA_ACTION
};
static WALTZ1: Action = Action {
    label: "Crescent Moon Waltz 1",
    plays: &[play(M1213, "1213101 AM_AttackAlter01")],
    cast_position: GROUNDED,
    input_priority: None,
    bullets: &[devours::<5>(1)],
    ..WALTZ
};
static WALTZ2: Action = Action {
    label: "Crescent Moon Waltz 2",
    plays: &[play(M1213, "1213102 AM_AttackAlter02")],
    after: &[&WALTZ1, &THORNCAGE],
    bullets: &[devours::<3>(1), devours::<3>(2), devours::<2>(3), devours::<2>(4)],
    ..WALTZ
};
static WALTZ2_SWAP_IN: Action = Action { cast_position: GROUNDED, holds: PHANTOM, ..on_input(&WALTZ2, Input::SwapIn) };
static OVERTURE: Action = Action {
    label: "Crescent Moon Waltz: Overture",
    plays: &[play(M1213, "1213103 AM_AttackAlter03")],
    after: &[&WALTZ2, &PHANTOM_DODGE_COUNTER],
    ..WALTZ
};
static WALTZ3: Action = Action {
    label: "Crescent Moon Waltz 3",
    plays: &[play(M1213, "1213104 AM_AttackAlter04_1"), play(M1213, "1213104 AM_AttackAlter04_End")],
    input: Some(Input::BasicHold),
    after: &[&WALTZ2, &OVERTURE, &PHANTOM_DODGE_COUNTER],
    bullets: &[devours::<2>(1), devours::<2>(2), devours::<2>(3), devours::<2>(4), devours::<12>(5)],
    ..WALTZ
};
static WALTZ3_AFTER_OVERTURE: Action =
    Action { after: &[&OVERTURE], holds: PHANTOM, ..on_input(&WALTZ3, Input::Basic) };
static WALTZ4: Action = Action {
    label: "Crescent Moon Waltz 4",
    plays: &[play(M1213, "1213105 AM_AttackAlter05")],
    input: Some(Input::BasicHold),
    after: &[&WALTZ3],
    bullets: &[devours::<3>(1), devours::<3>(2), devours::<3>(3), devours::<3>(4), devours::<28>(5)],
    gear: Gear {
        on_cast: Some(|f| {
            let n = f.stacks_of(&BLOODTHIRST).min(40);
            if n > 0 {
                f.remove(&BLOODTHIRST, n);
                f.revoke(&BLOODBATHED_READY);
                f.apply(&BLOODBATHED_READY, n);
            }
        }),
        ..BUFF
    },
    ..WALTZ
};
static FINALE: Action = Action {
    label: "Crescent Moon Waltz: Finale",
    plays: &[play(M1213, "1213106 AM_AttackAlter05_EX")],
    after: &[&WALTZ3],
    bullets: &[devours::<12>(1), devours::<12>(2), devours::<16>(3)],
    ..WALTZ
};
static PHANTOM_PLUNGE: Action = Action {
    label: "Eclipse Phantom Plunge",
    plays: &[play(M1213, "1213107 AM_AirAttack01_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    input_priority: None,
    ..WALTZ
};
static PHANTOM_PLUNGE_SWAP_IN: Action =
    Action { cast_position: MIDAIR, holds: PHANTOM, ..on_input(&PHANTOM_PLUNGE, Input::SwapIn) };

static PYRE_OF_DESIRE: Action = Action {
    label: "Pyre of Desire",
    cast: Cast::Skill,
    node: Node::Forte,
    plays: &[play(M1213, "1213012 AM_Skill01Pro")],
    input_priority: Some(1),
    lacks: PHANTOM,
    needs: &[Need::Least(Bar::Forte1, 100.0)],
    gear: Gear { at_cast: &[Change { takes: &[own(&BUD)], gives: &[own(&ECLIPSE_PHANTOM)], ..CHANGE }], ..BUFF },
    ..ANNA_ACTION
};
const VORACITY: Action = Action {
    cast: Cast::Skill,
    kind: Some(BASIC),
    node: Node::Forte,
    holds: PHANTOM,
    needs: &[Need::Least(Bar::Forte2, 100.0)],
    ..ANNA_ACTION
};
static ECLIPSE: Action = Action {
    label: "Voracity: Eclipse",
    plays: &[play(M1213, "1213112 AM_AttackAlter06pro")],
    input_priority: Some(2),
    cooldown: Some(60 * 25),
    gear: Gear {
        on_cast: Some(|f| {
            let n = f.stacks_of(&BLOODTHIRST);
            if n > 0 {
                f.revoke(&BLOODTHIRST);
                f.apply(&ECLIPSE_FEAST, n);
            }
        }),
        ..BUFF
    },
    ..VORACITY
};
static EVERNIGHT: Action = Action {
    label: "Voracity: Evernight",
    plays: &[play(M1213, "1213113 AM_AttackAlter06pro_Low")],
    input_priority: Some(1),
    ..VORACITY
};
static MOONLIT_KISS: Action = Action {
    label: "Moonlit Kiss",
    cast: Cast::Liberation,
    plays: &[play(M1213, "1213031 AM_Burst01")],
    gear: Gear { at_cast: &[Change { gives: &[own(&BLOODTHIRST).n(40)], ..CHANGE }], ..BUFF },
    ..ANNA_ACTION
};
static THORNROSE_BLOODRITE: Action = Action {
    label: "Thornrose Bloodrite",
    cast: Cast::Intro,
    plays: &[play(M1213, "1213201 AM_SkillQte")],
    empties: [true, false, false],
    casts: &[(Kind::Forte1, 70.0)],
    gear: Gear { at_cast: &[Change { takes: &[own(&ECLIPSE_PHANTOM)], ..CHANGE }], ..BUFF },
    ..ANNA_ACTION
};
static ANNA_BREAK: Action = Action { end_skill: Some(91), ..tune_break(90, 54, &[break_hit(76, 76, 160000.0)]) };

const BLOODBATHES_NEXT: &[Change] = &[
    Change { gives: &[qte(&BLOODBATHED)], ..CHANGE },
    Change {
        when: Trigger::All(&[Trigger::Held(&S2), Trigger::Held(&MODE_RUPTURE)]),
        gives: &[qte(&BLOODBATHED_S2)],
        ..CHANGE
    },
    Change { when: Trigger::Held(&S6), gives: &[qte(&EVERNIGHT_REVELRY_AMP)], ..CHANGE },
];
static LINGERING_SCENT: Action = Action {
    label: "Lingering Scent",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear {
        on_cast: Some(|f| {
            let n = f.stacks_of(&BLOODBATHED_READY);
            if n > 0 {
                f.hold(&BLOODBATHED_SOURCE, n);
                f.revoke(&BLOODBATHED_READY);
                f.change(BLOODBATHES_NEXT);
            }
        }),
        at_cast: &[
            Change { when: Trigger::Held(&MODE_CONCORD), gives: &[qte(&LINGERING_CONCORD)], ..CHANGE },
            Change { when: Trigger::Held(&MODE_RUPTURE), gives: &[qte(&LINGERING_RUPTURE)], ..CHANGE },
        ],
        ..BUFF
    },
    ..ANNA_ACTION
};

const BLOOM_OF_VORACITY: Action =
    Action { label: "Bloom of Voracity", end_skill: Some(0), node: Node::Forte, field: true, ..ANNA_ACTION };
static BLOOM_CONCORD: Action = Action {
    cast: Cast::ConcordResponse,
    kind: Some(CONCORD),
    scaling: Scaling::Concord,
    bullets: &[Bullet { mv: Some(19881.0), ..BULLET }],
    ..BLOOM_OF_VORACITY
};
static BLOOM_RUPTURE: Action = Action {
    cast: Cast::RuptureResponse,
    kind: Some(RUPTURE),
    scaling: Scaling::Tune,
    bullets: &[Bullet { mv: Some(225894.0), ..BULLET }],
    ..BLOOM_OF_VORACITY
};

fn shifts(f: &Fight) -> bool {
    let shifters =
        [&THORNROSE_BLOODRITE, &WALTZ3, &WALTZ4, &PYRE_OF_DESIRE, &THORNCAGE, &ECLIPSE, &EVERNIGHT, &MOONLIT_KISS];
    f.runs_any(&shifters) && f.hit().is_some_and(|hit| hit.mv > 0.0)
}
static MODE_CONCORD: Gear = Gear {
    name: "Resonance Mode - Tune Concord",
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
static MODE_RUPTURE: Gear = Gear {
    name: "Resonance Mode - Tune Rupture",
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
static ECLIPSE_FEAST: Gear = Gear {
    name: "Anna: Voracity: Eclipse (Bloodthirst)",
    max_stacks: 100,
    pays: &[FEAST, Pay { when: Trigger::All(&[CASTS_ECLIPSE, Trigger::Held(&S6)]), by: Some(&S6), ..FEAST }],
    after_hit: &[Change { when: Trigger::Bullet(&ECLIPSE, -1), takes: &[own(&ECLIPSE_FEAST)], ..CHANGE }],
    ..BUFF
};

static BLOODBATHED_READY: Gear =
    Gear { name: "Anna: Bloodbathed Ready", max_stacks: 40, duration: Duration::Frames(60 * 8), ..BUFF };
static BLOODBATHED_SOURCE: Gear = Gear { max_stacks: 40, duration: Duration::Frames(60 * 16), ..BUFF };
fn anna_stacks(f: &Fight, gear: G) -> i32 {
    f.stacks_on(f.member_of(&ANNA_RESONATOR), gear)
}
const PAYS_SOURCE: Option<StatHook> = Some(|f, row| row.add(DmgBonus, anna_stacks(f, &BLOODBATHED_SOURCE) as f64, ANY));
static BLOODBATHED: Gear = Gear {
    name: "Anna: Bloodbathed",
    duration: Duration::Frames(60 * 16),
    lost_on_swap: true,
    lost_with_it: &[&BLOODBATHED_SHIFTED],
    apply: PAYS_SOURCE,
    at_hit: &[Change {
        when: Trigger::If(|f| {
            let concord = anna_stacks(f, &MODE_CONCORD) > 0;
            let shifting = if concord { &CONCORD_SHIFTING } else { &RUPTURE_SHIFTING };
            !f.is_held(&BLOODBATHED_SHIFTED) && f.applied_by(shifting, f.who) > 0
        }),
        gives: &[own(&BLOODBATHED_SHIFTED), own(&BLOODBATHED_TBB)],
        ..CHANGE
    }],
    ..BUFF
};
static BLOODBATHED_SHIFTED: Gear = BUFF;
static BLOODBATHED_TBB: Gear = Gear {
    name: "Anna: Bloodbathed (Tune Break Boost)",
    duration: Duration::Frames(60 * 30),
    // After every Buildup Rate source, ahead of what reads Tune Break Boost late.
    convert: Some(|f, row| {
        let tens = floored((row.get(OfftuneBuildup) - 100.0) / 10.0);
        if tens <= 0.0 {
            return;
        }
        row.add(TBB, (8.0 * tens).min(40.0), ANY);
        if anna_stacks(f, &S2) > 0 && anna_stacks(f, &MODE_CONCORD) > 0 {
            row.credit(&S2, |row| row.add(TBB, (12.0 * tens).min(60.0), ANY));
        }
    }),
    ..BUFF
};

static LINGERING_CONCORD: Gear = Gear {
    name: "Anna: Outro",
    duration: Duration::Frames(60 * 16),
    lost_on_swap: true,
    stats: &[(Amp, 15.0, ANY), (Amp, 25.0, BASIC)],
    ..BUFF
};
const SHIFTED: Trigger = Trigger::Held(&LINGERING_SHIFTED);
static LINGERING_RUPTURE: Gear = Gear {
    name: "Anna: Outro",
    duration: Duration::Frames(60 * 16),
    lost_on_swap: true,
    lost_with_it: &[&LINGERING_SHIFTED],
    at_hit: &[Change { when: Trigger::Inflicts(&[&RUPTURE_SHIFTING]), gives: &[own(&LINGERING_SHIFTED)], ..CHANGE }],
    pays: &[
        Pay { when: SHIFTED, stats: &[(Amp, 40.0, ANY)], ..PAY },
        Pay { when: Trigger::Not(&SHIFTED), stats: &[(Amp, 15.0, ANY)], ..PAY },
    ],
    ..BUFF
};
static LINGERING_SHIFTED: Gear = BUFF;

static ABLOOM_TBB: Gear = Gear {
    name: "Inherent: Abloom (Tune Break Boost)",
    duration: Duration::Frames(60 * 30),
    stats: &[(TBB, 40.0, ANY)],
    ..BUFF
};
static ABLOOM_BASIC: Gear = Gear {
    name: "Inherent: Abloom",
    duration: Duration::Frames(60 * 8),
    lost_on_swap: true,
    stats: &[(DmgBonus, 40.0, BASIC)],
    ..BUFF
};
static ABLOOM_WINDOW: Gear = Gear { name: "Inherent: Abloom (window)", duration: Duration::Frames(60 * 8), ..BUFF };
const CASTS_LIBERATION: Trigger = Trigger::Action(&[&MOONLIT_KISS]);
const CASTS_PYRE: Trigger = Trigger::Action(&[&PYRE_OF_DESIRE]);
const IN_PHANTOM: Trigger = Trigger::Held(&ECLIPSE_PHANTOM);
const BLOOM: &[Stacks] = &[own(&ABLOOM_TBB), own(&ABLOOM_BASIC)];
static INHERENT_1: Gear = Gear {
    name: "Inherent: Abloom",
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
static FIRST_EMBRACE_LOCK: Gear = Gear { duration: Duration::Frames(60 * 25), ..BUFF };
static INHERENT_2: Gear = Gear {
    name: "Inherent: First Embrace",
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

const CASTS_WALTZ: Trigger = Trigger::Action(&[&WALTZ1, &WALTZ2, &WALTZ3, &WALTZ4, &OVERTURE, &FINALE]);
static S1: Gear = Gear { name: "Anna S1: Scarlet Verdict", stats: &[(MulMv, 100.0, ANY)], when: CASTS_WALTZ, ..PIECE };
static S2: Gear = Gear { name: "Anna S2: New Moon Eclipsed", ..PIECE };
static BLOODBATHED_S2: Gear =
    Gear { name: "Anna S2: New Moon Eclipsed", duration: Duration::Frames(60 * 16), apply: PAYS_SOURCE, ..BUFF };
static S3: Gear = Gear {
    name: "Anna S3: Full Moon Crowned",
    at_cast: &[Change { when: Trigger::Action(&[&FINALE]), gives: &[own(&BLOODTHIRST).n(20)], ..CHANGE }],
    stats: &[(MulMv, 80.0, ANY)],
    when: Trigger::Action(&[&ECLIPSE, &EVERNIGHT]),
    ..PIECE
};
static S4: Gear = Gear { name: "Anna S4: Beyond the Sun, Within the Shade", stats: &[(BonusAtk, 20.0, ANY)], ..PIECE };
static S5: Gear =
    Gear { name: "Anna S5: Flawed Justice", stats: &[(MulMv, 50.0, ANY)], when: CASTS_LIBERATION, ..PIECE };
static S6: Gear = Gear {
    name: "Anna S6: Evernight Revelry",
    at_cast: &[Change {
        when: Trigger::All(&[CASTS_PYRE, Trigger::Not(&Trigger::Held(&EVERNIGHT_REVELRY_LOCK))]),
        gives: &[own(&EVERNIGHT_REVELRY), own(&EVERNIGHT_REVELRY_LOCK)],
        ..CHANGE
    }],
    ..PIECE
};
static EVERNIGHT_REVELRY: Gear = Gear {
    name: "Anna S6: Evernight Revelry",
    duration: Duration::Frames(60 * 8),
    stats: &[(CritDmg, 300.0, ANY)],
    when: Trigger::Any(&[CASTS_WALTZ, CASTS_ECLIPSE]),
    ..BUFF
};
static EVERNIGHT_REVELRY_LOCK: Gear = Gear { duration: Duration::Frames(60 * 25), ..BUFF };
static EVERNIGHT_REVELRY_AMP: Gear = Gear {
    name: "Anna S6: Evernight Revelry (Bloodbathed)",
    duration: Duration::Frames(60 * 16),
    lost_on_swap: true,
    stats: &[(Amp, 25.0, ANY)],
    ..BUFF
};

static TALENTS: Gear = Gear { name: "Anna: Talents", stats: &[(BonusAtk, 12.0, ANY), (CritRate, 8.0, ANY)], ..PIECE };
pub static ANNA_RESONATOR: Resonator = Resonator {
    id: 1213,
    name: "Anna",
    element: FUSION,
    weapon: WeaponType::Rectifier,
    body: Body::FemaleXL,
    stats: &[(BaseHp, 12237.5, ANY), (BaseAtk, 375.0, ANY), (BaseDef, 1197.7756, ANY), (TBB, 10.0, ANY)],
    gear: Gear { name: "Anna", ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [100.0, 100.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &EFFLORESCENT,
        &EFFLORESCENT_RETURN,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &ROSETTE_VORACITY,
        &PYRE_OF_DESIRE,
        &WALTZ1,
        &WALTZ2,
        &WALTZ2_SWAP_IN,
        &OVERTURE,
        &WALTZ3,
        &WALTZ3_AFTER_OVERTURE,
        &WALTZ4,
        &FINALE,
        &PHANTOM_PLUNGE,
        &PHANTOM_PLUNGE_SWAP_IN,
        &PHANTOM_DODGE_COUNTER,
        &THORNCAGE,
        &ECLIPSE,
        &EVERNIGHT,
        &MOONLIT_KISS,
        &THORNROSE_BLOODRITE,
        &LINGERING_SCENT,
        &ANNA_BREAK,
    ],
    ..RESONATOR
};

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
            WALTZ2,
            WALTZ3,
            WALTZ4,
            ECLIPSE,
            LINGERING_SCENT,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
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
            WALTZ2,
            WALTZ3,
            FINALE,
            ECLIPSE,
            WALTZ1,
            WALTZ2,
            OVERTURE,
            WALTZ3,
            FINALE,
            LINGERING_SCENT,
        ]]
    },
    mode: Some(&MODE_RUPTURE),
    ..ANNA_SUBDPS
};
