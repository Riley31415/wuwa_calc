use crate::buffs::B1211;
use crate::bullets::F1211;
use crate::cooldowns::{K1211, P1211};
use crate::echoes::lahairoi::*;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::septimont::{CLAWPRINT, LIONESS_OF_GLORY, LIONESS_OF_GLORY_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::gear::Weapons;
use crate::resonators::aero::qingxiao::QINGXIAO_RESONATOR;
use crate::resonators::fusion::aemeath::AEMEATH_RESONATOR;
use crate::resonators::spectro::luuk::LUUK_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::AUGMENT;
use crate::weapons::rectifier::{FORGED_DWARF_STAR, STRINGMASTER};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES};

const DENIA_ACTION: Action = Action { renames: &[(Forte2, Kind::None), (Forte3, Forte2)], ..ACTION };
const IN_STAGECRAFT: Action = Action { holds: &[&STAGECRAFT_FORM], ..DENIA_ACTION };
const IN_BREAKDOWN: Action = Action { holds: &[&BREAKDOWN_FORM], ..DENIA_ACTION };
const STAGECRAFT_BASIC: Action = Action { input_priority: 1, ..IN_STAGECRAFT };
const BREAKDOWN_BASIC: Action = Action { input_priority: 1, ..IN_BREAKDOWN };

static STAGECRAFT_FORM: Effect = Effect { name: "Denia: Stagecraft Form", rows: rows(&[buff(1211100001)]), ..BUFF };
static BREAKDOWN_FORM: Effect = Effect {
    name: "Denia: Breakdown Form",
    rows: rows(&[buff(1211100002)]),
    on_hit: Some(|f| {
        if let Some(hit) = f.hit().filter(|hit| hit.mv > 0.0)
            && spends_void(f)
        {
            f.gain(&[(Forte2, hit.gives[Forte2])]);
        }
    }),
    retypes: Some((Trigger::If(spends_void), LIBERATION)),
    stats: &[(MulMv, 50.0, ANY)],
    when: Trigger::If(spends_void),
    ..BUFF
};
// The cast has already paid its Void Particle when its hits land, so it is added back
fn spends_void(f: &Fight) -> bool {
    let paid = f.press.gives[Forte1];
    paid < 0.0 && f.press.shots.iter().any(|shot| shot.gives[Forte2] > 0.0) && f.forte(1) - paid > 0.0
}
fn max_dark_core(f: &Fight) -> i32 {
    if f.is_held(&S3) { 5 } else { 3 }
}
static DARK_CORE: Effect = Effect {
    name: "Denia: Dark Core",
    rows: rows(&[buff(1211300101), buff(1211300201), buff(1211300301), buff(1211300401), buff(1211300501)]),
    // S3's cap, trimmed to 3 without it: only an enemy debuff's can be raised
    max_stacks: 5,
    on_cast: Some(|f| {
        let over = f.stacks_of(&DARK_CORE) - max_dark_core(f);
        if over > 0 {
            f.remove(&DARK_CORE, over);
        }
    }),
    apply: Some(|f, row| {
        if f.runs(&BANISH_BREAKDOWN_FORM2) {
            row.add(AddMv, 16801.5 * (f.stacks - 1) as f64, ANY);
        }
    }),
    after_hit: &[Change {
        when: Trigger::All(&[Trigger::Action(&[&BANISH_BREAKDOWN_FORM2]), LAST_HIT]),
        takes: &[own(&DARK_CORE)],
        ..CHANGE
    }],
    ..BUFF
};
const LAST_HIT: Trigger = Trigger::If(Fight::last_hit);

const fn lay_gap(name: &'static str, rows: Rows) -> Effect {
    Effect { name, rows, duration: P1211.cooldown_of(rows), ..BUFF }
}
fn lay_every_2s(f: &mut Fight, gap: E, n: i32) {
    if f.is_held(gap) {
        return;
    }
    f.apply(gap, 1);
    if f.is_held(&MODE_BURST) {
        f.apply_on(f.enemy(), &BURST, n);
    } else {
        lay_shifting(f, &STRAIN_SHIFTING);
    }
}
// On a bullet of its own behind each hit.
const fn laid(lay: Hook) -> Bullet {
    Bullet { at: At::BehindEach(5), element: NONE, kind: NONE, subtype: NONE, on_hit: Some(lay), ..BULLET }
}
static STAGECRAFT_3_GAP: Effect =
    lay_gap("Denia: Stagecraft Form Stage 3 (lay cooldown)", rows(&[passive(1211703016), passive(1211703026)]));
static STAGECRAFT_4_GAP: Effect =
    lay_gap("Denia: Stagecraft Form Stage 4 (lay cooldown)", rows(&[passive(1211703018), passive(1211703028)]));
