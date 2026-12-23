use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::mengzhou::{FEATHERED_TRACE, THOUSAND_PUPPET_PAVILION, THOUSAND_PUPPET_PAVILION_MAINSLOT};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::LUMINGLOSS;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::{AZURE_OATH, EMERALD_SENTENCE};

const XUANLING_ACTION: Action =
    Action { element: HAVOC, scaling: Scaling::Atk, renames: &[(Kind::Forte2, None)], ..ACTION };
const GROUNDED: Option<Position> = Some(Position::Grounded);
const MIDAIR: Option<Position> = Some(Position::Midair);

static AZURE_STANCE: Gear = Gear { name: "Xuanling: Azure Sword Stance", ..BUFF };
static FEATHER_STANCE: Gear = Gear { name: "Xuanling: Feather Sword Stance", ..BUFF };
static HARK_THE_WIND: Gear = Gear { name: "Xuanling: Hark the Wind", duration: Duration::Frames(60 * 12), ..BUFF };

const LAST_STAGE_BANE: Bullet = Bullet {
    at: At::Hit(3),
    on_hit: Some(|f| {
        let bane = if f.is_held(&S3) { 2 } else { 1 };
        f.apply_on(f.enemy(), &HAVOC_BANE, bane);
    }),
    ..BULLET
};
const AZURE: Action = Action { holds: &[&AZURE_STANCE], ..XUANLING_ACTION };
const AZURE_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..AZURE };
static BA_A1: Action = Action {
    label: "Azure Sword Stance 1",
    plays: &[play(M1610, "1610001 AM_Attack01_01")],
    cast_position: GROUNDED,
    input_priority: None,
    ..AZURE_BASIC
};
static BA_A1_SWAP_IN: Action =
    Action { cast_position: GROUNDED, holds: &[&AZURE_STANCE], ..on_input(&BA_A1, Input::SwapIn) };
