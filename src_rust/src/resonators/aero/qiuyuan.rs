use crate::echoes::jinzhou::{
    BELL_BORNE_GEOCHELONE, BELL_BORNE_GEOCHELONE_MAINSLOT, FALLACY, FALLACY_MAINSLOT, HERON, HERON_MAINSLOT,
    MOONLIT_CLOUDS, REJUVENATING_GLOW, SIERRA_GALE,
};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::septimont::{FENRICO, FENRICO_MAINSLOT, LAW_OF_HARMONY};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, NO_SET, five, mixed};
use crate::weapons::battlepass::LUMINGLOSS;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::EMERALD_SENTENCE;

const QIUYUAN_ACTION: Action = Action { element: AERO, scaling: Scaling::Atk, ..ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);

static INKSPLASH_OF_MIND: Gear =
    Gear { name: "Qiuyuan: Inksplash of Mind", duration: Duration::Frames(60 * 8), ..BUFF };

const BA1_DEF: Action = Action {
    label: "Inkwash 1",
    cast: Cast::Basic,
    plays: &[play(M1411, "1411001 AM_Attack01")],
    cast_position: GROUNDED,
    ..QIUYUAN_ACTION
};
static BA1: Action = BA1_DEF;
static BA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&BA1), ..BA1_DEF };
static BA2: Action = Action {
    label: "Inkwash 2",
    cast: Cast::Basic,
    plays: &[play(M1411, "1411002 AM_Attack02")],
    input_priority: Some(2),
    after: &[&BA1],
    ..QIUYUAN_ACTION
};
const ON_FORTE: &[Bullet] = &[Bullet { at: At::Effect(Kind::Forte1), ..BULLET }];
static BA3: Action = Action {
    label: "Inkwash 3",
    cast: Cast::Basic,
    plays: &[play(M1411, "1411003 AM_Attack03")],
    bullets: ON_FORTE,
    input_priority: Some(2),
    after: &[&BA2],
    ..QIUYUAN_ACTION
};
static HA: Action =
    Action { label: "Inkwash", cast: Cast::Heavy, plays: &[play(M1411, "1411100 AM_Attack_Hold")], ..QIUYUAN_ACTION };
const MA_DEF: Action = Action {
    label: "Inkwash Plunge",
    cast: Cast::Basic,
    plays: &[play(M1411, "1411010 AM_AirAttack_End midair")],
    cast_position: Some(Position::Midair),
    end_position: GROUNDED,
    ..QIUYUAN_ACTION
};
static MA: Action = MA_DEF;
static MA_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&MA), ..MA_DEF };

const THUS_SPOKE: Action = Action { cast: Cast::Basic, kind: Some(HEAVY), input_priority: Some(2), ..QIUYUAN_ACTION };
const ENOUGH_SOLILOQUY: &[Need] = &[Need::Least(Bar::Forte1, 200.0)];
const EBA1_DEF: Action = Action {
    label: "Thus Spoke the Blade: Inkwash 1",
    plays: &[play(M1411, "1411020 AM_EX_Attack01")],
    input_priority: Some(1),
    needs: ENOUGH_SOLILOQUY,
    cast_position: GROUNDED,
    ..THUS_SPOKE
};
static EBA1: Action = EBA1_DEF;
static EBA1_SWAP_IN: Action = Action { input: Some(Input::SwapIn), form_of: Some(&EBA1), ..EBA1_DEF };
static EBA2: Action = Action {
    label: "Thus Spoke the Blade: Inkwash 2",
    plays: &[play(M1411, "1411030 AM_EX_Attack02")],
    after: &[&EBA1],
    needs: ENOUGH_SOLILOQUY,
    ..THUS_SPOKE
};
static EBA3: Action = Action {
    label: "Thus Spoke the Blade: Inkwash 3",
    plays: &[play(M1411, "1411040 AM_EX_Attack03")],
    bullets: ON_FORTE,
    after: &[&EBA2, &ATTACK_THE_MUST_DEFEND],
    ..THUS_SPOKE
};
static EBA4: Action = Action {
    label: "Thus Spoke the Blade: Inkwash 4",
    plays: &[play(M1411, "1411050 AM_EX_Attack04")],
    after: &[&EBA3, &HA],
    ..THUS_SPOKE
};

