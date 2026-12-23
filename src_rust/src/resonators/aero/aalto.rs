use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::STATIC_MIST;

const AALTO_ACTION: Action = Action { element: AERO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..AALTO_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);

fn through_mist(f: &mut Fight, hazey: &'static Action) {
    if !f.is_held(&MIST) {
        return;
    }
    f.add_gain(&Gain { forte: [1.0, 0.0, 0.0], ..GAIN });
    if f.is_held(&S3) {
        f.queue(hazey);
        f.queue(hazey);
    }
}
const HAZEY_TRANSITION: Action = Action { node: Node::Normal, kind: Some(BASIC), ..AALTO_ACTION };
static HAZEY_BA1: Action = Action {
    label: "Basic - Half Truths 1 (S3 Hazey Transition)",
    bullets: &[Bullet { mv: Some(796.0), ..BULLET }],
    ..HAZEY_TRANSITION
};
static HAZEY_BA2: Action = Action {
    label: "Basic - Half Truths 2 (S3 Hazey Transition)",
    bullets: &[Bullet { mv: Some(1326.0), ..BULLET }],
    ..HAZEY_TRANSITION
};
static HAZEY_BA3: Action = Action {
    label: "Basic - Half Truths 3 (S3 Hazey Transition)",
    bullets: &[Bullet { mv: Some(1193.0), ..BULLET }],
    ..HAZEY_TRANSITION
};
static HAZEY_BA4: Action = Action {
    label: "Basic - Half Truths 4 (S3 Hazey Transition)",
    bullets: &[Bullet { mv: Some(1260.0), ..BULLET }],
    ..HAZEY_TRANSITION
};
static HAZEY_BA5: Action = Action {
    label: "Basic - Half Truths 5 (S3 Hazey Transition)",
    bullets: &[Bullet { mv: Some(4494.0), ..BULLET }],
    ..HAZEY_TRANSITION
};
static HAZEY_MA: Action = Action {
    label: "Mid-air - Half Truths (S3 Hazey Transition)",
    bullets: &[Bullet { mv: Some(1492.0), ..BULLET }],
    ..HAZEY_TRANSITION
};
static HAZEY_DC: Action = Action {
    label: "Dodge Counter - Half Truths (S3 Hazey Transition)",
    bullets: &[Bullet { mv: Some(5353.0), ..BULLET }],
    ..HAZEY_TRANSITION
};

static MIST: Gear = Gear { name: "Aalto: Mist", duration: Duration::Frames(174), ..BUFF };
const SPREADS_MIST: Bullet = Bullet {
    element: Some(ANY),
    kind: Some(ANY),
    subtype: Some(ANY),
    at_hit: &[Change { gives: &[own(&MIST)], ..CHANGE }],
    ..BULLET
};

static BA1: Action = Action {
    label: "Half Truths 1",
    plays: &[play(M1403, "1403001 AM_Attack01")],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| through_mist(f, &HAZEY_BA1)), ..BULLET }],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Half Truths 2",
    plays: &[play(M1403, "1403002 AM_Attack02")],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| through_mist(f, &HAZEY_BA2)), ..BULLET }],
    after: &[&BA1],
    ..BASIC_ATTACK
};
const BA3_SHOT: Bullet = Bullet { on_hit: Some(|f| through_mist(f, &HAZEY_BA3)), ..BULLET };
static BA3: Action = Action {
    label: "Half Truths 3",
    plays: &[play(M1403, "1403003 AM_Attack03")],
    bullets: &[Bullet { at: At::Hit(1), ..BA3_SHOT }, Bullet { at: At::Hit(2), ..BA3_SHOT }],
    after: &[&BA2],
    ..BASIC_ATTACK
};
static BA3_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA3, Input::SwapIn) };
const BA4_SHOT: Bullet = Bullet { on_hit: Some(|f| through_mist(f, &HAZEY_BA4)), ..BULLET };
static BA4: Action = Action {
    label: "Half Truths 4",
    plays: &[play(M1403, "1403004 AM_Attack04")],
    bullets: &[
        Bullet { at: At::Hit(1), ..BA4_SHOT },
        Bullet { at: At::Hit(2), ..BA4_SHOT },
        Bullet { at: At::Frame(30), commit: Some(24), ..SPREADS_MIST },
    ],
    after: &[&BA3],
    ..BASIC_ATTACK
};
static BA5: Action = Action {
    label: "Half Truths 5",
    plays: &[play(M1403, "1403005 AM_Attack05")],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| through_mist(f, &HAZEY_BA5)), ..BULLET }],
    after: &[&BA4],
    ..BASIC_ATTACK
};
static HA: Action = Action {
    label: "Half Truths (Charged)",
    cast: Cast::Heavy,
    end_skill: Some(52),
    cast_priority: Some(2),
    bullets: &[Bullet {
        at: At::Frame(53),
        commit: Some(52),
        mv: Some(8052.0),
        gives: &[(Kind::Energy, 300.0), (Kind::Concerto, 324.0)],
        ..BULLET
    }],
    ..AALTO_ACTION
};
const MA_SHOT: Bullet = Bullet { on_hit: Some(|f| through_mist(f, &HAZEY_MA)), ..BULLET };
const MA_DEF: Action = Action {
    label: "Half Truths",
    cast: Cast::Basic,
    kind: Some(SKILL),
    plays: &[play(M1403, "1403020 AM_Skill01_Sub_Attack")],
    bullets: &[
        Bullet { at: At::Hit(1), ..MA_SHOT },
        Bullet { at: At::Hit(2), ..MA_SHOT },
        Bullet { at: At::Hit(3), ..MA_SHOT },
        Bullet { at: At::Hit(4), ..MA_SHOT },
        Bullet { at: At::Hit(5), ..MA_SHOT },
        Bullet { at: At::Hit(6), ..MA_SHOT },
        Bullet { at: At::Hit(7), ..MA_SHOT },
        Bullet { at: At::Hit(8), ..MA_SHOT },
    ],
    casts: &[(Kind::Stamina, -500.0)],
    cast_position: Some(Position::Midair),
    ..AALTO_ACTION
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };
static DC: Action = Action {
    label: "Half Truths",
    cast: Cast::DodgeCounter,
    plays: &[play(M1403, "1403009 AM_Limit_Attack")],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| through_mist(f, &HAZEY_DC)), ..BULLET }],
    ..AALTO_ACTION
};

