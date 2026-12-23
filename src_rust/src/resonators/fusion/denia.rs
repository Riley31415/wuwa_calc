use crate::echoes::lahairoi::*;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::septimont::{CLAWPRINT, LIONESS_OF_GLORY, LIONESS_OF_GLORY_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::aero::qingxiao::QINGXIAO_RESONATOR;
use crate::resonators::fusion::aemeath::AEMEATH_RESONATOR;
use crate::resonators::spectro::luuk::LUUK_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::AUGMENT;
use crate::weapons::rectifier::{FORGED_DWARF_STAR, STRINGMASTER};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES};

const DENIA_ACTION: Action = Action {
    element: FUSION,
    scaling: Scaling::Atk,
    renames: &[(Kind::Forte2, None), (Kind::Forte3, Some(Kind::Forte2))],
    ..ACTION
};
const IN_STAGECRAFT: Action = Action { holds: &[&STAGECRAFT_FORM], ..DENIA_ACTION };
const IN_BREAKDOWN: Action = Action { holds: &[&BREAKDOWN_FORM], ..DENIA_ACTION };
const STAGECRAFT_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..IN_STAGECRAFT };
const BREAKDOWN_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..IN_BREAKDOWN };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static STAGECRAFT_FORM: Gear = Gear { name: "Denia: Stagecraft Form", ..BUFF };
static BREAKDOWN_FORM: Gear = Gear {
    name: "Denia: Breakdown Form",
    on_hit: Some(|f| {
        if let Some(hit) = f.hit().filter(|hit| hit.mv > 0.0)
            && spends_void(f)
        {
            f.retype(LIBERATION);
            f.add_gain(&Gain { forte: [0.0, hit.gives[3], 0.0], ..GAIN });
        }
    }),
    stats: &[(MulMv, 50.0, ANY)],
    when: Trigger::If(spends_void),
    ..BUFF
};
// The cast has already paid its Void Particle when its hits land, so it is added back
fn spends_void(f: &Fight) -> bool {
    let paid = f.press.gives[2];
    paid < 0.0 && f.press.shots.iter().any(|shot| shot.gives[3] > 0.0) && f.forte(1) - paid > 0.0
}
fn max_dark_core(f: &Fight) -> i32 {
    if f.is_held(&S3) { 5 } else { 3 }
}
static DARK_CORE: Gear = Gear {
    name: "Denia: Dark Core",
    // S3's cap, trimmed to 3 without it: only an enemy debuff's can be raised
    max_stacks: 5,
    on_cast: Some(|f| {
        let over = f.stacks_of(&DARK_CORE) - max_dark_core(f);
        if over > 0 {
            f.remove(&DARK_CORE, over);
        }
    }),
    stats: &[(AddMv, 11201.0 * 1.5, ANY)],
    per_stack: true,
    when: Trigger::Action(&[&BANISH2]),
    after_hit: &[Change {
        when: Trigger::All(&[Trigger::Action(&[&BANISH2]), LAST_HIT]),
        takes: &[own(&DARK_CORE)],
        ..CHANGE
    }],
    ..BUFF
};
const LAST_HIT: Trigger = Trigger::If(Fight::last_hit);

