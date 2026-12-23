use crate::echoes::jinzhou::HAVOC_ECLIPSE;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::rinascita::{NM_HECATE, NM_HECATE_MAINSLOT};
use crate::echoes::septimont::DREAM_OF_THE_LOST;
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::fight::{Due, Part};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, NO_SET, mixed};
use crate::weapons::rectifier::{LETHEAN_ELEGY, STRINGMASTER};
use crate::weapons::standard::COSMIC_RIPPLES;

const HAVOC_ACTION: Action = Action { element: HAVOC, scaling: Scaling::Atk, ..ACTION };
const KIT_ACTION: Action = Action { renames: &[(Kind::Forte3, None)], ..HAVOC_ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, ..KIT_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);

static REINCARNATE: Gear = Gear { name: "Phrolova: Reincarnate", ..BUFF };
static RESOLVING_CHORD: Gear = Gear { name: "Phrolova: Resolving Chord", ..BUFF };
const GIVES_REINCARNATE: Gear = Gear { at_cast: &[Change { gives: &[own(&REINCARNATE)], ..CHANGE }], ..BUFF };
const TAKES_REINCARNATE: Gear = Gear { at_cast: &[Change { takes: &[own(&REINCARNATE)], ..CHANGE }], ..BUFF };

static CURTAIN_CALL_READY: Gear = Gear { name: "Phrolova: Curtain Call Ready", ..BUFF };
static CURTAIN_CALL_OPEN: Gear = BUFF;
// Whether the leftmost note is Strings, Winds or Cadenza.
static NOTE_LEFT: [Gear; 3] = [BUFF; 3];

// Packed: bits 0-11 six 2-bit notes, oldest first (1 Strings, 2 Winds, 3 Cadenza), 12-15 the Echo cast chances left,
// 16 always set so an empty store stays held.
static NOTES: Gear =
    Gear { name: "Phrolova: Volatile Notes", shows: Shows::Slots("-SWC", 6), max_stacks: 0xfffff, ..BUFF };
const NO_NOTES: i32 = 1 << 16;
const NOTE_BITS: i32 = 0xfff;
const ECHO_CHANCE: i32 = 1 << 12;
const STRINGS_NOTE: i32 = 1;
const WINDS_NOTE: i32 = 2;
const CADENZA_NOTE: i32 = 3;

static MAESTRO: Gear = Gear {
    name: "Phrolova: Maestro",
    stats: &[(BonusAtk, 120.0, ANY)],
    tick: Some(Tick { every: Every::Frames(MAESTRO_TICK), fire: Fire::Now(consume_note), ..TICK }),
    on_cast: Some(|f| {
        if !f.triggered && ends_maestro(f.press) {
            end_maestro(f, false);
        }
    }),
    every_cast: Some(|f| {
        if !f.casting(Cast::Echo) || !f.is_active() {
            return;
        }
        let word = f.stacks_of(&NOTES);
        if (word >> 12) & 15 > 0 && f.first_echo(&ECHOES_SENT) {
            set_notes(f, word - ECHO_CHANCE);
            queue_enhanced(f, 1, false);
        }
    }),
    lost_with_it: &[&ECHOES_SENT],
    ..BUFF
};
const MAESTRO_TICK: i32 = 240;
static ECHOES_SENT: Gear = BUFF;

const GAINS_STRINGS: Bullet =
    Bullet { at: At::Hit(1), gives: &[(Kind::Forte1, 1.0)], on_hit: Some(|f| gain_note(f, STRINGS_NOTE)), ..BULLET };
const GAINS_WINDS: Bullet = Bullet { on_hit: Some(|f| gain_note(f, WINDS_NOTE)), ..GAINS_STRINGS };

