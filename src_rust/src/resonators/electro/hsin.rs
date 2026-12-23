use crate::echoes::echo::{SUMMON, blow};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::{SUHSIN_MAINSLOT, SWORN_VIGIL};
use crate::echoes::substats::{Spread, Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::engine::resonator::Weapon;
use crate::solve::loadout::{EchoSet, LOADOUT, Loadout, five};
use crate::weapons::battlepass::AUGMENT;
use crate::weapons::rectifier::{BLOOMING_JADEHAVEN, FREEZE_FRAME, LETHEAN_ELEGY, STRINGMASTER};
use crate::weapons::standard::COSMIC_RIPPLES;

const HSIN_ACTION: Action = Action { element: ELECTRO, scaling: Scaling::Atk, ..ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static ANSWERING_FORM: Gear = Gear { name: "Hsin: Answering Form", ..BUFF };
static ILLUMINING_FORM: Gear = Gear { name: "Hsin: Illumining Form", lost_with_it: &[&MECHANISM_DOMINION], ..BUFF };
static FORMSHIFT_UNLOCKED: Gear = Gear { name: "Hsin: Formshift Unlocked", ..BUFF };
static PILLARS_UNLOCKED: Gear = Gear { name: "Hsin: Pillars Across Heaven Unlocked", ..BUFF };
static HEART_MANIFEST: Gear = Gear { name: "Hsin: Heart Manifest", duration: Duration::Frames(60 * 45), ..BUFF };
static MECHANISM_DOMINION: Gear = Gear {
    name: "Hsin: Mechanism Dominion",
    duration: Duration::Frames(60 * 13),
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
            f.add_gain(&Gain { forte: [0.0, -hit.gives[3], 0.0], ..GAIN });
        }
    }),
    ..BUFF
};

const FLARE_HIT: Action = Action {
    element: ELECTRO,
    kind: Some(STATUS),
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

const ANSWERING: Action = Action { holds: &[&ANSWERING_FORM], ..HSIN_ACTION };
const ANSWERING_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..ANSWERING };
const OUT_OF_FORMS: &[G] = &[&MECHANISM_DOMINION, &ILLUMINING_FORM];
const BA1_DEF: Action = Action {
    label: "Answering Form 1",
    plays: &[play(M1311, "13111001 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: OUT_OF_FORMS,
    input_priority: None,
    ..ANSWERING_BASIC
};
static BA1: Action = BA1_DEF;
static BA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&BA1), ..BA1_DEF };
static HA: Action =
    Action { label: "Answering Form", cast: Cast::Heavy, plays: &[play(M1311, "13111101 AM_Hold")], ..ANSWERING };
