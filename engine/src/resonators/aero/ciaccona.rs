use crate::buffs::B1407;
use crate::cooldowns::K1407;
use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{FLEURDELYS, FLEURDELYS_MAINSLOT, GUSTS_OF_WELKIN, NM_KELPIE_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::SOLAR_FLAME;
use crate::weapons::pistol::WOODLAND_ARIA;
use crate::weapons::standard::{PHASIC_HOMOGENIZER, STATIC_MIST};

const CIACCONA_ACTION: Action = Action { renames: &[(Forte3, Kind::None)], ..ACTION };
const BASIC_ATTACK: Action = Action { input_priority: 1, ..CIACCONA_ACTION };
const ERODES: Bullet = Bullet { at_hit: &[Change { gives: &[enemy(&EROSION)], ..CHANGE }], ..BULLET };

static BA1: Action = Action {
    label: "Quadruple Time Steps 1",
    plays: &[play(M1407, "1407001 AM_Attack01 2"), play(M1407, "1407001 AM_Attack01")],
    cast_position: Grounded,
    input_priority: 0,
    also: &[Input::SwapIn],
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Quadruple Time Steps 2",
    plays: &[play(M1407, "1407002 AM_Attack02 2"), play(M1407, "1407002 AM_Attack02")],
    after: &[&BA1, &HARMONIC_ALLEGRO],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Quadruple Time Steps 3",
    plays: &[play(M1407, "1407003 AM_Attack03 2"), play(M1407, "1407003 AM_Attack03")],
    after: &[&BA2, &ROAMING_WITH_THE_WIND],
    ..BASIC_ATTACK
};
static BA3_HOLD_AFTER_INTRO: Action =
    Action { input_priority: 2, after: &[&ROAMING_WITH_THE_WIND], ..on_input(&BA3, Input::BasicHold) };
static BA4: Action = Action {
    label: "Quadruple Time Steps 4",
    plays: &[play(M1407, "1407004 AM_Attack04_Qin"), play(M1407, "1407004 AM_Attack04_Qin 2").apart()],
    after: &[&BA3, &MA2, &DC],
    casts: &[(Forte1, 1.0), (Energy, 0.0)],
    bullets: &[
        Bullet { at: At::Hit(4), ..ERODES },
        Bullet {
            at: At::Frame(80),
            commit: Some(0),
            element: NONE,
            kind: NONE,
            subtype: NONE,
            at_hit: &[Change { gives: &[team(&SOLO_CONCERT)], ..CHANGE }],
            ..BULLET
        },
    ],
    ..BASIC_ATTACK
};
const BA4_S6_PLAY: Play = play(M1407, "1407004 AM_Attack04_Qin 151c8a9a");
const SOLO_CONCERT_PLAY: Play = Play { hits: &[BA4_S6_PLAY.hits[4]], ..BA4_S6_PLAY };
static SOLO_CONCERT_S6: Action = Action {
    label: "Basic - Solo Concert (S6)",
    node: Node::Normal,
    plays: &[SOLO_CONCERT_PLAY.apart()],
    ..CIACCONA_ACTION
};
static HA: Action = Action {
    label: "Attack",
    plays: &[play(M1407, "1407010 AM_Attack_Hold 2")],
    end_position: Midair,
    cast_position: Grounded,
    ..CIACCONA_ACTION
};
// The aimed shots are the hold's length, not a state: disabled.
// const AIMED: Action = Action {
//     cast: Cast::Heavy, kind: HEAVY, node: Node::Normal, input: Input::BasicHold, cast_priority: 2,
//     ..CIACCONA_ACTION
// };
// static AIMED_SHOT: Action = Action {
//     label: "Heavy - Aimed Shot",
//     bullets: &[Bullet {
//         mv: Some(3261.0),
//         gives: &[(Energy, 50.0), (Concerto, 160.0), (Offtune, 1600.0)],
//         ..BULLET
//     }],
//     ..AIMED
// };
// static CHARGED_SHOT: Action = Action {
//     label: "Heavy - Fully Charged Aimed Shot",
//     bullets: &[Bullet {
//         mv: Some(7337.0),
//         gives: &[(Energy, 113.0), (Concerto, 360.0), (Offtune, 3600.0)],
//         ..BULLET
//     }],
//     ..AIMED
// };
static MA1: Action = Action {
    label: "Attack 1",
    plays: &[play(M1407, "1407021 AM_AirAttack01 2"), play(M1407, "1407021 AM_AirAttack01")],
    cast_position: Midair,
    input_priority: 0,
    ..BASIC_ATTACK
};
const MA2_DEF: Action = Action {
    label: "Attack 2",
    plays: &[
        play(M1407, "1407022 AM_AirAttack_Start"),
        play(M1407, "1407022 AM_AirAttack_End 2"),
        play(M1407, "1407022 AM_AirAttack_End"),
    ],
    cast_position: Midair,
    end_position: Grounded,
    ..BASIC_ATTACK
};
static MA2: Action = Action { after: &[&MA1], ..MA2_DEF };
static MA2_SWAP_IN: Action = Action { casts: &[(Stamina, 0.0)], input: Input::SwapIn, form_of: Some(&MA2), ..MA2_DEF };
static DC: Action = Action {
    label: "Quadruple Time Steps",
    plays: &[play(M1407, "1407030 AM_Move_Attack 2"), play(M1407, "1407030 AM_Move_Attack")],
    ..CIACCONA_ACTION
};

static SKILL_COOLDOWN: Cooldown = Cooldown { upgrade: K1407.upgrade(&S3, 1407104), ..K1407.cooldown(1407101) };
static HARMONIC_ALLEGRO: Action = Action {
    label: "Harmonic Allegro",
    plays: &[play(M1407, "1407101 AM_Skill01")],
    shared_cooldown: Some(&SKILL_COOLDOWN),
    bullets: &[Bullet { at: At::Hit(1), ..ERODES }],
    cast_position: Grounded,
    ..CIACCONA_ACTION
};
static QUADRUPLE_DOWNBEAT: Action = Action {
    label: "Quadruple Downbeat",
    node: Node::Forte,
    plays: &[play(M1407, "1407111 AM_Skill03")],
    input_priority: 1,
    needs: &[Need::Least(Forte1, 3.0)],
    casts: &[(Forte1, -3.0)],
    bullets: &[Bullet { at: At::Hit(11), ..ERODES }],
    ..CIACCONA_ACTION
};

const SONG_TICK: Hit = play(M1407, "bullet 1407200010").hits[0];
const fn cadenza(tonic: Hook, last: Hook) -> [Bullet; 21] {
    let mut out = [Bullet { at: At::Hit(1), on_hit: Some(gain_shield), ..BULLET }; 21];
    let mut n = 1;
    while n < 21 {
        out[n] = Bullet {
            at: At::Frame(if n == 1 { 246 } else { 130 + 98 * n as i32 }),
            commit: Some(220),
            mv: Some(SONG_TICK.mv),
            gives: SONG_TICK.gives,
            on_hit: Some(if n < 20 { tonic } else { last }),
            ..BULLET
        };
        n += 1;
    }
    out
}
// Priority 10 for the time stop only: held longer it would bar a swap for all 2240 frames
const TRIPLE_CADENZA: Action = Action {
    cast_position: Grounded,
    element: AERO,
    scaling: Scaling::Atk,
    kind: LIBERATION,
    plays: &[play(M1407, "1407200 AM_Burst01")],
    anim_priority: &[(0, 10), (220, 2)],
    casts: &[(Concerto, 2000.0)],
    effect: Effect { at_cast: &[Change { gives: &[team(&RECITAL)], ..CHANGE }], ..BUFF },
    ..CIACCONA_ACTION
};
static CADENZA: Action = Action {
    label: "Singer's Triple Cadenza",
    bullets: &cadenza(
        |f| f.apply_on(f.enemy(), &EROSION, 1),
        |f| {
            f.apply_on(f.enemy(), &EROSION, 1);
            f.revoke_on(f.team(), &RECITAL);
        },
    ),
    ..TRIPLE_CADENZA
};
// The yellow Tonic is an on-screen button in the game: the hold input stands in for it
static CADENZA_YELLOW: Action = Action {
    label: "Singer's Triple Cadenza (Yellow Tonic)",
    input: Input::LiberationHold,
    bullets: &cadenza(
        |f| f.apply_on(f.enemy(), &FRAZZLE, 1),
        |f| {
            f.apply_on(f.enemy(), &FRAZZLE, 1);
            f.revoke_on(f.team(), &RECITAL);
        },
    ),
    ..TRIPLE_CADENZA
};
const CADENZAS: &[&Action] = &[&CADENZA, &CADENZA_YELLOW];
fn end_recital(f: &mut Fight) {
    f.cancel(CADENZAS);
    f.revoke_on(f.team(), &RECITAL);
}
static ROAMING_WITH_THE_WIND: Action = Action {
    label: "Roaming with the Wind",
    plays: &[play(M1407, "1407300 AM_SkillQte")],
    casts: &[(Forte1, 1.0)],
    bullets: &[Bullet { at: At::Hit(1), ..ERODES }],
    ..CIACCONA_ACTION
};
static WINDCALLING_TUNE_CAST: Action = Action {
    label: "Windcalling Tune",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[team(&WINDCALLING_TUNE)], ..CHANGE }], ..BUFF },
    ..CIACCONA_ACTION
};
static TUNE_BREAK: Action = Action {
    blocks: Blocks { swap: Some(96), ..BLOCKS },
    anim_priority: &[(0, 11), (97, 3)],
    ..tune_break(97, 70, &[break_hit(72, 72, 160000.0)])
};