static BA1: Action = Action {
    label: "Movement of Life and Death 1",
    plays: &[play(M1608, "1608001 AM_Attack01")],
    cast_position: GROUNDED,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Movement of Life and Death 2",
    plays: &[play(M1608, "1608002 AM_Attack02")],
    input_priority: Some(1),
    after: &[&BA1, &HA],
    cast_position: GROUNDED,
    lacks: &[&REINCARNATE, &MAESTRO, &CURTAIN_CALL_READY],
    ..BASIC_ATTACK
};
static BA2_SWAP_IN: Action = Action { cast_position: GROUNDED, ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    label: "Movement of Life and Death 3",
    plays: &[play(M1608, "1608003 AM_Attack03")],
    input_priority: Some(1),
    after: &[&BA2, &SUITE_OF_QUIETUS, &SUITE_OF_IMMORTALITY, &DC],
    bullets: &[GAINS_STRINGS],
    gear: GIVES_REINCARNATE,
    ..BASIC_ATTACK
};
const MA_DEF: Action = Action {
    label: "Movement of Life and Death Plunge",
    plays: &[play(M1608, "1608007 AM_AirAttack01_End midair")],
    cast_position: Some(Position::Midair),
    end_position: GROUNDED,
    ..BASIC_ATTACK
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };
static HA: Action = Action {
    label: "Movement of Life and Death",
    cast: Cast::Heavy,
    plays: &[play(M1608, "1608005 AM_Attack04")],
    ..KIT_ACTION
};
static DC: Action = Action {
    label: "Movement of Life and Death",
    cast: Cast::DodgeCounter,
    plays: &[play(M1608, "1608008 AM_Attack02_LimitDodge")],
    ..KIT_ACTION
};

static WHISPERS: Action = Action {
    label: "Whispers in a Fleeting Dream",
    cast: Cast::Skill,
    plays: &[play(M1608, "1608101 AM_Skill01")],
    bullets: &[
        Bullet {
            at: At::Frame(10),
            mv: Some(10597.0),
            gives: &[(Kind::Energy, 667.0), (Kind::Offtune, 2132.0), (Kind::Forte1, 1.0)],
            ..GAINS_WINDS
        },
        Bullet {
            at: At::Frame(48),
            commit: Some(18),
            mv: Some(10597.0),
            gives: &[(Kind::Energy, 667.0), (Kind::Offtune, 2132.0)],
            ..BULLET
        },
    ],
    gear: GIVES_REINCARNATE,
    ..KIT_ACTION
};
const REINCARNATED: Action = Action {
    node: Node::Forte,
    cast_position: GROUNDED,
    holds: &[&REINCARNATE],
    gear: TAKES_REINCARNATE,
    ..KIT_ACTION
};
static FATE_AND_FINALITY: Action = Action {
    label: "Movement of Fate and Finality",
    cast: Cast::Basic,
    kind: Some(SKILL),
    plays: &[play(M1608, "1608004 AM_AttackPro01")],
    input_priority: Some(2),
    bullets: &[GAINS_STRINGS],
    ..REINCARNATED
};
static MURMURS: Action = Action {
    label: "Murmurs in a Haunting Dream",
    cast: Cast::Skill,
    plays: &[play(M1608, "1608102 AM_SkillPro01")],
    input_priority: Some(1),
    bullets: &[GAINS_WINDS],
    ..REINCARNATED
};
static SCARLET_CODA: Action = Action {
    label: "Scarlet Coda",
    cast: Cast::Heavy,
    subcast: Cast::Echo,
    kind: Some(SKILL),
    plays: &[play(M1608, "1608006 AM_Attack04Pro")],
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Forte1, 6.0)],
    casts: &[(Kind::Forte1, -6.0)],
    cooldown: Some(60 * 25),
    bullets: &[Bullet { at: At::Hit(11), at_hit: &[Change { gives: &[own(&RESOLVING_CHORD)], ..CHANGE }], ..BULLET }],
    ..KIT_ACTION
};

const TAKES_CHORD: &[Change] = &[Change { takes: &[own(&RESOLVING_CHORD)], ..CHANGE }];
static WALTZ: Action = Action {
    label: "Waltz of Forsaken Depths",
    cast: Cast::Liberation,
    kind: Some(ANY),
    plays: &[play(M1608, "1608301 AM_Burst01")],
    end_position: Some(Position::Midair),
    empties: [true, false, false],
    holds: &[&RESOLVING_CHORD],
    gear: Gear {
        at_cast: TAKES_CHORD,
        on_cast: Some(start_maestro),
        on_end: Some(|f| {
            f.revoke(&HECATE_BUSY);
            hecate_next(f, 0, false);
        }),
        ..BUFF
    },
    ..KIT_ACTION
};
static CURTAIN_CALL: Action = Action {
    label: "Curtain Call",
    cast: Cast::Liberation,
    plays: &[play(M1608, "1608302 AM_Burst_NomalEnd")],
    cast_position: GROUNDED,
    holds: &[&CURTAIN_CALL_OPEN],
    gear: Gear { at_cast: TAKES_CHORD, on_cast: Some(|f| end_maestro(f, false)), ..BUFF },
    ..KIT_ACTION
};
static CURTAIN_CALL_SWAP_IN: Action =
    Action { input_priority: Some(2), holds: &[&CURTAIN_CALL_OPEN], ..on_input(&CURTAIN_CALL, Input::SwapIn) };

