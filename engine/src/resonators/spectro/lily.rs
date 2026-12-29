use crate::buffs::B1512;
use crate::cooldowns::K1512;
use crate::echoes::jinzhou::{FALLACY, FALLACY_MAINSLOT, REJUVENATING_GLOW};
use crate::echoes::lahairoi::{SPACETREK_EXPLORER, SPACETREK_EXPLORER_MAINSLOT, STARRY_RADIANCE};
use crate::echoes::mainstats::Main;
use crate::echoes::mengzhou::{FORMRENDER, FORMRENDER_MAINSLOT, TINGED_YEARNING};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::electro::hsin::HSIN_RESONATOR;
use crate::resonators::electro::suoming::SUOMING_RESONATOR;
use crate::resonators::fusion::jingran::JINGRAN_RESONATOR;
use crate::resonators::spectro::jinhsi::JINHSI_RESONATOR;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::pistol::LULLABY;
use crate::weapons::standard::CADENZA;

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

static PHANTASM_MODE: Effect = Effect { name: "Lily: Woven Phantasm", rows: rows(&[buff(1512100000)]), ..BUFF };
static ETERNAL_READY: Effect =
    Effect { name: "Lily: Eternal Bloom Ready", rows: rows(&[buff(1512100001)]), lost_at_cast: ETERNALS, ..BUFF };
static SLUMBERLAND_STATE: Effect =
    Effect { name: "Lily: Slumberland", rows: rows(&[buff(1512100002)]), duration: B1512.lasts(1512100002), ..BUFF };

static BA1: Action = Action {
    label: "Mend and Cleanse 1",
    plays: &[play(M1512, "15124001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&SLUMBERLAND_STATE],
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action =
    Action { cast_position: Grounded, lacks: &[&SLUMBERLAND_STATE], ..on_input(&BA1, Input::SwapIn) };
static BA2: Action = Action {
    label: "Mend and Cleanse 2",
    plays: &[play(M1512, "15124002 AM_Attack02")],
    after: &[&BA1],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Mend and Cleanse 3",
    plays: &[play(M1512, "15124003 AM_Attack03")],
    after: &[&BA2, &FIRST_BLOOM, &ETERNAL_BLOOM_PHANTASM, &ETERNAL_BLOOM_FAIRYTALE],
    ..BASIC_ATTACK
};
static BA4: Action = Action {
    label: "Mend and Cleanse 4",
    plays: &[play(M1512, "15124004 AM_Attack04")],
    after: &[&BA3, &DC],
    ..BASIC_ATTACK
};
static MA: Action = Action {
    label: "Plunging Attack",
    plays: &[play(M1512, "15124201 AM_AirAttack_End midair")],
    cast_position: Midair,
    lacks: &[&SLUMBERLAND_STATE],
    end_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action =
    Action { cast_position: Midair, lacks: &[&SLUMBERLAND_STATE], ..on_input(&MA, Input::SwapIn) };
static DC: Action =
    Action { label: "Mend and Cleanse", plays: &[play(M1512, "151240032 AM_Attack03_Counter")], ..ACTION };

static BLEND_CD: Cooldown = K1512.cooldown(15126001);
const BLEND: Action = Action {
    plays: &[play(M1512, "15126001 AM_Skill01_1")],
    cast_position: Grounded,
    shared_cooldown: Some(&BLEND_CD),
    ..ACTION
};
static NIGHTMARE_BLEND: Action = Action {
    label: "Nightmare Blend",
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&PHANTASM_MODE)], ..CHANGE }], ..BULLET }],
    ..BLEND
};
static REVERIE_BLEND: Action = Action {
    label: "Reverie Blend",
    input_priority: 1,
    holds: &[&PHANTASM_MODE],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { takes: &[own(&PHANTASM_MODE)], ..CHANGE }], ..BULLET }],
    ..BLEND
};

const HEALING: Bullet =
    Bullet { at: At::Effect(Heal), at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BULLET };
