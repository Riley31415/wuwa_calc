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

const LUPA_ACTION: Action = Action { element: FUSION, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..LUPA_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static FERAL_FANG_READY: Gear =
    Gear { name: "Lupa: Feral Fang Ready", duration: Duration::Frames(60 * 8), lost_on_swap: true, ..BUFF };
static FOEBREAKER_READY: Gear = Gear { name: "Lupa: Foebreaker Ready", ..BUFF };
static WILD_HUNT: Gear = Gear { name: "Lupa: Wild Hunt", ..BUFF };
static BURNING_MATCHPOINT: Gear = Gear {
    name: "Lupa: Burning Matchpoint",
    duration: Duration::Frames(60 * 12),
    on_hit: Some(|f| {
        if let Some(hit) = f.hit()
            && f.is_type(BASIC)
        {
            f.add_gain(&Gain { forte: [5.0 * hit.gives[2], 0.0, 0.0], ..GAIN });
        }
    }),
    lost_on: Some(Trigger::Action(&[&DANCE_WITH_THE_WOLF, &DANCE_WITH_THE_WOLF_CLIMAX])),
    ..BUFF
};

static BA1: Action = Action {
    label: "Flaming Star 1",
    plays: &[play(M1207, "1207101 AM_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Flaming Star 2",
    plays: &[play(M1207, "1207102 AM_Attack02")],
    after: &[&BA1, &DC, &STARFALL, &SHEWOLFS_HUNT, &FERAL_FANG],
    cast_position: GROUNDED,
    also: &[Input::SwapIn],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Flaming Star 3",
    plays: &[play(M1207, "1207103 AM_Attack03")],
    after: &[&BA2],
    cast_position: GROUNDED,
    end_position: MIDAIR,
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Flaming Star 4",
    plays: &[play(M1207, "1207104 AM_Attack04")],
    after: &[&BA3],
    cast_position: GROUNDED,
    ..BASIC_ATTACK
};
static STARFALL: Action = Action {
    label: "Flaming Star: Starfall",
    plays: &[play(M1207, "1207802 AM_DownAttack_End_Extra")],
    after: &[&PLUNGE],
    cast_position: GROUNDED,
    ..BASIC_ATTACK
};
static PLUNGE: Action = Action {
    label: "Flaming Star: Plunge",
    plays: &[play(M1207, "1207201 AM_DownAttack_Start"), play(M1207, "1207201 AM_DownAttack_End midair")],
    after: &[&MA3],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    input_priority: None,
    bullets: &[
        Bullet { at: At::Hit(1), gives: &[(Kind::Forte1, 125.0)], ..BULLET },
        Bullet { at: At::Hit(2), gives: &[(Kind::Forte1, 250.0)], ..BULLET },
        Bullet { at: At::Hit(3), gives: &[(Kind::Forte1, 125.0)], ..BULLET },
    ],
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Flaming Star",
    cast: Cast::DodgeCounter,
    plays: &[play(M1207, "1207301 AM_LimitAttack")],
    ..LUPA_ACTION
};
static MA1: Action = Action {
    label: "Flaming Star 1",
    plays: &[play(M1207, "1207401 AM_AirAttack01")],
    cast_position: MIDAIR,
    also: &[Input::SwapIn],
    input_priority: None,
    ..BASIC_ATTACK
};
static MA2: Action = Action {
    label: "Flaming Star 2",
    plays: &[play(M1207, "1207402 AM_AirAttack02")],
    after: &[&MA1],
    cast_position: MIDAIR,
    ..BASIC_ATTACK
};
static MA3: Action = Action {
    label: "Flaming Star 3",
    plays: &[play(M1207, "1207403 AM_AirAttack03_Start"), play(M1207, "1207403 AM_AirAttack03_End midair")],
    after: &[&MA2, &TRY_FOCUSING_EH],
    cast_position: MIDAIR,
    ..BASIC_ATTACK
};

static HA: Action =
    Action { label: "Flaming Star", cast: Cast::Heavy, plays: &[play(M1207, "1207501 AM_Attack05")], ..LUPA_ACTION };
const FOR_WOLFAITH: &[(Kind, f64)] = &[(Kind::Forte1, -5000.0), (Kind::Forte2, 1.0)];
static FIRESTRIKE: Action = Action {
    label: "Firestrike",
    kind: Some(HEAVY),
    plays: &[play(M1207, "1207404 AM_AirAttack03SP_Start"), play(M1207, "1207404 AM_AirAttack03SP_End midair")],
    input_priority: Some(2),
    after: &[&MA2, &TRY_FOCUSING_EH],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    needs: &[Need::Least(Bar::Forte1, 5000.0)],
    casts: FOR_WOLFAITH,
    ..BASIC_ATTACK
};
static WOLFS_GNAWING: Action = Action {
    label: "Wolf's Gnawing",
    cast: Cast::Heavy,
    plays: &[play(M1207, "1207511 AM_Attack06")],
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, 5000.0)],
    casts: FOR_WOLFAITH,
    ..LUPA_ACTION
};
static WOLFS_CLAW: Action = Action {
    label: "Wolf's Claw",
    cast: Cast::Heavy,
    plays: &[play(M1207, "1207512 AM_Attack07")],
    input_priority: Some(2),
    cast_position: GROUNDED,
    needs: &[Need::Least(Bar::Forte1, 5000.0), Need::Least(Bar::Forte2, 1.0)],
    casts: FOR_WOLFAITH,
    ..LUPA_ACTION
};

const HUNT_SKILL: Action =
    Action { cast: Cast::Skill, bullets: &[Bullet { at: At::Effect(Kind::Forte1), ..BULLET }], ..LUPA_ACTION };
static SHEWOLFS_HUNT: Action = Action {
    label: "Shewolf's Hunt",
    plays: &[play(M1207, "1207601 AM_Skill01")],
    gear: Gear {
        at_cast: &[Change { gives: &[own(&FERAL_FANG_READY)], ..CHANGE }],
        at_hit: &[Change { gives: &[enemy(&LUPA_MARK)], ..CHANGE }],
        ..BUFF
    },
    ..HUNT_SKILL
};
static FERAL_FANG: Action = Action {
    label: "Feral Fang",
    plays: &[play(M1207, "1207602 AM_Skill02")],
    input_priority: Some(1),
    holds: &[&FERAL_FANG_READY],
    gear: Gear { at_cast: &[Change { takes: &[own(&FERAL_FANG_READY)], ..CHANGE }], ..BUFF },
    ..HUNT_SKILL
};
static LUPA_MARK: Gear = Gear {
    name: "Lupa: Mark",
    duration: Duration::Frames(60 * 8),
    stats: &[(MulMv, 50.0, ANY)],
    when: Trigger::Action(&[&FERAL_FANG]),
    at_end: &[Change {
        when: Trigger::Action(&[&FERAL_FANG, &FIRE_KISSED_GLORY]),
        takes: &[enemy(&LUPA_MARK)],
        ..CHANGE
    }],
    ..BUFF
};

static FIRE_KISSED_GLORY: Action = Action {
    label: "Fire-Kissed Glory",
    cast: Cast::Liberation,
    plays: &[play(M1207, "1207901 AM_Burst01")],
    end_position: GROUNDED,
    casts: &[(Kind::Forte1, 15000.0)],
    empties: [true, true, false],
    gear: Gear {
        at_cast: &[Change { takes: &[team(&PACK_HUNT)], gives: &[team(&PACK_HUNT), own(&FOEBREAKER_READY)], ..CHANGE }],
        ..BUFF
    },
    ..LUPA_ACTION
};
static FOEBREAKER: Action = Action {
    label: "Foebreaker",
    cast: Cast::Skill,
    node: Node::Liberation,
    plays: &[play(M1207, "1207610 AM_Skill01_Sp")],
    also: &[Input::Basic],
    end_position: MIDAIR,
    input_priority: Some(10),
    after: &[&FIRE_KISSED_GLORY],
    holds: &[&FOEBREAKER_READY],
    gear: Gear {
        at_cast: &[Change { takes: &[own(&FOEBREAKER_READY)], gives: &[own(&BURNING_MATCHPOINT)], ..CHANGE }],
        ..BUFF
    },
    ..LUPA_ACTION
};

const DANCE: Action = Action {
    cast: Cast::Skill,
    kind: Some(LIBERATION),
    node: Node::Forte,
    needs: &[Need::Least(Bar::Forte2, 2.0)],
    casts: &[(Kind::Forte2, -2.0)],
    // The data's cast empties Wolflame, which it keeps.
    renames: &[(Kind::Forte1, None)],
    gear: Gear { at_cast: &[Change { gives: &[team(&SET_THE_ARENA_ABLAZE_READY)], ..CHANGE }], ..BUFF },
    ..LUPA_ACTION
};
static DANCE_WITH_THE_WOLF: Action = Action {
    label: "Dance With the Wolf",
    plays: &[play(M1207, "1207513 AM_Skill02_Spts")],
    input_priority: Some(1),
    ..DANCE
};
static DANCE_WITH_THE_WOLF_CLIMAX: Action = Action {
    label: "Dance With the Wolf: Climax",
    plays: &[play(M1207, "1207612 AM_Skill02_Sp_Ultra")],
    input_priority: Some(11),
    holds: &[&BURNING_MATCHPOINT],
    ..DANCE
};
static SET_THE_ARENA_ABLAZE: Action = Action {
    label: "Forte Skill - Set the Arena Ablaze",
    kind: Some(SKILL),
    node: Node::Forte,
    plays: &[play(M1207, "1207902 AM_Skill02_Exit"), play(M1207, "1207902 AM_Skill02_Exit_End")],
    input: Some(Input::Auto),
    ..LUPA_ACTION
};
static SET_THE_ARENA_ABLAZE_READY: Gear = Gear {
    name: "Lupa: Set the Arena Ablaze",
    duration: Duration::Frames(60 * 8),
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
    cast: Cast::Intro,
    plays: &[play(M1207, "1207800 AM_SkillQTE")],
    lacks: &[&WILD_HUNT],
    end_position: MIDAIR,
    ..LUPA_ACTION
};
static NOWHERE_TO_RUN: Action = Action {
    label: "Nowhere to Run!",
    cast: Cast::Intro,
    kind: Some(LIBERATION),
    plays: &[play(M1207, "1207801 AM_SkillQte_Sp")],
    holds: &[&WILD_HUNT],
    gear: Gear {
        every_cast: Some(|f| {
            f.revoke_on(f.team(), &WILD_HUNT);
            if !f.is_held(&S6) {
                f.revoke_on(f.team(), &PACK_HUNT);
                f.revoke_on(f.team(), &GLORY);
            }
        }),
        ..BUFF
    },
    ..LUPA_ACTION
};
static STAND_BY_ME_WARRIOR: Action = Action {
    label: "Stand by Me, Warrior",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[qte(&LUPA_OUTRO)], ..CHANGE }], ..BUFF },
    ..LUPA_ACTION
};

