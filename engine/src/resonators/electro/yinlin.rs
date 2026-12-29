use crate::buffs;
use crate::buffs::B1302;
use crate::cooldowns::K1302;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS, NM_TEMPEST_MEPHIS, NM_TEMPEST_MEPHIS_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::EMPYREAN_ANTHEM;
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::resonators::shared::{deals, once_a_second};
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::AUGMENT;
use crate::weapons::rectifier::{LETHEAN_ELEGY, STRINGMASTER};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES};

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static BA1: Action = Action {
    label: "Zapstring's Dance 1",
    plays: &[play(M1302, "1302001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Zapstring's Dance 2",
    plays: &[play(M1302, "1302002 AM_Attack02")],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Zapstring's Dance 3",
    plays: &[play(M1302, "1302003 AM_Attack03")],
    after: &[&BA2],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Zapstring's Dance 4",
    plays: &[play(M1302, "1302004 AM_Attack04")],
    after: &[&BA3, &RAGING_STORM, &DC],
    ..BASIC_ATTACK
};
static HA: Action = Action {
    label: "Zapstring's Dance",
    plays: &[play(M1302, "1302010 AM_XuliAttack01")],
    cast_position: Grounded,
    ..ACTION
};
static MA: Action = Action {
    label: "Zapstring's Dance Plunge",
    plays: &[play(M1302, "1302060 AM_Airattack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..ACTION
};
static MA_SWAP_IN: Action = Action { cast_position: Midair, ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action { label: "Zapstring's Dance", plays: &[play(M1302, "1302070 AM_LimitAttack")], ..ACTION };

static LIGHTNING_EXECUTION_READY: Effect = Effect {
    name: "Yinlin: Lightning Execution Ready",
    rows: rows(&[skill(1302020)]),
    duration: Duration::Frames(K1302.stays_open(1302020)),
    lost_at_cast: Trigger::Action(&[&LIGHTNING_EXECUTION]),
    lost_on_swap: true,
    ..BUFF
};
static MAGNETIC_ROAR: Action = Action {
    label: "Magnetic Roar",
    plays: &[play(M1302, "1302020 AM_Skill01")],
    effect: Effect {
        on_cast: Some(|f| f.hold(&EXECUTION_MODE, 4)),
        at_cast: &[Change { gives: &[own(&LIGHTNING_EXECUTION_READY)], ..CHANGE }],
        ..BUFF
    },
    cast_position: Grounded,
    ..ACTION
};
static LIGHTNING_EXECUTION: Action = Action {
    label: "Lightning Execution",
    plays: &[play(M1302, "1302021 AM_Skill02")],
    input_priority: 1,
    holds: &[&LIGHTNING_EXECUTION_READY],
    cast_position: Grounded,
    ..ACTION
};
static ELECTROMAGNETIC_BLAST: Action = Action {
    label: "Skill - Electromagnetic Blast",
    node: Node::Skill,
    plays: &[play(M1302, "bullet 1302020030").apart()],
    bullets: &[Bullet { at: At::Hit(1), gives: &[(Forte1, 500.0)], ..BULLET }],
    ..ACTION
};
static THUNDERING_WRATH: Action = Action {
    label: "Thundering Wrath",
    plays: &[play(M1302, "1302040 AM_Burst01")],
    cast_position: Grounded,
    ..ACTION
};

const MARKED: Trigger = Trigger::Any(&[Trigger::Enemy(&SINNERS_MARK), Trigger::Enemy(&PUNISHMENT_MARK)]);
static CHAMELEON_CIPHER: Action = Action {
    label: "Chameleon Cipher",
    node: Node::Forte,
    plays: &[play(M1302, "1302013 AM_Attack06")],
    input_priority: 1,
    needs: &[Need::Least(Forte1, 10000.0)],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { when: MARKED, takes: &[enemy(&SINNERS_MARK)], gives: &[enemy(&PUNISHMENT_MARK)], ..CHANGE }],
        ..BULLET
    }],
    effect: Effect { at_cast: &[Change { gives: &[own(&JUDGING)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ACTION
};
static JUDGMENT_STRIKE: Action = Action {
    label: "Forte - Judgment Strike",
    node: Node::Forte,
    plays: &[play(M1302, "bullet 1302020041").apart()],
    field: true,
    ..ACTION
};
static FURIOUS_THUNDER: Action = Action {
    label: "Skill - Furious Thunder (S6)",
    node: Node::Skill,
    plays: &[play(M1302, "bullet 1302020032").apart()],
    bullets: &[Bullet { at: At::Hit(1), gives: &[(Forte1, 500.0)], ..BULLET }],
    ..ACTION
};

static RAGING_STORM: Action =
    Action { label: "Raging Storm", plays: &[play(M1302, "1302050 AM_SkillQte")], casts: &[(Energy, 800.0)], ..ACTION };
static STRATEGIST: Action = Action {
    label: "Strategist",
    input: Input::SwapOut,
    cast: Cast::Outro,
    effect: Effect { at_cast: &[Change { gives: &[qte(&YINLIN_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};

static SINNERS_MARK: Effect = Effect {
    name: "Yinlin: Sinner's Mark",
    rows: rows(&[buff(1302121011), buff(1302121030), passive(1302101090)]),
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::SwapOut, Trigger::Held(&YINLIN_RESONATOR.effect)]),
        takes: &[enemy(&SINNERS_MARK)],
        ..CHANGE
    }],
    barred_by: Some(&PUNISHMENT_MARK),
    ..BUFF
};
static PUNISHMENT_MARK: Effect = Effect {
    name: "Yinlin: Punishment Mark",
    rows: rows(&[buff(1302101060)]),
    duration: B1302.lasts(1302101060),
    ..BUFF
};
static JUDGING: Effect = Effect {
    rows: rows(&[buff(1302101064)]),
    duration: B1302.lasts(1302101064),
    every_hit: Some(|f| {
        if deals(f) && f.enemy_stacks(&PUNISHMENT_MARK) > 0 && once_a_second(f) {
            f.queue(&JUDGMENT_STRIKE);
        }
    }),
    ..BUFF
};
static EXECUTION_MODE: Effect = Effect {
    name: "Yinlin: Execution Mode",
    rows: rows(&[buff(1302121031), buff(1302020001)]),
    max_stacks: 4,
    duration: B1302.lasts(1302121031),
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Basic, Cast::DodgeCounter]), Trigger::Enemy(&SINNERS_MARK)]),
        takes: &[own(&EXECUTION_MODE).n(1)],
        plays: &[&ELECTROMAGNETIC_BLAST],
        ..CHANGE
    }],
    ..BUFF
};

static PAIN_IMMERSION: Effect = Effect { name: "Inherent: Pain Immersion", ..B1302.buff(1302911010) };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Pain Immersion",
    rows: rows(&[buff(1302911001)]),
    at_cast: &[Change { when: Trigger::Action(&[&MAGNETIC_ROAR]), gives: &[own(&PAIN_IMMERSION)], ..CHANGE }],
    ..PIECE
};
static DEADLY_FOCUS: Effect = Effect { name: "Inherent: Deadly Focus", ..B1302.buff(1302912020) };
const EXECUTES_MARKED: Trigger =
    Trigger::All(&[Trigger::Action(&[&LIGHTNING_EXECUTION]), Trigger::Enemy(&SINNERS_MARK)]);
