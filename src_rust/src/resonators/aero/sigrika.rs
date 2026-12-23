use crate::echoes::lahairoi::{NAMELESS_EXPLORER, NAMELESS_EXPLORER_MAINSLOT, SOUND_OF_TRUE_NAME};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::gauntlet::SOLSWORN_CIPHERS;
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

const SIGRIKA_ACTION: Action =
    Action { element: AERO, scaling: Scaling::Atk, renames: &[(Kind::Forte2, None)], ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(2), ..SIGRIKA_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);
const MARK: Bullet = Bullet { element: Some(ANY), kind: Some(ANY), ..BULLET };

static DECIPHER: Gear = Gear {
    name: "Sigrika: Decipher",
    duration: Duration::Frames(60 * 5),
    lost_on_swap: true,
    lost_on: Some(Trigger::Action(RUNE_PRESSES)),
    ..BUFF
};
static CONVERGENT: Gear = Gear { name: "Sigrika: Convergent", duration: Duration::Frames(60 * 20), ..BUFF };
static DIVERGENT: Gear = Gear { name: "Sigrika: Divergent", duration: Duration::Frames(60 * 20), ..BUFF };

// A packed word: bits 0-7 are four 2-bit slots, left to right; bit 8 is always set, so an empty one is still held.
static RUNES: Gear = Gear { name: "Sigrika: Runes", shows: Shows::Slots("-TAF", 4), max_stacks: 0x1ff, ..BUFF };
const TRUST: i32 = 1;
const ANSWER: i32 = 2;
const FULL_STOP: i32 = 3;
static OUTBURST_READY: Gear = BUFF;
static SOLISKIN_READY: Gear = BUFF;
static CHAIN_WHIP_READY: Gear = BUFF;

// Where the first pair that is not spent starts, and its two Runes.
fn open_pair(word: i32) -> (i32, i32, i32) {
    let full_stops = (0..4).take_while(|n| (word >> (2 * n)) & 3 == FULL_STOP).count() as i32;
    let at = 2 * full_stops;
    (at, (word >> at) & 3, (word >> (at + 2)) & 3)
}
fn ready_of(word: i32) -> Option<G> {
    match open_pair(word) {
        (8.., ..) | (_, 0, _) | (.., 0) => None,
        (_, a, b) if a != b => Some(&OUTBURST_READY),
        (_, TRUST, _) => Some(&CHAIN_WHIP_READY),
        _ => Some(&SOLISKIN_READY),
    }
}
fn set_runes(f: &mut Fight, word: i32) {
    f.hold(&RUNES, word);
    let ready = ready_of(word);
    for marker in [&OUTBURST_READY, &SOLISKIN_READY, &CHAIN_WHIP_READY] {
        match (ready.is_some_and(|r| std::ptr::eq(r, marker)), f.is_held(marker)) {
            (true, false) => f.apply(marker, 1),
            (false, true) => f.revoke(marker),
            _ => {}
        }
    }
}
fn spend_runes(f: &mut Fight, ready: G, follow: &'static Action) {
    let word = f.stacks_of(&RUNES);
    if !ready_of(word).is_some_and(|r| std::ptr::eq(r, ready)) {
        return;
    }
    set_runes(f, word | (0xf << open_pair(word).0));
    f.add_gain(&Gain { forte: [-2.0, 0.0, 0.0], ..GAIN });
    f.queue(follow);
}
fn push_rune(f: &mut Fight, kind: i32) -> bool {
    let word = f.stacks_of(&RUNES);
    let (at, a, b) = open_pair(word);
    if at >= 8 {
        return false;
    }
    let pair = match (a, b) {
        (0, _) => kind,
        (_, 0) => a | (kind << 2),
        _ => b | (kind << 2),
    };
    set_runes(f, (word & !(0xf << at)) | (pair << at));
    a == 0 || b == 0
}
// The hit's Forte already counts every Rune it may bank: one that finds no room takes its 1 back.
const NO_ROOM: Gain = Gain { forte: [-1.0, 0.0, 0.0], ..GAIN };
fn gain_rune(f: &mut Fight, kind: i32) {
    if !push_rune(f, kind) {
        f.add_gain(&NO_ROOM);
    }
}
fn gain_two(f: &mut Fight, doubler: G, kind: i32, extra: i32) {
    let doubles = f.is_held(doubler);
    if doubles {
        f.revoke(doubler);
    } else {
        f.add_gain(&NO_ROOM);
    }
    gain_rune(f, kind);
    if doubles {
        gain_rune(f, extra);
    }
}

