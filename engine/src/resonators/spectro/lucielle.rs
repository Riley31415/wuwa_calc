use crate::buffs::B1513;
use crate::bullets::F1513;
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
use crate::resonators::shared::answer_field;
use crate::resonators::spectro::jinhsi::JINHSI_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::pistol::MEOW;
use crate::weapons::standard::CADENZA;

const LUCIELLE_ACTION: Action = Action { renames: &[(Forte2, Kind::None)], ..ACTION };
const HEAL: &[Change] = &[Change { gives: &[own(&HEALS)], ..CHANGE }];

static STORM: Effect = Effect {
    name: "Lucielle: Simulated Storm Season",
    rows: rows(&[buff(1513401101)]),
    lost_at_cast: Trigger::Action(&[&REEL_IN_THE_BIG_ONE]),
    lost_with_it: &[&WAVE_FORM],
    ..BUFF
};
static WAVE_FORM: Effect = Effect {
    name: "Lucielle: Wave Chaser",
    rows: rows(&[buff(1513403001)]),
    lost_at_cast: Trigger::Action(&[&WAVE_CHASER3, &MOBY_JR_S_SHOCK, &HIGH_NOON]),
    ..BUFF
};
static EVERBRIGHT: Effect = Effect {
    name: "Lucielle: Everbright Heart",
    rows: rows(&[buff(1513105004)]),
    duration: B1513.lasts(1513105004),
    ..BUFF
};
static FORGE_HOLD: Effect = Effect { rows: rows(&[buff(1513101004)]), duration: B1513.lasts(1513101004), ..BUFF };
// A stack is 0.001% of her Max HP.
static WATCH: Effect = Effect {
    name: "Lucielle: Moby Jr.'s Watch",
    rows: rows(&[buff(1513812001), buff(1513809003), passive(1513810001)]),
    max_stacks: 31500,
    ..BUFF
};
static WATCH_AT_STORMS_END: Effect = Effect {
    name: "Lucielle S3: A Watch at Storm's End",
    rows: rows(&[buff(1513820003)]),
    lost_at_cast: Trigger::Action(&[&REEL_IN_THE_BIG_ONE]),
    ..BUFF
};

