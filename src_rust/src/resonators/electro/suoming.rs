use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::{SOULFRAYER, SOULFRAYER_MAINSLOT, SUHSIN, SUHSIN_MAINSLOT, SWORN_VIGIL};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{RED_SPRING, UNSPOKEN_RUE};

static DEEP_MIND: Gear = Gear { name: "Suoming: Deep Mind", ..BUFF };
static AWAKENED_MIND: Gear = Gear { name: "Suoming: Awakened Mind", ..BUFF };
static ENGRAVED_HEART_READY: Gear = Gear { name: "Suoming: Engraved Heart Ready", ..BUFF };

const SUOMING_ACTION: Action = Action { element: ELECTRO, scaling: Scaling::Atk, ..ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);

const FURLED: Action = Action { cast: Cast::Basic, holds: &[&AWAKENED_MIND], ..SUOMING_ACTION };
static BA1: Action = Action {
    label: "Furled Canopy 1",
    plays: &[play(M1312, "1312001 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: &[&DEEP_MIND],
    ..FURLED
};
static BA1_SWAP_IN: Action =
    Action { cast_position: GROUNDED, holds: &[&AWAKENED_MIND], lacks: &[&DEEP_MIND], ..on_input(&BA1, Input::SwapIn) };
static BA2: Action = Action {
    label: "Furled Canopy 2",
    plays: &[play(M1312, "1312002 AM_Attack02")],
    input_priority: Some(1),
    after: &[&BA1, &RIFT_CLEAVER],
    ..FURLED
};
static BA3: Action = Action {
    label: "Furled Canopy 3",
    plays: &[play(M1312, "1312003 AM_Attack03")],
    input_priority: Some(1),
    after: &[&BA2, &DC, &CRIMSON_GLEAM_PARRY],
    ..FURLED
};
static MA: Action = Action {
    label: "Furled Canopy Plunge",
    cast: Cast::Basic,
    plays: &[play(M1312, "1312007 AM_AirAttack_End midair")],
    cast_position: Some(Position::Midair),
    end_position: GROUNDED,
    ..SUOMING_ACTION
};
static MA_SWAP_IN: Action = Action { cast_position: Some(Position::Midair), ..on_input(&MA, Input::SwapIn) };
static DC: Action =
    Action { label: "Furled Canopy", cast: Cast::DodgeCounter, plays: &[play(M1312, "1312004 AM_Attack02")], ..FURLED };

static RIFT_CLEAVER: Action = Action {
    label: "Furled Canopy: Rift Cleaver",
    cast: Cast::Skill,
    plays: &[play(M1312, "1312005 AM_Skill_02")],
    lacks: &[&ENGRAVED_HEART_READY],
    gear: Gear {
        on_cast: Some(|f| {
            if !f.is_held(&UNISON) {
                return;
            }
            f.add_gain(&Gain { concerto: -2000.0, ..GAIN });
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
    ..SUOMING_ACTION
};
static CRIMSON_GLEAM_PARRY: Action = Action {
    label: "Unfurled Canopy: Crimson Gleam",
    cast: Cast::Skill,
    plays: &[play(M1312, "1312053 AM_AttackGP")],
    after: &[&RIFT_CLEAVER],
    ..SUOMING_ACTION
};

const UNFURLED: Action = Action { cast: Cast::Basic, input_priority: Some(1), holds: &[&DEEP_MIND], ..SUOMING_ACTION };
static UBA1: Action = Action {
    label: "Unfurled Canopy 1",
    plays: &[play(M1312, "1312011 AM_Attack_II_01")],
    cast_position: GROUNDED,
    lacks: &[&ENGRAVED_HEART_READY],
    input_priority: None,
    ..UNFURLED
};
static UBA1_SWAP_IN: Action =
    Action { cast_position: GROUNDED, holds: &[&DEEP_MIND], ..on_input(&UBA1, Input::SwapIn) };
static UBA2: Action = Action {
    label: "Unfurled Canopy 2",
    plays: &[play(M1312, "1312012 AM_Attack_II_02")],
    after: &[&UBA1],
    ..UNFURLED
};
static UBA3: Action = Action {
    label: "Unfurled Canopy 3",
    plays: &[play(M1312, "1312013 AM_Attack_II_03")],
    after: &[&UBA2, &RIFT_CLEAVER, &UDC],
    ..UNFURLED
};
static UBA4: Action = Action {
    label: "Unfurled Canopy 4",
    plays: &[play(M1312, "1312014 AM_Attack_II_04")],
    after: &[&UBA3, &CRIMSON_GLEAM_PARRY],
    ..UNFURLED
};
const WHIRLING_THUNDER: Action = Action { input: Some(Input::BasicHold), lacks: &[&ENGRAVED_HEART_READY], ..UNFURLED };
static UHA1: Action = Action {
    label: "Unfurled Canopy: Whirling Thunder 1",
    plays: &[play(M1312, "1312021 AM_Attack_III_01")],
    after: &[&UBA2, &UDC],
    ..WHIRLING_THUNDER
};
static UHA2: Action = Action {
    label: "Unfurled Canopy: Whirling Thunder 2",
    plays: &[play(M1312, "1312022 AM_Attack_III_02")],
    after: &[&UHA1, &INTRO_THUNDER_RENDING, &INTRO_WHIRLING_THUNDER],
    ..WHIRLING_THUNDER
};
static UDC: Action = Action {
    label: "Unfurled Canopy",
    cast: Cast::DodgeCounter,
    plays: &[play(M1312, "1312015 AM_Attack_II_02")],
    input_priority: None,
    ..UNFURLED
};
const SEAL_MASTER_STAGES: Trigger = Trigger::Action(&[&UBA1, &UBA2, &UBA3, &UBA4, &UHA1, &UHA2]);

static LIBERATION_CAST: Action = Action {
    label: "Umbral Canopy: Miasma Lock",
    cast: Cast::Liberation,
    plays: &[play(M1312, "1312050 AM_Burst01")],
    holds: &[&DEEP_MIND],
    gear: Gear { at_cast: &[Change { gives: &[own(&UNISON)], ..CHANGE }], ..BUFF },
    ..SUOMING_ACTION
};
// Not COORDINATED: the game data does not mark it as coordinated damage.
static THUNDER_CREST: Action = Action {
    label: "Liberation - Blight Rain, Miasmic Thunder",
    kind: Some(LIBERATION),
    bullets: &[Bullet { at: At::Frame(2), commit: Some(0), mv: Some(5965.0), ..BULLET }],
    field: true,
    ..SUOMING_ACTION
};
static BLIGHT_RAIN: Gear =
    coordinated("Suoming: Blight Rain, Miasmic Thunder", 6, 60, &SUOMING_RESONATOR, Fire::Play(&THUNDER_CREST))
        .in_field();

fn enter_deep_mind(f: &mut Fight) {
    f.apply(&DEEP_MIND, 1);
    f.revoke(&AWAKENED_MIND);
    f.reset_cooldown(&RIFT_CLEAVER, i32::MAX / 2);
}
const FURLED_INTRO: Action = Action {
    cast: Cast::Intro,
    kind: Some(BASIC),
    plays: &[play(M1312, "1312040 AM_Skill_01_QTE")],
    casts: &[(Kind::Concerto, 1000.0), (Kind::Forte1, 0.0)],
    empties: [true, false, false],
    lacks: &[&DEEP_MIND],
    end_position: GROUNDED,
    ..SUOMING_ACTION
};
static INTRO_FLASH_RIFT: Action = Action {
    label: "Furled Canopy: Flash Rift",
    gear: Gear { on_cast: Some(enter_deep_mind), ..BUFF },
    ..FURLED_INTRO
};
static INTRO_SEALED_DELUSION: Action = Action {
    label: "Furled Canopy: Sealed Delusion (Unison)",
    input_priority: Some(1),
    holds: &[&UNISON_INTRO],
    gear: Gear {
        on_cast: Some(|f| {
            respond_to_unison(f);
            enter_deep_mind(f);
        }),
        ..BUFF
    },
    ..FURLED_INTRO
};
const UNFURLED_INTRO: Action = Action {
    cast: Cast::Intro,
    kind: Some(BASIC),
    plays: &[play(M1312, "1312040 AM_Attack_III_01_QTE")],
    casts: &[(Kind::Concerto, 1000.0)],
    ..SUOMING_ACTION
};
static INTRO_THUNDER_RENDING: Action =
    Action { label: "Unfurled Canopy: Thunder Rending", holds: &[&DEEP_MIND], ..UNFURLED_INTRO };
static INTRO_WHIRLING_THUNDER: Action = Action {
    label: "Unfurled Canopy: Whirling Thunder (Unison)",
    input_priority: Some(1),
    holds: &[&DEEP_MIND, &UNISON_INTRO],
    gear: Gear { on_cast: Some(respond_to_unison), ..BUFF },
    ..UNFURLED_INTRO
};
const INTROS: Trigger =
    Trigger::Action(&[&INTRO_FLASH_RIFT, &INTRO_THUNDER_RENDING, &INTRO_SEALED_DELUSION, &INTRO_WHIRLING_THUNDER]);

const FULL_FORTE: Action = Action {
    cast: Cast::Skill,
    kind: Some(BASIC),
    node: Node::Forte,
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, 800.0)],
    ..SUOMING_ACTION
};
static SEALED_DELUSION: Action = Action {
    label: "Furled Canopy: Sealed Delusion",
    plays: &[play(M1312, "1312010 AM_Skill_01")],
    holds: &[&AWAKENED_MIND],
    gear: Gear { on_cast: Some(enter_deep_mind), ..BUFF },
    ..FULL_FORTE
};
static UNFORSAKEN_MIND: Action = Action {
    label: "Unfurled Canopy: Unforsaken Mind",
    plays: &[play(M1312, "1312030 AM_Skill_01_SP")],
    holds: &[&DEEP_MIND],
    lacks: &[&ENGRAVED_HEART_READY],
    gear: Gear { at_end: &[Change { gives: &[own(&ENGRAVED_HEART_READY)], ..CHANGE }], ..BUFF },
    ..FULL_FORTE
};
static ENGRAVED_HEART: Action = Action {
    label: "Umbral Canopy: Engraved Heart",
    cast: Cast::Basic,
    node: Node::Forte,
    plays: &[
        play(M1312, "1312031 AM_Attack_01_SP_Start"),
        play(M1312, "1312031 AM_Attack_01_SP_Loop_L"),
        play(M1312, "1312031 AM_Attack_01_SP_End"),
    ],
    input: Some(Input::SkillHold),
    also: &[Input::Skill, Input::BasicHold, Input::Basic],
    input_priority: Some(2),
    holds: &[&ENGRAVED_HEART_READY],
    gear: Gear {
        at_cast: &[Change { takes: &[own(&DEEP_MIND), own(&ENGRAVED_HEART_READY)], ..CHANGE }],
        at_end: &[Change { gives: &[own(&AWAKENED_MIND)], ..CHANGE }],
        ..BUFF
    },
    ..SUOMING_ACTION
};

const OUTRO_DEF: Action = Action {
    label: "Canopy Rumble",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear {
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
    ..SUOMING_ACTION
};
static CANOPY_RUMBLE_CAST: Action = OUTRO_DEF;
static CANOPY_RUMBLE_UNISON: Action = Action {
    label: "Canopy Rumble (Unison)",
    form_of: Some(&CANOPY_RUMBLE_CAST),
    casts: &[(Kind::Concerto, 0.0)],
    holds: &[&UNISON],
    input_priority: Some(1),
    ..OUTRO_DEF
};

static RAIN_SOAKED_COVENANT: Gear = Gear {
    name: "Suoming: Rain-Soaked Covenant",
    duration: Duration::Frames(60 * 15),
    lost_on_swap: true,
    stats: &[(DmgBonus, 50.0, ELECTRO)],
    ..BUFF
};
static RAIN_SOAKED_INHERENT: Gear = Gear {
    name: "Inherent: Rain-Soaked Covenant",
    grants: &[Change { when: INTROS, gives: &[own(&RAIN_SOAKED_COVENANT)], ..CHANGE }],
    at_cast: &[Change {
        when: Trigger::Action(&[&INTRO_SEALED_DELUSION, &INTRO_WHIRLING_THUNDER]),
        gains: concerto(1000.0),
        ..CHANGE
    }],
    ..PIECE
};
static SEAL_MASTER: Gear = Gear {
    name: "Suoming: Seal Master",
    duration: Duration::Frames(60 * 12),
    on_cast: Some(|f| {
        if f.is_held(&UNISON) && f.casting(Cast::Liberation) {
            f.revoke(&SEAL_MASTER);
        } else if SEAL_MASTER_STAGES.met(f) {
            f.add_gain(&Gain { concerto: 500.0, ..GAIN });
        }
        if f.runs(&UBA4) {
            f.chain_as(UBA1.press());
        }
    }),
    pays: &[
        Pay { stats: &[(CritDmg, 100.0, ANY)], ..PAY },
        Pay { when: SEAL_MASTER_STAGES, stats: &[(MulMv, 100.0, ANY), (OfftuneMult, 40.0, ANY)], ..PAY },
    ],
    lost_on_swap: true,
    ..BUFF
};

static ALIGNED_SEALS: Gear = Gear { name: "Suoming: Aligned Seals", duration: Duration::Frames(60 * 30), ..BUFF };
static SEAL_LOCK: Gear = Gear { duration: Duration::Frames(60 * 8), ..BUFF };
static SUNKEN_SEAL: Gear = Gear {
    name: "Inherent: Sunken Seal, Forged Lock",
    grants: &[Change {
        when: Trigger::Action(&[&LIBERATION_CAST, &ENGRAVED_HEART]),
        gives: &[own(&SEAL_LOCK)],
        ..CHANGE
    }],
    ..PIECE
};

const OUTRO_BUFF: Gear = Gear { duration: Duration::Frames(60 * 8), lost_on_swap: true, ..BUFF };
static CANOPY_RUMBLE: Gear = Gear { name: "Suoming: Outro", stats: &[(Amp, 20.0, ELECTRO)], ..OUTRO_BUFF };
static CANOPY_RUMBLE_SKILL: Gear = Gear {
    name: "Suoming: Outro (skill)",
    stats: &[(Amp, 25.0, SKILL)],
    when: Trigger::Held(&UNISON_BOON),
    ..OUTRO_BUFF
};
static ALIGNED_SEALS_HANDOFF: Gear = Gear {
    name: "Suoming: Outro (aligned)",
    apply: Some(|f, row| row.add(DmgBonus, 30.0 + (20.0 * f.stacks_of(&UNISON_BOON) as f64).min(40.0), ELECTRO)),
    ..OUTRO_BUFF
};
static BOON_RESPONSE: Gear = BUFF;

static S1: Gear =
    Gear { name: "Suoming S1: Into the Blight Rain", stats: &[(MulMv, 60.0, ANY)], when: INTROS, ..PIECE };
static BREAKING_THUNDER_HANDOFF: Gear = Gear {
    name: "Suoming S2: Outro",
    duration: Duration::Frames(60 * 30),
    lost_on_swap: true,
    apply: Some(|f, row| row.add(CritDmg, 10.0 + (6.0 * f.stacks_of(&UNISON_BOON) as f64).min(24.0), ANY)),
    ..BUFF
};
static S2: Gear = Gear {
    name: "Suoming S2: Breaking Thunder, Slaying Evil",
    stats: &[(CritDmg, 40.0, ANY)],
    grants: &[Change { when: Trigger::Cast(&[Cast::Outro]), gives: &[next(&BREAKING_THUNDER_HANDOFF)], ..CHANGE }],
    ..PIECE
};
static LONE_CANOPY: Gear = Gear {
    name: "Suoming S3: Lone Canopy, Solitary Road",
    duration: Duration::Frames(60 * 25),
    stats: &[(Amp, 30.0, BASIC)],
    ..BUFF
};
static S3: Gear = Gear {
    name: "Suoming S3: Lone Canopy, Solitary Road",
    on_cast: Some(|f| {
        if f.runs_any(&[&INTRO_FLASH_RIFT, &INTRO_THUNDER_RENDING]) {
            grant_boon(f, &BOON_RESPONSE);
        }
    }),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[own(&LONE_CANOPY)], ..CHANGE }],
    ..PIECE
};
static S4: Gear = Gear { name: "Suoming S4: Covenant Borne Upon the Heart", stats: &[(BonusAtk, 20.0, ANY)], ..PIECE };
static S5: Gear = Gear {
    name: "Suoming S5: Seal Deep, Never Forgotten",
    stats: &[(MulMv, 40.0, ANY)],
    when: Trigger::Action(&[&LIBERATION_CAST]),
    ..PIECE
};
static NINE_SHADOWS: Gear = Gear {
    name: "Suoming S6: Nine Shadows at Her Side",
    apply: Some(|f, row| row.add(UniqueAmp2, 1.5 * f.stacks_of(&UNISON_BOON) as f64, ANY)),
    ..BUFF
};
static S6: Gear = Gear {
    name: "Suoming S6: Nine Shadows at Her Side",
    at_start: &[Change { gives: &[team(&NINE_SHADOWS)], ..CHANGE }],
    pays: &[
        Pay { when: Trigger::Action(&[&ENGRAVED_HEART]), stats: &[(MulMv, 50.0, ANY)], ..PAY },
        Pay { when: Trigger::Held(&SEAL_MASTER), stats: &[(CritDmg, 200.0, ANY)], ..PAY },
    ],
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Suoming: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritRate, 8.0, ANY)], ..PIECE };
static FREQUENCY_BREAK: Action =
    Action { blocks: Blocks { swap: Some(92), ..BLOCKS }, timestop: Some((0, 91)), ..tune_break(90, 70, SWORD_BREAK) };
