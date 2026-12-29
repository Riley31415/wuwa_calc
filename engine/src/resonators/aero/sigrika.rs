use crate::buffs::B1412;
use crate::echoes::lahairoi::{NAMELESS_EXPLORER, NAMELESS_EXPLORER_MAINSLOT, SOUND_OF_TRUE_NAME};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::gauntlet::SOLSWORN_CIPHERS;
use crate::weapons::standard::{ABYSS_SURGES, PULSATION_BRACER};

const SIGRIKA_ACTION: Action = Action { renames: &[(Forte2, Kind::None)], ..ACTION };
const BASIC_ATTACK: Action = Action { input_priority: 2, ..SIGRIKA_ACTION };
const MARK: Bullet = Bullet { element: NONE, kind: NONE, ..BULLET };

static DECIPHER: Effect = Effect {
    name: "Sigrika: Decipher",
    rows: rows(&[buff(1412003999), buff(1412003998)]),
    duration: B1412.lasts(1412003999),
    lost_on_swap: true,
    lost_at_cast: Trigger::Action(RUNE_PRESSES),
    ..BUFF
};
static CONVERGENT: Effect =
    Effect { name: "Sigrika: Convergent", rows: rows(&[buff(1412301005)]), duration: B1412.lasts(1412301005), ..BUFF };
static DIVERGENT: Effect =
    Effect { name: "Sigrika: Divergent", rows: rows(&[buff(1412401001)]), duration: B1412.lasts(1412401001), ..BUFF };

// A packed word: bits 0-7 are four 2-bit slots, left to right; bit 8 is always set, so an empty one is still held.
static RUNES: Effect = Effect {
    name: "Sigrika: Runes",
    rows: rows(&[
        tag(-1024251437),
        tag(-1507283505),
        tag(2061268015),
        tag(1811296088),
        tag(1776983819),
        tag(1539739062),
        tag(-1024386384),
        tag(14710215),
        tag(146581603),
        tag(1138767107),
        tag(-28863205),
        tag(-1327297476),
        tag(237349685),
        tag(1007378404),
        tag(382975799),
        tag(227367423),
    ]),
    shows: Shows::Slots("-TAF", 4),
    max_stacks: 0x1ff,
    ..BUFF
};
const TRUST: i32 = 1;
const ANSWER: i32 = 2;
const FULL_STOP: i32 = 3;
static OUTBURST_READY: Effect =
    Effect { rows: rows(&[buff(1412666011), buff(1412666012), buff(1412666015), buff(1412666016)]), ..BUFF };
static SOLISKIN_READY: Effect = Effect { rows: rows(&[buff(1412666013), buff(1412666017)]), ..BUFF };
static CHAIN_WHIP_READY: Effect = Effect { rows: rows(&[buff(1412666010), buff(1412666014)]), ..BUFF };