static MA_A: Action = Action {
    label: "Azure Sword Stance Plunge",
    plays: &[play(M1610, "1610031 AM_AirAttack_End01 midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    input_priority: None,
    ..AZURE_BASIC
};
static MA_A_SWAP_IN: Action =
    Action { cast_position: MIDAIR, holds: &[&AZURE_STANCE], ..on_input(&MA_A, Input::SwapIn) };
static BA_A2: Action = Action {
    label: "Azure Sword Stance 2",
    plays: &[play(M1610, "1610002 AM_Attack01_02")],
    after: &[&BA_A1, &MA_A],
    ..AZURE_BASIC
};
static DC_A: Action = Action {
    label: "Azure Sword Stance 2",
    cast: Cast::DodgeCounter,
    plays: &[play(M1610, "1610041 AM_Attack01_02_LimitDodge")],
    ..AZURE
};
static BA_A3: Action = Action {
    label: "Azure Sword Stance 3",
    plays: &[play(M1610, "1610003 AM_Attack01_03")],
    after: &[&BA_A2, &DC_A],
    ..AZURE_BASIC
};
static BA_A4: Action = Action {
    label: "Azure Sword Stance 4",
    plays: &[play(M1610, "1610004 AM_Attack01_04")],
    after: &[&BA_A3],
    bullets: &[LAST_STAGE_BANE],
    ..AZURE_BASIC
};

const FEATHER: Action = Action { holds: &[&FEATHER_STANCE], ..XUANLING_ACTION };
const FEATHER_BASIC: Action = Action { cast: Cast::Basic, input_priority: Some(1), ..FEATHER };
static BA_F1: Action = Action {
    label: "Feather Sword Stance 1",
    plays: &[play(M1610, "1610101 AM_Attack02_01")],
    cast_position: GROUNDED,
    lacks: &[&AZURE_STANCE, &HARK_THE_WIND],
    input_priority: None,
    ..FEATHER_BASIC
};
static BA_F1_SWAP_IN: Action = Action {
    cast_position: GROUNDED,
    holds: &[&FEATHER_STANCE],
    lacks: &[&AZURE_STANCE],
    ..on_input(&BA_F1, Input::SwapIn)
};
static MA_F: Action = Action {
    label: "Feather Sword Stance Plunge",
    plays: &[play(M1610, "1610031 AM_AirAttack_End01 midair")],
    cast_position: MIDAIR,
    lacks: &[&AZURE_STANCE],
    end_position: GROUNDED,
    input_priority: None,
    ..FEATHER_BASIC
};
static MA_F_SWAP_IN: Action = Action {
    cast_position: MIDAIR,
    holds: &[&FEATHER_STANCE],
    lacks: &[&AZURE_STANCE],
    ..on_input(&MA_F, Input::SwapIn)
};
static BA_F2: Action = Action {
    label: "Feather Sword Stance 2",
    plays: &[play(M1610, "1610102 AM_Attack02_02")],
    after: &[&BA_F1, &MA_F],
    ..FEATHER_BASIC
};
static DC_F: Action = Action {
    label: "Feather Sword Stance 2",
    cast: Cast::DodgeCounter,
    plays: &[play(M1610, "1610141 AM_Attack02_02_LimitDodge")],
    ..FEATHER
};
static BA_F3: Action = Action {
    label: "Feather Sword Stance 3",
    plays: &[play(M1610, "1610103 AM_Attack02_03")],
    after: &[&BA_F2, &DC_F],
    ..FEATHER_BASIC
};
static BA_F4: Action = Action {
    label: "Feather Sword Stance 4",
    plays: &[play(M1610, "1610104 AM_Attack02_04")],
    after: &[&BA_F3],
    bullets: &[LAST_STAGE_BANE],
    ..FEATHER_BASIC
};

const TO_AZURE: Change = Change { takes: &[own(&FEATHER_STANCE)], gives: &[own(&AZURE_STANCE)], ..CHANGE };
const TO_FEATHER: Change = Change { takes: &[own(&AZURE_STANCE)], gives: &[own(&FEATHER_STANCE)], ..CHANGE };
static SWITCH_AZURE: Action = Action {
    label: "Sword Stance Switch: Azure",
    cast: Cast::Skill,
    kind: Some(HEAVY),
    plays: &[play(M1610, "1610151 AM_Skill01")],
    after: &[&BA_F1, &BA_F2, &BA_F3, &BA_F4, &DC_F],
    needs: &[Need::Least(Bar::Forte1, 1.0)],
    gear: Gear { at_cast: &[TO_AZURE], ..BUFF },
    ..FEATHER
};
static SWITCH_FEATHER: Action = Action {
    label: "Sword Stance Switch: Feather",
    cast: Cast::Skill,
    kind: Some(HEAVY),
    plays: &[play(M1610, "1610051 AM_Skill02")],
    after: &[&BA_A1, &BA_A2, &BA_A3, &BA_A4, &DC_A],
    needs: &[Need::Least(Bar::Forte1, 1.0)],
    gear: Gear { at_cast: &[TO_FEATHER], ..BUFF },
    ..AZURE
};

const FLOW: Action = Action {
    cast: Cast::Skill,
    kind: Some(HEAVY),
    node: Node::Forte,
    needs: &[Need::Most(Bar::Forte1, 0.0)],
    casts: &[(Kind::Forte2, 1.0)],
    bullets: &[Bullet { at: At::Hit(1), on_hit: Some(|f| f.consume(&HAVOC_BANE, 1)), ..BULLET }],
    ..XUANLING_ACTION
};
const FLOW_GEAR: Gear = Gear {
    at_hit: &[Change {
        when: Trigger::Held(&ONE_WITH_THE_WIND),
        takes: &[own(&ONE_WITH_THE_WIND)],
        gives: &[enemy(&HAVOC_BANE).n(6)],
        ..CHANGE
    }],
    ..BUFF
};
const ECHO_VOICE: Change = Change {
    when: Trigger::Held(&VOICE_UPON_VOICE),
    takes: &[own(&VOICE_UPON_VOICE)],
    plays: &[&SHADOW_OF_XUANLING],
    ..CHANGE
};
static FLOW_AZURE: Action = Action {
    label: "Sword Stance Flow: Azure",
    plays: &[play(M1610, "1610152 AM_Skill01_Sp")],
    holds: &[&FEATHER_STANCE],
    gear: Gear { at_cast: &[TO_AZURE, ECHO_VOICE], ..FLOW_GEAR },
    ..FLOW
};
static FLOW_FEATHER: Action = Action {
    label: "Sword Stance Flow: Feather",
    plays: &[play(M1610, "1610052 AM_Skill02_Sp")],
    holds: &[&AZURE_STANCE],
    gear: Gear { at_cast: &[TO_FEATHER, ECHO_VOICE], ..FLOW_GEAR },
    ..FLOW
};

const FULL_FLOW: &[Need] = &[Need::Least(Bar::Forte2, 2.0)];
const HEAVY_BANE: Bullet = Bullet {
    element: Some(ANY),
    kind: Some(ANY),
    subtype: Some(ANY),
    on_hit: Some(|f| {
        let bane = if f.is_held(&S3) { 3 } else { 2 };
        f.apply_on(f.enemy(), &HAVOC_BANE, bane);
    }),
    ..BULLET
};
static HEAVY_AZURE: Action = Action {
    label: "Azure Sword Stance",
    cast: Cast::Heavy,
    node: Node::Forte,
    plays: &[play(M1610, "1610021 AM_Hold01_Sp")],
    needs: FULL_FLOW,
    casts: &[(Kind::Forte2, -2.0)],
    bullets: &[Bullet { at: At::Frame(50), ..HEAVY_BANE }],
    gear: Gear {
        at_cast: &[Change {
            when: Trigger::Not(&Trigger::Held(&BATED_BREATH_CD)),
            gives: &[own(&BATED_BREATH), own(&BATED_BREATH_CD)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..AZURE
};
static HEAVY_FEATHER: Action = Action {
    label: "Feather Sword Stance",
    cast: Cast::Heavy,
    node: Node::Forte,
    plays: &[play(M1610, "1610121 AM_Hold02_Sp")],
    cast_position: GROUNDED,
    end_position: MIDAIR,
    needs: FULL_FLOW,
    bullets: &[Bullet { at: At::Frame(34), ..HEAVY_BANE }],
    gear: Gear {
        at_cast: &[Change {
            when: Trigger::Not(&Trigger::Held(&STREAMING_STORM_CD)),
            gives: &[own(&STREAMING_STORM), own(&STREAMING_STORM_CD)],
            ..CHANGE
        }],
        ..BUFF
    },
    ..FEATHER
};
static FEATHER_FALL: Action = Action {
    label: "Feather Fall",
    kind: Some(HEAVY),
    node: Node::Forte,
    plays: &[play(M1610, "1610132 AM_AirAttack_Start_Sp"), play(M1610, "1610132 AM_AirAttack_End_Sp midair")],
    cast_position: MIDAIR,
    end_position: GROUNDED,
    needs: FULL_FLOW,
    lacks: &[&AZURE_STANCE],
    casts: &[(Kind::Forte2, -2.0)],
    gear: Gear { at_cast: &[Change { gives: &[own(&HARK_THE_WIND)], ..CHANGE }], ..BUFF },
    ..FEATHER_BASIC
};
static FEATHER_FALL_SWAP_IN: Action = Action {
    cast_position: MIDAIR,
    needs: FULL_FLOW,
    holds: &[&FEATHER_STANCE],
    lacks: &[&AZURE_STANCE],
    ..on_input(&FEATHER_FALL, Input::SwapIn)
};
const HAVOC_IN_BLOOM: Action = Action {
    cast: Cast::Basic,
    kind: Some(HEAVY),
    node: Node::Forte,
    input_priority: Some(1),
    holds: &[&HARK_THE_WIND],
    ..XUANLING_ACTION
};
static HAVOC_IN_BLOOM1: Action = Action {
    label: "Havoc in Bloom 1",
    plays: &[play(M1610, "1610133 AM_Attack02_Sp01")],
    cast_position: GROUNDED,
    lacks: &[&AZURE_STANCE],
    input_priority: None,
    ..HAVOC_IN_BLOOM
};
static HAVOC_IN_BLOOM2: Action = Action {
    label: "Havoc in Bloom 2",
    plays: &[play(M1610, "1610134 AM_Attack02_Sp02")],
    after: &[&HAVOC_IN_BLOOM1],
    ..HAVOC_IN_BLOOM
};
static HAVOC_IN_BLOOM3: Action = Action {
    label: "Havoc in Bloom 3",
    plays: &[play(M1610, "1610135 AM_Attack02_Sp03")],
    after: &[&HAVOC_IN_BLOOM2],
    gear: Gear { at_cast: &[Change { takes: &[own(&HARK_THE_WIND)], ..CHANGE }], ..BUFF },
    ..HAVOC_IN_BLOOM
};

static HUSH_OF_A_THOUSAND_VOICES: Action = Action {
    label: "Hush of a Thousand Voices",
    cast: Cast::Liberation,
    kind: Some(HEAVY),
    plays: &[play(M1610, "1610299 AM_Burst01")],
    casts: &[(Kind::Forte2, 1.0)],
    bullets: &[Bullet {
        at: At::Hit(1),
        on_hit: Some(|f| f.apply_on(f.enemy(), &HAVOC_BANE, f.enemy_max(&HAVOC_BANE))),
        ..BULLET
    }],
    gear: Gear { at_cast: &[Change { gives: &[own(&VOICE_UPON_VOICE)], ..CHANGE }], ..BUFF },
    ..XUANLING_ACTION
};
const SHADOW_HIT: Bullet = Bullet { mv: Some(33798.0), ..BULLET };
static SHADOW_OF_XUANLING: Action = Action {
    label: "Liberation - Shadow of Xuanling",
    kind: Some(HEAVY),
    node: Node::Liberation,
    end_skill: Some(3),
    bullets: &[Bullet { at: At::Frame(3), commit: Some(0), ..SHADOW_HIT }],
    ..XUANLING_ACTION
};
const SHADOW: Action = Action { kind: Some(HEAVY), bullets: &[SHADOW_HIT], ..XUANLING_ACTION };
static SHADOW_UNFALTERING: Action = Action { label: "Liberation - Shadow of Xuanling: Unfaltering (S1)", ..SHADOW };
static SHADOW_STRUNG_NOTES: Action = Action { label: "Liberation - Shadow of Xuanling: Strung Notes (S2)", ..SHADOW };
static SHADOW_WITHERED_WOOD: Action =
    Action { label: "Liberation - Shadow of Xuanling: Still as Withered Wood (S6)", ..SHADOW };

const SKYBOUND_FEATHER: Action = Action {
    cast: Cast::Intro,
    plays: &[play(M1610, "1610201 AM_SkillQte01")],
    casts: &[(Kind::Forte2, 1.0)],
    bullets: &[Bullet { at: At::Hit(1), at_hit: &[Change { gives: &[enemy(&HAVOC_BANE)], ..CHANGE }], ..BULLET }],
    ..XUANLING_ACTION
};
static INTRO_AZURE: Action =
    Action { label: "Skybound Feather (Azure)", lacks: &[&FEATHER_STANCE], ..SKYBOUND_FEATHER };
static INTRO_FEATHER: Action =
    Action { label: "Skybound Feather (Feather)", holds: &[&FEATHER_STANCE], ..SKYBOUND_FEATHER };
static AS_THE_WIND_WILLS: Action = Action {
    label: "As the Wind Wills",
    cast: Cast::Outro,
    kind: Some(OUTRO),
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(30000.0), ..BULLET }],
    gear: Gear { at_cast: &[Change { gives: &[team(&TONAL_SWITCH)], ..CHANGE }], ..BUFF },
    ..XUANLING_ACTION
};
static BREAK: Action = Action { blocks: Blocks { swap: Some(89), ..BLOCKS }, ..tune_break(90, 70, SWORD_BREAK) };

const OATH_ACTIONS: Trigger = Trigger::Action(&[
    &HEAVY_AZURE,
    &HEAVY_FEATHER,
    &FEATHER_FALL,
    &HAVOC_IN_BLOOM1,
    &HAVOC_IN_BLOOM2,
    &HAVOC_IN_BLOOM3,
]);
const FLOWS: Trigger = Trigger::Action(&[&FLOW_AZURE, &FLOW_FEATHER]);

static FEATHERED_OATH: Gear = Gear {
    name: "Xuanling: Feathered Oath",
    max_stacks: 6,
    duration: Duration::Frames(60 * 4),
    stats: &[(CritDmg, 25.0, ANY)],
    per_stack: true,
    when: OATH_ACTIONS,
    ..BUFF
};
static BATED_BREATH_CD: Gear = Gear { duration: Duration::Frames(60 * 25), ..BUFF };
static STREAMING_STORM_CD: Gear = Gear { duration: Duration::Frames(60 * 25), ..BUFF };
static BATED_BREATH: Gear = Gear {
    name: "Xuanling: Bated Breath",
    stats: &[(CritDmg, 160.0, ANY)],
    when: Trigger::Action(&[&HEAVY_AZURE]),
    lost_after: Some(Trigger::Action(&[&HEAVY_AZURE])),
    ..BUFF
};
static STREAMING_STORM: Gear = Gear {
    name: "Xuanling: Streaming Storm",
    duration: Duration::Frames(60 * 15),
    stats: &[(CritDmg, 160.0, ANY)],
    when: Trigger::Action(&[&HEAVY_FEATHER, &FEATHER_FALL, &HAVOC_IN_BLOOM1, &HAVOC_IN_BLOOM2, &HAVOC_IN_BLOOM3]),
    lost_after: Some(Trigger::Action(&[&HAVOC_IN_BLOOM3])),
    ..BUFF
};

static WINDBOUND: Gear = Gear { name: "Xuanling: Windbound", max_stacks: 6, ..BUFF };
static WINDBOUND_ICD: Gear = Gear { duration: Duration::Frames(60), ..BUFF };
static OATH_ICD: Gear = Gear { duration: Duration::Frames(60), ..BUFF };
static ONE_WITH_THE_WIND: Gear = Gear { name: "Xuanling: One with the Wind", ..BUFF };
static VOICE_UPON_VOICE: Gear = Gear { name: "Xuanling: Voice upon Voice", ..BUFF };

static TONAL_SWITCH: Gear = Gear {
    name: "Xuanling: Tonal Switch",
    duration: Duration::Frames(60 * 20),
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
static TONAL_SWITCH_AMP: Gear = Gear {
    name: "Xuanling: Outro",
    duration: Duration::By(|f, _| match f.left(f.team(), &TONAL_SWITCH) {
        0 => 60 * 20,
        left => left,
    }),
    stats: &[(Amp, 20.0, HAVOC)],
    ..BUFF
};

static INHERENT_1: Gear = Gear {
    name: "Inherent: Unbroken Vow",
    apply: Some(|f, row| {
        let bane = f.enemy_stacks(&HAVOC_BANE);
        if bane > 0 {
            row.add(Amp, if bane <= 3 { 10 * bane } else { 30 + 12 * (bane - 3).min(6) } as f64, ANY);
        }
    }),
    ..PIECE
};
static INHERENT_2: Gear = Gear {
    name: "Inherent: One Life, One Blade",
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

static S1: Gear = Gear {
    name: "Xuanling S1: At the Wind's Breath, the Blossoms Wake",
    at_cast: &[Change { when: FLOWS, plays: &[&SHADOW_UNFALTERING], ..CHANGE }],
    ..PIECE
};
static STRUNG_NOTES: Gear = Gear {
    name: "Xuanling S2: Strung Notes",
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Basic]), Trigger::If(|f| f.press.action.node() == Node::Normal)]),
        takes: &[own(&STRUNG_NOTES)],
        plays: &[&SHADOW_STRUNG_NOTES],
        ..CHANGE
    }],
    ..BUFF
};
static S2: Gear = Gear {
    name: "Xuanling S2: River Carries Her Song Away",
    on_start: Some(|f| {
        f.apply(&STRUNG_NOTES, 1);
        f.set_forte(2, 2.0);
    }),
    stats: &[(DmgBonus, 100.0, ANY)],
    when: OATH_ACTIONS,
    ..PIECE
};
static S3: Gear = Gear {
    name: "Xuanling S3: My Grief Follows You into the Clouds",
    on_hit: Some(|f| {
        if f.runs_any(&[&INTRO_AZURE, &INTRO_FEATHER, &FLOW_AZURE, &FLOW_FEATHER]) {
            f.raise_max(&HAVOC_BANE, 3);
        }
    }),
    stats: &[(Amp, 175.0, ANY)],
    when: Trigger::Action(&[&HUSH_OF_A_THOUSAND_VOICES]),
    ..PIECE
};
static A_LETTER_AND_MY_LONGING: Gear = Gear {
    name: "Xuanling S4: Across the Miles, a Letter and My Longing",
    duration: Duration::Frames(60 * 20),
    stats: &[(BonusAtk, 20.0, ANY)],
    ..BUFF
};
static S4: Gear = Gear {
    name: "Xuanling S4: Across the Miles, a Letter and My Longing",
    at_cast: &[Change {
        when: Trigger::Action(&[
            &INTRO_AZURE,
            &INTRO_FEATHER,
            &SWITCH_AZURE,
            &SWITCH_FEATHER,
            &FLOW_AZURE,
            &FLOW_FEATHER,
        ]),
        gives: &[team(&A_LETTER_AND_MY_LONGING)],
        ..CHANGE
    }],
    ..PIECE
};
static S5: Gear = Gear { name: "Xuanling S5: Take Wing. Take Wing.", ..PIECE };
static VOICE_FLUX: Gear = Gear {
    name: "Xuanling S6: Voice Flux",
    duration: Duration::Frames(60 * 30),
    stats: &[(DamageReduce, -40.0, HEAVY)],
    ..BUFF
};
static WITHERED_WOOD: Gear = Gear {
    name: "Xuanling S6: Still as Withered Wood",
    max_stacks: 5,
    duration: Duration::Frames(60 * 30),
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
static WITHERED_WOOD_CD: Gear = Gear { duration: Duration::Frames(60 * 25), ..BUFF };
static WITHERED_WOOD_ICD: Gear = Gear { duration: Duration::Frames(60), ..BUFF };
static S6: Gear = Gear {
    name: "Xuanling S6: Let the Azure Keep Its Light",
    // Not `Inflicts`: Chisa's marker takes the credit for the Bane laid on her hits.
    grants: &[Change { when: Trigger::Applied(&[&HAVOC_BANE]), gives: &[own(&VOICE_FLUX)], ..CHANGE }],
    // At the end, so the Flow that opens it doesn't spend a charge on its own Bane.
    at_end: &[Change {
        when: Trigger::All(&[FLOWS, Trigger::Not(&Trigger::Held(&WITHERED_WOOD_CD))]),
        gives: &[own(&WITHERED_WOOD).n(5), own(&WITHERED_WOOD_CD)],
        ..CHANGE
    }],
    stats: &[(CritRate, 100.0, ANY)],
    when: Trigger::Action(&[&SHADOW_WITHERED_WOOD]),
    ..PIECE
};

static TALENTS: Gear =
    Gear { name: "Xuanling: Talents", stats: &[(BonusAtk, 11.9999997, ANY), (CritRate, 8.0, ANY)], ..PIECE };
pub static XUANLING_RESONATOR: Resonator = Resonator {
    id: 1610,
    name: "Xuanling",
    element: HAVOC,
    weapon: WeaponType::Sword,
    body: Body::FemaleM,
    stats: &[(BaseHp, 11025.0, ANY), (BaseAtk, 425.0, ANY), (BaseDef, 1148.8868, ANY)],
    gear: Gear {
        name: "Xuanling",
        on_start: Some(|f| {
            f.set_forte(1, 10000.0);
            f.apply(&AZURE_STANCE, 1);
        }),
        pays: &[Pay {
            when: Trigger::If(|f| f.press.action.node() == Node::Normal && f.forte(1) > 0.0),
            stats: &[(ER, 20.0, ANY)],
            ..PAY
        }],
        on_cast: Some(|f| {
            if f.press.cast.is_dodge()
                && f.is_held(&HARK_THE_WIND)
                && let Some(last) = f.me().last_press
            {
                f.chain_as(last);
            }
        }),
        every_hit: Some(|f| {
            if !f.is_held(&OATH_ICD) && f.applied(&HAVOC_BANE) > 0 {
                f.apply(&OATH_ICD, 1);
                f.apply(&FEATHERED_OATH, 1);
            }
        }),
        ..PIECE
    },
    talent: &TALENTS,
    inherents: [&INHERENT_1, &INHERENT_2],
    max_energy: 12500.0,
    max_forte: [10000.0, 2.0, 0.0],
    actions: &[
        &BA_A1,
        &BA_A1_SWAP_IN,
        &BA_A2,
        &BA_A3,
        &BA_A4,
        &MA_A,
        &MA_A_SWAP_IN,
        &DC_A,
        &BA_F1,
        &BA_F1_SWAP_IN,
        &BA_F2,
        &BA_F3,
        &BA_F4,
        &MA_F,
        &MA_F_SWAP_IN,
        &DC_F,
        &SWITCH_AZURE,
        &SWITCH_FEATHER,
        &FLOW_AZURE,
        &FLOW_FEATHER,
        &HEAVY_AZURE,
        &HEAVY_FEATHER,
        &FEATHER_FALL,
        &FEATHER_FALL_SWAP_IN,
        &HAVOC_IN_BLOOM1,
        &HAVOC_IN_BLOOM2,
        &HAVOC_IN_BLOOM3,
        &HUSH_OF_A_THOUSAND_VOICES,
        &INTRO_AZURE,
        &INTRO_FEATHER,
        &AS_THE_WIND_WILLS,
        &BREAK,
    ],
    ..RESONATOR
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
            rotation![START, BA_A1.insta(), SWITCH_FEATHER.insta(), SWAP]
        } else {
            rotation![START, BA_A1.insta(), HEAVY_AZURE, BA_A1.insta(), SWITCH_FEATHER.insta(), SWAP]
        };
        let visit = rotation![
            INTRO_FEATHER,
            BA_F1,
            BA_F2,
            BA_F3,
            BA_F4,
            FLOW_AZURE,
            HEAVY_AZURE,
            HUSH_OF_A_THOUSAND_VOICES,
            FLOW_FEATHER,
            THOUSAND_PUPPET_PAVILION,
            HEAVY_FEATHER,
            FEATHER_FALL,
            HAVOC_IN_BLOOM1,
            HAVOC_IN_BLOOM2,
            HAVOC_IN_BLOOM3,
            AS_THE_WIND_WILLS,
        ];
        vec![[start, visit].concat()]
    },
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