static FOCUSED_EXECUTION: Effect = Effect {
    name: "Inherent: Deadly Focus",
    rows: rows(&[buff(1302912010), buff(1302912011), buff(1302912012)]),
    pays: &[
        Pay { when: EXECUTES_MARKED, stats: &[B1302.line(1302912010)], ..PAY },
        Pay {
            when: Trigger::All(&[Trigger::Bullet(&LIGHTNING_EXECUTION, 0), Trigger::Enemy(&SINNERS_MARK)]),
            stats: &[B1302.line(1302912012)],
            ..PAY
        },
    ],
    after_hit: &[Change { when: EXECUTES_MARKED, gives: &[own(&DEADLY_FOCUS)], ..CHANGE }],
    lost_at_end: Trigger::Action(&[&LIGHTNING_EXECUTION]),
    ..BUFF
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Deadly Focus",
    rows: rows(&[buff(1302912001)]),
    at_cast: &[Change { when: Trigger::Action(&[&LIGHTNING_EXECUTION]), gives: &[own(&FOCUSED_EXECUTION)], ..CHANGE }],
    ..PIECE
};

static YINLIN_OUTRO: Effect = Effect { name: "Yinlin: Outro", ..buffs!(B1302, 2002201711, 2002201712) };

static S1: Effect = Effect {
    name: "Yinlin S1: Morality's Crossroads",
    when: Trigger::Action(&[&MAGNETIC_ROAR, &LIGHTNING_EXECUTION]),
    ..B1302.buff(1302901001).worn()
};
static S2: Effect = Effect {
    name: "Yinlin S2: Ensnarled by Rapport",
    rows: rows(&[buff(1302902002), buff(1302902003)]),
    at_hit: &[Change {
        when: Trigger::Action(&[&ELECTROMAGNETIC_BLAST, &FURIOUS_THUNDER]),
        gains: &[(Energy, 500.0), (Forte1, 500.0)],
        ..CHANGE
    }],
    ..PIECE
};
static S3: Effect = Effect {
    name: "Yinlin S3: Unyielding Verdict",
    rows: rows(&[sequence(3)]),
    stats: &[(MulMv, 55.0, ANY)],
    when: Trigger::Action(&[&JUDGMENT_STRIKE]),
    ..PIECE
};
static S4: Effect = Effect {
    name: "Yinlin S4: Steadfast Conviction",
    rows: rows(&[buff(1302904001)]),
    after_hit: &[Change {
        when: Trigger::Action(&[&JUDGMENT_STRIKE]),
        gives: &[team(&STEADFAST_CONVICTION)],
        ..CHANGE
    }],
    ..PIECE
};
static STEADFAST_CONVICTION: Effect = Effect { name: "Yinlin S4: Steadfast Conviction", ..B1302.buff(1302904010) };
static S5: Effect = Effect {
    name: "Yinlin S5: Resounding Will",
    when: Trigger::All(&[Trigger::Action(&[&THUNDERING_WRATH]), MARKED]),
    ..B1302.buff(1302905001).worn()
};
static S6: Effect = Effect {
    name: "Yinlin S6: Pursuit of Justice",
    rows: rows(&[buff(1302906001)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&THUNDERING_WRATH]),
        gives: &[own(&PURSUIT_OF_JUSTICE).n(4)],
        ..CHANGE
    }],
    ..PIECE
};
static PURSUIT_GAP: Effect =
    Effect { rows: rows(&[buff(1302906010)]), duration: Duration::Time(B1302.cooldown(1302906010)), ..BUFF };