fn fusion_count(f: &Fight) -> i32 {
    f.members.iter().filter(|m| m.resonator.element == FUSION).count() as i32
}
const ALL_FUSION: Trigger = Trigger::If(|f| fusion_count(f) >= 3);
const LUPA_HAS_S3: Trigger = Trigger::If(|f| f.holds(f.member_of(&LUPA_RESONATOR), &S3));
static PACK_HUNT: Gear = Gear {
    name: "Lupa: Pack Hunt",
    max_stacks: 3,
    duration: Duration::Frames(60 * 35),
    stats: &[(BonusAtk, 6.0, ANY)],
    per_stack: true,
    pays: &[
        Pay { stats: &[(DmgBonus, 10.0, FUSION)], ..PAY },
        Pay { when: ALL_FUSION, stats: &[(DmgBonus, 10.0, FUSION)], ..PAY },
        Pay {
            when: Trigger::All(&[Trigger::Not(&ALL_FUSION), LUPA_HAS_S3]),
            stats: &[(DmgBonus, 10.0, FUSION)],
            by: Some(&S3),
            ..PAY
        },
    ],
    grants: &[Change { when: Trigger::If(|f| f.press.input == Input::Intro), gives: &[team(&PACK_HUNT)], ..CHANGE }],
    ..BUFF
};
static GLORY: Gear = Gear {
    name: "Lupa: Glory",
    shows: Shows::By(|_, fusion| format!("Lupa: Glory ({fusion} Fusion)")),
    max_stacks: 3,
    duration: Duration::Frames(60 * 35),
    apply: Some(|f, row| {
        if LUPA_HAS_S3.met(f) {
            row.credit(&S3, |row| row.add(ResIgnore, 15.0, FUSION));
        } else {
            row.add(ResIgnore, if f.stacks >= 3 { 15.0 } else { 3.0 * f.stacks as f64 }, FUSION);
        }
    }),
    ..BUFF
};
static LUPA_OUTRO: Gear = Gear {
    name: "Lupa: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 20.0, FUSION), (Amp, 25.0, BASIC)],
    lost_on_swap: true,
    ..BUFF
};
static WILDFIRE_BANNER: Gear = Gear {
    name: "Lupa: Wildfire Banner",
    duration: Duration::Frames(60 * 8),
    stats: &[(BonusAtk, 12.0, ANY)],
    lost_after: Some(Trigger::Action(&[&SET_THE_ARENA_ABLAZE])),
    ..BUFF
};