const ONE_RUNE: Bullet = Bullet { at: At::Hit(1), gives: &[(Kind::Forte1, 1.0)], ..BULLET };
const TWO_RUNES: Bullet = Bullet { gives: &[(Kind::Forte1, 2.0)], ..ONE_RUNE };
const GAINS_TRUST: &[Bullet] = &[Bullet { on_hit: Some(|f| gain_rune(f, TRUST)), ..ONE_RUNE }];
const GAINS_ANSWER: &[Bullet] = &[Bullet { on_hit: Some(|f| gain_rune(f, ANSWER)), ..ONE_RUNE }];
const TRUST_CONVERGENT: &[Bullet] = &[Bullet { on_hit: Some(|f| gain_two(f, &CONVERGENT, TRUST, TRUST)), ..TWO_RUNES }];
const TRUST_DIVERGENT: &[Bullet] = &[Bullet { on_hit: Some(|f| gain_two(f, &DIVERGENT, TRUST, ANSWER)), ..TWO_RUNES }];
const ANSWER_CONVERGENT: &[Bullet] =
    &[Bullet { on_hit: Some(|f| gain_two(f, &CONVERGENT, ANSWER, ANSWER)), ..TWO_RUNES }];
const ANSWER_DIVERGENT: &[Bullet] = &[Bullet { on_hit: Some(|f| gain_two(f, &DIVERGENT, ANSWER, TRUST)), ..TWO_RUNES }];
const DECIPHERING: &[G] = &[&DECIPHER];
const IN_CONVERGENT: &[G] = &[&DECIPHER, &CONVERGENT];
const IN_DIVERGENT: &[G] = &[&DECIPHER, &DIVERGENT];
const HALF_FULL: Need = Need::Least(Bar::Forte2, 50.0);
const NOT_FULL: Need = Need::Most(Bar::Forte2, 99.0);

