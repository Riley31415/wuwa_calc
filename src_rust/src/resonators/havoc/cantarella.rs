use super::phrolova::is_hecate;
use crate::echoes::jinzhou::{
    FALLACY, FALLACY_MAINSLOT, HERON, HERON_MAINSLOT, MOONLIT_CLOUDS, NM_CROWNLESS, REJUVENATING_GLOW,
};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{EMPYREAN_ANTHEM, HECATE, HECATE_MAINSLOT, LORELEI, LORELEI_MAINSLOT, MIDNIGHT_VEIL};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::matrix_stats;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{AUGMENT, RADIANT_DAWN};
use crate::weapons::rectifier::{LETHEAN_ELEGY, RIME_DRAPED_SPROUTS, STRINGMASTER, WHISPERS_OF_SIRENS};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES};

const HAVOC_ACTION: Action = Action { element: HAVOC, scaling: Scaling::Atk, ..ACTION };
const KIT_ACTION: Action = Action { renames: &[(Kind::Forte2, None)], ..HAVOC_ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, ..KIT_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);

static MIRAGE: Gear = Gear {
    name: "Cantarella: Mirage",
    duration: Duration::Frames(60 * 8),
    pays: &[Pay { when: Trigger::Held(&S4), stats: &[(HealingBonus, 25.0, ANY)], by: Some(&S4), ..PAY }],
    lost_after: Some(Trigger::If(|f| f.forte(1) <= 0.0)),
    lost_with_it: &[&STING_NEXT[0], &STING_NEXT[1]],
    ..BUFF
};
// Which sting a swap in goes on with, 2 or 3.
static STING_NEXT: [Gear; 2] = [BUFF; 2];

const BA1_DEF: Action = Action {
    label: "Illusion Collapse 1",
    plays: &[play(M1607, "1607001 AM_Attack01")],
    cast_position: GROUNDED,
    ..BASIC_ATTACK
};
static BA1: Action = BA1_DEF;
static BA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&BA1), ..BA1_DEF };
static BA2: Action = Action {
    label: "Illusion Collapse 2",
    plays: &[play(M1607, "1607002 AM_Attack02")],
    input_priority: Some(1),
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Illusion Collapse 3",
    plays: &[play(M1607, "1607003 AM_Attack03")],
    input_priority: Some(1),
    after: &[&BA2, &RIPPLE, &RIPPLE_REBIRTH],
    bullets: &[Bullet { at: At::Hit(1), gives: &[(Kind::Forte1, 1.0)], ..BULLET }],
    ..BASIC_ATTACK
};
const MA_DEF: Action = Action {
    label: "Illusion Collapse Plunge",
    plays: &[play(M1607, "1607111 AM_AirAttack_Start"), play(M1607, "1607111 AM_AirAttack_End midair")],
    cast_position: Some(Position::Midair),
    end_position: GROUNDED,
    ..BASIC_ATTACK
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };

const TRANCE: &[Need] = &[Need::Least(Bar::Forte1, 1.0)];
static DELUSIVE_DIVE: Action = Action {
    label: "Delusive Dive",
    cast: Cast::Heavy,
    plays: &[play(M1607, "1607101 AM_H_Attack03")],
    casts: &[(Kind::Stamina, -2000.0)],
    end_position: Some(Position::Midair),
    needs: TRANCE,
    gear: Gear { at_cast: &[Change { gives: &[own(&MIRAGE)], ..CHANGE }], ..BUFF },
    ..KIT_ACTION
};
const PAYS_MIDAIR: Gear = Gear {
    on_cast: Some(|f| {
        if f.me().position == Some(Position::Midair) {
            f.add_stamina(-500.0);
        }
    }),
    ..BUFF
};
const HEALS_SELF: &[Change] = &[Change { gives: &[own(&HEALS)], ..CHANGE }];
const SPENDS_TRANCE: Bullet =
    Bullet { at: At::Hit(1), gives: &[(Kind::Forte1, -1.0), (Kind::Forte2, 1.0)], at_hit: HEALS_SELF, ..BULLET };
