use crate::echoes::jinzhou::{HERON, HERON_MAINSLOT, MOONLIT_CLOUDS};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{FLEURDELYS, FLEURDELYS_MAINSLOT, GUSTS_OF_WELKIN, NM_KELPIE_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::SOLAR_FLAME;
use crate::weapons::pistol::WOODLAND_ARIA;
use crate::weapons::standard::{PHASIC_HOMOGENIZER, STATIC_MIST};

const CIACCONA_ACTION: Action =
    Action { element: AERO, scaling: Scaling::Atk, renames: &[(Kind::Forte3, None)], ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..CIACCONA_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);
const ERODES: Bullet = Bullet { at_hit: &[Change { gives: &[enemy(&EROSION)], ..CHANGE }], ..BULLET };

const BA1_DEF: Action = Action {
    label: "Quadruple Time Steps 1",
    plays: &[play(M1407, "1407001 AM_Attack01 2"), play(M1407, "1407001 AM_Attack01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static BA1: Action = BA1_DEF;
static BA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&BA1), ..BA1_DEF };
static BA2: Action = Action {
    label: "Quadruple Time Steps 2",
    plays: &[play(M1407, "1407002 AM_Attack02 2"), play(M1407, "1407002 AM_Attack02")],
    after: &[&BA1, &HARMONIC_ALLEGRO],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Quadruple Time Steps 3",
    plays: &[play(M1407, "1407003 AM_Attack03 2"), play(M1407, "1407003 AM_Attack03")],
    after: &[&BA2, &ROAMING_WITH_THE_WIND, &DC],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Quadruple Time Steps 4",
    plays: &[play(M1407, "1407004 AM_Attack04_Qin"), play(M1407, "1407004 AM_Attack04_Qin 2").apart()],
    after: &[&BA3, &MA2],
    casts: &[(Kind::Forte1, 1.0), (Kind::Energy, 0.0)],
    bullets: &[
        Bullet { at: At::Hit(4), ..ERODES },
        Bullet {
            at: At::Frame(80),
            commit: Some(0),
            element: Some(ANY),
            kind: Some(ANY),
            subtype: Some(ANY),
            at_hit: &[
                Change { gives: &[team(&SOLO_CONCERT)], ..CHANGE },
                Change { when: Trigger::Held(&S6), plays: &[&SOLO_CONCERT_S6], ..CHANGE },
            ],
            ..BULLET
        },
    ],
    ..BASIC_ATTACK
};
static SOLO_CONCERT_S6: Action = Action {
    label: "Basic - Solo Concert (S6)",
    kind: Some(LIBERATION),
    node: Node::Normal,
    bullets: &[Bullet { mv: Some(22000.0), ..BULLET }],
    ..CIACCONA_ACTION
};
static HA: Action = Action {
    label: "Attack",
    cast: Cast::Heavy,
    plays: &[play(M1407, "1407010 AM_Attack_Hold 2")],
    end_position: MIDAIR,
    ..CIACCONA_ACTION
};
// The aimed shots are the hold's length, not a state: disabled.
// const AIMED: Action = Action {
//     cast: Cast::Heavy, kind: Some(HEAVY), node: Node::Normal, input: Some(Input::BasicHold), cast_priority: Some(2),
//     ..CIACCONA_ACTION
// };
// static AIMED_SHOT: Action = Action {
//     label: "Heavy - Aimed Shot",
//     bullets: &[Bullet {
//         mv: Some(3261.0),
//         gives: &[(Kind::Energy, 50.0), (Kind::Concerto, 160.0), (Kind::Offtune, 1600.0)],
//         ..BULLET
//     }],
//     ..AIMED
// };
// static CHARGED_SHOT: Action = Action {
//     label: "Heavy - Fully Charged Aimed Shot",
//     bullets: &[Bullet {
//         mv: Some(7337.0),
//         gives: &[(Kind::Energy, 113.0), (Kind::Concerto, 360.0), (Kind::Offtune, 3600.0)],
//         ..BULLET
//     }],
//     ..AIMED
// };
static MA1: Action = Action {
    label: "Attack 1",
    plays: &[play(M1407, "1407021 AM_AirAttack01 2"), play(M1407, "1407021 AM_AirAttack01")],
    cast_position: MIDAIR,
    input_priority: None,
    ..BASIC_ATTACK
};
const MA2_DEF: Action = Action {
    label: "Attack 2",
    plays: &[
        play(M1407, "1407022 AM_AirAttack_Start"),
        play(M1407, "1407022 AM_AirAttack_End 2"),
        play(M1407, "1407022 AM_AirAttack_End"),
    ],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..BASIC_ATTACK
};
static MA2: Action = Action { after: &[&MA1], ..MA2_DEF };
static MA2_SWAP_IN: Action =
    Action { casts: &[(Kind::Stamina, 0.0)], input: Some(Input::SwapIn), form_of: Some(&MA2), ..MA2_DEF };
static DC: Action = Action {
    label: "Quadruple Time Steps",
    cast: Cast::DodgeCounter,
    plays: &[play(M1407, "1407030 AM_Move_Attack 2"), play(M1407, "1407030 AM_Move_Attack")],
    ..CIACCONA_ACTION
};

static SKILL_COOLDOWN: Cooldown = Cooldown { frames: 60 * 10, charges: 1, upgrade: Some((&S3, 60 * 10, 2)) };
static HARMONIC_ALLEGRO: Action = Action {
    label: "Harmonic Allegro",
    cast: Cast::Skill,
    plays: &[play(M1407, "1407101 AM_Skill01")],
    shared_cooldown: Some(&SKILL_COOLDOWN),
    bullets: &[Bullet { at: At::Hit(1), ..ERODES }],
    ..CIACCONA_ACTION
};
static QUADRUPLE_DOWNBEAT: Action = Action {
    label: "Quadruple Downbeat",
    cast: Cast::Heavy,
    node: Node::Forte,
    plays: &[play(M1407, "1407111 AM_Skill03")],
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, 3.0)],
    casts: &[(Kind::Forte1, -3.0)],
    bullets: &[Bullet { at: At::Hit(11), ..ERODES }],
    ..CIACCONA_ACTION
};

