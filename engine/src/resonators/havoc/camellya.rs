use crate::buffs::B1603;
use crate::echoes::jinzhou::{HAVOC_ECLIPSE, NM_CROWNLESS, NM_CROWNLESS_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::LUMINGLOSS;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::RED_SPRING;

const KIT_ACTION: Action = Action { renames: &[(Forte2, Kind::None), (Forte3, Kind::None)], ..ACTION };
const CONCERTO_FILLED: &[Need] = &[Need::Least(Concerto, FULL_CONCERTO)];

presses!(
    1603,
    tag(1870245394): never,
    tag(-1096924342): always,
    tag(-1008174947): never,
    tag(-1024952566): never,
    tag(-835115959): Need::Least(Concerto, 10000.0),
    tag(2023165478): [PERENNIAL_WINDOW, Need::Least(Concerto, 10000.0)],
    above(1000): never,
    ..KIT_ACTION
);
pieces!(1603);

static BLOSSOM_MODE: Effect = Effect {
    name: "Camellya: Blossom Mode",
    rows: rows(&[buff(1603100001)]),
    lost_at_cast: Trigger::Action(&[&FLORAL_RAVAGE, &VINING_RONDE]),
    ..BUFF
};
static TWINING: Effect = Effect {
    name: "Camellya: Twining",
    rows: rows(&[buff(1603600105)]),
    lost_at_cast: Trigger::Action(&[&TWINING_EPHEMERAL]),
    ..BUFF
};
static PERENNIAL_WINDOW: Effect = Effect {
    name: "Camellya S6: Perennial Window",
    rows: rows(&[buff(1603809004), buff(1603809006)]),
    duration: B1603.lasts(1603809004),
    lost_at_cast: Trigger::Action(&[&PERENNIAL]),
    ..BUFF
};

// What hanging in the air in Blossom Mode costs from where a press of hers has ended (1603110003, 1603110004).
const fn hang(from: i32) -> Rate {
    Rate { from, to: NEVER, per_second: -500.0, midair: true }
}
const fn hangs(play: Play) -> [Rate; 2] {
    [NO_REGEN[0], hang(play.end_skill)]
}

// In the game this dodge is outside the dodge lockout.
const BLOSSOM_DODGE_DEF: Action = Action {
    name: named("Blossom Mode"),
    input: Input::Dodge,
    casts: &[(Stamina, -2000.0)],
    holds: &[&BLOSSOM_MODE],
    end_skill: Some(21),
    anim_priority: &[(0, 6), (20, 5)],
    cast_priority: 6,
    blocks: Blocks { swap: Some(12), ..BLOCKS },
    ..ACTION
};
static BLOSSOM_DODGE: Action = Action {
    cast: Cast::GroundDodge,
    cast_position: Grounded,
    plays: &[play(M1603, "1603701 AM_Move_B_Ex")],
    form_of: Some(&GROUND_DODGE),
    ..BLOSSOM_DODGE_DEF
};
static BLOSSOM_AIR_DODGE: Action = Action {
    cast: Cast::AirDodge,
    cast_position: Midair,
    form_of: Some(&AIR_DODGE),
    plays: &[play(M1603, "1603711 AM_Move_B_Ex")],
    stamina_rate: &[Rate { from: 0, to: 21, per_second: 0.0, midair: true }, hang(21)],
    ..BLOSSOM_DODGE_DEF
};

static CRIMSON_BLOSSOM: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&BLOSSOM_MODE)], ..CHANGE }], ..BUFF },
    stamina_rate: &[hang(play(M1603, "1603010 AM_Skill01").end_skill)],
    ..presses::CRIMSON_BLOSSOM
};
static VINING_WALTZ1_1603211: Action =
    Action { stamina_rate: &hangs(play(M1603, "1603211 AM_Attack01_Ex")), ..presses::VINING_WALTZ1_1603211 };
static VINING_WALTZ2_1603212: Action =
    Action { stamina_rate: &hangs(play(M1603, "1603212 AM_Attack02_Ex")), ..presses::VINING_WALTZ2_1603212 };
static VINING_WALTZ3_1603213: Action =
    Action { stamina_rate: &hangs(play(M1603, "1603213 AM_Attack03_Ex")), ..presses::VINING_WALTZ3_1603213 };
static BLAZING_WALTZ_AFTER_VINING_WALTZ: Action = Action {
    stamina_rate: &hangs(play(M1603, "1603214 AM_Attack03_Ex_Loop")),
    ..presses::BLAZING_WALTZ_AFTER_VINING_WALTZ
};
static VINING_WALTZ4_1603215: Action =
    Action { stamina_rate: &hangs(play(M1603, "1603215 AM_Attack04_Ex")), ..presses::VINING_WALTZ4_1603215 };
