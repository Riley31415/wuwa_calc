use crate::buffs::B1610;
use crate::cooldowns::P1610;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::{FEATHERED_TRACE, THOUSAND_PUPPET_PAVILION, THOUSAND_PUPPET_PAVILION_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::LUMINGLOSS;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{AZURE_OATH, EMERALD_SENTENCE};

const XUANLING_ACTION: Action = Action { renames: &[(Forte2, Kind::None)], ..ACTION };

static AZURE_STANCE: Effect = Effect { name: "Xuanling: Azure Sword Stance", rows: rows(&[buff(1610005001)]), ..BUFF };
static FEATHER_STANCE: Effect =
    Effect { name: "Xuanling: Feather Sword Stance", rows: rows(&[buff(1610005002)]), ..BUFF };
static HARK_THE_WIND: Effect = Effect {
    name: "Xuanling: Hark the Wind",
    rows: rows(&[buff(1610004020)]),
    duration: B1610.lasts(1610004020),
    lost_at_cast: Trigger::Action(&[&HAVOC_IN_BLOOM3]),
    lost_with_it: &[&BLOOM_NEXT[0], &BLOOM_NEXT[1]],
    ..BUFF
};
// Which Havoc in Bloom comes next, 2 or 3.
static BLOOM_NEXT: [Effect; 2] =
    [Effect { rows: rows(&[buff(1610001011)]), ..BUFF }, Effect { rows: rows(&[buff(1610001011)]), ..BUFF }];
// The last Basic's stage of either stance, which a stance switch hands to the other's.
static STRING_STAGE: Effect = Effect { rows: rows(&[buff(1610001001)]), max_stacks: 4, ..BUFF };
// The stage handed over is no Basic to switch out of.
static SWITCHED: Effect =
    Effect { rows: rows(&[tag(670610243), tag(689632629)]), lost_at_cast: Trigger::Not(&SWITCHES), ..BUFF };
const SWITCHES: Trigger = Trigger::Action(&[
    &SWORD_STANCE_SWITCH_AZURE,
    &SWORD_STANCE_SWITCH_FEATHER,
    &SWORD_STANCE_FLOW_AZURE,
    &SWORD_STANCE_FLOW_FEATHER,
]);
fn count_string(f: &mut Fight) {
    let azure = [&BA1, &BA2, &BA3, &BA4];
    let feather = [&FEATHER_SWORD_STANCE1, &FEATHER_SWORD_STANCE2, &FEATHER_SWORD_STANCE3, &FEATHER_SWORD_STANCE4];
    let counted = (0..4).find(|&n| f.runs_any(&[azure[n], feather[n]]));
    if let Some(n) = counted.or_else(|| f.runs_any(&[&DC, &FEATHER_SWORD_STANCE_DC]).then_some(1)) {
        f.revoke(&STRING_STAGE);
        f.apply(&STRING_STAGE, n as i32 + 1);
        return;
    }
    let stance = if f.runs_any(&[&SWORD_STANCE_SWITCH_AZURE, &SWORD_STANCE_FLOW_AZURE]) {
        azure
    } else if f.runs_any(&[&SWORD_STANCE_SWITCH_FEATHER, &SWORD_STANCE_FLOW_FEATHER]) {
        feather
    } else {
        return;
    };
    f.apply(&SWITCHED, 1);
    if let stage @ 1..=3 = f.stacks_of(&STRING_STAGE) {
        f.chain_as(stance[stage as usize - 1].press());
    }
}

const LAST_STAGE_BANE: Bullet = Bullet {
    at: At::Hit(3),
    on_hit: Some(|f| {
        let bane = if f.is_held(&S3) { 2 } else { 1 };
        f.apply_on(f.enemy(), &HAVOC_BANE, bane);
    }),
    ..BULLET
};
const AZURE: Action = Action { holds: &[&AZURE_STANCE], ..XUANLING_ACTION };
const AZURE_BASIC: Action = Action { input_priority: 1, ..AZURE };
static BA1: Action = Action {
    plays: &[play(M1610, "1610001 AM_Attack01_01")],
    cast_position: Grounded,
    input_priority: 0,
    ..AZURE_BASIC
};
static BA1_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&AZURE_STANCE], ..on_input(&BA1, Input::SwapIn) };
static PLUNGE: Action = Action {
    plays: &[play(M1610, "1610031 AM_AirAttack_End01 midair")],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 0,
    ..AZURE_BASIC
};
static PLUNGE_SWAP_IN: Action =
    Action { cast_position: Midair, holds: &[&AZURE_STANCE], ..on_input(&PLUNGE, Input::SwapIn) };