const PHANTOM_STING: Action = Action {
    node: Node::Forte,
    input_priority: Some(3),
    needs: TRANCE,
    holds: &[&MIRAGE],
    bullets: &[SPENDS_TRANCE],
    gear: PAYS_MIDAIR,
    ..BASIC_ATTACK
};
const STING1_DEF: Action = Action {
    label: "Phantom Sting 1",
    plays: &[play(M1607, "1607011 AM_Sp_Attack01")],
    input_priority: Some(2),
    ..PHANTOM_STING
};
static STING1: Action = STING1_DEF;
static STING1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&STING1), ..STING1_DEF };
static STING2: Action = Action {
    label: "Phantom Sting 2",
    plays: &[play(M1607, "1607012 AM_Sp_Attack02")],
    after: &[&STING1],
    ..PHANTOM_STING
};
static STING2_SWAP_IN: Action = Action { holds: &[&MIRAGE, &STING_NEXT[0]], ..on_input(&STING2, Input::SwapIn) };
static STING3: Action = Action {
    label: "Phantom Sting 3",
    plays: &[play(M1607, "1607013 AM_Sp_Attack03")],
    after: &[&STING2],
    bullets: &[
        Bullet { subtype: Some(COORDINATED), ..SPENDS_TRANCE },
        Bullet { at: At::Hit(2), subtype: Some(COORDINATED), ..BULLET },
        Bullet { at: At::Hit(3), subtype: Some(COORDINATED), ..BULLET },
    ],
    gear: Gear {
        at_cast: &[Change { plays: &[&STING_DREAMWEAVER, &STING_DREAMWEAVER, &STING_DREAMWEAVER], ..CHANGE }],
        ..PAYS_MIDAIR
    },
    ..PHANTOM_STING
};
static STING3_SWAP_IN: Action = Action { holds: &[&MIRAGE, &STING_NEXT[1]], ..on_input(&STING3, Input::SwapIn) };

static GRACEFUL_STEP: Action = Action {
    label: "Graceful Step",
    cast: Cast::Skill,
    plays: &[play(M1607, "1607201 AM_Skill01")],
    casts: &[(Kind::Concerto, 1000.0)],
    ..KIT_ACTION
};
const LEAVES_DREAM: &[Change] = &[Change { gives: &[enemy(&HAZY_DREAM)], ..CHANGE }];
static FLICKERING_REVERIE: Action = Action {
    label: "Flickering Reverie",
    cast: Cast::Skill,
    subcast: Cast::Echo,
    plays: &[play(M1607, "1607210 AM_Skill02")],
    input_priority: Some(1),
    holds: &[&MIRAGE],
    casts: &[(Kind::Concerto, 1000.0), (Kind::Forte1, 0.0)],
    gear: Gear { at_end: LEAVES_DREAM, ..BUFF },
    ..KIT_ACTION
};
static PERCEPTION_DRAIN: Action = Action {
    label: "Perception Drain",
    cast: Cast::Skill,
    subcast: Cast::Echo,
    kind: Some(BASIC),
    node: Node::Forte,
    plays: &[play(M1607, "1607220 AM_Sp_Attack04")],
    input_priority: Some(2),
    needs: &[Need::Least(Bar::Forte2, 3.0)],
    holds: &[&MIRAGE],
    casts: &[(Kind::Concerto, 1200.0), (Kind::Forte1, 0.0), (Kind::Forte2, -3.0)],
    gear: Gear { at_cast: HEALS_SELF, at_end: LEAVES_DREAM, ..BUFF },
    ..KIT_ACTION
};