static SOLO_CONCERT: Effect = Effect {
    name: "Ciaccona: Solo Concert",
    rows: rows(&[buff(1407100014), buff(1407100010)]),
    duration: Duration::Frames(0),
    ..B1407.buff(1407100014)
};
static RECITAL: Effect = Effect {
    name: "Ciaccona: Recital",
    rows: rows(&[buff(1407100080), buff(1407800010), buff(1407800011)]),
    pays: &[Pay {
        when: Trigger::If(|f| f.stacks_on(f.member_of(&CIACCONA_RESONATOR), &S2) > 0),
        stats: &[B1407.line(1407800011)],
        by: Some(&S2),
        ..PAY
    }],
    ..BUFF
};
static WINDCALLING_TUNE: Effect = Effect {
    name: "Ciaccona: Outro",
    rows: rows(&[buff(1407000111), buff(1407000113)]),
    duration: B1407.lasts(1407000111),
    stats: &[B1407.line(1407000113)],
    ..BUFF
};
static INHERENT_1: Effect = Effect { name: "Inherent: Interlude Tune", ..PIECE };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Winds of Rinascita",
    when: Trigger::Action(&[&QUADRUPLE_DOWNBEAT]),
    ..B1407.buff(1407000020).worn()
};
// static MATRIX_TEAM: Effect = Effect {
//     name: "Ciaccona: Matrix Buff",
//     duration: Duration::Frames(60 * 30),
//     stats: &[(DmgBonus, 20.0, AERO)],
//     ..BUFF
// };
// static MATRIX: Effect = Effect {
//     name: "Ciaccona: Matrix Buff",
//     stats: matrix_stats!(20.0),
//     at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&MATRIX_TEAM)], ..CHANGE }],
//     ..PIECE
// };