static BA2: Action = Action { plays: &[play(M1610, "1610002 AM_Attack01_02")], after: &[&BA1, &PLUNGE], ..AZURE_BASIC };
static DC: Action = Action { plays: &[play(M1610, "1610041 AM_Attack01_02_LimitDodge")], ..AZURE };
static BA3: Action = Action { plays: &[play(M1610, "1610003 AM_Attack01_03")], after: &[&BA2, &DC], ..AZURE_BASIC };
static BA4: Action = Action {
    plays: &[play(M1610, "1610004 AM_Attack01_04")],
    after: &[&BA3],
    bullets: &[LAST_STAGE_BANE],
    ..AZURE_BASIC
};

const FEATHER: Action = Action { holds: &[&FEATHER_STANCE], ..XUANLING_ACTION };
const FEATHER_BASIC: Action = Action { input_priority: 1, ..FEATHER };
static FEATHER_SWORD_STANCE1: Action = Action {
    plays: &[play(M1610, "1610101 AM_Attack02_01")],
    cast_position: Grounded,
    lacks: &[&AZURE_STANCE, &HARK_THE_WIND],
    input_priority: 0,
    ..FEATHER_BASIC
};
static FEATHER_SWORD_STANCE1_SWAP_IN: Action = Action {
    cast_position: Grounded,
    holds: &[&FEATHER_STANCE],
    lacks: &[&AZURE_STANCE],
    ..on_input(&FEATHER_SWORD_STANCE1, Input::SwapIn)
};
static FEATHER_SWORD_STANCE_PLUNGE: Action = Action {
    plays: &[play(M1610, "1610131 AM_AirAttack_End02 midair")],
    cast_position: Midair,
    lacks: &[&AZURE_STANCE],
    end_position: Grounded,
    input_priority: 0,
    ..FEATHER_BASIC
};
static FEATHER_SWORD_STANCE_PLUNGE_SWAP_IN: Action = Action {
    cast_position: Midair,
    holds: &[&FEATHER_STANCE],
    lacks: &[&AZURE_STANCE],
    ..on_input(&FEATHER_SWORD_STANCE_PLUNGE, Input::SwapIn)
};
static FEATHER_SWORD_STANCE2: Action = Action {
    plays: &[play(M1610, "1610102 AM_Attack02_02")],
    after: &[&FEATHER_SWORD_STANCE1, &FEATHER_SWORD_STANCE_PLUNGE],
    ..FEATHER_BASIC
};
static FEATHER_SWORD_STANCE_DC: Action =
    Action { plays: &[play(M1610, "1610141 AM_Attack02_02_LimitDodge")], lacks: &[&HARK_THE_WIND], ..FEATHER };
static FEATHER_SWORD_STANCE3: Action = Action {
    plays: &[play(M1610, "1610103 AM_Attack02_03")],
    after: &[&FEATHER_SWORD_STANCE2, &FEATHER_SWORD_STANCE_DC],
    ..FEATHER_BASIC
};
static FEATHER_SWORD_STANCE4: Action = Action {
    plays: &[play(M1610, "1610104 AM_Attack02_04")],
    after: &[&FEATHER_SWORD_STANCE3],
    bullets: &[LAST_STAGE_BANE],
    ..FEATHER_BASIC
};