const MA_DEF: Action = Action {
    label: "Answering Form Plunge",
    cast: Cast::Basic,
    plays: &[play(M1311, "13111005 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    lacks: OUT_OF_FORMS,
    end_position: GROUNDED,
    ..ANSWERING
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };
static REIGN_AT_EASE: Action = Action {
    label: "Answering Form: Reign at Ease (Mid-Air)",
    cast: Cast::Heavy,
    plays: &[play(M1311, "13111007 AM_Attack03_InAir")],
    cast_position: MIDAIR,
    ..ANSWERING
};
static REIGN_AT_EASE_PLUNGE: Action = Action {
    label: "Answering Form: Reign at Ease Plunge",
    cast: Cast::Basic,
    plays: &[play(M1311, "13112403 AM_AirAttack_End midair")],
    after: &[&REIGN_AT_EASE],
    cast_position: MIDAIR,
    end_position: GROUNDED,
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
    after: &[&BA3, &SKILL_PRESS, &FLARE_ANSWERING_INTRO],
    ..ANSWERING_BASIC
};
static DC: Action = Action {
    label: "Answering Form",
    cast: Cast::DodgeCounter,
    plays: &[play(M1311, "13111501 AM_Attack02_Child_LimitDodge")],
    ..ANSWERING
};
static SKILL_PRESS: Action = Action {
    label: "Answering Form",
    cast: Cast::Skill,
    plays: &[play(M1311, "13111201 AM_Skill01_Start"), play(M1311, "13111201 AM_Skill01_End_XY")],
    bullets: &[Bullet { at: At::Hit(-1), on_hit: Some(|f| detonate_heart(f, &ANSWERING_THUNDER)), ..BULLET }],
    ..ANSWERING
};

const REALM: Action = Action {
    cast: Cast::Heavy,
    node: Node::Forte,
    kind: Some(SKILL),
    needs: &[Need::Least(Bar::Forte1, 10000.0)],
    casts: &[(Kind::Forte1, -10000.0)],
    gear: Gear { at_cast: &[Change { gives: &[own(&FORMSHIFT_UNLOCKED)], ..CHANGE }], ..BUFF },
    ..ANSWERING
};
static REALM_WANDERER: Action = Action {
    label: "Answering Form: Realm Wanderer",
    plays: &[play(M1311, "13111102 AM_Skill02")],
    input_priority: Some(1),
    ..REALM
};
static REALM_PROTECTOR: Action = Action {
    label: "Answering Form: Realm Protector",
    plays: &[play(M1311, "13111102 AM_Skill02 1655ef6e")],
    input_priority: Some(2),
    cooldown: Some(60 * 24),
    bullets: &[Bullet { at: At::Hit(1), on_hit: FLARE_1, ..BULLET }],
    ..REALM
};

const COLLAPSE_HEARTLOCK: &[Change] =
    &[Change { when: Trigger::Held(&HEARTLOCK), takes: &[own(&HEARTLOCK)], plays: &[&HEARTLOCK_COLLAPSE], ..CHANGE }];
const COLLAPSES: Bullet = Bullet { at: At::Hit(1), at_hit: COLLAPSE_HEARTLOCK, ..BULLET };
const ILLUMINING: Action = Action { holds: &[&ILLUMINING_FORM], ..HSIN_ACTION };
const ILLUMINING_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..ILLUMINING };
const IBA1_DEF: Action = Action {
    label: "Illumining Form 1",
    plays: &[play(M1311, "13112001 AM_Attack01")],
    input_priority: None,
    gear: Gear { at_cast: &[Change { gives: &[own(&HEARTLOCK)], ..CHANGE }], ..BUFF },
    ..ILLUMINING_BASIC
};
static IBA1: Action = IBA1_DEF;
static IBA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&IBA1), ..IBA1_DEF };
const IBA2_HIT: Bullet = Bullet {
    mv: Some(3480.0),
    gives: &[(Kind::Energy, 63.0), (Kind::Concerto, 100.0), (Kind::Offtune, 2000.0), (Kind::Forte2, 1583.0)],
    ..BULLET
};
static IBA2: Action = Action {
    label: "Illumining Form 2",
    plays: &[play(M1311, "13112002 AM_Attack02")],
    after: &[&IBA1],
    bullets: &[
        Bullet { at: At::Frame(18), at_hit: COLLAPSE_HEARTLOCK, ..IBA2_HIT },
        Bullet { at: At::Frame(25), commit: Some(18), ..IBA2_HIT },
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
    cast: Cast::Heavy,
    plays: &[play(M1311, "13112004 AM_HoldAttack")],
    bullets: &[COLLAPSES],
    ..ILLUMINING
};
static UPWARD_CUT: Action = Action {
    label: "Illumining Form: Upward Cut",
    cast: Cast::Basic,
    plays: &[play(M1311, "13112012 AM_JumpAttack")],
    input: Some(Input::Jump),
    cast_position: GROUNDED,
    ..ILLUMINING
};
static ILLUMINING_PLUNGE: Action = Action {
    label: "Illumining Form Plunge",
    cast: Cast::Basic,
    plays: &[play(M1311, "13111403 AM_AirAttack_End midair")],
    input: Some(Input::Skill),
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..ILLUMINING
};
static ILLUMINING_COUNTER: Action = Action {
    label: "Illumining Form",
    cast: Cast::DodgeCounter,
    plays: &[play(M1311, "13112005 AM_HoldAttack_Child")],
    bullets: &[COLLAPSES],
    ..ILLUMINING
};
static ILLUMINING_SKILL: Action = Action {
    label: "Illumining Form",
    cast: Cast::Skill,
    plays: &[play(M1311, "13112101 AM_Skill01")],
    cast_position: GROUNDED,
    cooldown: Some(60 * 20),
    bullets: &[
        COLLAPSES,
        Bullet { at: At::Hit(5), on_hit: Some(|f| detonate_heart(f, &ILLUMINING_THUNDER)), ..BULLET },
    ],
    ..ILLUMINING
};
const HEARTLOCK_HIT: Bullet = Bullet {
    mv: Some(2092.0),
    gives: &[(Kind::Energy, 38.0), (Kind::Concerto, 61.0), (Kind::Offtune, 1203.0), (Kind::Forte2, 952.0)],
    ..BULLET
};
static HEARTLOCK_COLLAPSE: Action = Action {
    label: "Basic - Illumining Form: Modular Heartlock",
    end_skill: Some(8),
    node: Node::Normal,
    kind: Some(BASIC),
    bullets: &[HEARTLOCK_HIT, Bullet { at: At::Frame(8), commit: Some(0), ..HEARTLOCK_HIT }],
    ..HSIN_ACTION
};
static HEARTLOCK: Gear = Gear { name: "Hsin: Modular Heartlock", ..BUFF };
static HEARTLOCK_PRIMED: Gear = Gear {
    name: "Hsin: Formshift Extra Modular Heartlock",
    at_cast: &[Change {
        when: Trigger::Action(&[&HEARTLOCK_COLLAPSE]),
        takes: &[own(&HEARTLOCK_PRIMED)],
        gains: Some(Gain { forte: [0.0, 15000.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    ..BUFF
};

static HEART_OF_THUNDER: Gear = Gear { name: "Hsin: Heart of Thunder", max_stacks: 100, ..BUFF };
const SPEND_HEART: Gear = Gear { at_end: &[Change { takes: &[team(&HEART_OF_THUNDER)], ..CHANGE }], ..BUFF };
fn heart_mv(f: &Fight, each: f64) -> f64 {
    each * f.team_stacks(&HEART_OF_THUNDER) as f64 - 100.0
}
static ILLUMINING_THUNDER: Action = Action {
    label: "Skill - Illumining Form: Heart of Thunder",
    gear: Gear {
        apply: Some(|f, row| {
            let each = if f.is_held(&S1) && f.is_held(&MODE_FLARE) { 42.0 } else { 35.0 };
            row.add(MulMv, heart_mv(f, each), ANY);
        }),
        ..SPEND_HEART
    },
    ..FLARE_HIT
};
static ANSWERING_THUNDER: Action = Action {
    label: "Skill - Answering Form: Heart of Thunder",
    gear: Gear { apply: Some(|f, row| row.add(MulMv, heart_mv(f, 35.0), ANY)), ..SPEND_HEART },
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

static PILLAR_CHARGES: Gear = Gear { name: "Hsin: Pillars Aligned Flare Charges", max_stacks: 5, ..BUFF };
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
    cast: Cast::Skill,
    node: Node::Forte,
    plays: &[play(M1311, "13112200 AM_HoldEx")],
    input_priority: Some(1),
    cast_position: GROUNDED,
    needs: &[Need::Least(Bar::Forte2, 30000.0)],
    cooldown: Some(60 * 12),
    casts: &[(Kind::Concerto, 2000.0)],
    bullets: &[
        Bullet { on_hit: FLARE_5, ..pays_concerto(1, &[(Kind::Concerto, 263.0)]) },
        pays_concerto(2, &[(Kind::Concerto, 263.0)]),
        pays_concerto(3, &[(Kind::Concerto, 263.0)]),
        pays_concerto(4, &[(Kind::Concerto, 263.0)]),
        pays_concerto(5, &[(Kind::Concerto, 27.0)]),
        pays_concerto(6, &[(Kind::Concerto, 53.0)]),
        pays_concerto(7, &[(Kind::Concerto, 53.0)]),
        pays_concerto(8, &[(Kind::Concerto, 66.0)]),
        pays_concerto(9, &[(Kind::Concerto, 66.0)]),
    ],
    gear: Gear { at_cast: &[Change { gives: &[own(&MECHANISM_DOMINION)], ..CHANGE }], ..BUFF },
    ..ILLUMINING
};
const IN_DOMINION: Action = Action { node: Node::Forte, holds: &[&MECHANISM_DOMINION], ..HSIN_ACTION };
const PILLARS_BASIC: Action =
    Action { cast: Cast::Basic, input_priority: Some(2), bullets: &[PILLAR_FLARE], ..IN_DOMINION };
const FBA1_DEF: Action = Action {
    label: "Illumining Form: Pillars Aligned 1",
    plays: &[play(M1311, "13112201 AM_Skill_Attack01")],
    input_priority: Some(1),
    ..PILLARS_BASIC
};
static FBA1: Action = FBA1_DEF;
static FBA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&FBA1), ..FBA1_DEF };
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
    cast: Cast::DodgeCounter,
    plays: &[play(M1311, "13112006 AM_Skill_Attack02_Child")],
    input_priority: Some(11),
    bullets: &[PILLAR_FLARE],
    ..IN_DOMINION
};

const HORIZONS: Action = Action {
    cast: Cast::Heavy,
    kind: Some(SKILL),
    needs: &[Need::Most(Bar::Forte2, 0.0)],
    empties: [false, true, false],
    casts: &[(Kind::Concerto, 2000.0)],
    gear: Gear {
        at_cast: &[Change { takes: &[own(&MECHANISM_DOMINION)], gives: &[own(&PILLARS_UNLOCKED)], ..CHANGE }],
        ..BUFF
    },
    ..IN_DOMINION
};
static BEHOLDING_ALL_HORIZONS: Action = Action {
    label: "Illumining Form: Beholding All Horizons",
    plays: &[play(M1311, "13112205 AM_Skill02")],
    input_priority: Some(1),
    ..HORIZONS
};
static STILLING_ALL_HORIZONS: Action = Action {
    label: "Illumining Form: Stilling All Horizons",
    plays: &[play(M1311, "13112205 AM_Skill02 9cf65cdd")],
    input_priority: Some(2),
    cooldown: Some(60 * 24),
    bullets: &[Bullet { at: At::Hit(5), on_hit: FLARE_5, ..BULLET }],
    ..HORIZONS
};

static FORMSHIFT: Action = Action {
    label: "Formshift",
    cast: Cast::Liberation,
    plays: &[play(M1311, "13111401 AM_Burst01")],
    holds: &[&FORMSHIFT_UNLOCKED],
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
    gear: Gear {
        at_cast: &[
            Change {
                when: Trigger::Held(&FORMSHIFT_UNISON),
                takes: &[own(&FORMSHIFT_UNISON)],
                gives: &[own(&UNISON)],
                ..CHANGE
            },
            Change {
                takes: &[own(&FORMSHIFT_UNLOCKED), own(&ANSWERING_FORM), team(&EDICT)],
                gives: &[own(&ILLUMINING_FORM), own(&HEART_MANIFEST), team(&EDICT).n(21)],
                ..CHANGE
            },
            Change {
                when: Trigger::Held(&MODE_FLARE),
                gives: &[own(&HEARTLOCK_PRIMED), own(&PILLAR_CHARGES).n(5)],
                ..CHANGE
            },
        ],
        ..BUFF
    },
    ..HSIN_ACTION
};
fn fill_flare(f: &mut Fight, to: i32) {
    let room = to - f.enemy_stacks(&FLARE);
    if room > 0 {
        f.apply_on(f.enemy(), &FLARE, room);
    }
}
static PILLARS_ACROSS_HEAVEN: Action = Action {
    label: "Pillars Across Heaven",
    cast: Cast::Liberation,
    kind: Some(SKILL),
    plays: &[play(M1311, "13112401 AM_Burst02")],
    holds: &[&PILLARS_UNLOCKED],
    bullets: &[Bullet {
        at: At::Hit(6),
        at_hit: &[Change {
            when: Trigger::All(&[Trigger::Held(&S3), Trigger::Held(&MODE_FLARE), Trigger::Enemy(&FLARE)]),
            plays: &[&PILLARS_FLARE],
            ..CHANGE
        }],
        ..BULLET
    }],
    gear: Gear {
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
    ..HSIN_ACTION
};
static PILLARS_FLARE: Action = Action {
    label: "Liberation - Pillars Across Heaven: Electro Flare",
    gear: Gear { stats: &[(MulMv, 1400.0, ANY)], ..BUFF },
    ..FLARE_HIT
};
static SOARING_PILLAR: Action = Action {
    label: "Liberation - Soaring Pillar",
    kind: Some(LIBERATION),
    subtype: COORDINATED,
    bullets: &[Bullet { at: At::Frame(24), commit: Some(0), mv: Some(1137.0), ..BULLET }],
    ..HSIN_ACTION
};
static EDICT: Gear = coordinated("Hsin: Edict", 21, 60, &HSIN_RESONATOR, Fire::Play(&SOARING_PILLAR)).in_field();

const UNISON_INTRO_CAST: Action =
    Action { cast: Cast::Intro, holds: &[&MODE_UNISON], casts: &[(Kind::Forte2, 0.0)], ..HSIN_ACTION };
static UNISON_ANSWERING_INTRO: Action = Action {
    label: "Answering Form",
    plays: &[play(M1311, "13111302 AM_SkillQTE 8b3e624b")],
    lacks: &[&ILLUMINING_FORM],
    ..UNISON_INTRO_CAST
};
static SOURCE_INTENT: Gear = Gear { name: "Hsin: Source Intent", ..BUFF };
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
    kind: Some(SKILL),
    plays: &[play(M1311, "13111302 AM_SkillQTE fc2ce244")],
    input_priority: Some(1),
    holds: &[&MODE_UNISON, &UNISON_INTRO],
    lacks: &[&ILLUMINING_FORM],
    gear: Gear { on_cast: Some(answer_unison), ..BUFF },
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
    casts: &[(Kind::Forte1, 0.0)],
    gear: Gear { at_cast: ENTER_DOMINION, ..BUFF },
    ..UNISON_INTRO_CAST
};
const MANIFOLD_ILLUMINING_DEF: Action = Action {
    label: "Illumining Form: Manifold Unison",
    kind: Some(SKILL),
    plays: &[play(M1311, "13111302 AM_SkillQTE_Ex_Child fc2ce244")],
    input_priority: Some(1),
    holds: &[&MODE_UNISON, &ILLUMINING_FORM, &UNISON_INTRO],
    casts: &[(Kind::Forte1, 0.0)],
    gear: Gear { on_cast: Some(answer_unison), at_cast: ENTER_DOMINION, ..BUFF },
    ..UNISON_INTRO_CAST
};
static MANIFOLD_ILLUMINING: Action = MANIFOLD_ILLUMINING_DEF;
static MANIFOLD_ILLUMINING_INTENT: Action = Action {
    holds: &[&MODE_UNISON, &ILLUMINING_FORM, &SOURCE_INTENT],
    form_of: Some(&MANIFOLD_ILLUMINING),
    ..MANIFOLD_ILLUMINING_DEF
};
const FLARE_INTRO: Action =
    Action { cast: Cast::Intro, bullets: &[Bullet { at: At::Hit(1), on_hit: FLARE_1, ..BULLET }], ..HSIN_ACTION };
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
    casts: &[(Kind::Forte1, 0.0)],
    ..FLARE_INTRO
};

const LANTERNS_DEF: Action = Action {
    label: "Herself a Thousand Lanterns",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    end_skill: Some(0),
    bullets: &[
        Bullet { mv: Some(5000.0), ..BULLET },
        Bullet { at: At::Frame(5), commit: Some(0), mv: Some(5000.0), ..BULLET },
    ],
    gear: Gear {
        on_cast: Some(|f| {
            if !f.is_held(&NIGHTGLOW) {
                return;
            }
            f.revoke(&NIGHTGLOW);
            for (mode, outro) in [(&MODE_FLARE, &OUTRO_FLARE), (&MODE_UNISON, &OUTRO_UNISON)] {
                if f.is_held(mode) {
                    f.apply_on(f.team(), outro, 1);
                }
            }
        }),
        ..BUFF
    },
    ..HSIN_ACTION
};
static LANTERNS: Action = LANTERNS_DEF;
static LANTERNS_UNISON: Action = Action {
    label: "Herself a Thousand Lanterns (Unison)",
    form_of: Some(&LANTERNS),
    casts: &[(Kind::Concerto, 0.0)],
    holds: &[&UNISON],
    input_priority: Some(1),
    ..LANTERNS_DEF
};
static NIGHTGLOW: Gear = Gear { name: "Hsin: Nightglow", ..BUFF };
static OUTRO_FLARE: Gear = Gear {
    name: "Hsin: Outro (flare)",
    duration: Duration::Frames(60 * 20),
    stats: &[(Amp, 20.0, ELECTRO)],
    when: Trigger::All(&[Trigger::Active, Trigger::Not(&Trigger::Held(&HSIN_RESONATOR.gear))]),
    ..BUFF
};
static SHARED_LIGHT: Gear = Gear { name: "Hsin: Shared Light", ..BUFF };
static OUTRO_UNISON: Gear = Gear {
    name: "Hsin: Outro (unison)",
    duration: Duration::Frames(60 * 30),
    stats: &[(Amp, 20.0, ANY)],
    when: Trigger::Held(&SHARED_LIGHT),
    ..BUFF
};

static MODE_FLARE: Gear = Gear {
    name: "Resonance Mode - Electro Flare",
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
static MODE_UNISON: Gear = Gear {
    name: "Resonance Mode - Unison",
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
        if !f.holds(f.active, &HSIN_RESONATOR.gear) && f.holds(f.active, &UNISON) {
            f.apply_on(f.active, &SHARED_LIGHT, 1);
        }
    }),
    ..PIECE
};
static FORMSHIFT_UNISON: Gear = BUFF;
static BOON_RESPONSE: Gear = BUFF;
static BOON_GLEANING: Gear = BUFF;
static BOON_S6: Gear = BUFF;

static THUNDERGLOW: Gear = Gear { name: "Hsin: Thunderglow", max_stacks: 10, ..BUFF };
static FLEETING_THUNDER: Gear = Gear { name: "Hsin: Fleeting Thunder", ..BUFF };
static TIDES_UNISON: Gear = Gear {
    name: "Inherent: Tides of Succession (Manifold Unison)",
    duration: Duration::Frames(60 * 8),
    stats: &[(BonusAtk, 50.0, ANY)],
    lost_on_swap: true,
    ..BUFF
};
// The stacks are a bitmask: one bit per team slot that has inflicted Electro Flare.
static TIDES_OF_SUCCESSION: Gear = Gear {
    name: "Inherent: Tides of Succession",
    shows: Shows::Bits(2),
    max_stacks: 1 + 2 + 4,
    apply: Some(|f, row| row.add(DmgBonus, 25.0 * f.stacks.count_ones().min(2) as f64, ELECTRO)),
    ..BUFF
};
// 30s is right: the kit text's 7s is wrong, so a re-sync must not put it back.
static THUNDEROUS_BOND: Gear = Gear {
    name: "Inherent: Tides of Succession (Electro Rover)",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 20.0, ELECTRO)],
    ..BUFF
};
const ELECTRO_ROVER: u32 = 1309;
static INHERENT_1: Gear = Gear {
    name: "Inherent: Tides of Succession",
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
static INHERENT_2: Gear = Gear {
    name: "Inherent: Gleaning Simple Joys",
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
            if inflicted > 0 && !f.holds(f.active, &HSIN_RESONATOR.gear) {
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
static S1: Gear = Gear {
    name: "Hsin S1: A Boat to Cross the Rising Tide",
    apply: Some(|f, row| {
        if f.runs_any(&[&MANIFOLD_ANSWERING, &MANIFOLD_ILLUMINING]) {
            row.add(UniqueAmp1, 15.0 + 10.0 * boons(f), ANY);
        }
    }),
    ..PIECE
};
static S2: Gear = Gear {
    name: "Hsin S2: To Wake Is to Wonder What I Am",
    on_start: Some(|f| f.set_forte(1, 10000.0)),
    stats: &[(MulMv, 60.0, ANY)],
    when: Trigger::Action(&[&REALM_WANDERER, &REALM_PROTECTOR, &BEHOLDING_ALL_HORIZONS, &STILLING_ALL_HORIZONS]),
    ..PIECE
};
static S3: Gear = Gear {
    name: "Hsin S3: A Dream of Return Among the Hills",
    apply: Some(|f, row| {
        if f.runs(&PILLARS_ACROSS_HEAVEN) {
            row.add(MulMv, 70.0, ANY);
            if f.is_held(&MODE_UNISON) {
                row.add(CritDmg, 20.0 + 15.0 * boons(f), ANY);
            }
        }
    }),
    ..PIECE
};
static S4: Gear = Gear {
    name: "Hsin S4: A River of Lanterns, a River of Wishes",
    every_hit: Some(|f| {
        let flared = [&FLARE, &RAGE].iter().any(|g| f.applied_by(g, f.active) > 0);
        if flared || [&UNISON, &UNISON_RESPONSE].iter().any(|g| f.holds(f.active, g)) {
            f.apply_on(f.team(), &RIVER_OF_LANTERNS, 1);
        }
    }),
    ..PIECE
};
static RIVER_OF_LANTERNS: Gear = Gear {
    name: "Hsin S4: A River of Lanterns, a River of Wishes",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 20.0, ANY)],
    ..BUFF
};
static S5: Gear = Gear { name: "Hsin S5: Forms Turn as the Heart Wills", ..PIECE };
static S6: Gear = Gear {
    name: "Hsin S6: The Moon Owes Its Light to the Living",
    every_hit: Some(|f| {
        if f.is_held(&MODE_UNISON) && f.holds(f.active, &UNISON_RESPONSE) {
            grant_boon(f, &BOON_S6);
        }
    }),
    pays: &[
        Pay { stats: &[(DamageReduce, -40.0, SKILL), (DefIgnore, 20.0, SKILL)], ..PAY },
        Pay {
            when: Trigger::Held(&MODE_FLARE),
            stats: &[(CritRate, 80.0, ELECTRO_FLARE), (CritDmg, 230.0, ELECTRO_FLARE)],
            ..PAY
        },
    ],
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Hsin: Talents", stats: &[(CritRate, 8.0, ANY), (BonusAtk, 11.9999997, ANY)], ..PIECE };
pub static HSIN_RESONATOR: Resonator = Resonator {
    id: 1311,
    name: "Hsin",
    element: ELECTRO,
    weapon: WeaponType::Rectifier,
    body: Body::FemaleXL,
    tier: Rarity::Limited,
    stats: &[(BaseHp, 10300.0, ANY), (BaseAtk, 462.5, ANY), (BaseDef, 1112.2202, ANY)],
    gear: Gear {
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
                f.add_gain(&Gain { forte: [-hit.gives[2], 0.0, 0.0], ..GAIN });
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [10000.0, 30000.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &BA4,
        &HA,
        &MA,
        &MA_SWAP_IN,
        &REIGN_AT_EASE,
        &REIGN_AT_EASE_PLUNGE,
        &DC,
        &SKILL_PRESS,
        &REALM_WANDERER,
        &REALM_PROTECTOR,
        &IBA1,
        &IBA1_SWAP_IN,
        &IBA2,
        &IBA3,
        &ILLUMINING_HEAVY,
        &UPWARD_CUT,
        &ILLUMINING_PLUNGE,
        &ILLUMINING_COUNTER,
        &ILLUMINING_SKILL,
        &PILLARS_ALIGNED,
        &FBA1,
        &FBA1_SWAP_IN,
        &FBA2,
        &FBA3,
        &FBA4,
        &PILLARS_COUNTER,
        &BEHOLDING_ALL_HORIZONS,
        &STILLING_ALL_HORIZONS,
        &FORMSHIFT,
        &PILLARS_ACROSS_HEAVEN,
        &UNISON_ANSWERING_INTRO,
        &MANIFOLD_ANSWERING,
        &MANIFOLD_ANSWERING_INTENT,
        &UNISON_ILLUMINING_INTRO,
        &MANIFOLD_ILLUMINING,
        &MANIFOLD_ILLUMINING_INTENT,
        &FLARE_ANSWERING_INTRO,
        &FLARE_ILLUMINING_INTRO,
        &LANTERNS,
        &LANTERNS_UNISON,
    ],
    ..RESONATOR
};

const SUHSIN_ENERGY: &[(Kind, f64)] = &[(Kind::Energy, 19.0)];
static SUHSIN_HSIN: Action = Action {
    label: "Reminiscence: Suhsin (Hsin)",
    mainslot: Some(&SUHSIN_MAINSLOT.gear),
    cooldown: Some(60 * 20),
    input_priority: Some(1),
    holds: &[&HSIN_RESONATOR.gear],
    element: ELECTRO,
    scaling: Scaling::Atk,
    bullets: &[
        blow(54, 0, 1368.0, SUHSIN_ENERGY),
        blow(58, 0, 1368.0, SUHSIN_ENERGY),
        blow(64, 0, 1368.0, SUHSIN_ENERGY),
        blow(68, 0, 1368.0, SUHSIN_ENERGY),
        blow(74, 0, 1368.0, SUHSIN_ENERGY),
        blow(98, 0, 23256.0, &[(Kind::Energy, 323.0)]),
    ],
    ..SUMMON
};

const WEAPONS: &[&[Weapon]] =
    &[&BLOOMING_JADEHAVEN, &COSMIC_RIPPLES, &STRINGMASTER, &LETHEAN_ELEGY, &FREEZE_FRAME, &AUGMENT];
const SETS: &[EchoSet] = &[five(&SUHSIN_MAINSLOT, &SWORN_VIGIL)];
const MAINSTATS: fn() -> Vec<Vec<Main>> =
    || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Electro3, Main::ATK1]);
const SUBSTATS: fn() -> Spread =
    || substats([Sub::CritDmg, Sub::CritRate, Sub::Skill, Sub::AtkPct, Sub::FlatAtk, Sub::Basic]);
const SEQUENCES: &[G] = &[&S1, &S2, &S3, &S4, &S5, &S6];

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
    sequences: SEQUENCES,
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
    sequences: SEQUENCES,
    mode: Some(&MODE_UNISON),
    ..LOADOUT
};
