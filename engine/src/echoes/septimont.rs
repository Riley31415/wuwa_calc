use super::echo::*;
use crate::buffs::{B18, B20, B21, B22, B23, B6000167};
use crate::engine::prelude::*;
use crate::gear::{echo, echo_with, echoes, loaded, sonata};

echoes! {
    FALSE_SOVEREIGN_MAINSLOT [FALSE_SOVEREIGN] = echo_with(6000121, false_sovereign);
    MYA_MAINSLOT [MYA] = echo_with(6000160, mya);
    LIONESS_OF_GLORY_MAINSLOT [LIONESS_OF_GLORY] = echo(6000114);
    CORROSAURUS_MAINSLOT [CORROSAURUS] = echo(6000120);
    FENRICO_MAINSLOT [FENRICO] = echo(6000116);
    THRENODIAN_LEVIATHAN_MAINSLOT [THRENODIAN_LEVIATHAN] =
        echo_with(6000167, threnodian_leviathan);
}

loaded! { Sonata:
    DREAM_OF_THE_LOST = sonata(19, DREAM_OF_THE_LOST_THREE);
    COV = sonata(20, CROWN_OF_VALOR_THREE);
    CLAWPRINT = sonata(18, CLAWPRINT_FIVE);
    FLAMEWING_SHADOW = sonata(22, FLAMEWING_SHADOW_THREE);
    LAW_OF_HARMONY = sonata(21, LAW_OF_HARMONY_THREE);
    THREAD_OF_SEVERED_FATE = sonata(23, THREAD_OF_SEVERED_FATE_THREE);
}

const DREAM_OF_THE_LOST_THREE: Effect = Effect {
    stats: &[(CritRate, 20.0, ANY), (DmgBonus, 35.0, ECHO)],
    when: Trigger::If(|f| f.me().resonator.max_energy() == 0.0),
    ..PIECE
};

fn false_sovereign(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.effect.name = "False Sovereign";
    slot.effect.at_cast =
        const { &[Change { when: Trigger::Cast(&[Cast::Intro]), plays: &[&FALSE_SOVEREIGN_INTRO], ..CHANGE }] };
}
static FALSE_SOVEREIGN_INTRO: Action = Action {
    name: named("Echo - False Sovereign").note("Intro"),
    element: ELECTRO,
    scaling: Scaling::Atk,
    kind: ECHO,
    bullets: &[blow(81, 0, 40500.0, &[])],
    ..ACTION
};

const CROWN_OF_VALOR_THREE: Effect = Effect {
    grants: &[Change { when: Trigger::Applied(&[&SHIELD]), gives: &[own(&CROWN_STACKS).each()], ..CHANGE }],
    ..PIECE
};
static CROWN_STACKS: Effect = Effect {
    name: "Crown of Valor",
    max_stacks: 5,
    rows: rows(&[buff(31000020007), buff(31000020008)]),
    duration: B20.lasts(31000020007),
    stats: &[(BonusAtk, 6.0, ANY), (CritDmg, 4.0, ANY)],
    per_stack: true,
    ..BUFF
};

fn mya(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].bullets = const {
        &[
            blow(44, 0, 1368.0, &[(Energy, 19.0)]),
            blow(44, 0, 1368.0, &[(Energy, 19.0)]),
            blow(56, 0, 1368.0, &[(Energy, 19.0)]),
            blow(56, 0, 1368.0, &[(Energy, 19.0)]),
            blow(68, 0, 1368.0, &[(Energy, 19.0)]),
            blow(68, 0, 1368.0, &[(Energy, 19.0)]),
            blow(80, 0, 1368.0, &[(Energy, 19.0)]),
            blow(80, 0, 1368.0, &[(Energy, 19.0)]),
            blow(92, 0, 1368.0, &[(Energy, 19.0)]),
            blow(92, 0, 1368.0, &[(Energy, 19.0)]),
            blow(104, 0, 16416.0, &[(Energy, 228.0)]),
        ]
    };
}

const FLAMEWING_SHADOW_THREE: Effect = Effect {
    stats: &[(DmgBonus, 16.0, FUSION)],
    when: Trigger::All(&[Trigger::Held(&FLAMEWING_SHADOW_ECHO), Trigger::Held(&FLAMEWING_SHADOW_HEAVY)]),
    after_hit: &[
        Change { when: Trigger::Type(&[ECHO]), gives: &[own(&FLAMEWING_SHADOW_ECHO)], ..CHANGE },
        Change { when: Trigger::Type(&[HEAVY]), gives: &[own(&FLAMEWING_SHADOW_HEAVY)], ..CHANGE },
    ],
    ..PIECE
};
static FLAMEWING_SHADOW_ECHO: Effect = Effect {
    name: "Flamewing's Shadow 3pc (echo)",
    rows: rows(&[buff(31000022014)]),
    duration: B22.lasts(31000022014),
    stats: &[(CritRate, 20.0, HEAVY)],
    ..BUFF
};
static FLAMEWING_SHADOW_HEAVY: Effect = Effect {
    name: "Flamewing's Shadow 3pc (heavy)",
    rows: rows(&[buff(31000022015)]),
    duration: B22.lasts(31000022015),
    stats: &[(CritRate, 20.0, ECHO)],
    ..BUFF
};