static SUITE_OF_QUIETUS: Action = Action {
    label: "Suite of Quietus",
    cast: Cast::Intro,
    plays: &[play(M1608, "1608401 AM_SkillQte")],
    lacks: &[&MAESTRO],
    ..KIT_ACTION
};
static SUITE_OF_IMMORTALITY: Action = Action {
    label: "Suite of Immortality",
    cast: Cast::Intro,
    kind: Some(SKILL),
    plays: &[play(M1608, "1608402 AM_SkillQte_Pro")],
    empties: [true, false, false],
    holds: &[&MAESTRO],
    gear: Gear { on_cast: Some(|f| end_maestro(f, false)), ..BUFF },
    ..KIT_ACTION
};
static UNFINISHED_PIECE: Action = Action {
    label: "Unfinished Piece",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear {
        at_cast: &[Change { gives: &[qte(&PHROLOVA_OUTRO)], ..CHANGE }],
        on_cast: Some(|f| {
            if f.is_held(&MAESTRO) {
                queue_enhanced(f, 2, true);
            }
        }),
        ..BUFF
    },
    ..KIT_ACTION
};

const fn blow(at: i32, mv: f64) -> Bullet {
    Bullet { at: At::Frame(at), mv: Some(mv), ..BULLET }
}
const HECATE_MOVE: Action = Action {
    node: Node::Liberation,
    kind: Some(ECHO),
    input: Some(Input::Auto),
    cast_priority: Some(2),
    gear: Gear { on_end: Some(hecate_ended), ..BUFF },
    ..HAVOC_ACTION
};
const HECATE_1_DEF: Action = Action {
    label: "Basic - Hecate 1",
    end_skill: Some(40),
    anim_priority: Some(&[(0, 2), (35, 0)]),
    bullets: &[blow(10, 2784.0)],
    ..HECATE_MOVE
};
const HECATE_2_DEF: Action = Action {
    label: "Basic - Hecate 2",
    end_skill: Some(49),
    anim_priority: Some(&[(0, 2), (43, 0)]),
    bullets: &[blow(4, 1392.0), blow(22, 1392.0)],
    ..HECATE_MOVE
};
static HECATE_1: Action = HECATE_1_DEF;
static HECATE_2: Action = HECATE_2_DEF;
const ENHANCED: Action = Action {
    cast_priority: Some(4),
    gear: Gear { at_cast: &[Change { gives: &[own(&AFTERSOUND)], ..CHANGE }], ..HECATE_MOVE.gear },
    ..HECATE_MOVE
};
const STRINGS_DEF: Action = Action {
    label: "Enhanced Hecate Strings",
    end_skill: Some(91),
    anim_priority: Some(&[(0, 4), (90, 0)]),
    bullets: &[blow(26, 10438.0), blow(56, 24355.0)],
    ..ENHANCED
};
const WINDS_DEF: Action = Action {
    label: "Enhanced Hecate Winds",
    end_skill: Some(71),
    anim_priority: Some(&[(0, 4), (70, 0)]),
    bullets: &[blow(26, 9916.0), blow(56, 23137.0)],
    ..ENHANCED
};
const CADENZA_DEF: Action =
    Action { label: "Enhanced Hecate Cadenza", bullets: &[blow(26, 10438.0), blow(56, 24355.0)], ..WINDS_DEF };
static STRINGS: Action = STRINGS_DEF;
static WINDS: Action = WINDS_DEF;
static CADENZA: Action = CADENZA_DEF;