static WHERE_WIND_SINGS: Effect = Effect { name: "Ciaccona S1: Where Wind Sings", ..B1407.buff(1407000031) };
static S1: Effect = Effect {
    name: "Ciaccona S1: Where Wind Sings",
    rows: rows(&[buff(1407000030)]),
    at_cast: &[Change { when: Trigger::Cast(&[Cast::Basic]), gives: &[own(&WHERE_WIND_SINGS)], ..CHANGE }],
    ..PIECE
};
static S2: Effect = Effect { name: "Ciaccona S2: Song of the Four Seasons", ..PIECE };
static S3: Effect = Effect {
    name: "Ciaccona S3: Starlit Improv",
    rows: rows(&[buff(1407800020)]),
    at_cast: &[Change { when: Trigger::Action(&[&BA4]), gains: &[(Forte1, 1.0)], ..CHANGE }],
    ..PIECE
};
static S4: Effect = Effect {
    name: "Ciaccona S4: Toccata and Fugue",
    rows: rows(&[buff(1407000060)]),
    pays: &[
        Pay { when: Trigger::Action(&[&QUADRUPLE_DOWNBEAT]), stats: &[B1407.line(1407000060)], ..PAY },
        Pay { when: Trigger::Type(&[LIBERATION]), stats: &[B1407.line(1407000060)], ..PAY },
    ],
    ..PIECE
};
static S5: Effect = Effect { name: "Ciaccona S5: Eternal Idyll to Lasting Summer", ..B1407.buff(1407000070).worn() };
static S6: Effect = Effect {
    name: "Ciaccona S6: Unending Cadence",
    rows: rows(&[buff(1407000080)]),
    at_cast: &[Change { when: Trigger::Action(&[&BA4]), plays: &[&SOLO_CONCERT_S6], ..CHANGE }],
    ..PIECE
};