const LAW_OF_HARMONY_THREE: Effect = Effect {
    on_cast: Some(|f| {
        let team = f.team();
        if f.casting(Cast::Echo)
            && (f.team_stacks(&LAW_OF_HARMONY_TEAM) >= 4 || f.first_echo_on(team, &LAW_OF_HARMONY_ECHOES))
        {
            f.apply_on(team, &LAW_OF_HARMONY_TEAM, 1);
        }
    }),
    grants: &[Change { when: Trigger::Cast(&[Cast::Echo]), gives: &[own(&LAW_OF_HARMONY_SELF)], ..CHANGE }],
    ..PIECE
};
static LAW_OF_HARMONY_SELF: Effect = Effect {
    name: "Law of Harmony",
    rows: rows(&[buff(31000021022)]),
    duration: B21.lasts(31000021022),
    stats: &[(DmgBonus, 30.0, HEAVY)],
    ..BUFF
};
static LAW_OF_HARMONY_TEAM: Effect = Effect {
    name: "Law of Harmony (team)",
    max_stacks: 4,
    rows: rows(&[buff(31000021023)]),
    duration: B21.lasts(31000021023),
    apply: Some(|f, row| row.add(DmgBonus, 4.0 * f.team_stacks(&LAW_OF_HARMONY_TEAM) as f64, ECHO)),
    lost_with_it: &[&LAW_OF_HARMONY_ECHOES],
    ..BUFF
};
static LAW_OF_HARMONY_ECHOES: Effect = BUFF;

fn threnodian_leviathan(_: &mut Mainslot, casts: &mut Vec<Action>) {
    gives_at(&mut casts[0], 12, const { &[Change { gives: &[own(&CORE_OF_COLLAPSE).n(8)], ..CHANGE }] });
}
static CORE_OF_COLLAPSE: Effect = Effect {
    name: "Core of Collapse",
    max_stacks: 8,
    rows: rows(&[buff(280033010)]),
    duration: B6000167.lasts(280033010),
    every_hit: Some(|f| {
        let struck = f.hit().is_some_and(|s| s.mv > 0.0) && !f.is_type(STATUS);
        if struck && f.is_active() && !f.is_held(&CORE_GAP) {
            f.apply(&CORE_GAP, 1);
            f.remove(&CORE_OF_COLLAPSE, 1);
            f.queue(&COLLAPSE);
        }
    }),
    ..BUFF
};
static CORE_GAP: Effect =
    Effect { rows: rows(&[buff(280033001), buff(280033004)]), duration: B6000167.cooldown(280033001), ..BUFF };
static COLLAPSE: Action = Action {
    name: named("Echo - Core of Collapse"),
    element: HAVOC,
    scaling: Scaling::Atk,
    kind: ECHO,
    bullets: &[blow(0, 0, 2457.0, &[(Energy, 17.0)])],
    effect: Effect { stats: &[(DmgBonus, 100.0, ANY)], when: Trigger::Enemy(&HAVOC_BANE), ..BUFF },
    ..ACTION
};

// Not a grant: those run on the wearer's own presses alone, and Chisa's Unseen Snare inflicts Bane off field too.
const THREAD_OF_SEVERED_FATE_THREE: Effect = Effect {
    asks_given: true,
    every_hit: Some(|f| {
        if f.applied_by(&HAVOC_BANE, f.who) > 0 {
            f.apply(&THREAD_OF_SEVERED_FATE_BUFF, 1);
        }
    }),
    ..PIECE
};
static THREAD_OF_SEVERED_FATE_BUFF: Effect = Effect {
    name: "Thread of Severed Fate",
    rows: rows(&[buff(31000023002), buff(31000023003)]),
    duration: B23.lasts(31000023002),
    stats: &[(BonusAtk, 20.0, ANY), (DmgBonus, 30.0, LIBERATION)],
    ..BUFF
};

const CLAWPRINT_FIVE: Effect = Effect {
    grants: &[
        Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&CLAWPRINT_TEAM)], ..CHANGE },
        Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&CLAWPRINT_BUFF)], ..CHANGE },
    ],
    ..PIECE
};
static CLAWPRINT_TEAM: Effect = Effect {
    name: "Flaming Clawprint 5pc (team)",
    rows: rows(&[buff(31000018002)]),
    duration: B18.lasts(31000018002),
    stats: &[(DmgBonus, 15.0, FUSION)],
    ..BUFF
};
static CLAWPRINT_BUFF: Effect = Effect {
    name: "Flaming Clawprint 5pc",
    rows: rows(&[buff(31000018003)]),
    duration: B18.lasts(31000018003),
    stats: &[(DmgBonus, 20.0, LIBERATION)],
    ..BUFF
};