const ATONES: Play = play(M1603, "1603500 AM_Attack02_Ex_LimitDodge");
static ATONEMENT: Action = Action {
    node: Node::Skill,
    plays: &[ATONES],
    stamina_rate: &[hang(ATONES.end_skill)],
    input_priority: 13,
    holds: &[&BLOSSOM_MODE],
    form_of: Some(&DC),
    ..KIT_ACTION
};

static EPHEMERAL: Action = Action {
    empties: &[Forte1],
    casts: &[(Forte1, 10000.0)],
    effect: Effect {
        on_cast: Some(|f| {
            let buds = f.stacks_of(&CRIMSON_BUD);
            f.revoke(&SWEET_DREAM);
            f.apply(&SWEET_DREAM, 1 + buds);
            f.revoke(&CRIMSON_BUD);
            f.apply(&TWINING, 1);
        }),
        ..BUFF
    },
    cast: Cast::Skill,
    ..presses::EPHEMERAL
};
static PERENNIAL: Action = Action {
    name: named("Perennial"),
    casts: &[(Concerto, -5000.0), (Forte1, 5000.0)],
    effect: Effect {
        at_cast: &[Change {
            takes: &[own(&SWEET_DREAM), own(&CRIMSON_BUD)],
            gives: &[own(&SWEET_DREAM).n(11)],
            ..CHANGE
        }],
        ..BUFF
    },
    cast: Cast::Skill,
    needs: CONCERTO_FILLED,
    ..presses::PERENNIAL
};
static EVERBLOOMING: Action = Action { empties: &[Forte1], casts: &[(Forte1, 10000.0)], ..presses::EVERBLOOMING };
const OUTRO_DEF: Action = Action {
    name: named("Twining"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    effect: Effect { at_cast: &[Change { at: HANDOFF, plays: &[&TWINING_HITS], ..CHANGE }], ..BUFF },
    ..ACTION
};
static TWINING_OUTRO: Action = OUTRO_DEF;
static TWINING_EPHEMERAL: Action = Action {
    name: named("Twining").note("Ephemeral"),
    input_priority: 1,
    effect: Effect { at_cast: &[Change { at: HANDOFF, plays: &[&TWINING_EPHEMERAL_HITS], ..CHANGE }], ..BUFF },
    needs: CONCERTO_FILLED,
    holds: &[&TWINING],
    ..OUTRO_DEF
};
static TWINING_HITS: Action =
    Action { name: named("Twining"), plays: &[play(M1603, "bullet 1603602000").apart()], ..ACTION };
static TWINING_EPHEMERAL_HITS: Action =
    Action { name: named("Twining").note("Ephemeral"), plays: &[play(M1603, "bullet 1603602001").apart()], ..ACTION };

fn pistils_spent(f: &Fight) -> f64 {
    f.hit().map_or(0.0, |hit| -hit.gives[Forte1])
}
static SWEET_DREAM: Effect = Effect {
    name: "Camellya: Sweet Dream",
    rows: rows(&[buff(1603000004), buff(1603906020), buff(1603906026), passive(1603906061)]),
    shows: Shows::By(|_, stacks| format!("Camellya: Sweet Dream +{} Buds", stacks - 1)),
    max_stacks: 11,
    duration: B1603.lasts(1603000004),
    apply: Some(|f, row| {
        if pistils_spent(f) <= 0.0 {
            return;
        }
        row.add(HitEnergyMult, -100.0, ANY);
        row.add(MulMv, 45.0 + 5.0 * f.stacks as f64, ANY);
    }),
    lost_on_swap: true,
    after_hit: &[Change { when: Trigger::If(|f| f.forte(1) <= 0.0), takes: &[own(&SWEET_DREAM)], ..CHANGE }],
    ..BUFF
};
static CRIMSON_BUD: Effect = Effect {
    name: "Camellya: Crimson Bud",
    rows: rows(&[buff(1603906017)]),
    max_stacks: 10,
    duration: B1603.lasts(1603906017),
    ..BUFF
};
static CONSUME_CRIMSON_PISTIL: Effect =
    Effect { name: "Camellya: Consume Crimson Pistil", rows: rows(&[buff(1603906019)]), ..BUFF };

static MATRIX: Effect = Effect {
    name: "Camellya: Matrix Buff",
    rows: rows(&[buff(9102000101)]),
    stats: matrix_stats!(B1603.line(9102000101).1),
    ..PIECE
};

const ON_INTRO: Trigger = Trigger::Action(&[&EVERBLOOMING]);
static SOMEWHERE_NO_ONE_TRAVELLED: Effect =
    Effect { name: "Camellya S1: Somewhere No One Travelled", ..B1603.buff(1603803003) };
static S1_COOLDOWN: Effect = Effect { rows: rows(&[buff(1603803005)]), duration: B1603.lasts(1603803005), ..BUFF };
static S1: Effect = Effect {
    name: "Camellya S1: Somewhere No One Travelled",
    rows: rows(&[buff(1603803001), buff(1603700001)]),
    at_cast: &[Change {
        when: Trigger::All(&[ON_INTRO, Trigger::Not(&Trigger::Held(&S1_COOLDOWN))]),
        gives: &[own(&SOMEWHERE_NO_ONE_TRAVELLED), own(&S1_COOLDOWN)],
        ..CHANGE
    }],
    ..PIECE
};
static S5: Effect = Effect {
    name: "Camellya S5: Infinity Held in Your Palm",
    rows: rows(&[sequence(5)]),
    pays: &[
        Pay { when: ON_INTRO, stats: &[B1603.line(sequence(5))], ..PAY },
        Pay { when: Trigger::Action(&[&TWINING_HITS, &TWINING_EPHEMERAL_HITS]), stats: &[(MulMv, 68.0, ANY)], ..PAY },
    ],
    ..PIECE
};
static S6: Effect = Effect {
    name: "Camellya S6: Bloom For You Thousand Times Over",
    rows: rows(&[buff(1603809001), buff(1603809003)]),
    at_cast: &[Change { when: Trigger::Action(&[&EPHEMERAL]), gives: &[own(&PERENNIAL_WINDOW)], ..CHANGE }],
    stats: &[(MulMv, 150.0, ANY)],
    when: Trigger::All(&[Trigger::Held(&SWEET_DREAM), Trigger::If(|f| pistils_spent(f) > 0.0)]),
    ..PIECE
};

static CAMELLYA_BREAK: Action = Action { end_skill: Some(89), ..tune_break(91, 70, SWORD_BREAK) };
static CAMELLYA_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Camellya",
        pays: &[Pay {
            when: Trigger::All(&[
                Trigger::If(|f| pistils_spent(f) > 0.0 && f.forte(1) > 0.0),
                Trigger::Not(&Trigger::Held(&SWEET_DREAM)),
            ]),
            stats: &[(HitEnergyMult, 150.0, ANY)],
            by: Some(&CONSUME_CRIMSON_PISTIL),
            ..PAY
        }],
        on_hit: Some(|f| {
            // Counted down from the full bar: 100 to 95 gives none, where flooring the bar itself would give one.
            let thousands_spent = |left: f64| ((10000.0 - left) / 1000.0).floor();
            let before = f.forte(1);
            let after = (before - pistils_spent(f)).max(0.0);
            let buds = thousands_spent(after) - thousands_spent(before);
            if buds <= 0.0 {
                return;
            }
            if !f.is_held(&SWEET_DREAM) {
                f.apply(&CRIMSON_BUD, buds as i32);
            }
            f.gain(&[(Concerto, 400.0 * buds)]);
        }),
        ..PIECE
    },
    matrix: Some(&MATRIX),
    max_forte: Some([10000.0, 0.0, 0.0]),
    by_table: true,
    ..resonator!(1603, "Camellya")
};

