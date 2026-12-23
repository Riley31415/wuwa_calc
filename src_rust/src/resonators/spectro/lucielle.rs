use crate::echoes::jinzhou::{FALLACY, FALLACY_MAINSLOT, REJUVENATING_GLOW};
use crate::echoes::lahairoi::{
    SPACETREK_EXPLORER, SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE, VOW_FOR_TOMORROW, VOW_FOR_TOMORROW_ECHO,
    VOW_FOR_TOMORROW_ECHO_MAINSLOT,
};
use crate::echoes::mainstats::Main;
use crate::echoes::mengzhou::{FORMRENDER, FORMRENDER_MAINSLOT, TINGED_YEARNING};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::electro::hsin::HSIN_RESONATOR;
use crate::resonators::electro::suoming::SUOMING_RESONATOR;
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::resonators::spectro::jinhsi::JINHSI_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::pistol::MEOW;
use crate::weapons::standard::CADENZA;

const LUCIELLE_ACTION: Action = Action {
    element: SPECTRO,
    scaling: Scaling::Atk,
    renames: &[(Kind::Forte1, None), (Kind::Forte2, None)],
    ..ACTION
};
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, ..LUCIELLE_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const HEAL: &[Change] = &[Change { gives: &[own(&HEALS)], ..CHANGE }];

static STORM: Gear = Gear { name: "Lucielle: Simulated Storm Season", lost_with_it: &[&WAVE_FORM], ..BUFF };
static WAVE_FORM: Gear = Gear { name: "Lucielle: Wave Chaser", ..BUFF };
static EVERBRIGHT: Gear = Gear { name: "Lucielle: Everbright Heart", duration: Duration::Frames(60 * 3), ..BUFF };
static FORGE_HOLD: Gear = Gear { duration: Duration::Frames(60 * 4), ..BUFF };
// A stack is 0.001% of her Max HP.
static WATCH: Gear = Gear { name: "Lucielle: Moby Jr.'s Watch", max_stacks: 31500, ..BUFF };
static WATCH_AT_STORMS_END: Gear = Gear { name: "Lucielle S3: A Watch at Storm's End", ..BUFF };

fn forge(f: &mut Fight, n: f64) {
    if !f.is_held(&STORM) {
        f.add_gain(&Gain { forte: [n, 0.0, 0.0], ..GAIN });
    }
}
fn add_heartforge(f: &mut Fight, n: f64) {
    f.add_gain(&Gain { forte: [0.0, n, 0.0], ..GAIN });
}
fn restore_heartforge(f: &mut Fight, costs_hp: bool) {
    if f.forte(2) >= 4.0 {
        return;
    }
    add_heartforge(f, 1.0);
    f.apply(&EVERBRIGHT, 1);
    if costs_hp {
        f.apply(&HP_LOSS, 1);
        f.apply(&WATCH, 10500);
    }
}

static DC: Action = Action {
    label: "Rod Technique",
    cast: Cast::DodgeCounter,
    plays: &[play(M1513, "1513012 AM_LimitAttack_2")],
    gear: Gear { on_cast: Some(|f| forge(f, 32.0)), ..BUFF },
    ..LUCIELLE_ACTION
};
const BA1_DEF: Action = Action {
    label: "Rod Technique 1",
    plays: &[play(M1513, "1513001 AM_Attack01")],
    cast_position: GROUNDED,
    gear: Gear { on_cast: Some(|f| forge(f, 12.0)), ..BUFF },
    ..BASIC_ATTACK
};
static BA1: Action = BA1_DEF;
static BA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&BA1), ..BA1_DEF };
static BA2: Action = Action {
    label: "Rod Technique 2",
    plays: &[play(M1513, "1513002 AM_Attack02_2")],
    input_priority: Some(1),
    after: &[&BA1],
    gear: Gear { on_cast: Some(|f| forge(f, 16.0)), ..BUFF },
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Rod Technique 3",
    plays: &[play(M1513, "1513003 AM_Attack03")],
    input_priority: Some(1),
    after: &[&BA2, &DC],
    gear: Gear { on_cast: Some(|f| forge(f, 22.0)), at_cast: HEAL, ..BUFF },
    ..BASIC_ATTACK
};
const MA_DEF: Action = Action {
    label: "Rod Technique Plunge",
    plays: &[play(M1513, "1513601 AM_DownAttack_End midair")],
    cast_position: Some(Position::Midair),
    end_position: GROUNDED,
    ..BASIC_ATTACK
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };

