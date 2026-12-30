use crate::buffs::B1312;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::{SOULFRAYER, SOULFRAYER_MAINSLOT, SUHSIN, SUHSIN_MAINSLOT, SWORN_VIGIL};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::shared::{answer_field, answering};
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{RED_SPRING, UNSPOKEN_RUE};

static DEEP_MIND: Effect = Effect { name: "Suoming: Deep Mind", rows: rows(&[buff(1312000001)]), ..BUFF };
static AWAKENED_MIND: Effect = Effect { name: "Suoming: Awakened Mind", rows: rows(&[buff(1312900001)]), ..BUFF };

const FURLED: Action = Action { holds: &[&AWAKENED_MIND], ..ACTION };
static BA1: Action =
    Action { plays: &[play(M1312, "1312001 AM_Attack01")], cast_position: Grounded, lacks: &[&DEEP_MIND], ..FURLED };
static BA1_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&AWAKENED_MIND], lacks: &[&DEEP_MIND], ..on_input(&BA1, Input::SwapIn) };
static BA2: Action =
    Action { plays: &[play(M1312, "1312002 AM_Attack02")], input_priority: 1, after: &[&BA1, &RIFT_CLEAVER], ..FURLED };
static BA3: Action = Action {
    plays: &[play(M1312, "1312003 AM_Attack03")],
    input_priority: 1,
    after: &[&BA2, &DC, &CRIMSON_GLEAM],
    ..FURLED
};
static PLUNGE: Action = Action {
    plays: &[play(M1312, "1312007 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    ..ACTION
};
static PLUNGE_SWAP_IN: Action = Action { cast_position: Midair, ..on_input(&PLUNGE, Input::SwapIn) };
static DC: Action = Action { plays: &[play(M1312, "1312004 AM_Attack02")], ..FURLED };

static RIFT_CLEAVER: Action = Action {
    plays: &[play(M1312, "1312005 AM_Skill_02")],
    effect: Effect {
        on_cast: Some(|f| {
            if !f.is_held(&UNISON) {
                return;
            }
            f.gain(&[(Concerto, -2000.0)]);
            f.set_forte(1, 0.0);
            f.revoke(&UNISON);
            if f.is_held(&BOON_RESPONSE) {
                take_boon(f);
            }
            f.revoke(&BOON_RESPONSE);
            if !f.is_held(&ALIGNED_SEALS) {
                f.apply(&SEAL_MASTER, 1);
            }
        }),
        ..BUFF
    },
    cast_position: Grounded,
    ..ACTION
};
static CRIMSON_GLEAM: Action =
    Action { input: Input::Auto, plays: &[play(M1312, "1312053 AM_AttackGP")], after: &[&RIFT_CLEAVER], ..ACTION };

const UNFURLED: Action = Action { input_priority: 1, holds: &[&DEEP_MIND], ..ACTION };
static UNFURLED_CANOPY1: Action =
    Action { plays: &[play(M1312, "1312011 AM_Attack_II_01")], cast_position: Grounded, input_priority: 0, ..UNFURLED };
static UNFURLED_CANOPY1_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&DEEP_MIND], ..on_input(&UNFURLED_CANOPY1, Input::SwapIn) };
static UNFURLED_CANOPY2: Action =
    Action { plays: &[play(M1312, "1312012 AM_Attack_II_02")], after: &[&UNFURLED_CANOPY1], ..UNFURLED };
static UNFURLED_CANOPY3: Action = Action {
    plays: &[play(M1312, "1312013 AM_Attack_II_03")],
    after: &[&UNFURLED_CANOPY2, &RIFT_CLEAVER, &UNFURLED_CANOPY_DC],
    ..UNFURLED
};
static UNFURLED_CANOPY4: Action = Action {
    plays: &[play(M1312, "1312014 AM_Attack_II_04")],
    after: &[&UNFURLED_CANOPY3, &CRIMSON_GLEAM],
    ..UNFURLED
};
static WHIRLING_THUNDER1: Action = Action {
    plays: &[play(M1312, "1312021 AM_Attack_III_01")],
    after: &[&UNFURLED_CANOPY2, &UNFURLED_CANOPY_DC],
    ..UNFURLED
};
static WHIRLING_THUNDER2: Action = Action {
    input: Input::BasicHold,
    plays: &[play(M1312, "1312022 AM_Attack_III_02")],
    after: &[&WHIRLING_THUNDER1, &INTRO_THUNDER_RENDING, &INTRO_WHIRLING_THUNDER],
    ..UNFURLED
};
static WHIRLING_THUNDER2_TAP: Action = Action {
    input_priority: 1,
    after: &[&WHIRLING_THUNDER1, &INTRO_THUNDER_RENDING, &INTRO_WHIRLING_THUNDER],
    holds: &[&DEEP_MIND],
    ..on_input(&WHIRLING_THUNDER2, Input::Basic)
};
static UNFURLED_CANOPY_DC: Action =
    Action { plays: &[play(M1312, "1312015 AM_Attack_II_02")], input_priority: 0, ..UNFURLED };