static INHERENT_1: Gear = Gear { name: "Inherent: Remember My Name", ..PIECE };
static INHERENT_2: Gear = Gear {
    name: "Inherent: Applause of Victory",
    on_cast: Some(|f| {
        if f.runs(&FIRE_KISSED_GLORY) {
            f.revoke_on(f.team(), &GLORY);
            f.apply_on(f.team(), &GLORY, fusion_count(f));
        }
    }),
    ..PIECE
};

static NAMELESS_ONE: Gear = Gear {
    name: "Lupa S1: Behold the Nameless One",
    duration: Duration::Frames(60 * 10),
    stats: &[(CritRate, 20.0, ANY)],
    ..BUFF
};
static S1: Gear = Gear {
    name: "Lupa S1: Behold the Nameless One",
    grants: &[Change { when: Trigger::Action(&[&FIRE_KISSED_GLORY]), gives: &[own(&NAMELESS_ONE)], ..CHANGE }],
    at_hit: &[Change { when: Trigger::Action(&[&FIRE_KISSED_GLORY]), gains: concerto(1000.0), ..CHANGE }],
    ..PIECE
};
static HER_HUNTING_FIELD: Gear = Gear {
    name: "Lupa S2: Every Ground, Her Hunting Field",
    max_stacks: 2,
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 20.0, FUSION)],
    per_stack: true,
    ..BUFF
};
static S2: Gear = Gear {
    name: "Lupa S2: Every Ground, Her Hunting Field",
    at_cast: &[Change {
        when: Trigger::Action(&[&FIRE_KISSED_GLORY, &WOLFS_GNAWING, &WOLFS_CLAW, &FIRESTRIKE]),
        gives: &[team(&HER_HUNTING_FIELD)],
        ..CHANGE
    }],
    ..PIECE
};
static S3: Gear = Gear {
    name: "Lupa S3: Wolflame Howls in Her Wake",
    stats: &[(MulMv, 100.0, ANY)],
    when: Trigger::Action(&[&NOWHERE_TO_RUN]),
    ..PIECE
};
static S4: Gear = Gear {
    name: "Lupa S4: High and Aflame Is Her Banner",
    stats: &[(MulMv, 125.0, ANY)],
    when: Trigger::Action(&[&DANCE_WITH_THE_WOLF_CLIMAX]),
    ..PIECE
};
static THUNDEROUS_TRIUMPH: Gear = Gear {
    name: "Lupa S5: Embrace the Thunderous Triumph",
    duration: Duration::Frames(60 * 10),
    stats: &[(DmgBonus, 15.0, LIBERATION)],
    ..BUFF
};
static S5: Gear = Gear {
    name: "Lupa S5: Embrace the Thunderous Triumph",
    at_cast: &[Change {
        when: Trigger::Action(&[&TRY_FOCUSING_EH, &NOWHERE_TO_RUN]),
        gives: &[own(&THUNDEROUS_TRIUMPH)],
        ..CHANGE
    }],
    ..PIECE
};
static S6: Gear = Gear {
    name: "Lupa S6: To the Brightest Flaming Star",
    stats: &[(DefPen, 30.0, ANY)],
    when: Trigger::Action(&[&DANCE_WITH_THE_WOLF_CLIMAX, &FIRE_KISSED_GLORY, &NOWHERE_TO_RUN]),
    at_hit: &[Change {
        when: Trigger::Action(&[&FERAL_FANG]),
        gains: Some(Gain { forte: [10000.0, 0.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Lupa: Talents", stats: &[(CritRate, 8.0, ANY), (BonusAtk, 11.9999997, ANY)], ..PIECE };
// static MATRIX_TEAM: Gear = Gear {
//     name: "Lupa: Matrix Buff",
//     duration: Duration::Frames(60 * 30),
//     stats: &[(DmgBonus, 20.0, FUSION)],
//     ..BUFF
// };
// static MATRIX: Gear = Gear {
//     name: "Lupa: Matrix Buff",
//     stats: matrix_stats!(20.0),
//     at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&MATRIX_TEAM)], ..CHANGE }],
//     ..PIECE
// };
pub static LUPA_RESONATOR: Resonator = Resonator {
    id: 1207,
    name: "Lupa",
    element: FUSION,
    weapon: WeaponType::Broadblade,
    body: Body::FemaleM,
    // matrix: Some(&MATRIX),
    stats: &[(BaseHp, 11912.5, ANY), (BaseAtk, 387.5, ANY), (BaseDef, 1185.5534, ANY)],
    gear: Gear {
        name: "Lupa",
        every_cast: Some(|f| {
            if f.press.input == Input::Intro && f.team_stacks(&PACK_HUNT) == 2 {
                f.apply_on(f.team(), &WILD_HUNT, 1);
            }
        }),
        on_cast: Some(|f| {
            if !f.runs_any(&[&MA2, &MA3, &FIRESTRIKE])
                && let Some(stage) = [&MA1, &MA2].into_iter().find(|a| f.after(a))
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
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [10000.0, 2.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA3,
        &BA4,
        &STARFALL,
        &PLUNGE,
        &DC,
        &MA1,
        &MA2,
        &MA3,
        &HA,
        &FIRESTRIKE,
        &WOLFS_GNAWING,
        &WOLFS_CLAW,
        &SHEWOLFS_HUNT,
        &FERAL_FANG,
        &FOEBREAKER,
        &FIRE_KISSED_GLORY,
        &DANCE_WITH_THE_WOLF,
        &DANCE_WITH_THE_WOLF_CLIMAX,
        &TRY_FOCUSING_EH,
        &NOWHERE_TO_RUN,
        &STAND_BY_ME_WARRIOR,
    ],
    ..RESONATOR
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
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