pub static SUOMING_RESONATOR: Resonator = Resonator {
    id: 1312,
    name: "Suoming",
    element: ELECTRO,
    weapon: WeaponType::Sword,
    body: Body::FemaleS,
    stats: &[(BaseHp, 10300.0, ANY), (BaseAtk, 462.5, ANY), (BaseDef, 1112.2202, ANY)],
    gear: Gear {
        name: "Suoming",
        at_start: &[Change { gives: &[own(&BOON_REACTOR), own(&AWAKENED_MIND)], ..CHANGE }],
        on_cast: Some(|f| {
            if UNISON_RESPONDED.met(f) {
                grant_boon(f, &BOON_RESPONSE);
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&RAIN_SOAKED_INHERENT, &SUNKEN_SEAL],
    max_energy: 12500.0,
    max_forte: [800.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &UBA1,
        &UBA1_SWAP_IN,
        &UBA2,
        &UBA3,
        &UBA4,
        &UHA1,
        &UHA2,
        &UDC,
        &RIFT_CLEAVER,
        &CRIMSON_GLEAM_PARRY,
        &LIBERATION_CAST,
        &INTRO_FLASH_RIFT,
        &INTRO_SEALED_DELUSION,
        &INTRO_THUNDER_RENDING,
        &INTRO_WHIRLING_THUNDER,
        &SEALED_DELUSION,
        &UNFORSAKEN_MIND,
        &ENGRAVED_HEART,
        &CANOPY_RUMBLE_CAST,
        &CANOPY_RUMBLE_UNISON,
        &FREQUENCY_BREAK,
    ],
    ..RESONATOR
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
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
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
            LIBERATION_CAST,
            CANOPY_RUMBLE_UNISON,
            INTRO_FLASH_RIFT,
            INTRO_SEALED_DELUSION,
            INTRO_THUNDER_RENDING,
            INTRO_WHIRLING_THUNDER,
            UHA2.commit(0),
            DODGE,
            UBA1,
            UBA2,
            UNFORSAKEN_MIND,
            ENGRAVED_HEART,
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
                LIBERATION_CAST,
                RIFT_CLEAVER.commit(0),
                DODGE,
                UBA1,
                UBA2,
                UHA1,
                UHA2.commit(0),
                DODGE,
                // UBA1, UBA2, UHA1, UHA2,
                UBA1,
                UBA2,
                UHA1.hit(4),
                DODGE,
                UBA1,
                UNFORSAKEN_MIND,
                ENGRAVED_HEART,
                SUHSIN,
                CANOPY_RUMBLE_CAST,
            ],
            rotation![
                INTRO_FLASH_RIFT.previsit(),
                INTRO_SEALED_DELUSION.previsit(),
                UBA1,
                UBA2.insta(),
                SWAP,
                INTRO_THUNDER_RENDING.previsit(),
                INTRO_WHIRLING_THUNDER.previsit(),
                UHA2.insta(),
                SWAP,
                INTRO_THUNDER_RENDING,
                INTRO_WHIRLING_THUNDER,
                LIBERATION_CAST,
                RIFT_CLEAVER.commit(0),
                DODGE,
                UBA1,
                UBA2,
                UHA1,
                UHA2.commit(0),
                DODGE,
                UBA1,
                UBA2,
                UHA1,
                UHA2,
                UNFORSAKEN_MIND,
                ENGRAVED_HEART,
                BA1,
                CANOPY_RUMBLE_CAST,
            ],
        ]
    },
    ..SUOMING_LOADOUT
};