static BENEATH_THE_SEA: Action = Action {
    label: "Beneath the Sea",
    cast: Cast::Liberation,
    subcast: Cast::Echo,
    kind: Some(BASIC),
    plays: &[play(M1607, "1607301 AM_Burst01")],
    gear: Gear {
        on_cast: Some(|f| {
            let ticks = if f.is_held(&S5) { 26 } else { 21 };
            f.apply_on(f.team(), &DIFFUSION, ticks);
        }),
        ..BUFF
    },
    ..KIT_ACTION
};
const DREAMWEAVER: Action = Action {
    node: Node::Liberation,
    kind: Some(BASIC),
    subtype: COORDINATED,
    end_skill: Some(4),
    bullets: &[Bullet { at: At::Frame(4), commit: Some(0), mv: Some(1454.0), ..BULLET }],
    ..HAVOC_ACTION
};
static DIFFUSION_TICK: Action = Action {
    label: "Liberation - Diffusion",
    end_skill: None,
    bullets: &[Bullet { mv: Some(1454.0), ..BULLET }],
    field: true,
    ..DREAMWEAVER
};
static DIFFUSION: Gear =
    coordinated("Cantarella: Diffusion", 26, 60, &CANTARELLA_RESONATOR, Fire::Play(&DIFFUSION_TICK)).in_field();
static INTRO_DREAMWEAVER: Action = Action { label: "Intro - Dreamweaver", ..DREAMWEAVER };
static STING_DREAMWEAVER: Action = Action { label: "Basic - Dreamweaver", ..DREAMWEAVER };

static REBIRTH_CD: Cooldown = Cooldown { frames: 60 * 25, ..COOLDOWN };
const RIPPLE_DEF: Action = Action {
    label: "Ripple",
    cast: Cast::Intro,
    plays: &[play(M1607, "1607401 AM_SkillQTE")],
    lacks: &[&MIRAGE],
    ..KIT_ACTION
};
static RIPPLE: Action = RIPPLE_DEF;
static RIPPLE_REBIRTH: Action = Action {
    label: "Ripple (Abyssal Rebirth)",
    input_priority: Some(1),
    shared_cooldown: Some(&REBIRTH_CD),
    gear: Gear { at_cast: &[Change { gives: &[own(&ABYSSAL_REBIRTH).n(6)], ..CHANGE }], ..BUFF },
    ..RIPPLE_DEF
};
const SENDS_DREAMWEAVERS: Change =
    Change { plays: &[&INTRO_DREAMWEAVER, &INTRO_DREAMWEAVER, &INTRO_DREAMWEAVER], ..CHANGE };
const TIDAL_SURGE_DEF: Action = Action {
    label: "Tidal Surge",
    cast: Cast::Intro,
    plays: &[play(M1607, "1607401 AM_Sp_SkillQTE")],
    holds: &[&MIRAGE],
    bullets: &[
        Bullet { at: At::Hit(1), subtype: Some(COORDINATED), ..BULLET },
        Bullet { at: At::Hit(2), subtype: Some(COORDINATED), ..BULLET },
        Bullet { at: At::Hit(3), subtype: Some(COORDINATED), ..BULLET },
    ],
    gear: Gear { at_cast: &[SENDS_DREAMWEAVERS], ..BUFF },
    ..KIT_ACTION
};
static TIDAL_SURGE: Action = TIDAL_SURGE_DEF;
static TIDAL_SURGE_REBIRTH: Action = Action {
    label: "Tidal Surge (Abyssal Rebirth)",
    input_priority: Some(1),
    shared_cooldown: Some(&REBIRTH_CD),
    gear: Gear { at_cast: &[Change { gives: &[own(&ABYSSAL_REBIRTH).n(6)], ..SENDS_DREAMWEAVERS }], ..BUFF },
    ..TIDAL_SURGE_DEF
};
static GENTLE_TENTACLES: Action = Action {
    label: "Gentle Tentacles",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[qte(&CANTARELLA_OUTRO)], ..CHANGE }], ..BUFF },
    ..KIT_ACTION
};