static BREAKDOWN_3_GAP: Effect =
    lay_gap("Denia: Breakdown Form Stage 3 (lay cooldown)", rows(&[passive(1211703015), passive(1211703025)]));
static BREAKDOWN_4_GAP: Effect =
    lay_gap("Denia: Breakdown Form Stage 4 (lay cooldown)", rows(&[passive(1211703017), passive(1211703027)]));
static MIDAIR_3_GAP: Effect =
    lay_gap("Denia: Mid-air Breakdown Form Stage 3 (lay cooldown)", rows(&[passive(1211703115), passive(1211703125)]));
static MIDAIR_4_GAP: Effect =
    lay_gap("Denia: Mid-air Breakdown Form Stage 4 (lay cooldown)", rows(&[passive(1211703117), passive(1211703127)]));
static FINAL_ACT_STAGECRAFT_GAP: Effect =
    lay_gap("Denia: Final Act - Stagecraft Form (lay cooldown)", rows(&[passive(1211703013), passive(1211703023)]));
static FINAL_ACT_BREAKDOWN_GAP: Effect =
    lay_gap("Denia: Final Act - Breakdown Form (lay cooldown)", rows(&[passive(1211703014), passive(1211703024)]));
static EROSION_FIELD_GAP: Effect =
    lay_gap("Denia: Erosion Field (lay cooldown)", rows(&[passive(1211703019), passive(1211703029)]));
static ITS_BEEN_A_WHILE_GAP: Effect =
    lay_gap("Denia: It's Been A While! (lay cooldown)", rows(&[passive(1211703011), passive(1211703021)]));
static KNOCK_KNOCK_GAP: Effect =
    lay_gap("Denia: Knock Knock (lay cooldown)", rows(&[passive(1211703012), passive(1211703022)]));
const LAY_BREAKDOWN_3: Hook = |f| lay_every_2s(f, &BREAKDOWN_3_GAP, 1);
const LAY_MIDAIR_3: Hook = |f| lay_every_2s(f, &MIDAIR_3_GAP, 1);
const LAY_EROSION_FIELD: Hook = |f| lay_every_2s(f, &EROSION_FIELD_GAP, 2);

