use crate::buffs::B1403;
use crate::bullets::F1403;
use crate::cooldowns::K1403;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::STATIC_MIST;

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

fn through_mist(f: &mut Fight, hazey: &'static Action) {
    if !f.is_held(&MIST) {
        return;
    }
    f.gain(&[(Forte1, 1.0)]);
    if f.is_held(&S3) {
        f.queue(hazey);
        f.queue(hazey);
    }
}
const HAZEY_TRANSITION: Action = Action { node: Node::Normal, ..ACTION };
static HAZEY_BA1: Action = Action {
    label: "Basic - Half Truths 1 (S3 Hazey Transition)",
    plays: &[play(M1403, "damage 1403001011").apart()],
    ..HAZEY_TRANSITION
};
static HAZEY_BA2: Action = Action {
    label: "Basic - Half Truths 2 (S3 Hazey Transition)",
    plays: &[play(M1403, "damage 1403002021").apart()],
    ..HAZEY_TRANSITION
};
static HAZEY_BA3: Action = Action {
    label: "Basic - Half Truths 3 (S3 Hazey Transition)",
    plays: &[play(M1403, "damage 1403003012").apart()],
    ..HAZEY_TRANSITION
};
static HAZEY_BA4: Action = Action {
    label: "Basic - Half Truths 4 (S3 Hazey Transition)",
    plays: &[play(M1403, "damage 1403004012").apart()],
    ..HAZEY_TRANSITION
};
static HAZEY_BA5: Action = Action {
    label: "Basic - Half Truths 5 (S3 Hazey Transition)",
    plays: &[play(M1403, "damage 1403005011").apart()],
    ..HAZEY_TRANSITION
};
static HAZEY_MA: Action = Action {
    label: "Mid-air - Half Truths (S3 Hazey Transition)",
    plays: &[play(M1403, "damage 1403060011").apart()],
    ..HAZEY_TRANSITION
};
static HAZEY_DC: Action = Action {
    label: "Dodge Counter - Half Truths (S3 Hazey Transition)",
    plays: &[play(M1403, "damage 1403009012").apart()],
    ..HAZEY_TRANSITION
};

const MIST_OPENS: i32 = F1403.delay(1403004003);
static MIST: Effect = Effect {
    name: "Aalto: Mist",
    rows: rows(&[bullet(1403004003)]),
    duration: Duration::Frames(F1403.frames(1403004003) - MIST_OPENS),
    ..BUFF
};
const SPREADS_MIST: Bullet =
    Bullet { element: NONE, kind: NONE, subtype: NONE, at_hit: &[Change { gives: &[own(&MIST)], ..CHANGE }], ..BULLET };

static BA1: Action = Action {
    label: "Half Truths 1",
    plays: &[play(M1403, "1403001 AM_Attack01")],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| through_mist(f, &HAZEY_BA1)), ..BULLET }],
    cast_position: Grounded,
    input_priority: 0,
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
static BA3_SWAP_IN: Action = Action { cast_position: Grounded, ..on_input(&BA3, Input::SwapIn) };
const BA4_SHOT: Bullet = Bullet { on_hit: Some(|f| through_mist(f, &HAZEY_BA4)), ..BULLET };
static BA4: Action = Action {
    label: "Half Truths 4",
    plays: &[play(M1403, "1403004 AM_Attack04")],
    bullets: &[
        Bullet { at: At::Hit(1), ..BA4_SHOT },
        Bullet { at: At::Hit(2), ..BA4_SHOT },
        Bullet { at: At::Frame(24 + MIST_OPENS), commit: Some(24), ..SPREADS_MIST },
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
    plays: &[play(M1403, "1403040 AM_AimShot_Attack 瞄准蓄力完成").later(50)],
    end_skill: Some(52),
    cast_position: Grounded,
    ..ACTION
};
static MA: Action = Action {
    label: "Half Truths",
    plays: &[play(M1403, "1403062 AM_AirAttack01_FR")],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| through_mist(f, &HAZEY_MA)), ..BULLET }],
    cast_position: Midair,
    also: &[Input::SwapIn],
    ..ACTION
};
static DC: Action = Action {
    label: "Half Truths",
    plays: &[play(M1403, "1403009 AM_Limit_Attack")],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| through_mist(f, &HAZEY_DC)), ..BULLET }],
    ..ACTION
};