const TO_AZURE: Change = Change { takes: &[own(&FEATHER_STANCE)], gives: &[own(&AZURE_STANCE)], ..CHANGE };
const TO_FEATHER: Change = Change { takes: &[own(&AZURE_STANCE)], gives: &[own(&FEATHER_STANCE)], ..CHANGE };
static SWORD_STANCE_SWITCH_AZURE: Action = Action {
    plays: &[play(M1610, "1610151 AM_Skill01")],
    after: &[
        &FEATHER_SWORD_STANCE1,
        &FEATHER_SWORD_STANCE2,
        &FEATHER_SWORD_STANCE3,
        &FEATHER_SWORD_STANCE4,
        &FEATHER_SWORD_STANCE_DC,
    ],
    lacks: &[&SWITCHED],
    needs: &[Need::Least(Forte1, 1.0)],
    effect: Effect { at_cast: &[TO_AZURE], ..BUFF },
    ..FEATHER
};
static SWORD_STANCE_SWITCH_FEATHER: Action = Action {
    plays: &[play(M1610, "1610051 AM_Skill02")],
    after: &[&BA1, &BA2, &BA3, &BA4, &DC],
    lacks: &[&SWITCHED],
    needs: &[Need::Least(Forte1, 1.0)],
    effect: Effect { at_cast: &[TO_FEATHER], ..BUFF },
    ..AZURE
};

const FLOW: Action = Action {
    node: Node::Forte,
    needs: &[Need::Most(Forte1, 0.0)],
    casts: &[(Forte2, 1.0)],
    bullets: &[
        Bullet {
            at: At::Frame(3),
            commit: Some(0),
            element: NONE,
            kind: NONE,
            subtype: NONE,
            at_hit: &[Change {
                when: Trigger::Held(&ONE_WITH_THE_WIND),
                takes: &[own(&ONE_WITH_THE_WIND)],
                gives: &[enemy(&HAVOC_BANE).n(6)],
                ..CHANGE
            }],
            ..BULLET
        },
        Bullet { at: At::Hit(1), on_hit: Some(|f| f.consume(&HAVOC_BANE, 1)), ..BULLET },
    ],
    ..XUANLING_ACTION
};
static SWORD_STANCE_FLOW_AZURE: Action = Action {
    plays: &[play(M1610, "1610152 AM_Skill01_Sp")],
    holds: &[&FEATHER_STANCE],
    effect: Effect { at_cast: &[TO_AZURE], ..BUFF },
    cast_position: Grounded,
    ..FLOW
};
static SWORD_STANCE_FLOW_FEATHER: Action = Action {
    plays: &[play(M1610, "1610052 AM_Skill02_Sp")],
    holds: &[&AZURE_STANCE],
    effect: Effect { at_cast: &[TO_FEATHER], ..BUFF },
    cast_position: Grounded,
    ..FLOW
};

