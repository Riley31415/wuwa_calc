use super::echo::*;
use crate::engine::prelude::*;
use crate::gear::{echo, echo_with, echoes, loaded, sonata};

echoes! {
    FALSE_SOVEREIGN_MAINSLOT [FALSE_SOVEREIGN] = echo_with("The False Sovereign", false_sovereign);
    MYA_MAINSLOT [MYA] = echo_with("Lady of the Sea", mya);
    LIONESS_OF_GLORY_MAINSLOT [LIONESS_OF_GLORY] = echo("Lioness of Glory");
    CORROSAURUS_MAINSLOT [CORROSAURUS] = echo("Corrosaurus");
    FENRICO_MAINSLOT [FENRICO] = echo("Reminiscence: Fenrico");
    THRENODIAN_LEVIATHAN_MAINSLOT [THRENODIAN_LEVIATHAN] =
        echo_with("Reminiscence: Threnodian - Leviathan", threnodian_leviathan);
}

loaded! { Sonata:
    DREAM_OF_THE_LOST = sonata("Dream of the Lost", DREAM_OF_THE_LOST_THREE);
    COV = sonata("Crown of Valor", CROWN_OF_VALOR_THREE);
    CLAWPRINT = sonata("Flaming Clawprint", CLAWPRINT_FIVE);
    FLAMEWING_SHADOW = sonata("Flamewing's Shadow", FLAMEWING_SHADOW_THREE);
    LAW_OF_HARMONY = sonata("Law of Harmony", LAW_OF_HARMONY_THREE);
    THREAD_OF_SEVERED_FATE = sonata("Thread of Severed Fate", THREAD_OF_SEVERED_FATE_THREE);
}

const DREAM_OF_THE_LOST_THREE: Gear = Gear {
    stats: &[(CritRate, 20.0, ANY), (DmgBonus, 35.0, ECHO)],
    when: Trigger::If(|f| f.me().resonator.max_energy() == 0.0),
    ..PIECE
};

fn false_sovereign(slot: &mut Mainslot, _: &mut Vec<Action>) {
    slot.gear.name = "False Sovereign";
    slot.gear.at_cast =
        const { &[Change { when: Trigger::Cast(&[Cast::Intro]), plays: &[&FALSE_SOVEREIGN_INTRO], ..CHANGE }] };
}
static FALSE_SOVEREIGN_INTRO: Action = Action {
    label: "Echo - False Sovereign (Intro)",
    element: ELECTRO,
    scaling: Scaling::Atk,
    kind: ECHO,
    bullets: &[blow(80, 0, 40500.0, &[])],
    ..ACTION
};

