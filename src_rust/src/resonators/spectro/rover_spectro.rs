use crate::echoes::jinzhou::{FALLACY, FALLACY_MAINSLOT, HERON, HERON_MAINSLOT, MOONLIT_CLOUDS, REJUVENATING_GLOW};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{BLAZING_BRILLIANCE, RED_SPRING};

const ROVER_ACTION: Action = Action { element: SPECTRO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..ROVER_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);

static RESONANCE_READY: Gear = Gear { name: "Spectro Rover: Heavy Attack Resonance Ready", ..BUFF };
static AFTERTUNE_READY: Gear = Gear { name: "Spectro Rover: Heavy Attack Aftertune Ready", ..BUFF };
static ECHOES_READY: Gear = Gear { name: "Spectro Rover: Resonating Echoes Ready", ..BUFF };
const READIES_RESONANCE: Gear = Gear { at_cast: &[Change { gives: &[own(&RESONANCE_READY)], ..CHANGE }], ..BUFF };
const READIES_AFTERTUNE: &[Bullet] =
    &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&AFTERTUNE_READY)], ..CHANGE }], ..BULLET }];

static BA1: Action = Action {
    label: "Vibration Manifestation 1",
    plays: &[play(M1502, "1502001 AM_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Vibration Manifestation 2",
    plays: &[play(M1502, "1502002 AM_Attack02")],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Vibration Manifestation 3",
    plays: &[play(M1502, "1502003 AM_Attack03")],
    after: &[&BA2],
    gear: READIES_RESONANCE,
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Vibration Manifestation 4",
    plays: &[play(M1502, "1502004 AM_Attack04")],
    after: &[&BA3],
    ..BASIC_ATTACK
};
const MA_DEF: Action = Action {
    label: "Vibration Manifestation Plunge",
    cast: Cast::Basic,
    plays: &[play(M1502, "1502009 AM_AirAttack_End midair")],
    cast_position: Some(Position::Midair),
    end_position: GROUNDED,
    ..ROVER_ACTION
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };
static DC: Action = Action {
    label: "Vibration Manifestation",
    cast: Cast::DodgeCounter,
    plays: &[play(M1502, "1502007 AM_LimitAttack_01")],
    bullets: READIES_AFTERTUNE,
    ..ROVER_ACTION
};

static HA: Action = Action {
    label: "Vibration Manifestation",
    cast: Cast::Heavy,
    plays: &[play(M1502, "1502008 AM_Attack09")],
    gear: READIES_RESONANCE,
    ..ROVER_ACTION
};
static RESONANCE: Action = Action {
    label: "Resonance",
    kind: Some(HEAVY),
    plays: &[play(M1502, "1502006 AM_Attack_EX01")],
    bullets: READIES_AFTERTUNE,
    after: &[&BA3, &HA],
    holds: &[&RESONANCE_READY],
    gear: Gear { at_cast: &[Change { takes: &[own(&RESONANCE_READY)], ..CHANGE }], ..BUFF },
    ..BASIC_ATTACK
};
static AFTERTUNE: Action = Action {
    label: "Aftertune",
    kind: Some(HEAVY),
    plays: &[play(M1502, "1502016 AM_Attack_EX02 Debuff")],
    after: &[&RESONANCE, &DC],
    holds: &[&AFTERTUNE_READY],
    gear: Gear { at_cast: &[Change { takes: &[own(&AFTERTUNE_READY)], ..CHANGE }], ..BUFF },
    ..BASIC_ATTACK
};

static SKILL_CD: Cooldown = Cooldown { frames: 60 * 6, ..COOLDOWN };
static RESONATING_SLASHES: Action = Action {
    label: "Resonating Slashes",
    cast: Cast::Skill,
    plays: &[play(M1502, "1502100 AM_Skill01")],
    shared_cooldown: Some(&SKILL_CD),
    ..ROVER_ACTION
};
static RESONATING_SPIN: Action = Action {
    label: "Resonating Spin",
    cast: Cast::Skill,
    node: Node::Forte,
    plays: &[play(M1502, "1502101 AM_Skill02")],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { gives: &[enemy(&FRAZZLE).n(2), enemy(&SHIMMER)], ..CHANGE }],
        ..BULLET
    }],
    shared_cooldown: Some(&SKILL_CD),
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, 50.0)],
    gear: Gear { at_cast: &[Change { gives: &[own(&ECHOES_READY)], ..CHANGE }], ..BUFF },
    ..ROVER_ACTION
};
const SKILLS: Trigger = Trigger::Action(&[&RESONATING_SLASHES, &RESONATING_SPIN]);
static RESONATING_ECHOES: Action = Action {
    label: "Resonating Echoes",
    kind: Some(SKILL),
    node: Node::Forte,
    plays: &[play(M1502, "1502401 AM_Attack05")],
    after: &[&RESONATING_SPIN],
    holds: &[&ECHOES_READY],
    gear: Gear { at_cast: &[Change { takes: &[own(&ECHOES_READY)], ..CHANGE }], ..BUFF },
    ..BASIC_ATTACK
};

static ECHOING_ORCHESTRA: Action = Action {
    label: "Echoing Orchestra",
    cast: Cast::Liberation,
    plays: &[play(M1502, "1502301 AM_Burst01")],
    bullets: &[Bullet {
        at: At::Hit(1),
        at_hit: &[Change { gives: &[own(&HEALS), enemy(&FRAZZLE).n(6)], ..CHANGE }],
        ..BULLET
    }],
    casts: &[(Kind::Energy, -12500.0)],
    ..ROVER_ACTION
};
static WAVESHOCK: Action =
    Action { label: "Waveshock", cast: Cast::Intro, plays: &[play(M1502, "1502501 AM_SkillQte")], ..ROVER_ACTION };
