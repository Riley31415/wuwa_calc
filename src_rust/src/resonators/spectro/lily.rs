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

const LILY_ACTION: Action = Action { element: SPECTRO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..LILY_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static PHANTASM_MODE: Gear = Gear { name: "Lily: Woven Phantasm", ..BUFF };
static ETERNAL_READY: Gear = Gear { name: "Lily: Eternal Bloom Ready", ..BUFF };
static SLUMBERLAND_STATE: Gear = Gear { name: "Lily: Slumberland", duration: Duration::Frames(60 * 50), ..BUFF };

static BA1: Action = Action {
    label: "Mend and Cleanse 1",
    plays: &[play(M1512, "15124001 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: &[&SLUMBERLAND_STATE],
    input_priority: None,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action =
    Action { cast_position: GROUNDED, lacks: &[&SLUMBERLAND_STATE], ..on_input(&BA1, Input::SwapIn) };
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
    cast_position: MIDAIR,
    lacks: &[&SLUMBERLAND_STATE],
    end_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action =
    Action { cast_position: MIDAIR, lacks: &[&SLUMBERLAND_STATE], ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action {
    label: "Mend and Cleanse",
    cast: Cast::DodgeCounter,
    plays: &[play(M1512, "151240032 AM_Attack03_Counter")],
    ..LILY_ACTION
};

static BLEND_CD: Cooldown = Cooldown { frames: 60 * 13, ..COOLDOWN };
const BLEND: Action = Action {
    cast: Cast::Skill,
    plays: &[play(M1512, "15126001 AM_Skill01_1")],
    shared_cooldown: Some(&BLEND_CD),
    ..LILY_ACTION
};
static NIGHTMARE_BLEND: Action = Action {
    label: "Nightmare Blend",
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&PHANTASM_MODE)], ..CHANGE }], ..BULLET }],
    ..BLEND
};
static REVERIE_BLEND: Action = Action {
    label: "Reverie Blend",
    input_priority: Some(1),
    holds: &[&PHANTASM_MODE],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { takes: &[own(&PHANTASM_MODE)], ..CHANGE }], ..BULLET }],
    ..BLEND
};

const HEALING: Bullet =
    Bullet { at: At::Effect(Kind::Heal), at_hit: &[Change { gives: &[own(&HEALS)], ..CHANGE }], ..BULLET };
const fn weaving<const N: usize>(concertos: usize) -> [Bullet; N] {
    let mut bullets = [Bullet { at: At::Effect(Kind::Forte1), ..BULLET }; N];
    (bullets[0], bullets[1]) = (HEALING, HEALING);
    let mut i = 0;
    while i < concertos {
        bullets[2 + i].at = At::Effect(Kind::Concerto);
        i += 1;
    }
    bullets
}
const WOVEN: Action = Action {
    cast: Cast::Heavy,
    node: Node::Forte,
    renames: &[(Kind::Forte1, Some(Kind::Forte2))],
    needs: &[Need::Least(Bar::Forte1, 300.0)],
    empties: [true, false, false],
    gear: Gear {
        at_cast: &[Change {
            when: Trigger::Held(&DEEP_DREAM),
            takes: &[own(&DEEP_DREAM)],
            gains: Some(Gain { forte: [0.0, 100.0, 0.0], ..GAIN }),
            ..CHANGE
        }],
        on_end: Some(|f| {
            if !f.press_cut() {
                let phantasm = f.runs_any(&[&WOVEN_PHANTASM_BASE, &WOVEN_PHANTASM_S3]);
                f.queue_on_field(if phantasm { &PHANTASMS_END } else { &FAIRYTALES_FINALE });
                return;
            }
            let left = f.forte(2);
            if left > 0.0 && left < 300.0 {
                f.add_gain(&Gain { forte: [left, -left, 0.0], ..GAIN });
            }
        }),
        ..BUFF
    },
    ..LILY_ACTION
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
    input_priority: Some(1),
    holds: &[&PHANTASM_MODE],
    lacks: &[&S3],
    bullets: &weaving::<20>(3),
    ..WOVEN
};
static WOVEN_PHANTASM_S3: Action = Action {
    label: "Woven Phantasm",
    plays: &[play(M1512, "15124103 AM_ChargeAttack02 022009ce")],
    input_priority: Some(1),
    holds: &[&PHANTASM_MODE, &S3],
    bullets: &weaving::<19>(2),
    ..WOVEN
};
static WOVEN_FAIRYTALE: Action = Action {
    label: "Woven Fairytale Resolver",
    cast: Cast::Heavy,
    resolve: Some(|f, _| Some(if f.is_held(&S3) { &WOVEN_FAIRYTALE_S3 } else { &WOVEN_FAIRYTALE_BASE })),
    ..ACTION
};
static WOVEN_PHANTASM: Action = Action {
    label: "Woven Phantasm Resolver",
    cast: Cast::Heavy,
    resolve: Some(|f, _| Some(if f.is_held(&S3) { &WOVEN_PHANTASM_S3 } else { &WOVEN_PHANTASM_BASE })),
    ..ACTION
};

