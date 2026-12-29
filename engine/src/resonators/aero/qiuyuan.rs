use crate::buffs::B1411;
use crate::cooldowns::K1411;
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

static INKSPLASH_OF_MIND: Effect = Effect {
    name: "Qiuyuan: Inksplash of Mind",
    rows: rows(&[buff(1411800001)]),
    duration: B1411.lasts(1411800001),
    lost_at_cast: Trigger::Action(&[&TO_SACRIFICE]),
    ..BUFF
};

static BA1: Action = Action {
    label: "Inkwash 1",
    plays: &[play(M1411, "1411001 AM_Attack01")],
    cast_position: Grounded,
    also: &[Input::SwapIn],
    ..ACTION
};
static BA2: Action = Action {
    label: "Inkwash 2",
    plays: &[play(M1411, "1411002 AM_Attack02")],
    input_priority: 2,
    after: &[&BA1],
    ..ACTION
};
const ON_FORTE: &[Bullet] = &[Bullet { at: At::Effect(Forte1), ..BULLET }];
static BA3: Action = Action {
    label: "Inkwash 3",
    plays: &[play(M1411, "1411003 AM_Attack03")],
    bullets: ON_FORTE,
    input_priority: 2,
    after: &[&BA2],
    ..ACTION
};
static HA: Action =
    Action { label: "Inkwash", plays: &[play(M1411, "1411100 AM_Attack_Hold")], cast_position: Grounded, ..ACTION };