const SEAL_MASTER_STAGES: Trigger = Trigger::Action(&[
    &UNFURLED_CANOPY1,
    &UNFURLED_CANOPY2,
    &UNFURLED_CANOPY3,
    &UNFURLED_CANOPY4,
    &WHIRLING_THUNDER1,
    &WHIRLING_THUNDER2,
]);

static MIASMA_LOCK: Action = Action {
    plays: &[play(M1312, "1312050 AM_Burst01")],
    holds: &[&DEEP_MIND],
    effect: Effect { at_cast: &[Change { gives: &[own(&UNISON)], ..CHANGE }], ..BUFF },
    ..ACTION
};
// Not COORDINATED: the game data does not mark it as coordinated damage.
static THUNDER_CREST: Action = Action {
    name: named("Liberation - Blight Rain, Miasmic Thunder"),
    node: Node::Liberation,
    plays: &[play(M1312, "1312073").apart()],
    field: true,
    ..ACTION
};
static BLIGHT_RAIN: Effect = Effect {
    name: "Suoming: Blight Rain, Miasmic Thunder",
    rows: rows(&[buff(1312006011)]),
    max_stacks: 6,
    duration: B1312.lasts(1312006011),
    every_hit: Some(|f| answer_field(f, &RAIN_ANSWERS, &[&THUNDER_CREST])),
    lost_with_it: &[&RAIN_ANSWERS],
    ..BUFF
};
static RAIN_ANSWERS: Effect = Effect {
    rows: rows(&[buff(1312006013)]),
    ..answering(B1312, 1312006013, &SUOMING_RESONATOR, &THUNDER_CREST, |f| f.remove_on(f.team(), &BLIGHT_RAIN, 1))
};

fn enter_deep_mind(f: &mut Fight) {
    f.apply(&DEEP_MIND, 1);
    f.revoke(&AWAKENED_MIND);
    f.reset_cooldown(&RIFT_CLEAVER, i32::MAX / 2);
}
const FLASH_RIFT_DEF: Action = Action {
    plays: &[play(M1312, "1312040 AM_Skill_01_QTE")],
    casts: &[(Concerto, 1000.0), (Forte1, 0.0)],
    empties: &[Forte1],
    lacks: &[&DEEP_MIND],
    end_position: Grounded,
    ..ACTION
};
static INTRO_FLASH_RIFT: Action =
    Action { effect: Effect { on_cast: Some(enter_deep_mind), ..BUFF }, ..FLASH_RIFT_DEF };
static INTRO_SEALED_DELUSION: Action = Action {
    name: named("Furled Canopy: Sealed Delusion").note("Unison"),
    input_priority: 1,
    holds: &[&UNISON_INTRO],
    effect: Effect {
        on_cast: Some(|f| {
            respond_to_unison(f);
            enter_deep_mind(f);
        }),
        ..BUFF
    },
    ..FLASH_RIFT_DEF
};
const THUNDER_RENDING_DEF: Action =
    Action { plays: &[play(M1312, "1312040 AM_Attack_III_01_QTE")], casts: &[(Concerto, 1000.0)], ..ACTION };
static INTRO_THUNDER_RENDING: Action = Action { holds: &[&DEEP_MIND], ..THUNDER_RENDING_DEF };
static INTRO_WHIRLING_THUNDER: Action = Action {
    name: named("Unfurled Canopy: Whirling Thunder").note("Unison"),
    input_priority: 1,
    holds: &[&DEEP_MIND, &UNISON_INTRO],
    effect: Effect { on_cast: Some(respond_to_unison), ..BUFF },
    ..THUNDER_RENDING_DEF
};
const INTROS: Trigger =
    Trigger::Action(&[&INTRO_FLASH_RIFT, &INTRO_THUNDER_RENDING, &INTRO_SEALED_DELUSION, &INTRO_WHIRLING_THUNDER]);

const FULL_FORTE: Action =
    Action { node: Node::Forte, input_priority: 1, needs: &[Need::Least(Forte1, 800.0)], ..ACTION };