// The same button gives another skill in the air, and a Tune Break or an echo played out sets her on the ground.
const fn by_stand(name: &'static str, resolve: fn(&Fight, View) -> Option<&'static Action>) -> Action {
    Action { name: named(name), resolve: Some(resolve), ..ACTION }
}
macro_rules! by_stand {
    ($name:literal, $grounded:ident, $midair:ident) => {
        by_stand($name, |_, view| Some(if view.position == Midair { &$midair } else { &$grounded }))
    };
}
static WALTZ1: Action = by_stand!("Vining Waltz 1 Resolver", VINING_WALTZ1_1603111, VINING_WALTZ1_1603211);
static WALTZ2: Action = by_stand!("Vining Waltz 2 Resolver", VINING_WALTZ2, VINING_WALTZ2_1603212);
static WALTZ3: Action = by_stand!("Vining Waltz 3 Resolver", VINING_WALTZ3, VINING_WALTZ3_1603213);
static BLAZING: Action = by_stand!("Blazing Waltz Resolver", BLAZING_WALTZ, BLAZING_WALTZ_AFTER_VINING_WALTZ);
static WALTZ4: Action = by_stand!("Vining Waltz 4 Resolver", VINING_WALTZ4_HOLD, VINING_WALTZ4_1603215_HOLD);
const WALTZ: Group = Group(&[&WALTZ1, &WALTZ2, &WALTZ3, &BLAZING, &WALTZ4]);

