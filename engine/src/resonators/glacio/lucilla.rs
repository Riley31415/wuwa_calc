use crate::buffs::B1109;
use crate::cooldowns::K1109;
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

const BASIC_ATTACK: Action = Action { input_priority: 1, ..ACTION };

const IN_ECHO: Trigger = Trigger::Held(&MODE_ECHO);
const IN_CHAFE: Trigger = Trigger::Held(&MODE_CHAFE);
const LAYS_CHAFE: Change = Change { gives: &[enemy(&CHAFE)], ..CHANGE };
static REMINISCENCE: Effect = Effect {
    name: "Lucilla: Reminiscence",
    rows: rows(&[buff(1109201001)]),
    lost_at_end: Trigger::Action(&[&LETTING_IT_GO]),
    ..BUFF
};

const INTRO: Action = Action { bullets: &[Bullet { at: At::Hit(1), at_hit: &[LAYS_CHAFE], ..BULLET }], ..ACTION };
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
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect {
        at_cast: &[
            Change { when: IN_CHAFE, gives: &[team(&MONTAGE_CHAFE)], ..CHANGE },
            Change { when: Trigger::Not(&IN_CHAFE), gives: &[qte(&MONTAGE_ECHO)], ..CHANGE },
        ],
        ..BUFF
    },
    ..ACTION
};