static SEALED_DELUSION: Action = Action {
    plays: &[play(M1312, "1312010 AM_Skill_01")],
    holds: &[&AWAKENED_MIND],
    effect: Effect { on_cast: Some(enter_deep_mind), ..BUFF },
    cast_position: Grounded,
    ..FULL_FORTE
};
static UNFORSAKEN_MIND: Action = Action {
    plays: &[play(M1312, "1312030 AM_Skill_01_SP")],
    holds: &[&DEEP_MIND],
    cast_position: Grounded,
    ..FULL_FORTE
};
static ENGRAVED_HEART_HOLD: Action = Action {
    node: Node::Forte,
    in_window: true,
    plays: &[
        play(M1312, "1312031 AM_Attack_01_SP_Start"),
        play(M1312, "1312031 AM_Attack_01_SP_Loop_L"),
        play(M1312, "1312031 AM_Attack_01_SP_End"),
    ],
    input: Input::SkillHold,
    also: &[Input::Skill, Input::BasicHold, Input::Basic],
    input_priority: 2,
    after: &[&UNFORSAKEN_MIND],
    effect: Effect {
        at_cast: &[Change { takes: &[own(&DEEP_MIND)], ..CHANGE }],
        at_end: &[Change { gives: &[own(&AWAKENED_MIND)], ..CHANGE }],
        ..BUFF
    },
    ..ACTION
};

const OUTRO_DEF: Action = Action {
    name: named("Canopy Rumble"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect {
        at_cast: &[
            Change { gives: &[qte(&CANOPY_RUMBLE), qte(&CANOPY_RUMBLE_SKILL)], ..CHANGE },
            Change {
                when: Trigger::Held(&UNISON),
                takes: &[own(&SEAL_MASTER)],
                gives: &[own(&ALIGNED_SEALS), team(&BLIGHT_RAIN).n(6)],
                ..CHANGE
            },
            Change {
                when: Trigger::All(&[Trigger::Held(&ALIGNED_SEALS), Trigger::Held(&SEAL_LOCK)]),
                gives: &[qte(&ALIGNED_SEALS_HANDOFF)],
                ..CHANGE
            },
        ],
        ..BUFF
    },
    ..ACTION
};
static CANOPY_RUMBLE_CAST: Action = OUTRO_DEF;
static CANOPY_RUMBLE_UNISON: Action = Action {
    name: named("Canopy Rumble").note("Unison"),
    form_of: Some(&CANOPY_RUMBLE_CAST),
    casts: &[(Concerto, 0.0)],
    holds: &[&UNISON],
    input_priority: 1,
    ..OUTRO_DEF
};

static RAIN_SOAKED_COVENANT: Effect = Effect { name: "Suoming: Rain-Soaked Covenant", ..B1312.buff(1312010013) };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Rain-Soaked Covenant",
    rows: rows(&[buff(1312010011), buff(1312010012)]),
    at_cast: &[
        Change { when: INTROS, gives: &[own(&RAIN_SOAKED_COVENANT)], ..CHANGE },
        Change {
            when: Trigger::Action(&[&INTRO_SEALED_DELUSION, &INTRO_WHIRLING_THUNDER]),
            gains: &[(Concerto, 1000.0)],
            ..CHANGE
        },
    ],
    ..PIECE
};
static SEAL_MASTER: Effect = Effect {
    name: "Suoming: Seal Master",
    on_cast: Some(|f| {
        if SEAL_MASTER_STAGES.met(f) {
            f.gain(&[(Concerto, 500.0)]);
        }
        if f.runs(&UNFURLED_CANOPY4) {
            f.chain_as(UNFURLED_CANOPY1.press());
        }
    }),
    pays: &[Pay { when: SEAL_MASTER_STAGES, stats: &[(MulMv, 100.0, ANY), (OfftuneMult, 40.0, ANY)], ..PAY }],
    lost_at_cast: Trigger::Action(&[&MIASMA_LOCK]),
    ..B1312.buff(1312010033)
};

static ALIGNED_SEALS: Effect = Effect {
    name: "Suoming: Aligned Seals",
    rows: rows(&[buff(1312010022)]),
    duration: B1312.lasts(1312010022),
    ..BUFF
};
static SEAL_LOCK: Effect = Effect { rows: rows(&[buff(1312010027)]), duration: B1312.lasts(1312010027), ..BUFF };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Sunken Seal, Forged Lock",
    rows: rows(&[buff(1312010027)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&MIASMA_LOCK, &ENGRAVED_HEART_HOLD]),
        gives: &[own(&SEAL_LOCK)],
        ..CHANGE
    }],
    ..PIECE
};

