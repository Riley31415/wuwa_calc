use crate::buffs;
use crate::buffs::B1311;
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

presses!(
    1311,
    form(BP_Input_XinyuehuShen): ILLUMINING_FORM,
    tag(1748929007): own,
    tag(-773681040): Need::Least(Forte1, 10000.0),
    tag(-336508915): MECHANISM_DOMINION,
    tag(-751161556): Need::Least(Forte2, 30000.0),
    tag(-768110633): own,
    tag(-94398580): own,
    tag(918479507): own,
    above(1000): never,
    tag(-1656597578): own,
    tag(1140274167): MODE_UNISON,
);
pieces!(1311);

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
            &ILLUMINING_FORM1,
            &ILLUMINING_FORM2,
            &ILLUMINING_FORM3,
            &HEARTLOCK_COLLAPSE,
            &ILLUMINING_FORM_HA,
            &UPWARD_CUT_ILLUMINING_FORM_13112012,
            &ILLUMINING_FORM_PLUNGE_13112011,
            &ILLUMINING_FORM_DC,
            &ILLUMINING_FORM_SKILL,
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
        f.apply_on(f.enemy(), &FLARE, 1);
    }
});
const FLARE_5: Option<Hook> = Some(|f| {
    if f.is_held(&MODE_FLARE) {
        f.apply_on(f.enemy(), &FLARE, 5);
    }
});

static REIGN_AT_EASE_PLUNGE: Action = Action { name: named("Answering Form Plunge"), ..presses::REIGN_AT_EASE_PLUNGE };
static REIGN_AT_EASE_HA_PLUNGE: Action = Action {
    name: named("Answering Form: Reign at Ease Plunge"),
    ..presses::REIGN_AT_EASE_PLUNGE_AFTER_ANSWERING_FORM_REIGN_AT_EASE
};
// The generated way names the Intro's form alone, which its base then does not lead into.
static BA3_WITH_MODE_UNISON: Action =
    Action { after: &[&ANSWERING_FORM_INTRO, &MANIFOLD_ANSWERING], ..presses::BA3_WITH_MODE_UNISON };
static ANSWERING_FORM_SKILL: Action = Action {
    bullets: &[Bullet { at: At::Hit(-1), on_hit: Some(|f| detonate_heart(f, &ANSWERING_THUNDER)), ..BULLET }],
    effect: Effect { at_cast: &[Change { gives: &[own(&SKILL_RUNS)], ..CHANGE }], ..BUFF },
    ..presses::ANSWERING_FORM_SKILL
};
static SKILL_RUNS: Effect = Effect {
    rows: rows(&[tag(1789841994)]),
    duration: WHILE_IT_PLAYS,
    lost_at_cast: Trigger::Not(&Trigger::Action(&[&ANSWERING_FORM_SKILL])),
    ..BUFF
};

const UNLOCKS_FORMSHIFT: Effect =
    Effect { at_cast: &[Change { gives: &[own(&FORMSHIFT_UNLOCKED)], ..CHANGE }], ..BUFF };
static PROTECTOR_SPENT: Effect = Effect {
    name: "Hsin: Realm Protector Cooldown",
    rows: rows(&[buff(1311400007)]),
    duration: B1311.lasts(1311400007),
    ..BUFF
};
static REALM_WANDERER: Action =
    Action { casts: &[(Forte1, -10000.0)], effect: UNLOCKS_FORMSHIFT, ..presses::REALM_WANDERER };
static REALM_PROTECTOR: Action = Action {
    lacks: &[&ILLUMINING_FORM, &PROTECTOR_SPENT],
    bullets: &[Bullet { at: At::Hit(1), on_hit: FLARE_1, ..BULLET }],
    casts: &[(Forte1, -10000.0)],
    effect: Effect {
        at_cast: &[Change { gives: &[own(&FORMSHIFT_UNLOCKED), own(&PROTECTOR_SPENT)], ..CHANGE }],
        ..BUFF
    },
    ..presses::REALM_WANDERER_WITHOUT_ILLUMINING_FORM
};

const COLLAPSE_HEARTLOCK: &[Change] =
    &[Change { when: Trigger::Held(&HEARTLOCK), takes: &[own(&HEARTLOCK)], plays: &[&HEARTLOCK_COLLAPSE], ..CHANGE }];
