use crate::buffs::B1610;
use crate::cooldowns::P1610;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::{FEATHERED_TRACE, THOUSAND_PUPPET_PAVILION, THOUSAND_PUPPET_PAVILION_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::resonators::shared::{NOT_CUT, PLAYS_ANOTHER, notify};
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::LUMINGLOSS;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{AZURE_OATH, EMERALD_SENTENCE};

pieces!(1610);

const XUANLING_ACTION: Action = Action { renames: &[(Forte2, Kind::None)], ..ACTION };
presses!(
    1610,
    above(1000): never,
    tag(1914275633): Need::Most(Forte1, 0.0),
    tag(-1949390155): Need::Least(Forte2, 2.0),
    tag(1230663142): own,
    tag(-2142004278): own,
    ..XUANLING_ACTION
);

static AZURE_STANCE: Effect = Effect { name: "Xuanling: Azure Sword Stance", rows: rows(&[buff(1610005001)]), ..BUFF };
static FEATHER_STANCE: Effect =
    Effect { name: "Xuanling: Feather Sword Stance", rows: rows(&[buff(1610005002)]), ..BUFF };
static HARK_THE_WIND: Effect = Effect {
    name: "Xuanling: Hark the Wind",
    rows: rows(&[buff(1610004020)]),
    duration: B1610.lasts(1610004020),
    lost_at_cast: Trigger::Action(&[&HAVOC_IN_BLOOM3]),
    lost_with_it: &[&BLOOMS],
    ..BUFF
};
// The Havocs in Bloom played, which say the next.
static BLOOMS: Effect = Effect { rows: rows(&[buff(1610001011)]), max_stacks: 4, ..BUFF };
// The last Basic's stage of either stance, which a stance switch hands to the other's.
static STRING_STAGE: Effect = Effect { rows: rows(&[buff(1610001001)]), max_stacks: 4, ..BUFF };

fn count_stages(f: &mut Fight) {
    let azure = [&BA1, &BA2, &BA3, &BA4];
    let feather = [&FEATHER_SWORD_STANCE1, &FEATHER_SWORD_STANCE2, &FEATHER_SWORD_STANCE3, &FEATHER_SWORD_STANCE4];
    let counted = (0..4).find(|&n| f.runs_any(&[azure[n], feather[n]]));
    if let Some(n) = counted.or_else(|| f.runs_any(&[&DC, &FEATHER_SWORD_STANCE_DC]).then_some(1)) {
        f.revoke(&STRING_STAGE);
        f.apply(&STRING_STAGE, n as i32 + 1);
    }
    if f.runs_any(&[&HAVOC_IN_BLOOM1, &HAVOC_IN_BLOOM2]) {
        f.apply(&BLOOMS, 1);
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
// A stance switch comes out of the other stance's Basics alone, on the frames their montages hold these.
static TO_FEATHER_OPEN: Effect = Effect {
    rows: rows(&[tag(1230663142)]),
    duration: Duration::By(|f, _| Time::frames(if f.runs(&BA4) { 80 } else { 82 })),
    lost_at_cast: PLAYS_ANOTHER,
    ..BUFF
};
static TO_AZURE_OPEN: Effect = Effect {
    rows: rows(&[tag(-2142004278)]),
    duration: Duration::By(|f, _| {
        let lasts: [(&'static Action, i32); 3] =
            [(&FEATHER_SWORD_STANCE1, 82), (&FEATHER_SWORD_STANCE3, 87), (&FEATHER_SWORD_STANCE4, 84)];
        Time::frames(lasts.iter().find(|(of, _)| f.runs(of)).map_or(142, |of| of.1))
    }),
    lost_at_cast: PLAYS_ANOTHER,
    ..BUFF
};
const OPENS_TO_FEATHER: &[Change] = &[Change { when: NOT_CUT, gives: &[own(&TO_FEATHER_OPEN)], ..CHANGE }];
const fn to_feather(at: i32) -> Bullet {
    Bullet { at_hit: OPENS_TO_FEATHER, ..notify(at) }
}
const OPENS_TO_AZURE: &[Change] = &[Change { when: NOT_CUT, gives: &[own(&TO_AZURE_OPEN)], ..CHANGE }];
const fn to_azure(at: i32) -> Bullet {
    Bullet { at_hit: OPENS_TO_AZURE, ..notify(at) }
}
static BA1: Action = Action { bullets: &[to_feather(17)], ..presses::BA1 };
static BA2: Action = Action { bullets: &[to_feather(41)], ..presses::BA2 };
static BA3: Action = Action { bullets: &[to_feather(40)], ..presses::BA3 };
static BA4: Action = Action { bullets: &[LAST_STAGE_BANE, to_feather(45)], ..presses::BA4 };
static DC: Action = Action { bullets: &[to_feather(41)], ..presses::DC };
static FEATHER_SWORD_STANCE1: Action = Action { bullets: &[to_azure(30)], ..presses::FEATHER_SWORD_STANCE1 };
static FEATHER_SWORD_STANCE2: Action = Action { bullets: &[to_azure(39)], ..presses::FEATHER_SWORD_STANCE2 };
static FEATHER_SWORD_STANCE3: Action = Action { bullets: &[to_azure(30)], ..presses::FEATHER_SWORD_STANCE3 };
static FEATHER_SWORD_STANCE4: Action =
    Action { bullets: &[LAST_STAGE_BANE, to_azure(60)], ..presses::FEATHER_SWORD_STANCE4 };
static FEATHER_SWORD_STANCE_DC: Action = Action { bullets: &[to_azure(39)], ..presses::FEATHER_SWORD_STANCE_DC };

const TO_AZURE: Change = Change { takes: &[own(&FEATHER_STANCE)], gives: &[own(&AZURE_STANCE)], ..CHANGE };
const TO_FEATHER: Change = Change { takes: &[own(&AZURE_STANCE)], gives: &[own(&FEATHER_STANCE)], ..CHANGE };
static SWORD_STANCE_SWITCH_AZURE: Action = Action {
    holds: &[&TO_AZURE_OPEN],
    effect: Effect { at_cast: &[TO_AZURE], ..BUFF },
    ..presses::SWORD_STANCE_SWITCH_AZURE
};
static SWORD_STANCE_SWITCH_FEATHER: Action = Action {
    holds: &[&TO_FEATHER_OPEN],
    effect: Effect { at_cast: &[TO_FEATHER], ..BUFF },
    ..presses::SWORD_STANCE_SWITCH_FEATHER
};

const FLOW: &[Bullet] = &[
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
];
// Out of a Basic the generated ways leave the empty bar to the switch above them, which waits for its tag here.
const BAR_EMPTY: &[Need] = &[Need::Most(Forte1, 0.0)];
static SWORD_STANCE_FLOW_AZURE_OTHERWISE: Action =
    Action { needs: BAR_EMPTY, ..presses::SWORD_STANCE_FLOW_AZURE_OTHERWISE };
static SWORD_STANCE_FLOW_FEATHER_OTHERWISE: Action =
    Action { needs: BAR_EMPTY, ..presses::SWORD_STANCE_FLOW_FEATHER_OTHERWISE };
static SWORD_STANCE_FLOW_AZURE: Action = Action {
    casts: &[(Forte2, 1.0)],
    bullets: FLOW,
    effect: Effect { at_cast: &[TO_AZURE], ..BUFF },
    ..presses::SWORD_STANCE_FLOW_AZURE
};
static SWORD_STANCE_FLOW_FEATHER: Action = Action {
    casts: &[(Forte2, 1.0)],
    bullets: FLOW,
    effect: Effect { at_cast: &[TO_FEATHER], ..BUFF },
    ..presses::SWORD_STANCE_FLOW_FEATHER
};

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
    ..presses::HA
};
static FEATHER_RISE: Effect = Effect {
    rows: rows(&[tag(-1811380249)]),
    duration: Duration::Frames(67),
    lost_at_cast: Trigger::If(|f| f.press.cast.is_dodge() || f.casting(Cast::TuneBreak)),
    ..BUFF
};
static FEATHER_SWORD_STANCE_HA: Action = Action {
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
    ..presses::FEATHER_SWORD_STANCE_HA
};
static FEATHER_FALL: Action = Action {
    casts: &[(Forte2, -2.0)],
    effect: Effect { at_cast: &[Change { takes: &[own(&BLOOMS)], gives: &[own(&HARK_THE_WIND)], ..CHANGE }], ..BUFF },
    ..presses::FEATHER_FALL
};
static HAVOC_IN_BLOOM_DC1: Action = Action { form_of: Some(&HAVOC_IN_BLOOM1), ..presses::HAVOC_IN_BLOOM_DC1 };
static HAVOC_IN_BLOOM_DC2: Action = Action { form_of: Some(&HAVOC_IN_BLOOM2), ..presses::HAVOC_IN_BLOOM_DC2 };
static HAVOC_IN_BLOOM_DC3: Action = Action { form_of: Some(&HAVOC_IN_BLOOM3), ..presses::HAVOC_IN_BLOOM_DC3 };

static HUSH_OF_A_THOUSAND_VOICES: Action = Action {
    casts: &[(Forte2, 1.0)],
    bullets: &[Bullet {
        at: At::Hit(1),
        on_hit: Some(|f| f.apply_on(f.enemy(), &HAVOC_BANE, f.enemy_max(&HAVOC_BANE))),
        ..BULLET
    }],
    effect: Effect { at_cast: &[Change { gives: &[own(&VOICE_UPON_VOICE)], ..CHANGE }], ..BUFF },
    ..presses::HUSH_OF_A_THOUSAND_VOICES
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

static SKYBOUND_FEATHER: Action = Action {
    casts: &[(Forte2, 1.0)],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&HAVOC_BANE)], ..CHANGE }], ..BULLET }],
    ..presses::SKYBOUND_FEATHER
};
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