static BA1: Action = Action {
    label: "Snapshot 1",
    plays: &[play(M1109, "1109001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&REMINISCENCE],
    input_priority: 0,
    ..BASIC_ATTACK
};
static BA1_SWAP_IN: Action =
    Action { cast_position: Grounded, lacks: &[&REMINISCENCE], ..on_input(&BA1, Input::SwapIn) };
static BA2: Action = Action {
    label: "Snapshot 2",
    plays: &[play(M1109, "1109002 AM_Attack02")],
    after: &[&BA1, &MA, &COMPENSATE, &SPOTLIGHT],
    ..BASIC_ATTACK
};
// Let go before the pointer (`DT_Qta` 11090011) the shot goes off on 26; the pointer (11090012) starts there and is in
// its first zone from 0.257s on (`DA_Qta_LimitedHold_Lusela`: 0.12 + 0.38t >= 0.25 - 0.125t).
const LET_GO: i32 = 26;
const FOCUSED: i32 = LET_GO + 16;
static BA3: Action = Action {
    label: "Snapshot 3 - Commendable",
    input: Input::BasicHold,
    plays: &[
        play(M1109, "1109003 AM_Attack03_Start").during(0, FOCUSED),
        play(M1109, "1109005 AM_Attack03_End2").later(FOCUSED),
    ],
    after: &[&BA2, &DC],
    in_window: true,
    ..BASIC_ATTACK
};
static BA3_TAP: Action = Action {
    label: "Snapshot 3",
    plays: &[
        play(M1109, "1109003 AM_Attack03_Start").during(0, LET_GO),
        play(M1109, "1109004 AM_Attack03_End1").later(LET_GO),
    ],
    after: &[&BA2, &DC],
    in_window: true,
    ..BASIC_ATTACK
};
static MA: Action = Action {
    label: "Snapshot Plunge",
    plays: &[play(M1109, "1109006 AM_AirAttack_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 0,
    ..BASIC_ATTACK
};
static MA_SWAP_IN: Action = Action { cast_position: Midair, ..on_input(&MA, Input::SwapIn) };
static DC: Action = Action {
    label: "Snapshot",
    plays: &[play(M1109, "1109501 AM_Attack02_LimitDodge")],
    lacks: &[&REMINISCENCE],
    ..ACTION
};

static SKILL_COOLDOWN: Cooldown = K1109.cooldown(1109201);
const RESONANCE_SKILL: Action = Action { lacks: &[&REMINISCENCE], shared_cooldown: Some(&SKILL_COOLDOWN), ..ACTION };
static COMPENSATE: Action = Action {
    label: "Compensate",
    plays: &[play(M1109, "1109201 AM_Skill01_Start"), play(M1109, "1109202 AM_Skill01_End1")],
    effect: Effect { on_cast: Some(|f| f.reduce_cooldown(&COMPENSATE, Time::frames(60 * 8))), ..BUFF },
    cast_position: Grounded,
    ..RESONANCE_SKILL
};
static SPOTLIGHT: Action = Action {
    label: "Spotlight",
    plays: &[play(M1109, "1109201 AM_Skill01_Start"), play(M1109, "1109203 AM_Skill01_End2")],
    input: Input::SkillHold,
    bullets: &[Bullet { at: At::Hit(6), at_hit: &[Change { when: IN_CHAFE, ..LAYS_CHAFE }], ..BULLET }],
    cast_position: Grounded,
    ..RESONANCE_SKILL
};
static CLEAR_AS_DAY: Action = Action {
    label: "Clear As Day",
    plays: &[play(M1109, "1109401 AM_Burst01")],
    needs: &[Need::Least(Forte1, 150.0)],
    lacks: &[&REMINISCENCE],
    casts: &[(Forte1, -150.0)],
    effect: Effect {
        at_cast: &[
            Change { gives: &[own(&CLEAR_AS_DAY_BUFF), own(&REMINISCENCE)], ..CHANGE },
            Change { when: IN_CHAFE, gives: &[team(&FILM_ROLL).n(4)], ..CHANGE },
            Change { when: Trigger::Not(&IN_CHAFE), gives: &[team(&ZOOM)], ..CHANGE },
        ],
        at_hit: &[Change { gains: &[(Forte1, 150.0)], ..CHANGE }],
        ..BUFF
    },
    ..ACTION
};

const TRACING_FORMS: Action = Action { holds: &[&REMINISCENCE], node: Node::Liberation, ..BASIC_ATTACK };
static UBA1: Action = Action {
    label: "Tracing Forms 1",
    plays: &[play(M1109, "1109101 AM_Attack_Sp01")],
    cast_position: Grounded,
    input_priority: 2,
    ..TRACING_FORMS
};
static UBA1_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&REMINISCENCE], ..on_input(&UBA1, Input::SwapIn) };
static UMA: Action = Action {
    label: "Tracing Forms Plunge",
    plays: &[play(M1109, "1109104 AM_AirAttack_Sp_End midair")],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 2,
    ..TRACING_FORMS
};
static UMA_SWAP_IN: Action = Action { cast_position: Midair, holds: &[&REMINISCENCE], ..on_input(&UMA, Input::SwapIn) };
static UBA2: Action = Action {
    label: "Tracing Forms 2",
    plays: &[play(M1109, "1109102 AM_Attack_Sp02")],
    input_priority: 3,
    after: &[&UBA1, &UMA],
    ..TRACING_FORMS
};
static UDC: Action = Action {
    label: "Tracing Forms",
    plays: &[play(M1109, "1109502 AM_Attack_Sp02_LimitDodge")],
    holds: &[&REMINISCENCE],
    node: Node::Liberation,
    ..ACTION
};
static UBA3: Action = Action {
    label: "Tracing Forms 3",
    plays: &[play(M1109, "1109103 AM_Attack_Sp03")],
    input_priority: 3,
    after: &[&UBA2, &UDC, &HARD_CUT],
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
    plays: &[play(M1109, "1109103 AM_Attack_Sp04").alone()],
    input: Input::Auto,
    input_priority: 2,
    after: &[&UBA3],
    bullets: &[Bullet { at: At::Effect(Concerto), ..BULLET }],
    ..TRACING_FORMS
};

const OBLIVION: Action = Action {
    end_skill: Some(0),
    node: Node::Forte,
    plays: &[play(M1109, "damage 1109010022").apart()],
    casts: &[(Forte1, -50.0)],
    ..ACTION
};
const fn oblivion_echo(label: &'static str) -> Action {
    Action {
        label,
        cast: Cast::Basic,
        subcast: Cast::Echo,
        kind: ECHO,
        input: Input::None,
        cast_priority: 2,
        ..OBLIVION
    }
}
static OBLIVION_ECHO: [Action; 3] =
    [oblivion_echo("Oblivion 1"), oblivion_echo("Oblivion 2"), oblivion_echo("Oblivion 3")];
const fn oblivion_chafe(label: &'static str) -> Action {
    Action { label, kind: BASIC, effect: Effect { at_hit: &[LAYS_CHAFE], ..BUFF }, ..OBLIVION }
}
static OBLIVION_CHAFE: [Action; 3] = [
    oblivion_chafe("Forte - Oblivion 1 (Chafe)"),
    oblivion_chafe("Forte - Oblivion 2 (Chafe)"),
    oblivion_chafe("Forte - Oblivion 3 (Chafe)"),
];
const OBLIVION_ECHOES: Trigger = Trigger::Action(&[&OBLIVION_ECHO[0], &OBLIVION_ECHO[1], &OBLIVION_ECHO[2]]);
const OBLIVION_CHAFES: Trigger = Trigger::Action(&[&OBLIVION_CHAFE[0], &OBLIVION_CHAFE[1], &OBLIVION_CHAFE[2]]);
const OBLIVIONS: Trigger = Trigger::Any(&[OBLIVION_ECHOES, OBLIVION_CHAFES]);

static MODE_ECHO: Effect = Effect { name: "Resonance Mode - Echo", rows: rows(&[buff(1109201006)]), ..PIECE };
static MODE_CHAFE: Effect = Effect {
    name: "Resonance Mode - Glacio Chafe",
    rows: rows(&[buff(1109201007)]),
    retypes: Some((Trigger::Action(&[&CLEAR_AS_DAY, &LETTING_IT_GO]), BASIC)),
    ..PIECE
};

static SLOW_MOTION_ECHO: Effect = Effect { name: "Inherent: Slow Motion (echo)", ..B1109.buff(1109501011) };
static SLOW_MOTION_CHAFE: Effect = Effect {
    name: "Inherent: Slow Motion (chafe)",
    rows: rows(&[buff(1109502009), buff(1109502010)]),
    duration: B1109.lasts(1109502010),
    ..B1109.buff(1109502009)
};
const AT_SPOTLIGHT: Trigger = Trigger::Action(&[&SPOTLIGHT]);
static INHERENT_1: Effect = Effect {
    name: "Inherent: Slow Motion",
    rows: rows(&[buff(1109502008)]),
    at_cast: &[
        Change { when: Trigger::All(&[AT_SPOTLIGHT, IN_ECHO]), gives: &[team(&SLOW_MOTION_ECHO)], ..CHANGE },
        Change { when: Trigger::All(&[AT_SPOTLIGHT, IN_CHAFE]), gives: &[enemy(&SLOW_MOTION_CHAFE)], ..CHANGE },
    ],
    ..PIECE
};
static ZOOM: Effect = Effect {
    name: "Lucilla: Zoom",
    rows: rows(&[buff(1109501014), buff(1109501015)]),
    max_stacks: 4,
    duration: B1109.lasts(1109501014),
    stats: &[B1109.line(1109501007)],
    per_stack: true,
    when: Trigger::Active,
    ..BUFF
};
static FILM_ROLL: Effect = Effect {
    name: "Lucilla: Film Roll",
    rows: rows(&[buff(1109502026), buff(1109502032), passive(1109502028)]),
    max_stacks: 10,
    duration: B1109.lasts(1109502026),
    on_hit: Some(|f| {
        if f.is_active() && f.active != f.member_of(&LUCILLA_RESONATOR) && f.applied(&CHAFE) > 0 && f.stacks > 0 {
            f.remove_on(f.team(), &FILM_ROLL, 1);
            f.apply_on(f.enemy(), &CHAFE, 2);
        }
    }),
    ..BUFF
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: Remembrance",
    rows: rows(&[buff(1109501013), buff(1109501016), buff(1109502025), buff(1109502031)]),
    at_cast: &[
        Change { when: OBLIVION_ECHOES, gives: &[team(&ZOOM)], ..CHANGE },
        Change { when: OBLIVION_CHAFES, gives: &[team(&FILM_ROLL).n(2)], ..CHANGE },
    ],
    ..PIECE
};
static CLEAR_AS_DAY_BUFF: Effect = Effect {
    name: "Lucilla: Clear As Day",
    rows: rows(&[buff(1109502007), buff(1109501008)]),
    duration: B1109.lasts(1109502007),
    pays: &[
        Pay { when: IN_CHAFE, stats: &[B1109.line(1109502007)], ..PAY },
        Pay { when: Trigger::Not(&IN_CHAFE), stats: &[B1109.line(1109501008)], ..PAY },
    ],
    ..BUFF
};
static MONTAGE_ECHO: Effect = Effect { name: "Lucilla: Outro (echo)", ..B1109.buff(2002204403) };
static MONTAGE_CHAFE: Effect = Effect {
    name: "Lucilla: Outro (chafe)",
    rows: rows(&[buff(2002204404), buff(2002204409)]),
    duration: B1109.lasts(2002204409),
    stats: &[B1109.line(2002204404)],
    ..BUFF
};

static S1: Effect = Effect {
    name: "Lucilla S1: Distant Noon",
    rows: rows(&[buff(1109600101)]),
    at_cast: &[Change { when: AT_SPOTLIGHT, gives: &[own(&DISTANT_NOON)], ..CHANGE }],
    ..PIECE
};
static DISTANT_NOON: Effect = Effect { name: "Lucilla S1: Distant Noon", ..B1109.buff(1109600102) };
const LIBERATED: Trigger = Trigger::Action(&[&CLEAR_AS_DAY, &LETTING_IT_GO]);
static S2: Effect = Effect {
    name: "Lucilla S2: Slumbering Moonlight",
    rows: rows(&[buff(1109600201)]),
    at_cast: &[
        Change { when: Trigger::All(&[LIBERATED, IN_CHAFE]), gives: &[team(&SLUMBERING_CHAFE)], ..CHANGE },
        Change {
            when: Trigger::All(&[LIBERATED, Trigger::Not(&IN_CHAFE)]),
            gives: &[team(&SLUMBERING_ECHO)],
            ..CHANGE
        },
    ],
    ..PIECE
};
static SLUMBERING_CHAFE: Effect = Effect {
    name: "Lucilla S2: Slumbering Moonlight (chafe)",
    rows: rows(&[buff(1109600206), buff(1109600207), buff(1109600210)]),
    duration: B1109.lasts(1109600207),
    stats: &[B1109.line(1109600206)],
    ..BUFF
};
static SLUMBERING_ECHO: Effect = Effect { name: "Lucilla S2: Slumbering Moonlight (echo)", ..B1109.buff(1109600208) };
static S3: Effect = Effect {
    name: "Lucilla S3: Days Fade Unheard",
    rows: rows(&[sequence(3)]),
    stats: &[B1109.line(sequence(3))],
    when: Trigger::Action(&[&LETTING_IT_GO]),
    ..PIECE
};
static S4: Effect = Effect {
    name: "Lucilla S4: The Past Fades Into Silence",
    rows: rows(&[buff(1109600401)]),
    at_cast: &[Change { when: OBLIVIONS, gives: &[own(&PAST_FADES)], ..CHANGE }],
    ..PIECE
};
static PAST_FADES: Effect = Effect { name: "Lucilla S4: The Past Fades Into Silence", ..B1109.buff(1109600403) };
static S5: Effect = Effect {
    name: "Lucilla S5: Time is Like a Stream",
    rows: rows(&[sequence(5)]),
    stats: &[B1109.line(sequence(5))],
    when: OBLIVIONS,
    ..PIECE
};
static S6: Effect = Effect {
    name: "Lucilla S6: Gazing In the Mist of Time",
    rows: rows(&[buff(1109600601)]),
    at_cast: &[Change { when: OBLIVIONS, gives: &[own(&REMEMBRANCE)], ..CHANGE }],
    ..PIECE
};
static REMEMBRANCE: Effect = Effect {
    name: "Lucilla S6: Remembrance",
    when: Trigger::Action(&[&LETTING_IT_GO]),
    lost_at_end: Trigger::Action(&[&LETTING_IT_GO]),
    ..B1109.buff(1109600602)
};

pub static LUCILLA_RESONATOR: Resonator = Resonator { ..resonator!(1109, "Lucilla") };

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