static HBA1: Action = Action {
    label: "Hecate 1",
    cast: Cast::Basic,
    input: Some(Input::Basic),
    input_priority: Some(1),
    holds: &[&MAESTRO],
    gear: BUFF,
    ..HECATE_1_DEF
};
static HBA2: Action = Action {
    label: "Hecate 2",
    cast: Cast::Basic,
    input: Some(Input::Basic),
    input_priority: Some(2),
    after: &[&HBA1],
    holds: &[&MAESTRO],
    gear: BUFF,
    ..HECATE_2_DEF
};
const COMMAND: Action = Action {
    cast: Cast::Basic,
    input: Some(Input::Basic),
    input_priority: Some(2),
    after: &[&HBA2],
    cast_priority: Some(4),
    gear: Gear {
        on_cast: Some(|f| {
            let enhanced = f.stacks_of(&HECATE_QUEUE) & ENHANCED_BITS;
            set_queue(f, enhanced, PLAYING_ENHANCED);
        }),
        ..HECATE_MOVE.gear
    },
    ..HECATE_MOVE
};
static STRINGS_COMMAND: Action = Action {
    label: "Enhanced Hecate Strings (Command)",
    holds: &[&MAESTRO, &NOTE_LEFT[0]],
    end_skill: STRINGS_DEF.end_skill,
    anim_priority: STRINGS_DEF.anim_priority,
    bullets: STRINGS_DEF.bullets,
    ..COMMAND
};
static WINDS_COMMAND: Action = Action {
    label: "Enhanced Hecate Winds (Command)",
    holds: &[&MAESTRO, &NOTE_LEFT[1]],
    end_skill: WINDS_DEF.end_skill,
    anim_priority: WINDS_DEF.anim_priority,
    bullets: WINDS_DEF.bullets,
    ..COMMAND
};
static CADENZA_COMMAND: Action = Action {
    label: "Enhanced Hecate Cadenza (Command)",
    holds: &[&MAESTRO, &NOTE_LEFT[2]],
    end_skill: CADENZA_DEF.end_skill,
    anim_priority: CADENZA_DEF.anim_priority,
    bullets: CADENZA_DEF.bullets,
    ..COMMAND
};
static HECATE_DODGE: Action = Action {
    label: "Hecate",
    end_skill: Some(20),
    anim_priority: Some(&[(0, 6)]),
    input_priority: Some(0),
    holds: &[&MAESTRO],
    form_of: None,
    ..GROUND
};
static BREAK: Action =
    Action { input_priority: Some(0), lacks: &[&MAESTRO], ..tune_break(90, 54, &[break_hit(56, 56, 160000.0)]) };
// static ENHANCED_HECATE: Action = Action {
//     label: "Enhanced Hecate Resolver",
//     resolve: Some(|f, _| {
//         Some(match f.stacks_of(&NOTES) & 3 {
//             STRINGS_NOTE => &STRINGS_COMMAND,
//             WINDS_NOTE => &WINDS_COMMAND,
//             CADENZA_NOTE => &CADENZA_COMMAND,
//             _ => &NO_PRESS,
//         })
//     }),
//     ..ACTION
// };

