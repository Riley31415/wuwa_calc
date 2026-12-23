use crate::echoes::jinzhou::{
    BELL_BORNE_GEOCHELONE, BELL_BORNE_GEOCHELONE_MAINSLOT, FALLACY, FALLACY_MAINSLOT, HERON, HERON_MAINSLOT,
    MOONLIT_CLOUDS, REJUVENATING_GLOW,
};
use crate::echoes::lahairoi::{GLOMMOTH, GLOMMOTH_MAINSLOT, QUIET_SNOWFALL};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::septimont::{DREAM_OF_THE_LOST, LAW_OF_HARMONY};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, NO_SET, five, mixed};
use crate::weapons::battlepass::{AUGMENT, RADIANT_DAWN};
use crate::weapons::rectifier::{FREEZE_FRAME, LETHEAN_ELEGY, STRINGMASTER};
use crate::weapons::standard::{BOSON_ASTROLABE, COSMIC_RIPPLES};

const LUCILLA_ACTION: Action = Action { element: GLACIO, scaling: Scaling::Atk, ..ACTION };
const BASIC_ATTACK: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..LUCILLA_ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

const IN_ECHO: Trigger = Trigger::Held(&MODE_ECHO);
const IN_CHAFE: Trigger = Trigger::Held(&MODE_CHAFE);
const LAYS_CHAFE: Change = Change { gives: &[enemy(&CHAFE)], ..CHANGE };
static REMINISCENCE: Gear = Gear { name: "Lucilla: Reminiscence", ..BUFF };

const INTRO: Action = Action {
    cast: Cast::Intro,
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[LAYS_CHAFE], ..BULLET }],
    ..LUCILLA_ACTION
};
static CLIP_IT: Action =
    Action { label: "Clip It", plays: &[play(M1109, "1109601 AM_Skill_QTE")], lacks: &[&REMINISCENCE], ..INTRO };
static HARD_CUT: Action = Action {
    label: "Clip It: Hard Cut",
    plays: &[play(M1109, "1109601 AM_Skill_SpQTE")],
    holds: &[&REMINISCENCE],
    ..INTRO
};
static MONTAGE: Action = Action {
    label: "Montage",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear {
        at_cast: &[
            Change { when: IN_CHAFE, gives: &[team(&MONTAGE_CHAFE)], ..CHANGE },
            Change { when: Trigger::Not(&IN_CHAFE), gives: &[qte(&MONTAGE_ECHO)], ..CHANGE },
        ],
        ..BUFF
    },
    ..LUCILLA_ACTION
};