const COLLAPSES: Bullet = Bullet { at: At::Hit(1), at_hit: COLLAPSE_HEARTLOCK, ..BULLET };
static ILLUMINING_FORM1: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&HEARTLOCK)], ..CHANGE }], ..BUFF },
    ..presses::ILLUMINING_FORM1
};
const IBA2_BULLET: Play = play(M1311, "bullet 1311200205").later(18);
const IBA2: Play = play(M1311, "13112002 AM_Attack02");
const IBA2_HIT: Bullet = Bullet { gives: &[(Forte2, 1583.0)], ..BULLET };
static ILLUMINING_FORM2: Action = Action {
    cast: Cast::Basic,
    input: Input::Basic,
    plays: &[IBA2_BULLET, IBA2],
    cast_priority: 2,
    bullets: &[
        Bullet { at: At::Hit(1), at_hit: COLLAPSE_HEARTLOCK, ..IBA2_HIT },
        Bullet { at: At::Hit(2), ..IBA2_HIT },
    ],
    ..presses::ILLUMINING_FORM2
};
static ILLUMINING_FORM_HA: Action = Action { bullets: &[COLLAPSES], ..presses::ILLUMINING_FORM_HA };
static ILLUMINING_FORM_DC: Action = Action { bullets: &[COLLAPSES], ..presses::ILLUMINING_FORM_DC };
static ILLUMINING_FORM_SKILL: Action = Action {
    bullets: &[
        COLLAPSES,
        Bullet { at: At::Hit(5), on_hit: Some(|f| detonate_heart(f, &ILLUMINING_THUNDER)), ..BULLET },
    ],
    ..presses::ILLUMINING_FORM_SKILL
};
const HEARTLOCK_HIT: Bullet = Bullet { gives: &[(Forte2, 952.0)], ..BULLET };
static HEARTLOCK_COLLAPSE: Action = Action {
    name: named("Basic - Illumining Form: Modular Heartlock"),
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
    name: named("Skill - Illumining Form: Heart of Thunder"),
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
    name: named("Skill - Answering Form: Heart of Thunder"),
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
            f.apply_on(f.enemy(), &FLARE, 1);
            f.remove(&PILLAR_CHARGES, 1);
        }
    }),
    ..BULLET
};
static PILLARS_ALIGNED_SKILL: Action = Action {
    lacks: &[&MECHANISM_DOMINION],
    casts: &[(Concerto, 2000.0)],
    bullets: &[Bullet { at: At::Hit(1), on_hit: FLARE_5, ..BULLET }],
    effect: Effect { at_cast: &[Change { gives: &[own(&MECHANISM_DOMINION)], ..CHANGE }], ..BUFF },
    ..presses::PILLARS_ALIGNED_SKILL
};
static PILLARS_ALIGNED1: Action = Action { bullets: &[PILLAR_FLARE], ..presses::PILLARS_ALIGNED1 };
static PILLARS_ALIGNED2: Action = Action { bullets: &[PILLAR_FLARE], ..presses::PILLARS_ALIGNED2 };
static PILLARS_ALIGNED3: Action = Action { bullets: &[PILLAR_FLARE], ..presses::PILLARS_ALIGNED3 };
static PILLARS_ALIGNED4: Action =
    Action { bullets: &[PILLAR_FLARE, Bullet { at: At::Hit(8), ..PILLAR_FLARE }], ..presses::PILLARS_ALIGNED4 };
static PILLARS_ALIGNED_DC: Action = Action { bullets: &[PILLAR_FLARE], ..presses::PILLARS_ALIGNED_DC };