const QUICK_DRAW: Action = Action { cast: Cast::Heavy, ..LUCIELLE_ACTION };
static QUICK_DRAW_FLASH: Action = Action {
    label: "Quick Draw: Flash",
    plays: &[play(M1513, "1513201 AM_Attack_Hold01_End")],
    input: Some(Input::None),
    ..QUICK_DRAW
};
static QUICK_DRAW_PERFECT: Action = Action {
    label: "Quick Draw: Perfect",
    plays: &[play(M1513, "1513201 AM_Attack_Hold01_End03")],
    input: Some(Input::None),
    gear: Gear {
        at_cast: &[Change {
            when: Trigger::Held(&QUICK_DRAW_DUEL),
            takes: &[own(&QUICK_DRAW_DUEL)],
            plays: &[&QUICK_DRAW_DUEL_SHOT],
            ..CHANGE
        }],
        ..BUFF
    },
    ..QUICK_DRAW
};
static QUICK_DRAW_OVERCHARGE: Action = Action {
    label: "Quick Draw: Overcharge",
    plays: &[play(M1513, "1513201 AM_Attack_Hold01_End02")],
    cast_position: GROUNDED,
    ..QUICK_DRAW
};

static ROD_SKILL: Action = Action {
    label: "Rod Technique",
    cast: Cast::Skill,
    plays: &[play(M1513, "1513301 AM_Skill01")],
    lacks: &[&STORM],
    gear: Gear { on_cast: Some(|f| forge(f, 50.0)), at_cast: HEAL, ..BUFF },
    ..LUCIELLE_ACTION
};

const RESTORES_FOR_HP: Bullet = Bullet { at: At::Hit(1), on_hit: Some(|f| restore_heartforge(f, true)), ..BULLET };
const WAVE_CHASER: Action = Action { scaling: Scaling::Hp, node: Node::Forte, ..BASIC_ATTACK };
const ENTERS_FORM: Gear = Gear { at_cast: &[Change { gives: &[own(&WAVE_FORM)], ..CHANGE }], ..BUFF };
const LEAVES_FORM: Gear = Gear { at_cast: &[Change { takes: &[own(&WAVE_FORM)], ..CHANGE }], ..BUFF };
const WC1_DEF: Action = Action {
    label: "Wave Chaser 1",
    plays: &[play(M1513, "1513103 AM_Attack03_Sp")],
    input: Some(Input::Skill),
    also: &[Input::SkillHold],
    input_priority: Some(1),
    holds: &[&STORM],
    bullets: &[RESTORES_FOR_HP],
    gear: ENTERS_FORM,
    ..WAVE_CHASER
};
static WC1: Action = WC1_DEF;
static WC1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), also: &[], form_of: Some(&WC1), ..WC1_DEF };
static WC1_IN_FORM: Action =
    Action { also: &[Input::BasicHold], holds: &[&STORM, &WAVE_FORM], ..on_input(&WC1, Input::Basic) };
static WC1_CHAINED: Action = Action {
    also: &[Input::BasicHold],
    after: &[&ROD_SKILL, &WC3],
    holds: &[&STORM],
    lacks: &[&WAVE_FORM],
    ..on_input(&WC1, Input::Basic)
};
const NEXT_WAVE: Action = Action {
    input: Some(Input::Skill),
    also: &[Input::SkillHold, Input::Basic, Input::BasicHold],
    input_priority: Some(2),
    ..WAVE_CHASER
};
static WC2: Action = Action {
    label: "Wave Chaser 2",
    plays: &[play(M1513, "1513104 AM_Attack04")],
    after: &[&WC1],
    after_casts: &[Cast::GroundDodge, Cast::AirDodge, Cast::PerfectDodge],
    holds: &[&WAVE_FORM],
    bullets: &[RESTORES_FOR_HP],
    gear: ENTERS_FORM,
    ..NEXT_WAVE
};
static WC3: Action = Action {
    label: "Wave Chaser 3",
    plays: &[play(M1513, "1513105 AM_Attack05")],
    after: &[&WC2],
    holds: &[&STORM],
    bullets: &[
        Bullet { on_hit: Some(|f| restore_heartforge(f, false)), ..RESTORES_FOR_HP },
        Bullet { at: At::Effect(Kind::Forte2), ..RESTORES_FOR_HP },
    ],
    gear: LEAVES_FORM,
    ..NEXT_WAVE
};
static MOBY_JRS_SHOCK: Action = Action {
    label: "Moby Jr.'s Shock",
    plays: &[play(M1513, "1513304 AM_Skill03_Start"), play(M1513, "1513304 AM_Skill03_End")],
    input: Some(Input::Jump),
    holds: &[&WAVE_FORM],
    node: Node::Forte,
    gear: LEAVES_FORM,
    ..BASIC_ATTACK
};