static BA1: Action = Action {
    plays: &[play(M1211, "1211001 AM_AttackI-01")],
    cast_position: Grounded,
    lacks: &[&BREAKDOWN_FORM],
    input_priority: 0,
    also: &[Input::SwapIn],
    ..STAGECRAFT_BASIC
};
static BA2: Action = Action { plays: &[play(M1211, "1211002 AM_AttackI-02")], after: &[&BA1], ..STAGECRAFT_BASIC };
static BA3: Action = Action {
    plays: &[play(M1211, "1211003 AM_AttackI-03")],
    bullets: &[laid(|f| lay_every_2s(f, &STAGECRAFT_3_GAP, 1))],
    after: &[&BA2],
    ..STAGECRAFT_BASIC
};
static BA4: Action = Action {
    plays: &[play(M1211, "1211004 AM_AttackI-04")],
    bullets: &[laid(|f| lay_every_2s(f, &STAGECRAFT_4_GAP, 1))],
    after: &[&BA3, &DC, &ITS_BEEN_A_WHILE],
    ..STAGECRAFT_BASIC
};
static HA: Action = Action { plays: &[play(M1211, "1211011 AM_Hold01")], cast_position: Grounded, ..IN_STAGECRAFT };
static PLUNGE: Action = Action {
    plays: &[play(M1211, "1211021 AM_AirAttack_Start"), play(M1211, "1211021 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    lacks: &[&BREAKDOWN_FORM],
    also: &[Input::SwapIn],
    ..IN_STAGECRAFT
};
static DC: Action =
    Action { plays: &[play(M1211, "1211031 AM_AttackI-03_limit")], cast_position: Grounded, ..IN_STAGECRAFT };

static BREAKDOWN_FORM1: Action = Action {
    plays: &[play(M1211, "1211005 AM_AttackII_01")],
    casts: &[(Forte1, -18.0)],
    cast_position: Grounded,
    input_priority: 0,
    also: &[Input::SwapIn],
    ..BREAKDOWN_BASIC
};
static BREAKDOWN_FORM2: Action = Action {
    plays: &[play(M1211, "1211006 AM_AttackII_02")],
    casts: &[(Forte1, -46.0)],
    after: &[&BREAKDOWN_FORM1],
    ..BREAKDOWN_BASIC
};
static BREAKDOWN_FORM3: Action = Action {
    plays: &[play(M1211, "1211007 AM_AttackII_03")],
    bullets: &[laid(LAY_BREAKDOWN_3)],
    casts: &[(Forte1, -30.0)],
    after: &[&BREAKDOWN_FORM2],
    ..BREAKDOWN_BASIC
};
static BREAKDOWN_FORM4: Action = Action {
    plays: &[play(M1211, "1211008 AM_AttackII_04")],
    bullets: &[laid(|f| lay_every_2s(f, &BREAKDOWN_4_GAP, 1))],
    casts: &[(Forte1, -58.0)],
    after: &[&BREAKDOWN_FORM3, &BREAKDOWN_FORM_DC],
    cast_position: Grounded,
    ..BREAKDOWN_BASIC
};
static BREAKDOWN_FORM4_HOLD: Action = Action {
    input_priority: 1,
    after: &[&BREAKDOWN_FORM3, &BREAKDOWN_FORM_DC],
    cast_position: Grounded,
    holds: &[&BREAKDOWN_FORM],
    ..on_input(&BREAKDOWN_FORM4, Input::BasicHold)
};
static BREAKDOWN_FORM_MA1: Action = Action {
    plays: &[play(M1211, "1211025 AM_AirAttackII_01_Start")],
    casts: &[(Forte1, -18.0)],
    cast_position: Midair,
    input_priority: 0,
    ..BREAKDOWN_BASIC
};
static BREAKDOWN_FORM_MA2: Action = Action {
    plays: &[play(M1211, "1211026 AM_AirAttackII_02_Start")],
    casts: &[(Forte1, -46.0)],
    after: &[&BREAKDOWN_FORM_MA1],
    cast_position: Midair,
    ..BREAKDOWN_BASIC
};
static BREAKDOWN_FORM_MA3: Action = Action {
    plays: &[play(M1211, "1211027 AM_AirAttackII_03_Start")],
    bullets: &[laid(LAY_MIDAIR_3)],
    casts: &[(Forte1, -30.0)],
    after: &[&BREAKDOWN_FORM_MA2],
    cast_position: Midair,
    ..BREAKDOWN_BASIC
};
static BREAKDOWN_FORM_MA4: Action = Action {
    plays: &[play(M1211, "1211028 AM_AirAttackII_04_Start")],
    bullets: &[laid(|f| lay_every_2s(f, &MIDAIR_4_GAP, 1))],
    casts: &[(Forte1, -58.0)],
    after: &[&BREAKDOWN_FORM_MA3, &BREAKDOWN_FORM_DC, &BREAKDOWN_FORM_DC_MID_AIR],
    in_window: true,
    cast_position: Midair,
    ..BREAKDOWN_BASIC
};
static BREAKDOWN_FORM_HA: Action = Action {
    plays: &[play(M1211, "1211015 AM_Hold02")],
    casts: &[(Forte1, -66.0)],
    cast_position: Grounded,
    ..IN_BREAKDOWN
};
static BREAKDOWN_FORM_MA: Action = Action {
    plays: &[play(M1211, "1211022 AM_AirAttack_Start02"), play(M1211, "1211022 AM_AirAttack_End02 midair")],
    casts: &[(Forte1, -37.0)],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    ..IN_BREAKDOWN
};
const BREAKDOWN_COUNTER: Action = Action { casts: &[(Forte1, -52.0)], ..IN_BREAKDOWN };
static BREAKDOWN_FORM_DC: Action = Action {
    plays: &[play(M1211, "1211032 AM_AttackII_03")],
    cast_position: Grounded,
    bullets: &[laid(LAY_BREAKDOWN_3)],
    ..BREAKDOWN_COUNTER
};
static BREAKDOWN_FORM_DC_MID_AIR: Action = Action {
    plays: &[play(M1211, "1211033 AM_AirAttackII_03_Start")],
    bullets: &[laid(LAY_MIDAIR_3)],
    cast_position: Midair,
    ..BREAKDOWN_COUNTER
};

static PHANTOM_BUBBLE_STAGECRAFT_FORM: Action = Action {
    plays: &[play(M1211, "1211041 AM_Skill_01")],
    input_priority: 2,
    cast_position: Grounded,
    ..IN_STAGECRAFT
};
static BECKON_CD: Cooldown = K1211.cooldown(1211045);
static BECKON_BREAKDOWN_FORM: Action =
    Action { plays: &[play(M1211, "1211045 AM_Skill_02_Start")], shared_cooldown: Some(&BECKON_CD), ..IN_BREAKDOWN };
static BANISH_BREAKDOWN_FORM1: Action = Action {
    name: named("Banish: Breakdown Form").stage(1),
    plays: &[play(M1211, "1211047 AM_Skill_02_Ex1_Start")],
    shared_cooldown: Some(&BECKON_CD),
    input_priority: 1,
    holds: &[&BREAKDOWN_FORM, &DARK_CORE],
    ..DENIA_ACTION
};
static BANISH_BREAKDOWN_FORM2: Action = Action {
    name: named("Banish: Breakdown Form").stage(2),
    plays: &[play(M1211, "1211048 AM_Skill_02_Ex2_Start forte2=1")],
    input: Input::Skill,
    also: &[Input::Basic],
    input_priority: 2,
    after: &[&BANISH_BREAKDOWN_FORM1],
    ..IN_BREAKDOWN
};

static FINAL_ACT_STAGECRAFT_FORM: Action = Action {
    plays: &[play(M1211, "1211051 AM_Burst01")],
    bullets: &[laid(|f| lay_every_2s(f, &FINAL_ACT_STAGECRAFT_GAP, 2))],
    effect: Effect {
        at_cast: &[Change {
            takes: &[own(&ENTROPY_STAGECRAFT), own(&STAGECRAFT_FORM)],
            gives: &[own(&ENTROPY_BREAKDOWN), own(&BREAKDOWN_FORM)],
            ..CHANGE
        }],
        ..BUFF
    },
    cast_position: Grounded,
    ..IN_STAGECRAFT
};
static FINAL_ACT_BREAKDOWN_FORM: Action = Action {
    plays: &[play(M1211, "1211053 AM_Burst02").first_hits(4)],
    bullets: &[laid(|f| lay_every_2s(f, &FINAL_ACT_BREAKDOWN_GAP, 2))],
    needs: &[Need::Least(Forte2, 100.0)],
    empties: &[Forte1, Forte2],
    effect: Effect {
        on_cast: Some(|f| f.cancel(&[&EROSION_FIELD])),
        at_cast: &[
            Change {
                takes: &[own(&BREAKDOWN_FORM)],
                gives: &[own(&ENTROPY_STAGECRAFT), own(&STAGECRAFT_FORM)],
                ..CHANGE
            },
            Change { when: Trigger::Held(&S4), plays: &[&EROSION_FIELD_S4], ..CHANGE },
            Change { when: Trigger::Not(&Trigger::Held(&S4)), plays: &[&EROSION_FIELD], ..CHANGE },
        ],
        ..BUFF
    },
    ..IN_BREAKDOWN
};
const EROSION_PULL: Hit = play(M1211, "damage 1211990011").hits[0];
const fn erosion_pulls<const BULLETS: usize>(field: u64) -> [Bullet; BULLETS] {
    let mut out = [laid(LAY_EROSION_FIELD); BULLETS];
    let (first, every) = (145 + F1211.after(field, 1211990011), F1211.every(field, 1211990011));
    let mut i = 0;
    while i < BULLETS - 1 {
        out[i] = Bullet { at: At::Frame(first + every * i as i32), mv: Some(EROSION_PULL.mv), ..BULLET };
        i += 1;
    }
    out
}
const EROSION_FIELD_DEF: Action = Action {
    name: named("Forte - Erosion Field"),
    element: FUSION,
    scaling: Scaling::Atk,
    node: Node::Forte,
    kind: LIBERATION,
    ..DENIA_ACTION
};
static EROSION_FIELD: Action = Action { bullets: &erosion_pulls::<9>(1211990001), ..EROSION_FIELD_DEF };
static EROSION_FIELD_S4: Action =
    Action { bullets: &erosion_pulls::<11>(1211990002), form_of: Some(&EROSION_FIELD), ..EROSION_FIELD_DEF };
static EROSION_BURST: Action = Action {
    name: named("Forte - Erosion Field: Fusion Burst"),
    element: FUSION,
    kind: STATUS,
    subtype: FUSION_BURST,
    scaling: Scaling::Dot,
    bullets: &[BULLET],
    ..ACTION
};

static ITS_BEEN_A_WHILE: Action = Action {
    plays: &[play(M1211, "1211061 AM_SkillQTE_01")],
    bullets: &[laid(|f| lay_every_2s(f, &ITS_BEEN_A_WHILE_GAP, 2))],
    lacks: &[&BREAKDOWN_FORM],
    effect: Effect { at_cast: &[Change { gives: &[own(&DARK_CORE)], ..CHANGE }], ..BUFF },
    ..DENIA_ACTION
};
static KNOCK_KNOCK: Action = Action {
    plays: &[play(M1211, "1211062 AM_SkillQTE_02")],
    bullets: &[laid(|f| lay_every_2s(f, &KNOCK_KNOCK_GAP, 2))],
    effect: Effect {
        at_cast: &[Change {
            takes: &[own(&ENTROPY_STAGECRAFT)],
            gives: &[own(&ENTROPY_BREAKDOWN), own(&DARK_CORE)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..IN_BREAKDOWN
};
static UNFINISHED_LIES: Action = Action {
    name: named("Unfinished Lies"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect {
        at_cast: &[
            Change { when: IN_BURST, gives: &[team(&UNFINISHED_LIES_BURST)], ..CHANGE },
            Change { when: Trigger::Not(&IN_BURST), gives: &[qte(&UNFINISHED_LIES_STRAIN)], ..CHANGE },
        ],
        ..BUFF
    },
    ..DENIA_ACTION
};

const IN_BURST: Trigger = Trigger::Held(&MODE_BURST);
static MODE_BURST: Effect = Effect { name: "Resonance Mode - Fusion Burst", ..PIECE };
static MODE_STRAIN: Effect = Effect {
    name: "Resonance Mode - Tune Strain",
    rows: rows(&[buff(1001009002)]),
    on_start: Some(|f| f.raise_max(&STRAIN_INTERFERED, 1)),
    at_start: &[Change { gives: &[own(&DENIA_STRAIN_PAYOUT), team(&OFFTUNE_SURGE), enemy(&TUNE_SHIFTABLE)], ..CHANGE }],
    ..PIECE
};
static DENIA_STRAIN_PAYOUT: Effect = Effect { rows: rows(&[buff(1211704010)]), ..STRAIN_PAYOUT };
static OFFTUNE_SURGE: Effect = Effect {
    name: "Resonance Mode - Tune Strain",
    rows: rows(&[passive(1211701105), buff(1211701106), passive(1211701115), buff(1211701116)]),
    every_hit: Some(|f| {
        if f.applied(&STRAIN_SHIFTING) == 0 {
            return;
        }
        let surge = &[(DirectOfftune, MAX_OFFTUNE / 2.0)];
        f.gain(surge);
        if f.is_held(&S2) {
            f.as_gear(&S2, |f| f.gain(surge));
        }
        // Not in `on_after_hit`: a Shifting laid by a hit that deals nothing never runs it
        f.revoke_on(f.team(), &OFFTUNE_SURGE);
    }),
    ..BUFF
};

static ENTROPY_BREAKDOWN: Effect = Effect {
    name: "Entropy Shift: Breakdown Form",
    rows: rows(&[buff(1211100011)]),
    duration: B1211.lasts(1211100011),
    stats: &[B1211.line(1211100011)],
    on_cast: Some(|f| {
        let ends = f.runs(&FINAL_ACT_BREAKDOWN_FORM);
        if f.is_held(&ENTROPY_STAGECRAFT) && !ends {
            f.revoke(&ENTROPY_BREAKDOWN);
        }
        if f.is_held(&S3) && ends {
            f.as_gear(&S3, |f| f.gain(&[(Concerto, 3000.0)]));
        }
    }),
    ..BUFF
};
static ENTROPY_STAGECRAFT: Effect = Effect {
    name: "Entropy Shift: Stagecraft Form",
    rows: rows(&[buff(1211400001), buff(1211400004)]),
    duration: B1211.lasts(1211400001),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            f.gain(&[(Forte1, 1.0)]);
            if f.is_held(&S3) {
                f.as_gear(&S3, |f| f.gain(&[(Forte1, 3.0)]));
            }
        }),
        ..B1211.ticks(1211400001)
    }),
    ..BUFF
};
static DARK_CORE_REGEN: Effect = Effect {
    name: "Denia: Dark Core (regen)",
    rows: rows(&[buff(1211300001), buff(1211300002)]),
    tick: Some(Tick {
        every: Every::By(|f| {
            if !f.is_held(&ENTROPY_BREAKDOWN) && !f.is_held(&ENTROPY_STAGECRAFT) {
                Time::NONE
            } else if f.is_held(&S3) {
                const { B1211.period(1211300002) }
            } else {
                const { B1211.period(1211300001) }
            }
        }),
        fire: Fire::Now(|f| {
            if f.stacks_of(&DARK_CORE) < max_dark_core(f) {
                f.apply(&DARK_CORE, 1);
            }
        }),
        ..TICK
    }),
    ..BUFF
};

static INHERENT_1: Effect = Effect {
    name: "Inherent: Vestiges of Falsehood",
    rows: rows(&[passive(1211700101), buff(1211700104), buff(1211700105)]),
    on_start: Some(|f| f.set_forte(1, 20.0)),
    at_start: &[Change { gives: &[own(&DARK_CORE).n(2)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Etched Colors",
    rows: rows(&[buff(1211700201)]),
    at_start: &[Change { gives: &[team(&ETCHED_COLORS_BURST), team(&ETCHED_COLORS_STRAIN)], ..CHANGE }],
    ..PIECE
};
fn denia_shifts_in(f: &Fight, mode: E) -> bool {
    let denia = f.member_of(&DENIA_RESONATOR);
    f.holds(denia, mode) && (f.holds(denia, &ENTROPY_BREAKDOWN) || f.holds(denia, &ENTROPY_STAGECRAFT))
}
const SHIFTS_IN_BURST: Trigger = Trigger::If(|f| denia_shifts_in(f, &MODE_BURST));
const SHIFTS_IN_STRAIN: Trigger = Trigger::If(|f| denia_shifts_in(f, &MODE_STRAIN));
static ETCHED_COLORS_BURST: Effect =
    Effect { name: "Inherent: Etched Colors (burst)", when: SHIFTS_IN_BURST, ..B1211.buff(1211700202) };
static ETCHED_COLORS_STRAIN: Effect = Effect {
    name: "Inherent: Etched Colors (strain)",
    rows: rows(&[buff(1211700203)]),
    stats: &[(TBB, 10.0, ANY)],
    when: SHIFTS_IN_STRAIN,
    converts: &[Convert {
        when: SHIFTS_IN_STRAIN,
        from: OfftuneBuildup,
        over: 100.0,
        per: 0.8,
        most: 40.0,
        to: (TBB, ANY),
        ..CONVERT
    }],
    ..BUFF
};

static UNFINISHED_LIES_BURST: Effect = Effect {
    name: "Denia: Outro (burst)",
    rows: rows(&[buff(2002204203), buff(2002204212), bullet(1211991013)]),
    duration: B1211.lasts(2002204212),
    stats: &[B1211.line(2002204203)],
    ..BUFF
};
static UNFINISHED_LIES_STRAIN: Effect = Effect {
    name: "Denia: Outro (strain)",
    rows: rows(&[buff(2002204204), buff(2002204205), buff(2002204206)]),
    duration: B1211.lasts(2002204204),
    pays: &[
        Pay { when: Trigger::Not(&Trigger::Held(&UNFINISHED_LIES_SHIFTING)), stats: &[B1211.line(2002204204)], ..PAY },
        Pay { when: Trigger::Held(&UNFINISHED_LIES_SHIFTING), stats: &[B1211.line(2002204205)], ..PAY },
    ],
    grants: &[Change {
        when: Trigger::Inflicts(&[&STRAIN_SHIFTING]),
        gives: &[own(&UNFINISHED_LIES_SHIFTING)],
        ..CHANGE
    }],
    lost_on_swap: true,
    lost_with_it: &[&UNFINISHED_LIES_SHIFTING],
    ..BUFF
};
static UNFINISHED_LIES_SHIFTING: Effect = Effect {
    name: "Denia: Outro (shifting)",
    rows: rows(&[buff(2002204207)]),
    duration: B1211.lasts(2002204207),
    lost_on_swap: true,
    ..BUFF
};

static S1: Effect = Effect {
    name: "Denia S1: Silent Glows in a Dimlit Dream",
    rows: rows(&[buff(1211702102), buff(1211702103), passive(1211702103)]),
    stats: &[B1211.line(1211702102)],
    at_start: &[Change { gives: &[own(&ENTROPY_STAGECRAFT)], ..CHANGE }],
    ..PIECE
};
static S2: Effect = Effect {
    name: "Denia S2: Tossed in the Tides of Reality",
    rows: rows(&[sequence(2), passive(1211702202), passive(1211702203), passive(1211702206)]),
    every_hit: Some(|f| {
        let acting = f.active;
        let burst = f.is_held(&MODE_BURST);
        let (status, tides) = if burst { (&BURST, &TIDES_BURST) } else { (&STRAIN_SHIFTING, &TIDES_STRAIN) };
        if f.applied_by(status, acting) > 0 {
            f.apply_on(acting, tides, 1);
        }
        if burst && f.is_type(FUSION_BURST) {
            f.apply(&DEGENERATE_VOIDMATTER, 1);
        }
    }),
    stats: &[B1211.line(sequence(2))],
    when: Trigger::Action(&[&BANISH_BREAKDOWN_FORM1, &BANISH_BREAKDOWN_FORM2]),
    ..PIECE
};
static TIDES_BURST: Effect =
    Effect { name: "Denia S2: Tossed in the Tides of Reality (burst)", ..B1211.buff(1211702204) };
static DEGENERATE_VOIDMATTER: Effect = Effect {
    name: "Denia S2: Degenerate Voidmatter",
    rows: rows(&[buff(1211702207)]),
    max_stacks: 10,
    duration: B1211.lasts(1211702207),
    stats: &[B1211.line(1211702207)],
    per_stack: true,
    ..BUFF
};
static TIDES_STRAIN: Effect =
    Effect { name: "Denia S2: Tossed in the Tides of Reality (strain)", ..B1211.buff(1211702205) };
const SPENDS_FULL_CORE: Trigger = Trigger::All(&[
    Trigger::Action(&[&BA4, &PHANTOM_BUBBLE_STAGECRAFT_FORM]),
    Trigger::If(|f| f.stacks_of(&DARK_CORE) >= 5),
]);
static S3: Effect = Effect {
    name: "Denia S3: Through Dark and Wind, the Erlking Follows",
    rows: rows(&[sequence(3), buff(1211702303), buff(1211702305), buff(1211702306)]),
    on_start: Some(|f| f.set_forte(1, 100.0)),
    at_start: &[Change { gives: &[own(&DARK_CORE).n(5)], ..CHANGE }],
    retypes: Some((SPENDS_FULL_CORE, LIBERATION)),
    pays: &[
        Pay { when: Trigger::Action(&[&FINAL_ACT_BREAKDOWN_FORM]), stats: &[B1211.line(sequence(3))], ..PAY },
        Pay {
            when: Trigger::All(&[
                SPENDS_FULL_CORE,
                Trigger::Any(&[Trigger::Bullet(&BA4, 0), Trigger::Bullet(&PHANTOM_BUBBLE_STAGECRAFT_FORM, -1)]),
            ]),
            stats: &[(AddMv, 120000.0, ANY)],
            ..PAY
        },
    ],
    after_hit: &[Change { when: Trigger::All(&[SPENDS_FULL_CORE, LAST_HIT]), takes: &[own(&DARK_CORE)], ..CHANGE }],
    ..PIECE
};
static S4: Effect = Effect { name: "Denia S4: From the Far Beyond, to the Far Beyond", ..PIECE };
static S5: Effect = Effect {
    name: "Denia S5: If Lies Patch Up a Heart",
    when: Trigger::Action(&[&FINAL_ACT_STAGECRAFT_FORM]),
    ..B1211.buff(1211702501).worn()
};
static EROSION_BURST_SPENT: Effect = Effect { rows: rows(&[buff(1211702612)]), ..BUFF };
static S6: Effect = Effect {
    name: "Denia S6: May You Find Your Sun in the Silence",
    rows: rows(&[buff(1211702602), buff(1211702622), buff(1211702603), buff(1211702604)]),
    at_start: &[Change { gives: &[team(&S6_STRAIN)], ..CHANGE }],
    pays: &[
        Pay { when: Trigger::Action(&[&EROSION_BURST]), stats: &[(MulMv, 200.0, ANY)], ..PAY },
        Pay {
            when: Trigger::Any(&[Trigger::Held(&ENTROPY_BREAKDOWN), Trigger::Held(&ENTROPY_STAGECRAFT)]),
            stats: &[B1211.line(1211702604), B1211.line(1211702603)],
            ..PAY
        },
    ],
    at_hit: &[
        Change {
            when: Trigger::All(&[
                IN_BURST,
                Trigger::Action(&[&EROSION_FIELD]),
                Trigger::If(|f| f.hit().is_some_and(|hit| hit.mv > 0.0)),
                Trigger::Enemy(&BURST),
                Trigger::Not(&Trigger::Enemy(&EROSION_BURST_SPENT)),
            ]),
            gives: &[enemy(&EROSION_BURST_SPENT)],
            plays: &[&EROSION_BURST],
            ..CHANGE
        },
        Change { when: Trigger::Action(&[&FINAL_ACT_BREAKDOWN_FORM]), takes: &[enemy(&EROSION_BURST_SPENT)], ..CHANGE },
    ],
    ..PIECE
};
static S6_STRAIN_GAP: Effect =
    Effect { rows: rows(&[passive(1211702605)]), duration: P1211.cooldown(1211702605), ..BUFF };
// At the hit, ahead of the break converting Shifting: the game checks the target as the hit found it
static S6_STRAIN: Effect = Effect {
    rows: rows(&[passive(1211702605)]),
    at_hit: &[Change {
        when: Trigger::All(&[
            Trigger::Type(&[BREAK]),
            Trigger::If(|f| f.hit().is_some_and(|hit| hit.mv > 0.0)),
            Trigger::Enemy(&STRAIN_SHIFTING),
            Trigger::Not(&Trigger::Enemy(&S6_STRAIN_GAP)),
        ]),
        gives: &[enemy(&S6_STRAIN_GAP), enemy(&STRAIN_INTERFERED)],
        ..CHANGE
    }],
    ..BUFF
};

pub static DENIA_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Denia",
        at_start: &[Change { gives: &[own(&STAGECRAFT_FORM), own(&DARK_CORE_REGEN)], ..CHANGE }],
        ..PIECE
    },
    max_forte: Some([100.0, 100.0, 0.0]),
    ..resonator!(1211, "Denia")
};

const WEAPONS: &[&Weapons] = &[&FORGED_DWARF_STAR, &COSMIC_RIPPLES, &BOSON_ASTROLABE, &STRINGMASTER, &AUGMENT];
fn visit(basics: Vec<Word>, echoes: Vec<Word>) -> Vec<Word> {
    let nuke = rotation![BANISH_BREAKDOWN_FORM1, BANISH_BREAKDOWN_FORM2, FINAL_ACT_BREAKDOWN_FORM];
    [rotation![FINAL_ACT_STAGECRAFT_FORM], basics, nuke, echoes, rotation![UNFINISHED_LIES]].concat()
}
fn two_visits(first: Vec<Word>, second: Vec<Word>) -> Vec<Word> {
    let (swap_in, intro) = (
        rotation![SWAP_IN, BA1, PHANTOM_BUBBLE_STAGECRAFT_FORM],
        rotation![ITS_BEEN_A_WHILE, BA4, PHANTOM_BUBBLE_STAGECRAFT_FORM],
    );
    [swap_in, first, intro, second].concat()
}
fn one_echo() -> Vec<Word> {
    rotation![TRICKSTER, LIONESS_OF_GLORY, SIGILLUM]
}
fn any_echo() -> Vec<Word> {
    [one_echo(), rotation![VOIDWING_MOTH.insta(), HYVATIA]].concat()
}

pub static DENIA_BURST: Loadout = Loadout {
    id: 12111,
    resonator: &DENIA_RESONATOR,
    weapons: WEAPONS,
    sets: &[
        five(&TRICKSTER_MAINSLOT, &CHROMATIC_FOAM),
        five(&LIONESS_OF_GLORY_MAINSLOT, &CLAWPRINT),
        five(&SIGILLUM_MAINSLOT, &TRAILBLAZING_STAR),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Fusion3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::Liberation, Sub::AtkPct, Sub::FlatAtk, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Skill, Sub::Basic])
    },
    rotations: |sequence| {
        let basics = || rotation![BREAKDOWN_FORM1, BREAKDOWN_FORM2, BREAKDOWN_FORM3, BREAKDOWN_FORM4];
        let midair = rotation![
            BREAKDOWN_FORM1,
            BREAKDOWN_FORM2.commit(0),
            JUMP,
            BREAKDOWN_FORM_MA1,
            BREAKDOWN_FORM_MA2,
            BREAKDOWN_FORM_MA3,
            BREAKDOWN_FORM_MA4
        ];
        let short = visit(basics(), any_echo());
        let long = visit([basics(), basics()].concat(), one_echo());
        if sequence < 3 {
            vec![two_visits(visit(midair, any_echo()), short), two_visits(long.clone(), long)]
        } else {
            let opener = || rotation![SWAP_IN, BA1, BA2, ITS_BEEN_A_WHILE];
            vec![[opener(), short].concat(), [opener(), long].concat()]
        }
    },
    mode: Some(&MODE_BURST),
    ..LOADOUT
};
pub static DENIA_STRAIN: Loadout = Loadout {
    id: 12112,
    resonator: &DENIA_RESONATOR,
    weapons: WEAPONS,
    sets: &[
        five(&VOIDWING_MOTH_MAINSLOT, &REEL).requires(&[&AEMEATH_RESONATOR, &LUUK_RESONATOR, &QINGXIAO_RESONATOR]),
        five(&HYVATIA_MAINSLOT, &NEONLIGHT_LEAP),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Fusion3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::Liberation, Sub::AtkPct, Sub::FlatAtk, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Liberation, Sub::AtkPct, Sub::FlatAtk, Sub::Skill, Sub::Basic])
    },
    rotations: |sequence| {
        let midair =
            rotation![BREAKDOWN_FORM1, BREAKDOWN_FORM2.commit(0), JUMP, BREAKDOWN_FORM_MA1, BREAKDOWN_FORM_MA2];
        let main = visit(midair.clone(), any_echo());
        vec![if sequence < 3 {
            let dodged = [rotation![BREAKDOWN_FORM1, BREAKDOWN_FORM2.commit(0), DODGE], midair].concat();
            two_visits(visit(dodged, any_echo()), main)
        } else {
            [rotation![SWAP_IN, BA1, ITS_BEEN_A_WHILE], main].concat()
        }]
    },
    mode: Some(&MODE_STRAIN),
    ..LOADOUT
};
