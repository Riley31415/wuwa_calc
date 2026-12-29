use crate::buffs::B1307;
use crate::bullets::F1307;
use crate::cooldowns::{K1307, P1307};
use crate::echoes::jinzhou::{FALLACY, FALLACY_MAINSLOT, REJUVENATING_GLOW};
use crate::echoes::mainstats::Main;
use crate::echoes::mengzhou::{FORMRENDER, FORMRENDER_MAINSLOT, TINGED_YEARNING};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::electro::hsin::HSIN_RESONATOR;
use crate::resonators::electro::suoming::SUOMING_RESONATOR;
use crate::resonators::shared::WHILE_IT_PLAYS;
use crate::resonators::spectro::jinhsi::JINHSI_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::standard::VARIATION;

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static MINOR_YANG: Effect = Effect { name: "Buling: Minor Yang", rows: rows(&[buff(1307300021)]), ..BUFF };
static MINOR_YIN: Effect = Effect { name: "Buling: Minor Yin", rows: rows(&[buff(1307300022)]), ..BUFF };
static YIN_YANG_BALANCE: Effect = Effect { name: "Buling: Yin-Yang Balance", rows: rows(&[buff(1307300011)]), ..BUFF };

const GAINS_THUNDER: Effect = Effect { on_hit: Some(|f| gain_trigram(f, THUNDER)), ..BUFF };