static FEATHERED_OATH: Effect =
    Effect { name: "Xuanling: Feathered Oath", when: OATH_ACTIONS, ..B1610.buff(1610006082) };
static BATED_BREATH_CD: Effect = Effect { rows: rows(&[buff(1610006025)]), duration: B1610.lasts(1610006025), ..BUFF };
static STREAMING_STORM_CD: Effect =
    Effect { rows: rows(&[buff(1610006026)]), duration: B1610.lasts(1610006026), ..BUFF };
static BATED_BREATH: Effect = Effect {
    name: "Xuanling: Bated Breath",
    when: Trigger::Action(&[&HA]),
    lost_at_end: Trigger::Action(&[&HA]),
    ..B1610.buff(1610006021)
};
static STREAMING_STORM: Effect = Effect {
    name: "Xuanling: Streaming Storm",
    when: Trigger::Action(&[
        &FEATHER_SWORD_STANCE_HA,
        &FEATHER_FALL,
        &HAVOC_IN_BLOOM1,
        &HAVOC_IN_BLOOM2,
        &HAVOC_IN_BLOOM3,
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
        if f.runs_any(&[&SKYBOUND_FEATHER, &SWORD_STANCE_FLOW_AZURE, &SWORD_STANCE_FLOW_FEATHER]) {
            f.raise_max(&HAVOC_BANE, 3);
        }
    }),
    rows: rows(&[buff(1610007304), buff(1610007302), buff(1610007303), buff(1610007305), buff(1610007301)]),
    when: Trigger::Action(&[&HUSH_OF_A_THOUSAND_VOICES]),
    ..B1610.buff(1610007304).worn()
};
static S5: Effect = pieces::S5;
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
    sleeps: B1610.sleeps(1610007602),
    // Never off its own Shadow: a marker that inflicts on any hit (Chisa's Snare) would chain them.
    every_hit: Some(|f| {
        if f.is_held(&WITHERED_WOOD_ICD)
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
        on_cast: Some(count_stages),
        every_hit: Some(|f| {
            if !f.is_held(&OATH_ICD) && f.applied(&HAVOC_BANE) > 0 {
                f.apply(&OATH_ICD, 1);
                f.apply(&FEATHERED_OATH, 1);
            }
        }),
        ..PIECE
    },
    max_forte: Some([10000.0, 2.0, 0.0]),
    by_table: true,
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
            rotation![START, BA1, SWORD_STANCE_SWITCH_FEATHER.insta(), SWAP]
        } else {
            rotation![START, BA1.insta(), HA, BA1, SWORD_STANCE_SWITCH_FEATHER.insta(), SWAP]
        };
        let visit = rotation![
            SKYBOUND_FEATHER,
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