const fn lay_gap(name: &'static str) -> Gear {
    Gear { name, duration: Duration::Frames(60 * 2), ..BUFF }
}
fn lay_every_2s(f: &mut Fight, gap: G, n: i32) {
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
    Bullet {
        at: At::BehindEach(5),
        element: Some(ANY),
        kind: Some(ANY),
        subtype: Some(ANY),
        on_hit: Some(lay),
        ..BULLET
    }
}
static STAGECRAFT_3_GAP: Gear = lay_gap("Denia: Stagecraft Form Stage 3 (lay cooldown)");
static STAGECRAFT_4_GAP: Gear = lay_gap("Denia: Stagecraft Form Stage 4 (lay cooldown)");
static BREAKDOWN_3_GAP: Gear = lay_gap("Denia: Breakdown Form Stage 3 (lay cooldown)");
static BREAKDOWN_4_GAP: Gear = lay_gap("Denia: Breakdown Form Stage 4 (lay cooldown)");
static MIDAIR_3_GAP: Gear = lay_gap("Denia: Mid-air Breakdown Form Stage 3 (lay cooldown)");
static MIDAIR_4_GAP: Gear = lay_gap("Denia: Mid-air Breakdown Form Stage 4 (lay cooldown)");
static FINAL_ACT_STAGECRAFT_GAP: Gear = lay_gap("Denia: Final Act - Stagecraft Form (lay cooldown)");
static FINAL_ACT_BREAKDOWN_GAP: Gear = lay_gap("Denia: Final Act - Breakdown Form (lay cooldown)");
static EROSION_FIELD_GAP: Gear = lay_gap("Denia: Erosion Field (lay cooldown)");
static ITS_BEEN_A_WHILE_GAP: Gear = lay_gap("Denia: It's Been A While! (lay cooldown)");
static KNOCK_KNOCK_GAP: Gear = lay_gap("Denia: Knock Knock (lay cooldown)");
const LAY_BREAKDOWN_3: Hook = |f| lay_every_2s(f, &BREAKDOWN_3_GAP, 1);
const LAY_MIDAIR_3: Hook = |f| lay_every_2s(f, &MIDAIR_3_GAP, 1);
const LAY_EROSION_FIELD: Hook = |f| lay_every_2s(f, &EROSION_FIELD_GAP, 2);

const BA1_DEF: Action = Action {
    label: "Stagecraft Form 1",
    plays: &[play(M1211, "1211001 AM_AttackI-01")],
    cast_position: GROUNDED,
    lacks: &[&BREAKDOWN_FORM],
    input_priority: None,
    ..STAGECRAFT_BASIC
};
static BA1: Action = BA1_DEF;
static BA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&BA1), ..BA1_DEF };
static BA2: Action = Action {
    label: "Stagecraft Form 2",
    plays: &[play(M1211, "1211002 AM_AttackI-02")],
    after: &[&BA1],
    ..STAGECRAFT_BASIC
};
static BA3: Action = Action {
    label: "Stagecraft Form 3",
    plays: &[play(M1211, "1211003 AM_AttackI-03")],
    bullets: &[laid(|f| lay_every_2s(f, &STAGECRAFT_3_GAP, 1))],
    after: &[&BA2],
    ..STAGECRAFT_BASIC
};
static BA4: Action = Action {
    label: "Stagecraft Form 4",
    plays: &[play(M1211, "1211004 AM_AttackI-04")],
    bullets: &[laid(|f| lay_every_2s(f, &STAGECRAFT_4_GAP, 1))],
    after: &[&BA3, &DC, &ITS_BEEN_A_WHILE],
    ..STAGECRAFT_BASIC
};
static HA: Action =
    Action { label: "Stagecraft Form", cast: Cast::Heavy, plays: &[play(M1211, "1211011 AM_Hold01")], ..IN_STAGECRAFT };
const PLUNGE: &[Play] =
    &[play(M1211, "1211022 AM_AirAttack_Start02"), play(M1211, "1211022 AM_AirAttack_End02 midair")];
const MA_DEF: Action = Action {
    label: "Stagecraft Form Plunge",
    cast: Cast::Basic,
    plays: PLUNGE,
    bullets: &[
        Bullet { at: At::Hit(1), gives: &[(Kind::Forte1, 4.0), (Kind::Forte2, 0.0)], ..BULLET },
        Bullet { at: At::Hit(2), gives: &[(Kind::Forte1, 6.0), (Kind::Forte2, 0.0)], ..BULLET },
    ],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    lacks: &[&BREAKDOWN_FORM],
    ..IN_STAGECRAFT
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };
static DC: Action = Action {
    label: "Stagecraft Form 3",
    cast: Cast::DodgeCounter,
    plays: &[play(M1211, "1211031 AM_AttackI-03_limit")],
    ..IN_STAGECRAFT
};