static SKILL_COOLDOWN: Cooldown = Cooldown { frames: 60 * 14, ..COOLDOWN };
static THROUGH_THE_GROVES: Action = Action {
    label: "Through the Groves",
    cast: Cast::Skill,
    kind: Some(ECHO),
    plays: &[play(M1411, "1411200 AM_Skill04")],
    shared_cooldown: Some(&SKILL_COOLDOWN),
    ..QIUYUAN_ACTION
};
static UNDAUNTED_WAYFARER: Action = Action {
    label: "Undaunted Wayfarer (Hold)",
    cast: Cast::Skill,
    kind: Some(ECHO),
    plays: &[play(M1411, "1411210 AM_EX_Skill01_Hit")],
    input: Some(Input::SkillHold),
    shared_cooldown: Some(&SKILL_COOLDOWN),
    ..QIUYUAN_ACTION
};
static STRAW_CAPE_IN_DRIZZLY_RAIN: Action = Action {
    label: "Straw Cape in Drizzly Rain (S3)",
    cast: Cast::Skill,
    kind: Some(ECHO),
    plays: &[play(M1411, "1411280 AM_EX_Skill01_Qianghua")],
    cooldown: Some(60 * 20),
    input_priority: Some(1),
    needs: &[Need::Least(Bar::Concerto, 10000.0)],
    holds: &[&S3],
    lacks: &[&INKSPLASH_OF_MIND],
    gear: Gear {
        on_cast: Some(|f| f.chain_as(EBA2.press())),
        at_cast: &[Change { takes: &[own(&QUIETUDE_WITHIN)], gives: &[own(&STRAW_CAPE)], ..CHANGE }],
        ..BUFF
    },
    ..QIUYUAN_ACTION
};
static SUNDERING_STRIKE_CAST: Action = Action {
    label: "Sundering Strike",
    cast: Cast::Liberation,
    kind: Some(ECHO),
    plays: &[play(M1411, "1411300 AM_Burst01")],
    gear: Gear { at_cast: &[Change { gives: &[team(&SUNDERING_STRIKE)], ..CHANGE }], ..BUFF },
    ..QIUYUAN_ACTION
};
static ATTACK_THE_MUST_DEFEND: Action = Action {
    label: "Attack the Must-Defend",
    cast: Cast::Intro,
    kind: Some(HEAVY),
    plays: &[play(M1411, "1411400 AM_SkillQte")],
    ..QIUYUAN_ACTION
};
static STRIKE_BEFORE_READY: Action = Action {
    label: "Strike Before Ready",
    cast: Cast::Outro,
    kind: Some(ECHO),
    plays: &[play(M1411, "1411601 AM_EX_SkillQte")],
    gear: Gear { at_cast: &[Change { gives: &[qte(&QIUYUAN_OUTRO)], ..CHANGE }], ..BUFF },
    ..QIUYUAN_ACTION
};
static SHEATH_FALLEN: Action = Action {
    label: "Sheath Fallen, New Shoots Revealed (S3)",
    cast: Cast::Outro,
    kind: Some(ECHO),
    plays: &[play(M1411, "1411601 AM_EX_SkillQte 0502f6de")],
    input_priority: Some(1),
    holds: &[&STRAW_CAPE],
    gear: Gear { at_cast: &[Change { takes: &[own(&STRAW_CAPE)], gives: &[qte(&QIUYUAN_OUTRO)], ..CHANGE }], ..BUFF },
    ..QIUYUAN_ACTION
};
static INKSPLASH_EXIT: Action = Action {
    label: "Forte - Inksplash of Mind (S6)",
    kind: Some(ECHO),
    node: Node::Forte,
    bullets: &[Bullet { mv: Some(60000.0), ..BULLET }],
    ..QIUYUAN_ACTION
};