const fn cadenza(tonic: Hook, last: Hook) -> [Bullet; 21] {
    let mut out = [Bullet {
        at: At::Frame(200),
        mv: Some(110042.0),
        gives: &[(Kind::Offtune, 48000.0)],
        on_hit: Some(gain_shield),
        ..BULLET
    }; 21];
    let mut n = 1;
    while n < 21 {
        out[n] = Bullet {
            at: At::Frame(if n == 1 { 246 } else { 130 + 98 * n as i32 }),
            commit: Some(220),
            mv: Some(612.0),
            gives: &[(Kind::Offtune, 2182.0)],
            on_hit: Some(if n < 20 { tonic } else { last }),
            ..BULLET
        };
        n += 1;
    }
    out
}
// Priority 10 for the time stop only: held longer it would bar a swap for all 2240 frames
const TRIPLE_CADENZA: Action = Action {
    cast: Cast::Liberation,
    end_skill: Some(2240),
    anim_priority: Some(&[(0, 10), (220, 2)]),
    timestop: Some((0, 220)),
    motion_stop: Some((0, 215)),
    cooldown: Some(60 * 20),
    casts: &[(Kind::Concerto, 2000.0), (Kind::Energy, -12500.0)],
    gear: Gear { at_cast: &[Change { gives: &[team(&RECITAL)], ..CHANGE }], ..BUFF },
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
    input: Some(Input::LiberationHold),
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
    cast: Cast::Intro,
    plays: &[play(M1407, "1407300 AM_SkillQte")],
    casts: &[(Kind::Forte1, 1.0)],
    bullets: &[Bullet { at: At::Hit(1), ..ERODES }],
    ..CIACCONA_ACTION
};
static WINDCALLING_TUNE_CAST: Action = Action {
    label: "Windcalling Tune",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear { at_cast: &[Change { gives: &[team(&WINDCALLING_TUNE)], ..CHANGE }], ..BUFF },
    ..CIACCONA_ACTION
};
static TUNE_BREAK: Action = Action {
    blocks: Blocks { swap: Some(96), ..BLOCKS },
    anim_priority: Some(&[(0, 11), (97, 3)]),
    ..tune_break(97, 70, &[break_hit(72, 72, 160000.0)])
};

static SOLO_CONCERT: Gear = Gear { name: "Ciaccona: Solo Concert", stats: &[(DmgBonus, 24.0, AERO)], ..BUFF };
static RECITAL: Gear = Gear {
    name: "Ciaccona: Recital",
    apply: Some(|f, row| {
        if f.stacks_on(f.member_of(&CIACCONA_RESONATOR), &S2) > 0 {
            row.credit(&S2, |row| row.add(DmgBonus, 40.0, AERO));
        }
    }),
    ..BUFF
};
static WINDCALLING_TUNE: Gear =
    Gear { name: "Ciaccona: Outro", duration: Duration::Frames(60 * 30), stats: &[(Amp, 100.0, AERO_EROSION)], ..BUFF };
