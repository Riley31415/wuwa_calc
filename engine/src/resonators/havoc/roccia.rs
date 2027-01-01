use crate::buffs;
use crate::buffs::B1606;
use crate::echoes::jinzhou::{
    BELL_BORNE_GEOCHELONE, BELL_BORNE_GEOCHELONE_MAINSLOT, HAVOC_ECLIPSE, HERON, HERON_MAINSLOT, MOONLIT_CLOUDS,
    NM_CROWNLESS, NM_CROWNLESS_MAINSLOT,
};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{MIDNIGHT_VEIL, NM_HERON, NM_HERON_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::gauntlet::TRAGICOMEDY;
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

presses!(
    1606,
    tag(-2001937917): never,
    tag(673140718): never,
    skill(1606005): never,
);
pieces!(1606);

const MARK: Bullet = Bullet { element: NONE, kind: NONE, ..BULLET };

static BEYOND_IMAGINATION: Effect = Effect {
    name: "Roccia: Beyond Imagination",
    rows: rows(&[buff(1606009901), buff(1606009908)]),
    lost_on_swap: true,
    ..BUFF
};
static BEYOND_IMAGINATION2: Effect =
    Effect { name: "Roccia: Beyond Imagination 2", rows: rows(&[buff(1606009902)]), lost_on_swap: true, ..BUFF };
static BEYOND_IMAGINATION3: Effect =
    Effect { name: "Roccia: Beyond Imagination 3", rows: rows(&[buff(1606009903)]), lost_on_swap: true, ..BUFF };
static BEYOND_IMAGINATION_S6: Effect =
    Effect { name: "Roccia: Beyond Imagination S6", rows: rows(&[buff(1606009910)]), lost_on_swap: true, ..BUFF };

const INSPIRES: Change = Change { gives: &[own(&BEYOND_IMAGINATION)], ..CHANGE };
// Cut before its frame, the skill gives it as it ends.
const fn inspires(at_cast: &'static [Change]) -> Effect {
    Effect { at_cast, at_end: &[Change { when: Trigger::Active, ..INSPIRES }], ..BUFF }
}

static HA: Action = Action {
    name: named("Pero, Easy"),
    input: Input::BasicHold,
    cast: Cast::Heavy,
    casts: &[(Stamina, -1000.0)],
    end_skill: Some(18),
    cast_priority: 2,
    cast_position: Grounded,
    ..ACTION
};
static HA_LOOP: Action = Action {
    name: named("Pero, Easy").note("Loop"),
    input: Input::BasicHold,
    cast: Cast::Heavy,
    stamina_rate: &[Rate { from: 0, to: NEVER, per_second: -1500.0, midair: false }],
    end_skill: Some(12),
    cast_priority: 2,
    bullets: &[Bullet { at: At::Frame(1), gives: &[(Forte1, 19.0)], ..MARK }],
    after: &[&HA, &HA_LOOP],
    ..ACTION
};
static HA_END: Action = Action {
    name: noted("End"),
    input: Input::BasicHold,
    cast: Cast::Heavy,
    plays: &[play(M1606, "1606014 AM_Attack05_01_End_02")],
    after: &[&HA, &HA_LOOP],
    needs: &[Need::Most(Forte1, 99.0)],
    ..ACTION
};
static HA_END_UP: Action = Action {
    name: noted("End, Up"),
    input: Input::BasicHold,
    cast: Cast::Heavy,
    plays: &[play(M1606, "1606013 AM_Attack05_01_End_01")],
    after: &[&HA, &HA_LOOP],
    needs: &[Need::Least(Forte1, 100.0)],
    effect: inspires(&[Change { at: 21, ..INSPIRES }]),
    ..ACTION
};

static ACROBATIC_TRICK: Action = Action {
    casts: &[(Forte1, 100.0)],
    effect: inspires(&[Change { at: 90, ..INSPIRES }]),
    ..presses::ACROBATIC_TRICK
};

const ANY_REAL_FANTASY: Trigger = Trigger::Action(&[&REAL_FANTASY1, &REAL_FANTASY2, &REAL_FANTASY3]);

const LANDS: i32 = 31;
const STAGES: &[Change] = &[
    Change {
        when: ANY_REAL_FANTASY,
        at: LANDS,
        takes: &[own(&BEYOND_IMAGINATION), own(&BEYOND_IMAGINATION2), own(&BEYOND_IMAGINATION3)],
        ..CHANGE
    },
    Change {
        when: Trigger::Action(&[&REALITY_RECREATION]),
        at: LANDS,
        takes: &[own(&BEYOND_IMAGINATION_S6)],
        ..CHANGE
    },
    Change {
        when: Trigger::Action(&[&REAL_FANTASY1_WITH_FORTE1]),
        at: LANDS + 21,
        gives: &[own(&BEYOND_IMAGINATION2)],
        ..CHANGE
    },
    Change {
        when: Trigger::Action(&[&REAL_FANTASY2_WITH_FORTE1]),
        at: LANDS + 21,
        gives: &[own(&BEYOND_IMAGINATION3)],
        ..CHANGE
    },
    Change {
        when: Trigger::Action(&[&REAL_FANTASY3_WITH_GOLDEN_WINGS, &REALITY_RECREATION_WITH_GOLDEN_WINGS]),
        at: LANDS + 25,
        gives: &[own(&BEYOND_IMAGINATION_S6)],
        ..CHANGE
    },
];

static COMMEDIA_IMPROVVISO: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[team(&COMMEDIA_ATK)], ..CHANGE }], ..BUFF },
    ..presses::COMMEDIA_IMPROVVISO
};
static COMMEDIA_ATK: Effect = Effect {
    name: "Roccia: Commedia Improvviso!",
    rows: rows(&[buff(1606009907)]),
    duration: B1606.lasts(1606009907),
    stats: &[(FlatAtk, 200.0, ANY)],
    ..BUFF
};
static APPLAUSE_HANDOFF: Effect = Effect { name: "Roccia: Outro", ..buffs!(B1606, 2002202611, 2002202612) };
static TUNE_BREAK: Action = tune_break(94, 70, &[break_hit(72, 72, 160000.0)]);