static NOTE_MOVES: [&Action; 3] = [&STRINGS, &WINDS, &CADENZA];
const NOTE_ATTACKS: &[&Action] = &[&STRINGS, &WINDS, &CADENZA, &STRINGS_COMMAND, &WINDS_COMMAND, &CADENZA_COMMAND];
const BASIC_MOVES: &[&Action] = &[&HECATE_1, &HECATE_2];
const COMMANDED_BASICS: &[&Action] = &[&HBA1, &HBA2];
pub fn is_hecate(p: P) -> bool {
    is_move(p) || p.is(&APPARITION)
}
fn is_move(p: P) -> bool {
    [BASIC_MOVES, COMMANDED_BASICS, NOTE_ATTACKS].iter().any(|moves| is_any(p, moves))
}
fn is_any(p: P, of: &[&'static Action]) -> bool {
    of.iter().any(|a| p.is(a))
}
fn cancel_moves(f: &mut Fight) {
    for moves in [BASIC_MOVES, COMMANDED_BASICS, NOTE_ATTACKS] {
        f.cancel(moves);
    }
}

fn set_notes(f: &mut Fight, word: i32) {
    f.hold(&NOTES, word);
    for (note, left) in (STRINGS_NOTE..).zip(&NOTE_LEFT) {
        f.hold(left, i32::from(word & 3 == note));
    }
}
// A full store drops its leftmost Strings or Winds and slides the later notes down for the new one; six Cadenzas drop
// nothing, and the gain is lost.
fn gain_note(f: &mut Fight, note: i32) {
    let accidental = f.is_held(&ACCIDENTAL);
    f.revoke(&ACCIDENTAL);
    let note = if accidental { CADENZA_NOTE } else { note };
    let word = f.stacks_of(&NOTES);
    let slot = |met: fn(i32) -> bool| (0..12).step_by(2).find(|shift| met((word >> shift) & 3));
    if let Some(free) = slot(|held| held == 0) {
        set_notes(f, word | (note << free));
    } else if let Some(dropped) = slot(|held| held != CADENZA_NOTE) {
        let notes = word & NOTE_BITS;
        let slid = (notes >> (dropped + 2)) << dropped;
        set_notes(f, (word & !NOTE_BITS) | (notes & ((1 << dropped) - 1)) | slid | (note << 10));
    }
}
fn consume_note(f: &mut Fight) {
    let word = f.stacks_of(&NOTES);
    if word & 3 == 0 {
        return;
    }
    let left = (word & NOTE_BITS) >> 2;
    set_notes(f, (word & !NOTE_BITS) | left);
    if left == 0 {
        end_maestro(f, false);
    }
}

// Packed: bits 0-5 the enhanced attacks queued, 6-7 what she is playing, 16 always set so it stays held.
static HECATE_QUEUE: Gear = Gear { max_stacks: 0x1ffff, ..BUFF };
const QUEUE_HELD: i32 = 1 << 16;
const ENHANCED_BITS: i32 = 63;
const PLAYING_NOTHING: i32 = 0;
const PLAYING_HECATE_1: i32 = 1;
const PLAYING_HECATE_2: i32 = 2;
const PLAYING_ENHANCED: i32 = 3;
// Its stack count is the real frame Phrolova lands on, plus one: Hecate starts nothing on it.
static ARRIVING: Gear = Gear { max_stacks: 1 << 24, ..BUFF };
static HECATE_BUSY: Gear = BUFF;
fn set_queue(f: &mut Fight, enhanced: i32, playing: i32) {
    f.hold(&HECATE_QUEUE, QUEUE_HELD | enhanced | (playing << 6));
}
fn off_field(f: &Fight) -> bool {
    f.on_field != Some(f.who) || f.active == f.who && f.press.swap_out
}
fn ends_maestro(p: P) -> bool {
    p.cast != Cast::None && !is_hecate(p) && !is_any(p, &[&HECATE_DODGE, &WALTZ, &UNFINISHED_PIECE])
}

static HECATE_HOLD: Action = Action {
    label: "Hecate Hold",
    gear: Gear {
        on_cast: Some(|f| {
            let lands_at = f.clock.real + f.waited;
            f.hold_on(f.member_of(&PHROLOVA_RESONATOR), &ARRIVING, lands_at + 1);
        }),
        ..BUFF
    },
    ..ACTION
};
fn hecate_hold(f: &Fight, next: P) -> Option<Wait> {
    let her = f.member_of(&PHROLOVA_RESONATOR);
    let queue = f.stacks_on(her, &HECATE_QUEUE);
    let maestro = f.held(her, &MAESTRO)?;
    if !ends_maestro(next) || (queue >> 6) & 3 != PLAYING_ENHANCED {
        return None;
    }
    let attacks = f.timed.iter().filter_map(|t| match t.does {
        Due::Play(p, Part::End) if is_any(p, NOTE_ATTACKS) => Some((t.due, p)),
        _ => None,
    });
    let (mut end, last) = attacks.max_by_key(|(due, _)| *due)?;
    // Then the queued ones back to back, each on the note in front by then: a note goes every tick, and the last one
    // ends Maestro and the attacks with it.
    let notes = f.stacks_on(her, &NOTES) & NOTE_BITS;
    let first_tick = f.clock.real_of(f.clock.game + MAESTRO_TICK - maestro.progress as i32);
    let stored = (0..6).take_while(|k| notes >> (2 * k) > 0).count() as i32;
    let maestro_ends = if stored > 0 { first_tick + (stored - 1) * MAESTRO_TICK } else { f.clock.real };
    for _ in 0..queue & ENHANCED_BITS {
        let consumed = if end < first_tick { 0 } else { (end - first_tick) / MAESTRO_TICK + 1 };
        let note = if end < maestro_ends { (notes >> (2 * consumed)) & 3 } else { 0 };
        if note == 0 {
            break;
        }
        end += NOTE_MOVES[note as usize - 1].press().end_skill;
    }
    let frames = end.min(maestro_ends) - f.free_at();
    (frames > 0).then(|| Wait { press: HECATE_HOLD.press(), ..Wait::real(frames, Reason::Hit(last)) })
}

fn hecate_ended(f: &mut Fight) {
    let queue = f.stacks_of(&HECATE_QUEUE);
    set_queue(f, queue & ENHANCED_BITS, PLAYING_NOTHING);
    hecate_next(f, (queue >> 6) & 3, false);
}
fn hecate_next(f: &mut Fight, ended: i32, behind: bool) {
    if !f.is_held(&MAESTRO) || !off_field(f) {
        return;
    }
    let queue = f.stacks_of(&HECATE_QUEUE);
    if f.is_held(&HECATE_BUSY) || f.stacks_of(&ARRIVING) == f.clock.real + 1 || (queue >> 6) & 3 != PLAYING_NOTHING {
        return;
    }
    let (enhanced, note) = (queue & ENHANCED_BITS, f.stacks_of(&NOTES) & 3);
    let (left, playing, next) = if enhanced > 0 && note > 0 {
        (enhanced - 1, PLAYING_ENHANCED, NOTE_MOVES[note as usize - 1])
    } else if ended == PLAYING_HECATE_1 {
        (enhanced, PLAYING_HECATE_2, &HECATE_2)
    } else {
        (enhanced, PLAYING_HECATE_1, &HECATE_1)
    };
    set_queue(f, left, playing);
    f.gear = &MAESTRO;
    if behind { f.queue_behind_next(f.who, next) } else { f.queue(next) }
}
fn queue_enhanced(f: &mut Fight, n: i32, behind: bool) {
    let queue = f.stacks_of(&HECATE_QUEUE);
    let (enhanced, playing) = ((queue & ENHANCED_BITS) + n, (queue >> 6) & 3);
    set_queue(f, enhanced, playing);
    if !f.is_held(&MAESTRO) || !off_field(f) {
        return;
    }
    if playing == PLAYING_HECATE_1 || playing == PLAYING_HECATE_2 {
        f.cancel(BASIC_MOVES);
        set_queue(f, enhanced, PLAYING_NOTHING);
    }
    hecate_next(f, 0, behind);
}

fn sync_curtain_call(f: &mut Fight) {
    let open = f.is_held(&MAESTRO) || f.is_held(&CURTAIN_CALL_READY);
    f.hold(&CURTAIN_CALL_OPEN, i32::from(open));
}
fn start_maestro(f: &mut Fight) {
    f.apply(&MAESTRO, 1);
    sync_curtain_call(f);
    let notes = f.stacks_of(&NOTES) & !(15 * ECHO_CHANCE);
    set_notes(f, notes | (10 * ECHO_CHANCE));
    cancel_moves(f);
    set_queue(f, 0, PLAYING_NOTHING);
    f.apply(&HECATE_BUSY, 1);
}
fn end_maestro(f: &mut Fight, keeps_hits: bool) {
    if !f.is_held(&MAESTRO) {
        return;
    }
    f.revoke(&MAESTRO);
    f.revoke(&HECATE_BUSY);
    if !keeps_hits {
        cancel_moves(f);
    }
    if off_field(f) {
        f.apply(&CURTAIN_CALL_READY, 1);
    }
    set_queue(f, 0, PLAYING_NOTHING);
    set_notes(f, NO_NOTES);
    sync_curtain_call(f);
}

static AFTERSOUND: Gear = Gear {
    name: "Phrolova: Aftersound",
    max_stacks: 124,
    apply: Some(|f, row| {
        let held = f.stacks.min(24) as f64;
        let overflow = f.stacks as f64 - held;
        row.add(CritDmg, (held * 2.5 + overflow).min(100.0), ANY);
        if f.runs(&SCARLET_CODA) && f.on_bullet(-1) {
            row.add(AddMv, 8255.0 * held, ANY);
        }
    }),
    ..BUFF
};
static ACCIDENTAL: Gear = Gear { name: "Inherent: Accidental", ..BUFF };
static INHERENT_1: Gear = Gear {
    name: "Inherent: Accidental",
    at_cast: &[Change {
        when: Trigger::Any(&[
            Trigger::Action(&[&SUITE_OF_QUIETUS, &SUITE_OF_IMMORTALITY]),
            Trigger::Cast(&[Cast::Echo]),
        ]),
        gives: &[own(&ACCIDENTAL)],
        ..CHANGE
    }],
    ..PIECE
};
static INHERENT_2: Gear =
    Gear { name: "Inherent: Octet", at_start: &[Change { gives: &[own(&AFTERSOUND).n(10)], ..CHANGE }], ..PIECE };
static PHROLOVA_OUTRO: Gear = Gear {
    name: "Phrolova: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 20.0, HAVOC), (Amp, 25.0, HEAVY)],
    lost_on_swap: true,
    ..BUFF
};

static APPARITION: Action = Action {
    label: "Hecate - Apparition of Beyond",
    kind: Some(ECHO),
    bullets: &[Bullet { at: At::Frame(70), commit: Some(0), mv: Some(21642.0), ..BULLET }],
    ..HAVOC_ACTION
};

const REINCARNATED_ATTACKS: Trigger = Trigger::Action(&[&FATE_AND_FINALITY, &MURMURS]);
static S1: Gear = Gear {
    name: "Phrolova S1: A Key to Netherworld's Secrets",
    on_start: Some(|f| {
        let word = f.stacks_of(&NOTES);
        set_notes(f, word | CADENZA_NOTE | (CADENZA_NOTE << 2));
        f.set_forte(1, 2.0);
    }),
    stats: &[(MulMv, 80.0, ANY)],
    when: REINCARNATED_ATTACKS,
    ..PIECE
};
static S2: Gear = Gear {
    name: "Phrolova S2: A Rope Tied to a Life Beyond",
    grants: &[Change { when: Trigger::Action(&[&SCARLET_CODA]), gives: &[own(&AFTERSOUND).n(14)], ..CHANGE }],
    stats: &[(MulMv, 75.0, ANY)],
    when: Trigger::Action(&[&SCARLET_CODA]),
    ..PIECE
};
static S3_ATK_DOWN: Gear = Gear { name: "Phrolova S3: Target ATK -20%", duration: Duration::Frames(60 * 15), ..BUFF };
static S3: Gear = Gear {
    name: "Phrolova S3: A Dagger to Cut Clean Obsessions",
    stats: &[(Amp, 80.0, ECHO)],
    at_hit: &[Change { when: Trigger::Action(&[&CADENZA, &CADENZA_COMMAND]), gives: &[enemy(&S3_ATK_DOWN)], ..CHANGE }],
    on_cast: Some(|f| {
        if f.runs(&SCARLET_CODA) {
            let word = f.stacks_of(&NOTES);
            let held = (0..12).step_by(2).filter(|shift| (word >> shift) & 3 > 0);
            set_notes(f, held.fold(word, |all, shift| all | (CADENZA_NOTE << shift)));
        }
    }),
    ..PIECE
};
static S4_TEAM: Gear = Gear {
    name: "Phrolova S4: A Torch Illuminating the Path",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 20.0, ANY)],
    ..BUFF
};
static S4: Gear = Gear {
    name: "Phrolova S4: A Torch Illuminating the Path",
    grants: &[Change { when: Trigger::Cast(&[Cast::Echo]), gives: &[team(&S4_TEAM)], ..CHANGE }],
    ..PIECE
};
static S5: Gear = Gear { name: "Phrolova S5: A Forked Road in Fate's Heartland", ..PIECE };
static S6: Gear = Gear {
    name: "Phrolova S6: A Night to Depart From Eternal Rest",
    at_cast: &[Change { when: REINCARNATED_ATTACKS, plays: &[&APPARITION], ..CHANGE }],
    at_end: &[Change { when: Trigger::Action(&[&APPARITION]), gives: &[own(&AFTERSOUND).n(8)], ..CHANGE }],
    pays: &[
        Pay { when: Trigger::Action(NOTE_ATTACKS), stats: &[(MulMv, 24.0, ANY)], ..PAY },
        Pay {
            when: Trigger::All(&[Trigger::Held(&MAESTRO), Trigger::Active]),
            stats: &[(DmgBonus, 60.0, HAVOC)],
            ..PAY
        },
        Pay {
            when: Trigger::All(&[Trigger::Held(&MAESTRO), Trigger::Not(&Trigger::Active)]),
            stats: &[(DamageReduce, -40.0, ANY)],
            ..PAY
        },
    ],
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Phrolova: Talents", stats: &[(CritRate, 8.0, ANY), (BonusAtk, 11.9999997, ANY)], ..PIECE };
// static MATRIX: Gear = Gear { name: "Phrolova: Matrix Buff", stats: matrix_stats!(25.0), ..PIECE };
pub static PHROLOVA_RESONATOR: Resonator = Resonator {
    id: 1608,
    name: "Phrolova",
    element: HAVOC,
    weapon: WeaponType::Rectifier,
    body: Body::FemaleM,
    stats: &[(BaseHp, 10775.0, ANY), (BaseAtk, 437.5, ANY), (BaseDef, 1136.6646, ANY)],
    gear: Gear {
        name: "Phrolova",
        on_start: Some(|f| {
            let word = f.stacks_of(&NOTES);
            set_notes(f, word | NO_NOTES);
            f.apply(&HECATE_QUEUE, QUEUE_HELD);
        }),
        on_cast: Some(|f| {
            if f.press.swap_out {
                hecate_next(f, 0, true);
            }
            if !f.triggered {
                f.revoke(&CURTAIN_CALL_READY);
            }
            sync_curtain_call(f);
        }),
        ..PIECE
    },
    sent_off: Some(|f| end_maestro(f, true)),
    hold_before: Some(hecate_hold),
    talent: &TALENTS,
    // matrix: Some(&MATRIX),
    inherents: [&INHERENT_1, &INHERENT_2],
    max_forte: [6.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA2,
        &BA2_SWAP_IN,
        &BA3,
        &MA,
        &MA_SWAP_IN,
        &HA,
        &DC,
        &WHISPERS,
        &FATE_AND_FINALITY,
        &MURMURS,
        &SCARLET_CODA,
        &WALTZ,
        &CURTAIN_CALL,
        &CURTAIN_CALL_SWAP_IN,
        &SUITE_OF_QUIETUS,
        &SUITE_OF_IMMORTALITY,
        &UNFINISHED_PIECE,
        &HBA1,
        &HBA2,
        &STRINGS_COMMAND,
        &WINDS_COMMAND,
        &CADENZA_COMMAND,
        &HECATE_DODGE,
        &BREAK,
    ],
    ..RESONATOR
};

// const PHRO_3FBA_MANUAL: PHRO_3FBA with this in place of its last UNFINISHED_PIECE:
//     HBA1, HBA2.hit(1), DODGE, ENHANCED_HECATE.insta(), UNFINISHED_PIECE,
fn rotations(sequence: usize) -> Vec<Vec<Word>> {
    let early = if sequence < 2 { BA3.hit(1) } else { BA3.insta() };
    let finish = || rotation![FATE_AND_FINALITY, WHISPERS, FATE_AND_FINALITY, SCARLET_CODA, WALTZ, UNFINISHED_PIECE];
    let quick_basics = || rotation![BA1, BA2, BA3.insta(), DODGE];
    let quick_fate = || rotation![FATE_AND_FINALITY.commit(0), DODGE];
    let fate_and_echo = || rotation![FATE_AND_FINALITY, NM_HECATE];
    let visit = |middle: Vec<Vec<Word>>| {
        let opener = rotation![SWAP_IN, BA2, early, NM_HECATE];
        let intro = rotation![SUITE_OF_QUIETUS, SUITE_OF_IMMORTALITY];
        let start = [opener, quick_fate(), rotation![BA1, BA2, early, DODGE], finish(), intro].concat();
        [start, middle.concat(), finish()].concat()
    };
    vec![
        visit(vec![rotation![BA3.hit(1), DODGE], fate_and_echo(), rotation![BA1, BA2, BA3.hit(1), DODGE]]),
        visit(vec![rotation![BA3.hit(1), DODGE], quick_fate(), quick_basics(), fate_and_echo(), quick_basics()]),
        visit(vec![
            rotation![BA3.insta(), DODGE],
            quick_fate(),
            quick_basics(),
            quick_fate(),
            quick_basics(),
            fate_and_echo(),
            quick_basics(),
        ]),
    ]
}
pub static PHROLOVA: Loadout = Loadout {
    id: 16081,
    resonator: &PHROLOVA_RESONATOR,
    weapons: &[&LETHEAN_ELEGY, &COSMIC_RIPPLES, &STRINGMASTER],
    sets: &[mixed(&NM_HECATE_MAINSLOT, [(&DREAM_OF_THE_LOST, 3), (&HAVOC_ECLIPSE, 2), NO_SET])],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Basic, Sub::Liberation])
    },
    rotations,
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
