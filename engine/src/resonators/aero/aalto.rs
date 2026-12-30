use crate::buffs::B1403;
use crate::bullets::F1403;
use crate::cooldowns::K1403;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::STATIC_MIST;

presses!(
    1403,
    aiming: never,
    tag(2138622760): never,
    skill(1403015): never,
    skill(1403040): never,
    skill(1403072): never,
);
pieces!(1403);

static MIST_DROP_GAP: Effect = Effect { rows: rows(&[buff(1403090005)]), duration: B1403.lasts(1403090005), ..BUFF };
fn through_mist(f: &mut Fight, drops: f64, hazey: &'static Action) {
    if !f.is_held(&MIST) {
        return;
    }
    if !f.is_held(&MIST_DROP_GAP) {
        f.gain(&[(Forte1, drops)]);
        f.apply(&MIST_DROP_GAP, 1);
    }
    if f.is_held(&S3) {
        f.queue(hazey);
        f.queue(hazey);
    }
}
const HAZEY_TRANSITION: Action = Action { node: Node::Normal, ..ACTION };
static HAZEY_BA1: Action = Action {
    name: named("Basic - Half Truths").stage(1).note("S3 Hazey Transition"),
    plays: &[play(M1403, "damage 1403001011").apart()],
    ..HAZEY_TRANSITION
};
static HAZEY_BA2: Action = Action {
    name: named("Basic - Half Truths").stage(2).note("S3 Hazey Transition"),
    plays: &[play(M1403, "damage 1403002021").apart()],
    ..HAZEY_TRANSITION
};
static HAZEY_BA3: Action = Action {
    name: named("Basic - Half Truths").stage(3).note("S3 Hazey Transition"),
    plays: &[play(M1403, "damage 1403003012").apart()],
    ..HAZEY_TRANSITION
};
static HAZEY_BA4: Action = Action {
    name: named("Basic - Half Truths").stage(4).note("S3 Hazey Transition"),
    plays: &[play(M1403, "damage 1403004012").apart()],
    ..HAZEY_TRANSITION
};
static HAZEY_BA5: Action = Action {
    name: named("Basic - Half Truths").stage(5).note("S3 Hazey Transition"),
    plays: &[play(M1403, "damage 1403005011").apart()],
    ..HAZEY_TRANSITION
};
static HAZEY_MA: Action = Action {
    name: named("Mid-air - Half Truths").note("S3 Hazey Transition"),
    plays: &[play(M1403, "damage 1403060011").apart()],
    ..HAZEY_TRANSITION
};
static HAZEY_DC: Action = Action {
    name: named("Dodge Counter - Half Truths").note("S3 Hazey Transition"),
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
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| through_mist(f, 1.0, &HAZEY_BA1)), ..BULLET }],
    ..presses::BA1
};
static BA2: Action = Action {
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| through_mist(f, 1.0, &HAZEY_BA2)), ..BULLET }],
    ..presses::BA2
};
const BA3_SHOT: Bullet = Bullet { on_hit: Some(|f| through_mist(f, 1.0, &HAZEY_BA3)), ..BULLET };
static BA3: Action =
    Action { bullets: &[Bullet { at: At::Hit(1), ..BA3_SHOT }, Bullet { at: At::Hit(2), ..BA3_SHOT }], ..presses::BA3 };
static BA4: Action = Action {
    bullets: &[
        // The mist turns the second shot alone.
        Bullet { at: At::Hit(2), on_hit: Some(|f| through_mist(f, 1.0, &HAZEY_BA4)), ..BULLET },
        Bullet { at: At::Frame(24 + MIST_OPENS), commit: Some(24), ..SPREADS_MIST },
    ],
    ..presses::BA4
};
static BA5: Action = Action {
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| through_mist(f, 2.0, &HAZEY_BA5)), ..BULLET }],
    ..presses::BA5
};
const CHARGED_SHOT: Play = play(M1403, "1403040 AM_AimShot_Attack 瞄准蓄力完成").later(50);
static HA: Action = Action { plays: &[CHARGED_SHOT], end_skill: Some(52), cast_position: Grounded, ..ACTION };
static MA: Action = Action {
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| through_mist(f, 1.0, &HAZEY_MA)), ..BULLET }],
    plays: &[play(M1403, "1403062 AM_AirAttack01_FR")],
    ..presses::BA
};
static DC: Action = Action {
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| through_mist(f, 2.0, &HAZEY_DC)), ..BULLET }],
    ..presses::DC
};

static SHIFT_TRICK_COOLDOWN: Cooldown = Cooldown { upgrade: K1403.upgrade(&S1, 1403015), ..K1403.cooldown(1403010) };
static SHIFT_TRICK: Action = Action {
    bullets: &[Bullet { at: At::Frame(8 + MIST_OPENS), commit: Some(8), ..SPREADS_MIST }],
    shared_cooldown: Some(&SHIFT_TRICK_COOLDOWN),
    effect: Effect { at_cast: &[Change { gives: &[own(&MIST_AVATAR)], ..CHANGE }], ..BUFF },
    ..presses::SHIFT_TRICK
};
static MIST_AVATAR: Effect = Effect {
    name: "Aalto: Mist Avatar",
    rows: rows(&[buff(1403020020), buff(1403020060)]),
    duration: B1403.lasts(1403020060),
    ..BUFF
};
static FLOWER_IN_THE_MIST: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&GATE)], ..CHANGE }], ..BUFF },
    ..presses::FLOWER_IN_THE_MIST
};
const PAST_THE_CAST: Trigger = Trigger::Not(&Trigger::Action(&[&FLOWER_IN_THE_MIST]));
static GATE: Effect = Effect { name: "Aalto: Gate of Quandary", when: PAST_THE_CAST, ..B1403.buff(1403080001) };

static MIST_BULLET: Action = Action {
    name: named("Forte - Mist Bullet"),
    node: Node::Forte,
    plays: &[play(M1403, "bullet 1403030030").apart()],
    ..ACTION
};
const MISTCLOAK_DEF: Action = Action {
    name: named("Mistcloak Dash"),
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

static DISSOLVING_MIST: Action = Action {
    name: named("Dissolving Mist"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&AALTO_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static AALTO_OUTRO: Effect = Effect { name: "Aalto: Outro", ..B1403.buff(2002200911) };

static PERFECT_PERFORMANCE_CD: Effect = Effect {
    name: "Inherent: Perfect Performance (cooldown)",
    duration: B1403.cooldown(1403907001),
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

static S2: Effect =
    Effect { name: "Aalto S2: Mistweaver's Debut", when: Trigger::Held(&MIST_AVATAR), ..B1403.buff(1403901011).worn() };
static S3: Effect = pieces::S3;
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