const UBA1_DEF: Action = Action {
    label: "Breakdown Form 1",
    plays: &[play(M1211, "1211005 AM_AttackII_01")],
    casts: &[(Kind::Forte1, -18.0)],
    cast_position: GROUNDED,
    input_priority: None,
    ..BREAKDOWN_BASIC
};
static UBA1: Action = UBA1_DEF;
static UBA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&UBA1), ..UBA1_DEF };
static UBA2: Action = Action {
    label: "Breakdown Form 2",
    plays: &[play(M1211, "1211006 AM_AttackII_02")],
    casts: &[(Kind::Forte1, -46.0)],
    after: &[&UBA1],
    ..BREAKDOWN_BASIC
};
static UBA3: Action = Action {
    label: "Breakdown Form 3",
    plays: &[play(M1211, "1211007 AM_AttackII_03")],
    bullets: &[laid(LAY_BREAKDOWN_3)],
    casts: &[(Kind::Forte1, -30.0)],
    after: &[&UBA2],
    ..BREAKDOWN_BASIC
};
static UBA4: Action = Action {
    label: "Breakdown Form 4",
    plays: &[play(M1211, "1211008 AM_AttackII_04")],
    bullets: &[laid(|f| lay_every_2s(f, &BREAKDOWN_4_GAP, 1))],
    casts: &[(Kind::Forte1, -58.0)],
    after: &[&UBA3, &UDC, &UMDC],
    ..BREAKDOWN_BASIC
};
static UMBA1: Action = Action {
    label: "Breakdown Form 1",
    plays: &[play(M1211, "1211025 AM_AirAttackII_01_Start")],
    casts: &[(Kind::Forte1, -18.0)],
    cast_position: MIDAIR,
    input_priority: None,
    ..BREAKDOWN_BASIC
};
static UMBA2: Action = Action {
    label: "Breakdown Form 2",
    plays: &[play(M1211, "1211026 AM_AirAttackII_02_Start")],
    casts: &[(Kind::Forte1, -46.0)],
    after: &[&UMBA1],
    cast_position: MIDAIR,
    ..BREAKDOWN_BASIC
};
static UMBA3: Action = Action {
    label: "Breakdown Form 3",
    plays: &[play(M1211, "1211027 AM_AirAttackII_03_Start")],
    bullets: &[laid(LAY_MIDAIR_3)],
    casts: &[(Kind::Forte1, -30.0)],
    after: &[&UMBA2],
    cast_position: MIDAIR,
    ..BREAKDOWN_BASIC
};
static UMBA4: Action = Action {
    label: "Breakdown Form 4",
    plays: &[play(M1211, "1211028 AM_AirAttackII_04_Start")],
    bullets: &[laid(|f| lay_every_2s(f, &MIDAIR_4_GAP, 1))],
    casts: &[(Kind::Forte1, -58.0)],
    after: &[&UMBA3, &UDC, &UMDC],
    cast_position: MIDAIR,
    ..BREAKDOWN_BASIC
};
static UHA: Action = Action {
    label: "Breakdown Form",
    cast: Cast::Heavy,
    plays: &[play(M1211, "1211015 AM_Hold02")],
    casts: &[(Kind::Forte1, -66.0)],
    cast_position: GROUNDED,
    ..IN_BREAKDOWN
};
const UMHA_DEF: Action = Action {
    label: "Breakdown Form",
    cast: Cast::Basic,
    kind: Some(HEAVY),
    plays: PLUNGE,
    casts: &[(Kind::Forte1, -37.0)],
    input: Some(Input::BasicHold),
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..IN_BREAKDOWN
};
static UMHA: Action = UMHA_DEF;
static UMHA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&UMHA), ..UMHA_DEF };
const BREAKDOWN_COUNTER: Action = Action { cast: Cast::DodgeCounter, casts: &[(Kind::Forte1, -52.0)], ..IN_BREAKDOWN };
static UDC: Action = Action {
    label: "Breakdown Form 3",
    plays: &[play(M1211, "1211007 AM_AttackII_03 极限闪避反击")],
    bullets: &[laid(LAY_BREAKDOWN_3)],
    ..BREAKDOWN_COUNTER
};
static UMDC: Action = Action {
    label: "Breakdown Form 3 (Mid-Air)",
    plays: &[play(M1211, "1211027 AM_AirAttackII_03_Start 极限闪避反击")],
    bullets: &[laid(LAY_MIDAIR_3)],
    cast_position: MIDAIR,
    ..BREAKDOWN_COUNTER
};