const fn weaving<const N: usize>(concertos: usize) -> [Bullet; N] {
    let mut bullets = [Bullet { at: At::Effect(Forte1), ..BULLET }; N];
    (bullets[0], bullets[1]) = (HEALING, HEALING);
    let mut i = 0;
    while i < concertos {
        bullets[2 + i].at = At::Effect(Concerto);
        i += 1;
    }
    bullets
}
const WOVEN: Action = Action {
    cast_position: Grounded,
    in_window: true,
    node: Node::Forte,
    renames: &[(Forte1, Forte2)],
    needs: &[Need::Least(Forte1, 300.0)],
    empties: &[Forte1],
    effect: Effect {
        on_end: Some(|f| {
            let on_field = f.is_active();
            if on_field && !f.press_cut() {
                let phantasm = f.runs_any(&[&WOVEN_PHANTASM_BASE, &WOVEN_PHANTASM_S3]);
                f.queue_on_field(if phantasm { &PHANTASMS_END } else { &FAIRYTALES_FINALE });
                return;
            }
            let left = f.forte(2);
            if left > 0.0 && (left < 300.0 || !on_field) {
                f.gain(&[(Forte1, left), (Forte2, -left)]);
            }
        }),
        ..BUFF
    },
    ..ACTION
};
static WOVEN_FAIRYTALE_BASE: Action = Action {
    label: "Woven Fairytale",
    plays: &[play(M1512, "15124101 AM_ChargeAttack01")],
    lacks: &[&S3],
    bullets: &weaving::<17>(3),
    ..WOVEN
};
static WOVEN_FAIRYTALE_S3: Action = Action {
    label: "Woven Fairytale",
    plays: &[play(M1512, "15124101 AM_ChargeAttack01 022009ce")],
    holds: &[&S3],
    bullets: &weaving::<22>(2),
    ..WOVEN
};
static WOVEN_PHANTASM_BASE: Action = Action {
    label: "Woven Phantasm",
    plays: &[play(M1512, "15124103 AM_ChargeAttack02")],
    input_priority: 1,
    holds: &[&PHANTASM_MODE],
    lacks: &[&S3],
    bullets: &weaving::<20>(3),
    ..WOVEN
};
static WOVEN_PHANTASM_S3: Action = Action {
    label: "Woven Phantasm",
    plays: &[play(M1512, "15124103 AM_ChargeAttack02 022009ce")],
    input_priority: 1,
    holds: &[&PHANTASM_MODE, &S3],
    bullets: &weaving::<19>(2),
    ..WOVEN
};
const WOVENS: Trigger =
    Trigger::Action(&[&WOVEN_FAIRYTALE_BASE, &WOVEN_FAIRYTALE_S3, &WOVEN_PHANTASM_BASE, &WOVEN_PHANTASM_S3]);
static WOVEN_FAIRYTALE: Action = Action {
    label: "Woven Fairytale Resolver",
    input: Input::BasicHold,
    cast: Cast::Heavy,
    resolve: Some(|f, _| Some(if f.is_held(&S3) { &WOVEN_FAIRYTALE_S3 } else { &WOVEN_FAIRYTALE_BASE })),
    ..ACTION
};
static WOVEN_PHANTASM: Action = Action {
    label: "Woven Phantasm Resolver",
    input: Input::BasicHold,
    cast: Cast::Heavy,
    resolve: Some(|f, _| Some(if f.is_held(&S3) { &WOVEN_PHANTASM_S3 } else { &WOVEN_PHANTASM_BASE })),
    ..ACTION
};

static SILVERED_CD: Cooldown = Cooldown { time: B1512.time(1512310006), ..COOLDOWN };
const FINALE: Action = Action {
    input: Input::BasicHold,
    also: &[Input::Basic],
    input_priority: 2,
    node: Node::Forte,
    needs: &[Need::Least(Forte2, 300.0)],
    empties: &[Forte2],
    shared_cooldown: Some(&SILVERED_CD),
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&SILLAGE)], ..CHANGE }], ..BULLET }],
    ..ACTION
};
static FAIRYTALES_FINALE: Action = Action {
    label: "Fairytale's Finale",
    plays: &[play(M1512, "15124202 AM_AirAttack_Start_2"), play(M1512, "15124202 AM_AirAttack_End_2")],
    after: &[&WOVEN_FAIRYTALE_BASE, &WOVEN_FAIRYTALE_S3],
    ..FINALE
};
static PHANTASMS_END: Action = Action {
    label: "Phantasm's End",
    plays: &[play(M1512, "15124104 AM_ChargeAttack02_End")],
    input_priority: 3,
    after: &[&WOVEN_PHANTASM_BASE, &WOVEN_PHANTASM_S3],
    holds: &[&PHANTASM_MODE],
    ..FINALE
};
const FINALES: Trigger = Trigger::Action(&[&FAIRYTALES_FINALE, &PHANTASMS_END]);