static BA1: Action = Action {
    label: "Hexagram Calls, Lightning Falls 1",
    plays: &[play(M1307, "1307001 AM_Attack01")],
    cast_position: Grounded,
    also: &[Input::SwapIn],
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA2: Action = Action {
    label: "Hexagram Calls, Lightning Falls 2",
    plays: &[play(M1307, "1307002 AM_Attack02")],
    after: &[&BA1],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| gain_trigram(f, MOUNTAIN)), ..BULLET }],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Hexagram Calls, Lightning Falls 3",
    plays: &[play(M1307, "1307003 AM_Attack03")],
    after: &[&BA2],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Hexagram Calls, Lightning Falls 4",
    plays: &[play(M1307, "1307004 AM_Attack04")],
    after: &[&BA3, &DC],
    effect: GAINS_THUNDER,
    ..BASIC_ATTACK
};
static BA4_AFTER_SKILL: Action = Action {
    label: "Hexagram Calls, Lightning Falls 4",
    plays: &[play(M1307, "1307006 AM_Attack04_1")],
    after: &[&IN_SHADOW_THUNDER_STIRS],
    effect: GAINS_THUNDER,
    form_of: Some(&BA4),
    ..BASIC_ATTACK
};
static MA: Action = Action {
    label: "Hexagram Calls, Lightning Falls Plunge",
    plays: &[play(M1307, "1307022 AM_AirSkill01_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    input_priority: 0,
    effect: GAINS_THUNDER,
    ..BASIC_ATTACK
};
static DC: Action = Action {
    label: "Hexagram Calls, Lightning Falls 3",
    plays: &[play(M1307, "1307031 AM_Attack03_Limitdodge")],
    ..ACTION
};

static MOUNTAIN_OVER_THUNDER_READY: Effect = Effect { rows: rows(&[tag(-1011739628)]), ..BUFF };
static THUNDER_OVER_MOUNTAIN_READY: Effect = Effect { rows: rows(&[tag(-763924872)]), ..BUFF };
static TWIN_MOUNTAINS_READY: Effect = Effect { rows: rows(&[tag(1061036332)]), ..BUFF };
static TWIN_THUNDERS_READY: Effect = Effect { rows: rows(&[tag(-1546961632)]), ..BUFF };

const TRIGRAM_HEAVY: Action = Action {
    input_priority: 1,
    needs: &[Need::Least(Forte1, 2.0)],
    bullets: &[Bullet { on_hit: Some(|f| bank_minor(f, &MINOR_YANG, &MINOR_YIN)), ..SPENDS_TRIGRAMS }],
    effect: Effect { at_cast: &[Change { gives: &[own(&NO_GAIN)], ..CHANGE }], ..BUFF },
    ..ACTION
};
const TRIGRAM_HEAVIES: &[&Action] =
    &[&HA_MOUNTAIN_OVER_THUNDER, &HA_THUNDER_OVER_MOUNTAIN, &HA_TWIN_MOUNTAINS, &HA_TWIN_THUNDERS];
static NO_GAIN: Effect = Effect {
    rows: rows(&[buff(1307101021)]),
    duration: WHILE_IT_PLAYS,
    lost_at_cast: Trigger::Not(&Trigger::Action(TRIGRAM_HEAVIES)),
    ..BUFF
};
const SPENDS_TRIGRAMS: Bullet =
    Bullet { at: At::Frame(40), gives: &[(Concerto, 1500.0), (Forte1, -2.0)], element: NONE, kind: NONE, ..BULLET };
static HA_MOUNTAIN_OVER_THUNDER: Action = Action {
    label: "Mountain Over Thunder",
    plays: &[play(M1307, "1307011 AM_Attack_Hold01AB")],
    holds: &[&MOUNTAIN_OVER_THUNDER_READY],
    cast_position: Grounded,
    ..TRIGRAM_HEAVY
};
static HA_THUNDER_OVER_MOUNTAIN: Action = Action {
    label: "Thunder Over Mountain",
    plays: &[play(M1307, "1307012 AM_Attack_Hold01BA")],
    holds: &[&THUNDER_OVER_MOUNTAIN_READY],
    cast_position: Grounded,
    ..TRIGRAM_HEAVY
};
static HA_TWIN_MOUNTAINS: Action = Action {
    label: "Twin Mountains",
    plays: &[play(M1307, "1307013 AM_Attack_Hold02AA")],
    holds: &[&TWIN_MOUNTAINS_READY],
    bullets: &[Bullet {
        on_hit: Some(|f| {
            bank_minor(f, &MINOR_YIN, &MINOR_YANG);
            heal(f);
        }),
        ..SPENDS_TRIGRAMS
    }],
    cast_position: Grounded,
    ..TRIGRAM_HEAVY
};
static HA_TWIN_THUNDERS: Action = Action {
    label: "Twin Thunders",
    plays: &[play(M1307, "1307014 AM_Attack_Hold02BB")],
    holds: &[&TWIN_THUNDERS_READY],
    bullets: &[Bullet {
        on_hit: Some(|f| {
            bank_minor(f, &MINOR_YIN, &MINOR_YANG);
            heal(f);
            f.apply_on(f.team(), &TWIN_THUNDERS_HEALS, 7);
        }),
        ..SPENDS_TRIGRAMS
    }],
    cast_position: Grounded,
    ..TRIGRAM_HEAVY
};
static TWIN_THUNDERS_HEALS: Effect = Effect {
    rows: rows(&[buff(1307400003), buff(1307400023)]),
    ..coordinated("Buling: Twin Thunders (heals)", 7, 60, &BULING_RESONATOR, Fire::Do(heal))
};
static GHOST_GATE_OMEN: Action = Action {
    label: "Ghost Gate Omen",
    plays: &[play(M1307, "1307015 AM_Attack_Hold03")],
    cast_position: Grounded,
    bullets: &[Bullet { at: At::Frame(30), element: NONE, kind: NONE, on_hit: Some(lose_newest), ..BULLET }],
    ..ACTION
};
static HA: Action = Action {
    label: "Heavy - Trigram",
    resolve: Some(|f, _| {
        let ready = TRIGRAM_HEAVIES.iter().find(|heavy| heavy.holds.iter().all(|state| f.is_held(state)));
        Some(ready.unwrap_or(&&GHOST_GATE_OMEN))
    }),
    ..ACTION
};

static IN_SHADOW_THUNDER_STIRS: Action = Action {
    label: "In Shadow Thunder Stirs",
    plays: &[play(M1307, "1307041 AM_Skill01")],
    effect: Effect { on_cast: Some(|f| gain_trigram(f, THUNDER)), ..BUFF },
    cast_position: Grounded,
    ..ACTION
};

static LIBERATION_CD: Cooldown = K1307.cooldown(1307051);
static HARMONY: Action = Action {
    label: "Flashing Thunder Spell - Harmony",
    plays: &[play(M1307, "1307051 AM_Burst01 c01fa921").first_hits(1)],
    input_priority: 1,
    holds: &[&YIN_YANG_BALANCE],
    shared_cooldown: Some(&LIBERATION_CD),
    bullets: &[
        Bullet {
            element: NONE,
            kind: NONE,
            on_hit: Some(|f| {
                if f.is_held(&S5) {
                    inflict_flare(f, 6);
                }
            }),
            ..BULLET
        },
        Bullet {
            at: At::Frame(ARRAY_LAUNCH),
            commit: Some(0),
            element: NONE,
            kind: NONE,
            subtype: NONE,
            at_hit: &[Change { gives: &[team(&FIVE_THUNDERS_SPELL_ARRAY)], ..CHANGE }],
            ..BULLET
        },
    ],
    effect: Effect {
        on_cast: Some(|f| f.cancel(&[&ARRAY_PULLS])),
        at_cast: &[Change {
            takes: &[team(&PRIMORDIAL_QI), team(&YIN_AND_YANG), team(&HEAVEN_EARTH_MIND), own(&YIN_YANG_BALANCE)],
            gives: &[team(&PRIMORDIAL_QI)],
            plays: &[&ARRAY_PULLS],
            ..CHANGE
        }],
        ..BUFF
    },
    cast_position: Grounded,
    ..ACTION
};
static FLASHING_THUNDER_SPELL: Action = Action {
    label: "Flashing Thunder Spell",
    plays: &[play(M1307, "1307051 AM_Burst01")],
    shared_cooldown: Some(&LIBERATION_CD),
    cast_position: Grounded,
    ..ACTION
};
static LIB: Action = Action {
    label: "Lib",
    resolve: Some(|f, _| Some(if f.is_held(&YIN_YANG_BALANCE) { &HARMONY } else { &FLASHING_THUNDER_SPELL })),
    ..ACTION
};

const ARRAY_PULL: Hit = play(M1307, "damage 1307019002").hits[0];
const ARRAY_LAUNCH: i32 = 235;
const FIRST_PULL: i32 = ARRAY_LAUNCH + F1307.after(1307019002, 1307019006) + F1307.delay(1307019011);
const PULLS_APART: i32 = F1307.every(1307019006, 1307019011);
const fn pull(nth: i32) -> Bullet {
    Bullet {
        at: At::Frame(FIRST_PULL + PULLS_APART * nth),
        mv: Some(ARRAY_PULL.mv),
        on_hit: Some(|f| inflict_flare(f, 2)),
        ..BULLET
    }
}
static ARRAY_PULLS: Action = Action {
    label: "Liberation - Five Thunders Spell Array",
    element: ELECTRO,
    scaling: Scaling::Atk,
    node: Node::Forte,
    kind: LIBERATION,
    field: true,
    bullets: &[
        pull(0),
        pull(1),
        pull(2),
        pull(3),
        pull(4),
        pull(5),
        pull(6),
        pull(7),
        pull(8),
        pull(9),
        pull(10),
        pull(11),
    ],
    ..ACTION
};
static FIVE_THUNDERS_SPELL_ARRAY: Effect = Effect {
    name: "Buling: Five Thunders Spell Array",
    lost_with_it: &[&YIN_AND_YANG, &HEAVEN_EARTH_MIND],
    ..B1307.buff(1307600003)
};

static SUMMON_AND_SMITE: Action = Action {
    label: "Summon and Smite",
    plays: &[play(M1307, "1307061 AM_SkillQte")],
    bullets: &[
        Bullet { at: At::Hit(1), on_hit: Some(|f| inflict_flare(f, 4)), ..BULLET },
        Bullet { element: NONE, kind: NONE, at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BULLET },
    ],
    ..ACTION
};
static EXORCISM_SPELL: Action = Action {
    label: "Exorcism Spell",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect {
        at_cast: &[Change { gives: &[qte_team(&BULING_OUTRO), qte_team(&EXORCISM_HEALS).n(16)], ..CHANGE }],
        ..BUFF
    },
    ..ACTION
};
static EXORCISM_HEALS: Effect = Effect {
    rows: rows(&[buff(2002203704)]),
    ..coordinated("Buling: Outro (heals)", 16, 60, &BULING_RESONATOR, Fire::Do(heal))
};
static BULING_OUTRO: Effect = Effect { name: "Buling: Outro", ..B1307.buff(2002203706) };

fn turn_spell(f: &mut Fight, next: E) {
    if f.press.input == Input::Intro && f.team_stacks(&FIVE_THUNDERS_SPELL_ARRAY) > 0 {
        f.revoke_on(f.team(), f.effect);
        f.apply_on(f.team(), next, 1);
    }
}
static PRIMORDIAL_QI: Effect = Effect {
    name: "Buling: Thunder Spell - Primordial Qi",
    rows: rows(&[buff(1307600001), passive(1307071)]),
    every_cast: Some(|f| turn_spell(f, &YIN_AND_YANG)),
    ..BUFF
};
static YIN_AND_YANG: Effect = Effect {
    name: "Buling: Thunder Spell - Yin and Yang",
    rows: rows(&[buff(1307600004), buff(1307600006)]),
    every_cast: Some(|f| turn_spell(f, &HEAVEN_EARTH_MIND)),
    stats: &[B1307.line(1307600006)],
    when: Trigger::Active,
    ..BUFF
};
static HEAVEN_EARTH_MIND: Effect = Effect {
    name: "Buling: Thunder Spell - Heaven, Earth, Mind",
    rows: rows(&[buff(1307600005), buff(1307600006), buff(1307600007), buff(1307600009)]),
    stats: &[B1307.line(1307600006), B1307.line(1307600007)],
    when: Trigger::Active,
    pays: &[Pay {
        when: Trigger::All(&[Trigger::Active, Trigger::If(|f| f.holds(f.member_of(&BULING_RESONATOR), &S6))]),
        stats: &[B1307.line(1307600009)],
        by: Some(&S6),
        ..PAY
    }],
    ..BUFF
};

const MOUNTAIN: i32 = 1;
const THUNDER: i32 = 2;
// Four 2-bit slots, oldest first, under a ninth bit that is always set: an empty store is still held.
static TRIGRAMS: Effect = Effect {
    name: "Buling: Trigrams",
    rows: rows(&[buff(1307101001), buff(1307101002)]),
    shows: Shows::Slots("-MT", 4),
    max_stacks: 0x1ff,
    ..BUFF
};
const NO_TRIGRAMS: i32 = 1 << 8;

fn count_trigrams(word: i32) -> i32 {
    (0..4).find(|n| word >> (2 * n) & 3 == 0).unwrap_or(4)
}
fn newest_two(word: i32) -> i32 {
    match count_trigrams(word) {
        n @ 2.. => word >> (2 * (n - 2)) & 15,
        _ => 0,
    }
}
fn lose_newest(f: &mut Fight) {
    let trigrams = f.stacks_of(&TRIGRAMS);
    let n = count_trigrams(trigrams);
    if n > 0 {
        f.gain(&[(Forte1, -1.0)]);
        set_trigrams(f, NO_TRIGRAMS | trigrams & ((1 << (2 * (n - 1))) - 1));
    }
}
fn gain_trigram(f: &mut Fight, kind: i32) {
    if f.is_held(&NO_GAIN) {
        return;
    }
    let mut trigrams = f.stacks_of(&TRIGRAMS) & 0xff;
    let mut n = count_trigrams(trigrams);
    if n == 4 {
        trigrams >>= 2;
        n = 3;
    } else {
        f.gain(&[(Forte1, 1.0)]);
    }
    set_trigrams(f, NO_TRIGRAMS | trigrams | kind << (2 * n));
}
fn set_trigrams(f: &mut Fight, word: i32) {
    f.hold(&TRIGRAMS, word);
    let pairs: [(i32, E); 4] = [
        (MOUNTAIN | THUNDER << 2, &MOUNTAIN_OVER_THUNDER_READY),
        (THUNDER | MOUNTAIN << 2, &THUNDER_OVER_MOUNTAIN_READY),
        (MOUNTAIN | MOUNTAIN << 2, &TWIN_MOUNTAINS_READY),
        (THUNDER | THUNDER << 2, &TWIN_THUNDERS_READY),
    ];
    for (pair, ready) in pairs {
        f.hold(ready, i32::from(pair == newest_two(word)));
    }
}
fn bank_minor(f: &mut Fight, minor: E, other: E) {
    let trigrams = f.stacks_of(&TRIGRAMS);
    let left = (count_trigrams(trigrams) - 2).max(0);
    set_trigrams(f, NO_TRIGRAMS | trigrams & ((1 << (2 * left)) - 1));
    f.apply(minor, 1);
    if f.is_held(other) {
        f.revoke(&MINOR_YANG);
        f.revoke(&MINOR_YIN);
        f.apply(&YIN_YANG_BALANCE, 1);
    }
}

static INHERENT_1: Effect = Effect { name: "Inherent: Time Arrives, Evil Declines", ..PIECE };
static INHERENT_2: Effect = Effect { name: "Inherent: Earthly Immortal is Here!", ..PIECE };

static S1: Effect = Effect {
    name: "Buling S1",
    rows: rows(&[buff(13078000201)]),
    stats: &[B1307.line(13078000201)],
    when: Trigger::Action(&[&HARMONY, &ARRAY_PULLS]),
    ..PIECE
};
static S2_COOLDOWN: Effect = Effect { rows: rows(&[passive(1307073)]), duration: P1307.cooldown(1307073), ..BUFF };
static S2: Effect = Effect {
    name: "Buling S2",
    rows: rows(&[buff(13078000501)]),
    at_hit: &[Change {
        when: Trigger::All(&[
            Trigger::Any(&[
                Trigger::Bullet(&HA_MOUNTAIN_OVER_THUNDER, 0),
                Trigger::Bullet(&HA_THUNDER_OVER_MOUNTAIN, 0),
                Trigger::Bullet(&HA_TWIN_MOUNTAINS, 0),
                Trigger::Bullet(&HA_TWIN_THUNDERS, 0),
            ]),
            Trigger::Held(&YIN_YANG_BALANCE),
            Trigger::Not(&Trigger::Held(&MINOR_YANG)),
            Trigger::Not(&Trigger::Held(&MINOR_YIN)),
            Trigger::Not(&Trigger::Held(&S2_COOLDOWN)),
        ]),
        gives: &[own(&S2_COOLDOWN)],
        gains: &[(Energy, 2500.0)],
        ..CHANGE
    }],
    ..PIECE
};
static S3: Effect = Effect { name: "Buling S3", ..PIECE };
static S4: Effect =
    Effect { name: "Buling S4", rows: rows(&[buff(13079000401)]), stats: &[B1307.line(13079000401)], ..PIECE };
static S5: Effect = Effect { name: "Buling S5", ..PIECE };
static S6: Effect = Effect { name: "Buling S6", ..PIECE };

pub static BULING_RESONATOR: Resonator = Resonator {
    tier: Rarity::FreeS6,
    effect: Effect {
        name: "Buling",
        at_start: &[Change { gives: &[own(&TRIGRAMS).n(NO_TRIGRAMS)], ..CHANGE }],
        ..PIECE
    },
    max_forte: Some([4.0, 0.0, 0.0]),
    ..resonator!(1307, "Buling")
};

pub static BULING: Loadout = Loadout {
    id: 13071,
    resonator: &BULING_RESONATOR,
    weapons: &[&VARIATION],
    sets: &[
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
        five(&FORMRENDER_MAINSLOT, &TINGED_YEARNING).requires(&[
            &JINHSI_RESONATOR,
            &SUOMING_RESONATOR,
            &HSIN_RESONATOR,
        ]),
    ],
    mainstats: || vec![vec![Main::CD4, Main::ER3, Main::ER3, Main::ATK1, Main::ATK1]],
    substats: || substats([Sub::Er, Sub::CritRate, Sub::CritDmg, Sub::Liberation, Sub::AtkPct, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Er, Sub::Liberation, Sub::AtkPct, Sub::Basic, Sub::Heavy])
    },
    rotations: |_| {
        vec![rotation![
            SWAP_IN,
            BA1,
            SUMMON_AND_SMITE,
            IN_SHADOW_THUNDER_STIRS,
            BA4_AFTER_SKILL.commit(0),
            JUMP,
            MA,
            BA1,
            BA2,
            HA,
            HA,
            FALLACY,
            FORMRENDER,
            LIB,
            EXORCISM_SPELL,
        ]]
    },
    ..LOADOUT
};