fn forge(f: &mut Fight, gained: f64) {
    if gained <= 0.0 {
        return;
    }
    if f.is_held(&STORM) {
        f.gain(&[(Forte1, -gained)]);
        return;
    }
    if f.forte(1) + gained < 100.0 {
        return;
    }
    f.apply(&STORM, 1);
    if f.is_held(&WATCH) {
        f.revoke(&WATCH);
        heal(f);
    }
}
fn add_heartforge(f: &mut Fight, n: f64) {
    f.gain(&[(Forte2, n)]);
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

static DC: Action = Action { plays: &[play(M1513, "1513012 AM_LinitAttack")], lacks: &[&WAVE_FORM], ..LUCIELLE_ACTION };
static BA1: Action = Action {
    plays: &[play(M1513, "1513001 AM_Attack01")],
    cast_position: Grounded,
    also: &[Input::SwapIn],
    ..LUCIELLE_ACTION
};
static BA2: Action =
    Action { plays: &[play(M1513, "1513002 AM_Attack02_2")], input_priority: 1, after: &[&BA1], ..LUCIELLE_ACTION };
static BA3: Action = Action {
    plays: &[play(M1513, "1513003 AM_Attack03")],
    input_priority: 1,
    after: &[&BA2, &DC],
    effect: Effect { at_cast: HEAL, ..BUFF },
    ..LUCIELLE_ACTION
};
static PLUNGE: Action = Action {
    plays: &[play(M1513, "1513601 AM_DownAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    ..LUCIELLE_ACTION
};

static FLASH: Action =
    Action { plays: &[play(M1513, "1513201 AM_Attack_Hold01_End")], input: Input::None, ..LUCIELLE_ACTION };
static PERFECT: Action = Action {
    plays: &[play(M1513, "1513201 AM_Attack_Hold01_End03")],
    cast_position: Grounded,
    bullets: &[Bullet {
        at: At::Hit(-1),
        at_hit: &[Change { when: Trigger::Held(&QUICK_DRAW_DUEL), plays: &[&QUICK_DRAW_DUEL_SHOT], ..CHANGE }],
        ..BULLET
    }],
    ..LUCIELLE_ACTION
};
static OVERCHARGE: Action =
    Action { plays: &[play(M1513, "1513201 AM_Attack_Hold01_End02")], input: Input::None, ..LUCIELLE_ACTION };

static ROD_TECHNIQUE_SKILL: Action = Action {
    plays: &[play(M1513, "1513301 AM_Skill01")],
    lacks: &[&STORM],
    bullets: &[Bullet { at: At::Effect(Forte1), ..BULLET }; 7],
    effect: Effect { at_cast: HEAL, ..BUFF },
    cast_position: Grounded,
    ..LUCIELLE_ACTION
};

const RESTORES_FOR_HP: Bullet = Bullet { at: At::Hit(1), on_hit: Some(|f| restore_heartforge(f, true)), ..BULLET };
const WAVE_CHASER: Action = Action { node: Node::Forte, ..LUCIELLE_ACTION };
const ENTERS_FORM: Effect = Effect { at_cast: &[Change { gives: &[own(&WAVE_FORM)], ..CHANGE }], ..BUFF };
const WAVE_CHASER1_DEF: Action = Action {
    plays: &[play(M1513, "1513103 AM_Attack03_Sp")],
    also: &[Input::SkillHold],
    input_priority: 2,
    holds: &[&STORM],
    bullets: &[RESTORES_FOR_HP],
    effect: ENTERS_FORM,
    ..WAVE_CHASER
};
static WAVE_CHASER1: Action = Action { input: Input::Skill, ..WAVE_CHASER1_DEF };
static WAVE_CHASER1_SWAP_IN: Action =
    Action { input: Input::SwapIn, also: &[], form_of: Some(&WAVE_CHASER1), ..WAVE_CHASER1_DEF };
static WAVE_CHASER1_IN_FORM: Action =
    Action { also: &[Input::BasicHold], holds: &[&STORM, &WAVE_FORM], ..on_input(&WAVE_CHASER1, Input::Basic) };
static WAVE_CHASER1_CHAINED: Action = Action {
    also: &[Input::BasicHold],
    after: &[&ROD_TECHNIQUE_SKILL, &WAVE_CHASER3],
    holds: &[&STORM],
    lacks: &[&WAVE_FORM],
    ..on_input(&WAVE_CHASER1, Input::Basic)
};
const NEXT_WAVE: Action =
    Action { also: &[Input::SkillHold, Input::Basic, Input::BasicHold], input_priority: 3, ..WAVE_CHASER };
static WAVE_CHASER2: Action = Action {
    input: Input::Skill,
    plays: &[play(M1513, "1513104 AM_Attack04")],
    after: &[&WAVE_CHASER1],
    after_casts: &[Cast::GroundDodge, Cast::AirDodge, Cast::PerfectDodge],
    holds: &[&WAVE_FORM],
    bullets: &[RESTORES_FOR_HP],
    effect: ENTERS_FORM,
    ..NEXT_WAVE
};
static WAVE_CHASER3: Action = Action {
    input: Input::Skill,
    plays: &[play(M1513, "1513105 AM_Attack05")],
    after: &[&WAVE_CHASER2],
    holds: &[&STORM],
    bullets: &[
        Bullet { at: At::Effect(Forte2), on_hit: Some(|f| restore_heartforge(f, false)), ..RESTORES_FOR_HP },
        Bullet { at: At::Effect(Forte2), ..RESTORES_FOR_HP },
    ],
    ..NEXT_WAVE
};
static MOBY_JR_S_SHOCK: Action = Action {
    plays: &[play(M1513, "1513304 AM_Skill03_Start"), play(M1513, "1513304 AM_Skill03_End")],
    input: Input::Jump,
    holds: &[&WAVE_FORM],
    node: Node::Forte,
    ..LUCIELLE_ACTION
};

const fn per_er(per: f64, most: f64, to: (Stat, Tag)) -> Convert {
    Convert { over: 100.0, per, most, to, ..CONVERT }
}
static REEL_IN_THE_BIG_ONE: Action = Action {
    plays: &[play(M1513, "1513401 AM_Burst01 3930f229")],
    needs: &[Need::Least(Forte2, 4.0)],
    empties: &[Forte1],
    bullets: &[Bullet {
        at: At::Effect(Forte2),
        on_hit: Some(|f| {
            let heartforge = f.forte(2);
            if heartforge >= 4.0 {
                add_heartforge(f, -heartforge);
                f.apply_on(f.team(), &REEL_IN_READY, 1);
            }
        }),
        ..BULLET
    }],
    effect: Effect {
        on_cast: Some(|f| {
            if !f.is_held(&WATCH_AT_STORMS_END) {
                return;
            }
            f.gain(&[(Concerto, 5500.0)]);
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
        converts: &[
            per_er(0.5, 80.0, (CritRate, ANY)),
            per_er(0.75, 120.0, (DmgBonus, SPECTRO)),
            Convert { when: Trigger::Held(&S6), by: Some(&S6), ..per_er(3.125, 500.0, (CritDmg, ANY)) },
        ],
        ..BUFF
    },
    ..LUCIELLE_ACTION
};
static REEL_IN_THE_BIG_ONE_WATCH: Action =
    Action { holds: &[&WATCH_AT_STORMS_END], input_priority: 1, ..on_input(&REEL_IN_THE_BIG_ONE, Input::Liberation) };

static HIGH_NOON: Action = Action {
    plays: &[play(M1513, "1513501 AM_Skill_QTE")],
    effect: Effect { at_cast: HEAL, ..BUFF },
    ..LUCIELLE_ACTION
};
static JUSTICE_CALLS: Action = Action {
    name: named("Justice Calls"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect {
        at_cast: &[Change {
            takes: &[team(&MOBY_AID)],
            gives: &[team(&JUSTICE_CALLS_TEAM), team(&MOBY_AID).n(8)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..LUCIELLE_ACTION
};
static MOBY_AID_SHOT: Action = Action {
    name: named("Outro - Moby Jr.'s Aid"),
    field: true,
    end_skill: Some(0),
    plays: &[play(M1513, "bullet 1513901002").later(F1513.after(1513901001, 1513901002))],
    effect: Effect {
        at_cast: &[Change {
            when: Trigger::Held(&WATCH),
            takes: &[own(&WATCH).n(5355)],
            gives: &[own(&HEALS)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..LUCIELLE_ACTION
};

const CHAMBERED_ROUND: Action = Action {
    name: named("Chambered Round"),
    input: Input::None,
    element: SPECTRO,
    end_skill: Some(0),
    node: Node::Forte,
    ..LUCIELLE_ACTION
};
static CHAMBERED_CONCORD: Action = Action {
    cast: Cast::ConcordResponse,
    field: true,
    scaling: Scaling::Concord,
    plays: &[play(M1513, "damage 1513800001").apart()],
    ..CHAMBERED_ROUND
};
static CHAMBERED_RUPTURE: Action = Action {
    cast: Cast::RuptureResponse,
    scaling: Scaling::Tune,
    plays: &[play(M1513, "damage 1513815005").apart()],
    ..CHAMBERED_ROUND
};

static LUCIELLE_BREAK: Action = Action {
    blocks: Blocks { swap: Some(96), ..BLOCKS },
    timestop: Some((0, 96)),
    ..tune_break(97, 70, &[break_hit(72, 72, 160000.0)])
};

static FORGE_CLOCK: Effect = Effect {
    rows: rows(&[buff(1513105001), buff(1513101005), buff(1513111005), buff(1513102001), buff(1513102002)]),
    tick: Some(Tick {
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
            let loss = if storm { 2.0 } else { 1.0 };
            f.gain(&[(Forte1, -left.min(loss))]);
            if storm && left <= loss {
                f.revoke(&STORM);
            }
        }),
        ..B1513.ticks(1513111005)
    }),
    at_cast: &[Change {
        when: Trigger::Action(&[&BA1, &BA2, &BA3, &DC, &ROD_TECHNIQUE_SKILL, &HIGH_NOON]),
        gives: &[own(&FORGE_HOLD)],
        ..CHANGE
    }],
    on_cast: Some(|f| {
        forge(f, f.press.gives[Forte1]);
        if f.press.swap_out {
            f.revoke(&HEARTFORGE_CLOCK);
            f.apply(&HEARTFORGE_CLOCK, 1);
        } else if f.is_active() {
            f.revoke(&HEARTFORGE_CLOCK);
        }
    }),
    on_hit: Some(|f| {
        let gained = f.hit().map_or(0.0, |hit| hit.gives[Forte1]);
        forge(f, gained);
    }),
    ..BUFF
};
static HEARTFORGE_CLOCK: Effect = Effect {
    rows: rows(&[buff(1513103004)]),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            if f.forte(2) > 0.0 {
                add_heartforge(f, -1.0);
            }
        }),
        ..B1513.ticks(1513103004)
    }),
    ..BUFF
};

static REEL_IN_READY: Effect = Effect {
    name: "Lucielle: Reel-In Ready",
    rows: rows(&[buff(1513807003)]),
    duration: B1513.lasts(1513807003),
    stats: &[B1513.line(1513807003)],
    ..BUFF
};
const HEARTFORGE: Effect = Effect {
    duration: B1513.lasts(1513808013),
    stats: &[(BonusAtk, 20.0, ANY)],
    when: Trigger::Team(&REEL_IN_READY),
    ..BUFF
};
static SYNCHRONY: Effect =
    Effect { name: "Lucielle: Heartforge - Synchrony", rows: rows(&[buff(1513808013)]), ..HEARTFORGE };
static PURSUIT: Effect =
    Effect { name: "Lucielle: Heartforge - Pursuit", rows: rows(&[buff(1513808014)]), ..HEARTFORGE };
static AMBUSH: Effect = Effect {
    name: "Lucielle S2: Heartforge - Ambush",
    rows: rows(&[buff(1513818001), buff(1513818002)]),
    stats: &[(CritDmg, 40.0, ANY), B1513.line(1513818002)],
    duration: B1513.lasts(1513818001),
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

static JUSTICE_CALLS_TEAM: Effect = Effect { name: "Lucielle: Outro", ..B1513.buff(2002205602) };

static MOBY_AID: Effect = Effect {
    name: "Lucielle: Moby Jr.'s Aid",
    rows: rows(&[buff(1513406001), buff(1513406002)]),
    max_stacks: 8,
    duration: B1513.lasts(1513406001),
    every_hit: Some(|f| {
        if f.active != f.member_of(&LUCIELLE_RESONATOR) {
            answer_field(f, &MOBY_ANSWERS, &[]);
        }
    }),
    lost_with_it: &[&MOBY_ANSWERS],
    ..BUFF
};
static MOBY_ANSWERS: Effect = Effect {
    rows: rows(&[buff(1513406004)]),
    duration: B1513.lasts(1513406004),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            let lucielle = f.member_of(&LUCIELLE_RESONATOR);
            if f.on_field != Some(lucielle) {
                f.queue_on(lucielle, &MOBY_AID_SHOT);
                f.remove_on(f.team(), &MOBY_AID, 1);
            }
        }),
        ..B1513.ticks(1513406004)
    }),
    ..BUFF
};

static QUICK_DRAW_DUEL: Effect = Effect {
    name: "Lucielle S1: Quick-Draw Duel",
    rows: rows(&[buff(1513817003)]),
    lost_at_end: Trigger::Action(&[&FLASH, &PERFECT, &OVERCHARGE]),
    ..BUFF
};
static QUICK_DRAW_DUEL_SHOT: Action = Action {
    name: named("Heavy - Quick Draw: Perfect").note("S1"),
    scaling: Scaling::Tune,
    end_skill: Some(0),
    plays: &[play(M1513, "damage 15132010240").apart()],
    ..LUCIELLE_ACTION
};
static S1: Effect = Effect {
    name: "Lucielle S1: Quick-Draw Duel",
    rows: rows(&[buff(1513816001), buff(1513817001)]),
    at_start: &[Change { gives: &[own(&QUICK_DRAW_DUEL)], ..CHANGE }],
    on_cast: Some(|f| {
        if f.runs(&REEL_IN_THE_BIG_ONE) {
            for member in 0..f.team() {
                f.apply_on(member, &SYNCHRONY, 1);
                f.apply_on(member, &PURSUIT, 1);
            }
        }
    }),
    ..PIECE
};
static MIND_AND_HEART: Effect = Effect {
    name: "Lucielle S2: Concord - Interfered Cap",
    rows: rows(&[buff(1513819002)]),
    duration: B1513.lasts(1513819002),
    ..BUFF
};
static MIND_AND_HEART_CAP: Effect = Effect {
    rows: rows(&[buff(1513819001)]),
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
static S2: Effect = Effect {
    name: "Lucielle S2: Mind and Heart",
    rows: rows(&[buff(1513818011)]),
    at_start: &[Change { gives: &[team(&MIND_AND_HEART_CAP)], ..CHANGE }],
    at_cast: &[Change { when: Trigger::Action(&[&HIGH_NOON, &REEL_IN_THE_BIG_ONE]), gives: &[own(&AMBUSH)], ..CHANGE }],
    ..PIECE
};
static WATCH_DRAIN: Effect = Effect {
    rows: rows(&[buff(1513820013), buff(1513820021)]),
    max_stacks: 3,
    tick: Some(Tick {
        every: Every::Time(B1513.period(1513820021)),
        fire: Fire::Now(|f| {
            lose_hp(f);
            f.remove(&WATCH_DRAIN, 1);
        }),
        ..TICK
    }),
    ..BUFF
};
static S3: Effect = Effect {
    name: "Lucielle S3: A Watch at Storm's End",
    rows: rows(&[buff(1513820001), buff(1513820011), buff(1513820031)]),
    at_start: &[Change { gives: &[own(&WATCH_AT_STORMS_END)], ..CHANGE }],
    ..PIECE
};
static S4: Effect = Effect {
    name: "Lucielle S4: Beyond the Sunset",
    when: Trigger::Action(&[&QUICK_DRAW_DUEL_SHOT]),
    ..B1513.buff(sequence(4)).worn()
};
const WAVE_CRASHERS: Trigger = Trigger::Action(&[&WAVE_CHASER1, &WAVE_CHASER2, &WAVE_CHASER3]);
static S5: Effect = Effect {
    name: "Lucielle S5: Unspoken Understanding",
    rows: rows(&[buff(1513822001), buff(1513822002)]),
    converts: &[
        Convert { when: WAVE_CRASHERS, ..per_er(0.5, 80.0, (CritRate, ANY)) },
        Convert { when: WAVE_CRASHERS, ..per_er(0.25, 40.0, (DmgBonus, SPECTRO)) },
    ],
    ..PIECE
};
static S6: Effect = Effect {
    name: "Lucielle S6: What I Believe In",
    rows: rows(&[sequence(6), buff(1513823001)]),
    when: Trigger::Action(&[&REEL_IN_THE_BIG_ONE]),
    ..B1513.buff(sequence(6)).worn()
};

static INHERENT_1: Effect = Effect { name: "Inherent: Second Heartbeat", ..PIECE };
static INHERENT_2: Effect = Effect { name: "Inherent: Moby Jr.'s Blessing", ..PIECE };
pub static LUCIELLE_RESONATOR: Resonator = Resonator {
    effect: Effect {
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
    ..resonator!(1513, "Lucielle")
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
            rotation![
                ROD_TECHNIQUE_SKILL,
                WAVE_CHASER1,
                WAVE_CHASER2.commit(0),
                DODGE,
                WAVE_CHASER2,
                WAVE_CHASER3.hit(1)
            ],
            echoes(),
            rotation![REEL_IN_THE_BIG_ONE, BA1.insta(), JUSTICE_CALLS],
        ]
        .concat();
        let visit = [rotation![HIGH_NOON], waves.clone()].concat();
        let base = [rotation![SWAP_IN, BA1, BA2, BA3], waves, visit.clone()].concat();
        if sequence < 3 {
            return vec![base];
        }
        let opener = [
            rotation![SWAP_IN, BA1, REEL_IN_THE_BIG_ONE_WATCH, ROD_TECHNIQUE_SKILL],
            echoes(),
            rotation![JUSTICE_CALLS],
        ];
        vec![[opener.concat(), visit].concat(), base]
    },
    min_er: 260.0,
    ..LOADOUT
};