static SILVERED_CD: Cooldown = Cooldown { frames: 60 * 20, ..COOLDOWN };
const FINALE: Action = Action {
    cast: Cast::Heavy,
    node: Node::Forte,
    scaling: Scaling::Hp,
    needs: &[Need::Least(Bar::Forte2, 300.0)],
    empties: [false, true, false],
    shared_cooldown: Some(&SILVERED_CD),
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[own(&SILLAGE)], ..CHANGE }], ..BULLET }],
    ..LILY_ACTION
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
    input_priority: Some(1),
    after: &[&WOVEN_PHANTASM_BASE, &WOVEN_PHANTASM_S3],
    holds: &[&PHANTASM_MODE],
    ..FINALE
};
const FINALES: Trigger = Trigger::Action(&[&FAIRYTALES_FINALE, &PHANTASMS_END]);

static INTO_THE_DREAM_CRADLE: Action = Action {
    label: "Into the Dream Cradle",
    cast: Cast::Liberation,
    kind: Some(ANY),
    plays: &[play(M1512, "15128001 AM_Burst01")],
    lacks: &[&SLUMBERLAND_STATE],
    end_skill: Some(3302),
    blocks: Blocks { swap: Some(302), ..BLOCKS },
    anim_priority: Some(&[(0, 10), (302, 2)]),
    bullets: &[HEALING; 17],
    gear: Gear {
        at_cast: &[Change { gives: &[team(&CRADLE_LULLABY), own(&ETERNAL_READY), own(&SLUMBERLAND_STATE)], ..CHANGE }],
        ..BUFF
    },
    ..LILY_ACTION
};
fn leave_slumberland(f: &mut Fight) {
    f.revoke(&SLUMBERLAND_STATE);
    f.cancel(&[&INTO_THE_DREAM_CRADLE]);
}
const WAKE_UP: Action = Action {
    label: "Liberation - Wake Up",
    input: Some(Input::Liberation),
    input_priority: Some(1),
    end_skill: Some(30),
    anim_priority: Some(&[(0, 4)]),
    cast_priority: Some(10),
    bullets: &[Bullet { element: Some(ANY), on_hit: Some(leave_slumberland), ..BULLET }],
    ..LILY_ACTION
};
static WAKE_UP_PHANTASM: Action = Action { holds: &[&SLUMBERLAND_STATE, &PHANTASM_MODE], ..WAKE_UP };
static WAKE_UP_FAIRYTALE: Action = Action { holds: &[&SLUMBERLAND_STATE], lacks: &[&PHANTASM_MODE], ..WAKE_UP };