static JOLT: Action = Action {
    label: "Jolt",
    node: Node::Skill,
    kind: Some(BASIC),
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(19881.0), ..BULLET }],
    ..HAVOC_ACTION
};
static HAZY_DREAM: Gear = Gear {
    name: "Cantarella: Hazy Dream",
    duration: Duration::Frames(390),
    every_hit: Some(|f| {
        let lands = f.hit().is_some_and(|hit| hit.mv > 0.0);
        let wakes = lands
            && !f.runs(&JOLT)
            && !f.press.action.field
            && !f.is_type(COORDINATED)
            && !f.is_type(UTILITY)
            && !is_hecate(f.press);
        if !wakes || f.enemy_stacks(&HAZY_DREAM) == 0 {
            return;
        }
        f.revoke_on(f.enemy(), &HAZY_DREAM);
        if f.active == f.member_of(&CANTARELLA_RESONATOR) {
            f.queue(&JOLT);
        }
    }),
    ..BUFF
};

static ABYSSAL_REBIRTH: Gear = Gear {
    name: "Cantarella: Abyssal Rebirth",
    max_stacks: 6,
    duration: Duration::Frames(60 * 25),
    every_cast: Some(|f| {
        if !f.casting(Cast::Echo) || f.stacks <= 0 || !f.first_echo(&REBIRTH_ECHOES) {
            return;
        }
        f.remove(&ABYSSAL_REBIRTH, 1);
        if f.active == f.who {
            f.add_gain(&Gain { concerto: 600.0, ..GAIN });
        } else {
            f.bank_concerto(600.0);
        }
    }),
    lost_with_it: &[&REBIRTH_ECHOES],
    ..BUFF
};
static REBIRTH_ECHOES: Gear = BUFF;

static CANTARELLA_OUTRO: Gear = Gear {
    name: "Cantarella: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 20.0, HAVOC), (Amp, 25.0, SKILL)],
    lost_on_swap: true,
    ..BUFF
};
static INHERENT_1: Gear = Gear { name: "Inherent: \"Cure\"", stats: &[(HealingBonus, 20.0, ANY)], ..PIECE };
static POISON: Gear = Gear {
    name: "Inherent: Poison",
    max_stacks: 2,
    duration: Duration::Frames(60 * 10),
    stats: &[(DmgBonus, 6.0, HAVOC)],
    per_stack: true,
    ..BUFF
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: \"Poison\"",
    grants: &[Change { when: Trigger::Cast(&[Cast::Echo]), gives: &[own(&POISON)], ..CHANGE }],
    ..PIECE
};