static SHIFT_TRICK_COOLDOWN: Cooldown = Cooldown { upgrade: K1403.upgrade(&S1, 1403015), ..K1403.cooldown(1403010) };
static SHIFT_TRICK: Action = Action {
    label: "Shift Trick",
    plays: &[play(M1403, "1403010 AM_Skill01_Self")],
    bullets: &[Bullet { at: At::Frame(8 + MIST_OPENS), commit: Some(8), ..SPREADS_MIST }],
    shared_cooldown: Some(&SHIFT_TRICK_COOLDOWN),
    effect: Effect { at_cast: &[Change { gives: &[own(&MIST_AVATAR)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ACTION
};
static MIST_AVATAR: Effect = Effect {
    name: "Aalto: Mist Avatar",
    rows: rows(&[buff(1403020020), buff(1403020060)]),
    duration: B1403.lasts(1403020060),
    ..BUFF
};
static FLOWER_IN_THE_MIST: Action = Action {
    label: "Flower in the Mist",
    plays: &[play(M1403, "1403080 AM_Burst01")],
    casts: &[(Concerto, 0.0)],
    effect: Effect { at_cast: &[Change { gives: &[own(&GATE)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ACTION
};
const PAST_THE_CAST: Trigger = Trigger::Not(&Trigger::Action(&[&FLOWER_IN_THE_MIST]));
static GATE: Effect = Effect { name: "Aalto: Gate of Quandary", when: PAST_THE_CAST, ..B1403.buff(1403080001) };

static MIST_BULLET: Action = Action {
    label: "Forte - Mist Bullet",
    node: Node::Forte,
    plays: &[play(M1403, "bullet 1403030030").apart()],
    ..ACTION
};
const MISTCLOAK_DEF: Action = Action {
    label: "Mistcloak Dash",
    node: Node::Forte,
    end_skill: Some(20),
    anim_priority: &[(0, 6)],
    casts: &[(Stamina, 0.0)],
    stamina_gains: &[(2, 100.0), (14, 100.0)],
    empties: &[Forte1],
    cast_position: Position::Any,
    form_of: None,
    effect: Effect {
        // The mist drains one every 12 frames
        on_cast: Some(|f| (0..f.forte(1) as i32).for_each(|n| f.queue_after(&MIST_BULLET, 12 * n))),
        ..GROUND.effect
    },
    ..GROUND
};
static MISTCLOAK_DASH: Action = Action { input_priority: 0, holds: &[&MIST], ..MISTCLOAK_DEF };
static MISTCLOAK_GATE: Action =
    Action { input_priority: 1, holds: &[&GATE], form_of: Some(&MISTCLOAK_DASH), ..MISTCLOAK_DEF };

static FEINT_SHOT: Action = Action { label: "Feint Shot", plays: &[play(M1403, "1403070 AM_SkillQte")], ..ACTION };
static DISSOLVING_MIST: Action = Action {
    label: "Dissolving Mist",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&AALTO_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static AALTO_OUTRO: Effect = Effect { name: "Aalto: Outro", ..B1403.buff(2002200911) };

static PERFECT_PERFORMANCE_CD: Effect = Effect {
    name: "Inherent: Perfect Performance (cooldown)",
    duration: Duration::Time(B1403.cooldown(1403907001)),
    stats: &[],
    ..B1403.buff(1403907001)
};
const PERFECT_SHOT: Trigger =
    Trigger::All(&[Trigger::Action(&[&HA]), Trigger::Not(&Trigger::Held(&PERFECT_PERFORMANCE_CD))]);
static INHERENT_1: Effect = Effect {
    name: "Inherent: Perfect Performance",
    when: PERFECT_SHOT,
    after_hit: &[Change { when: PERFECT_SHOT, gives: &[own(&PERFECT_PERFORMANCE_CD)], ..CHANGE }],
    ..B1403.buff(1403907001).worn()
};
static INHERENT_2: Effect = Effect { name: "Inherent: Mid-game Break", ..PIECE };

static S1: Effect = Effect { name: "Aalto S1: Trickster's Opening Show", ..PIECE };
static S2: Effect =
    Effect { name: "Aalto S2: Mistweaver's Debut", when: Trigger::Held(&MIST_AVATAR), ..B1403.buff(1403901011).worn() };
static S3: Effect = Effect { name: "Aalto S3: Hazey Transition", ..PIECE };
static S4: Effect = Effect {
    name: "Aalto S4: Blake Bloom for Finale",
    when: Trigger::Action(&[&SHIFT_TRICK, &MIST_BULLET]),
    ..B1403.buff(1403904020).worn()
};
static S5: Effect = Effect {
    name: "Aalto S5: Applause of the Lost",
    rows: rows(&[buff(1403905001)]),
    at_cast: &[Change { when: Trigger::Action(&[&MISTCLOAK_DASH]), gives: &[own(&S5_AERO)], ..CHANGE }],
    ..PIECE
};
static S5_AERO: Effect = Effect { name: "Aalto S5: Applause of the Lost", ..B1403.buff(1403905002) };
static S6: Effect = Effect {
    name: "Aalto S6: Broker's Secrets",
    rows: rows(&[buff(1403906001), buff(1403906011), buff(1403906010)]),
    stats: &[B1403.line(1403906011), B1403.line(1403906010)],
    when: Trigger::All(&[Trigger::Held(&GATE), PAST_THE_CAST]),
    ..PIECE
};

pub static AALTO_RESONATOR: Resonator =
    Resonator { tier: Rarity::FreeS6, max_forte: Some([6.0, 0.0, 0.0]), ..resonator!(1403, "Aalto") };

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
    ..LOADOUT
};