static CANOPY_RUMBLE: Effect = Effect { name: "Suoming: Outro", ..B1312.buff(2002205402) };
static CANOPY_RUMBLE_SKILL: Effect =
    Effect { name: "Suoming: Outro (skill)", when: Trigger::Held(&UNISON_BOON), ..B1312.buff(2002205403) };
static ALIGNED_SEALS_HANDOFF: Effect = Effect {
    name: "Suoming: Outro (aligned)",
    apply: Some(|f, row| {
        let (stat, each, of) = const { B1312.line(1312010026) };
        row.add(stat, each * f.stacks_of(&UNISON_BOON).min(2) as f64, of);
    }),
    ..B1312.buff(1312010024)
};
static BOON_RESPONSE: Effect = Effect { rows: rows(&[buff(1312010001)]), ..BUFF };

static S1: Effect = Effect {
    name: "Suoming S1: Into the Blight Rain",
    rows: rows(&[sequence(1)]),
    stats: &[B1312.line(sequence(1))],
    when: INTROS,
    ..PIECE
};
static BREAKING_THUNDER_HANDOFF: Effect = Effect {
    name: "Suoming S2: Outro",
    apply: Some(|f, row| {
        let (stat, each, of) = const { B1312.line(1312010055) };
        row.add(stat, each * f.stacks_of(&UNISON_BOON).min(4) as f64, of);
    }),
    ..B1312.buff(1312010053)
};
static S2: Effect = Effect {
    name: "Suoming S2: Breaking Thunder, Slaying Evil",
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[qte(&BREAKING_THUNDER_HANDOFF)], ..CHANGE }],
    ..B1312.buff(1312010051).worn()
};
static LONE_CANOPY: Effect = Effect { name: "Suoming S3: Lone Canopy, Solitary Road", ..B1312.buff(1312010063) };
static S3: Effect = Effect {
    name: "Suoming S3: Lone Canopy, Solitary Road",
    rows: rows(&[buff(1312010061), buff(1312010062)]),
    on_cast: Some(|f| {
        if f.runs_any(&[&INTRO_FLASH_RIFT, &INTRO_THUNDER_RENDING]) {
            grant_boon(f, &BOON_RESPONSE);
        }
    }),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&LONE_CANOPY)], ..CHANGE }],
    ..PIECE
};
static S4: Effect = Effect { name: "Suoming S4: Covenant Borne Upon the Heart", ..B1312.buff(1312010104).worn() };
static S5: Effect = Effect {
    name: "Suoming S5: Seal Deep, Never Forgotten",
    rows: rows(&[sequence(5)]),
    stats: &[B1312.line(sequence(5))],
    when: Trigger::Action(&[&MIASMA_LOCK]),
    ..PIECE
};
static NINE_SHADOWS: Effect = Effect {
    name: "Suoming S6: Nine Shadows at Her Side",
    rows: rows(&[buff(1312010091), buff(1312010092)]),
    apply: Some(|f, row| row.add(UniqueAmp2, 1.5 * f.stacks_of(&UNISON_BOON) as f64, ANY)),
    ..BUFF
};
static S6: Effect = Effect {
    name: "Suoming S6: Nine Shadows at Her Side",
    rows: rows(&[sequence(6), buff(1312010090), buff(1312010093)]),
    at_start: &[Change { gives: &[team(&NINE_SHADOWS)], ..CHANGE }],
    pays: &[
        Pay { when: Trigger::Action(&[&ENGRAVED_HEART_HOLD]), stats: &[B1312.line(sequence(6))], ..PAY },
        Pay { when: Trigger::Held(&SEAL_MASTER), stats: &[B1312.line(1312010093)], ..PAY },
    ],
    ..PIECE
};

static FREQUENCY_BREAK: Action =
    Action { blocks: Blocks { swap: Some(92), ..BLOCKS }, timestop: Some((0, 91)), ..tune_break(90, 70, SWORD_BREAK) };
pub static SUOMING_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Suoming",
        at_start: &[Change { gives: &[own(&BOON_REACTOR), own(&AWAKENED_MIND)], ..CHANGE }],
        on_cast: Some(|f| {
            if UNISON_RESPONDED.met(f) {
                grant_boon(f, &BOON_RESPONSE);
            }
        }),
        ..PIECE
    },
    ..resonator!(1312, "Suoming")
};