static MA: Action = Action {
    label: "Inkwash Plunge",
    plays: &[play(M1411, "1411010 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    also: &[Input::SwapIn],
    ..ACTION
};

static DC: Action = Action {
    label: "Inkwash",
    plays: &[play(M1411, "1411500 AM_Move_Attack")],
    needs: &[Need::Most(Forte1, 199.0)],
    bullets: ON_FORTE,
    ..ACTION
};

const THUS_SPOKE: Action = Action { input_priority: 2, ..ACTION };
const ENOUGH_SOLILOQUY: &[Need] = &[Need::Least(Forte1, 200.0)];
static EBA1: Action = Action {
    label: "Thus Spoke the Blade: Inkwash 1",
    plays: &[play(M1411, "1411020 AM_EX_Attack01")],
    input_priority: 1,
    needs: ENOUGH_SOLILOQUY,
    cast_position: Grounded,
    also: &[Input::SwapIn],
    ..THUS_SPOKE
};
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

static SKILL_COOLDOWN: Cooldown = K1411.cooldown(1411200);
static THROUGH_THE_GROVES: Action = Action {
    label: "Through the Groves",
    plays: &[play(M1411, "1411200 AM_Skill04")],
    cast_position: Grounded,
    shared_cooldown: Some(&SKILL_COOLDOWN),
    ..ACTION
};
static UNDAUNTED_WAYFARER: Action = Action {
    label: "Undaunted Wayfarer (Hold)",
    plays: &[play(M1411, "1411210 AM_EX_Skill01_Hit")],
    shared_cooldown: Some(&SKILL_COOLDOWN),
    ..ACTION
};
static STRAW_CAPE_IN_DRIZZLY_RAIN: Action = Action {
    label: "Straw Cape in Drizzly Rain (S3)",
    plays: &[play(M1411, "1411280 AM_EX_Skill01_Qianghua")],
    cast_position: Grounded,
    cooldown: Some(B1411.time(1411932014)),
    input_priority: 1,
    needs: &[Need::Least(Concerto, 10000.0)],
    holds: &[&S3],
    lacks: &[&INKSPLASH_OF_MIND],
    effect: Effect {
        on_cast: Some(|f| f.chain_as(EBA2.press())),
        at_cast: &[Change {
            takes: &[own(&QUIETUDE_WITHIN)],
            gives: &[own(&STRAW_CAPE), own(&SHEATH_READY)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..ACTION
};
static SUNDERING_STRIKE_CAST: Action = Action {
    label: "Sundering Strike",
    plays: &[play(M1411, "1411300 AM_Burst01")],
    effect: Effect { at_cast: &[Change { gives: &[team(&SUNDERING_STRIKE)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..ACTION
};
static ATTACK_THE_MUST_DEFEND: Action =
    Action { label: "Attack the Must-Defend", plays: &[play(M1411, "1411400 AM_SkillQte")], ..ACTION };
static STRIKE_BEFORE_READY: Action = Action {
    label: "Strike Before Ready",
    input: Input::SwapOut,
    cast: Cast::Outro,
    plays: &[play(M1411, "1411601 AM_EX_SkillQte")],
    effect: Effect { at_cast: &[Change { gives: &[qte(&QIUYUAN_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static SHEATH_FALLEN: Action = Action {
    label: "Sheath Fallen, New Shoots Revealed (S3)",
    input: Input::SwapOut,
    cast: Cast::Outro,
    plays: &[play(M1411, "1411601 AM_EX_SkillQte 0502f6de")],
    input_priority: 1,
    holds: &[&SHEATH_READY],
    effect: Effect { at_cast: &[Change { gives: &[qte(&QIUYUAN_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static INKSPLASH_EXIT: Action = Action {
    label: "Forte - Inksplash of Mind (S6)",
    node: Node::Forte,
    plays: &[play(M1411, "bullet 1411900008").apart()],
    ..ACTION
};

const BLADE: Action =
    Action { subcast: Cast::Echo, node: Node::Forte, input_priority: 2, holds: &[&INKSPLASH_OF_MIND], ..ACTION };
static TO_TEACH: Action = Action {
    label: "Thus Spoke the Blade: To Teach",
    plays: &[play(M1411, "1411110 AM_EX_Attack_Hold_01")],
    cast_position: Grounded,
    input_priority: 1,
    ..BLADE
};
static TO_SAVE: Action = Action {
    label: "Thus Spoke the Blade: To Save",
    input: Input::BasicHold,
    plays: &[play(M1411, "1411120 AM_EX_Attack_Hold_02_2")],
    also: &[Input::Basic],
    after: &[&TO_TEACH],
    ..BLADE
};
static TO_SACRIFICE: Action = Action {
    label: "Thus Spoke the Blade: To Sacrifice",
    input: Input::BasicHold,
    plays: &[play(M1411, "1411130 AM_EX_Attack_Hold_03")],
    also: &[Input::Basic],
    bullets: &[Bullet { at: At::Hit(1), gives: &[(Concerto, 701.0)], ..BULLET }],
    after: &[&TO_SAVE],
    ..BLADE
};
const BLADES: &[&Action] = &[&TO_TEACH, &TO_SAVE, &TO_SACRIFICE];

static FULL_FLASK: Effect =
    Effect { name: "Qiuyuan: Flowing Panacea Ready", rows: rows(&[buff(1411400007), passive(1411000001)]), ..BUFF };
static FLOWING_PANACEA: Effect = Effect { name: "Qiuyuan: Flowing Panacea", ..B1411.buff(1411910002) };
static BAMBOOS_SHADE: Effect = Effect {
    name: "Qiuyuan: Bamboo's Shade",
    rows: rows(&[buff(1411600005), buff(1411931002)]),
    when: Trigger::Active,
    pays: &[Pay {
        when: Trigger::If(|f| f.stacks_on(f.member_of(&QIUYUAN_RESONATOR), &S2) > 0),
        stats: &[B1411.line(1411931002)],
        by: Some(&S2),
        ..PAY
    }],
    ..B1411.buff(1411600005)
};
static QUIETUDE_WITHIN: Effect = Effect {
    name: "Inherent: Quietude Within",
    rows: rows(&[buff(1411800102), buff(1411800100), buff(1411800101)]),
    duration: B1411.lasts(1411800102),
    stats: &[B1411.line(1411800100)],
    when: Trigger::Action(BLADES),
    at_hit: &[Change { when: Trigger::Action(&[&TO_SACRIFICE]), gains: &[(Concerto, 3000.0)], ..CHANGE }],
    lost_on_swap: true,
    ..BUFF
};
static QUIETUDE_COOLDOWN: Effect = Effect { name: "Inherent: Quietude Within Cooldown", ..B1411.buff(1411800103) };
static QUIETUDE_WAIT: Action = Action {
    label: "Quietude Within Wait",
    waits: Some(|f| Wait::game(f.left(f.who, &QUIETUDE_COOLDOWN).due(), Reason::Named("Quietude Within"))),
    ..ACTION
};
static QUIETUDE_WAIT_RESOLVER: Action = Action {
    label: "Quietude Within Wait Resolver",
    resolve: Some(|f, _| f.is_held(&QUIETUDE_COOLDOWN).then_some(&QUIETUDE_WAIT)),
    ..ACTION
};
static SUNDERING_STRIKE: Effect = Effect {
    name: "Qiuyuan: Sundering Strike",
    rows: rows(&[buff(1411500003)]),
    duration: B1411.lasts(1411500003),
    stats: &[(CritDmg, 30.0, ANY)],
    when: Trigger::Active,
    ..BUFF
};
static QIUYUAN_OUTRO: Effect = Effect { name: "Qiuyuan: Outro", ..B1411.buff(2002203411) };

fn soliloquy_after(f: &Fight) -> f64 {
    f.forte(1) + f.press.gives[Forte1]
}
fn fills_soliloquy(f: &Fight) -> bool {
    f.forte(1) < 600.0 && soliloquy_after(f) >= 600.0
}
static INHERENT_1: Effect = Effect {
    name: "Inherent: Quietude Within",
    rows: rows(&[buff(1411000010)]),
    at_cast: &[Change {
        when: Trigger::All(&[
            Trigger::If(fills_soliloquy),
            Trigger::Not(&Trigger::Held(&STRAW_CAPE)),
            Trigger::Not(&Trigger::Held(&QUIETUDE_COOLDOWN)),
        ]),
        gives: &[own(&QUIETUDE_WITHIN), own(&QUIETUDE_COOLDOWN)],
        ..CHANGE
    }],
    ..PIECE
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Drink Away Woes Age-Old",
    rows: rows(&[buff(1411000011), passive(1411000003)]),
    at_cast: &[
        Change {
            when: Trigger::All(&[
                Trigger::Held(&FULL_FLASK),
                Trigger::Action(&[&ATTACK_THE_MUST_DEFEND, &STRAW_CAPE_IN_DRIZZLY_RAIN, &SUNDERING_STRIKE_CAST]),
            ]),
            takes: &[own(&FULL_FLASK)],
            gives: &[own(&FLOWING_PANACEA)],
            ..CHANGE
        },
        Change { when: Trigger::Cast(&[Cast::Echo]), gives: &[own(&FULL_FLASK)], ..CHANGE },
    ],
    ..PIECE
};

static S1: Effect = Effect { name: "Qiuyuan S1: Sword Sheathed, Mind Unclouded", ..B1411.buff(1411930003).worn() };
static S2: Effect = Effect { name: "Qiuyuan S2: O Blade, I, Who Teach No More", ..PIECE };
static S3: Effect = Effect {
    name: "Qiuyuan S3: O Blade, I, Who Save No More",
    rows: rows(&[sequence(3)]),
    stats: &[(AddMv, 50000.0, ANY)],
    when: Trigger::Action(&[&SUNDERING_STRIKE_CAST]),
    ..PIECE
};
static STRAW_CAPE: Effect = Effect {
    name: "Qiuyuan S3: Straw Cape in Drizzly Rain",
    rows: rows(&[buff(1411932003), buff(1411932005), buff(1411932015)]),
    at_hit: &[Change { when: Trigger::Action(&[&TO_SACRIFICE]), gains: &[(Concerto, 3000.0)], ..CHANGE }],
    lost_at_end: Trigger::Action(&[&TO_SACRIFICE]),
    stats: &[(AddMv, 60000.0, ANY)],
    when: Trigger::Any(&[
        Trigger::Bullet(&TO_TEACH, -1),
        Trigger::Bullet(&TO_SAVE, -1),
        Trigger::Bullet(&TO_SACRIFICE, -1),
    ]),
    ..BUFF
};
static SHEATH_READY: Effect = Effect {
    name: "Qiuyuan S3: Sheath Fallen, New Shoots Revealed Ready",
    rows: rows(&[buff(1411932011)]),
    lost_at_cast: Trigger::Action(&[&SHEATH_FALLEN]),
    ..BUFF
};
static S4: Effect = Effect { name: "Qiuyuan S4: O Blade, I, Who Sacrifice No More", ..B1411.buff(1411000004).worn() };
static S5: Effect = Effect { name: "Qiuyuan S5: O Blade, I, Who Await to be Wielded", ..B1411.buff(1411000005).worn() };
static S6: Effect = Effect {
    name: "Qiuyuan S6: Thus I Heard, Thus I Saw, Thus I Spoke",
    rows: rows(&[buff(1411000006), passive(1411000002)]),
    at_cast: &[
        Change {
            when: Trigger::All(&[Trigger::Action(&[&TO_SACRIFICE]), Trigger::Active]),
            plays: &[&INKSPLASH_EXIT],
            ..CHANGE
        },
        Change { when: Trigger::Action(&[&STRAW_CAPE_IN_DRIZZLY_RAIN]), gives: &[own(&THUS_I_SPOKE)], ..CHANGE },
    ],
    ..PIECE
};
static THUS_I_SPOKE: Effect =
    Effect { name: "Qiuyuan S6: Thus I Heard, Thus I Saw, Thus I Spoke", ..B1411.buff(1411930009) };

pub static QIUYUAN_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Qiuyuan",
        at_cast: &[
            Change { when: Trigger::If(|f| soliloquy_after(f) >= 400.0), gives: &[team(&BAMBOOS_SHADE)], ..CHANGE },
            Change { when: Trigger::If(fills_soliloquy), gives: &[own(&INKSPLASH_OF_MIND)], ..CHANGE },
        ],
        ..PIECE
    },
    ..resonator!(1411, "Qiuyuan")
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
            QUIETUDE_WAIT_RESOLVER,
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
        ], rotation![
            ATTACK_THE_MUST_DEFEND,
            FENRICO,
            HERON,
            BELL_BORNE_GEOCHELONE,
            FALLACY,
            EBA3,
            QUIETUDE_WAIT_RESOLVER,
            EBA4,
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
        ], rotation![
            ATTACK_THE_MUST_DEFEND,
            EBA3,
            FENRICO,
            QUIETUDE_WAIT_RESOLVER,
            EBA4,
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