const FULL_FLOW: &[Need] = &[Need::Least(Forte2, 2.0)];
const HEAVY_BANE: Bullet = Bullet {
    element: NONE,
    kind: NONE,
    subtype: NONE,
    on_hit: Some(|f| {
        let bane = if f.is_held(&S3) { 3 } else { 2 };
        f.apply_on(f.enemy(), &HAVOC_BANE, bane);
    }),
    ..BULLET
};
static HA: Action = Action {
    node: Node::Forte,
    plays: &[play(M1610, "1610021 AM_Hold01_Sp")],
    cast_position: Grounded,
    needs: FULL_FLOW,
    casts: &[(Forte2, -2.0)],
    bullets: &[Bullet { at: At::Frame(50), ..HEAVY_BANE }],
    effect: Effect {
        at_cast: &[Change {
            when: Trigger::Not(&Trigger::Held(&BATED_BREATH_CD)),
            gives: &[own(&BATED_BREATH), own(&BATED_BREATH_CD)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..AZURE
};
static FEATHER_RISE: Effect = Effect {
    rows: rows(&[tag(-1811380249)]),
    duration: Duration::Frames(67),
    lost_at_cast: Trigger::If(|f| f.press.cast.is_dodge() || f.casting(Cast::TuneBreak)),
    ..BUFF
};
static FEATHER_SWORD_STANCE_HA: Action = Action {
    node: Node::Forte,
    plays: &[play(M1610, "1610121 AM_Hold02_Sp")],
    lacks: &[&HARK_THE_WIND],
    cast_position: Grounded,
    end_position: Midair,
    needs: FULL_FLOW,
    bullets: &[Bullet { at: At::Frame(34), ..HEAVY_BANE }],
    effect: Effect {
        at_cast: &[Change {
            when: Trigger::Not(&Trigger::Held(&STREAMING_STORM_CD)),
            gives: &[own(&STREAMING_STORM), own(&STREAMING_STORM_CD)],
            ..CHANGE
        }],
        on_cast: Some(|f| f.apply(&FEATHER_RISE, 1)),
        ..BUFF
    },
    ..FEATHER
};
static FEATHER_FALL: Action = Action {
    node: Node::Forte,
    plays: &[play(M1610, "1610132 AM_AirAttack_Start_Sp"), play(M1610, "1610132 AM_AirAttack_End_Sp midair")],
    cast_position: Midair,
    end_position: Grounded,
    needs: FULL_FLOW,
    lacks: &[&AZURE_STANCE, &FEATHER_RISE, &HARK_THE_WIND],
    casts: &[(Forte2, -2.0)],
    effect: Effect { at_cast: &[Change { takes: BLOOM_COUNT, gives: &[own(&HARK_THE_WIND)], ..CHANGE }], ..BUFF },
    ..FEATHER_BASIC
};
static FEATHER_FALL_SWAP_IN: Action = Action {
    cast_position: Midair,
    needs: FULL_FLOW,
    holds: &[&FEATHER_STANCE],
    lacks: &[&AZURE_STANCE],
    ..on_input(&FEATHER_FALL, Input::SwapIn)
};
const BLOOM_COUNT: &[Stacks] = &[own(&BLOOM_NEXT[0]), own(&BLOOM_NEXT[1])];
const COUNTS_ONE: Effect =
    Effect { at_cast: &[Change { takes: BLOOM_COUNT, gives: &[own(&BLOOM_NEXT[0])], ..CHANGE }], ..BUFF };
const COUNTS_TWO: Effect =
    Effect { at_cast: &[Change { takes: BLOOM_COUNT, gives: &[own(&BLOOM_NEXT[1])], ..CHANGE }], ..BUFF };
const HAVOC_IN_BLOOM: Action =
    Action { node: Node::Forte, input_priority: 2, holds: &[&HARK_THE_WIND], ..XUANLING_ACTION };
static HAVOC_IN_BLOOM1: Action = Action {
    plays: &[play(M1610, "1610133 AM_Attack02_Sp01")],
    cast_position: Grounded,
    lacks: &[&AZURE_STANCE, &BLOOM_NEXT[0], &BLOOM_NEXT[1]],
    input_priority: 2,
    effect: COUNTS_ONE,
    ..HAVOC_IN_BLOOM
};
static HAVOC_IN_BLOOM_DC1: Action = Action {
    plays: &[play(M1610, "1610142 AM_Attack02_Sp01")],
    lacks: &[&BLOOM_NEXT[0], &BLOOM_NEXT[1]],
    form_of: Some(&HAVOC_IN_BLOOM1),
    effect: COUNTS_ONE,
    input_priority: 11,
    ..HAVOC_IN_BLOOM
};
static HAVOC_IN_BLOOM2: Action = Action {
    plays: &[play(M1610, "1610134 AM_Attack02_Sp02")],
    holds: &[&HARK_THE_WIND, &BLOOM_NEXT[0]],
    effect: COUNTS_TWO,
    ..HAVOC_IN_BLOOM
};
static HAVOC_IN_BLOOM_DC2: Action = Action {
    plays: &[play(M1610, "1610143 AM_Attack02_Sp02")],
    holds: &[&HARK_THE_WIND, &BLOOM_NEXT[0]],
    form_of: Some(&HAVOC_IN_BLOOM2),
    effect: COUNTS_TWO,
    input_priority: 11,
    ..HAVOC_IN_BLOOM
};
static HAVOC_IN_BLOOM3: Action = Action {
    plays: &[play(M1610, "1610135 AM_Attack02_Sp03")],
    holds: &[&HARK_THE_WIND, &BLOOM_NEXT[1]],
    ..HAVOC_IN_BLOOM
};
static HAVOC_IN_BLOOM_DC3: Action = Action {
    plays: &[play(M1610, "1610144 AM_Attack02_Sp03")],
    holds: &[&HARK_THE_WIND, &BLOOM_NEXT[1]],
    form_of: Some(&HAVOC_IN_BLOOM3),
    input_priority: 11,
    ..HAVOC_IN_BLOOM
};

static HUSH_OF_A_THOUSAND_VOICES: Action = Action {
    plays: &[play(M1610, "1610299 AM_Burst01")],
    casts: &[(Forte2, 1.0)],
    bullets: &[Bullet {
        at: At::Hit(1),
        on_hit: Some(|f| f.apply_on(f.enemy(), &HAVOC_BANE, f.enemy_max(&HAVOC_BANE))),
        ..BULLET
    }],
    effect: Effect { at_cast: &[Change { gives: &[own(&VOICE_UPON_VOICE)], ..CHANGE }], ..BUFF },
    cast_position: Grounded,
    ..XUANLING_ACTION
};
static SHADOW_OF_XUANLING: Action = Action {
    name: named("Liberation - Shadow of Xuanling"),
    node: Node::Liberation,
    plays: &[play(M1610, "bullet 161040001").apart()],
    end_skill: Some(3),
    ..XUANLING_ACTION
};
static SHADOW_UNFALTERING: Action = Action {
    name: named("Liberation - Shadow of Xuanling: Unfaltering").note("S1"),
    plays: &[play(M1610, "bullet 161040101").apart()],
    ..XUANLING_ACTION
};
static SHADOW_STRUNG_NOTES: Action = Action {
    name: named("Liberation - Shadow of Xuanling: Strung Notes").note("S2"),
    plays: &[play(M1610, "bullet 161040201").apart()],
    ..XUANLING_ACTION
};
static SHADOW_WITHERED_WOOD: Action = Action {
    name: named("Liberation - Shadow of Xuanling: Still as Withered Wood").note("S6"),
    plays: &[play(M1610, "bullet 161040602").apart()],
    ..XUANLING_ACTION
};

const SKYBOUND_FEATHER_DEF: Action = Action {
    plays: &[play(M1610, "1610201 AM_SkillQte01")],
    casts: &[(Forte2, 1.0)],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&HAVOC_BANE)], ..CHANGE }], ..BULLET }],
    ..XUANLING_ACTION
};
static INTRO_AZURE: Action = Action { name: noted("Azure"), lacks: &[&FEATHER_STANCE], ..SKYBOUND_FEATHER_DEF };
static INTRO_FEATHER: Action = Action { name: noted("Feather"), holds: &[&FEATHER_STANCE], ..SKYBOUND_FEATHER_DEF };
static AS_THE_WIND_WILLS: Action = Action {
    name: named("As the Wind Wills"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    plays: &[play(M1610, "bullet 161020401").apart()],
    effect: Effect { at_cast: &[Change { gives: &[team(&TONAL_SWITCH)], ..CHANGE }], ..BUFF },
    ..XUANLING_ACTION
};
static BREAK: Action = tune_break(90, 70, SWORD_BREAK);

const OATH_ACTIONS: Trigger = Trigger::Action(&[
    &HA,
    &FEATHER_SWORD_STANCE_HA,
    &FEATHER_FALL,
    &HAVOC_IN_BLOOM1,
    &HAVOC_IN_BLOOM2,
    &HAVOC_IN_BLOOM3,
]);
const FLOWS: Trigger = Trigger::Action(&[&SWORD_STANCE_FLOW_AZURE, &SWORD_STANCE_FLOW_FEATHER]);

static FEATHERED_OATH: Effect = Effect {
    name: "Xuanling: Feathered Oath",
    when: Trigger::All(&[OATH_ACTIONS, Trigger::Active]),
    ..B1610.buff(1610006082)
};
static BATED_BREATH_CD: Effect = Effect { rows: rows(&[buff(1610006025)]), duration: B1610.lasts(1610006025), ..BUFF };
static STREAMING_STORM_CD: Effect =
    Effect { rows: rows(&[buff(1610006026)]), duration: B1610.lasts(1610006026), ..BUFF };
static BATED_BREATH: Effect = Effect {
    name: "Xuanling: Bated Breath",
    when: Trigger::All(&[Trigger::Action(&[&HA]), Trigger::Active]),
    lost_at_end: Trigger::Action(&[&HA]),
    ..B1610.buff(1610006021)
};
static STREAMING_STORM: Effect = Effect {
    name: "Xuanling: Streaming Storm",
    when: Trigger::All(&[
        Trigger::Action(&[
            &FEATHER_SWORD_STANCE_HA,
            &FEATHER_FALL,
            &HAVOC_IN_BLOOM1,
            &HAVOC_IN_BLOOM2,
            &HAVOC_IN_BLOOM3,
        ]),
        Trigger::Active,
    ]),
    lost_at_end: Trigger::Action(&[&HAVOC_IN_BLOOM3]),
    ..B1610.buff(1610006023)
};

static WINDBOUND: Effect =
    Effect { name: "Xuanling: Windbound", rows: rows(&[buff(1610006102)]), max_stacks: 6, ..BUFF };
static WINDBOUND_ICD: Effect =
    Effect { rows: rows(&[passive(1610006101)]), duration: P1610.cooldown(1610006101), ..BUFF };
static OATH_ICD: Effect = Effect { rows: rows(&[passive(1610006081)]), duration: P1610.cooldown(1610006081), ..BUFF };
static ONE_WITH_THE_WIND: Effect =
    Effect { name: "Xuanling: One with the Wind", rows: rows(&[buff(1610006103)]), ..BUFF };
static VOICE_UPON_VOICE: Effect = Effect {
    name: "Xuanling: Voice upon Voice",
    rows: rows(&[buff(1610006092)]),
    at_cast: &[Change { when: FLOWS, takes: &[own(&VOICE_UPON_VOICE)], plays: &[&SHADOW_OF_XUANLING], ..CHANGE }],
    ..BUFF
};

static TONAL_SWITCH: Effect = Effect {
    name: "Xuanling: Tonal Switch",
    rows: rows(&[buff(2002205003), passive(2002205003)]),
    duration: B1610.lasts(2002205003),
    grants: &[Change {
        when: Trigger::All(&[
            Trigger::Inflicts(&[&HAVOC_BANE]),
            Trigger::If(|f| f.members[f.active].resonator.id != 1610),
        ]),
        gives: &[own(&TONAL_SWITCH_AMP)],
        ..CHANGE
    }],
    ..BUFF
};
static TONAL_SWITCH_AMP: Effect = Effect {
    name: "Xuanling: Outro",
    duration: Duration::By(|f, _| match f.left(f.team(), &TONAL_SWITCH) {
        Time::NONE => Time::frames(60 * 20),
        left => left,
    }),
    ..B1610.buff(2002205004)
};

static INHERENT_1: Effect = Effect {
    name: "Inherent: Unbroken Vow",
    rows: rows(&[
        buff(1610006011),
        buff(1610006012),
        buff(1610006013),
        buff(1610006014),
        buff(1610006015),
        buff(1610006016),
    ]),
    pays: &[
        Pay { when: Trigger::If(|f| f.enemy_stacks(&HAVOC_BANE) == 1), stats: &[B1610.line(1610006011)], ..PAY },
        Pay { when: Trigger::If(|f| f.enemy_stacks(&HAVOC_BANE) == 2), stats: &[B1610.line(1610006012)], ..PAY },
        Pay { when: Trigger::If(|f| f.enemy_stacks(&HAVOC_BANE) == 3), stats: &[B1610.line(1610006013)], ..PAY },
        Pay { when: Trigger::If(|f| f.enemy_stacks(&HAVOC_BANE) == 4), stats: &[B1610.line(1610006014)], ..PAY },
        Pay { when: Trigger::If(|f| f.enemy_stacks(&HAVOC_BANE) == 5), stats: &[B1610.line(1610006015)], ..PAY },
        Pay { when: Trigger::If(|f| f.enemy_stacks(&HAVOC_BANE) >= 6), stats: &[B1610.line(1610006016)], ..PAY },
    ],
    ..PIECE
};
static INHERENT_2: Effect = Effect {
    name: "Inherent: One Life, One Blade",
    rows: rows(&[buff(1610006101), passive(1610006101)]),
    every_hit: Some(|f| {
        if f.is_held(&WINDBOUND_ICD) || f.applied(&HAVOC_BANE) == 0 || f.is_held(&ONE_WITH_THE_WIND) {
            return;
        }
        f.apply(&WINDBOUND_ICD, 1);
        f.apply(&WINDBOUND, 1);
        if f.stacks_of(&WINDBOUND) == 6 {
            f.revoke(&WINDBOUND);
            f.apply(&ONE_WITH_THE_WIND, 1);
        }
    }),
    ..PIECE
};

static S1: Effect = Effect {
    name: "Xuanling S1: At the Wind's Breath, the Blossoms Wake",
    rows: rows(&[buff(1610007107)]),
    at_cast: &[Change { when: FLOWS, plays: &[&SHADOW_UNFALTERING], ..CHANGE }],
    ..PIECE
};
static STRUNG_NOTES: Effect = Effect {
    name: "Xuanling S2: Strung Notes",
    rows: rows(&[buff(1610007205)]),
    at_cast: &[Change {
        when: Trigger::Action(&[
            &BA1,
            &BA2,
            &BA3,
            &BA4,
            &FEATHER_SWORD_STANCE1,
            &FEATHER_SWORD_STANCE2,
            &FEATHER_SWORD_STANCE3,
            &FEATHER_SWORD_STANCE4,
        ]),
        takes: &[own(&STRUNG_NOTES)],
        plays: &[&SHADOW_STRUNG_NOTES],
        ..CHANGE
    }],
    ..BUFF
};
static S2: Effect = Effect {
    name: "Xuanling S2: River Carries Her Song Away",
    on_start: Some(|f| {
        f.apply(&STRUNG_NOTES, 1);
        f.set_forte(2, 2.0);
    }),
    rows: rows(&[buff(1610007206), buff(1610007203)]),
    when: OATH_ACTIONS,
    ..B1610.buff(1610007206).worn()
};
static S3: Effect = Effect {
    name: "Xuanling S3: My Grief Follows You into the Clouds",
    on_hit: Some(|f| {
        if f.runs_any(&[&INTRO_AZURE, &INTRO_FEATHER, &SWORD_STANCE_FLOW_AZURE, &SWORD_STANCE_FLOW_FEATHER]) {
            f.raise_max(&HAVOC_BANE, 3);
        }
    }),
    rows: rows(&[buff(1610007304), buff(1610007302), buff(1610007303), buff(1610007305), buff(1610007301)]),
    when: Trigger::Action(&[&HUSH_OF_A_THOUSAND_VOICES]),
    ..B1610.buff(1610007304).worn()
};
static A_LETTER_AND_MY_LONGING: Effect =
    Effect { name: "Xuanling S4: Across the Miles, a Letter and My Longing", ..B1610.buff(1610007402) };
static S4: Effect = Effect {
    name: "Xuanling S4: Across the Miles, a Letter and My Longing",
    rows: rows(&[buff(1610007401)]),
    at_cast: &[Change {
        when: Trigger::Action(&[
            &INTRO_AZURE,
            &INTRO_FEATHER,
            &SWORD_STANCE_SWITCH_AZURE,
            &SWORD_STANCE_SWITCH_FEATHER,
            &SWORD_STANCE_FLOW_AZURE,
            &SWORD_STANCE_FLOW_FEATHER,
        ]),
        gives: &[team(&A_LETTER_AND_MY_LONGING)],
        ..CHANGE
    }],
    ..PIECE
};
static S5: Effect = Effect { name: "Xuanling S5: Take Wing. Take Wing.", ..PIECE };
static VOICE_FLUX: Effect = Effect {
    name: "Xuanling S6: Voice Flux",
    rows: rows(&[buff(1610007607)]),
    duration: B1610.lasts(1610007607),
    stats: &[B1610.line(1610007607)],
    ..BUFF
};
static WITHERED_WOOD: Effect = Effect {
    name: "Xuanling S6: Still as Withered Wood",
    rows: rows(&[buff(1610007602), passive(1610007602)]),
    max_stacks: 5,
    duration: B1610.lasts(1610007602),
    // Never off its own Shadow: a marker that inflicts on any hit (Chisa's Snare) would chain them.
    every_hit: Some(|f| {
        if !f.is_active()
            || f.is_held(&WITHERED_WOOD_ICD)
            || f.runs(&SHADOW_WITHERED_WOOD)
            || !NEGATIVE_STATUSES.iter().any(|status| f.applied(status) > 0)
            || f.triggered
        {
            return;
        }
        f.apply(&WITHERED_WOOD_ICD, 1);
        f.remove(&WITHERED_WOOD, 1);
        let xuanling = f.member_of(&XUANLING_RESONATOR);
        f.queue_on(xuanling, &SHADOW_WITHERED_WOOD);
    }),
    ..BUFF
};
static WITHERED_WOOD_CD: Effect =
    Effect { rows: rows(&[buff(1610007601)]), duration: B1610.cooldown(1610007601), ..BUFF };
static WITHERED_WOOD_ICD: Effect =
    Effect { rows: rows(&[passive(1610007602)]), duration: P1610.cooldown(1610007602), ..BUFF };
static S6: Effect = Effect {
    name: "Xuanling S6: Let the Azure Keep Its Light",
    rows: rows(&[buff(1610007601), buff(1610007606), buff(1610007608)]),
    // Not `Inflicts`: Chisa's marker takes the credit for the Bane laid on her hits.
    grants: &[Change { when: Trigger::Applied(&[&HAVOC_BANE]), gives: &[own(&VOICE_FLUX)], ..CHANGE }],
    at_cast: &[Change {
        when: Trigger::All(&[FLOWS, Trigger::Not(&Trigger::Held(&WITHERED_WOOD_CD))]),
        gives: &[own(&WITHERED_WOOD).n(5), own(&WITHERED_WOOD_CD)],
        ..CHANGE
    }],
    when: Trigger::Action(&[&SHADOW_WITHERED_WOOD]),
    ..B1610.buff(1610007608).worn()
};

const STANCE_BASICS: Trigger = Trigger::Action(&[
    &BA1,
    &BA2,
    &BA3,
    &BA4,
    &FEATHER_SWORD_STANCE1,
    &FEATHER_SWORD_STANCE2,
    &FEATHER_SWORD_STANCE3,
    &FEATHER_SWORD_STANCE4,
]);
pub static XUANLING_RESONATOR: Resonator = Resonator {
    effect: Effect {
        name: "Xuanling",
        on_start: Some(|f| {
            f.set_forte(1, 10000.0);
            f.apply(&AZURE_STANCE, 1);
        }),
        pays: &[Pay {
            when: Trigger::All(&[STANCE_BASICS, Trigger::If(|f| f.forte(1) > 0.0)]),
            stats: &[B1610.line(1610006031)],
            ..PAY
        }],
        on_cast: Some(count_string),
        every_hit: Some(|f| {
            if !f.is_held(&OATH_ICD) && f.applied(&HAVOC_BANE) > 0 {
                f.apply(&OATH_ICD, 1);
                f.apply(&FEATHERED_OATH, 1);
            }
        }),
        ..PIECE
    },
    max_forte: Some([10000.0, 2.0, 0.0]),
    ..resonator!(1610, "Xuanling")
};

pub static XUANLING: Loadout = Loadout {
    id: 16101,
    resonator: &XUANLING_RESONATOR,
    weapons: &[&AZURE_OATH, &EMERALD_OF_GENESIS, &EMERALD_SENTENCE, &LUMINGLOSS],
    sets: &[five(&THOUSAND_PUPPET_PAVILION_MAINSLOT, &FEATHERED_TRACE)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Havoc3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::Heavy, Sub::AtkPct, Sub::FlatAtk, Sub::Basic]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Heavy, Sub::AtkPct, Sub::FlatAtk, Sub::Basic, Sub::Liberation])
    },
    rotations: |sequence| {
        let start = if sequence < 2 {
            rotation![START, BA1.insta(), SWORD_STANCE_SWITCH_FEATHER.insta(), SWAP]
        } else {
            rotation![START, BA1.insta(), HA, BA1.insta(), SWORD_STANCE_SWITCH_FEATHER.insta(), SWAP]
        };
        let visit = rotation![
            INTRO_FEATHER,
            FEATHER_SWORD_STANCE1,
            FEATHER_SWORD_STANCE2,
            FEATHER_SWORD_STANCE3,
            FEATHER_SWORD_STANCE4,
            SWORD_STANCE_FLOW_AZURE,
            HA,
            HUSH_OF_A_THOUSAND_VOICES,
            SWORD_STANCE_FLOW_FEATHER,
            THOUSAND_PUPPET_PAVILION,
            FEATHER_SWORD_STANCE_HA,
            FEATHER_FALL,
            HAVOC_IN_BLOOM1,
            HAVOC_IN_BLOOM2,
            HAVOC_IN_BLOOM3,
            AS_THE_WIND_WILLS,
        ];
        vec![[start, visit].concat()]
    },
    ..LOADOUT
};