fn mainstats() -> Vec<Vec<Main>> {
    main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Electro3, Main::ATK1])
}
const SUOMING_LOADOUT: Loadout = Loadout {
    resonator: &SUOMING_RESONATOR,
    mainstats,
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation, Sub::Skill])
    },
    ..LOADOUT
};
pub static SUOMING: Loadout = Loadout {
    id: 13121,
    weapons: &[&UNSPOKEN_RUE, &EMERALD_OF_GENESIS, &RED_SPRING, &FEATHER_EDGE],
    sets: &[
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&SUHSIN_MAINSLOT, &SWORN_VIGIL),
        five(&SOULFRAYER_MAINSLOT, &SWORN_VIGIL),
    ],
    rotations: |_| {
        vec![rotation![
            SWAP_IN,
            BA1,
            BA2.commit(0),
            DODGE,
            BA1,
            BA2.commit(0),
            DODGE,
            BA1.commit(0),
            DODGE,
            BA1,
            SEALED_DELUSION,
            INTRO_FLASH_RIFT.previsit(),
            INTRO_SEALED_DELUSION.previsit(),
            INTRO_THUNDER_RENDING.previsit(),
            INTRO_WHIRLING_THUNDER.previsit(),
            MIASMA_LOCK,
            CANOPY_RUMBLE_UNISON,
            INTRO_FLASH_RIFT,
            INTRO_SEALED_DELUSION,
            INTRO_THUNDER_RENDING,
            INTRO_WHIRLING_THUNDER,
            WHIRLING_THUNDER2.commit(0),
            DODGE,
            UNFURLED_CANOPY1,
            UNFURLED_CANOPY2,
            UNFORSAKEN_MIND,
            ENGRAVED_HEART_HOLD,
            HERON.insta(),
            SUHSIN,
            SOULFRAYER,
            CANOPY_RUMBLE_CAST,
        ]]
    },
    ..SUOMING_LOADOUT
};
pub static SUOMING_MDPS: Loadout = Loadout {
    id: 13122,
    weapons: &[&UNSPOKEN_RUE, &EMERALD_OF_GENESIS, &RED_SPRING, &LUMINGLOSS],
    sets: &[five(&SUHSIN_MAINSLOT, &SWORN_VIGIL)],
    rotations: |_| {
        vec![
            rotation![
                // INTRO_THUNDER_RENDING.insta(), INTRO_WHIRLING_THUNDER.insta(),
                INTRO_FLASH_RIFT,
                INTRO_SEALED_DELUSION,
                MIASMA_LOCK,
                RIFT_CLEAVER.commit(0),
                DODGE,
                UNFURLED_CANOPY1,
                UNFURLED_CANOPY2,
                WHIRLING_THUNDER1,
                WHIRLING_THUNDER2.commit(0),
                DODGE,
                // UNFURLED_CANOPY1, UNFURLED_CANOPY2, WHIRLING_THUNDER1, WHIRLING_THUNDER2,
                UNFURLED_CANOPY1,
                UNFURLED_CANOPY2,
                WHIRLING_THUNDER1.hit(4),
                DODGE,
                UNFURLED_CANOPY1,
                UNFORSAKEN_MIND,
                ENGRAVED_HEART_HOLD,
                SUHSIN,
                CANOPY_RUMBLE_CAST,
            ],
            rotation![
                INTRO_FLASH_RIFT.previsit(),
                INTRO_SEALED_DELUSION.previsit(),
                UNFURLED_CANOPY1,
                UNFURLED_CANOPY2.insta(),
                SWAP,
                INTRO_THUNDER_RENDING.previsit(),
                INTRO_WHIRLING_THUNDER.previsit(),
                WHIRLING_THUNDER2.insta(),
                SWAP,
                INTRO_THUNDER_RENDING,
                INTRO_WHIRLING_THUNDER,
                MIASMA_LOCK,
                RIFT_CLEAVER.commit(0),
                DODGE,
                UNFURLED_CANOPY1,
                UNFURLED_CANOPY2,
                WHIRLING_THUNDER1,
                WHIRLING_THUNDER2.commit(0),
                DODGE,
                UNFURLED_CANOPY1,
                UNFURLED_CANOPY2,
                WHIRLING_THUNDER1,
                WHIRLING_THUNDER2,
                UNFORSAKEN_MIND,
                ENGRAVED_HEART_HOLD,
                BA1,
                CANOPY_RUMBLE_CAST,
            ],
        ]
    },
    ..SUOMING_LOADOUT
};
