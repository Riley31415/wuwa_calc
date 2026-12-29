use crate::buffs;
use crate::buffs::B1207;
use crate::cooldowns::K1207;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS, STONEWALL_BRACER_1, STONEWALL_BRACER_MAINSLOT};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::septimont::{CLAWPRINT, LIONESS_OF_GLORY, LIONESS_OF_GLORY_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::AUTUMNTRACE;
use crate::weapons::broadblade::WILDFIRE_MARK;
use crate::weapons::standard::{LUSTROUS_RAZOR, RADIANCE_CLEAVER};

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static FERAL_FANG_READY: Effect = Effect {
    name: "Lupa: Feral Fang Ready",
    rows: rows(&[skill(1207601)]),
    duration: Duration::Frames(K1207.stays_open(1207601)),
    lost_at_cast: Trigger::Action(&[&FERAL_FANG]),
    lost_on_swap: true,
    ..BUFF
};
static FOEBREAKER_READY: Effect = Effect {
    name: "Lupa: Foebreaker Ready",
    rows: rows(&[buff(12070100201)]),
    duration: B1207.lasts(12070100201),
    lost_at_cast: Trigger::Action(&[&FOEBREAKER]),
    ..BUFF
};
static WILD_HUNT: Effect = Effect {
    name: "Lupa: Wild Hunt",
    rows: rows(&[buff(12079010131)]),
    duration: Duration::By(|f, _| f.left(f.team(), &PACK_HUNT_FUSION).max(Time::frames(1))),
    ..BUFF
};
static BURNING_MATCHPOINT: Effect = Effect {
    name: "Lupa: Burning Matchpoint",
    rows: rows(&[buff(12070100101)]),
    duration: B1207.lasts(12070100101),
    on_hit: Some(|f| {
        if let Some(hit) = f.hit()
            && f.is_type(BASIC)
        {
            f.gain(&[(Forte1, 5.0 * hit.gives[Forte1])]);
        }
    }),
    lost_at_cast: Trigger::Action(&[&DANCE_WITH_THE_WOLF_CLIMAX]),
    ..BUFF
};

static BA1: Action = Action {
    label: "Flaming Star 1",
    plays: &[play(M1207, "1207101 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Flaming Star 2",
    plays: &[play(M1207, "1207102 AM_Attack02")],
    after: &[&BA1, &DC, &STARFALL, &SHEWOLFS_HUNT, &FERAL_FANG],
    in_window: true,
    cast_position: Grounded,
    also: &[Input::SwapIn],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Flaming Star 3",
    plays: &[play(M1207, "1207103 AM_Attack03")],
    after: &[&BA2],
    cast_position: Grounded,
    end_position: Midair,
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Flaming Star 4",
    plays: &[play(M1207, "1207104 AM_Attack04")],
    after: &[&BA3],
    cast_position: Grounded,
    ..BASIC_ATTACK
};
static STARFALL: Action = Action {
    label: "Flaming Star: Starfall",
    plays: &[play(M1207, "1207802 AM_DownAttack_End_Extra")],
    after: &[&PLUNGE],
    cast_position: Grounded,
    ..BASIC_ATTACK
};
static PLUNGE: Action = Action {
    label: "Flaming Star: Plunge",
    plays: &[play(M1207, "1207201 AM_DownAttack_Start"), play(M1207, "1207201 AM_DownAttack_End midair")],
    after: &[&MA3],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 1,
    ..BASIC_ATTACK
};
static DC: Action = Action { label: "Flaming Star", plays: &[play(M1207, "1207301 AM_LimitAttack")], ..ACTION };
static MA1: Action = Action {
    label: "Flaming Star 1",
    plays: &[play(M1207, "1207401 AM_AirAttack01")],
    cast_position: Midair,
    also: &[Input::SwapIn],
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA2: Action = Action {
    label: "Flaming Star 2",
    plays: &[play(M1207, "1207402 AM_AirAttack02")],
    after: &[&MA1],
    cast_position: Midair,
    ..BASIC_ATTACK
};
static PLUNGE_HOLD: Action = Action { cast_position: Midair, ..on_input(&PLUNGE, Input::BasicHold) };
static MA3: Action = Action {
    label: "Flaming Star 3",
    plays: &[play(M1207, "1207403 AM_AirAttack03_Start"), play(M1207, "1207403 AM_AirAttack03_End midair")],
    after: &[&MA2, &TRY_FOCUSING_EH],
    cast_position: Midair,
    ..BASIC_ATTACK
};

static HA: Action =
    Action { label: "Flaming Star", plays: &[play(M1207, "1207501 AM_Attack05")], cast_position: Grounded, ..ACTION };
// Wolfaith marks 50 Wolflame as spent: the bar keeps it, and only the Dance empties both.
const FOR_WOLFAITH: &[(Kind, f64)] = &[(Forte2, 1.0)];
const FIRST_WOLFAITH: &[Need] = &[Need::Least(Forte1, 5000.0), Need::Most(Forte2, 0.0)];
const SECOND_WOLFAITH: &[Need] = &[Need::Least(Forte1, 10000.0), Need::Least(Forte2, 1.0), Need::Most(Forte2, 1.0)];
static FIRESTRIKE: Action = Action {
    label: "Firestrike",
    plays: &[play(M1207, "1207404 AM_AirAttack03SP_Start"), play(M1207, "1207404 AM_AirAttack03SP_End midair")],
    input_priority: 2,
    after: &[&MA2, &TRY_FOCUSING_EH],
    cast_position: Midair,
    end_position: Grounded,
    needs: FIRST_WOLFAITH,
    casts: FOR_WOLFAITH,
    ..BASIC_ATTACK
};
static SECOND_FIRESTRIKE: Action = Action {
    input_priority: 2,
    after: &[&MA2, &TRY_FOCUSING_EH],
    cast_position: Midair,
    needs: SECOND_WOLFAITH,
    ..on_input(&FIRESTRIKE, Input::Basic)
};
static WOLFS_GNAWING: Action = Action {
    label: "Wolf's Gnawing",
    plays: &[play(M1207, "1207511 AM_Attack06")],
    cast_position: Grounded,
    input_priority: 1,
    needs: FIRST_WOLFAITH,
    casts: FOR_WOLFAITH,
    ..ACTION
};
static WOLFS_CLAW: Action = Action {
    label: "Wolf's Claw",
    input: Input::BasicHold,
    plays: &[play(M1207, "1207512 AM_Attack07")],
    input_priority: 2,
    cast_position: Grounded,
    needs: SECOND_WOLFAITH,
    casts: FOR_WOLFAITH,
    ..ACTION
};
static WOLFS_CLAW_TAP: Action = Action {
    input_priority: 2,
    after: &[&FIRESTRIKE, &SECOND_FIRESTRIKE, &WOLFS_GNAWING],
    cast_position: Grounded,
    needs: SECOND_WOLFAITH,
    ..on_input(&WOLFS_CLAW, Input::Basic)
};

const HUNT_SKILL: Action = Action { bullets: &[Bullet { at: At::Effect(Forte1), ..BULLET }], ..ACTION };
static SHEWOLFS_HUNT: Action = Action {
    label: "Shewolf's Hunt",
    plays: &[play(M1207, "1207601 AM_Skill01")],
    lacks: &[&BURNING_MATCHPOINT],
    effect: Effect {
        at_cast: &[Change { gives: &[own(&FERAL_FANG_READY)], ..CHANGE }],
        at_hit: &[Change { gives: &[enemy(&LUPA_MARK)], ..CHANGE }],
        ..BUFF
    },
    ..HUNT_SKILL
};
static FERAL_FANG: Action = Action {
    label: "Feral Fang",
    plays: &[play(M1207, "1207602 AM_Skill02")],
    lacks: &[&BURNING_MATCHPOINT],
    input_priority: 1,
    holds: &[&FERAL_FANG_READY],
    ..HUNT_SKILL
};
static LUPA_MARK: Effect = Effect {
    name: "Lupa: Mark",
    rows: rows(&[buff(12070600101)]),
    duration: B1207.lasts(12070600101),
    stats: &[(MulMv, 50.0, ANY)],
    when: Trigger::Action(&[&FERAL_FANG]),
    ..BUFF
};

static FIRE_KISSED_GLORY: Action = Action {
    label: "Fire-Kissed Glory",
    plays: &[play(M1207, "1207901 AM_Burst01")],
    end_position: Grounded,
    casts: &[(Forte1, 15000.0)],
    empties: &[Forte1, Forte2],
    effect: Effect {
        at_cast: &[Change {
            takes: &[team(&PACK_HUNT)],
            gives: &[team(&PACK_HUNT), team(&PACK_HUNT_FUSION)],
            ..CHANGE
        }],
        ..BUFF
    },
    bullets: &[Bullet {
        at: At::Frame(120),
        element: NONE,
        kind: NONE,
        at_hit: &[Change { gives: &[own(&FOEBREAKER_READY)], ..CHANGE }],
        ..BULLET
    }],
    ..ACTION
};
static FOEBREAKER: Action = Action {
    label: "Foebreaker",
    input: Input::Skill,
    node: Node::Liberation,
    plays: &[play(M1207, "1207610 AM_Skill01_Sp")],
    also: &[Input::Basic, Input::BasicHold],
    end_position: Midair,
    input_priority: 12,
    holds: &[&FOEBREAKER_READY],
    effect: Effect { at_cast: &[Change { gives: &[own(&BURNING_MATCHPOINT)], ..CHANGE }], ..BUFF },
    ..ACTION
};

const DANCE: Action = Action {
    node: Node::Forte,
    needs: &[Need::Least(Forte2, 2.0)],
    casts: &[(Forte2, -2.0)],
    effect: Effect { at_cast: &[Change { gives: &[team(&SET_THE_ARENA_ABLAZE_READY)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static DANCE_WITH_THE_WOLF: Action = Action {
    label: "Dance With the Wolf",
    plays: &[play(M1207, "1207513 AM_Skill02_Spts")],
    input_priority: 2,
    ..DANCE
};
static DANCE_WITH_THE_WOLF_CLIMAX: Action = Action {
    label: "Dance With the Wolf: Climax",
    plays: &[play(M1207, "1207612 AM_Skill02_Sp_Ultra")],
    input_priority: 11,
    holds: &[&BURNING_MATCHPOINT],
    ..DANCE
};
static SET_THE_ARENA_ABLAZE: Action = Action {
    label: "Forte Skill - Set the Arena Ablaze",
    cast: Cast::None,
    node: Node::Forte,
    plays: &[play(M1207, "1207902 AM_Skill02_Exit"), play(M1207, "1207902 AM_Skill02_Exit_End")],
    input: Input::Auto,
    ..ACTION
};
static SET_THE_ARENA_ABLAZE_READY: Effect = Effect {
    name: "Lupa: Set the Arena Ablaze",
    rows: rows(&[buff(12076120001), passive(12076120001)]),
    duration: B1207.lasts(12076120001),
    on_cast: Some(|f| {
        let lupa = f.member_of(&LUPA_RESONATOR);
        if f.casting(Cast::Liberation) && f.active != lupa {
            f.queue_on(lupa, &SET_THE_ARENA_ABLAZE);
            f.revoke_on(f.team(), &SET_THE_ARENA_ABLAZE_READY);
        }
    }),
    ..BUFF
};

static TRY_FOCUSING_EH: Action = Action {
    label: "Try Focusing, Eh?",
    plays: &[play(M1207, "1207800 AM_SkillQTE")],
    lacks: &[&WILD_HUNT],
    end_position: Midair,
    ..ACTION
};
static NOWHERE_TO_RUN: Action = Action {
    label: "Nowhere to Run!",
    plays: &[play(M1207, "1207801 AM_SkillQte_Sp")],
    holds: &[&WILD_HUNT],
    effect: Effect {
        every_cast: Some(|f| {
            f.revoke_on(f.team(), &WILD_HUNT);
            if !f.is_held(&S6) {
                f.revoke_on(f.team(), &PACK_HUNT);
                f.revoke_on(f.team(), &GLORY);
            }
        }),
        ..BUFF
    },
    ..ACTION
};
static STAND_BY_ME_WARRIOR: Action = Action {
    label: "Stand by Me, Warrior",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&LUPA_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};

fn fusion_count(f: &Fight) -> i32 {
    f.members.iter().filter(|m| m.resonator.element() == FUSION).count() as i32
}
const ALL_FUSION: Trigger = Trigger::If(|f| fusion_count(f) >= 3);
const LUPA_HAS_S3: Trigger = Trigger::If(|f| f.holds(f.member_of(&LUPA_RESONATOR), &S3));
static PACK_HUNT: Effect = Effect {
    name: "Lupa: Pack Hunt",
    rows: rows(&[buff(12079000111), buff(12079000121), buff(12079000131), passive(12079000101), passive(12079000102)]),
    max_stacks: 3,
    duration: B1207.lasts(12079000111),
    pays: &[
        Pay { when: Trigger::If(|f| f.stacks == 1), stats: &[B1207.line(12079000111)], ..PAY },
        Pay { when: Trigger::If(|f| f.stacks == 2), stats: &[B1207.line(12079000121)], ..PAY },
        Pay { when: Trigger::If(|f| f.stacks == 3), stats: &[B1207.line(12079000131)], ..PAY },
    ],
    at_cast: &[Change { when: Trigger::If(|f| f.press.input == Input::Intro), gives: &[team(&PACK_HUNT)], ..CHANGE }],
    lost_with_it: &[&PACK_HUNT_FUSION],
    ..BUFF
};
static PACK_HUNT_FUSION: Effect = Effect {
    name: "Lupa: Pack Hunt (Fusion DMG)",
    rows: rows(&[buff(12079000140), buff(12079000142), buff(12079000143)]),
    duration: B1207.lasts(12079000140),
    pays: &[
        Pay { stats: &[B1207.line(12079000140)], ..PAY },
        Pay { when: ALL_FUSION, stats: &[B1207.line(12079000142)], ..PAY },
        Pay {
            when: Trigger::All(&[Trigger::Not(&ALL_FUSION), LUPA_HAS_S3]),
            stats: &[B1207.line(12079000143)],
            by: Some(&S3),
            ..PAY
        },
    ],
    lost_with_it: &[&WILD_HUNT],
    ..BUFF
};
static GLORY: Effect = Effect {
    name: "Lupa: Glory",
    rows: rows(&[buff(12079000021), buff(12079000022), buff(12079000023), buff(12079000024)]),
    shows: Shows::By(|_, fusion| format!("Lupa: Glory ({fusion} Fusion)")),
    max_stacks: 3,
    duration: B1207.lasts(12079000021),
    apply: Some(|f, row| {
        const BY_FUSION: [StatLine; 3] = [B1207.line(12079000021), B1207.line(12079000022), B1207.line(12079000024)];
        if LUPA_HAS_S3.met(f) {
            row.credit(&S3, |row| row.pay(const { &[B1207.line(12079000023)] }, 1.0));
        } else if f.stacks > 0 {
            row.pay(&BY_FUSION[f.stacks.min(3) as usize - 1..][..1], 1.0);
        }
    }),
    ..BUFF
};
static LUPA_OUTRO: Effect = Effect { name: "Lupa: Outro", ..buffs!(B1207, 2002203111, 2002203112) };
static WILDFIRE_BANNER: Effect = Effect {
    name: "Lupa: Wildfire Banner",
    rows: rows(&[buff(12071200102), buff(12071200103)]),
    duration: B1207.lasts(12071200102),
    stats: &[B1207.line(12071200102)],
    ..BUFF
};

static INHERENT_1: Effect = Effect { name: "Inherent: Remember My Name", ..PIECE };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Applause of Victory",
    rows: rows(&[passive(12079000011), passive(12079000012), passive(12079000013), passive(12079000014)]),
    on_cast: Some(|f| {
        if f.runs(&FIRE_KISSED_GLORY) {
            f.revoke_on(f.team(), &GLORY);
            f.apply_on(f.team(), &GLORY, fusion_count(f));
        }
    }),
    ..PIECE
};

static NAMELESS_ONE: Effect = Effect {
    name: "Lupa S1: Behold the Nameless One",
    rows: rows(&[buff(12070001003)]),
    duration: B1207.lasts(12070001003),
    stats: &[B1207.line(12070001003)],
    ..BUFF
};
static S1: Effect = Effect {
    name: "Lupa S1: Behold the Nameless One",
    rows: rows(&[buff(12070001002), buff(12070001008)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&FIRE_KISSED_GLORY]),
        gives: &[own(&NAMELESS_ONE)],
        gains: &[(Concerto, 1000.0)],
        ..CHANGE
    }],
    ..PIECE
};
static HER_HUNTING_FIELD: Effect = Effect {
    name: "Lupa S2: Every Ground, Her Hunting Field",
    rows: rows(&[buff(12070002003)]),
    max_stacks: 2,
    duration: B1207.lasts(12070002003),
    stats: &[B1207.line(12070002003)],
    per_stack: true,
    ..BUFF
};
static S2: Effect = Effect {
    name: "Lupa S2: Every Ground, Her Hunting Field",
    rows: rows(&[buff(12070002002)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&FIRE_KISSED_GLORY, &WOLFS_GNAWING, &WOLFS_CLAW, &FIRESTRIKE]),
        gives: &[team(&HER_HUNTING_FIELD)],
        ..CHANGE
    }],
    ..PIECE
};
static S3: Effect = Effect {
    name: "Lupa S3: Wolflame Howls in Her Wake",
    rows: rows(&[sequence(3)]),
    stats: &[(MulMv, 100.0, ANY)],
    when: Trigger::Action(&[&NOWHERE_TO_RUN]),
    ..PIECE
};
static S4: Effect = Effect {
    name: "Lupa S4: High and Aflame Is Her Banner",
    rows: rows(&[sequence(4)]),
    stats: &[(MulMv, 125.0, ANY)],
    when: Trigger::Action(&[&DANCE_WITH_THE_WOLF_CLIMAX]),
    ..PIECE
};
static THUNDEROUS_TRIUMPH: Effect = Effect {
    name: "Lupa S5: Embrace the Thunderous Triumph",
    rows: rows(&[buff(12070005002)]),
    duration: B1207.lasts(12070005002),
    stats: &[B1207.line(12070005002)],
    ..BUFF
};
static S5: Effect = Effect {
    name: "Lupa S5: Embrace the Thunderous Triumph",
    rows: rows(&[buff(12070005001)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&TRY_FOCUSING_EH, &NOWHERE_TO_RUN]),
        gives: &[own(&THUNDEROUS_TRIUMPH)],
        ..CHANGE
    }],
    ..PIECE
};
static S6_COOLDOWN: Effect = Effect { rows: rows(&[buff(12070006003)]), duration: B1207.lasts(12070006003), ..BUFF };
static S6: Effect = Effect {
    name: "Lupa S6: To the Brightest Flaming Star",
    rows: rows(&[buff(12070006002), buff(12070006004)]),
    stats: &[B1207.line(12070006002)],
    when: Trigger::Action(&[&DANCE_WITH_THE_WOLF_CLIMAX, &FIRE_KISSED_GLORY, &NOWHERE_TO_RUN]),
    at_hit: &[Change {
        when: Trigger::All(&[Trigger::Action(&[&FERAL_FANG]), Trigger::Not(&Trigger::Held(&S6_COOLDOWN))]),
        gives: &[own(&S6_COOLDOWN)],
        gains: &[(Forte1, 10000.0)],
        ..CHANGE
    }],
    ..PIECE
};

// static MATRIX_TEAM: Effect = Effect {
//     name: "Lupa: Matrix Buff",
//     duration: Duration::Frames(60 * 30),
//     stats: &[(DmgBonus, 20.0, FUSION)],
//     ..BUFF
// };
// static MATRIX: Effect = Effect {
//     name: "Lupa: Matrix Buff",
//     stats: matrix_stats!(20.0),
//     at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&MATRIX_TEAM)], ..CHANGE }],
//     ..PIECE
// };
pub static LUPA_RESONATOR: Resonator = Resonator {
    // matrix: Some(&MATRIX),
    effect: Effect {
        name: "Lupa",
        every_cast: Some(|f| {
            if f.press.input == Input::Intro && f.team_stacks(&PACK_HUNT) == 2 {
                f.apply_on(f.team(), &WILD_HUNT, 1);
            }
        }),
        on_cast: Some(|f| {
            if f.me().position == Midair
                && !f.runs_any(&[&MA2, &MA3, &FIRESTRIKE, &PLUNGE])
                && let Some(stage) = [&MA1, &MA2, &MA3].into_iter().find(|a| f.after(a))
            {
                f.chain_as(stage.press());
            }
        }),
        at_cast: &[Change {
            when: Trigger::Action(&[
                &FERAL_FANG,
                &WOLFS_GNAWING,
                &WOLFS_CLAW,
                &FIRESTRIKE,
                &FIRE_KISSED_GLORY,
                &DANCE_WITH_THE_WOLF,
                &DANCE_WITH_THE_WOLF_CLIMAX,
            ]),
            gives: &[own(&WILDFIRE_BANNER)],
            ..CHANGE
        }],
        ..PIECE
    },
    max_forte: Some([10000.0, 2.0, 0.0]),
    ..resonator!(1207, "Lupa")
};

pub static LUPA: Loadout = Loadout {
    id: 12071,
    resonator: &LUPA_RESONATOR,
    weapons: &[&WILDFIRE_MARK, &RADIANCE_CLEAVER, &LUSTROUS_RAZOR, &AUTUMNTRACE],
    sets: &[
        five(&LIONESS_OF_GLORY_MAINSLOT, &CLAWPRINT),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&STONEWALL_BRACER_MAINSLOT, &MOONLIT_CLOUDS).requires(&[&JINGRAN_RESONATOR]),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Fusion3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Skill, Sub::Heavy])
    },
    rotations: |_| {
        vec![rotation![
            SWAP_IN,
            BA2.hit(1),
            SHEWOLFS_HUNT,
            NOWHERE_TO_RUN,
            HERON.insta().then(DODGE),
            STONEWALL_BRACER_1.insta().then(DODGE),
            TRY_FOCUSING_EH,
            LIONESS_OF_GLORY,
            FIRE_KISSED_GLORY,
            FOEBREAKER,
            MA1,
            MA2,
            FIRESTRIKE,
            WOLFS_CLAW,
            DANCE_WITH_THE_WOLF_CLIMAX,
            STAND_BY_ME_WARRIOR,
        ]]
    },
    ..LOADOUT
};