static INTO_THE_DREAM_CRADLE: Action = Action {
    label: "Into the Dream Cradle",
    plays: &[play(M1512, "15128001 AM_Burst01")],
    lacks: &[&SLUMBERLAND_STATE],
    end_skill: Some(3302),
    anim_priority: &[(0, 10), (302, 2)],
    bullets: &[HEALING; 17],
    effect: Effect {
        at_cast: &[Change { gives: &[team(&CRADLE_LULLABY), own(&ETERNAL_READY), own(&SLUMBERLAND_STATE)], ..CHANGE }],
        ..BUFF
    },
    ..ACTION
};
fn leave_slumberland(f: &mut Fight) {
    f.revoke(&SLUMBERLAND_STATE);
    f.cancel(&[&INTO_THE_DREAM_CRADLE]);
}
const WAKE_UP: Action = Action {
    label: "Liberation - Wake Up",
    input_priority: 1,
    plays: &[play(M1512, "15128002 AM_Burst01_End")],
    bullets: &[Bullet { element: NONE, on_hit: Some(leave_slumberland), ..BULLET }],
    effect: Effect { at_cast: &[Change { takes: &[team(&CRADLE_LULLABY)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static WAKE_UP_PHANTASM: Action = Action { holds: &[&SLUMBERLAND_STATE, &PHANTASM_MODE], ..WAKE_UP };
static WAKE_UP_FAIRYTALE: Action = Action { holds: &[&SLUMBERLAND_STATE], lacks: &[&PHANTASM_MODE], ..WAKE_UP };

static FIRST_BLOOM: Action =
    Action { label: "First Bloom", plays: &[play(M1512, "15129001 AM_QTE")], lacks: &[&ETERNAL_READY], ..ACTION };
const ETERNAL_BLOOM: Action = Action {
    label: "Eternal Bloom",
    plays: &[play(M1512, "15129002 AM_Burst01_QTE")],
    bullets: &[Bullet { at: At::Effect(Forte1), ..BULLET }],
    effect: Effect {
        on_cast: Some(leave_slumberland),
        at_cast: &[Change { takes: &[team(&CRADLE_LULLABY)], gives: &[own(&DEEP_DREAM)], ..CHANGE }],
        ..BUFF
    },
    ..ACTION
};
static ETERNAL_BLOOM_PHANTASM: Action = Action { holds: &[&ETERNAL_READY, &PHANTASM_MODE], ..ETERNAL_BLOOM };
static ETERNAL_BLOOM_FAIRYTALE: Action = Action { holds: &[&ETERNAL_READY], lacks: &[&PHANTASM_MODE], ..ETERNAL_BLOOM };
const ETERNALS: Trigger = Trigger::Action(&[&ETERNAL_BLOOM_PHANTASM, &ETERNAL_BLOOM_FAIRYTALE]);

static BLOOMING_FRAGRANCE: Action = Action {
    label: "Blooming Fragrance",
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect {
        on_cast: Some(|f| {
            if !f.is_held(&SILLAGE) {
                return;
            }
            // A negative reduction: the 20s start over from this frame.
            let now = f.clock.game;
            if let Some(cd) = f.spent(f.who, PHANTASMS_END.press(), now) {
                f.reduce_cooldown(&PHANTASMS_END, cd.next - SILVERED_CD.time - Time::frames(now));
            }
            f.apply_on(f.team(), &SILVERED_DREAM, 1);
        }),
        at_cast: &[Change { gives: &[team(&LILY_OUTRO)], ..CHANGE }],
        ..BUFF
    },
    ..ACTION
};
static LILY_OUTRO: Effect = Effect { name: "Lily: Outro", ..B1512.buff(2002205502) };

static CRADLE_LULLABY: Effect = Effect {
    name: "Lily: Cradle Lullaby",
    rows: rows(&[buff(1512800101), buff(1512800102), buff(1512800105)]),
    duration: B1512.lasts(1512800101),
    lost_with_it: &[&DREAM_AROMA],
    every_cast: Some(|f| {
        if f.press.input == Input::Intro && f.who != f.member_of(&LILY_RESONATOR) {
            let team = f.team();
            f.apply_on(team, &DREAM_AROMA, if f.team_stacks(&WHITE_FLOWERS) > 0 { 2 } else { 1 });
        }
    }),
    ..BUFF
};
static DREAM_AROMA: Effect = Effect {
    name: "Lily: Dream Aroma",
    rows: rows(&[buff(1512800104), buff(1512360204), buff(1512360207)]),
    max_stacks: 4,
    duration: B1512.lasts(1512360204),
    stats: &[(BonusAtk, 7.0, ANY)],
    per_stack: true,
    pays: &[Pay {
        when: Trigger::Team(&REQUIEM),
        stats: &[B1512.line(1512360207), B1512.line(1512360204)],
        per_stack: true,
        ..PAY
    }],
    ..BUFF
};

static SILLAGE: Effect = Effect {
    name: "Lily: Sillage",
    rows: rows(&[buff(1512310002)]),
    duration: B1512.lasts(1512310002),
    lost_at_cast: Trigger::Action(&[&BLOOMING_FRAGRANCE]),
    ..BUFF
};
static SILVERED_DREAM: Effect = Effect {
    name: "Lily: Silvered Dream",
    rows: rows(&[
        buff(1512310001),
        buff(1512310003),
        buff(1512310004),
        buff(1512310005),
        buff(1512310006),
        buff(1512310007),
    ]),
    duration: B1512.lasts(1512310001),
    stats: &[(CritRate, 10.0, ECHO), (CritDmg, 20.0, ECHO)],
    when: Trigger::Active,
    apply: Some(|f, row| {
        if f.is_active() && f.is_held(&BOON_REACTOR) {
            row.add(BonusAtk, 7.0 * f.stacks_of(&UNISON_BOON).min(4) as f64, ANY);
        }
    }),
    ..BUFF
};

static DEEP_DREAM: Effect = Effect {
    name: "Lily: Deep Dream Fragrance",
    rows: rows(&[buff(15121000021), buff(15129990012)]),
    duration: B1512.lasts(15121000021),
    at_cast: &[Change { when: WOVENS, takes: &[own(&DEEP_DREAM)], gains: &[(Forte2, 100.0)], ..CHANGE }],
    ..BUFF
};

static WHITE_FLOWERS: Effect = Effect {
    name: "Lily S1: Look, White Flowers from the Ruins of Dreams",
    rows: rows(&[buff(1512360102), buff(1512360103)]),
    ..BUFF
};
static S1: Effect = Effect {
    name: "Lily S1: Look, White Flowers from the Ruins of Dreams",
    rows: rows(&[buff(1512340001)]),
    at_start: &[Change { gives: &[team(&WHITE_FLOWERS)], ..CHANGE }],
    ..PIECE
};
static REQUIEM: Effect = Effect {
    name: "Lily S2: Listen, a Requiem from the Dream Cradle",
    rows: rows(&[buff(1512360201), buff(1512360202)]),
    ..BUFF
};
static S2: Effect = Effect {
    name: "Lily S2: Listen, a Requiem from the Dream Cradle",
    rows: rows(&[buff(1512340002)]),
    at_start: &[Change { gives: &[team(&REQUIEM)], ..CHANGE }],
    ..PIECE
};
const S3_FORTE: Change = Change { gains: &[(Forte1, 170.0)], ..CHANGE };
static S3: Effect = Effect {
    name: "Lily S3: May Your Soul Wander No More",
    rows: rows(&[buff(1512340003), buff(1512360301), buff(1512360302), buff(1512360303), buff(1512360304)]),
    at_start: &[S3_FORTE],
    at_cast: &[
        Change { when: ETERNALS, ..S3_FORTE },
        Change { when: Trigger::Action(&[&INTO_THE_DREAM_CRADLE]), gains: &[(Concerto, 1000.0)], ..CHANGE },
    ],
    at_hit: &[Change { when: FINALES, gains: &[(Energy, 1000.0)], ..CHANGE }],
    ..PIECE
};
static S4: Effect = Effect { name: "Lily S4: May Your Past Sink into Silence", ..PIECE };
static S5: Effect = Effect { name: "Lily S5: May You Find Peace in Endless Light", ..PIECE };
static S6: Effect = Effect {
    name: "Lily S6: May My Reverie Never End",
    rows: rows(&[buff(1512360601), buff(1512360602)]),
    pays: &[
        Pay { when: FINALES, stats: &[B1512.line(1512360601)], ..PAY },
        Pay { when: ETERNALS, stats: &[B1512.line(1512360602)], ..PAY },
    ],
    ..PIECE
};

static ETERNAL_SCENT_ICD: Effect =
    Effect { rows: rows(&[buff(1512350007)]), duration: Duration::Time(B1512.cooldown(1512350007)), ..BUFF };
static FINALE_SCENT_ICD: Effect =
    Effect { rows: rows(&[buff(1512350008)]), duration: Duration::Time(B1512.cooldown(1512350008)), ..BUFF };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Woven Scent",
    rows: rows(&[buff(1512350001), buff(1512350002), buff(1512350007), buff(1512350008)]),
    at_cast: &[
        Change {
            when: Trigger::All(&[ETERNALS, Trigger::Not(&Trigger::Held(&ETERNAL_SCENT_ICD))]),
            gives: &[own(&ETERNAL_SCENT_ICD)],
            gains: &[(Concerto, 1000.0)],
            ..CHANGE
        },
        Change {
            when: Trigger::All(&[FINALES, Trigger::Not(&Trigger::Held(&FINALE_SCENT_ICD))]),
            gives: &[own(&FINALE_SCENT_ICD)],
            gains: &[(Concerto, 1500.0)],
            ..CHANGE
        },
    ],
    ..PIECE
};
static INHERENT_2: Effect = Effect { name: "Inherent: Flowers for You", ..PIECE };

const BOTH_ENDS: Trigger = Trigger::Any(&[FINALES, ETERNALS]);
pub static LILY_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Lily",
        converts: &[
            Convert { when: BOTH_ENDS, over: 100.0, per: 0.5, most: 80.0, to: (CritRate, ANY), ..CONVERT },
            Convert { when: BOTH_ENDS, over: 100.0, per: 1.0, most: 160.0, to: (CritDmg, ANY), ..CONVERT },
        ],
        ..PIECE
    },
    max_forte: Some([300.0, 300.0, 0.0]),
    ..resonator!(1512, "Lily")
};

fn visit(opening: Vec<Word>, fairytale: bool) -> Vec<Word> {
    let woven = if fairytale {
        rotation![WOVEN_FAIRYTALE.hit(1), FAIRYTALES_FINALE]
    } else {
        rotation![WOVEN_PHANTASM.hit(1), PHANTASMS_END]
    };
    let ending = rotation![FALLACY, FORMRENDER, SPACETREK_EXPLORER, INTO_THE_DREAM_CRADLE.insta(), BLOOMING_FRAGRANCE];
    [opening, woven, ending].concat()
}
// Swapped back in during Slumberland, not handed the field by an Outro: Wake Up, then the opener's string, untested.
fn wake_ups() -> Vec<Word> {
    [
        visit(rotation![SWAP_IN, WAKE_UP_PHANTASM, BA1, BA2, REVERIE_BLEND, BA1], true),
        visit(rotation![SWAP_IN, WAKE_UP_FAIRYTALE, BA1, BA2, NIGHTMARE_BLEND, BA1], false),
    ]
    .concat()
}
pub static LILY: Loadout = Loadout {
    id: 15121,
    min_er: 260.0,
    resonator: &LILY_RESONATOR,
    weapons: &[&LULLABY, &CADENZA],
    sets: &[
        five(&FALLACY_MAINSLOT, &REJUVENATING_GLOW),
        five(&SPACETREK_EXPLORER_MAINSLOT, &STARRY_RADIANCE).requires(&[&JINGRAN_RESONATOR]),
        five(&FORMRENDER_MAINSLOT, &TINGED_YEARNING).requires(&[
            &JINHSI_RESONATOR,
            &SUOMING_RESONATOR,
            &HSIN_RESONATOR,
        ]),
    ],
    mainstats: || vec![vec![Main::HP4, Main::ER3, Main::ER3, Main::HP1, Main::HP1]],
    substats: || substats([Sub::Er, Sub::CritDmg, Sub::CritRate, Sub::Heavy, Sub::HpPct, Sub::FlatHp]),
    high_substats: || {
        high_subs([Sub::CritDmg, Sub::CritRate, Sub::Er, Sub::Heavy, Sub::HpPct, Sub::FlatHp, Sub::Skill])
    },
    rotations: |sequence| {
        let base = [
            visit(rotation![SWAP_IN, BA1, BA2, NIGHTMARE_BLEND, BA1], false),
            visit(rotation![ETERNAL_BLOOM_PHANTASM, BA3, REVERIE_BLEND], true),
            visit(rotation![ETERNAL_BLOOM_FAIRYTALE, BA3, NIGHTMARE_BLEND], false),
            // unenhanced intro, untested
            visit(rotation![FIRST_BLOOM, BA3, BA4, NIGHTMARE_BLEND], false),
            wake_ups(),
        ]
        .concat();
        if sequence < 3 {
            return vec![base];
        }
        let s3 = [
            visit(rotation![SWAP_IN, BA1, NIGHTMARE_BLEND], false),
            visit(rotation![ETERNAL_BLOOM_PHANTASM], false),
            visit(rotation![ETERNAL_BLOOM_FAIRYTALE, NIGHTMARE_BLEND], false),
            visit(rotation![FIRST_BLOOM, NIGHTMARE_BLEND], false),
            wake_ups(),
        ]
        .concat();
        vec![s3, base]
    },
    ..LOADOUT
};