// Its three stages count as an Echo Skill once a visit.
static BLADE_ECHO_SPENT: Gear = BUFF;
fn drop_spent_echo(f: &mut Fight) {
    if f.is_held(&BLADE_ECHO_SPENT) {
        f.dropped = Some(Cast::Echo);
    }
}
const BLADE_ECHO: Gear = Gear { every_cast: Some(drop_spent_echo), ..BUFF };
const BLADE: Action = Action {
    cast: Cast::Heavy,
    subcast: Cast::Echo,
    node: Node::Forte,
    input_priority: Some(2),
    holds: &[&INKSPLASH_OF_MIND],
    gear: BLADE_ECHO,
    ..QIUYUAN_ACTION
};
static TO_TEACH: Action = Action {
    label: "Thus Spoke the Blade: To Teach",
    plays: &[play(M1411, "1411110 AM_EX_Attack_Hold_01")],
    input_priority: Some(1),
    ..BLADE
};
static TO_SAVE: Action = Action {
    label: "Thus Spoke the Blade: To Save",
    plays: &[play(M1411, "1411120 AM_EX_Attack_Hold_02_2")],
    after: &[&TO_TEACH],
    ..BLADE
};
static TO_SACRIFICE: Action = Action {
    label: "Thus Spoke the Blade: To Sacrifice",
    plays: &[play(M1411, "1411130 AM_EX_Attack_Hold_03")],
    bullets: &[Bullet { at: At::Hit(1), gives: &[(Kind::Concerto, 701.0)], ..BULLET }],
    after: &[&TO_SAVE],
    gear: Gear {
        at_cast: &[Change { takes: &[own(&INKSPLASH_OF_MIND)], ..CHANGE }],
        at_end: &[Change { gives: &[own(&BLADE_ECHO_SPENT)], ..CHANGE }],
        ..BLADE_ECHO
    },
    ..BLADE
};
const BLADES: &[&Action] = &[&TO_TEACH, &TO_SAVE, &TO_SACRIFICE];

static FLOWING_PANACEA: Gear = Gear {
    name: "Qiuyuan: Flowing Panacea",
    duration: Duration::Frames(60 * 20),
    stats: &[(BonusAtk, 10.0, ANY)],
    ..BUFF
};
static BAMBOOS_SHADE: Gear = Gear {
    name: "Qiuyuan: Bamboo's Shade",
    duration: Duration::Frames(60 * 30),
    apply: Some(|f, row| {
        if f.is_active() {
            row.add(DmgBonus, 30.0, ECHO);
            if f.stacks_on(f.member_of(&QIUYUAN_RESONATOR), &S2) > 0 {
                row.credit(&S2, |row| row.add(Amp, 30.0, ECHO));
            }
        }
    }),
    ..BUFF
};
static QUIETUDE_WITHIN: Gear = Gear {
    name: "Inherent: Quietude Within",
    shows: Shows::Name,
    duration: Duration::Frames(60 * 10),
    stats: &[(DamageReduce, -50.0, ANY)],
    when: Trigger::Action(BLADES),
    at_cast: &[Change { when: Trigger::Action(&[&TO_SACRIFICE]), gains: concerto(3000.0), ..CHANGE }],
    lost_on_swap: true,
    ..BUFF
};
static SUNDERING_STRIKE: Gear = Gear {
    name: "Qiuyuan: Sundering Strike",
    duration: Duration::Frames(60 * 30),
    stats: &[(CritDmg, 30.0, ANY)],
    when: Trigger::Active,
    ..BUFF
};
static QIUYUAN_OUTRO: Gear = Gear {
    name: "Qiuyuan: Outro",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 50.0, ECHO)],
    lost_on_swap: true,
    ..BUFF
};

fn soliloquy_after(f: &Fight) -> f64 {
    f.forte(1) + f.press.gives[2]
}
fn fills_soliloquy(f: &Fight) -> bool {
    f.forte(1) < 600.0 && soliloquy_after(f) >= 600.0
}
static INHERENT_1: Gear = Gear {
    name: "Inherent: Quietude Within",
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::If(fills_soliloquy), Trigger::Not(&Trigger::Held(&STRAW_CAPE))]),
        gives: &[own(&QUIETUDE_WITHIN)],
        ..CHANGE
    }],
    ..PIECE
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Drink Away Woes Age-Old",
    grants: &[Change { when: Trigger::If(|f| f.press.gives[2] > 0.0), gives: &[own(&FLOWING_PANACEA)], ..CHANGE }],
    ..PIECE
};