fn always_outro() -> Vec<Word> {
    rotation![
        EVERBLOOMING,
        CRIMSON_BLOSSOM,
        NM_CROWNLESS.commit(0),
        DODGE,
        WALTZ,
        FERVOR_EFFLORESCENT,
        WALTZ1,
        EPHEMERAL,
        WALTZ.commit(0),
        NM_CROWNLESS.commit(0),
        DODGE,
        // disabled at S6: who comes in behind Perennial is in the air
        // FLORAL_RAVAGE, PERENNIAL.insta(), SWAP,
        WALTZ1,
        FLORAL_RAVAGE.insta(),
        TWINING_EPHEMERAL,
    ]
}

// disabled: the pre-visit casts Heavy and Burgeoning 4 inside Blossom Mode
/*
fn double_opening() -> Vec<Word> {
    rotation![
        EVERBLOOMING.previsit(), CRIMSON_BLOSSOM, NM_CROWNLESS,
        HA, BA4, FLORAL_RAVAGE.insta(), SWAP,

        EVERBLOOMING,
        FERVOR_EFFLORESCENT, EPHEMERAL, CRIMSON_BLOSSOM,
        VINING_WALTZ1_1603111, VINING_WALTZ2, VINING_WALTZ3, BLAZING_WALTZ, VINING_WALTZ4_HOLD,
    ]
}
fn double() -> Vec<Word> {
    [double_opening(), rotation![FLORAL_RAVAGE, NM_CROWNLESS, TWINING_EPHEMERAL]].concat()
}
fn double_fast_sup() -> Vec<Word> {
    let ending = rotation![
        NM_CROWNLESS, DODGE, VINING_WALTZ1_1603111, VINING_WALTZ2, VINING_WALTZ3, BLAZING_WALTZ, VINING_WALTZ4_HOLD, FLORAL_RAVAGE, NM_CROWNLESS,
        TWINING_EPHEMERAL,
    ];
    [double_opening(), ending].concat()
}
fn double_s6() -> Vec<Word> {
    let ending = rotation![
        NM_CROWNLESS, DODGE, VINING_WALTZ1_1603111, PERENNIAL, VINING_WALTZ1_1603111, VINING_WALTZ2, VINING_WALTZ3, BLAZING_WALTZ, VINING_WALTZ4_HOLD, FLORAL_RAVAGE,
        TWINING_EPHEMERAL,
    ];
    [double_opening(), ending].concat()
}
*/

// disabled with its Double rotations
/*
pub static CAMELLYA_DOUBLE_ALWAYS: Loadout = Loadout {
    id: 16031,
    resonator: &CAMELLYA_RESONATOR,
    weapons: &[&RED_SPRING, &EMERALD_OF_GENESIS, &LUMINGLOSS],
    sets: &[five(&NM_CROWNLESS_MAINSLOT, &HAVOC_ECLIPSE)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation, Sub::Skill])
    },
    rotations: |sequence| vec![if sequence >= 6 { double_s6() } else { double_fast_sup() }],
    ..LOADOUT
};
*/

// disabled with its Double rotation
/*
pub static CAMELLYA_DOUBLE_123S6: Loadout = Loadout {
    id: 16032,
    resonator: &CAMELLYA_RESONATOR,
    weapons: &[&RED_SPRING, &EMERALD_OF_GENESIS, &LUMINGLOSS],
    sets: &[five(&NM_CROWNLESS_MAINSLOT, &HAVOC_ECLIPSE)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation, Sub::Skill])
    },
    rotations: |sequence| vec![if sequence >= 6 { always_outro(6) } else { double() }],
    ..LOADOUT
};
*/

pub static CAMELLYA_123_ALWAYS_OUTRO: Loadout = Loadout {
    id: 16033,
    resonator: &CAMELLYA_RESONATOR,
    weapons: &[&RED_SPRING, &EMERALD_OF_GENESIS, &LUMINGLOSS],
    sets: &[five(&NM_CROWNLESS_MAINSLOT, &HAVOC_ECLIPSE)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation, Sub::Skill])
    },
    rotations: |_| vec![always_outro()],
    ..LOADOUT
};