static SHIFT_TRICK_COOLDOWN: Cooldown = Cooldown { frames: 60 * 10, charges: 1, upgrade: Some((&S1, 60 * 6, 1)) };
static SHIFT_TRICK: Action = Action {
    label: "Shift Trick",
    cast: Cast::Skill,
    plays: &[play(M1403, "1403010 AM_Skill01_Self")],
    bullets: &[Bullet { at: At::Frame(14), commit: Some(8), ..SPREADS_MIST }],
    shared_cooldown: Some(&SHIFT_TRICK_COOLDOWN),
    gear: Gear { at_cast: &[Change { gives: &[own(&MIST_AVATAR)], ..CHANGE }], ..BUFF },
    ..AALTO_ACTION
};
static MIST_AVATAR: Gear = Gear { name: "Aalto: Mist Avatar", duration: Duration::Frames(60 * 8), ..BUFF };
static FLOWER_IN_THE_MIST: Action = Action {
    label: "Flower in the Mist",
    cast: Cast::Liberation,
    plays: &[play(M1403, "1403080 AM_Burst01")],
    casts: &[(Kind::Concerto, 0.0)],
    gear: Gear { at_cast: &[Change { gives: &[own(&GATE)], ..CHANGE }], ..BUFF },
    ..AALTO_ACTION
};
const PAST_THE_CAST: Trigger = Trigger::Not(&Trigger::Action(&[&FLOWER_IN_THE_MIST]));
static GATE: Gear = Gear {
    name: "Aalto: Gate of Quandary",
    duration: Duration::Frames(60 * 10),
    stats: &[(BonusAtk, 10.0, ANY)],
    when: PAST_THE_CAST,
    ..BUFF
};

// The mist drains one every 12 frames, and each flies as the avatar's do.
const MIST_SHOT: Bullet = Bullet {
    commit: Some(0),
    mv: Some(5965.0),
    gives: &[(Kind::Energy, 100.0), (Kind::Concerto, 150.0), (Kind::Offtune, 3450.0)],
    ..BULLET
};
const fn mist_bullet(bullets: &'static [Bullet]) -> Action {
    Action { label: "Forte - Mist Bullet", node: Node::Forte, kind: Some(SKILL), bullets, ..AALTO_ACTION }
}
static MIST_BULLETS: [Action; 6] = [
    mist_bullet(&[Bullet { at: At::Frame(60), ..MIST_SHOT }]),
    mist_bullet(&[Bullet { at: At::Frame(72), ..MIST_SHOT }]),
    mist_bullet(&[Bullet { at: At::Frame(84), ..MIST_SHOT }]),
    mist_bullet(&[Bullet { at: At::Frame(96), ..MIST_SHOT }]),
    mist_bullet(&[Bullet { at: At::Frame(108), ..MIST_SHOT }]),
    mist_bullet(&[Bullet { at: At::Frame(120), ..MIST_SHOT }]),
];
const MISTCLOAK_DEF: Action = Action {
    label: "Mistcloak Dash",
    node: Node::Forte,
    end_skill: Some(20),
    anim_priority: Some(&[(0, 6)]),
    casts: &[(Kind::Stamina, 0.0)],
    stamina_gains: &[(2, 100.0), (14, 100.0)],
    empties: [true, false, false],
    cast_position: None,
    form_of: None,
    gear: Gear {
        on_cast: Some(|f| MIST_BULLETS.iter().take(f.forte(1) as usize).for_each(|bullet| f.queue(bullet))),
        ..GROUND.gear
    },
    ..GROUND
};
static MISTCLOAK_DASH: Action = Action { input_priority: None, holds: &[&MIST], ..MISTCLOAK_DEF };
static MISTCLOAK_GATE: Action =
    Action { input_priority: Some(1), holds: &[&GATE], form_of: Some(&MISTCLOAK_DASH), ..MISTCLOAK_DEF };