static S1: Gear = Gear { name: "Qiuyuan S1: Sword Sheathed, Mind Unclouded", stats: &[(CritRate, 20.0, ANY)], ..PIECE };
static S2: Gear = Gear { name: "Qiuyuan S2: O Blade, I, Who Teach No More", ..PIECE };
static S3: Gear = Gear {
    name: "Qiuyuan S3: O Blade, I, Who Save No More",
    stats: &[(AddMv, 50000.0, ANY)],
    when: Trigger::Action(&[&SUNDERING_STRIKE_CAST]),
    ..PIECE
};
static STRAW_CAPE: Gear = Gear {
    name: "Qiuyuan S3: Straw Cape in Drizzly Rain",
    at_cast: &[Change { when: Trigger::Action(BLADES), gains: concerto(3000.0), ..CHANGE }],
    stats: &[(AddMv, 60000.0, ANY)],
    when: Trigger::Any(&[
        Trigger::Bullet(&TO_TEACH, -1),
        Trigger::Bullet(&TO_SAVE, -1),
        Trigger::Bullet(&TO_SACRIFICE, -1),
    ]),
    ..BUFF
};
static S4: Gear =
    Gear { name: "Qiuyuan S4: O Blade, I, Who Sacrifice No More", stats: &[(BonusAtk, 20.0, ANY)], ..PIECE };
static S5: Gear =
    Gear { name: "Qiuyuan S5: O Blade, I, Who Await to be Wielded", stats: &[(DefIgnore, 15.0, ANY)], ..PIECE };
static S6: Gear = Gear {
    name: "Qiuyuan S6: Thus I Heard, Thus I Saw, Thus I Spoke",
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Action(&[&TO_SACRIFICE]), Trigger::Active]),
        plays: &[&INKSPLASH_EXIT],
        ..CHANGE
    }],
    grants: &[Change { when: Trigger::Action(&[&STRAW_CAPE_IN_DRIZZLY_RAIN]), gives: &[own(&THUS_I_SPOKE)], ..CHANGE }],
    ..PIECE
};
static THUS_I_SPOKE: Gear = Gear {
    name: "Qiuyuan S6: Thus I Heard, Thus I Saw, Thus I Spoke",
    duration: Duration::Frames(60 * 6),
    stats: &[(CritDmg, 100.0, ANY)],
    lost_on_swap: true,
    ..BUFF
};

static TALENTS: Gear =
    Gear { name: "Qiuyuan: Talents", stats: &[(CritRate, 8.0, ANY), (BonusAtk, 11.9999997, ANY)], ..PIECE };
