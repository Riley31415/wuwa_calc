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

pieces!(1407);

const CIACCONA_ACTION: Action = Action { renames: &[(Forte3, Kind::None)], ..ACTION };
const ERODES: Bullet = Bullet { at_hit: &[Change { gives: &[enemy(&EROSION)], ..CHANGE }], ..BULLET };

presses!(
    1407,
    tag(-1817003198): Need::Least(Forte1, 3.0),
    tag(-1942813115): never,
    tag(1011228555): never,
    tag(-580916240): never,
    tag(-1455885635): never,
    count(-2004321056): never,
    above(500): never,
    skill(1407100): skill(1407101),
    ..CIACCONA_ACTION,
);

// Her Vision deals the hits, in plays of its own.
const BA1_PLAYS: &[Play] = &[play(M1407, "1407001 AM_Attack01 2"), play(M1407, "1407001 AM_Attack01")];
static BA1: Action = Action { plays: BA1_PLAYS, ..presses::BA1 };
static BA1_SWAP_IN: Action = Action { plays: BA1_PLAYS, ..presses::BA1_SWAP_IN };
const BA2_PLAYS: &[Play] = &[play(M1407, "1407002 AM_Attack02 2"), play(M1407, "1407002 AM_Attack02")];
// Harmonic Allegro's own tag is a child of the one Basic 2 asks for
static BA2: Action = Action { plays: BA2_PLAYS, after: &[&BA1, &HARMONIC_ALLEGRO], ..presses::BA2 };
const BA3_PLAYS: &[Play] = &[play(M1407, "1407003 AM_Attack03 2"), play(M1407, "1407003 AM_Attack03")];
static BA3: Action = Action { plays: BA3_PLAYS, ..presses::BA3 };
// Basic 4 plays as what she last took up: the microphone by Basic 1 and her Intro, the drum by her plunge, else the strings.
static MICROPHONE: Effect = Effect { name: "Ciaccona: Microphone", rows: rows(&[buff(1407100102)]), ..BUFF };
static DRUM: Effect = Effect { name: "Ciaccona: Drum", rows: rows(&[buff(1407100101)]), ..BUFF };
const TAKES_MICROPHONE: Change = Change {
    when: Trigger::Action(&[&BA1, &ROAMING_WITH_THE_WIND]),
    takes: &[own(&DRUM)],
    gives: &[own(&MICROPHONE)],
    ..CHANGE
};
const TAKES_DRUM: Change =
    Change { when: Trigger::Action(&[&MA2]), takes: &[own(&MICROPHONE)], gives: &[own(&DRUM)], ..CHANGE };
const TAKES_STRINGS: Change =
    Change { when: Trigger::Action(&[&DC, &HARMONIC_ALLEGRO]), takes: &[own(&MICROPHONE), own(&DRUM)], ..CHANGE };

// Her Vision's aura gives the bonus with its first tick.
const fn solo_concert<const AURA: i32>() -> Bullet {
    Bullet {
        at: At::Frame(AURA + 2),
        commit: Some(0),
        element: NONE,
        kind: NONE,
        subtype: NONE,
        at_hit: const { &[Change { gives: &[team(&SOLO_CONCERT)], ..CHANGE }] },
        ..BULLET
    }
}
static BA4: Action = Action {
    ways: &[&BA4_MICROPHONE, &BA4_DRUM],
    plays: &[play(M1407, "1407004 AM_Attack04_Qin"), play(M1407, "1407004 AM_Attack04_Qin 2").apart()],
    lacks: &[&MICROPHONE, &DRUM],
    casts: &[(Forte1, 1.0), (Energy, 0.0)],
    bullets: &[Bullet { at: At::Hit(4), ..ERODES }, solo_concert::<67>()],
    ..presses::BA4
};
static BA4_MICROPHONE: Action = Action {
    plays: &[play(M1407, "1407004 AM_Attack04_MKF"), play(M1407, "1407004 AM_Attack04_MKF 2").apart()],
    form_of: Some(&BA4),
    holds: &[&MICROPHONE],
    casts: &[(Forte1, 1.0), (Energy, 0.0)],
    bullets: &[Bullet { at: At::Hit(4), ..ERODES }, solo_concert::<87>()],
    ..presses::BA4
};
static BA4_DRUM: Action = Action {
    plays: &[play(M1407, "1407004 AM_Attack04_Gu"), play(M1407, "1407004 AM_Attack04_Gu 2").apart()],
    form_of: Some(&BA4),
    holds: &[&DRUM],
    casts: &[(Forte1, 1.0), (Energy, 0.0)],
    bullets: &[Bullet { at: At::Hit(4), ..ERODES }, solo_concert::<76>()],
    ..presses::BA4
};
const fn solo_concert_s6(of: &'static [Play]) -> Action {
    Action { name: named("Basic - Solo Concert").note("S6"), node: Node::Normal, plays: of, ..CIACCONA_ACTION }
}
const fn wave(of: Play) -> Play {
    Play { hits: of.hits.split_at(4).1, ..of }.apart()
}
static SOLO_CONCERT_S6: Action = solo_concert_s6(const { &[wave(play(M1407, "1407004 AM_Attack04_Qin 151c8a9a"))] });
static SOLO_CONCERT_S6_MICROPHONE: Action =
    solo_concert_s6(const { &[wave(play(M1407, "1407004 AM_Attack04_MKF 151c8a9a"))] });