static INSTANT: Action = Action { label: "Instant", cast: Cast::Outro, end_skill: Some(0), ..ROVER_ACTION };

static INHERENT_1: Gear = Gear {
    name: "Inherent: Reticence",
    stats: &[(DmgBonus, 60.0, ANY)],
    when: Trigger::Action(&[&RESONATING_ECHOES]),
    ..PIECE
};
static SILENT_LISTENER: Gear = Gear {
    name: "Inherent: Silent Listener",
    duration: Duration::Frames(60 * 5),
    stats: &[(BonusAtk, 15.0, ANY)],
    ..BUFF
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Silent Listener",
    grants: &[Change { when: Trigger::Action(&[&RESONANCE]), gives: &[own(&SILENT_LISTENER)], ..CHANGE }],
    ..PIECE
};

static S1: Gear = Gear {
    name: "Spectro Rover S1: Odyssey of Beginnings",
    at_cast: &[Change { when: SKILLS, gives: &[own(&S1_CRIT)], ..CHANGE }],
    ..PIECE
};
static S1_CRIT: Gear = Gear {
    name: "Spectro Rover S1: Odyssey of Beginnings",
    duration: Duration::Frames(60 * 7),
    stats: &[(CritRate, 15.0, ANY)],
    ..BUFF
};
static S2: Gear = Gear { name: "Spectro Rover S2: Microcosmic Murmurs", stats: &[(DmgBonus, 20.0, SPECTRO)], ..PIECE };
static S3: Gear = Gear { name: "Spectro Rover S3: Visages of Dust", stats: &[(ER, 20.0, ANY)], ..PIECE };
static S4: Gear = Gear { name: "Spectro Rover S4: Resonating Lamella", ..PIECE };
static S5: Gear = Gear { name: "Spectro Rover S5: Temporal Virtuoso", stats: &[(DmgBonus, 40.0, LIBERATION)], ..PIECE };
static S6: Gear = Gear {
    name: "Spectro Rover S6: Echoes of Wanderlust",
    at_end: &[Change { when: SKILLS, gives: &[enemy(&S6_RES_SHRED)], ..CHANGE }],
    ..PIECE
};
static S6_RES_SHRED: Gear = Gear {
    name: "Spectro Rover S6: Echoes of Wanderlust",
    duration: Duration::Frames(60 * 20),
    stats: &[(ResReduce, 10.0, SPECTRO)],
    at_end: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Intro]), Trigger::Held(&ROVER_SPECTRO_RESONATOR.gear)]),
        takes: &[enemy(&S6_RES_SHRED)],
        ..CHANGE
    }],
    ..BUFF
};

static TALENTS: Gear =
    Gear { name: "Spectro Rover: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (DmgBonus, 12.0, SPECTRO)], ..PIECE };
static ROVER_BREAK: Action = tune_break(91, 70, SWORD_BREAK);
pub static ROVER_SPECTRO_RESONATOR: Resonator = Resonator {
    id: 1501,
    name: "Spectro Rover",
    element: SPECTRO,
    weapon: WeaponType::Sword,
    body: Body::FemaleM,
    tier: Rarity::FreeS6,
    stats: &[(BaseHp, 11400.0, ANY), (BaseAtk, 375.0, ANY), (BaseDef, 1368.8864, ANY)],
    gear: Gear { name: "Spectro Rover", ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [100.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &BA4,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &HA,
        &RESONANCE,
        &AFTERTUNE,
        &RESONATING_SLASHES,
        &RESONATING_SPIN,
        &RESONATING_ECHOES,
        &ECHOING_ORCHESTRA,
        &WAVESHOCK,
        &INSTANT,
        &ROVER_BREAK,
    ],
    ..RESONATOR
};

static OUTRO_OR_SWAP: Action = Action {
    label: "Outro Or Swap Resolver",
    cast: Cast::Outro,
    resolve: Some(|f, view| f.pick(f.active, Input::SwapOut, view).map(|p| p.action)),
    ..ACTION
};
pub static ROVER_SPECTRO: Loadout = Loadout {
    id: 15011,
    resonator: &ROVER_SPECTRO_RESONATOR,
    weapons: &[&EMERALD_OF_GENESIS, &BLAZING_BRILLIANCE, &RED_SPRING, &LUMINGLOSS, &FEATHER_EDGE],
    sets: &[five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW), five(&HERON_MAINSLOT, &MOONLIT_CLOUDS)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Spectro3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Skill]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Skill, Sub::Heavy])
    },
    rotations: |_| {
        let heavies = || rotation![HA, RESONANCE, AFTERTUNE];
        let ending = [heavies(), heavies(), rotation![RESONATING_SPIN, FALLACY, HERON.insta(), INSTANT]].concat();
        let opener = [rotation![SWAP_IN, BA2], heavies(), rotation![RESONATING_SPIN, ECHOING_ORCHESTRA]].concat();
        let intro = rotation![WAVESHOCK, RESONATING_SPIN, RESONATING_ECHOES, ECHOING_ORCHESTRA];
        let fast = rotation![
            START,
            BA2.insta(),
            ECHOING_ORCHESTRA,
            RESONATING_SLASHES.insta(),
            SWAP,
            WAVESHOCK,
            ECHOING_ORCHESTRA,
            RESONATING_SPIN.insta(),
            FALLACY,
            HERON.insta(),
            OUTRO_OR_SWAP,
        ];
        vec![[opener, ending.clone(), intro, ending].concat(), fast]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