static PURSUIT_OF_JUSTICE: Effect = Effect {
    name: "Yinlin S6: Pursuit of Justice",
    rows: rows(&[buff(1302906010)]),
    max_stacks: 4,
    duration: B1302.lasts(1302906010),
    expires_by: 1,
    at_hit: &[Change {
        when: Trigger::All(&[
            Trigger::Cast(&[Cast::Basic]),
            Trigger::Stacks(1),
            Trigger::Not(&Trigger::Held(&PURSUIT_GAP)),
        ]),
        takes: &[own(&PURSUIT_OF_JUSTICE).n(1)],
        gives: &[own(&PURSUIT_GAP)],
        plays: &[&FURIOUS_THUNDER],
        ..CHANGE
    }],
    ..BUFF
};

static MATRIX: Effect = Effect {
    name: "Yinlin: Matrix Buff",
    rows: rows(&[buff(9102000102), buff(9102000201)]),
    stats: matrix_stats!(20.0),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&MATRIX_TEAM)], ..CHANGE }],
    ..PIECE
};
static MATRIX_TEAM: Effect = Effect {
    name: "Yinlin: Matrix Buff",
    rows: rows(&[buff(9102000202)]),
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 30.0, LIBERATION)],
    ..BUFF
};

pub static YINLIN_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Yinlin",
        at_hit: &[Change {
            when: Trigger::Any(&[
                Trigger::Cast(&[Cast::Basic, Cast::DodgeCounter, Cast::Intro]),
                Trigger::Action(&[&THUNDERING_WRATH]),
            ]),
            gives: &[enemy(&SINNERS_MARK)],
            ..CHANGE
        }],
        ..PIECE
    },
    matrix: Some(&MATRIX),
    ..resonator!(1302, "Yinlin")
};

pub static YINLIN: Loadout = Loadout {
    id: 13021,
    resonator: &YINLIN_RESONATOR,
    weapons: &[&STRINGMASTER, &COSMIC_RIPPLES, &LETHEAN_ELEGY, &BOSON_ASTROLABE, &AUGMENT],
    sets: &[five(&NM_TEMPEST_MEPHIS_MAINSLOT, &EMPYREAN_ANTHEM), five(&HERON_MAINSLOT, &MOONLIT_CLOUDS)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Electro3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation, Sub::Heavy])
    },
    rotations: |_| {
        vec![rotation![
            RAGING_STORM,
            MAGNETIC_ROAR,
            THUNDERING_WRATH,
            BA1,
            BA2,
            BA3,
            BA4,
            LIGHTNING_EXECUTION,
            CHAMELEON_CIPHER,
            NM_TEMPEST_MEPHIS.insta(),
            HERON.insta(),
            STRATEGIST,
        ]]
    },
    ..LOADOUT
};