static PHANTOM_BUBBLE: Action = Action {
    label: "Phantom Bubble",
    cast: Cast::Skill,
    plays: &[play(M1211, "1211041 AM_Skill_01")],
    input_priority: Some(2),
    ..IN_STAGECRAFT
};
static BECKON_CD: Cooldown = Cooldown { frames: 60 * 4, ..COOLDOWN };
static BECKON: Action = Action {
    label: "Beckon",
    cast: Cast::Skill,
    plays: &[play(M1211, "1211045 AM_Skill_02_Start")],
    shared_cooldown: Some(&BECKON_CD),
    ..IN_BREAKDOWN
};
static BANISH1: Action = Action {
    label: "Banish 1",
    cast: Cast::Skill,
    plays: &[play(M1211, "1211047 AM_Skill_02_Ex1_Start")],
    shared_cooldown: Some(&BECKON_CD),
    input_priority: Some(1),
    holds: &[&DARK_CORE],
    ..DENIA_ACTION
};
static BANISH2: Action = Action {
    label: "Banish 2",
    cast: Cast::Skill,
    kind: Some(LIBERATION),
    plays: &[play(M1211, "1211048 AM_Skill_02_Ex2_Start")],
    bullets: &[Bullet {
        at: At::Frame(23),
        commit: Some(0),
        mv: Some(11201.0),
        gives: &[(Kind::Energy, 235.0), (Kind::Concerto, 1470.0), (Kind::Offtune, 7512.0)],
        ..BULLET
    }],
    input: Some(Input::Skill),
    also: &[Input::Basic],
    input_priority: Some(2),
    after: &[&BANISH1],
    ..IN_BREAKDOWN
};