const SKILLS: Trigger = Trigger::Action(&[&GRACEFUL_STEP, &FLICKERING_REVERIE, &PERCEPTION_DRAIN]);
const ON_LIBERATION: Trigger = Trigger::Action(&[&BENEATH_THE_SEA]);
static S1: Gear = Gear {
    name: "Cantarella S1: Embrace the Endless Waves",
    at_cast: &[Change { when: SKILLS, gains: Some(Gain { forte: [1.0, 0.0, 0.0], ..GAIN }), ..CHANGE }],
    stats: &[(MulMv, 50.0, ANY)],
    when: SKILLS,
    ..PIECE
};
static S2: Gear = Gear {
    name: "Cantarella S2: Surrender to the Illusive Reverie",
    after_hit: &[Change { when: ON_LIBERATION, gives: &[enemy(&HAZY_DREAM)], ..CHANGE }],
    stats: &[(MulMv, 245.0, ANY)],
    when: Trigger::Action(&[&JOLT]),
    ..PIECE
};
static S3: Gear = Gear {
    name: "Cantarella S3: Gaze into the Abyss",
    stats: &[(MulMv, 370.0, ANY)],
    when: ON_LIBERATION,
    grants: &[Change { when: ON_LIBERATION, gives: &[own(&MIRAGE)], ..CHANGE }],
    ..PIECE
};
static S4: Gear = Gear { name: "Cantarella S4: Behold Your Own Soul", ..PIECE };
static S5: Gear = Gear { name: "Cantarella S5: Rest in Your Reflection", ..PIECE };
static FALL_DEEPER: Gear = Gear {
    name: "Cantarella S6: Fall, Fall... and Fall Deeper into the Dream",
    duration: Duration::Frames(60 * 10),
    stats: &[(DefIgnore, 30.0, ANY)],
    ..BUFF
};
static S6: Gear = Gear {
    name: "Cantarella S6: Fall, Fall... and Fall Deeper into the Dream",
    stats: &[(MulMv, 80.0, ANY)],
    when: Trigger::Action(&[&STING1, &STING2, &STING3]),
    grants: &[Change { when: ON_LIBERATION, gives: &[own(&FALL_DEEPER)], ..CHANGE }],
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Cantarella: Talents", stats: &[(CritRate, 8.0, ANY), (BonusAtk, 11.9999997, ANY)], ..PIECE };
static MATRIX: Gear = Gear { name: "Cantarella: Matrix Buff", stats: matrix_stats!(25.0), ..PIECE };
static CANTARELLA_RESONATOR: Resonator = Resonator {
    id: 1607,
    name: "Cantarella",
    element: HAVOC,
    weapon: WeaponType::Rectifier,
    body: Body::FemaleXL,
    stats: &[(BaseHp, 11600.0, ANY), (BaseAtk, 400.0, ANY), (BaseDef, 1099.998, ANY)],
    gear: Gear {
        name: "Cantarella",
        at_cast: &[
            Change {
                when: Trigger::Action(&[&STING1]),
                takes: &[own(&STING_NEXT[1])],
                gives: &[own(&STING_NEXT[0])],
                ..CHANGE
            },
            Change {
                when: Trigger::Action(&[&STING2]),
                takes: &[own(&STING_NEXT[0])],
                gives: &[own(&STING_NEXT[1])],
                ..CHANGE
            },
            Change { when: Trigger::Action(&[&STING3]), takes: &[own(&STING_NEXT[0]), own(&STING_NEXT[1])], ..CHANGE },
        ],
        ..PIECE
    },
    talent: &TALENTS,
    matrix: Some(&MATRIX),
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [5.0, 3.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &MA,
        &MA_SWAP_IN,
        &DELUSIVE_DIVE,
        &STING1,
        &STING1_SWAP_IN,
        &STING2,
        &STING2_SWAP_IN,
        &STING3,
        &STING3_SWAP_IN,
        &GRACEFUL_STEP,
        &FLICKERING_REVERIE,
        &PERCEPTION_DRAIN,
        &BENEATH_THE_SEA,
        &RIPPLE,
        &RIPPLE_REBIRTH,
        &TIDAL_SURGE,
        &TIDAL_SURGE_REBIRTH,
        &GENTLE_TENTACLES,
    ],
    ..RESONATOR
};

pub static CANTARELLA: Loadout = Loadout {
    id: 16071,
    resonator: &CANTARELLA_RESONATOR,
    weapons: &[
        &WHISPERS_OF_SIRENS,
        &COSMIC_RIPPLES,
        &BOSON_ASTROLABE,
        &STRINGMASTER,
        &LETHEAN_ELEGY,
        &RIME_DRAPED_SPROUTS,
        &AUGMENT,
        &RADIANT_DAWN,
    ],
    sets: &[
        five(&LORELEI_MAINSLOT, &MIDNIGHT_VEIL),
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&HECATE_MAINSLOT, &EMPYREAN_ANTHEM),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Skill, Sub::Heavy])
    },
    rotations: |_| {
        vec![rotation![
            RIPPLE_REBIRTH,
            BA3,
            GRACEFUL_STEP.insta(),
            LORELEI.commit(0).then(DODGE),
            FALLACY,
            HERON.insta().then(DODGE),
            NM_CROWNLESS.insta().then(DODGE),
            HECATE,
            BENEATH_THE_SEA,
            DELUSIVE_DIVE,
            STING1,
            FLICKERING_REVERIE,
            STING1,
            STING2,
            PERCEPTION_DRAIN,
            GENTLE_TENTACLES,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};

// pub static CANTARELLA_MDPS: Loadout = Loadout {
//     id: 16072,
//     sets: &[five(&NM_CROWNLESS_MAINSLOT, &HAVOC_ECLIPSE)],
//     rotations: |_| vec![],
//     ..CANTARELLA_DEF
// };
