use crate::buffs;
use crate::buffs::B1311;
use crate::cooldowns::K1311;
use crate::echoes::echo::{SUMMON, blow};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::{SUHSIN_MAINSLOT, SWORN_VIGIL};
use crate::echoes::substats::{Spread, Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::gear::{Loaded, Weapons, keep};
use crate::resonators::shared::{WHILE_IT_PLAYS, answer_field, answering};
use crate::solve::loadout::{EchoSet, LOADOUT, Loadout, five};
use crate::weapons::battlepass::AUGMENT;
use crate::weapons::rectifier::{BLOOMING_JADEHAVEN, FREEZE_FRAME, LETHEAN_ELEGY, STRINGMASTER};
use crate::weapons::standard::COSMIC_RIPPLES;

static ANSWERING_FORM: Effect = Effect { name: "Hsin: Answering Form", rows: rows(&[buff(1311001301)]), ..BUFF };
static ILLUMINING_FORM: Effect = Effect {
    name: "Hsin: Illumining Form",
    rows: rows(&[buff(1311001402)]),
    lost_with_it: &[&MECHANISM_DOMINION],
    ..BUFF
};
static FORMSHIFT_UNLOCKED: Effect =
    Effect { name: "Hsin: Formshift Unlocked", rows: rows(&[buff(1311001406)]), ..BUFF };
static PILLARS_UNLOCKED: Effect =
    Effect { name: "Hsin: Pillars Across Heaven Unlocked", rows: rows(&[buff(1311001405)]), ..BUFF };
static HEART_MANIFEST: Effect =
    Effect { name: "Hsin: Heart Manifest", rows: rows(&[buff(1311001401)]), duration: B1311.lasts(1311001401), ..BUFF };
static MECHANISM_DOMINION: Effect = Effect {
    name: "Hsin: Mechanism Dominion",
    rows: rows(&[buff(1311001403)]),
    duration: B1311.lasts(1311001403),
    on_hit: Some(|f| {
        let gated = f.runs_any(&[
            &IBA1,
            &IBA2,
            &IBA3,
            &HEARTLOCK_COLLAPSE,
            &ILLUMINING_HEAVY,
            &UPWARD_CUT,
            &ILLUMINING_PLUNGE,
            &ILLUMINING_COUNTER,
            &ILLUMINING_SKILL,
        ]);
        if gated && let Some(hit) = f.hit() {
            f.gain(&[(Forte2, -hit.gives[Forte2])]);
        }
    }),
    ..BUFF
};

const FLARE_HIT: Action = Action {
    element: ELECTRO,
    kind: STATUS,
    subtype: ELECTRO_FLARE,
    scaling: Scaling::Dot,
    bullets: &[BULLET],
    ..ACTION
};
const FLARE_1: Option<Hook> = Some(|f| {
    if f.is_held(&MODE_FLARE) {
        inflict_flare(f, 1);
    }
});
const FLARE_5: Option<Hook> = Some(|f| {
    if f.is_held(&MODE_FLARE) {
        inflict_flare(f, 5);
    }
});

const ANSWERING: Action = Action { holds: &[&ANSWERING_FORM], ..ACTION };
const ANSWERING_BASIC: Action = Action { input_priority: 1, ..ANSWERING };
const OUT_OF_FORMS: &[E] = &[&MECHANISM_DOMINION, &ILLUMINING_FORM];
static BA1: Action = Action {
    label: "Answering Form 1",
    plays: &[play(M1311, "13111001 AM_Attack01")],
    cast_position: Grounded,
    lacks: OUT_OF_FORMS,
    input_priority: 0,
    also: &[Input::SwapIn],
    ..ANSWERING_BASIC
};
static HA: Action =
    Action { label: "Answering Form", plays: &[play(M1311, "13111101 AM_Hold")], cast_position: Grounded, ..ANSWERING };
static MA: Action = Action {
    label: "Answering Form Plunge",
    plays: &[play(M1311, "13111005 AM_AirAttack_End midair")],
    cast_position: Midair,
    lacks: OUT_OF_FORMS,
    end_position: Grounded,
    also: &[Input::SwapIn],
    ..ANSWERING
};
static REIGN_AT_EASE: Action = Action {
    label: "Answering Form: Reign at Ease (Mid-Air)",
    plays: &[play(M1311, "13111007 AM_Attack03_InAir")],
    cast_position: Midair,
    ..ANSWERING
};
static REIGN_AT_EASE_PLUNGE: Action = Action {
    label: "Answering Form: Reign at Ease Plunge",
    plays: &[play(M1311, "13111008 AM_AirAttack_End_Ex midair")],
    input_priority: 1,
    after: &[&REIGN_AT_EASE],
    cast_position: Midair,
    end_position: Grounded,
    ..ANSWERING
};
static BA2: Action = Action {
    label: "Answering Form 2",
    plays: &[play(M1311, "13111002 AM_Attack02")],
    after: &[&BA1, &HA, &MA, &REIGN_AT_EASE_PLUNGE],
    ..ANSWERING_BASIC
};
static BA3: Action = Action {
    label: "Answering Form 3",
    plays: &[play(M1311, "13111003 AM_Attack03")],
    after: &[&BA2, &DC, &UNISON_ANSWERING_INTRO, &MANIFOLD_ANSWERING],
    ..ANSWERING_BASIC
};
static BA4: Action = Action {
    label: "Answering Form 4",
    plays: &[play(M1311, "13111004 AM_Attack04")],
    cast_position: Grounded,
    after: &[&BA3, &SKILL_PRESS, &FLARE_ANSWERING_INTRO],
    ..ANSWERING_BASIC
};
static DC: Action =
    Action { label: "Answering Form", plays: &[play(M1311, "13111501 AM_Attack02_Child_LimitDodge")], ..ANSWERING };
static SKILL_PRESS: Action = Action {
    label: "Answering Form",
    plays: &[play(M1311, "13111201 AM_Skill01_Start"), play(M1311, "13111201 AM_Skill01_End_XY")],
    bullets: &[Bullet { at: At::Hit(-1), on_hit: Some(|f| detonate_heart(f, &ANSWERING_THUNDER)), ..BULLET }],
    effect: Effect { at_cast: &[Change { gives: &[own(&SKILL_RUNS)], ..CHANGE }], ..BUFF },
    ..ANSWERING
};
static SKILL_RUNS: Effect = Effect {
    rows: rows(&[tag(1789841994)]),
    duration: WHILE_IT_PLAYS,
    lost_at_cast: Trigger::Not(&Trigger::Action(&[&SKILL_PRESS])),
    ..BUFF
};

const REALM: Action = Action {
    node: Node::Forte,
    cast_position: Grounded,
    needs: &[Need::Least(Forte1, 10000.0)],
    casts: &[(Forte1, -10000.0)],
    effect: Effect { at_cast: &[Change { gives: &[own(&FORMSHIFT_UNLOCKED)], ..CHANGE }], ..BUFF },
    ..ANSWERING
};
static REALM_WANDERER: Action = Action {
    label: "Answering Form: Realm Wanderer",
    plays: &[play(M1311, "13111102 AM_Skill02")],
    input_priority: 1,
    ..REALM
};
static REALM_PROTECTOR: Action = Action {
    label: "Answering Form: Realm Protector",
    plays: &[play(M1311, "13111102 AM_Skill02 1655ef6e")],
    input_priority: 2,
    cooldown: Some(B1311.time(1311400007)),
    bullets: &[Bullet { at: At::Hit(1), on_hit: FLARE_1, ..BULLET }],
    ..REALM
};

const COLLAPSE_HEARTLOCK: &[Change] =
    &[Change { when: Trigger::Held(&HEARTLOCK), takes: &[own(&HEARTLOCK)], plays: &[&HEARTLOCK_COLLAPSE], ..CHANGE }];
const COLLAPSES: Bullet = Bullet { at: At::Hit(1), at_hit: COLLAPSE_HEARTLOCK, ..BULLET };
const ILLUMINING: Action = Action { holds: &[&ILLUMINING_FORM], ..ACTION };
const ILLUMINING_BASIC: Action = Action { input_priority: 1, ..ILLUMINING };
static IBA1: Action = Action {
    label: "Illumining Form 1",
    plays: &[play(M1311, "13112001 AM_Attack01")],
    input_priority: 0,
    effect: Effect { at_cast: &[Change { gives: &[own(&HEARTLOCK)], ..CHANGE }], ..BUFF },
    also: &[Input::SwapIn],
    ..ILLUMINING_BASIC
};
const IBA2_HIT: Bullet = Bullet { gives: &[(Forte2, 1583.0)], ..BULLET };
static IBA2: Action = Action {
    label: "Illumining Form 2",
    cast: Cast::Basic,
    input: Input::Basic,
    plays: &[play(M1311, "bullet 1311200205").later(18), play(M1311, "13112002 AM_Attack02")],
    cast_priority: 2,
    after: &[&IBA1],
    bullets: &[
        Bullet { at: At::Hit(1), at_hit: COLLAPSE_HEARTLOCK, ..IBA2_HIT },
        Bullet { at: At::Hit(2), ..IBA2_HIT },
    ],
    ..ILLUMINING_BASIC
};
static IBA3: Action = Action {
    label: "Illumining Form 3",
    plays: &[play(M1311, "13112003 AM_Attack03")],
    after: &[&IBA2, &ILLUMINING_HEAVY, &ILLUMINING_COUNTER],
    ..ILLUMINING_BASIC
};
static ILLUMINING_HEAVY: Action = Action {
    label: "Illumining Form",
    plays: &[play(M1311, "13112004 AM_HoldAttack")],
    bullets: &[COLLAPSES],
    ..ILLUMINING
};
static UPWARD_CUT: Action = Action {
    label: "Illumining Form: Upward Cut",
    plays: &[play(M1311, "13112012 AM_JumpAttack")],
    cast_position: Grounded,
    ..ILLUMINING
};
static ILLUMINING_PLUNGE: Action = Action {
    label: "Illumining Form Plunge",
    plays: &[play(M1311, "13112011 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..ILLUMINING
};
static ILLUMINING_COUNTER: Action = Action {
    label: "Illumining Form",
    plays: &[play(M1311, "13112005 AM_HoldAttack_Child")],
    bullets: &[COLLAPSES],
    ..ILLUMINING
};
static ILLUMINING_SKILL: Action = Action {
    label: "Illumining Form",
    plays: &[play(M1311, "13112101 AM_Skill01")],
    cast_position: Grounded,
    bullets: &[
        COLLAPSES,
        Bullet { at: At::Hit(5), on_hit: Some(|f| detonate_heart(f, &ILLUMINING_THUNDER)), ..BULLET },
    ],
    ..ILLUMINING
};
const HEARTLOCK_HIT: Bullet = Bullet { gives: &[(Forte2, 952.0)], ..BULLET };
static HEARTLOCK_COLLAPSE: Action = Action {
    label: "Basic - Illumining Form: Modular Heartlock",
    end_skill: Some(8),
    node: Node::Normal,
    plays: &[play(M1311, "bullet 1311200104").apart()],
    bullets: &[Bullet { at: At::Hit(1), ..HEARTLOCK_HIT }, Bullet { at: At::Hit(2), ..HEARTLOCK_HIT }],
    ..ACTION
};
static HEARTLOCK: Effect = Effect { name: "Hsin: Modular Heartlock", rows: rows(&[bullet(1311200105)]), ..BUFF };
static HEARTLOCK_PRIMED: Effect = Effect {
    name: "Hsin: Formshift Extra Modular Heartlock",
    rows: rows(&[buff(1311400012), buff(1311400013)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&HEARTLOCK_COLLAPSE]),
        takes: &[own(&HEARTLOCK_PRIMED)],
        gains: &[(Forte2, 15000.0)],
        ..CHANGE
    }],
    ..BUFF
};

static HEART_OF_THUNDER: Effect =
    Effect { name: "Hsin: Heart of Thunder", rows: rows(&[buff(1311400100)]), max_stacks: 100, ..BUFF };
const SPENDS_HEART: Bullet = Bullet {
    element: NONE,
    kind: NONE,
    subtype: NONE,
    at_hit: &[Change { takes: &[team(&HEART_OF_THUNDER)], ..CHANGE }],
    ..BULLET
};
fn heart_mv(f: &Fight, each: f64) -> f64 {
    each * f.team_stacks(&HEART_OF_THUNDER) as f64 - 100.0
}
static ILLUMINING_THUNDER: Action = Action {
    label: "Skill - Illumining Form: Heart of Thunder",
    effect: Effect {
        apply: Some(|f, row| {
            let each = if f.is_held(&S1) && f.is_held(&MODE_FLARE) { 42.0 } else { 35.0 };
            row.add(MulMv, heart_mv(f, each), ANY);
        }),
        ..BUFF
    },
    bullets: &[BULLET, Bullet { at: At::Frame(12), ..SPENDS_HEART }],
    ..FLARE_HIT
};
static ANSWERING_THUNDER: Action = Action {
    label: "Skill - Answering Form: Heart of Thunder",
    effect: Effect { apply: Some(|f, row| row.add(MulMv, heart_mv(f, 35.0), ANY)), ..BUFF },
    bullets: &[BULLET, Bullet { at: At::Frame(11), ..SPENDS_HEART }],
    ..FLARE_HIT
};
fn detonate_heart(f: &mut Fight, thunder: &'static Action) {
    if f.team_stacks(&HEART_OF_THUNDER) == 0 {
        return;
    }
    if f.is_active() {
        f.queue(thunder);
    } else {
        f.revoke_on(f.team(), &HEART_OF_THUNDER);
    }
}

static PILLAR_CHARGES: Effect =
    Effect { name: "Hsin: Pillars Aligned Flare Charges", rows: rows(&[buff(1311400021)]), max_stacks: 5, ..BUFF };
const PILLAR_FLARE: Bullet = Bullet {
    at: At::Hit(1),
    on_hit: Some(|f| {
        if f.is_held(&MODE_FLARE) && f.is_held(&PILLAR_CHARGES) {
            inflict_flare(f, 1);
            f.remove(&PILLAR_CHARGES, 1);
        }
    }),
    ..BULLET
};
const fn pays_concerto(n: i32, concerto: &'static [(Kind, f64)]) -> Bullet {
    Bullet { at: At::Hit(n), gives: concerto, ..BULLET }
}
static PILLARS_ALIGNED: Action = Action {
    label: "Illumining Form: Pillars Aligned",
    node: Node::Forte,
    plays: &[play(M1311, "13112200 AM_HoldEx")],
    input_priority: 1,
    cast_position: Grounded,
    lacks: &[&MECHANISM_DOMINION],
    needs: &[Need::Least(Forte2, 30000.0)],
    casts: &[(Concerto, 2000.0)],
    bullets: &[
        Bullet { on_hit: FLARE_5, ..pays_concerto(1, &[(Concerto, 263.0)]) },
        pays_concerto(2, &[(Concerto, 263.0)]),
        pays_concerto(3, &[(Concerto, 263.0)]),
        pays_concerto(4, &[(Concerto, 263.0)]),
        pays_concerto(5, &[(Concerto, 27.0)]),
        pays_concerto(6, &[(Concerto, 53.0)]),
        pays_concerto(7, &[(Concerto, 53.0)]),
        pays_concerto(8, &[(Concerto, 66.0)]),
        pays_concerto(9, &[(Concerto, 66.0)]),
    ],
    effect: Effect { at_cast: &[Change { gives: &[own(&MECHANISM_DOMINION)], ..CHANGE }], ..BUFF },
    ..ILLUMINING
};
const IN_DOMINION: Action = Action { node: Node::Forte, holds: &[&MECHANISM_DOMINION], ..ACTION };
const PILLARS_BASIC: Action = Action { input_priority: 3, bullets: &[PILLAR_FLARE], ..IN_DOMINION };
static FBA1: Action = Action {
    label: "Illumining Form: Pillars Aligned 1",
    plays: &[play(M1311, "13112201 AM_Skill_Attack01")],
    input_priority: 2,
    also: &[Input::SwapIn],
    ..PILLARS_BASIC
};
static FBA2: Action = Action {
    label: "Illumining Form: Pillars Aligned 2",
    plays: &[play(M1311, "13112202 AM_Skill_Attack02")],
    after: &[&FBA1],
    ..PILLARS_BASIC
};
static FBA3: Action = Action {
    label: "Illumining Form: Pillars Aligned 3",
    plays: &[play(M1311, "13112203 AM_Skill_Attack03")],
    after: &[&FBA2, &PILLARS_COUNTER],
    ..PILLARS_BASIC
};
static FBA4: Action = Action {
    label: "Illumining Form: Pillars Aligned 4",
    plays: &[play(M1311, "13112204 AM_Skill_Attack04")],
    after: &[&FBA3],
    bullets: &[PILLAR_FLARE, Bullet { at: At::Hit(8), ..PILLAR_FLARE }],
    ..PILLARS_BASIC
};
static PILLARS_COUNTER: Action = Action {
    label: "Illumining Form: Pillars Aligned",
    plays: &[play(M1311, "13112006 AM_Skill_Attack02_Child")],
    input_priority: 11,
    bullets: &[PILLAR_FLARE],
    ..IN_DOMINION
};

const HORIZONS: Action = Action {
    needs: &[Need::Most(Forte2, 0.0)],
    empties: &[Forte2],
    casts: &[(Concerto, 2000.0)],
    effect: Effect {
        at_cast: &[Change { takes: &[own(&MECHANISM_DOMINION)], gives: &[own(&PILLARS_UNLOCKED)], ..CHANGE }],
        ..BUFF
    },
    ..IN_DOMINION
};
static BEHOLDING_ALL_HORIZONS: Action = Action {
    label: "Illumining Form: Beholding All Horizons",
    plays: &[play(M1311, "13112205 AM_Skill02")],
    input_priority: 1,
    ..HORIZONS
};
static STILLING_ALL_HORIZONS: Action = Action {
    label: "Illumining Form: Stilling All Horizons",
    plays: &[play(M1311, "13112205 AM_Skill02 9cf65cdd")],
    input_priority: 2,
    cooldown: Some(B1311.time(1311400008)),
    bullets: &[Bullet { at: At::Hit(5), on_hit: FLARE_5, ..BULLET }],
    ..HORIZONS
};

static INVOKED_FORM_COOLDOWN: Cooldown = K1311.cooldown(13111402);
const INVOKED_FORM: Action =
    Action { input: Input::Liberation, shared_cooldown: Some(&INVOKED_FORM_COOLDOWN), ..ACTION };
const TO_ILLUMINING: Effect =
    Effect { at_cast: &[Change { takes: &[own(&ANSWERING_FORM)], gives: &[own(&ILLUMINING_FORM)], ..CHANGE }], ..BUFF };
const TO_ANSWERING: Effect =
    Effect { at_cast: &[Change { takes: &[own(&ILLUMINING_FORM)], gives: &[own(&ANSWERING_FORM)], ..CHANGE }], ..BUFF };
static INVOKED_ILLUMINING: Action = Action {
    label: "Invoked Form: Illumining",
    plays: &[play(M1311, "13111402 AM_JumpAttack_bianshen")],
    input_priority: 1,
    cast_position: Grounded,
    holds: &[&ANSWERING_FORM, &HEART_MANIFEST],
    effect: TO_ILLUMINING,
    form_of: Some(&UPWARD_CUT),
    ..INVOKED_FORM
};
static INVOKED_ILLUMINING_PLUNGE: Action = Action {
    label: "Invoked Form: Illumining Plunge",
    plays: &[play(M1311, "13111403 AM_AirAttack_End midair")],
    input_priority: 1,
    cast_position: Midair,
    end_position: Grounded,
    holds: &[&ANSWERING_FORM, &HEART_MANIFEST],
    lacks: &[&SKILL_RUNS],
    effect: TO_ILLUMINING,
    form_of: Some(&ILLUMINING_PLUNGE),
    ..INVOKED_FORM
};
static INVOKED_ANSWERING: Action = Action {
    label: "Invoked Form: Answering",
    plays: &[play(M1311, "13112402 AM_Attack02_bianshen")],
    cast_position: Grounded,
    holds: &[&ILLUMINING_FORM],
    effect: TO_ANSWERING,
    form_of: Some(&BA2),
    ..INVOKED_FORM
};
static INVOKED_ANSWERING_PLUNGE: Action = Action {
    label: "Invoked Form: Answering Plunge",
    plays: &[play(M1311, "13112403 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    holds: &[&ILLUMINING_FORM],
    effect: TO_ANSWERING,
    form_of: Some(&MA),
    ..INVOKED_FORM
};
static FORMSHIFT: Action = Action {
    label: "Formshift",
    element: ELECTRO,
    scaling: Scaling::Atk,
    kind: LIBERATION,
    plays: &[play(M1311, "13111401 AM_Burst01")],
    holds: &[&ANSWERING_FORM, &FORMSHIFT_UNLOCKED],
    bullets: &[Bullet {
        at: At::Frame(206),
        mv: Some(0.0),
        // The target is filled to its cap first, so all 5 overflow into Electro Rage.
        on_hit: Some(|f| {
            if !f.is_held(&MODE_FLARE) {
                return;
            }
            fill_flare(f, f.enemy_max(&FLARE));
            inflict_flare(f, 5);
        }),
        ..BULLET
    }],
    effect: Effect {
        at_cast: &[
            Change {
                when: Trigger::Held(&FORMSHIFT_UNISON),
                takes: &[own(&FORMSHIFT_UNISON)],
                gives: &[own(&UNISON)],
                ..CHANGE
            },
            Change {
                takes: &[own(&FORMSHIFT_UNLOCKED), own(&ANSWERING_FORM)],
                gives: &[own(&ILLUMINING_FORM), own(&HEART_MANIFEST), team(&EDICT).n(21)],
                ..CHANGE
            },
        ],
        at_end: &[Change {
            when: Trigger::Held(&MODE_FLARE),
            gives: &[own(&HEARTLOCK_PRIMED), own(&PILLAR_CHARGES).n(5)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..ACTION
};
fn fill_flare(f: &mut Fight, to: i32) {
    let room = to - f.enemy_stacks(&FLARE);
    if room > 0 {
        f.apply_on(f.enemy(), &FLARE, room);
    }
}
static PILLARS_ACROSS_HEAVEN: Action = Action {
    label: "Pillars Across Heaven",
    plays: &[play(M1311, "13112401 AM_Burst02")],
    input_priority: 1,
    holds: &[&ILLUMINING_FORM, &PILLARS_UNLOCKED],
    bullets: &[Bullet {
        at: At::Hit(6),
        at_hit: &[Change {
            when: Trigger::All(&[Trigger::Held(&S3), Trigger::Held(&MODE_FLARE), Trigger::Enemy(&FLARE)]),
            plays: &[&PILLARS_FLARE],
            ..CHANGE
        }],
        ..BULLET
    }],
    effect: Effect {
        at_cast: &[Change {
            takes: &[
                own(&PILLARS_UNLOCKED),
                own(&ILLUMINING_FORM),
                own(&HEART_MANIFEST),
                team(&THUNDERGLOW),
                own(&PILLAR_CHARGES),
                enemy(&FLEETING_THUNDER),
            ],
            gives: &[own(&ANSWERING_FORM), own(&NIGHTGLOW)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..ACTION
};
static PILLARS_FLARE: Action = Action {
    label: "Liberation - Pillars Across Heaven: Electro Flare",
    effect: Effect { stats: &[(MulMv, 1400.0, ANY)], ..BUFF },
    ..FLARE_HIT
};
static SOARING_PILLAR: Action =
    Action { label: "Liberation - Soaring Pillar", field: true, plays: &[play(M1311, "13112404").apart()], ..ACTION };
static EDICT: Effect = Effect {
    name: "Hsin: Edict",
    rows: rows(&[buff(1311001102)]),
    max_stacks: 21,
    duration: B1311.lasts(1311001102),
    every_hit: Some(|f| answer_field(f, &EDICT_ANSWERS, &[&SOARING_PILLAR])),
    lost_with_it: &[&EDICT_ANSWERS],
    ..BUFF
};
static EDICT_ANSWERS: Effect = Effect {
    rows: rows(&[buff(1311001104)]),
    ..answering(B1311, 1311001104, &HSIN_RESONATOR, &SOARING_PILLAR, |f| f.remove_on(f.team(), &EDICT, 1))
};

const UNISON_INTRO_CAST: Action = Action { holds: &[&MODE_UNISON], casts: &[(Forte2, 0.0)], ..ACTION };
static UNISON_ANSWERING_INTRO: Action = Action {
    label: "Answering Form",
    plays: &[play(M1311, "13111302 AM_SkillQTE 8b3e624b")],
    lacks: &[&ILLUMINING_FORM],
    ..UNISON_INTRO_CAST
};
static SOURCE_INTENT: Effect = Effect { name: "Hsin: Source Intent", rows: rows(&[buff(1311400200)]), ..BUFF };
fn answer_unison(f: &mut Fight) {
    respond_to_unison(f);
    if UNISON_RESPONDED.met(f) {
        f.apply(&SOURCE_INTENT, 1);
    } else {
        f.revoke(&SOURCE_INTENT);
    }
}
const MANIFOLD_ANSWERING_DEF: Action = Action {
    label: "Answering Form: Manifold Unison",
    plays: &[play(M1311, "13111302 AM_SkillQTE fc2ce244")],
    input_priority: 1,
    holds: &[&MODE_UNISON, &UNISON_INTRO],
    lacks: &[&ILLUMINING_FORM],
    effect: Effect { on_cast: Some(answer_unison), ..BUFF },
    ..UNISON_INTRO_CAST
};
static MANIFOLD_ANSWERING: Action = MANIFOLD_ANSWERING_DEF;
static MANIFOLD_ANSWERING_INTENT: Action =
    Action { holds: &[&MODE_UNISON, &SOURCE_INTENT], form_of: Some(&MANIFOLD_ANSWERING), ..MANIFOLD_ANSWERING_DEF };
const ENTER_DOMINION: &[Change] = &[Change { gives: &[own(&MECHANISM_DOMINION)], ..CHANGE }];
static UNISON_ILLUMINING_INTRO: Action = Action {
    label: "Illumining Form",
    plays: &[play(M1311, "13111302 AM_SkillQTE_Ex_Child")],
    holds: &[&MODE_UNISON, &ILLUMINING_FORM],
    casts: &[(Forte1, 0.0)],
    effect: Effect { at_cast: ENTER_DOMINION, ..BUFF },
    ..UNISON_INTRO_CAST
};
const MANIFOLD_ILLUMINING_DEF: Action = Action {
    label: "Illumining Form: Manifold Unison",
    plays: &[play(M1311, "13111302 AM_SkillQTE_Ex_Child fc2ce244")],
    input_priority: 1,
    holds: &[&MODE_UNISON, &ILLUMINING_FORM, &UNISON_INTRO],
    casts: &[(Forte1, 0.0)],
    effect: Effect { on_cast: Some(answer_unison), at_cast: ENTER_DOMINION, ..BUFF },
    ..UNISON_INTRO_CAST
};
static MANIFOLD_ILLUMINING: Action = MANIFOLD_ILLUMINING_DEF;
static MANIFOLD_ILLUMINING_INTENT: Action = Action {
    holds: &[&MODE_UNISON, &ILLUMINING_FORM, &SOURCE_INTENT],
    form_of: Some(&MANIFOLD_ILLUMINING),
    ..MANIFOLD_ILLUMINING_DEF
};
const FLARE_INTRO: Action = Action { bullets: &[Bullet { at: At::Hit(1), on_hit: FLARE_1, ..BULLET }], ..ACTION };
static FLARE_ANSWERING_INTRO: Action = Action {
    label: "Answering Form (Flare)",
    plays: &[play(M1311, "13111301 AM_Attack03_Child_QTE")],
    lacks: &[&MODE_UNISON, &ILLUMINING_FORM],
    ..FLARE_INTRO
};
static FLARE_ILLUMINING_INTRO: Action = Action {
    label: "Illumining Form (Flare)",
    plays: &[play(M1311, "13111301 AM_Attack03_QTE_Tag2")],
    holds: &[&ILLUMINING_FORM],
    lacks: &[&MODE_UNISON],
    casts: &[(Forte1, 0.0)],
    ..FLARE_INTRO
};

const LANTERNS_DEF: Action = Action {
    label: "Herself a Thousand Lanterns",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    plays: &[play(M1311, "bullet 1311291301").apart()],
    effect: Effect {
        at_cast: &[
            Change {
                when: Trigger::All(&[Trigger::Held(&NIGHTGLOW), Trigger::Held(&MODE_FLARE)]),
                gives: &[qte_team(&OUTRO_FLARE)],
                ..CHANGE
            },
            Change {
                when: Trigger::All(&[Trigger::Held(&NIGHTGLOW), Trigger::Held(&MODE_UNISON)]),
                gives: &[qte_team(&OUTRO_UNISON)],
                ..CHANGE
            },
            Change { takes: &[own(&NIGHTGLOW)], ..CHANGE },
        ],
        ..BUFF
    },
    ..ACTION
};
static LANTERNS: Action = LANTERNS_DEF;
static LANTERNS_UNISON: Action = Action {
    label: "Herself a Thousand Lanterns (Unison)",
    form_of: Some(&LANTERNS),
    casts: &[(Concerto, 0.0)],
    holds: &[&UNISON],
    input_priority: 1,
    ..LANTERNS_DEF
};
static NIGHTGLOW: Effect = Effect { name: "Hsin: Nightglow", rows: rows(&[buff(1311400010)]), ..BUFF };
static OUTRO_FLARE: Effect = Effect {
    name: "Hsin: Outro (flare)",
    when: Trigger::All(&[Trigger::Active, Trigger::Not(&Trigger::Held(&HSIN_RESONATOR.effect))]),
    ..B1311.buff(2002205302)
};
static SHARED_LIGHT: Effect = Effect { name: "Hsin: Shared Light", rows: rows(&[buff(1311400205)]), ..BUFF };
static OUTRO_UNISON: Effect =
    Effect { name: "Hsin: Outro (unison)", when: Trigger::Held(&SHARED_LIGHT), ..B1311.buff(2002205303) };

static MODE_FLARE: Effect = Effect {
    name: "Resonance Mode - Electro Flare",
    rows: rows(&[buff(1001009002), buff(1311400101), buff(1311400111), buff(1311400129)]),
    on_start: Some(|f| {
        f.apply_on(f.enemy(), &FLARE_RETAINED, 1);
        let held = f.team_stacks(&HEART_OF_THUNDER);
        if f.is_held(&S1) && held < 50 {
            f.apply_on(f.team(), &HEART_OF_THUNDER, 50 - held);
        }
    }),
    every_hit: Some(|f| {
        let rage = f.applied(&RAGE);
        if rage > 0 {
            f.apply_on(f.team(), &HEART_OF_THUNDER, rage);
        }
        let held = f.enemy_stacks(&RAGE);
        if held > 0 {
            f.consume(&RAGE, held);
        }
    }),
    ..PIECE
};
static MODE_UNISON: Effect = Effect {
    name: "Resonance Mode - Unison",
    rows: rows(&[buff(1001009001), buff(1311400201), buff(1311400204), buff(1311400207)]),
    at_start: &[Change { gives: &[own(&BOON_REACTOR)], ..CHANGE }],
    on_cast: Some(|f| {
        if UNISON_RESPONDED.met(f) {
            grant_boon(f, &BOON_RESPONSE);
        }
        if f.casting(Cast::Intro) {
            f.apply(&FORMSHIFT_UNISON, 1);
        }
    }),
    // Held, not applied: this runs ahead of the hook that grants the Unison.
    every_cast: Some(|f| {
        if !f.holds(f.active, &HSIN_RESONATOR.effect) && f.holds(f.active, &UNISON) {
            f.apply_on(f.active, &SHARED_LIGHT, 1);
        }
    }),
    ..PIECE
};
static FORMSHIFT_UNISON: Effect = Effect { rows: rows(&[buff(1311400208)]), ..BUFF };
static BOON_RESPONSE: Effect = Effect { rows: rows(&[buff(1311400202)]), ..BUFF };
static BOON_GLEANING: Effect = Effect { rows: rows(&[buff(1311500213)]), ..BUFF };
static BOON_S6: Effect = Effect { rows: rows(&[buff(1311600643)]), ..BUFF };

static THUNDERGLOW: Effect =
    Effect { name: "Hsin: Thunderglow", rows: rows(&[buff(1311500224)]), max_stacks: 10, ..BUFF };
static FLEETING_THUNDER: Effect = Effect { name: "Hsin: Fleeting Thunder", rows: rows(&[buff(1311500222)]), ..BUFF };
static TIDES_UNISON: Effect =
    Effect { name: "Inherent: Tides of Succession (Manifold Unison)", ..B1311.buff(1311500112) };
// The stacks are a bitmask: one bit per team slot that has inflicted Electro Flare.
static TIDES_OF_SUCCESSION: Effect = Effect {
    name: "Inherent: Tides of Succession",
    rows: rows(&[buff(1311500124)]),
    shows: Shows::Bits(2),
    max_stacks: 1 + 2 + 4,
    apply: Some(|f, row| {
        let (stat, each, of) = const { B1311.line(1311500124) };
        row.add(stat, each * f.stacks.count_ones().min(2) as f64, of);
    }),
    ..BUFF
};
static THUNDEROUS_BOND: Effect =
    Effect { name: "Inherent: Tides of Succession (Electro Rover)", ..B1311.buff(1311500135) };
const ELECTRO_ROVER: u32 = 1309;
static INHERENT_1: Effect = Effect {
    name: "Inherent: Tides of Succession",
    rows: rows(&[buff(1311500111), buff(1311500121), buff(1311500123), buff(1311500130)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&MANIFOLD_ANSWERING, &MANIFOLD_ILLUMINING]),
        gives: &[own(&TIDES_UNISON)],
        ..CHANGE
    }],
    every_cast: Some(|f| {
        if f.is_held(&MODE_FLARE) && f.casting(Cast::Intro) && f.members[f.active].resonator.id == ELECTRO_ROVER {
            f.apply(&THUNDEROUS_BOND, 1);
            f.apply_on(f.active, &THUNDEROUS_BOND, 1);
        }
    }),
    every_hit: Some(|f| {
        let slot = 1 << f.active;
        if f.is_held(&MODE_FLARE) && f.applied_by(&FLARE, f.active) > 0 && f.stacks_of(&TIDES_OF_SUCCESSION) & slot == 0
        {
            f.apply(&TIDES_OF_SUCCESSION, slot);
        }
    }),
    ..PIECE
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Gleaning Simple Joys",
    rows: rows(&[
        buff(1311500211),
        buff(1311500223),
        buff(1311500225),
        buff(1311500228),
        buff(1311500229),
        buff(1311500234),
    ]),
    every_hit: Some(|f| {
        if f.is_held(&MODE_UNISON) {
            if f.holds(f.active, &UNISON_RESPONSE) {
                grant_boon(f, &BOON_GLEANING);
            }
            return;
        }
        if !f.is_held(&MODE_FLARE) {
            return;
        }
        if !f.is_held(&HEART_MANIFEST) {
            let inflicted = f.applied_by(&FLARE, f.active);
            if inflicted > 0 && !f.holds(f.active, &HSIN_RESONATOR.effect) {
                f.apply_on(f.team(), &THUNDERGLOW, inflicted);
            }
            return;
        }
        if f.enemy_stacks(&FLARE) == 0 {
            inflict_flare(f, 1);
        }
        if f.team_stacks(&THUNDERGLOW) < 10 {
            return;
        }
        f.apply_on(f.enemy(), &FLEETING_THUNDER, 1);
        // Not `inflict_flare`: this top-up is no Flare she inflicts, so none may bank as Rage.
        fill_flare(f, f.enemy_max(&FLARE).min(16));
    }),
    ..PIECE
};

fn boons(f: &Fight) -> f64 {
    f.stacks_of(&UNISON_BOON).min(4) as f64
}
static S1: Effect = Effect {
    name: "Hsin S1: A Boat to Cross the Rising Tide",
    rows: rows(&[buff(1311400129), buff(1311600133), buff(1311600136), buff(1311600137)]),
    apply: Some(|f, row| {
        if f.runs_any(&[&MANIFOLD_ANSWERING, &MANIFOLD_ILLUMINING]) {
            row.add(UniqueAmp1, 15.0 + 10.0 * boons(f), ANY);
        }
    }),
    ..PIECE
};
static S2: Effect = Effect {
    name: "Hsin S2: To Wake Is to Wonder What I Am",
    rows: rows(&[sequence(2), buff(1311600230)]),
    on_start: Some(|f| f.set_forte(1, 10000.0)),
    stats: &[B1311.line(sequence(2))],
    when: Trigger::Action(&[&REALM_WANDERER, &REALM_PROTECTOR, &BEHOLDING_ALL_HORIZONS, &STILLING_ALL_HORIZONS]),
    ..PIECE
};
static S3: Effect = Effect {
    name: "Hsin S3: A Dream of Return Among the Hills",
    rows: rows(&[sequence(3), buff(1311600314), buff(1311600321), buff(1311600322)]),
    when: Trigger::Action(&[&PILLARS_ACROSS_HEAVEN]),
    stats: &[B1311.line(sequence(3))],
    pays: &[Pay {
        when: Trigger::All(&[Trigger::Action(&[&PILLARS_ACROSS_HEAVEN]), Trigger::Held(&MODE_UNISON)]),
        stats: &[B1311.line(1311600321)],
        ..PAY
    }],
    apply: Some(|f, row| {
        if f.runs(&PILLARS_ACROSS_HEAVEN) && f.is_held(&MODE_UNISON) {
            let (stat, each, of) = const { B1311.line(1311600322) };
            row.add(stat, each * boons(f), of);
        }
    }),
    ..PIECE
};
static S4: Effect = Effect {
    name: "Hsin S4: A River of Lanterns, a River of Wishes",
    rows: rows(&[buff(1311600410), buff(1311600420)]),
    every_hit: Some(|f| {
        let flared = [&FLARE, &RAGE].iter().any(|g| f.applied_by(g, f.active) > 0);
        if flared || [&UNISON, &UNISON_RESPONSE].iter().any(|g| f.holds(f.active, g)) {
            f.apply_on(f.team(), &RIVER_OF_LANTERNS, 1);
        }
    }),
    ..PIECE
};
static RIVER_OF_LANTERNS: Effect = Effect {
    name: "Hsin S4: A River of Lanterns, a River of Wishes",
    ..buffs!(B1311, 1311600430, 1311600431, 1311600432, 1311600433, 1311600434, 1311600435)
};
static S5: Effect = Effect { name: "Hsin S5: Forms Turn as the Heart Wills", ..PIECE };
static S6: Effect = Effect {
    name: "Hsin S6: The Moon Owes Its Light to the Living",
    rows: rows(&[buff(1311600610), buff(1311600620), buff(1311600632), buff(1311600641)]),
    every_hit: Some(|f| {
        if f.is_held(&MODE_UNISON) && f.holds(f.active, &UNISON_RESPONSE) {
            grant_boon(f, &BOON_S6);
        }
    }),
    pays: &[
        Pay { stats: &[B1311.line(1311600610), B1311.line(1311600620)], ..PAY },
        Pay {
            when: Trigger::Held(&MODE_FLARE),
            stats: &[(CritRate, 80.0, ELECTRO_FLARE), (CritDmg, 230.0, ELECTRO_FLARE)],
            ..PAY
        },
    ],
    ..PIECE
};

pub static HSIN_RESONATOR: Resonator = Resonator {
    tier: Rarity::Limited,
    effect: Effect {
        name: "Hsin",
        at_start: &[Change { gives: &[own(&NIGHTGLOW), own(&ANSWERING_FORM)], ..CHANGE }],
        on_hit: Some(|f| {
            let answering = f.runs_any(&[
                &BA1,
                &BA2,
                &BA3,
                &BA4,
                &HA,
                &MA,
                &REIGN_AT_EASE,
                &REIGN_AT_EASE_PLUNGE,
                &DC,
                &SKILL_PRESS,
                &UNISON_ANSWERING_INTRO,
                &MANIFOLD_ANSWERING,
                &FLARE_ANSWERING_INTRO,
            ]);
            if answering
                && !f.is_active()
                && let Some(hit) = f.hit()
            {
                f.gain(&[(Forte1, -hit.gives[Forte1])]);
            }
        }),
        ..PIECE
    },
    ..resonator!(1311, "Hsin")
};

const SUHSIN_ENERGY: &[(Kind, f64)] = &[(Energy, 19.0)];
static SUHSIN_HSIN: Loaded<Action> = Loaded::new(|| {
    keep(Action {
        label: "Reminiscence: Suhsin (Hsin)",
        mainslot: Some(&SUHSIN_MAINSLOT.effect),
        cooldown: Some(Time::frames(60 * 20)),
        input_priority: 1,
        holds: const { &[&HSIN_RESONATOR.effect] },
        element: ELECTRO,
        scaling: Scaling::Atk,
        bullets: const {
            &[
                blow(54, 0, 1368.0, SUHSIN_ENERGY),
                blow(58, 0, 1368.0, SUHSIN_ENERGY),
                blow(64, 0, 1368.0, SUHSIN_ENERGY),
                blow(68, 0, 1368.0, SUHSIN_ENERGY),
                blow(74, 0, 1368.0, SUHSIN_ENERGY),
                blow(98, 0, 23256.0, &[(Energy, 323.0)]),
            ]
        },
        ..SUMMON
    })
});

const WEAPONS: &[&Weapons] =
    &[&BLOOMING_JADEHAVEN, &COSMIC_RIPPLES, &STRINGMASTER, &LETHEAN_ELEGY, &FREEZE_FRAME, &AUGMENT];
const SETS: &[EchoSet] = &[five(&SUHSIN_MAINSLOT, &SWORN_VIGIL)];
const MAINSTATS: fn() -> Vec<Vec<Main>> =
    || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Electro3, Main::ATK1]);
const SUBSTATS: fn() -> Spread =
    || substats([Sub::CritDmg, Sub::CritRate, Sub::Skill, Sub::AtkPct, Sub::FlatAtk, Sub::Basic]);

fn pillars_finish() -> Vec<Word> {
    rotation![FBA1, FBA2.commit(0), DODGE, FBA1, FBA2, FBA3.hit(1)]
}
pub static HSIN_FLARE: Loadout = Loadout {
    id: 13111,
    resonator: &HSIN_RESONATOR,
    weapons: WEAPONS,
    sets: SETS,
    mainstats: MAINSTATS,
    substats: SUBSTATS,
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Skill, Sub::AtkPct, Sub::FlatAtk, Sub::Basic, Sub::Liberation])
    },
    rotations: |sequence| {
        let visit = [
            rotation![REALM_PROTECTOR, SUHSIN_HSIN, FORMSHIFT, IBA1, ILLUMINING_SKILL],
            // rotation![IBA1, IBA2, IBA3.insta(), ILLUMINING_SKILL.hold_cancel()],
            rotation![PILLARS_ALIGNED],
            // rotation![FBA1, FBA2, FBA3, FBA4.hold_cancel(), STILLING_ALL_HORIZONS],
            // rotation![FBA1, FBA2.dash_cancel(), FBA1, FBA2.dash_cancel(), FBA1.hold_cancel(), STILLING_ALL_HORIZONS],
            pillars_finish(),
            rotation![STILLING_ALL_HORIZONS, PILLARS_ACROSS_HEAVEN, BA1.insta(), LANTERNS],
        ]
        .concat();
        let looped = [rotation![FLARE_ANSWERING_INTRO, BA4], visit.clone()].concat();
        vec![if sequence < 2 {
            looped
        } else {
            [rotation![FLARE_ANSWERING_INTRO.first_intro()], visit, looped].concat()
        }]
    },
    mode: Some(&MODE_FLARE),
    ..LOADOUT
};
pub static HSIN_UNISON: Loadout = Loadout {
    id: 13112,
    resonator: &HSIN_RESONATOR,
    weapons: WEAPONS,
    sets: SETS,
    mainstats: MAINSTATS,
    substats: SUBSTATS,
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Basic, Sub::Liberation])
    },
    rotations: |sequence| {
        let formshift = rotation![REALM_PROTECTOR, FORMSHIFT, IBA1, ILLUMINING_SKILL.insta(), LANTERNS_UNISON];
        let looped = [
            rotation![
                UNISON_ANSWERING_INTRO.previsit(),
                MANIFOLD_ANSWERING.previsit(),
                MANIFOLD_ANSWERING_INTENT.previsit(),
                BA3,
                BA4,
            ],
            formshift.clone(),
            rotation![MANIFOLD_ILLUMINING, MANIFOLD_ILLUMINING_INTENT],
            pillars_finish(),
            rotation![SUHSIN_HSIN, STILLING_ALL_HORIZONS, PILLARS_ACROSS_HEAVEN, SKILL_PRESS.insta(), LANTERNS],
        ]
        .concat();
        let opener = rotation![
            UNISON_ANSWERING_INTRO.first_previsit(),
            MANIFOLD_ANSWERING.first_previsit(),
            MANIFOLD_ANSWERING_INTENT.first_previsit(),
        ];
        vec![if sequence < 2 { looped } else { [opener, formshift, looped].concat() }]
    },
    mode: Some(&MODE_UNISON),
    ..LOADOUT
};