static FINAL_ACT_STAGECRAFT: Action = Action {
    label: "Final Act (Stagecraft)",
    cast: Cast::Liberation,
    plays: &[play(M1211, "1211051 AM_Burst01")],
    bullets: &[laid(|f| lay_every_2s(f, &FINAL_ACT_STAGECRAFT_GAP, 2))],
    gear: Gear {
        at_cast: &[Change {
            takes: &[own(&ENTROPY_STAGECRAFT), own(&STAGECRAFT_FORM)],
            gives: &[own(&ENTROPY_BREAKDOWN), own(&BREAKDOWN_FORM)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..IN_STAGECRAFT
};
static FINAL_ACT_BREAKDOWN: Action = Action {
    label: "Final Act (Breakdown)",
    cast: Cast::Liberation,
    plays: &[play(M1211, "1211053 AM_Burst02").first_hits(4)],
    bullets: &[laid(|f| lay_every_2s(f, &FINAL_ACT_BREAKDOWN_GAP, 2))],
    needs: &[Need::Least(Bar::Forte2, 100.0)],
    empties: [true, true, false],
    gear: Gear {
        on_cast: Some(|f| f.cancel(&[&EROSION_FIELD])),
        at_cast: &[
            Change {
                takes: &[own(&BREAKDOWN_FORM)],
                gives: &[own(&ENTROPY_STAGECRAFT), own(&STAGECRAFT_FORM), team(&EROSION_SET)],
                ..CHANGE
            },
            Change { when: Trigger::Held(&S4), plays: &[&EROSION_FIELD_S4], ..CHANGE },
            Change { when: Trigger::Not(&Trigger::Held(&S4)), plays: &[&EROSION_FIELD], ..CHANGE },
        ],
        ..BUFF
    },
    ..IN_BREAKDOWN
};
const LAST_PULL: &[Change] = &[Change { takes: &[team(&EROSION_SET)], ..CHANGE }];
const fn erosion_pulls<const BULLETS: usize>(every: i32) -> [Bullet; BULLETS] {
    let mut out = [laid(LAY_EROSION_FIELD); BULLETS];
    let mut i = 0;
    while i < BULLETS - 1 {
        out[i] = Bullet { at: At::Frame(158 + every * i as i32), mv: Some(13633.0), ..BULLET };
        i += 1;
    }
    out[BULLETS - 2].at_hit = LAST_PULL;
    out
}
const EROSION_FIELD_DEF: Action =
    Action { label: "Forte - Erosion Field", node: Node::Forte, kind: Some(LIBERATION), ..DENIA_ACTION };
static EROSION_FIELD: Action = Action { bullets: &erosion_pulls::<9>(240), ..EROSION_FIELD_DEF };
static EROSION_FIELD_S4: Action =
    Action { bullets: &erosion_pulls::<12>(180), form_of: Some(&EROSION_FIELD), ..EROSION_FIELD_DEF };
static EROSION_SET: Gear = Gear { name: "Denia: Erosion Field", ..BUFF };

static ITS_BEEN_A_WHILE: Action = Action {
    label: "It's Been A While!",
    cast: Cast::Intro,
    plays: &[play(M1211, "1211061 AM_SkillQTE_01")],
    bullets: &[laid(|f| lay_every_2s(f, &ITS_BEEN_A_WHILE_GAP, 2))],
    lacks: &[&BREAKDOWN_FORM],
    gear: Gear { at_cast: &[Change { gives: &[own(&DARK_CORE)], ..CHANGE }], ..BUFF },
    ..DENIA_ACTION
};
static KNOCK_KNOCK: Action = Action {
    label: "Knock Knock",
    cast: Cast::Intro,
    plays: &[play(M1211, "1211062 AM_SkillQTE_02")],
    bullets: &[laid(|f| lay_every_2s(f, &KNOCK_KNOCK_GAP, 2))],
    gear: Gear {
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
    label: "Unfinished Lies",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear {
        at_cast: &[
            Change { when: IN_BURST, gives: &[team(&UNFINISHED_LIES_BURST)], ..CHANGE },
            Change { when: Trigger::Not(&IN_BURST), gives: &[qte(&UNFINISHED_LIES_STRAIN)], ..CHANGE },
        ],
        ..BUFF
    },
    ..DENIA_ACTION
};

const IN_BURST: Trigger = Trigger::Held(&MODE_BURST);
static MODE_BURST: Gear = Gear { name: "Resonance Mode - Fusion Burst", ..PIECE };
static MODE_STRAIN: Gear = Gear {
    name: "Resonance Mode - Tune Strain",
    on_start: Some(|f| f.raise_max(&STRAIN_INTERFERED, 1)),
    at_start: &[Change { gives: &[own(&DENIA_STRAIN_PAYOUT), team(&OFFTUNE_SURGE), enemy(&TUNE_SHIFTABLE)], ..CHANGE }],
    ..PIECE
};
static DENIA_STRAIN_PAYOUT: Gear = STRAIN_PAYOUT;
static OFFTUNE_SURGE: Gear = Gear {
    name: "Resonance Mode - Tune Strain",
    every_hit: Some(|f| {
        if f.applied(&STRAIN_SHIFTING) == 0 {
            return;
        }
        let surge = Gain { direct_offtune: MAX_OFFTUNE / 2.0, ..GAIN };
        f.add_gain(&surge);
        if f.is_held(&S2) {
            f.as_gear(&S2, |f| f.add_gain(&surge));
        }
        // Not in `on_dealt`: a Shifting laid by a hit that deals nothing never runs it
        f.revoke_on(f.team(), &OFFTUNE_SURGE);
    }),
    ..BUFF
};

static ENTROPY_BREAKDOWN: Gear = Gear {
    name: "Entropy Shift: Breakdown Form",
    duration: Duration::Frames(60 * 12),
    stats: &[(BonusAtk, 30.0, ANY)],
    on_cast: Some(|f| {
        let ends = f.runs(&FINAL_ACT_BREAKDOWN);
        if f.is_held(&ENTROPY_STAGECRAFT) && !ends {
            f.revoke(&ENTROPY_BREAKDOWN);
        }
        if f.is_held(&S3) && ends {
            f.as_gear(&S3, |f| f.add_gain(&Gain { concerto: 3000.0, ..GAIN }));
        }
    }),
    ..BUFF
};
static ENTROPY_STAGECRAFT: Gear = Gear {
    name: "Entropy Shift: Stagecraft Form",
    duration: Duration::Frames(60 * 30),
    tick: Some(Tick {
        every: Every::Frames(60),
        fire: Fire::Now(|f| {
            f.add_gain(&Gain { forte: [1.0, 0.0, 0.0], ..GAIN });
            if f.is_held(&S3) {
                f.as_gear(&S3, |f| f.add_gain(&Gain { forte: [3.0, 0.0, 0.0], ..GAIN }));
            }
        }),
        ..TICK
    }),
    ..BUFF
};
static DARK_CORE_REGEN: Gear = Gear {
    name: "Denia: Dark Core (regen)",
    tick: Some(Tick {
        every: Every::By(|f| {
            if !f.is_held(&ENTROPY_BREAKDOWN) && !f.is_held(&ENTROPY_STAGECRAFT) {
                0
            } else if f.is_held(&S3) {
                60 * 6
            } else {
                60 * 12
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

static INHERENT_1: Gear = Gear {
    name: "Inherent: Vestiges of Falsehood",
    on_start: Some(|f| f.set_forte(1, 20.0)),
    at_start: &[Change { gives: &[own(&DARK_CORE).n(2)], ..CHANGE }],
    ..PIECE
};
const TO_BREAKDOWN: Trigger = Trigger::Action(&[&FINAL_ACT_STAGECRAFT, &KNOCK_KNOCK]);
static INHERENT_2: Gear = Gear {
    name: "Inherent: Etched Colors",
    at_cast: &[
        Change { when: Trigger::All(&[TO_BREAKDOWN, IN_BURST]), gives: &[team(&ETCHED_COLORS_BURST)], ..CHANGE },
        Change {
            when: Trigger::All(&[TO_BREAKDOWN, Trigger::Not(&IN_BURST)]),
            gives: &[team(&ETCHED_COLORS_STRAIN)],
            ..CHANGE
        },
    ],
    ..PIECE
};
static ETCHED_COLORS_BURST: Gear =
    Gear { name: "Inherent: Etched Colors (burst)", stats: &[(DmgBonus, 30.0, FUSION)], ..BUFF };
static ETCHED_COLORS_STRAIN: Gear = Gear {
    name: "Inherent: Etched Colors (strain)",
    convert: Some(|_, row| {
        let past_base = (8.0 * (row.get(OfftuneBuildup) - 100.0) / 10.0).clamp(0.0, 40.0);
        row.add(TBB, 10.0 + past_base, ANY);
    }),
    ..BUFF
};

static UNFINISHED_LIES_BURST: Gear = Gear {
    name: "Denia: Outro (burst)",
    duration: Duration::Frames(60 * 30),
    stats: &[(Amp, 60.0, FUSION_BURST)],
    ..BUFF
};
static UNFINISHED_LIES_STRAIN: Gear = Gear {
    name: "Denia: Outro (strain)",
    duration: Duration::Frames(60 * 16),
    stats: &[(Amp, 15.0, ANY)],
    at_cast: &[Change { when: Trigger::Held(&UNFINISHED_LIES_SHIFTING), ..TO_SHIFTING }],
    every_hit: Some(|f| f.change(ON_OWN_SHIFTING)),
    lost_on_swap: true,
    ..BUFF
};
const TO_SHIFTING: Change =
    Change { takes: &[own(&UNFINISHED_LIES_STRAIN)], gives: &[own(&UNFINISHED_LIES_SHIFTING)], ..CHANGE };
const ON_OWN_SHIFTING: &[Change] = &[Change { when: Trigger::Inflicts(&[&STRAIN_SHIFTING]), ..TO_SHIFTING }];
static UNFINISHED_LIES_SHIFTING: Gear = Gear {
    name: "Denia: Outro (shifting)",
    duration: Duration::Frames(60 * 16),
    stats: &[(Amp, 40.0, ANY)],
    grants: &[Change {
        when: Trigger::Applied(&[&STRAIN_SHIFTING]),
        gives: &[own(&UNFINISHED_LIES_SHIFTING)],
        ..CHANGE
    }],
    lost_on_swap: true,
    ..BUFF
};

static S1: Gear = Gear {
    name: "Denia S1: Silent Glows in a Dimlit Dream",
    stats: &[(CritDmg, 30.0, ANY)],
    at_start: &[Change { gives: &[own(&ENTROPY_STAGECRAFT)], ..CHANGE }],
    ..PIECE
};
static S2: Gear = Gear {
    name: "Denia S2: Tossed in the Tides of Reality",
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
    stats: &[(MulMv, 40.0, ANY)],
    when: Trigger::Action(&[&BANISH1, &BANISH2]),
    ..PIECE
};
static TIDES_BURST: Gear = Gear {
    name: "Denia S2: Tossed in the Tides of Reality (burst)",
    duration: Duration::Frames(60 * 15),
    stats: &[(DmgBonus, 50.0, FUSION)],
    ..BUFF
};
static DEGENERATE_VOIDMATTER: Gear = Gear {
    name: "Denia S2: Degenerate Voidmatter",
    max_stacks: 10,
    duration: Duration::Frames(60 * 15),
    stats: &[(ResIgnore, 1.0, FUSION)],
    per_stack: true,
    ..BUFF
};
static TIDES_STRAIN: Gear = Gear {
    name: "Denia S2: Tossed in the Tides of Reality (strain)",
    duration: Duration::Frames(60 * 15),
    stats: &[(TBB, 20.0, ANY)],
    ..BUFF
};
const SPENDS_FULL_CORE: Trigger =
    Trigger::All(&[Trigger::Action(&[&BA4, &PHANTOM_BUBBLE]), Trigger::If(|f| f.stacks_of(&DARK_CORE) >= 5)]);
static S3: Gear = Gear {
    name: "Denia S3: Through Dark and Wind, the Erlking Follows",
    on_start: Some(|f| f.set_forte(1, 100.0)),
    at_start: &[Change { gives: &[own(&DARK_CORE).n(5)], ..CHANGE }],
    on_hit: Some(|f| {
        if f.hit().is_some_and(|hit| hit.mv > 0.0) && SPENDS_FULL_CORE.met(f) {
            f.retype(LIBERATION);
        }
    }),
    pays: &[
        Pay { when: Trigger::Action(&[&FINAL_ACT_BREAKDOWN]), stats: &[(MulMv, 80.0, ANY)], ..PAY },
        Pay {
            when: Trigger::All(&[
                SPENDS_FULL_CORE,
                Trigger::Any(&[Trigger::Bullet(&BA4, 0), Trigger::Bullet(&PHANTOM_BUBBLE, -1)]),
            ]),
            stats: &[(AddMv, 120000.0, ANY)],
            ..PAY
        },
    ],
    after_hit: &[Change { when: Trigger::All(&[SPENDS_FULL_CORE, LAST_HIT]), takes: &[own(&DARK_CORE)], ..CHANGE }],
    ..PIECE
};
static S4: Gear = Gear { name: "Denia S4: From the Far Beyond, to the Far Beyond", ..PIECE };
static S5: Gear = Gear {
    name: "Denia S5: If Lies Patch Up a Heart",
    stats: &[(DmgBonus, 100.0, ANY)],
    when: Trigger::Action(&[&FINAL_ACT_STAGECRAFT]),
    ..PIECE
};
static S6: Gear = Gear {
    name: "Denia S6: May You Find Your Sun in the Silence",
    at_start: &[Change { gives: &[team(&S6_STRAIN)], ..CHANGE }],
    pays: &[
        Pay {
            when: Trigger::All(&[IN_BURST, Trigger::Type(&[FUSION_BURST]), Trigger::Team(&EROSION_SET)]),
            stats: &[(MulMv, 200.0, ANY)],
            ..PAY
        },
        Pay {
            when: Trigger::Any(&[Trigger::Held(&ENTROPY_BREAKDOWN), Trigger::Held(&ENTROPY_STAGECRAFT)]),
            stats: &[(BonusAtk, 60.0, ANY), (DmgBonus, 60.0, FUSION)],
            ..PAY
        },
    ],
    on_hit: Some(|f| {
        let pulls = f.runs(&EROSION_FIELD) && f.hit().is_some_and(|hit| hit.mv > 0.0);
        if pulls && f.is_held(&MODE_BURST) {
            f.queue(BURST_RUNGS[f.enemy_max(&BURST) as usize - 1]);
        }
    }),
    ..PIECE
};
static S6_STRAIN_GAP: Gear = Gear { duration: Duration::Frames(60 * 3), ..BUFF };
// At the hit, ahead of the break converting Shifting: the game checks the target as the hit found it
static S6_STRAIN: Gear = Gear {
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

static TALENTS: Gear =
    Gear { name: "Denia: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritDmg, 16.0, ANY)], ..PIECE };
pub static DENIA_RESONATOR: Resonator = Resonator {
    id: 1211,
    name: "Denia",
    element: FUSION,
    weapon: WeaponType::Rectifier,
    body: Body::FemaleMS,
    stats: &[(BaseHp, 11025.0, ANY), (BaseAtk, 425.0, ANY), (BaseDef, 1148.8868, ANY), (TBB, 10.0, ANY)],
    gear: Gear {
        name: "Denia",
        at_start: &[Change { gives: &[own(&STAGECRAFT_FORM), own(&DARK_CORE_REGEN)], ..CHANGE }],
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [100.0, 100.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &BA4,
        &HA,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &UBA1,
        &UBA1_SWAP_IN,
        &UBA2,
        &UBA3,
        &UBA4,
        &UMBA1,
        &UMBA2,
        &UMBA3,
        &UMBA4,
        &UHA,
        &UMHA,
        &UMHA_SWAP_IN,
        &UDC,
        &UMDC,
        &PHANTOM_BUBBLE,
        &BECKON,
        &BANISH1,
        &BANISH2,
        &FINAL_ACT_STAGECRAFT,
        &FINAL_ACT_BREAKDOWN,
        &ITS_BEEN_A_WHILE,
        &KNOCK_KNOCK,
        &UNFINISHED_LIES,
    ],
    ..RESONATOR
};

const WEAPONS: &[&[Weapon]] = &[&FORGED_DWARF_STAR, &COSMIC_RIPPLES, &BOSON_ASTROLABE, &STRINGMASTER, &AUGMENT];
const SEQUENCES: &[G] = &[&S1, &S2, &S3, &S4, &S5, &S6];
fn visit(basics: Vec<Word>, echoes: Vec<Word>) -> Vec<Word> {
    let nuke = rotation![BANISH1, BANISH2, FINAL_ACT_BREAKDOWN];
    [rotation![FINAL_ACT_STAGECRAFT], basics, nuke, echoes, rotation![UNFINISHED_LIES]].concat()
}
fn two_visits(first: Vec<Word>, second: Vec<Word>) -> Vec<Word> {
    let (swap_in, intro) = (rotation![SWAP_IN, BA1, PHANTOM_BUBBLE], rotation![ITS_BEEN_A_WHILE, BA4, PHANTOM_BUBBLE]);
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
        let basics = || rotation![UBA1, UBA2, UBA3, UBA4];
        let midair = rotation![UBA1, UBA2.commit(0), JUMP, UMBA1, UMBA2, UMBA3, UMBA4];
        let short = visit(basics(), any_echo());
        let long = visit([basics(), basics()].concat(), one_echo());
        if sequence < 3 {
            vec![two_visits(visit(midair, any_echo()), short), two_visits(long.clone(), long)]
        } else {
            let opener = || rotation![SWAP_IN, BA1, BA2, ITS_BEEN_A_WHILE];
            vec![[opener(), short].concat(), [opener(), long].concat()]
        }
    },
    sequences: SEQUENCES,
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
        let midair = rotation![UBA1, UBA2.commit(0), JUMP, UMBA1, UMBA2];
        let main = visit(midair.clone(), any_echo());
        vec![if sequence < 3 {
            let dodged = [rotation![UBA1, UBA2.commit(0), DODGE], midair].concat();
            two_visits(visit(dodged, any_echo()), main)
        } else {
            [rotation![SWAP_IN, BA1, ITS_BEEN_A_WHILE], main].concat()
        }]
    },
    sequences: SEQUENCES,
    mode: Some(&MODE_STRAIN),
    ..LOADOUT
};