static SOLO_CONCERT_S6_DRUM: Action =
    solo_concert_s6(const { &[wave(play(M1407, "1407004 AM_Attack04_Gu 151c8a9a"))] });
const HA_PLAYS: &[Play] = &[play(M1407, "1407010 AM_Attack_Hold 2")];
static HA: Action = Action { plays: HA_PLAYS, ..presses::HA };
// The aimed shots are the hold's length, not a state: disabled.
// const AIMED: Action = Action {
//     cast: Cast::Heavy, kind: HEAVY, node: Node::Normal, input: Input::BasicHold, cast_priority: 2,
//     ..CIACCONA_ACTION
// };
// static AIMED_SHOT: Action = Action {
//     name: named("Heavy - Aimed Shot"),
//     bullets: &[Bullet {
//         mv: Some(3261.0),
//         gives: &[(Energy, 50.0), (Concerto, 160.0), (Offtune, 1600.0)],
//         ..BULLET
//     }],
//     ..AIMED
// };
// static CHARGED_SHOT: Action = Action {
//     name: named("Heavy - Fully Charged Aimed Shot"),
//     bullets: &[Bullet {
//         mv: Some(7337.0),
//         gives: &[(Energy, 113.0), (Concerto, 360.0), (Offtune, 3600.0)],
//         ..BULLET
//     }],
//     ..AIMED
// };
const MA1_PLAYS: &[Play] = &[play(M1407, "1407021 AM_AirAttack01 2"), play(M1407, "1407021 AM_AirAttack01")];
static MA1: Action = Action { plays: MA1_PLAYS, ..presses::BA1_1407021 };
const MA2_PLAYS: &[Play] = &[
    play(M1407, "1407022 AM_AirAttack_Start"),
    play(M1407, "1407022 AM_AirAttack_End 2"),
    play(M1407, "1407022 AM_AirAttack_End"),
];
static MA2: Action = Action { plays: MA2_PLAYS, end_position: Grounded, ..presses::MA2 };
const DC_PLAYS: &[Play] = &[play(M1407, "1407030 AM_Move_Attack 2"), play(M1407, "1407030 AM_Move_Attack")];
static DC: Action = Action { plays: DC_PLAYS, ..presses::DC };