const LEAVES_DOMINION: Effect = Effect {
    at_cast: &[Change { takes: &[own(&MECHANISM_DOMINION)], gives: &[own(&PILLARS_UNLOCKED)], ..CHANGE }],
    ..BUFF
};
static BEHOLDING_ALL_HORIZONS: Action = Action {
    needs: &[Need::Most(Forte2, 0.0)],
    empties: &[Forte2],
    casts: &[(Concerto, 2000.0)],
    effect: LEAVES_DOMINION,
    ..presses::BEHOLDING_ALL_HORIZONS
};
static STILLING_SPENT: Effect = Effect {
    name: "Hsin: Stilling All Horizons Cooldown",
    rows: rows(&[buff(1311400008)]),
    duration: B1311.lasts(1311400008),
    ..BUFF
};
static STILLING_ALL_HORIZONS: Action = Action {
    lacks: &[&STILLING_SPENT],
    bullets: &[Bullet { at: At::Hit(5), on_hit: FLARE_5, ..BULLET }],
    needs: &[Need::Most(Forte2, 0.0)],
    empties: &[Forte2],
    casts: &[(Concerto, 2000.0)],
    effect: Effect {
        at_cast: &[Change {
            takes: &[own(&MECHANISM_DOMINION)],
            gives: &[own(&PILLARS_UNLOCKED), own(&STILLING_SPENT)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..presses::BEHOLDING_ALL_HORIZONS_WITH_ILLUMINING_FORM
};

const TO_ILLUMINING: Effect =
    Effect { at_cast: &[Change { takes: &[own(&ANSWERING_FORM)], gives: &[own(&ILLUMINING_FORM)], ..CHANGE }], ..BUFF };
const TO_ANSWERING: Effect =
    Effect { at_cast: &[Change { takes: &[own(&ILLUMINING_FORM)], gives: &[own(&ANSWERING_FORM)], ..CHANGE }], ..BUFF };
static INVOKED_FORM_ILLUMINING: Action = Action {
    name: named("Invoked Form: Illumining"),
    effect: TO_ILLUMINING,
    form_of: Some(&UPWARD_CUT_ILLUMINING_FORM_13112012),
    ..presses::UPWARD_CUT_ILLUMINING_FORM
};
static INVOKED_FORM_ILLUMINING_PLUNGE: Action = Action {
    name: named("Invoked Form: Illumining Plunge"),
    effect: TO_ILLUMINING,
    form_of: Some(&ILLUMINING_FORM_PLUNGE_13112011),
    ..presses::ILLUMINING_FORM_PLUNGE
};
static INVOKED_FORM_ANSWERING: Action = Action {
    name: named("Invoked Form: Answering"),
    effect: TO_ANSWERING,
    form_of: Some(&BA2),
    ..presses::BA2_13112402
};
static INVOKED_FORM_ANSWERING_PLUNGE: Action = Action {
    name: named("Invoked Form: Answering Plunge"),
    effect: TO_ANSWERING,
    form_of: Some(&REIGN_AT_EASE_PLUNGE),
    ..presses::REIGN_AT_EASE_PLUNGE_13112403
};
static FORMSHIFT: Action = Action {
    name: named("Formshift"),
    element: ELECTRO,
    scaling: Scaling::Atk,
    kind: LIBERATION,
    bullets: &[Bullet {
        at: At::Frame(206),
        mv: Some(0.0),
        // The target is filled to its cap first, so all 5 overflow into Electro Rage.
        on_hit: Some(|f| {
            if !f.is_held(&MODE_FLARE) {
                return;
            }
            fill_flare(f, f.enemy_max(&FLARE));
            f.apply_on(f.enemy(), &FLARE, 5);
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
    ..presses::NEXUS_ALIGHT
};
fn fill_flare(f: &mut Fight, to: i32) {
    let room = to - f.enemy_stacks(&FLARE);
    if room > 0 {
        f.apply_on(f.enemy(), &FLARE, room);
    }
}
static PILLARS_ACROSS_HEAVEN: Action = Action {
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
    ..presses::PILLARS_ACROSS_HEAVEN
};
static PILLARS_FLARE: Action = Action {
    name: named("Liberation - Pillars Across Heaven: Electro Flare"),
    effect: Effect { stats: &[(MulMv, 1400.0, ANY)], ..BUFF },
    ..FLARE_HIT
};
static SOARING_PILLAR: Action = Action {
    name: named("Liberation - Soaring Pillar"),
    node: Node::Liberation,
    field: true,
    plays: &[play(M1311, "13112404").apart()],
    ..ACTION
};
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
static ANSWERING_FORM_INTRO: Action =
    Action { plays: &[play(M1311, "13111302 AM_SkillQTE 8b3e624b")], lacks: &[&ILLUMINING_FORM], ..UNISON_INTRO_CAST };
static SOURCE_INTENT: Effect = Effect { name: "Hsin: Source Intent", rows: rows(&[buff(1311400200)]), ..BUFF };
fn answer_unison(f: &mut Fight) {
    respond_to_unison(f);
    if UNISON_RESPONDED.met(f) {
        f.apply(&SOURCE_INTENT, 1);
    } else {
        f.revoke(&SOURCE_INTENT);
    }
}
const ANSWERING_FORM_MANIFOLD_UNISON_DEF: Action = Action {
    plays: &[play(M1311, "13111302 AM_SkillQTE fc2ce244")],
    input_priority: 1,
    holds: &[&MODE_UNISON, &UNISON_INTRO],
    lacks: &[&ILLUMINING_FORM],
    effect: Effect { on_cast: Some(answer_unison), ..BUFF },
    ..UNISON_INTRO_CAST
};
static MANIFOLD_ANSWERING: Action = ANSWERING_FORM_MANIFOLD_UNISON_DEF;
static MANIFOLD_ANSWERING_INTENT: Action = Action {
    holds: &[&MODE_UNISON, &SOURCE_INTENT],
    form_of: Some(&MANIFOLD_ANSWERING),
    ..ANSWERING_FORM_MANIFOLD_UNISON_DEF
};
const ENTER_DOMINION: &[Change] = &[Change { gives: &[own(&MECHANISM_DOMINION)], ..CHANGE }];
static ILLUMINING_FORM_INTRO: Action = Action {
    plays: &[play(M1311, "13111302 AM_SkillQTE_Ex_Child")],
    holds: &[&MODE_UNISON, &ILLUMINING_FORM],
    casts: &[(Forte1, 0.0)],
    effect: Effect { at_cast: ENTER_DOMINION, ..BUFF },
    ..UNISON_INTRO_CAST
};
const ILLUMINING_FORM_MANIFOLD_UNISON_DEF: Action = Action {
    plays: &[play(M1311, "13111302 AM_SkillQTE_Ex_Child fc2ce244")],
    input_priority: 1,
    holds: &[&MODE_UNISON, &ILLUMINING_FORM, &UNISON_INTRO],
    casts: &[(Forte1, 0.0)],
    effect: Effect { on_cast: Some(answer_unison), at_cast: ENTER_DOMINION, ..BUFF },
    ..UNISON_INTRO_CAST
};
static MANIFOLD_ILLUMINING: Action = ILLUMINING_FORM_MANIFOLD_UNISON_DEF;
static MANIFOLD_ILLUMINING_INTENT: Action = Action {
    holds: &[&MODE_UNISON, &ILLUMINING_FORM, &SOURCE_INTENT],
    form_of: Some(&MANIFOLD_ILLUMINING),
    ..ILLUMINING_FORM_MANIFOLD_UNISON_DEF
};
const FLARE_INTRO: Action = Action { bullets: &[Bullet { at: At::Hit(1), on_hit: FLARE_1, ..BULLET }], ..ACTION };
static ANSWERING_FORM_INTRO_FLARE: Action = Action {
    name: noted("Flare"),
    plays: &[play(M1311, "13111301 AM_Attack03_Child_QTE")],
    lacks: &[&MODE_UNISON, &ILLUMINING_FORM],
    ..FLARE_INTRO
};
static ILLUMINING_FORM_INTRO_FLARE: Action = Action {
    name: noted("Flare"),
    plays: &[play(M1311, "13111301 AM_Attack03_QTE_Tag2")],
    holds: &[&ILLUMINING_FORM],
    lacks: &[&MODE_UNISON],
    casts: &[(Forte1, 0.0)],
    ..FLARE_INTRO
};

const LANTERNS_DEF: Action = Action {
    name: named("Herself a Thousand Lanterns"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    effect: Effect {
        at_cast: &[
            Change { at: HANDOFF, plays: &[&LANTERNS_HITS], ..CHANGE },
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
static LANTERNS_HITS: Action =
    Action { name: named("Herself a Thousand Lanterns"), plays: &[play(M1311, "bullet 1311291301").apart()], ..ACTION };
static LANTERNS_UNISON: Action = Action {
    name: named("Herself a Thousand Lanterns").note("Unison"),
    form_of: Some(&LANTERNS),
    casts: &[(Concerto, 0.0)],
    holds: &[&UNISON],
    input_priority: 1,
    ..LANTERNS_DEF
};
static NIGHTGLOW: Effect = Effect { name: "Hsin: Nightglow", rows: rows(&[buff(1311400010)]), ..BUFF };
static OUTRO_FLARE: Effect = Effect {
    name: "Hsin: Outro (flare)",
    when: Trigger::Not(&Trigger::Held(&HSIN_RESONATOR.effect)),
    ..B1311.buff(2002205302)
};
static SHARED_LIGHT: Effect = Effect { name: "Hsin: Shared Light", rows: rows(&[buff(1311400205)]), ..BUFF };
static OUTRO_UNISON: Effect = Effect { name: "Hsin: Outro (unison)", ..B1311.buff(2002205303) };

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
            f.apply_on(f.enemy(), &FLARE, 1);
        }
        if f.team_stacks(&THUNDERGLOW) < 10 {
            return;
        }
        f.apply_on(f.enemy(), &FLEETING_THUNDER, 1);
        // This top-up is no Flare she inflicts, so none may bank as Rage.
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
            row.pay(&[B1311.line(1311600136)], 1.0);
            row.pay(&[B1311.line(1311600137)], boons(f));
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
static S5: Effect = pieces::S5;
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
        Pay { when: Trigger::Held(&MODE_FLARE), stats: B1311.stats(1311600632), ..PAY },
    ],
    ..PIECE
};

static AIR_DASH: Action = Action { input_priority: 0, plays: &[play(M1311, "13112904 AM_Move_B_Air")], ..AIR };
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
                &REIGN_AT_EASE_PLUNGE,
                &REIGN_AT_EASE_HA,
                &REIGN_AT_EASE_HA_PLUNGE,
                &DC,
                &ANSWERING_FORM_SKILL,
                &ANSWERING_FORM_INTRO,
                &MANIFOLD_ANSWERING,
                &ANSWERING_FORM_INTRO_FLARE,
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
    by_table: true,
    ..resonator!(1311, "Hsin")
};

const SUHSIN_ENERGY: &[(Kind, f64)] = &[(Energy, 19.0)];
static SUHSIN_HSIN: Loaded<Action> = Loaded::new(|| {
    keep(Action {
        name: named("Reminiscence: Suhsin").note("Hsin"),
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
    rotation![
        PILLARS_ALIGNED1,
        PILLARS_ALIGNED2.commit(0),
        DODGE,
        PILLARS_ALIGNED1,
        PILLARS_ALIGNED2,
        PILLARS_ALIGNED3.hit(1)
    ]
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
            rotation![
                REALM_PROTECTOR.wait_for(gone(&PROTECTOR_SPENT)),
                SUHSIN_HSIN,
                FORMSHIFT,
                ILLUMINING_FORM1,
                ILLUMINING_FORM_SKILL
            ],
            // rotation![ILLUMINING_FORM1, ILLUMINING_FORM2, ILLUMINING_FORM3.insta(), ILLUMINING_FORM_SKILL.hold_cancel()],
            rotation![PILLARS_ALIGNED_SKILL],
            // rotation![PILLARS_ALIGNED1, PILLARS_ALIGNED2, PILLARS_ALIGNED3, PILLARS_ALIGNED4.hold_cancel(), STILLING_ALL_HORIZONS],
            // rotation![PILLARS_ALIGNED1, PILLARS_ALIGNED2.dash_cancel(), PILLARS_ALIGNED1, PILLARS_ALIGNED2.dash_cancel(), PILLARS_ALIGNED1.hold_cancel(), STILLING_ALL_HORIZONS],
            pillars_finish(),
            rotation![
                STILLING_ALL_HORIZONS.wait_for(gone(&STILLING_SPENT)),
                PILLARS_ACROSS_HEAVEN,
                BA1.insta(),
                LANTERNS
            ],
        ]
        .concat();
        let looped = [rotation![ANSWERING_FORM_INTRO_FLARE, BA4], visit.clone()].concat();
        vec![if sequence < 2 {
            looped
        } else {
            [rotation![ANSWERING_FORM_INTRO_FLARE.first_intro()], visit, looped].concat()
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
        let formshift = rotation![
            REALM_PROTECTOR.wait_for(gone(&PROTECTOR_SPENT)),
            FORMSHIFT,
            ILLUMINING_FORM1,
            ILLUMINING_FORM_SKILL.insta(),
            LANTERNS_UNISON
        ];
        let looped = [
            rotation![
                ANSWERING_FORM_INTRO.previsit(),
                MANIFOLD_ANSWERING.previsit(),
                MANIFOLD_ANSWERING_INTENT.previsit(),
                BA3,
                BA4,
            ],
            formshift.clone(),
            rotation![MANIFOLD_ILLUMINING, MANIFOLD_ILLUMINING_INTENT],
            pillars_finish(),
            rotation![
                SUHSIN_HSIN,
                STILLING_ALL_HORIZONS.wait_for(gone(&STILLING_SPENT)),
                PILLARS_ACROSS_HEAVEN,
                ANSWERING_FORM_SKILL.insta(),
                LANTERNS
            ],
        ]
        .concat();
        let opener = rotation![
            ANSWERING_FORM_INTRO.first_previsit(),
            MANIFOLD_ANSWERING.first_previsit(),
            MANIFOLD_ANSWERING_INTENT.first_previsit(),
        ];
        vec![if sequence < 2 { looped } else { [opener, formshift, looped].concat() }]
    },
    mode: Some(&MODE_UNISON),
    ..LOADOUT
};