static INHERENT_1: Gear = Gear { name: "Inherent: Interlude Tune", ..PIECE };
static INHERENT_2: Gear = Gear {
    name: "Inherent: Winds of Rinascita",
    stats: &[(DmgBonus, 30.0, ANY)],
    when: Trigger::Action(&[&QUADRUPLE_DOWNBEAT]),
    ..PIECE
};
// static MATRIX_TEAM: Gear = Gear {
//     name: "Ciaccona: Matrix Buff",
//     duration: Duration::Frames(60 * 30),
//     stats: &[(DmgBonus, 20.0, AERO)],
//     ..BUFF
// };
// static MATRIX: Gear = Gear {
//     name: "Ciaccona: Matrix Buff",
//     stats: matrix_stats!(20.0),
//     at_cast: &[Change { when: Trigger::Cast(&[Cast::Liberation]), gives: &[team(&MATRIX_TEAM)], ..CHANGE }],
//     ..PIECE
// };

static WHERE_WIND_SINGS: Gear = Gear {
    name: "Ciaccona S1: Where Wind Sings",
    duration: Duration::Frames(60 * 10),
    stats: &[(BonusAtk, 35.0, ANY)],
    ..BUFF
};
static S1: Gear = Gear {
    name: "Ciaccona S1: Where Wind Sings",
    grants: &[Change { when: Trigger::Cast(&[Cast::Basic]), gives: &[own(&WHERE_WIND_SINGS)], ..CHANGE }],
    ..PIECE
};
static S2: Gear = Gear { name: "Ciaccona S2: Song of the Four Seasons", ..PIECE };
static S3: Gear = Gear {
    name: "Ciaccona S3: Starlit Improv",
    at_cast: &[Change {
        when: Trigger::Action(&[&BA4]),
        gains: Some(Gain { forte: [1.0, 0.0, 0.0], ..GAIN }),
        ..CHANGE
    }],
    ..PIECE
};
static S4: Gear = Gear {
    name: "Ciaccona S4: Toccata and Fugue",
    pays: &[
        Pay { when: Trigger::Action(&[&QUADRUPLE_DOWNBEAT]), stats: &[(DefIgnore, 45.0, ANY)], ..PAY },
        Pay { stats: &[(DefIgnore, 45.0, LIBERATION)], ..PAY },
    ],
    ..PIECE
};
static S5: Gear =
    Gear { name: "Ciaccona S5: Eternal Idyll to Lasting Summer", stats: &[(DmgBonus, 40.0, LIBERATION)], ..PIECE };
static S6: Gear = Gear { name: "Ciaccona S6: Unending Cadence", ..PIECE };

static TALENTS: Gear =
    Gear { name: "Ciaccona: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritDmg, 16.0, ANY)], ..PIECE };
pub static CIACCONA_RESONATOR: Resonator = Resonator {
    id: 1407,
    name: "Ciaccona",
    element: AERO,
    weapon: WeaponType::Pistols,
    body: Body::FemaleM,
    stats: &[(BaseHp, 12237.5, ANY), (BaseAtk, 375.0, ANY), (BaseDef, 1197.7756, ANY)],
    gear: Gear {
        name: "Ciaccona",
        on_cast: Some(|f| {
            let pressed = f.press.input != Input::None && !f.press.swap_out && !f.triggered;
            if pressed && !f.runs_any(CADENZAS) {
                end_recital(f);
            }
            if !f.press.cast.is_dodge() {
                return;
            }
            if let Some(stage) = [&BA1, &BA2, &BA3].into_iter().find(|a| f.after(a)) {
                f.chain_as(stage.press());
            }
        }),
        ..PIECE
    },
    sent_off: Some(|f| {
        end_recital(f);
        f.revoke_on(f.team(), &SOLO_CONCERT);
    }),
    talent: &TALENTS,
    // matrix: Some(&MATRIX),
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [3.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &BA4,
        &HA,
        &MA1,
        &MA2,
        &MA2_SWAP_IN,
        &DC,
        &HARMONIC_ALLEGRO,
        &QUADRUPLE_DOWNBEAT,
        &CADENZA,
        &CADENZA_YELLOW,
        &ROAMING_WITH_THE_WIND,
        &WINDCALLING_TUNE_CAST,
        &TUNE_BREAK,
    ],
    ..RESONATOR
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
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