const CROWN_OF_VALOR_THREE: Gear = Gear {
    grants: &[Change { when: Trigger::Applied(&[&SHIELD]), gives: &[own(&CROWN_STACKS).each()], ..CHANGE }],
    ..PIECE
};
static CROWN_STACKS: Gear = Gear {
    name: "Crown of Valor",
    max_stacks: 5,
    duration: Duration::Frames(60 * 4),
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

const FLAMEWING_SHADOW_THREE: Gear = Gear {
    stats: &[(DmgBonus, 16.0, FUSION)],
    when: Trigger::All(&[Trigger::Held(&FLAMEWING_SHADOW_ECHO), Trigger::Held(&FLAMEWING_SHADOW_HEAVY)]),
    after_hit: &[
        Change { when: Trigger::Type(&[ECHO]), gives: &[own(&FLAMEWING_SHADOW_ECHO)], ..CHANGE },
        Change { when: Trigger::Type(&[HEAVY]), gives: &[own(&FLAMEWING_SHADOW_HEAVY)], ..CHANGE },
    ],
    ..PIECE
};
static FLAMEWING_SHADOW_ECHO: Gear = Gear {
    name: "Flamewing's Shadow 3pc (echo)",
    duration: Duration::Frames(60 * 6),
    stats: &[(CritRate, 20.0, HEAVY)],
    ..BUFF
};
static FLAMEWING_SHADOW_HEAVY: Gear = Gear {
    name: "Flamewing's Shadow 3pc (heavy)",
    duration: Duration::Frames(60 * 6),
    stats: &[(CritRate, 20.0, ECHO)],
    ..BUFF
};

const LAW_OF_HARMONY_THREE: Gear = Gear {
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
static LAW_OF_HARMONY_SELF: Gear =
    Gear { name: "Law of Harmony", duration: Duration::Frames(60 * 4), stats: &[(DmgBonus, 30.0, HEAVY)], ..BUFF };
static LAW_OF_HARMONY_TEAM: Gear = Gear {
    name: "Law of Harmony (team)",
    max_stacks: 4,
    duration: Duration::Frames(60 * 30),
    apply: Some(|f, row| row.add(DmgBonus, 4.0 * f.team_stacks(&LAW_OF_HARMONY_TEAM) as f64, ECHO)),
    lost_with_it: &[&LAW_OF_HARMONY_ECHOES],
    ..BUFF
};
static LAW_OF_HARMONY_ECHOES: Gear = BUFF;

fn threnodian_leviathan(_: &mut Mainslot, casts: &mut Vec<Action>) {
    casts[0].bullets = const {
        &[
            Bullet {
                on_hit: Some(|f| {
                    f.cancel(&[&CORE_OF_COLLAPSE]);
                    f.queue(&CORE_OF_COLLAPSE);
                }),
                ..blow(19, 0, 13104.0, &[(Energy, 91.0)])
            },
            blow(91, 0, 13104.0, &[(Energy, 91.0)]),
        ]
    };
}
static CORE_OF_COLLAPSE: Action = Action {
    label: "Echo - Core of Collapse",
    element: HAVOC,
    scaling: Scaling::Atk,
    kind: ECHO,
    bullets: &[
        blow(30, 30, 2457.0, &[(Energy, 17.0)]),
        blow(60, 60, 2457.0, &[(Energy, 17.0)]),
        blow(90, 90, 2457.0, &[(Energy, 17.0)]),
        blow(120, 120, 2457.0, &[(Energy, 17.0)]),
        blow(150, 150, 2457.0, &[(Energy, 17.0)]),
        blow(180, 180, 2457.0, &[(Energy, 17.0)]),
        blow(210, 210, 2457.0, &[(Energy, 17.0)]),
        blow(240, 240, 2457.0, &[(Energy, 17.0)]),
    ],
    gear: Gear { stats: &[(DmgBonus, 100.0, ANY)], when: Trigger::Enemy(&HAVOC_BANE), ..BUFF },
    ..ACTION
};

// Not a grant: those run on the wearer's own presses alone, and Chisa's Unseen Snare inflicts Bane off field too.
const THREAD_OF_SEVERED_FATE_THREE: Gear = Gear {
    every_hit: Some(|f| {
        if f.applied_by(&HAVOC_BANE, f.who) > 0 {
            f.apply(&THREAD_OF_SEVERED_FATE_BUFF, 1);
        }
    }),
    ..PIECE
};
static THREAD_OF_SEVERED_FATE_BUFF: Gear = Gear {
    name: "Thread of Severed Fate",
    duration: Duration::Frames(60 * 5),
    stats: &[(BonusAtk, 20.0, ANY), (DmgBonus, 30.0, LIBERATION)],
    ..BUFF
};

const CLAWPRINT_FIVE: Gear = Gear {
    grants: &[
        Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&CLAWPRINT_TEAM)], ..CHANGE },
        Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&CLAWPRINT_BUFF)], ..CHANGE },
    ],
    ..PIECE
};
static CLAWPRINT_TEAM: Gear = Gear {
    name: "Flaming Clawprint 5pc (team)",
    duration: Duration::Frames(60 * 35),
    stats: &[(DmgBonus, 15.0, FUSION)],
    ..BUFF
};
static CLAWPRINT_BUFF: Gear = Gear {
    name: "Flaming Clawprint 5pc",
    duration: Duration::Frames(60 * 35),
    stats: &[(DmgBonus, 20.0, LIBERATION)],
    ..BUFF
};