// Where the first pair that is not spent starts, and its two Runes.
fn open_pair(word: i32) -> (i32, i32, i32) {
    let full_stops = (0..4).take_while(|n| (word >> (2 * n)) & 3 == FULL_STOP).count() as i32;
    let at = 2 * full_stops;
    (at, (word >> at) & 3, (word >> (at + 2)) & 3)
}
fn ready_of(word: i32) -> Option<E> {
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
fn spend_runes(f: &mut Fight, ready: E, follow: &'static Action) {
    let word = f.stacks_of(&RUNES);
    if !ready_of(word).is_some_and(|r| std::ptr::eq(r, ready)) {
        return;
    }
    set_runes(f, word | (0xf << open_pair(word).0));
    f.gain(&[(Forte1, -2.0)]);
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
const NO_ROOM: &[(Kind, f64)] = &[(Forte1, -1.0)];
fn gain_rune(f: &mut Fight, kind: i32) {
    if !push_rune(f, kind) {
        f.gain(NO_ROOM);
    }
}
fn gain_two(f: &mut Fight, doubler: E, kind: i32, extra: i32) {
    let doubles = f.is_held(doubler);
    if doubles {
        f.revoke(doubler);
    } else {
        f.gain(NO_ROOM);
    }
    gain_rune(f, kind);
    if doubles {
        gain_rune(f, extra);
    }
}

const ONE_RUNE: Bullet = Bullet { at: At::Hit(1), gives: &[(Forte1, 1.0)], ..BULLET };
const TWO_RUNES: Bullet = Bullet { gives: &[(Forte1, 2.0)], ..ONE_RUNE };
const GAINS_TRUST: &[Bullet] = &[Bullet { on_hit: Some(|f| gain_rune(f, TRUST)), ..ONE_RUNE }];
const GAINS_ANSWER: &[Bullet] = &[Bullet { on_hit: Some(|f| gain_rune(f, ANSWER)), ..ONE_RUNE }];
const TRUST_CONVERGENT: &[Bullet] = &[Bullet { on_hit: Some(|f| gain_two(f, &CONVERGENT, TRUST, TRUST)), ..TWO_RUNES }];
const TRUST_DIVERGENT: &[Bullet] = &[Bullet { on_hit: Some(|f| gain_two(f, &DIVERGENT, TRUST, ANSWER)), ..TWO_RUNES }];
const ANSWER_CONVERGENT: &[Bullet] =
    &[Bullet { on_hit: Some(|f| gain_two(f, &CONVERGENT, ANSWER, ANSWER)), ..TWO_RUNES }];
const ANSWER_DIVERGENT: &[Bullet] = &[Bullet { on_hit: Some(|f| gain_two(f, &DIVERGENT, ANSWER, TRUST)), ..TWO_RUNES }];
const DECIPHERING: &[E] = &[&DECIPHER];
const IN_CONVERGENT: &[E] = &[&DECIPHER, &CONVERGENT];
const IN_DIVERGENT: &[E] = &[&DECIPHER, &DIVERGENT];
const HALF_FULL: Need = Need::Least(Forte2, 50.0);
const NOT_FULL: Need = Need::Most(Forte2, 99.0);

static BA1: Action = Action {
    label: "One, Two, Three 1",
    plays: &[play(M1412, "1412001 AM_Attack01")],
    cast_position: Grounded,
    lacks: DECIPHERING,
    also: &[Input::SwapIn],
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA: Action = Action {
    label: "One, Two, Three Plunge",
    plays: &[play(M1412, "1412501 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    input_priority: 0,
    ..BASIC_ATTACK
};
static MIDAIR_COUNTER: Action = Action {
    label: "One, Two, Three (Mid-Air)",
    plays: &[play(M1412, "1412603 AM_DodgeAirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..SIGRIKA_ACTION
};
static DC: Action = Action {
    label: "One, Two, Three",
    plays: &[play(M1412, "1412601 AM_Dodgeatk")],
    cast_position: Grounded,
    ..SIGRIKA_ACTION
};
static HA: Action = Action {
    label: "One, Two, Three",
    plays: &[play(M1412, "1412201 AM_Skill_2")],
    cast_position: Grounded,
    ..SIGRIKA_ACTION
};
const BA2_DEF: Action =
    Action { label: "One, Two, Three 2", plays: &[play(M1412, "1412002 AM_Attack02")], ..BASIC_ATTACK };
static BA2: Action =
    Action { cast_position: Grounded, after: &[&BA1, &HA, &MA, &MIDAIR_COUNTER, &SOLSWORN_ETYMOLOGY], ..BA2_DEF };
static BA2_START: Action = Action {
    form_of: Some(&BA2),
    cast_position: Grounded,
    lacks: DECIPHERING,
    needs: &[HALF_FULL],
    also: &[Input::SwapIn],
    input_priority: 1,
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

static RUNES_SPENT: Effect = Effect {
    rows: rows(&[tag(-692814213)]),
    duration: Duration::Frames(30),
    lost_at_cast: Trigger::If(|f| f.press.cast.is_dodge() || f.casting(Cast::TuneBreak)),
    ..BUFF
};
const SPENDS_RUNES: Effect = Effect { at_cast: &[Change { gives: &[own(&RUNES_SPENT)], ..CHANGE }], ..BUFF };
const ELUCIDATED_DEF: Action = Action {
    label: "Elucidated",
    plays: &[play(M1412, "1412005 AM_Attack04_burst")],
    cast_position: Grounded,
    effect: SPENDS_RUNES,
    ..SIGRIKA_ACTION
};
static ELUCIDATED: Action = Action { input_priority: 3, holds: DECIPHERING, bullets: GAINS_TRUST, ..ELUCIDATED_DEF };
static ELUCIDATED_CONVERGENT: Action = Action {
    label: "Elucidated (Convergent)",
    input_priority: 5,
    holds: IN_CONVERGENT,
    needs: &[NOT_FULL],
    bullets: TRUST_CONVERGENT,
    ..ELUCIDATED_DEF
};
static ELUCIDATED_DIVERGENT: Action = Action {
    label: "Elucidated (Divergent)",
    input_priority: 4,
    holds: IN_DIVERGENT,
    needs: &[NOT_FULL],
    bullets: TRUST_DIVERGENT,
    ..ELUCIDATED_DEF
};
const DECIPHER_COUNTER_DEF: Action = Action {
    label: "Decipher",
    plays: &[play(M1412, "1412602 AM_Dodgeatk_A5")],
    cast_position: Grounded,
    effect: SPENDS_RUNES,
    ..SIGRIKA_ACTION
};
static DECIPHER_COUNTER: Action =
    Action { input_priority: 11, holds: DECIPHERING, bullets: GAINS_TRUST, ..DECIPHER_COUNTER_DEF };
static DECIPHER_COUNTER_CONVERGENT: Action = Action {
    label: "Decipher (Convergent)",
    input_priority: 13,
    holds: IN_CONVERGENT,
    needs: &[NOT_FULL],
    bullets: TRUST_CONVERGENT,
    ..DECIPHER_COUNTER_DEF
};
static DECIPHER_COUNTER_DIVERGENT: Action = Action {
    label: "Decipher (Divergent)",
    input_priority: 12,
    holds: IN_DIVERGENT,
    needs: &[NOT_FULL],
    bullets: TRUST_DIVERGENT,
    ..DECIPHER_COUNTER_DEF
};

static BOOMY_BOOM: Action = Action {
    label: "BOOMY BOOM!",
    plays: &[play(M1412, "1412100 AM_Skill01")],
    cast_position: Grounded,
    ..SIGRIKA_ACTION
};
const BIG_BOOMY_BOOM_DEF: Action = Action {
    label: "BIG BOOMY BOOM!",
    plays: &[play(M1412, "1412101 AM_Attack02_wind")],
    effect: SPENDS_RUNES,
    cast_position: Grounded,
    ..SIGRIKA_ACTION
};
static BIG_BOOMY_BOOM: Action =
    Action { input_priority: 1, holds: DECIPHERING, bullets: GAINS_ANSWER, ..BIG_BOOMY_BOOM_DEF };
static BIG_BOOMY_BOOM_CONVERGENT: Action = Action {
    label: "BIG BOOMY BOOM! (Convergent)",
    input_priority: 3,
    holds: IN_CONVERGENT,
    needs: &[NOT_FULL],
    bullets: ANSWER_CONVERGENT,
    ..BIG_BOOMY_BOOM_DEF
};
static BIG_BOOMY_BOOM_DIVERGENT: Action = Action {
    label: "BIG BOOMY BOOM! (Divergent)",
    input_priority: 2,
    holds: IN_DIVERGENT,
    needs: &[NOT_FULL],
    bullets: ANSWER_DIVERGENT,
    ..BIG_BOOMY_BOOM_DEF
};
const SOLISKIN_TO_THE_AID_DEF: Action = Action {
    label: "Soliskin to the Aid",
    plays: &[play(M1412, "1412102 AM_Attack03_knife")],
    effect: SPENDS_RUNES,
    cast_position: Grounded,
    ..SIGRIKA_ACTION
};
static SOLISKIN_TO_THE_AID: Action = Action {
    input_priority: 4,
    holds: DECIPHERING,
    needs: &[HALF_FULL],
    bullets: GAINS_ANSWER,
    ..SOLISKIN_TO_THE_AID_DEF
};
static SOLISKIN_TO_THE_AID_CONVERGENT: Action = Action {
    label: "Soliskin to the Aid (Convergent)",
    input_priority: 6,
    holds: IN_CONVERGENT,
    needs: &[HALF_FULL, NOT_FULL],
    bullets: ANSWER_CONVERGENT,
    ..SOLISKIN_TO_THE_AID_DEF
};
static SOLISKIN_TO_THE_AID_DIVERGENT: Action = Action {
    label: "Soliskin to the Aid (Divergent)",
    input_priority: 5,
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
    input: Input::Basic,
    cast_priority: 2,
    cast: Cast::Basic,
    resolve: Some(|f, _| rune_form(f, [&ELUCIDATED, &ELUCIDATED_CONVERGENT, &ELUCIDATED_DIVERGENT])),
    ..ACTION
};
static ANY_DECIPHER_SKILL: Action = Action {
    label: "Decipher Skill Resolver",
    input: Input::Skill,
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

const RUNIC: Action = Action {
    node: Node::Forte,
    effect: Effect {
        on_cast: Some(|f| {
            if f.stacks_of(&SOLISKIN_VITALITY) < 30 {
                return;
            }
            spend_vitality(f, 30);
            if f.is_held(&S3) || f.stacks_of(&INNATE_GIFT) < 2 {
                f.apply(&INNATE_GIFT, 1);
            }
        }),
        ..BUFF
    },
    ..SIGRIKA_ACTION
};
const fn runic_hit(at: i32, bullet: &str) -> Bullet {
    let hit = play(M1412, bullet).hits[0];
    Bullet { at: At::Frame(at), commit: Some(0), mv: Some(hit.mv), gives: hit.gives, ..BULLET }
}
static RUNIC_OUTBURST: Action = Action {
    label: "Forte - Runic Outburst",
    element: AERO,
    kind: ECHO,
    scaling: Scaling::Atk,
    end_skill: Some(68),
    bullets: &[runic_hit(20, "bullet 141220241"), runic_hit(36, "bullet 141220242"), runic_hit(68, "bullet 141220243")],
    ..RUNIC
};
static RUNIC_CHAIN_WHIP: Action = Action {
    label: "Forte - Runic Chain Whip",
    element: AERO,
    kind: ECHO,
    scaling: Scaling::Atk,
    end_skill: Some(66),
    bullets: &[
        runic_hit(6, "bullet 141220271"),
        runic_hit(12, "bullet 141220271"),
        runic_hit(18, "bullet 141220271"),
        runic_hit(24, "bullet 141220271"),
        runic_hit(54, "bullet 141220272"),
        runic_hit(60, "bullet 141220272"),
        runic_hit(66, "bullet 141220272"),
    ],
    ..RUNIC
};
static RUNIC_SOLISKIN: Action = Action {
    label: "Forte - Runic Soliskin",
    element: AERO,
    kind: ECHO,
    scaling: Scaling::Atk,
    end_skill: Some(78),
    bullets: &[
        runic_hit(18, "bullet 141220281"),
        runic_hit(36, "bullet 141220282"),
        runic_hit(45, "bullet 141220282"),
        runic_hit(54, "bullet 141220282"),
        runic_hit(63, "bullet 141220282"),
        runic_hit(78, "bullet 141220283"),
    ],
    ..RUNIC
};
const RUNICS: &[&Action] = &[&RUNIC_OUTBURST, &RUNIC_CHAIN_WHIP, &RUNIC_SOLISKIN];

const SCHEMATA_HIT: Bullet = Bullet { at: At::Hit(1), gives: &[(Forte2, 50.0)], ..BULLET };
const SCHEMATA: Action = Action {
    label: "Schemata of Runes",
    cast_position: Grounded,
    node: Node::Forte,
    plays: &[play(M1412, "1412202 AM_SpSkill")],
    lacks: &[&RUNES_SPENT],
    input_priority: 2,
    needs: &[Need::Least(Forte1, 2.0)],
    effect: Effect {
        on_cast: Some(|f| {
            f.revoke(&VITALITY_SPENT);
            let vitality = f.stacks_of(&SOLISKIN_VITALITY);
            if (1..30).contains(&vitality) {
                spend_vitality(f, vitality);
            }
        }),
        ..BUFF
    },
    ..SIGRIKA_ACTION
};
static SCHEMATA_OF_RUNES: Action = Action { input_priority: 1, bullets: &[SCHEMATA_HIT], ..SCHEMATA };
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
    input: Input::BasicHold,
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
    node: Node::Forte,
    plays: &[play(M1412, "1412104 AM_Skill02")],
    needs: &[Need::Least(Forte2, 100.0)],
    casts: &[(Forte2, -100.0)],
    effect: Effect {
        on_cast: Some(|f| {
            let word = f.stacks_of(&RUNES);
            set_runes(f, (word & !0xff) | ((word & 0xff) >> open_pair(word).0));
        }),
        ..BUFF
    },
    cast_position: Grounded,
    ..SIGRIKA_ACTION
};
static WHERE_TRUST_LEADS_ME: Action = Action {
    label: "Where Trust Leads Me!",
    plays: &[play(M1412, "1412301 AM_Burst01")],
    effect: Effect { at_cast: &[Change { gives: &[own(&DIVERGENT)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..SIGRIKA_ACTION
};
static SOLSWORN_ETYMOLOGY: Action =
    Action { label: "Solsworn Etymology", plays: &[play(M1412, "1412401 AM_Skill_Qte")], ..SIGRIKA_ACTION };
static IN_THIS_VERY_MOMENT: Action = Action {
    label: "In This Very Moment",
    input: Input::SwapOut,
    cast: Cast::Outro,
    plays: &[play(M1412, "1412402 AM_OUT")],
    effect: Effect { on_cast: Some(|f| f.revoke(&SOLISKIN_ECHOES)), ..BUFF },
    ..SIGRIKA_ACTION
};

static BLESSING_OF_RUNES: Effect = Effect {
    name: "Sigrika: Blessing of Runes",
    rows: rows(&[buff(1412607003), buff(1412607004), buff(1412607010), buff(1412607011)]),
    max_stacks: 6,
    pays: &[
        Pay {
            when: Trigger::All(&[Trigger::Stacks(6), Trigger::Held(&SIGRIKA_RESONATOR.effect)]),
            stats: &[B1412.line(1412607010), B1412.line(1412607011)],
            ..PAY
        },
        Pay { when: Trigger::Active, stats: &[B1412.line(1412607003), B1412.line(1412607004)], per_stack: true, ..PAY },
    ],
    ..BUFF
};
static BLESSING_ECHOES: Effect = Effect { rows: rows(&[buff(1412607002), passive(1412607002)]), ..BUFF };
static INHERENT_2: Effect = Effect {
    name: "Inherent: True Names Aligned",
    rows: rows(&[buff(1412607001), buff(1412607005)]),
    every_cast: Some(|f| {
        if f.casting(Cast::Echo) && f.first_echo(&BLESSING_ECHOES) {
            f.apply_on(f.team(), &BLESSING_OF_RUNES, 1);
        }
    }),
    converts: &[Convert { over: 125.0, step: 1.0, per: 2.0, most: 50.0, to: (DmgBonus, ECHO), ..CONVERT }],
    ..PIECE
};
static INHERENT_1: Effect = Effect {
    name: "Inherent: True Names Invoked",
    rows: rows(&[buff(1412401003)]),
    at_cast: &[Change { when: Trigger::Action(&[&SOLSWORN_ETYMOLOGY]), gives: &[own(&CONVERGENT)], ..CHANGE }],
    ..PIECE
};

const PAYS_GIFT: Trigger = Trigger::Action(&[&RUNIC_CHAIN_WHIP, &RUNIC_OUTBURST, &RUNIC_SOLISKIN, &LEARN_MY_TRUE_NAME]);
const BEFORE_S3: Trigger = Trigger::Not(&Trigger::Held(&S3));
static INNATE_GIFT: Effect = Effect {
    name: "Sigrika: Innate Gift?",
    rows: rows(&[buff(1412999993), buff(1412603002), buff(1412606002), buff(1412606003)]),
    max_stacks: 4,
    pays: &[
        Pay { when: Trigger::All(&[PAYS_GIFT, BEFORE_S3]), stats: &[B1412.line(1412999993)], per_stack: true, ..PAY },
        Pay {
            when: Trigger::All(&[PAYS_GIFT, Trigger::Held(&S3)]),
            stats: &[B1412.line(1412603002)],
            per_stack: true,
            ..PAY
        },
        Pay {
            when: Trigger::All(&[PAYS_GIFT, Trigger::Held(&S6)]),
            stats: &[B1412.line(1412606002), B1412.line(1412606003)],
            per_stack: true,
            by: Some(&S6),
        },
    ],
    lost_at_cast: Trigger::All(&[Trigger::SwapOut, BEFORE_S3]),
    lost_at_end: Trigger::All(&[Trigger::Action(&[&LEARN_MY_TRUE_NAME]), BEFORE_S3]),
    ..BUFF
};
static SOLISKIN_VITALITY: Effect =
    Effect { name: "Sigrika: Soliskin Vitality", rows: rows(&[buff(1412999996)]), max_stacks: 60, ..BUFF };
fn spend_vitality(f: &mut Fight, vitality: i32) {
    f.remove(&SOLISKIN_VITALITY, vitality);
    f.apply(&VITALITY_SPENT, vitality / 10);
}
static VITALITY_SPENT: Effect = Effect {
    name: "Sigrika: Soliskin Vitality Spent",
    rows: rows(&[buff(1412999985), buff(1412999986), buff(1412999982)]),
    max_stacks: 3,
    pays: &[
        Pay {
            when: Trigger::All(&[Trigger::Action(RUNICS), Trigger::If(|f| f.stacks == 1)]),
            stats: &[B1412.line(1412999985)],
            ..PAY
        },
        Pay {
            when: Trigger::All(&[Trigger::Action(RUNICS), Trigger::If(|f| f.stacks == 2)]),
            stats: &[B1412.line(1412999986)],
            ..PAY
        },
        Pay { when: Trigger::All(&[Trigger::Action(RUNICS), Trigger::Stacks(3)]), stats: &[(MulMv, 50.0, ANY)], ..PAY },
    ],
    ..BUFF
};
static SOLISKIN_ECHOES: Effect = Effect { rows: rows(&[buff(1412999995), passive(1412999995)]), ..BUFF };

static S1: Effect = Effect {
    name: "Sigrika S1: The Gleam Meant for Radiance",
    when: Trigger::Action(RUNE_PRESSES),
    ..B1412.buff(sequence(1)).worn()
};
static S2: Effect = Effect {
    name: "Sigrika S2: The Bitterness Steeped in Hope",
    rows: rows(&[sequence(2), buff(1412602003)]),
    at_start: &[Change { gives: &[own(&DIVERGENT)], ..CHANGE }],
    when: Trigger::Action(&[&LEARN_MY_TRUE_NAME]),
    ..B1412.buff(sequence(2)).worn()
};
static S3: Effect = Effect { name: "Sigrika S3: I Flee, Yet I Seek", ..PIECE };
static S4: Effect = Effect {
    name: "Sigrika S4: I Lose, Yet I Gain",
    rows: rows(&[buff(1412604002)]),
    every_cast: Some(|f| {
        if f.casting(Cast::Echo) {
            f.apply_on(f.team(), &I_LOSE_YET_I_GAIN, 1);
        }
    }),
    ..PIECE
};
static I_LOSE_YET_I_GAIN: Effect = Effect { name: "Sigrika S4: I Lose, Yet I Gain", ..B1412.buff(1412604003) };
static S5: Effect = Effect {
    name: "Sigrika S5: Until Submerged by the Dark",
    when: Trigger::Action(&[&WHERE_TRUST_LEADS_ME]),
    ..B1412.buff(sequence(5)).worn()
};
static S6: Effect = Effect {
    name: "Sigrika S6: True Names Resurfaced, Rising in Light",
    rows: rows(&[buff(1412606008)]),
    stats: &[B1412.line(1412606008)],
    ..PIECE
};

static SIGRIKA_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Sigrika",
        at_start: &[Change { gives: &[own(&RUNES).n(1 << 8)], ..CHANGE }],
        every_cast: Some(|f| {
            if f.casting(Cast::Echo) && f.first_echo(&SOLISKIN_ECHOES) {
                f.apply(&SOLISKIN_VITALITY, 10);
            }
        }),
        ..PIECE
    },
    max_forte: Some([2.0, 100.0, 0.0]),
    ..resonator!(1412, "Sigrika")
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