static FEINT_SHOT: Action =
    Action { label: "Feint Shot", cast: Cast::Intro, plays: &[play(M1403, "1403070 AM_SkillQte")], ..AALTO_ACTION };
static DISSOLVING_MIST: Action = Action {
    label: "Dissolving Mist",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[qte(&AALTO_OUTRO)], ..CHANGE }], ..BUFF },
    ..AALTO_ACTION
};
static AALTO_OUTRO: Gear = Gear {
    name: "Aalto: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 23.0, AERO)],
    lost_on_swap: true,
    ..BUFF
};

static PERFECT_PERFORMANCE_CD: Gear =
    Gear { name: "Inherent: Perfect Performance (cooldown)", duration: Duration::Frames(60 * 30), ..BUFF };
static PERFECT_SHOT: Gear = Gear { name: "Inherent: Perfect Performance", stats: &[(CritRate, 100.0, ANY)], ..BUFF };
static INHERENT_1: Gear = Gear {
    name: "Inherent: Perfect Performance",
    at_hit: &[Change {
        when: Trigger::All(&[Trigger::Type(&[HEAVY]), Trigger::Not(&Trigger::Held(&PERFECT_PERFORMANCE_CD))]),
        gives: &[own(&PERFECT_PERFORMANCE_CD), own(&PERFECT_SHOT)],
        ..CHANGE
    }],
    after_hit: &[Change { takes: &[own(&PERFECT_SHOT)], ..CHANGE }],
    ..PIECE
};
static INHERENT_2: Gear = Gear { name: "Inherent: Mid-game Break", ..PIECE };

static S1: Gear = Gear { name: "Aalto S1: Trickster's Opening Show", ..PIECE };
static S2: Gear = Gear {
    name: "Aalto S2: Mistweaver's Debut",
    stats: &[(BonusAtk, 15.0, ANY)],
    when: Trigger::Held(&MIST_AVATAR),
    ..PIECE
};
static S3: Gear = Gear { name: "Aalto S3: Hazey Transition", ..PIECE };
static S4: Gear = Gear { name: "Aalto S4: Blake Bloom for Finale", stats: &[(DmgBonus, 30.0, SKILL)], ..PIECE };
static S5: Gear = Gear {
    name: "Aalto S5: Applause of the Lost",
    grants: &[Change { when: Trigger::Action(&[&MISTCLOAK_DASH]), gives: &[own(&S5_AERO)], ..CHANGE }],
    ..PIECE
};
static S5_AERO: Gear = Gear {
    name: "Aalto S5: Applause of the Lost",
    duration: Duration::Frames(60 * 6),
    stats: &[(DmgBonus, 25.0, AERO)],
    ..BUFF
};
static S6: Gear = Gear {
    name: "Aalto S6: Broker's Secrets",
    pays: &[
        Pay { when: Trigger::All(&[Trigger::Held(&GATE), PAST_THE_CAST]), stats: &[(CritRate, 8.0, ANY)], ..PAY },
        Pay {
            when: Trigger::All(&[Trigger::Held(&GATE), PAST_THE_CAST, Trigger::Type(&[HEAVY])]),
            stats: &[(DmgBonus, 50.0, ANY)],
            ..PAY
        },
    ],
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Aalto: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (DmgBonus, 12.0, AERO)], ..PIECE };
pub static AALTO_RESONATOR: Resonator = Resonator {
    id: 1403,
    name: "Aalto",
    element: AERO,
    weapon: WeaponType::Pistols,
    body: Body::MaleXL,
    tier: Rarity::FreeS6,
    stats: &[(BaseHp, 9850.0, ANY), (BaseAtk, 262.5, ANY), (BaseDef, 1075.5536, ANY)],
    gear: Gear { name: "Aalto", ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 15000.0,
    max_forte: [6.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA3,
        &BA3_SWAP_IN,
        &BA4,
        &BA5,
        &HA,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &SHIFT_TRICK,
        &FLOWER_IN_THE_MIST,
        &MISTCLOAK_DASH,
        &MISTCLOAK_GATE,
        &FEINT_SHOT,
        &DISSOLVING_MIST,
    ],
    ..RESONATOR
};

pub static AALTO: Loadout = Loadout {
    id: 14031,
    resonator: &AALTO_RESONATOR,
    weapons: &[&STATIC_MIST],
    sets: &[five(&HERON_MAINSLOT, &MOONLIT_CLOUDS)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Aero3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Liberation, Sub::Skill])
    },
    rotations: |sequence| {
        if sequence < 1 {
            return vec![];
        }
        vec![rotation![
            FEINT_SHOT,
            BA1,
            BA2,
            BA3,
            BA4,
            BA5,
            SHIFT_TRICK,
            FLOWER_IN_THE_MIST,
            BA1,
            BA2,
            BA3,
            BA4,
            BA5,
            HERON.insta(),
            DISSOLVING_MIST,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