static FIRST_BLOOM: Action = Action {
    label: "First Bloom",
    cast: Cast::Intro,
    plays: &[play(M1512, "15129001 AM_QTE")],
    lacks: &[&ETERNAL_READY],
    ..LILY_ACTION
};
const ETERNAL_BLOOM: Action = Action {
    label: "Eternal Bloom",
    cast: Cast::Intro,
    scaling: Scaling::Hp,
    plays: &[play(M1512, "15129002 AM_Burst01_QTE")],
    bullets: &[Bullet { at: At::Effect(Kind::Forte1), ..BULLET }],
    gear: Gear {
        on_cast: Some(|f| {
            f.revoke(&ETERNAL_READY);
            f.apply(&DEEP_DREAM, 1);
            leave_slumberland(f);
        }),
        ..BUFF
    },
    ..LILY_ACTION
};
static ETERNAL_BLOOM_PHANTASM: Action = Action { holds: &[&ETERNAL_READY, &PHANTASM_MODE], ..ETERNAL_BLOOM };
static ETERNAL_BLOOM_FAIRYTALE: Action = Action { holds: &[&ETERNAL_READY], lacks: &[&PHANTASM_MODE], ..ETERNAL_BLOOM };
const ETERNALS: Trigger = Trigger::Action(&[&ETERNAL_BLOOM_PHANTASM, &ETERNAL_BLOOM_FAIRYTALE]);

static BLOOMING_FRAGRANCE: Action = Action {
    label: "Blooming Fragrance",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear {
        on_cast: Some(|f| {
            f.apply_on(f.team(), &LILY_OUTRO, 1);
            if !f.is_held(&SILLAGE) {
                return;
            }
            f.revoke(&SILLAGE);
            // A negative reduction: the 20s start over from this frame.
            let now = f.clock.game;
            if let Some(cd) = f.spent(f.who, PHANTASMS_END.press(), now) {
                f.reduce_cooldown(&PHANTASMS_END, cd.next - SILVERED_CD.frames - now);
            }
            f.apply_on(f.team(), &SILVERED_DREAM, 1);
        }),
        ..BUFF
    },
    ..LILY_ACTION
};
static LILY_OUTRO: Gear =
    Gear { name: "Lily: Outro", duration: Duration::Frames(60 * 30), stats: &[(Amp, 25.0, ANY)], ..BUFF };

static CRADLE_LULLABY: Gear = Gear {
    name: "Lily: Cradle Lullaby",
    duration: Duration::Frames(60 * 25),
    lost_with_it: &[&DREAM_AROMA],
    every_cast: Some(|f| {
        if f.press.input != Input::Intro {
            return;
        }
        let team = f.team();
        if f.who == f.member_of(&LILY_RESONATOR) {
            f.revoke_on(team, &CRADLE_LULLABY);
        } else {
            f.apply_on(team, &DREAM_AROMA, if f.team_stacks(&WHITE_FLOWERS) > 0 { 2 } else { 1 });
        }
    }),
    ..BUFF
};
static DREAM_AROMA: Gear = Gear {
    name: "Lily: Dream Aroma",
    max_stacks: 4,
    stats: &[(BonusAtk, 7.0, ANY)],
    per_stack: true,
    pays: &[Pay {
        when: Trigger::Team(&REQUIEM),
        stats: &[(CritRate, 2.0, ANY), (CritDmg, 6.0, ANY)],
        per_stack: true,
        ..PAY
    }],
    ..BUFF
};

static SILLAGE: Gear = Gear { name: "Lily: Sillage", duration: Duration::Frames(60 * 6), ..BUFF };
static SILVERED_DREAM: Gear = Gear {
    name: "Lily: Silvered Dream",
    duration: Duration::Frames(60 * 30),
    stats: &[(CritRate, 10.0, ECHO), (CritDmg, 20.0, ECHO)],
    when: Trigger::Active,
    apply: Some(|f, row| {
        if f.is_active() && f.is_held(&BOON_REACTOR) {
            row.add(BonusAtk, 7.0 * f.stacks_of(&UNISON_BOON).min(4) as f64, ANY);
        }
    }),
    ..BUFF
};

static DEEP_DREAM: Gear = Gear { name: "Lily: Deep Dream Fragrance", duration: Duration::Frames(60 * 8), ..BUFF };