static SKILL_COOLDOWN: Cooldown = Cooldown { upgrade: K1407.upgrade(&S3, 1407104), ..K1407.cooldown(1407101) };
static HARMONIC_ALLEGRO: Action = Action {
    after: &[],
    after_casts: &[],
    shared_cooldown: Some(&SKILL_COOLDOWN),
    bullets: &[Bullet { at: At::Hit(1), ..ERODES }],
    ..presses::HARMONIC_ALLEGRO
};
static QUADRUPLE_DOWNBEAT: Action = Action {
    casts: &[(Forte1, -3.0)],
    bullets: &[Bullet { at: At::Hit(11), ..ERODES }],
    ..presses::QUADRUPLE_DOWNBEAT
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
static CADENZA: Action = Action {
    bullets: &cadenza(
        |f| f.apply_on(f.enemy(), &EROSION, 1),
        |f| {
            f.apply_on(f.enemy(), &EROSION, 1);
            f.revoke_on(f.team(), &RECITAL);
        },
    ),
    element: AERO,
    scaling: Scaling::Atk,
    kind: LIBERATION,
    anim_priority: &[(0, 10), (220, 2)],
    casts: &[(Concerto, 2000.0)],
    effect: Effect { at_cast: &[Change { gives: &[team(&RECITAL)], ..CHANGE }], ..BUFF },
    ..presses::SINGERS_TRIPLE_CADENZA
};
// The yellow Tonic is an on-screen button in the game: the hold input stands in for it
static CADENZA_YELLOW: Action = Action {
    name: noted("Yellow Tonic"),
    input: Input::LiberationHold,
    bullets: &cadenza(
        |f| f.apply_on(f.enemy(), &FRAZZLE, 1),
        |f| {
            f.apply_on(f.enemy(), &FRAZZLE, 1);
            f.revoke_on(f.team(), &RECITAL);
        },
    ),
    element: AERO,
    scaling: Scaling::Atk,
    kind: LIBERATION,
    anim_priority: &[(0, 10), (220, 2)],
    casts: &[(Concerto, 2000.0)],
    effect: Effect { at_cast: &[Change { gives: &[team(&RECITAL)], ..CHANGE }], ..BUFF },
    ..presses::SINGERS_TRIPLE_CADENZA
};
const CADENZAS: &[&Action] = &[&CADENZA, &CADENZA_YELLOW];
fn end_recital(f: &mut Fight) {
    f.cancel(CADENZAS);
    f.revoke_on(f.team(), &RECITAL);
}
static ROAMING_WITH_THE_WIND: Action = Action {
    casts: &[(Forte1, 1.0)],
    bullets: &[Bullet { at: At::Hit(1), ..ERODES }],
    ..presses::ROAMING_WITH_THE_WIND
};
static WINDCALLING_TUNE_CAST: Action = Action {
    name: named("Windcalling Tune"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[team(&WINDCALLING_TUNE)], ..CHANGE }], ..BUFF },
    ..CIACCONA_ACTION
};
static TUNE_BREAK: Action =
    Action { anim_priority: &[(0, 11), (97, 3)], ..tune_break(97, 70, &[break_hit(72, 72, 160000.0)]) };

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
static INHERENT_1: Effect = pieces::INHERENT_1;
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
static INHERENT_2: Effect = pieces::INHERENT_2;
static S2: Effect = pieces::S2;
static S3: Effect = Effect {
    name: "Ciaccona S3: Starlit Improv",
    rows: rows(&[buff(1407800020)]),
    at_cast: &[Change { when: Trigger::Action(&[&BA4]), gains: &[(Forte1, 1.0)], ..CHANGE }],
    ..PIECE
};
static S5: Effect = pieces::S5;
static S6: Effect = Effect {
    name: "Ciaccona S6: Unending Cadence",
    rows: rows(&[buff(1407000080)]),
    at_cast: &[
        Change {
            when: Trigger::All(&[
                Trigger::Action(&[&BA4]),
                Trigger::Not(&Trigger::Held(&MICROPHONE)),
                Trigger::Not(&Trigger::Held(&DRUM)),
            ]),
            plays: &[&SOLO_CONCERT_S6],
            ..CHANGE
        },
        Change {
            when: Trigger::All(&[Trigger::Action(&[&BA4]), Trigger::Held(&MICROPHONE)]),
            plays: &[&SOLO_CONCERT_S6_MICROPHONE],
            ..CHANGE
        },
        Change {
            when: Trigger::All(&[Trigger::Action(&[&BA4]), Trigger::Held(&DRUM)]),
            plays: &[&SOLO_CONCERT_S6_DRUM],
            ..CHANGE
        },
    ],
    ..PIECE
};

pub static CIACCONA_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Ciaccona",
        at_cast: &[TAKES_MICROPHONE, TAKES_DRUM, TAKES_STRINGS],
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
    by_table: true,
    ..resonator!(1407, "Ciaccona")
};

fn rotation_with(cadenza: &'static Action) -> Vec<Word> {
    rotation![
        SWAP_IN,
        BA1,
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
        BA4.commit(0),
        HARMONIC_ALLEGRO,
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