pub static QIUYUAN_RESONATOR: Resonator = Resonator {
    id: 1411,
    name: "Qiuyuan",
    element: AERO,
    weapon: WeaponType::Sword,
    body: Body::MaleXL,
    stats: &[(BaseHp, 12237.5, ANY), (BaseAtk, 375.0, ANY), (BaseDef, 1197.7756, ANY)],
    gear: Gear {
        name: "Qiuyuan",
        at_cast: &[
            Change { when: Trigger::Cast(&[Cast::Intro]), takes: &[own(&BLADE_ECHO_SPENT)], ..CHANGE },
            Change { when: Trigger::If(|f| soliloquy_after(f) >= 400.0), gives: &[team(&BAMBOOS_SHADE)], ..CHANGE },
            Change { when: Trigger::If(fills_soliloquy), gives: &[own(&INKSPLASH_OF_MIND)], ..CHANGE },
        ],
        on_hit: Some(|f| {
            if f.runs_any(BLADES) {
                drop_spent_echo(f);
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [600.0, 0.0, 0.0],
    actions: &[
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &MA,
        &MA_SWAP_IN,
        &HA,
        &EBA1,
        &EBA1_SWAP_IN,
        &EBA2,
        &EBA3,
        &EBA4,
        &THROUGH_THE_GROVES,
        &UNDAUNTED_WAYFARER,
        &SUNDERING_STRIKE_CAST,
        &ATTACK_THE_MUST_DEFEND,
        &STRIKE_BEFORE_READY,
        &STRAW_CAPE_IN_DRIZZLY_RAIN,
        &SHEATH_FALLEN,
        &TO_TEACH,
        &TO_SAVE,
        &TO_SACRIFICE,
    ],
    ..RESONATOR
};

const QIUYUAN_DEF: Loadout = Loadout {
    min_crit_rate: 65.0,
    resonator: &QIUYUAN_RESONATOR,
    weapons: &[&EMERALD_SENTENCE, &EMERALD_OF_GENESIS, &LUMINGLOSS],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Aero3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Heavy, Sub::FlatAtk, Sub::Basic, Sub::Liberation])
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
pub static QIUYUAN: Loadout = Loadout {
    id: 14111,
    sets: &[
        mixed(&FENRICO_MAINSLOT, [(&LAW_OF_HARMONY, 3), (&SIERRA_GALE, 2), NO_SET]),
        mixed(&HERON_MAINSLOT, [(&LAW_OF_HARMONY, 3), (&MOONLIT_CLOUDS, 2), NO_SET]),
        mixed(&BELL_BORNE_GEOCHELONE_MAINSLOT, [(&LAW_OF_HARMONY, 3), (&MOONLIT_CLOUDS, 2), NO_SET]),
        mixed(&FALLACY_MAINSLOT, [(&LAW_OF_HARMONY, 3), (&REJUVENATING_GLOW, 2), NO_SET]),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &MOONLIT_CLOUDS),
    ],
    rotations: |_| {
        let echoes = rotation![FENRICO, HERON.insta().then(DODGE), BELL_BORNE_GEOCHELONE, FALLACY];
        let blades = rotation![TO_TEACH, TO_SAVE, TO_SACRIFICE, STRIKE_BEFORE_READY];
        vec![
            [
                rotation![SWAP_IN, BA1, HA, EBA4],
                echoes.clone(),
                rotation![SUNDERING_STRIKE_CAST, HA, EBA4.commit(0), DODGE],
                rotation![EBA1, EBA2.insta(), DODGE, EBA1, EBA2.insta()],
                blades.clone(),
                // rotation![ATTACK_THE_MUST_DEFEND, UNDAUNTED_WAYFARER.insta()],
                // echoes.clone(),
                // rotation![SUNDERING_STRIKE_CAST, EBA1, EBA2.insta(), TO_TEACH, TO_SAVE, TO_SACRIFICE],
                rotation![ATTACK_THE_MUST_DEFEND, EBA3, EBA4],
                echoes,
                rotation![SUNDERING_STRIKE_CAST, UNDAUNTED_WAYFARER],
                blades,
            ]
            .concat(),
        ]
    },
    ..QIUYUAN_DEF
};
pub static QIUYUAN_MDPS: Loadout = Loadout {
    id: 14112,
    sets: &[mixed(&FENRICO_MAINSLOT, [(&LAW_OF_HARMONY, 3), (&SIERRA_GALE, 2), NO_SET])],
    rotations: |sequence| {
        if sequence < 3 {
            return vec![];
            // return vec![rotation![
            //     ATTACK_THE_MUST_DEFEND, EBA3, EBA4, FENRICO, HERON, BELL_BORNE_GEOCHELONE, FALLACY,
            //     UNDAUNTED_WAYFARER, TO_TEACH, TO_SAVE, TO_SACRIFICE, HA, EBA4, SUNDERING_STRIKE_CAST, HA,
            //     EBA4.commit(0), DODGE, EBA1, EBA2.insta(), DODGE, EBA1, EBA2.insta(),
            //     TO_TEACH, TO_SAVE, TO_SACRIFICE, STRIKE_BEFORE_READY,
            // ]];
        }
        vec![rotation![
            ATTACK_THE_MUST_DEFEND,
            EBA3,
            EBA4,
            FENRICO,
            HERON,
            BELL_BORNE_GEOCHELONE,
            FALLACY,
            UNDAUNTED_WAYFARER,
            TO_TEACH,
            TO_SAVE,
            TO_SACRIFICE,
            SUNDERING_STRIKE_CAST,
            STRAW_CAPE_IN_DRIZZLY_RAIN,
            EBA3,
            EBA4,
            TO_TEACH,
            TO_SAVE,
            TO_SACRIFICE,
            SHEATH_FALLEN,
        ]]
    },
    ..QIUYUAN_DEF
};