static WHITE_FLOWERS: Gear = Gear { name: "Lily S1: Look, White Flowers from the Ruins of Dreams", ..BUFF };
static S1: Gear = Gear {
    name: "Lily S1: Look, White Flowers from the Ruins of Dreams",
    at_start: &[Change { gives: &[team(&WHITE_FLOWERS)], ..CHANGE }],
    ..PIECE
};
static REQUIEM: Gear = Gear { name: "Lily S2: Listen, a Requiem from the Dream Cradle", ..BUFF };
static S2: Gear = Gear {
    name: "Lily S2: Listen, a Requiem from the Dream Cradle",
    at_start: &[Change { gives: &[team(&REQUIEM)], ..CHANGE }],
    ..PIECE
};
const S3_FORTE: Change = Change { gains: Some(Gain { forte: [170.0, 0.0, 0.0], ..GAIN }), ..CHANGE };
static S3: Gear = Gear {
    name: "Lily S3: May Your Soul Wander No More",
    at_start: &[S3_FORTE],
    at_cast: &[
        Change { when: ETERNALS, ..S3_FORTE },
        Change { when: Trigger::Action(&[&INTO_THE_DREAM_CRADLE]), gains: concerto(1000.0), ..CHANGE },
    ],
    at_hit: &[Change { when: FINALES, gains: energy(1000.0), ..CHANGE }],
    ..PIECE
};
static S4: Gear = Gear { name: "Lily S4: May Your Past Sink into Silence", ..PIECE };
static S5: Gear = Gear { name: "Lily S5: May You Find Peace in Endless Light", ..PIECE };
static S6: Gear = Gear {
    name: "Lily S6: May My Reverie Never End",
    pays: &[
        Pay { when: FINALES, stats: &[(DmgBonus, 100.0, SPECTRO)], ..PAY },
        Pay { when: ETERNALS, stats: &[(DmgBonus, 700.0, SPECTRO)], ..PAY },
    ],
    ..PIECE
};

static ETERNAL_SCENT_ICD: Gear = Gear { duration: Duration::Frames(60 * 20), ..BUFF };
static FINALE_SCENT_ICD: Gear = Gear { duration: Duration::Frames(60 * 20), ..BUFF };
static INHERENT_1: Gear = Gear {
    name: "Inherent: Woven Scent",
    at_cast: &[
        Change {
            when: Trigger::All(&[ETERNALS, Trigger::Not(&Trigger::Held(&ETERNAL_SCENT_ICD))]),
            gives: &[own(&ETERNAL_SCENT_ICD)],
            gains: concerto(1000.0),
            ..CHANGE
        },
        Change {
            when: Trigger::All(&[FINALES, Trigger::Not(&Trigger::Held(&FINALE_SCENT_ICD))]),
            gives: &[own(&FINALE_SCENT_ICD)],
            gains: concerto(1500.0),
            ..CHANGE
        },
    ],
    ..PIECE
};
static INHERENT_2: Gear = Gear { name: "Inherent: Flowers for You", ..PIECE };

static TALENTS: Gear =
    Gear { name: "Lily: Talents", stats: &[(BonusHp, 11.9999997, ANY), (HealingBonus, 12.0, ANY)], ..PIECE };
pub static LILY_RESONATOR: Resonator = Resonator {
    id: 1512,
    name: "Lily",
    element: SPECTRO,
    weapon: WeaponType::Pistols,
    body: Body::FemaleMS,
    stats: &[(BaseHp, 16712.5, ANY), (BaseAtk, 287.5, ANY), (BaseDef, 1099.998, ANY)],
    gear: Gear {
        name: "Lily",
        convert: Some(|f, row| {
            if FINALES.met(f) || ETERNALS.met(f) {
                let converted = row.get(ER) - 100.0;
                row.add(CritRate, (0.5 * converted).min(80.0), ANY);
                row.add(CritDmg, converted.min(160.0), ANY);
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 17500.0,
    max_forte: [300.0, 300.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &BA4,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &NIGHTMARE_BLEND,
        &REVERIE_BLEND,
        &WOVEN_FAIRYTALE_BASE,
        &WOVEN_FAIRYTALE_S3,
        &WOVEN_PHANTASM_BASE,
        &WOVEN_PHANTASM_S3,
        &FAIRYTALES_FINALE,
        &PHANTASMS_END,
        &INTO_THE_DREAM_CRADLE,
        &FIRST_BLOOM,
        &BLOOMING_FRAGRANCE,
        &ETERNAL_BLOOM_PHANTASM,
        &ETERNAL_BLOOM_FAIRYTALE,
        &WAKE_UP_PHANTASM,
        &WAKE_UP_FAIRYTALE,
    ],
    ..RESONATOR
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
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