static BA1: Action = Action {
    label: "One, Two, Three 1",
    plays: &[play(M1412, "1412001 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: DECIPHERING,
    also: &[Input::SwapIn],
    input_priority: None,
    ..BASIC_ATTACK
};
static MA: Action = Action {
    label: "One, Two, Three Plunge",
    plays: &[play(M1412, "1412501 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    also: &[Input::SwapIn],
    input_priority: None,
    ..BASIC_ATTACK
};
static MIDAIR_COUNTER: Action = Action {
    label: "One, Two, Three (Mid-Air)",
    cast: Cast::DodgeCounter,
    plays: &[play(M1412, "1412603 AM_DodgeAirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..SIGRIKA_ACTION
};
static DC: Action = Action {
    label: "One, Two, Three",
    cast: Cast::DodgeCounter,
    plays: &[play(M1412, "1412601 AM_Dodgeatk")],
    cast_position: GROUNDED,
    ..SIGRIKA_ACTION
};
static HA: Action = Action {
    label: "One, Two, Three",
    cast: Cast::Heavy,
    plays: &[play(M1412, "1412201 AM_Skill_2")],
    ..SIGRIKA_ACTION
};
const BA2_DEF: Action =
    Action { label: "One, Two, Three 2", plays: &[play(M1412, "1412002 AM_Attack02")], ..BASIC_ATTACK };
static BA2: Action =
    Action { cast_position: GROUNDED, after: &[&BA1, &HA, &MA, &MIDAIR_COUNTER, &SOLSWORN_ETYMOLOGY], ..BA2_DEF };
static BA2_START: Action = Action {
    form_of: Some(&BA2),
    cast_position: GROUNDED,
    lacks: DECIPHERING,
    needs: &[HALF_FULL],
    also: &[Input::SwapIn],
    input_priority: Some(1),
    ..BA2_DEF
};
static BA3: Action = Action {
    label: "One, Two, Three 3",
    plays: &[play(M1412, "1412003 AM_Attack03")],
    after: &[&BA2, &BOOMY_BOOM],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "One, Two, Three 4",
    plays: &[play(M1412, "1412004 AM_Attack04")],
    after: &[&BA3, &DC],
    bullets: &[Bullet { at: At::Frame(60), at_hit: &[Change { gives: &[own(&DECIPHER)], ..CHANGE }], ..MARK }],
    ..BASIC_ATTACK
};

const ELUCIDATED_DEF: Action = Action {
    label: "Elucidated",
    cast: Cast::Basic,
    kind: Some(ECHO),
    plays: &[play(M1412, "1412005 AM_Attack04_burst")],
    ..SIGRIKA_ACTION
};
static ELUCIDATED: Action = Action {
    input_priority: Some(3),
    cast_position: GROUNDED,
    holds: DECIPHERING,
    bullets: GAINS_TRUST,
    ..ELUCIDATED_DEF
};
static ELUCIDATED_CONVERGENT: Action = Action {
    label: "Elucidated (Convergent)",
    input_priority: Some(5),
    holds: IN_CONVERGENT,
    needs: &[NOT_FULL],
    bullets: TRUST_CONVERGENT,
    ..ELUCIDATED_DEF
};
static ELUCIDATED_DIVERGENT: Action = Action {
    label: "Elucidated (Divergent)",
    input_priority: Some(4),
    holds: IN_DIVERGENT,
    needs: &[NOT_FULL],
    bullets: TRUST_DIVERGENT,
    ..ELUCIDATED_DEF
};
const DECIPHER_COUNTER_DEF: Action = Action {
    label: "Decipher",
    cast: Cast::DodgeCounter,
    kind: Some(ECHO),
    plays: &[play(M1412, "1412602 AM_Dodgeatk_A5")],
    ..SIGRIKA_ACTION
};
static DECIPHER_COUNTER: Action =
    Action { cast_position: GROUNDED, holds: DECIPHERING, bullets: GAINS_TRUST, ..DECIPHER_COUNTER_DEF };
static DECIPHER_COUNTER_CONVERGENT: Action = Action {
    label: "Decipher (Convergent)",
    input_priority: Some(12),
    holds: IN_CONVERGENT,
    needs: &[NOT_FULL],
    bullets: TRUST_CONVERGENT,
    ..DECIPHER_COUNTER_DEF
};
static DECIPHER_COUNTER_DIVERGENT: Action = Action {
    label: "Decipher (Divergent)",
    input_priority: Some(11),
    holds: IN_DIVERGENT,
    needs: &[NOT_FULL],
    bullets: TRUST_DIVERGENT,
    ..DECIPHER_COUNTER_DEF
};

static BOOMY_BOOM: Action =
    Action { label: "BOOMY BOOM!", cast: Cast::Skill, plays: &[play(M1412, "1412100 AM_Skill01")], ..SIGRIKA_ACTION };
const BIG_BOOMY_BOOM_DEF: Action = Action {
    label: "BIG BOOMY BOOM!",
    cast: Cast::Skill,
    kind: Some(ECHO),
    plays: &[play(M1412, "1412101 AM_Attack02_wind")],
    ..SIGRIKA_ACTION
};
static BIG_BOOMY_BOOM: Action = Action {
    input_priority: Some(1),
    cast_position: GROUNDED,
    holds: DECIPHERING,
    bullets: GAINS_ANSWER,
    ..BIG_BOOMY_BOOM_DEF
};
static BIG_BOOMY_BOOM_CONVERGENT: Action = Action {
    label: "BIG BOOMY BOOM! (Convergent)",
    input_priority: Some(3),
    holds: IN_CONVERGENT,
    needs: &[NOT_FULL],
    bullets: ANSWER_CONVERGENT,
    ..BIG_BOOMY_BOOM_DEF
};
static BIG_BOOMY_BOOM_DIVERGENT: Action = Action {
    label: "BIG BOOMY BOOM! (Divergent)",
    input_priority: Some(2),
    holds: IN_DIVERGENT,
    needs: &[NOT_FULL],
    bullets: ANSWER_DIVERGENT,
    ..BIG_BOOMY_BOOM_DEF
};
const SOLISKIN_TO_THE_AID_DEF: Action = Action {
    label: "Soliskin to the Aid",
    cast: Cast::Skill,
    kind: Some(ECHO),
    plays: &[play(M1412, "1412102 AM_Attack03_knife")],
    ..SIGRIKA_ACTION
};
static SOLISKIN_TO_THE_AID: Action = Action {
    input_priority: Some(4),
    cast_position: GROUNDED,
    holds: DECIPHERING,
    needs: &[HALF_FULL],
    bullets: GAINS_ANSWER,
    ..SOLISKIN_TO_THE_AID_DEF
};
static SOLISKIN_TO_THE_AID_CONVERGENT: Action = Action {
    label: "Soliskin to the Aid (Convergent)",
    input_priority: Some(6),
    holds: IN_CONVERGENT,
    needs: &[HALF_FULL, NOT_FULL],
    bullets: ANSWER_CONVERGENT,
    ..SOLISKIN_TO_THE_AID_DEF
};
static SOLISKIN_TO_THE_AID_DIVERGENT: Action = Action {
    label: "Soliskin to the Aid (Divergent)",
    input_priority: Some(5),
    holds: IN_DIVERGENT,
    needs: &[HALF_FULL, NOT_FULL],
    bullets: ANSWER_DIVERGENT,
    ..SOLISKIN_TO_THE_AID_DEF
};
const RUNE_PRESSES: &[&Action] = &[
    &ELUCIDATED,
    &DECIPHER_COUNTER,
    &BIG_BOOMY_BOOM,
    &SOLISKIN_TO_THE_AID,
    &ELUCIDATED_CONVERGENT,
    &DECIPHER_COUNTER_CONVERGENT,
    &BIG_BOOMY_BOOM_CONVERGENT,
    &SOLISKIN_TO_THE_AID_CONVERGENT,
    &ELUCIDATED_DIVERGENT,
    &DECIPHER_COUNTER_DIVERGENT,
    &BIG_BOOMY_BOOM_DIVERGENT,
    &SOLISKIN_TO_THE_AID_DIVERGENT,
];

fn rune_form(f: &Fight, [plain, convergent, divergent]: [&'static Action; 3]) -> Option<&'static Action> {
    Some(if f.forte(2) >= 100.0 {
        plain
    } else if f.is_held(&CONVERGENT) {
        convergent
    } else if f.is_held(&DIVERGENT) {
        divergent
    } else {
        plain
    })
}
static ANY_ELUCIDATED: Action = Action {
    label: "Elucidated Resolver",
    cast: Cast::Basic,
    resolve: Some(|f, _| rune_form(f, [&ELUCIDATED, &ELUCIDATED_CONVERGENT, &ELUCIDATED_DIVERGENT])),
    ..ACTION
};
static ANY_DECIPHER_SKILL: Action = Action {
    label: "Decipher Skill Resolver",
    cast: Cast::Skill,
    resolve: Some(|f, _| {
        rune_form(
            f,
            if f.forte(2) >= 50.0 {
                [&SOLISKIN_TO_THE_AID, &SOLISKIN_TO_THE_AID_CONVERGENT, &SOLISKIN_TO_THE_AID_DIVERGENT]
            } else {
                [&BIG_BOOMY_BOOM, &BIG_BOOMY_BOOM_CONVERGENT, &BIG_BOOMY_BOOM_DIVERGENT]
            },
        )
    }),
    ..ACTION
};

const RUNIC: Action = Action { node: Node::Forte, kind: Some(ECHO), ..SIGRIKA_ACTION };
const fn runic_hit(at: i32, mv: f64, gives: &'static [(Kind, f64)]) -> Bullet {
    Bullet { at: At::Frame(at), commit: Some(0), mv: Some(mv), gives, ..BULLET }
}
static RUNIC_OUTBURST: Action = Action {
    label: "Forte - Runic Outburst",
    end_skill: Some(68),
    bullets: &[
        runic_hit(20, 11767.0, &[(Kind::Energy, 200.0), (Kind::Concerto, 140.0), (Kind::Offtune, 4960.0)]),
        runic_hit(36, 20592.0, &[(Kind::Energy, 350.0), (Kind::Concerto, 245.0), (Kind::Offtune, 8680.0)]),
        runic_hit(68, 26475.0, &[(Kind::Energy, 450.0), (Kind::Concerto, 315.0), (Kind::Offtune, 11160.0)]),
    ],
    ..RUNIC
};
const WHIP_GAINS: &[(Kind, f64)] = &[(Kind::Energy, 125.0), (Kind::Concerto, 88.0), (Kind::Offtune, 3100.0)];
const LATE_WHIP_GAINS: &[(Kind, f64)] = &[(Kind::Energy, 167.0), (Kind::Concerto, 117.0), (Kind::Offtune, 4134.0)];
static RUNIC_CHAIN_WHIP: Action = Action {
    label: "Forte - Runic Chain Whip",
    end_skill: Some(66),
    bullets: &[
        runic_hit(6, 4970.0, WHIP_GAINS),
        runic_hit(12, 4970.0, WHIP_GAINS),
        runic_hit(18, 4970.0, WHIP_GAINS),
        runic_hit(24, 4970.0, WHIP_GAINS),
        runic_hit(54, 6626.0, LATE_WHIP_GAINS),
        runic_hit(60, 6626.0, LATE_WHIP_GAINS),
        runic_hit(66, 6626.0, LATE_WHIP_GAINS),
    ],
    ..RUNIC
};
const SOLISKIN_GAINS: &[(Kind, f64)] = &[(Kind::Energy, 150.0), (Kind::Concerto, 105.0), (Kind::Offtune, 3720.0)];
static RUNIC_SOLISKIN: Action = Action {
    label: "Forte - Runic Soliskin",
    end_skill: Some(78),
    bullets: &[
        runic_hit(18, 3976.0, &[(Kind::Energy, 100.0), (Kind::Concerto, 70.0), (Kind::Offtune, 2480.0)]),
        runic_hit(36, 5963.0, SOLISKIN_GAINS),
        runic_hit(45, 5963.0, SOLISKIN_GAINS),
        runic_hit(54, 5963.0, SOLISKIN_GAINS),
        runic_hit(63, 5963.0, SOLISKIN_GAINS),
        runic_hit(78, 11926.0, &[(Kind::Energy, 300.0), (Kind::Concerto, 210.0), (Kind::Offtune, 7440.0)]),
    ],
    ..RUNIC
};
const RUNICS: &[&Action] = &[&RUNIC_OUTBURST, &RUNIC_CHAIN_WHIP, &RUNIC_SOLISKIN];

const SCHEMATA_HIT: Bullet = Bullet { at: At::Hit(1), gives: &[(Kind::Forte2, 50.0)], ..BULLET };
const SCHEMATA: Action = Action {
    label: "Schemata of Runes",
    cast: Cast::Heavy,
    kind: Some(ECHO),
    node: Node::Forte,
    plays: &[play(M1412, "1412202 AM_SpSkill")],
    input_priority: Some(2),
    needs: &[Need::Least(Bar::Forte1, 2.0)],
    ..SIGRIKA_ACTION
};
static SCHEMATA_OF_RUNES: Action = Action { input_priority: Some(1), bullets: &[SCHEMATA_HIT], ..SCHEMATA };
static SCHEMATA_OUTBURST: Action = Action {
    label: "Schemata of Runes (Outburst)",
    holds: &[&OUTBURST_READY],
    bullets: &[
        SCHEMATA_HIT,
        Bullet { at: At::Frame(25), on_hit: Some(|f| spend_runes(f, &OUTBURST_READY, &RUNIC_OUTBURST)), ..MARK },
    ],
    ..SCHEMATA
};
static SCHEMATA_SOLISKIN: Action = Action {
    label: "Schemata of Runes (Soliskin)",
    holds: &[&SOLISKIN_READY],
    bullets: &[
        SCHEMATA_HIT,
        Bullet { at: At::Frame(31), on_hit: Some(|f| spend_runes(f, &SOLISKIN_READY, &RUNIC_SOLISKIN)), ..MARK },
    ],
    ..SCHEMATA
};
static SCHEMATA_CHAIN_WHIP: Action = Action {
    label: "Schemata of Runes (Chain Whip)",
    holds: &[&CHAIN_WHIP_READY],
    bullets: &[
        SCHEMATA_HIT,
        Bullet { at: At::Frame(35), on_hit: Some(|f| spend_runes(f, &CHAIN_WHIP_READY, &RUNIC_CHAIN_WHIP)), ..MARK },
    ],
    ..SCHEMATA
};
static ANY_SCHEMATA: Action = Action {
    label: "Schemata of Runes Resolver",
    cast: Cast::Heavy,
    resolve: Some(|f, _| {
        let ready = [&SCHEMATA_OUTBURST, &SCHEMATA_SOLISKIN, &SCHEMATA_CHAIN_WHIP];
        Some(ready.into_iter().find(|a| f.is_held(a.holds[0])).unwrap_or(&NO_PRESS))
    }),
    ..ACTION
};

static LEARN_MY_TRUE_NAME: Action = Action {
    label: "Learn My True Name",
    cast: Cast::Skill,
    kind: Some(ECHO),
    node: Node::Forte,
    plays: &[play(M1412, "1412104 AM_Skill02")],
    input: Some(Input::SkillHold),
    needs: &[Need::Least(Bar::Forte2, 100.0)],
    casts: &[(Kind::Forte2, -100.0)],
    gear: Gear {
        on_cast: Some(|f| {
            let word = f.stacks_of(&RUNES);
            set_runes(f, (word & !0xff) | ((word & 0xff) >> open_pair(word).0));
        }),
        ..BUFF
    },
    ..SIGRIKA_ACTION
};
static WHERE_TRUST_LEADS_ME: Action = Action {
    label: "Where Trust Leads Me!",
    cast: Cast::Liberation,
    kind: Some(ECHO),
    plays: &[play(M1412, "1412301 AM_Burst01")],
    gear: Gear { at_cast: &[Change { gives: &[own(&DIVERGENT)], ..CHANGE }], ..BUFF },
    ..SIGRIKA_ACTION
};
static SOLSWORN_ETYMOLOGY: Action = Action {
    label: "Solsworn Etymology",
    cast: Cast::Intro,
    plays: &[play(M1412, "1412401 AM_Skill_Qte")],
    ..SIGRIKA_ACTION
};
static IN_THIS_VERY_MOMENT: Action = Action {
    label: "In This Very Moment",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    plays: &[play(M1412, "1412402 AM_OUT")],
    gear: Gear { on_cast: Some(|f| f.revoke(&SOLISKIN_ECHOES)), ..BUFF },
    ..SIGRIKA_ACTION
};

static BLESSING_OF_RUNES: Gear = Gear {
    name: "Sigrika: Blessing of Runes",
    max_stacks: 6,
    pays: &[
        Pay {
            when: Trigger::All(&[Trigger::Stacks(6), Trigger::Held(&SIGRIKA_RESONATOR.gear)]),
            stats: &[(DmgBonus, 30.0, AERO), (DmgBonus, 30.0, ECHO)],
            ..PAY
        },
        Pay { when: Trigger::Active, stats: &[(DmgBonus, 3.0, AERO), (DmgBonus, 3.0, ECHO)], per_stack: true, ..PAY },
    ],
    ..BUFF
};
static BLESSING_ECHOES: Gear = BUFF;
static INHERENT_2: Gear = Gear {
    name: "Inherent: True Names Aligned",
    every_cast: Some(|f| {
        if f.casting(Cast::Echo) && f.first_echo(&BLESSING_ECHOES) {
            f.apply_on(f.team(), &BLESSING_OF_RUNES, 1);
        }
    }),
    convert: Some(|_, row| row.add(DmgBonus, (2.0 * (floored(row.get(ER)) - 125.0)).clamp(0.0, 50.0), ECHO)),
    ..PIECE
};
static INHERENT_1: Gear = Gear {
    name: "Inherent: True Names Invoked",
    grants: &[Change { when: Trigger::Action(&[&SOLSWORN_ETYMOLOGY]), gives: &[own(&CONVERGENT)], ..CHANGE }],
    ..PIECE
};

const PAYS_GIFT: Trigger = Trigger::Action(&[&RUNIC_CHAIN_WHIP, &RUNIC_OUTBURST, &RUNIC_SOLISKIN, &LEARN_MY_TRUE_NAME]);
const BEFORE_S3: Trigger = Trigger::Not(&Trigger::Held(&S3));
static INNATE_GIFT: Gear = Gear {
    name: "Sigrika: Innate Gift?",
    max_stacks: 4,
    pays: &[
        Pay { when: PAYS_GIFT, stats: &[(Amp, 30.0, ECHO)], per_stack: true, ..PAY },
        Pay {
            when: Trigger::All(&[PAYS_GIFT, Trigger::Held(&S6)]),
            stats: &[(Amp, 15.0, ANY), (DefIgnore, 7.5, ANY)],
            per_stack: true,
            by: Some(&S6),
        },
    ],
    lost_on: Some(Trigger::All(&[Trigger::SwapOut, BEFORE_S3])),
    lost_after: Some(Trigger::All(&[Trigger::Action(&[&LEARN_MY_TRUE_NAME]), BEFORE_S3])),
    ..BUFF
};
static SOLISKIN_VITALITY: Gear = Gear {
    name: "Sigrika: Soliskin Vitality",
    max_stacks: 60,
    at_cast: &[Change {
        when: Trigger::All(&[
            Trigger::Action(RUNICS),
            Trigger::Stacks(30),
            Trigger::If(|f| f.is_held(&S3) || f.stacks_of(&INNATE_GIFT) < 2),
        ]),
        gives: &[own(&INNATE_GIFT)],
        ..CHANGE
    }],
    apply: Some(|f, row| {
        if !f.runs_any(RUNICS) {
            return;
        }
        if f.stacks >= 30 {
            row.add(MulMv, 50.0, ANY);
        } else {
            row.add(Amp, 15.0 * (f.stacks / 10) as f64, ANY);
        }
    }),
    at_end: &[Change { when: Trigger::Action(RUNICS), takes: &[own(&SOLISKIN_VITALITY).n(30)], ..CHANGE }],
    ..BUFF
};
static SOLISKIN_ECHOES: Gear = BUFF;

static S1: Gear = Gear {
    name: "Sigrika S1: The Gleam Meant for Radiance",
    stats: &[(MulMv, 70.0, ANY)],
    when: Trigger::Action(RUNE_PRESSES),
    ..PIECE
};
static S2: Gear = Gear {
    name: "Sigrika S2: The Bitterness Steeped in Hope",
    at_start: &[Change { gives: &[own(&DIVERGENT)], ..CHANGE }],
    stats: &[(MulMv, 120.0, ANY)],
    when: Trigger::Action(&[&LEARN_MY_TRUE_NAME]),
    ..PIECE
};
static S3: Gear = Gear { name: "Sigrika S3: I Flee, Yet I Seek", ..PIECE };
static S4: Gear = Gear {
    name: "Sigrika S4: I Lose, Yet I Gain",
    every_cast: Some(|f| {
        if f.casting(Cast::Echo) {
            f.apply_on(f.team(), &I_LOSE_YET_I_GAIN, 1);
        }
    }),
    ..PIECE
};
static I_LOSE_YET_I_GAIN: Gear = Gear {
    name: "Sigrika S4: I Lose, Yet I Gain",
    duration: Duration::Frames(60 * 20),
    stats: &[(BonusAtk, 20.0, ANY)],
    ..BUFF
};
static S5: Gear = Gear {
    name: "Sigrika S5: Until Submerged by the Dark",
    stats: &[(MulMv, 30.0, ANY)],
    when: Trigger::Action(&[&WHERE_TRUST_LEADS_ME]),
    ..PIECE
};
static S6: Gear =
    Gear { name: "Sigrika S6: True Names Resurfaced, Rising in Light", stats: &[(DamageReduce, -30.0, ANY)], ..PIECE };

static TALENTS: Gear =
    Gear { name: "Sigrika: Talents", stats: &[(CritRate, 8.0, ANY), (BonusAtk, 11.9999997, ANY)], ..PIECE };
static SIGRIKA_RESONATOR: Resonator = Resonator {
    id: 1412,
    name: "Sigrika",
    element: AERO,
    weapon: WeaponType::Gauntlets,
    body: Body::FemaleMS,
    stats: &[(BaseHp, 10775.0, ANY), (BaseAtk, 437.5, ANY), (BaseDef, 1136.6646, ANY)],
    gear: Gear {
        name: "Sigrika",
        at_start: &[Change { gives: &[own(&RUNES).n(1 << 8)], ..CHANGE }],
        every_cast: Some(|f| {
            if f.casting(Cast::Echo) && f.first_echo(&SOLISKIN_ECHOES) {
                f.apply(&SOLISKIN_VITALITY, 10);
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [2.0, 100.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_START,
        &BA3,
        &BA4,
        &MA,
        &MIDAIR_COUNTER,
        &DC,
        &HA,
        &ELUCIDATED,
        &DECIPHER_COUNTER,
        &ELUCIDATED_CONVERGENT,
        &ELUCIDATED_DIVERGENT,
        &DECIPHER_COUNTER_CONVERGENT,
        &DECIPHER_COUNTER_DIVERGENT,
        &BOOMY_BOOM,
        &BIG_BOOMY_BOOM,
        &SOLISKIN_TO_THE_AID,
        &BIG_BOOMY_BOOM_CONVERGENT,
        &BIG_BOOMY_BOOM_DIVERGENT,
        &SOLISKIN_TO_THE_AID_CONVERGENT,
        &SOLISKIN_TO_THE_AID_DIVERGENT,
        &SCHEMATA_OF_RUNES,
        &SCHEMATA_OUTBURST,
        &SCHEMATA_SOLISKIN,
        &SCHEMATA_CHAIN_WHIP,
        &LEARN_MY_TRUE_NAME,
        &WHERE_TRUST_LEADS_ME,
        &SOLSWORN_ETYMOLOGY,
        &IN_THIS_VERY_MOMENT,
    ],
    ..RESONATOR
};

const SIGRIKA_LOADOUT: Loadout = Loadout {
    resonator: &SIGRIKA_RESONATOR,
    weapons: &[&SOLSWORN_CIPHERS, &PULSATION_BRACER, &ABYSS_SURGES],
    sets: &[five(&NAMELESS_EXPLORER_MAINSLOT, &SOUND_OF_TRUE_NAME)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Aero3, Main::ER3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::Er, Sub::AtkPct, Sub::FlatAtk, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Er, Sub::AtkPct, Sub::FlatAtk, Sub::Basic, Sub::Skill])
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
pub static SIGRIKA: Loadout = Loadout {
    id: 14121,
    rotations: |_| {
        let fast = rotation![
            SOLSWORN_ETYMOLOGY,
            NAMELESS_EXPLORER,
            BA2,
            BA3,
            BA4,
            ANY_ELUCIDATED,
            ANY_SCHEMATA,
            WHERE_TRUST_LEADS_ME,
            BA2_START,
            BA3,
            BA4,
            ANY_ELUCIDATED,
            ANY_SCHEMATA,
            LEARN_MY_TRUE_NAME,
        ];
        let boom = rotation![BOOMY_BOOM, BA3, BA4, ANY_ELUCIDATED];
        let outro = rotation![IN_THIS_VERY_MOMENT];
        vec![[fast.clone(), boom, outro.clone()].concat(), [fast, outro].concat()]
    },
    ..SIGRIKA_LOADOUT
};
pub static SIGRIKA_DOUBLE: Loadout = Loadout {
    id: 14122,
    rotations: |_| {
        vec![rotation![
            START_LAST,
            BA1.insta(),
            WHERE_TRUST_LEADS_ME,
            BOOMY_BOOM,
            BA3,
            BA4,
            ANY_ELUCIDATED.insta(),
            SWAP,
            SOLSWORN_ETYMOLOGY.in_last_slot(),
            NAMELESS_EXPLORER,
            ANY_SCHEMATA.commit(0),
            DODGE,
            BA2,
            BA3,
            BA4,
            ANY_DECIPHER_SKILL,
            BA2,
            BA3,
            BA4,
            ANY_ELUCIDATED,
            ANY_SCHEMATA,
            LEARN_MY_TRUE_NAME,
            WHERE_TRUST_LEADS_ME,
            BOOMY_BOOM,
            BA3,
            BA4,
            ANY_ELUCIDATED,
            IN_THIS_VERY_MOMENT,
        ]]
    },
    ..SIGRIKA_LOADOUT
};