fn er_over_100(row: &Row) -> f64 {
    (row.get(ER) - 100.0).max(0.0)
}
static REEL_IN: Action = Action {
    label: "Reel in the Big One",
    cast: Cast::Liberation,
    scaling: Scaling::Hp,
    plays: &[play(M1513, "1513401 AM_Burst01 3930f229")],
    needs: &[Need::Least(Bar::Forte2, 4.0)],
    empties: [true, false, false],
    bullets: &[Bullet {
        at: At::Effect(Kind::Forte2),
        on_hit: Some(|f| {
            let heartforge = f.forte(2);
            if heartforge >= 4.0 {
                add_heartforge(f, -heartforge);
                f.apply_on(f.team(), &REEL_IN_READY, 1);
            }
        }),
        ..BULLET
    }],
    gear: Gear {
        on_cast: Some(|f| {
            f.revoke(&STORM);
            if !f.is_held(&WATCH_AT_STORMS_END) {
                return;
            }
            f.revoke(&WATCH_AT_STORMS_END);
            f.add_gain(&Gain { concerto: 5500.0, ..GAIN });
            f.apply(&WATCH, 31500);
            let restored = (4.0 - f.forte(2)).max(0.0);
            if restored == 0.0 {
                return;
            }
            add_heartforge(f, restored);
            f.apply(&HP_LOSS, 1);
            if restored > 1.0 {
                f.apply(&WATCH_DRAIN, restored as i32 - 1);
            }
        }),
        convert: Some(|f, row| {
            let over = er_over_100(row);
            row.add(CritRate, (0.5 * over).min(80.0), ANY);
            row.add(DmgBonus, (0.75 * over).min(120.0), SPECTRO);
            if f.is_held(&S6) {
                row.credit(&S6, |row| row.add(CritDmg, (3.125 * over).min(500.0), ANY));
            }
        }),
        ..BUFF
    },
    ..LUCIELLE_ACTION
};
static REEL_IN_WATCH: Action =
    Action { holds: &[&WATCH_AT_STORMS_END], input_priority: Some(1), ..on_input(&REEL_IN, Input::Liberation) };