pub static CIACCONA_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Ciaccona",
        on_cast: Some(|f| {
            let pressed = f.press.input != Input::None && !f.press.swap_out && !f.triggered;
            if pressed && !f.runs_any(CADENZAS) {
                end_recital(f);
            }
            if !f.press.cast.is_dodge() {
                return;
            }
            let resumes = [(&BA2, &BA1), (&BA3, &BA2), (&MA1, &MA1)];
            if let Some((_, stage)) = resumes.into_iter().find(|(stopped, _)| f.after(stopped)) {
                f.chain_as(stage.press());
            }
        }),
        ..PIECE
    },
    sent_off: Some(|f| {
        end_recital(f);
        f.revoke_on(f.team(), &SOLO_CONCERT);
    }),
    // matrix: Some(&MATRIX),
    max_forte: Some([3.0, 0.0, 0.0]),
    ..resonator!(1407, "Ciaccona")
};

fn rotation_with(cadenza: &'static Action) -> Vec<Word> {
    rotation![
        SWAP_IN,
        BA1,
        HARMONIC_ALLEGRO,
        BA2,
        BA3,
        BA4.commit(0),
        JUMP,
        MA1,
        MA2,
        BA4.commit(0),
        JUMP,
        MA1,
        MA2,
        BA4,
        QUADRUPLE_DOWNBEAT,
        HERON.insta().then(DODGE),
        FLEURDELYS,
        cadenza.step(),
        WINDCALLING_TUNE_CAST,
        ROAMING_WITH_THE_WIND,
        BA3,
        BA4.commit(0),
        JUMP,
        MA1,
        MA2,
        BA4,
        HARMONIC_ALLEGRO,
        QUADRUPLE_DOWNBEAT,
        HERON.insta().then(DODGE),
        FLEURDELYS,
        cadenza.step(),
        WINDCALLING_TUNE_CAST,
    ]
}
// fn rotation_s3() -> Vec<Word> {
//     rotation![
//         SWAP_IN, BA1,
//         HARMONIC_ALLEGRO, BA2, BA3, BA4.commit(0), JUMP, MA1, MA2, BA4,
//         HARMONIC_ALLEGRO, QUADRUPLE_DOWNBEAT, HERON.insta().then(DODGE), FLEURDELYS, CADENZA, WINDCALLING_TUNE_CAST,
//         ROAMING_WITH_THE_WIND, BA3, BA4,
//         HARMONIC_ALLEGRO, QUADRUPLE_DOWNBEAT, HARMONIC_ALLEGRO, HERON.insta().then(DODGE), FLEURDELYS, CADENZA,
//         WINDCALLING_TUNE_CAST,
//     ]
// }
pub static CIACCONA: Loadout = Loadout {
    id: 14071,
    resonator: &CIACCONA_RESONATOR,
    weapons: &[&WOODLAND_ARIA, &PHASIC_HOMOGENIZER, &STATIC_MIST, &SOLAR_FLAME],
    sets: &[
        five(&NM_KELPIE_MAINSLOT, &GUSTS_OF_WELKIN),
        five(&FLEURDELYS_MAINSLOT, &GUSTS_OF_WELKIN),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
    ],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Aero3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Heavy]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Basic, Sub::Heavy])
    },
    // rotation_s3 from S3 on: disabled for its ER and the extension
    rotations: |_| vec![rotation_with(&CADENZA), rotation_with(&CADENZA_YELLOW)],
    ..LOADOUT
};