static SUPER_ATTRACTIVE_MAGIC_BOX: Action = Action {
    name: named("Super Attractive Magic Box"),
    input: Input::None,
    element: HAVOC,
    cast: Cast::Echo,
    cast_priority: 6,
    kind: UTILITY,
    scaling: Scaling::Fixed,
    bullets: &[Bullet { mv: Some(10000.0), ..BULLET }],
    ..ACTION
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Super Attractive Magic Box",
    rows: rows(&[buff(1606010003), buff(2002202613), buff(2002202614)]),
    every_cast: Some(|f| {
        let handed = f.stacks_on(f.active, &APPLAUSE_HANDOFF) > 0 || f.is_handed(Holder::Qte, &APPLAUSE_HANDOFF);
        if f.press.input == Input::Intro && handed {
            f.queue_on(f.active, &SUPER_ATTRACTIVE_MAGIC_BOX);
        }
    }),
    ..PIECE
};

static LUCEANITE_GLEAMS: Effect = Effect {
    name: "Roccia S2: When the Luceanite Gleams",
    rows: rows(&[buff(1606010210), buff(1606010220)]),
    pays: &[Pay { when: Trigger::Stacks(3), stats: &[B1606.line(1606010220)], ..PAY }],
    ..B1606.buff(1606010210)
};
static S2: Effect = Effect {
    name: "Roccia S2: When the Luceanite Gleams",
    rows: rows(&[buff(1606010201), buff(1606010202)]),
    at_cast: &[Change {
        when: Trigger::All(&[ANY_REAL_FANTASY, Trigger::Cast(&[Cast::Basic])]),
        gives: &[team(&LUCEANITE_GLEAMS)],
        ..CHANGE
    }],
    ..PIECE
};
static GOLDEN_WINGS: Effect =
    Effect { name: "Roccia S6: When the Golden Wings Fly", when: ANY_REAL_FANTASY, ..B1606.buff(1606010610) };

static MATRIX: Effect = Effect {
    name: "Roccia: Matrix Buff",
    rows: rows(&[buff(9102000102), buff(9102000303)]),
    stats: matrix_stats!(B1606.line(9102000102).1),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&MATRIX_TEAM)], ..CHANGE }],
    ..PIECE
};
static MATRIX_TEAM: Effect = Effect { name: "Roccia: Matrix Buff", ..B1606.buff(9102000304) };
pub static ROCCIA_RESONATOR: Resonator = Resonator {
    effect: Effect { name: "Roccia", at_cast: STAGES, ..PIECE },
    matrix: Some(&MATRIX),
    ..resonator!(1606, "Roccia")
};

const ROCCIA_LOADOUT: Loadout = Loadout {
    resonator: &ROCCIA_RESONATOR,
    min_crit_rate: 70.0,
    weapons: &[&TRAGICOMEDY, &PULSATION_BRACER, &ABYSS_SURGES],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Skill, Sub::Basic])
    },
    ..LOADOUT
};
pub static ROCCIA: Loadout = Loadout {
    id: 16061,
    sets: &[
        five(&NM_HERON_MAINSLOT, &MIDNIGHT_VEIL),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &MOONLIT_CLOUDS),
    ],
    rotations: |sequence| {
        let fantasy = || rotation![ACROBATIC_TRICK.insta(), DODGE, JUMP, REAL_FANTASY1, REAL_FANTASY2, REAL_FANTASY3];
        let finish =
            || rotation![NM_HERON.insta(), HERON.insta(), BELL_BORNE_GEOCHELONE, NM_CROWNLESS, APPLAUSE_PLEASE];
        if sequence == 0 {
            return vec![
                [
                    rotation![SWAP_IN, BA2, BA3, BA4, COMMEDIA_IMPROVVISO],
                    fantasy(),
                    finish(),
                    rotation![PERO_HELP, BA4, COMMEDIA_IMPROVVISO],
                    fantasy(),
                    finish(),
                ]
                .concat(),
            ];
        }
        vec![
            [
                rotation![SWAP_IN, BA2, BA3],
                fantasy(),
                rotation![COMMEDIA_IMPROVVISO],
                finish(),
                rotation![PERO_HELP],
                fantasy(),
                rotation![COMMEDIA_IMPROVVISO],
                finish(),
            ]
            .concat(),
        ]
    },
    ..ROCCIA_LOADOUT
};
pub static ROCCIA_MDPS: Loadout = Loadout {
    id: 16062,
    sets: &[five(&NM_CROWNLESS_MAINSLOT, &HAVOC_ECLIPSE)],
    rotations: |sequence| {
        if sequence < 6 {
            return vec![];
        }
        let opener = rotation![PERO_HELP, BA4, COMMEDIA_IMPROVVISO, ACROBATIC_TRICK.insta(), DODGE, JUMP];
        let fantasy = rotation![REAL_FANTASY1, REAL_FANTASY2, REAL_FANTASY3];
        let recreations = (0..8).flat_map(|_| rotation![REALITY_RECREATION]).collect();
        vec![[opener, fantasy, recreations, rotation![APPLAUSE_PLEASE]].concat()]
    },
    ..ROCCIA_LOADOUT
};