static HIGH_NOON: Action = Action {
    label: "High Noon",
    cast: Cast::Intro,
    plays: &[play(M1513, "1513501 AM_Skill_QTE")],
    gear: Gear {
        on_cast: Some(|f| forge(f, 50.0)),
        at_cast: &[Change { takes: &[own(&WAVE_FORM)], gives: &[own(&HEALS)], ..CHANGE }],
        ..BUFF
    },
    ..LUCIELLE_ACTION
};
static JUSTICE_CALLS: Action = Action {
    label: "Justice Calls",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear {
        at_cast: &[Change {
            takes: &[own(&MOBY_AID)],
            gives: &[team(&JUSTICE_CALLS_TEAM), own(&MOBY_AID).n(MOBY_AIDS)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..LUCIELLE_ACTION
};
static MOBY_AID_SHOT: Action = Action {
    label: "Outro - Moby Jr.'s Aid",
    kind: Some(OUTRO),
    field: true,
    end_skill: Some(0),
    bullets: &[Bullet {
        mv: Some(1989.0),
        at_hit: &[Change {
            when: Trigger::Held(&WATCH),
            takes: &[own(&WATCH).n(5355)],
            gives: &[own(&HEALS)],
            ..CHANGE
        }],
        ..BULLET
    }],
    ..LUCIELLE_ACTION
};

const CHAMBERED_ROUND: Action =
    Action { label: "Chambered Round", end_skill: Some(0), node: Node::Forte, ..LUCIELLE_ACTION };
static CHAMBERED_CONCORD: Action = Action {
    cast: Cast::ConcordResponse,
    kind: Some(CONCORD),
    field: true,
    scaling: Scaling::Concord,
    bullets: &[Bullet { mv: Some(2983.0), ..BULLET }],
    ..CHAMBERED_ROUND
};
static CHAMBERED_RUPTURE: Action = Action {
    cast: Cast::RuptureResponse,
    kind: Some(RUPTURE),
    scaling: Scaling::Tune,
    bullets: &[Bullet { mv: Some(29822.0), ..BULLET }],
    ..CHAMBERED_ROUND
};

static LUCIELLE_BREAK: Action = Action {
    blocks: Blocks { swap: Some(96), ..BLOCKS },
    timestop: Some((0, 96)),
    ..tune_break(97, 70, &[break_hit(72, 72, 160000.0)])
};

static FORGE_CLOCK: Gear = Gear {
    tick: Some(Tick {
        every: Every::Frames(60),
        fire: Fire::Now(|f| {
            let left = f.forte(1);
            if left <= 0.0 {
                return;
            }
            let storm = f.is_held(&STORM);
            let kept = if storm { f.is_held(&EVERBRIGHT) } else { f.on_field == Some(f.who) && f.is_held(&FORGE_HOLD) };
            if kept {
                return;
            }
            let loss = if storm { 10.0 } else { 5.0 };
            f.add_gain(&Gain { forte: [-left.min(loss), 0.0, 0.0], ..GAIN });
            if storm && left <= loss {
                f.revoke(&STORM);
            }
        }),
        ..TICK
    }),
    at_cast: &[Change {
        when: Trigger::Action(&[&BA1, &BA2, &BA3, &DC, &ROD_SKILL, &HIGH_NOON]),
        gives: &[own(&FORGE_HOLD)],
        ..CHANGE
    }],
    on_cast: Some(|f| {
        if f.press.swap_out {
            f.revoke(&HEARTFORGE_CLOCK);
            f.apply(&HEARTFORGE_CLOCK, 1);
        } else if f.is_active() {
            f.revoke(&HEARTFORGE_CLOCK);
        }
    }),
    on_end: Some(|f| {
        if f.is_held(&STORM) || f.forte(1) < 100.0 {
            return;
        }
        f.apply(&STORM, 1);
        if f.is_held(&WATCH) {
            f.revoke(&WATCH);
            heal(f);
        }
    }),
    ..BUFF
};
static HEARTFORGE_CLOCK: Gear = Gear {
    tick: Some(Tick {
        every: Every::Frames(60 * 3),
        fire: Fire::Now(|f| {
            if f.forte(2) > 0.0 {
                add_heartforge(f, -1.0);
            }
        }),
        ..TICK
    }),
    ..BUFF
};

static REEL_IN_READY: Gear = Gear {
    name: "Lucielle: Reel-In Ready",
    duration: Duration::Frames(60 * 30),
    stats: &[(OfftuneBuildup, 50.0, ANY)],
    ..BUFF
};
const HEARTFORGE: Gear = Gear {
    duration: Duration::Frames(60 * 30),
    stats: &[(BonusAtk, 20.0, ANY)],
    when: Trigger::Team(&REEL_IN_READY),
    ..BUFF
};
static SYNCHRONY: Gear = Gear { name: "Lucielle: Heartforge - Synchrony", ..HEARTFORGE };
static PURSUIT: Gear = Gear { name: "Lucielle: Heartforge - Pursuit", ..HEARTFORGE };
static AMBUSH: Gear = Gear {
    name: "Lucielle S2: Heartforge - Ambush",
    stats: &[(CritDmg, 40.0, ANY), (OfftuneBuildup, 20.0, ANY)],
    ..HEARTFORGE
};
fn grant_heartforge(f: &mut Fight) {
    let actor = f.active;
    let concord = f.applied_by(&CONCORD_SHIFTING, actor) > 0;
    if !concord && f.applied_by(&RUPTURE_SHIFTING, actor) == 0 {
        return;
    }
    f.apply_on(actor, &SYNCHRONY, 1);
    f.apply_on(actor, &PURSUIT, 1);
    if f.is_held(&S2) {
        f.apply_on(actor, &AMBUSH, 1);
    }
    if concord {
        for member in 0..f.team() {
            f.apply_on(member, &SYNCHRONY, 1);
        }
    }
}

static JUSTICE_CALLS_TEAM: Gear =
    Gear { name: "Lucielle: Outro", duration: Duration::Frames(60 * 30), stats: &[(Amp, 25.0, ANY)], ..BUFF };

static MOBY_COOLDOWN: Gear = Gear { duration: Duration::Frames(60 * 4), ..BUFF };
const MOBY_AIDS: i32 = 8;
static MOBY_AID: Gear = Gear {
    name: "Lucielle: Moby Jr.'s Aid",
    max_stacks: MOBY_AIDS,
    duration: Duration::Frames(60 * 30),
    every_hit: Some(|f| {
        if f.active == f.who || !f.is_active() || f.is_held(&MOBY_COOLDOWN) || f.hit().is_none_or(|hit| hit.mv <= 0.0) {
            return;
        }
        f.apply(&MOBY_COOLDOWN, 1);
        f.remove(&MOBY_AID, 1);
        f.queue(&MOBY_AID_SHOT);
    }),
    ..BUFF
};

static QUICK_DRAW_DUEL: Gear = Gear { name: "Lucielle S1: Quick-Draw Duel", ..BUFF };
static QUICK_DRAW_DUEL_SHOT: Action = Action {
    label: "Heavy - Quick Draw: Perfect (S1)",
    kind: Some(RUPTURE),
    scaling: Scaling::Tune,
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(145000.0), ..BULLET }],
    ..LUCIELLE_ACTION
};
static S1: Gear = Gear {
    name: "Lucielle S1: Quick-Draw Duel",
    at_start: &[Change { gives: &[own(&QUICK_DRAW_DUEL)], ..CHANGE }],
    on_cast: Some(|f| {
        if f.runs(&REEL_IN) {
            for member in 0..f.team() {
                f.apply_on(member, &SYNCHRONY, 1);
                f.apply_on(member, &PURSUIT, 1);
            }
        }
    }),
    ..PIECE
};
static MIND_AND_HEART: Gear =
    Gear { name: "Lucielle S2: Concord - Interfered Cap", duration: Duration::Frames(60 * 15), ..BUFF };
static MIND_AND_HEART_CAP: Gear = Gear {
    on_hit: Some(|f| {
        if f.enemy_stacks(&MIND_AND_HEART) == 0 {
            f.drop_max(&CONCORD_INTERFERED);
        }
    }),
    every_hit: Some(|f| {
        if f.applied(&CONCORD_SHIFTING) > 0 {
            f.apply_on(f.enemy(), &MIND_AND_HEART, 1);
            f.raise_max(&CONCORD_INTERFERED, 2);
        }
    }),
    ..BUFF
};
static S2: Gear = Gear {
    name: "Lucielle S2: Mind and Heart",
    at_start: &[Change { gives: &[team(&MIND_AND_HEART_CAP)], ..CHANGE }],
    at_cast: &[Change { when: Trigger::Action(&[&HIGH_NOON, &REEL_IN]), gives: &[own(&AMBUSH)], ..CHANGE }],
    ..PIECE
};
static WATCH_DRAIN: Gear = Gear {
    max_stacks: 3,
    tick: Some(Tick {
        every: Every::Frames(30),
        fire: Fire::Now(|f| {
            lose_hp(f);
            f.remove(&WATCH_DRAIN, 1);
        }),
        ..TICK
    }),
    ..BUFF
};
static S3: Gear = Gear {
    name: "Lucielle S3: A Watch at Storm's End",
    at_start: &[Change { gives: &[own(&WATCH_AT_STORMS_END)], ..CHANGE }],
    ..PIECE
};
static S4: Gear = Gear {
    name: "Lucielle S4: Beyond the Sunset",
    stats: &[(MulMv, 30.0, ANY)],
    when: Trigger::Action(&[&QUICK_DRAW_DUEL_SHOT]),
    ..PIECE
};
static S5: Gear = Gear {
    name: "Lucielle S5: Unspoken Understanding",
    convert: Some(|f, row| {
        if f.runs_any(&[&WC1, &WC2, &WC3]) {
            let over = er_over_100(row);
            row.add(CritRate, (0.5 * over).min(80.0), ANY);
            row.add(DmgBonus, (0.25 * over).min(40.0), SPECTRO);
        }
    }),
    ..PIECE
};
static S6: Gear = Gear {
    name: "Lucielle S6: What I Believe In",
    stats: &[(MulMv, 40.0, ANY)],
    when: Trigger::Action(&[&REEL_IN]),
    ..PIECE
};

static INHERENT_1: Gear = Gear { name: "Inherent: Second Heartbeat", ..PIECE };
static INHERENT_2: Gear = Gear { name: "Inherent: Moby Jr.'s Blessing", ..PIECE };
static TALENTS: Gear =
    Gear { name: "Lucielle: Talents", stats: &[(BonusHp, 12.0, ANY), (HealingBonus, 12.0, ANY)], ..PIECE };
pub static LUCIELLE_RESONATOR: Resonator = Resonator {
    id: 1513,
    name: "Lucielle",
    element: SPECTRO,
    weapon: WeaponType::Pistols,
    body: Body::FemaleMS,
    stats: &[(BaseHp, 16712.5, ANY), (BaseAtk, 287.5, ANY), (BaseDef, 1099.998, ANY), (TBB, 10.0, ANY)],
    gear: Gear {
        name: "Lucielle",
        at_start: &[Change { gives: &[own(&CONCORD_RESPONDER), own(&FORGE_CLOCK)], ..CHANGE }],
        every_hit: Some(|f| {
            if broke_into(f, &RUPTURE_INTERFERED) {
                f.queue(&CHAMBERED_RUPTURE);
            }
            concord_response(f, &CHAMBERED_CONCORD);
            grant_heartforge(f);
        }),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 17500.0,
    max_forte: [100.0, 4.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &QUICK_DRAW_FLASH,
        &QUICK_DRAW_PERFECT,
        &QUICK_DRAW_OVERCHARGE,
        &ROD_SKILL,
        &WC1,
        &WC1_SWAP_IN,
        &WC1_IN_FORM,
        &WC1_CHAINED,
        &WC2,
        &WC3,
        &MOBY_JRS_SHOCK,
        &REEL_IN,
        &REEL_IN_WATCH,
        &HIGH_NOON,
        &JUSTICE_CALLS,
        &LUCIELLE_BREAK,
    ],
    ..RESONATOR
};

pub static LUCIELLE: Loadout = Loadout {
    id: 15131,
    resonator: &LUCIELLE_RESONATOR,
    weapons: &[&MEOW, &CADENZA],
    sets: &[
        five(&VOW_FOR_TOMORROW_ECHO_MAINSLOT, &VOW_FOR_TOMORROW),
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
        five(&SPACETREK_EXPLORER_MAINSLOT, &STARRY_RADIANCE).requires(&[&JINGRAN_RESONATOR]),
        five(&FORMRENDER_MAINSLOT, &TINGED_YEARNING).requires(&[
            &JINHSI_RESONATOR,
            &SUOMING_RESONATOR,
            &HSIN_RESONATOR,
        ]),
    ],
    mainstats: || vec![vec![Main::HP4, Main::ER3, Main::ER3, Main::HP1, Main::HP1]],
    substats: || substats([Sub::Er, Sub::HpPct, Sub::CritRate, Sub::CritDmg, Sub::Liberation, Sub::FlatHp]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Er, Sub::HpPct, Sub::Liberation, Sub::FlatHp, Sub::Basic])
    },
    rotations: |sequence| {
        let echoes = || rotation![VOW_FOR_TOMORROW_ECHO, FALLACY, FORMRENDER, SPACETREK_EXPLORER];
        let waves = [
            rotation![ROD_SKILL, WC1, WC2.commit(0), DODGE, WC2, WC3.hit(1)],
            echoes(),
            rotation![REEL_IN, BA1.insta(), JUSTICE_CALLS],
        ]
        .concat();
        let visit = [rotation![HIGH_NOON], waves.clone()].concat();
        let base = [rotation![SWAP_IN, BA1, BA2, BA3], waves, visit.clone()].concat();
        if sequence < 3 {
            return vec![base];
        }
        let opener = [rotation![SWAP_IN, BA1, REEL_IN_WATCH, ROD_SKILL], echoes(), rotation![JUSTICE_CALLS]];
        vec![[opener.concat(), visit].concat(), base]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    min_er: 260.0,
    ..LOADOUT
};