static BA1: Action = Action {
    label: "Snapshot 1",
    plays: &[play(M1109, "1109001 AM_Attack01")],
    cast_position: GROUNDED,
    lacks: &[&REMINISCENCE],
    input_priority: None,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action =
    Action { cast_position: GROUNDED, lacks: &[&REMINISCENCE], ..on_input(&BA1, Input::SwapIn) };
static BA2: Action = Action {
    label: "Snapshot 2",
    plays: &[play(M1109, "1109002 AM_Attack02")],
    after: &[&BA1, &MA, &COMPENSATE, &SPOTLIGHT],
    ..BASIC_ATTACK
};
static BA3: Action = Action {
    label: "Snapshot 3 - Commendable",
    plays: &[play(M1109, "1109005 AM_Attack03_End2")],
    after: &[&BA2, &DC],
    ..BASIC_ATTACK
};
static MA: Action = Action {
    label: "Snapshot Plunge",
    plays: &[play(M1109, "1109006 AM_AirAttack_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    input_priority: None,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action = Action { cast_position: MIDAIR, ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action {
    label: "Snapshot",
    cast: Cast::DodgeCounter,
    plays: &[play(M1109, "1109501 AM_Attack02_LimitDodge")],
    ..LUCILLA_ACTION
};

static SKILL_COOLDOWN: Cooldown = Cooldown { frames: 60 * 16, ..COOLDOWN };
const RESONANCE_SKILL: Action =
    Action { cast: Cast::Skill, lacks: &[&REMINISCENCE], shared_cooldown: Some(&SKILL_COOLDOWN), ..LUCILLA_ACTION };
static COMPENSATE: Action = Action {
    label: "Compensate",
    plays: &[play(M1109, "1109201 AM_Skill01_Start"), play(M1109, "1109202 AM_Skill01_End1")],
    gear: Gear { on_cast: Some(|f| f.reduce_cooldown(&COMPENSATE, 60 * 8)), ..BUFF },
    ..RESONANCE_SKILL
};
static SPOTLIGHT: Action = Action {
    label: "Spotlight",
    plays: &[play(M1109, "1109201 AM_Skill01_Start"), play(M1109, "1109203 AM_Skill01_End2")],
    input: Some(Input::SkillHold),
    bullets: &[Bullet { at: At::Hit(6), at_hit: &[Change { when: IN_CHAFE, ..LAYS_CHAFE }], ..BULLET }],
    ..RESONANCE_SKILL
};
static CLEAR_AS_DAY: Action = Action {
    label: "Clear As Day",
    cast: Cast::Liberation,
    kind: Some(ECHO),
    plays: &[play(M1109, "1109401 AM_Burst01")],
    needs: &[Need::Least(Bar::Forte1, 150.0)],
    lacks: &[&REMINISCENCE],
    casts: &[(Kind::Forte1, -150.0)],
    gear: Gear {
        at_cast: &[
            Change { gives: &[own(&CLEAR_AS_DAY_BUFF), own(&REMINISCENCE)], ..CHANGE },
            Change { when: IN_CHAFE, gives: &[team(&FILM_ROLL).n(4)], ..CHANGE },
            Change { when: Trigger::Not(&IN_CHAFE), gives: &[team(&ZOOM)], ..CHANGE },
        ],
        at_hit: &[Change { gains: Some(Gain { forte: [150.0, 0.0, 0.0], ..GAIN }), ..CHANGE }],
        ..BUFF
    },
    ..LUCILLA_ACTION
};

const TRACING_FORMS: Action = Action { holds: &[&REMINISCENCE], node: Node::Liberation, ..BASIC_ATTACK };
static UBA1: Action = Action {
    label: "Tracing Forms 1",
    plays: &[play(M1109, "1109101 AM_Attack_Sp01")],
    cast_position: GROUNDED,
    ..TRACING_FORMS
};
static UBA1_SWAP_IN: Action =
    Action { cast_position: GROUNDED, holds: &[&REMINISCENCE], ..on_input(&UBA1, Input::SwapIn) };
static UMA: Action = Action {
    label: "Tracing Forms Plunge",
    plays: &[play(M1109, "1109104 AM_AirAttack_Sp_End midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    ..TRACING_FORMS
};
static UMA_SWAP_IN: Action = Action { cast_position: MIDAIR, holds: &[&REMINISCENCE], ..on_input(&UMA, Input::SwapIn) };
static UBA2: Action = Action {
    label: "Tracing Forms 2",
    plays: &[play(M1109, "1109102 AM_Attack_Sp02")],
    input_priority: Some(2),
    after: &[&UBA1, &UMA],
    ..TRACING_FORMS
};
static UBA3: Action = Action {
    label: "Tracing Forms 3",
    plays: &[play(M1109, "1109103 AM_Attack_Sp03")],
    input_priority: Some(2),
    after: &[&UBA2, &HARD_CUT],
    bullets: &[Bullet {
        at: At::Hit(1),
        on_hit: Some(|f| {
            let photos = (f.forte(1) / 50.0) as usize;
            let oblivions = if f.is_held(&MODE_CHAFE) { &OBLIVION_CHAFE } else { &OBLIVION_ECHO };
            oblivions.iter().take(photos).for_each(|oblivion| f.queue(oblivion));
        }),
        ..BULLET
    }],
    ..TRACING_FORMS
};
static LETTING_IT_GO: Action = Action {
    label: "Letting It Go",
    kind: Some(ECHO),
    plays: &[play(M1109, "1109103 AM_Attack_Sp04").alone()],
    input: Some(Input::Auto),
    input_priority: Some(2),
    after: &[&UBA3],
    bullets: &[Bullet { at: At::Effect(Kind::Concerto), ..BULLET }],
    gear: Gear { at_cast: &[Change { takes: &[own(&REMINISCENCE)], ..CHANGE }], ..BUFF },
    ..TRACING_FORMS
};

const OBLIVION: Action = Action {
    end_skill: Some(0),
    node: Node::Forte,
    bullets: &[Bullet { mv: Some(28548.0), gives: &[(Kind::Offtune, 9600.0)], ..BULLET }],
    casts: &[(Kind::Forte1, -50.0)],
    ..LUCILLA_ACTION
};
const fn oblivion_echo(label: &'static str) -> Action {
    Action {
        label,
        cast: Cast::Basic,
        subcast: Cast::Echo,
        kind: Some(ECHO),
        input: Some(Input::None),
        cast_priority: Some(2),
        ..OBLIVION
    }
}
static OBLIVION_ECHO: [Action; 3] =
    [oblivion_echo("Oblivion 1"), oblivion_echo("Oblivion 2"), oblivion_echo("Oblivion 3")];
const fn oblivion_chafe(label: &'static str) -> Action {
    Action { label, kind: Some(BASIC), gear: Gear { at_hit: &[LAYS_CHAFE], ..BUFF }, ..OBLIVION }
}
static OBLIVION_CHAFE: [Action; 3] = [
    oblivion_chafe("Forte - Oblivion 1 (Chafe)"),
    oblivion_chafe("Forte - Oblivion 2 (Chafe)"),
    oblivion_chafe("Forte - Oblivion 3 (Chafe)"),
];
const OBLIVION_ECHOES: Trigger = Trigger::Action(&[&OBLIVION_ECHO[0], &OBLIVION_ECHO[1], &OBLIVION_ECHO[2]]);
const OBLIVION_CHAFES: Trigger = Trigger::Action(&[&OBLIVION_CHAFE[0], &OBLIVION_CHAFE[1], &OBLIVION_CHAFE[2]]);
const OBLIVIONS: Trigger = Trigger::Any(&[OBLIVION_ECHOES, OBLIVION_CHAFES]);

static MODE_ECHO: Gear = Gear { name: "Resonance Mode - Echo", ..PIECE };
static MODE_CHAFE: Gear = Gear {
    name: "Resonance Mode - Glacio Chafe",
    on_hit: Some(|f| {
        if f.runs_any(&[&CLEAR_AS_DAY, &LETTING_IT_GO]) {
            f.retype(BASIC);
        }
    }),
    ..PIECE
};

static SLOW_MOTION_ECHO: Gear = Gear {
    name: "Inherent: Slow Motion (echo)",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 25.0, ECHO)],
    ..BUFF
};
static SLOW_MOTION_CHAFE: Gear = Gear {
    name: "Inherent: Slow Motion (chafe)",
    duration: Duration::Frames(60 * 30),
    stats: &[(ResReduce, 8.0, GLACIO)],
    ..BUFF
};
const AT_SPOTLIGHT: Trigger = Trigger::Action(&[&SPOTLIGHT]);
static INHERENT_1: Gear = Gear {
    name: "Inherent: Slow Motion",
    at_cast: &[
        Change { when: Trigger::All(&[AT_SPOTLIGHT, IN_ECHO]), gives: &[team(&SLOW_MOTION_ECHO)], ..CHANGE },
        Change { when: Trigger::All(&[AT_SPOTLIGHT, IN_CHAFE]), gives: &[enemy(&SLOW_MOTION_CHAFE)], ..CHANGE },
    ],
    ..PIECE
};
static ZOOM: Gear = Gear {
    name: "Lucilla: Zoom",
    max_stacks: 4,
    duration: Duration::Frames(60 * 30),
    stats: &[(CritDmg, 10.0, ECHO)],
    per_stack: true,
    when: Trigger::Active,
    ..BUFF
};
static FILM_ROLL: Gear = Gear {
    name: "Lucilla: Film Roll",
    max_stacks: 10,
    duration: Duration::Frames(60 * 30),
    on_hit: Some(|f| {
        if f.is_active() && f.active != f.member_of(&LUCILLA_RESONATOR) && f.applied(&CHAFE) > 0 && f.stacks > 0 {
            f.remove_on(f.team(), &FILM_ROLL, 1);
            f.apply_on(f.enemy(), &CHAFE, 2);
        }
    }),
    ..BUFF
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: Remembrance",
    grants: &[
        Change { when: OBLIVION_ECHOES, gives: &[team(&ZOOM)], ..CHANGE },
        Change { when: OBLIVION_CHAFES, gives: &[team(&FILM_ROLL).n(2)], ..CHANGE },
    ],
    ..PIECE
};
static CLEAR_AS_DAY_BUFF: Gear = Gear {
    name: "Lucilla: Clear As Day",
    duration: Duration::Frames(60 * 10),
    pays: &[
        Pay { when: IN_CHAFE, stats: &[(DmgBonus, 30.0, BASIC)], ..PAY },
        Pay { when: Trigger::Not(&IN_CHAFE), stats: &[(DmgBonus, 30.0, ECHO)], ..PAY },
    ],
    ..BUFF
};
static MONTAGE_ECHO: Gear = Gear {
    name: "Lucilla: Outro (echo)",
    duration: Duration::Frames(60 * 14),
    stats: &[(Amp, 50.0, ECHO)],
    lost_on_swap: true,
    ..BUFF
};
static MONTAGE_CHAFE: Gear = Gear {
    name: "Lucilla: Outro (chafe)",
    duration: Duration::Frames(60 * 30),
    stats: &[(Amp, 60.0, GLACIO_CHAFE)],
    ..BUFF
};

static S1: Gear = Gear {
    name: "Lucilla S1: Distant Noon",
    grants: &[Change { when: AT_SPOTLIGHT, gives: &[own(&DISTANT_NOON)], ..CHANGE }],
    ..PIECE
};
static DISTANT_NOON: Gear = Gear {
    name: "Lucilla S1: Distant Noon",
    duration: Duration::Frames(60 * 10),
    stats: &[(CritRate, 20.0, ANY)],
    ..BUFF
};
const AT_LIBERATION: Trigger = Trigger::Action(&[&CLEAR_AS_DAY]);
static S2: Gear = Gear {
    name: "Lucilla S2: Slumbering Moonlight",
    at_cast: &[
        Change { when: Trigger::All(&[AT_LIBERATION, IN_CHAFE]), gives: &[team(&SLUMBERING_CHAFE)], ..CHANGE },
        Change {
            when: Trigger::All(&[AT_LIBERATION, Trigger::Not(&IN_CHAFE)]),
            gives: &[team(&SLUMBERING_ECHO)],
            ..CHANGE
        },
    ],
    ..PIECE
};
static SLUMBERING_CHAFE: Gear =
    Gear { name: "Lucilla S2: Slumbering Moonlight (chafe)", stats: &[(Amp, 80.0, GLACIO_CHAFE)], ..BUFF };
static SLUMBERING_ECHO: Gear =
    Gear { name: "Lucilla S2: Slumbering Moonlight (echo)", stats: &[(DmgBonus, 40.0, ECHO)], ..BUFF };
static S3: Gear = Gear {
    name: "Lucilla S3: Days Fade Unheard",
    stats: &[(MulMv, 100.0, ANY)],
    when: Trigger::Action(&[&LETTING_IT_GO]),
    ..PIECE
};
static S4: Gear = Gear {
    name: "Lucilla S4: The Past Fades Into Silence",
    at_cast: &[Change { when: OBLIVIONS, gives: &[own(&PAST_FADES)], ..CHANGE }],
    ..PIECE
};
static PAST_FADES: Gear = Gear {
    name: "Lucilla S4: The Past Fades Into Silence",
    max_stacks: 3,
    duration: Duration::Frames(60 * 6),
    stats: &[(BonusAtk, 10.0, ANY)],
    per_stack: true,
    ..BUFF
};
static S5: Gear =
    Gear { name: "Lucilla S5: Time is Like a Stream", stats: &[(MulMv, 50.0, ANY)], when: OBLIVIONS, ..PIECE };
static S6: Gear = Gear {
    name: "Lucilla S6: Gazing In the Mist of Time",
    at_cast: &[Change { when: OBLIVIONS, gives: &[own(&REMEMBRANCE)], ..CHANGE }],
    ..PIECE
};
static REMEMBRANCE: Gear = Gear {
    name: "Lucilla S6: Remembrance",
    max_stacks: 3,
    stats: &[(DmgBonus, 200.0, ANY)],
    per_stack: true,
    when: Trigger::Action(&[&LETTING_IT_GO]),
    lost_after: Some(Trigger::Action(&[&LETTING_IT_GO])),
    ..BUFF
};

static TALENTS: Gear =
    Gear { name: "Lucilla: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritRate, 8.0, ANY)], ..PIECE };
pub static LUCILLA_RESONATOR: Resonator = Resonator {
    id: 1109,
    name: "Lucilla",
    element: GLACIO,
    weapon: WeaponType::Rectifier,
    body: Body::FemaleXL,
    stats: &[(BaseHp, 12237.5, ANY), (BaseAtk, 375.0, ANY), (BaseDef, 1197.7756, ANY)],
    gear: Gear { name: "Lucilla", ..PIECE },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_forte: [150.0, 0.0, 0.0],
    actions: &[
        &CLIP_IT,
        &HARD_CUT,
        &MONTAGE,
        &BA1,
        &BA1_SWAP_IN,
        &BA2,
        &BA3,
        &MA,
        &MA_SWAP_IN,
        &DC,
        &COMPENSATE,
        &SPOTLIGHT,
        &CLEAR_AS_DAY,
        &UBA1,
        &UBA1_SWAP_IN,
        &UMA,
        &UMA_SWAP_IN,
        &UBA2,
        &UBA3,
        &LETTING_IT_GO,
    ],
    ..RESONATOR
};

const LUCILLA_LOADOUT: Loadout = Loadout {
    resonator: &LUCILLA_RESONATOR,
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Glacio3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Skill]),
    rotations: |_| {
        vec![rotation![
            CLIP_IT,
            SPOTLIGHT,
            CLEAR_AS_DAY,
            UBA1,
            UBA2,
            UBA3,
            LETTING_IT_GO,
            BELL_BORNE_GEOCHELONE.insta(),
            HERON.insta(),
            FALLACY,
            GLOMMOTH,
            MONTAGE,
            START_LAST,
            BA1,
            SPOTLIGHT,
            SWAP,
            CLIP_IT.in_last_slot(),
            BELL_BORNE_GEOCHELONE.insta(),
            HERON.insta().then(DODGE),
            FALLACY,
            GLOMMOTH,
            CLEAR_AS_DAY,
            UBA1,
            UBA2,
            UBA3,
            LETTING_IT_GO,
            BA1,
            SPOTLIGHT,
            MONTAGE,
        ]]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
pub static LUCILLA: Loadout = Loadout {
    id: 11091,
    weapons: &[
        &FREEZE_FRAME,
        &COSMIC_RIPPLES,
        &BOSON_ASTROLABE,
        &STRINGMASTER,
        &LETHEAN_ELEGY,
        &AUGMENT,
        &RADIANT_DAWN,
    ],
    sets: &[
        mixed(&BELL_BORNE_GEOCHELONE_MAINSLOT, [(&DREAM_OF_THE_LOST, 3), (&MOONLIT_CLOUDS, 2), NO_SET]),
        mixed(&HERON_MAINSLOT, [(&DREAM_OF_THE_LOST, 3), (&MOONLIT_CLOUDS, 2), NO_SET]),
        mixed(&FALLACY_MAINSLOT, [(&DREAM_OF_THE_LOST, 3), (&REJUVENATING_GLOW, 2), NO_SET]),
        mixed(&BELL_BORNE_GEOCHELONE_MAINSLOT, [(&LAW_OF_HARMONY, 3), (&MOONLIT_CLOUDS, 2), NO_SET]),
        mixed(&FALLACY_MAINSLOT, [(&LAW_OF_HARMONY, 3), (&REJUVENATING_GLOW, 2), NO_SET]),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &MOONLIT_CLOUDS),
    ],
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::FlatAtk, Sub::Basic, Sub::Skill, Sub::Liberation])
    },
    mode: Some(&MODE_ECHO),
    ..LUCILLA_LOADOUT
};
pub static LUCILLA_CHAFE: Loadout = Loadout {
    id: 11092,
    weapons: &[&FREEZE_FRAME, &COSMIC_RIPPLES, &BOSON_ASTROLABE, &STRINGMASTER, &AUGMENT, &RADIANT_DAWN],
    sets: &[
        mixed(&GLOMMOTH_MAINSLOT, [(&DREAM_OF_THE_LOST, 3), (&QUIET_SNOWFALL, 2), NO_SET]),
        five(&HERON_MAINSLOT, &MOONLIT_CLOUDS),
        five(&GLOMMOTH_MAINSLOT, &QUIET_SNOWFALL),
    ],
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Basic, Sub::FlatAtk, Sub::Skill, Sub::Liberation])
    },
    mode: Some(&MODE_CHAFE),
    ..LUCILLA_LOADOUT
};
