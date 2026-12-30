use crate::buffs;
use crate::buffs::B1210;
use crate::cooldowns::P1210;
use crate::echoes::lahairoi::{SIGILLUM, SIGILLUM_MAINSLOT, TRAILBLAZING_STAR};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::FEATHER_EDGE;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::EVERBRIGHT_POLESTAR;

const AEMEATH_ACTION: Action = Action { renames: &[(Forte1, Kind::None)], ..ACTION };

static AEMEATH_FORM: Effect = Effect { name: "Aemeath: Aemeath Form", rows: rows(&[buff(1210011002)]), ..BUFF };
static MECH_FORM: Effect = Effect { name: "Aemeath: Mech Form", rows: rows(&[buff(1210011001)]), ..BUFF };
const TO_MECH: Change = Change { takes: &[own(&AEMEATH_FORM)], gives: &[own(&MECH_FORM)], ..CHANGE };
const TO_AEMEATH: Change = Change { takes: &[own(&MECH_FORM)], gives: &[own(&AEMEATH_FORM)], ..CHANGE };
const AEMEATH: Action = Action { holds: &[&AEMEATH_FORM], ..AEMEATH_ACTION };
const MECH: Action = Action { holds: &[&MECH_FORM], ..AEMEATH_ACTION };
const AEMEATH_BASIC: Action = Action { input_priority: 1, ..AEMEATH };
const MECH_BASIC: Action = Action { node: Node::Skill, input_priority: 1, ..MECH };

static SERAPHIC_DUO: Effect = Effect {
    name: "Aemeath: Seraphic Duo",
    rows: rows(&[buff(1210024001), passive(1210024003), buff(1210024009)]),
    duration: B1210.lasts(1210024001),
    lost_at_cast: Trigger::Action(&[&OVERTURE, &ENCORE, &FINALE]),
    ..BUFF
};
const GIVES_DUO: Effect = Effect { at_cast: &[Change { gives: &[own(&SERAPHIC_DUO)], ..CHANGE }], ..BUFF };

const EVENT: Bullet = Bullet { element: NONE, kind: NONE, subtype: NONE, ..BULLET };
fn lays(f: &mut Fight) {
    if f.is_held(&MODE_BURST) {
        f.apply_on(f.enemy(), &BURST, 1);
    } else {
        lay_shifting(f, &RUPTURE_SHIFTING);
    }
}
const fn lay_cooldown(rows: Rows) -> Effect {
    Effect { name: "Aemeath: lay cooldown", rows, duration: P1210.cooldown_of(rows), ..BUFF }
}
static LAY_COOLDOWNS: [(&Action, Effect); 8] = [
    (&BA3, lay_cooldown(rows(&[passive(1210073001), passive(1210073101)]))),
    (&BA4, lay_cooldown(rows(&[passive(1210073002), passive(1210073102)]))),
    (&MECH3, lay_cooldown(rows(&[passive(1210073003), passive(1210073103)]))),
    (&MECH4, lay_cooldown(rows(&[passive(1210073004), passive(1210073104)]))),
    (&ARMAMENT_MERGE, lay_cooldown(rows(&[passive(1210073007), passive(1210073107)]))),
    (&CALL_OF_DAWN, lay_cooldown(rows(&[passive(1210073006), passive(1210073106)]))),
    (&SONGS_ACROSS_THE_UNIVERSE, lay_cooldown(rows(&[passive(1210073005), passive(1210073105)]))),
    (&DEBUT_OF_METEORIC_RADIANCE, lay_cooldown(rows(&[passive(1210073015), passive(1210073115)]))),
];
const LAYS: &[Bullet] = &[Bullet {
    at: At::BehindEach(5),
    on_hit: Some(|f| {
        let own = LAY_COOLDOWNS.iter().find(|(skill, _)| f.runs(skill));
        if let Some((_, cooldown)) = own.filter(|(_, cooldown)| !f.is_held(cooldown)) {
            f.apply(cooldown, 1);
            lays(f);
        }
    }),
    ..EVENT
}];
const LAYS_IN_S3: &[Bullet] = &[Bullet {
    at: At::Hit(1),
    on_hit: Some(|f| {
        if f.is_held(&S3) && f.is_held(&INSTANT_RESPONSE) {
            lays(f);
        }
    }),
    ..BULLET
}];

static BA1: Action = Action {
    plays: &[play(M1210, "12101001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&MECH_FORM, &FINALE_ENDING],
    input_priority: 0,
    ..AEMEATH_BASIC
};
static BA2: Action = Action {
    plays: &[play(M1210, "12101002 AM_Attack02")],
    after: &[&BA1, &AEMEATH_CHARGED_I, &PLUNGE, &CALL_OF_DAWN, &ENCORE],
    ..AEMEATH_BASIC
};
static BA2_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&AEMEATH_FORM], ..on_input(&BA2, Input::SwapIn) };
static BA3: Action = Action {
    plays: &[play(M1210, "12101003 AM_Attack03")],
    bullets: LAYS,
    after: &[&BA2, &AEMEATH_CHARGED_II, &SONGS_ACROSS_THE_UNIVERSE, &TUNE_BREAK],
    ..AEMEATH_BASIC
};
static BA4: Action = Action {
    plays: &[play(M1210, "12101004 AM_Attack04")],
    bullets: LAYS,
    after: &[&BA3, &DC],
    effect: GIVES_DUO,
    ..AEMEATH_BASIC
};
const CHARGED: Action = Action {
    input: Input::BasicHold,
    cast: Cast::Heavy,
    cast_position: Grounded,
    bullets: LAYS_IN_S3,
    ..AEMEATH_ACTION
};
// Let go, a charge goes off once it has run this far; held, as its montage ends. The plays of Charged II start here.
const CHARGE: i32 = 40;
const FULL_CHARGE: i32 = 94;
const FULL_CHARGE_MECH: i32 = 100;
static AEMEATH_CHARGED_I: Action = Action {
    plays: &[
        play(M1210, "12101005 AM_AttackL01").during(0, CHARGE),
        play(M1210, "12101009 AM_AttackL01_End1").later(CHARGE),
    ],
    casts: &[(Stamina, -2000.0)],
    holds: &[&AEMEATH_FORM],
    ..CHARGED
};
static AEMEATH_CHARGED_II: Action = Action {
    plays: &[play(M1210, "12101011 AM_AttackL01_End2")],
    casts: &[(Stamina, -2000.0)],
    input_priority: 1,
    holds: &[&AEMEATH_FORM, &INSTANT_RESPONSE],
    ..CHARGED
};
static AEMEATH_CHARGED_II_FULL_CHARGE: Action = Action {
    name: noted("Full Charge"),
    plays: &[
        play(M1210, "12101005 AM_AttackL01").during(0, FULL_CHARGE),
        play(M1210, "12101011 AM_AttackL01_End2").later(FULL_CHARGE - CHARGE),
    ],
    casts: &[(Stamina, -2000.0)],
    input_priority: -1,
    holds: &[&AEMEATH_FORM],
    form_of: Some(&AEMEATH_CHARGED_II),
    ..CHARGED
};
static PLUNGE: Action = Action {
    plays: &[play(M1210, "12101007 AM_AirAttack_End midair")],
    cast_position: Midair,
    lacks: &[&MECH_FORM],
    end_position: Grounded,
    input_priority: 0,
    also: &[Input::SwapIn],
    ..AEMEATH_BASIC
};
static DC: Action = Action { plays: &[play(M1210, "12101006 AM_LmitDodge_A3_New")], ..AEMEATH };

static MECH1: Action = Action {
    plays: &[play(M1210, "12102001 AM_Attack01_GD")],
    cast_position: Grounded,
    input_priority: 0,
    ..MECH_BASIC
};
static MECH2: Action = Action {
    plays: &[play(M1210, "12102002 AM_Attack02_GD")],
    after: &[&MECH1, &MECH_PLUNGE, &MECH_CHARGED_I, &ARMAMENT_MERGE, &OVERDRIVE, &OVERTURE],
    ..MECH_BASIC
};
static MECH2_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&MECH_FORM], ..on_input(&MECH2, Input::SwapIn) };
static MECH3: Action = Action {
    plays: &[play(M1210, "12102003 AM_Attack03_GD")],
    bullets: LAYS,
    after: &[&MECH2, &MECH_CHARGED_II, &DEBUT_OF_METEORIC_RADIANCE, &TUNE_BREAK],
    ..MECH_BASIC
};
static MECH4: Action = Action {
    plays: &[play(M1210, "12102004 AM_Attack04_GD")],
    bullets: LAYS,
    after: &[&MECH3, &MECH_DC],
    effect: GIVES_DUO,
    ..MECH_BASIC
};
static MECH_CHARGED_I: Action = Action {
    node: Node::Skill,
    plays: &[
        play(M1210, "12102006 AM_AttackL01_GD").during(0, CHARGE),
        play(M1210, "12102007 AM_AttackL01_End_GD_Child").later(CHARGE),
    ],
    holds: &[&MECH_FORM],
    ..CHARGED
};
static MECH_CHARGED_II: Action = Action {
    node: Node::Skill,
    plays: &[play(M1210, "12102009 AM_AttackL01_End_Ex_GD")],
    casts: &[(Stamina, -2000.0)],
    input_priority: 1,
    holds: &[&MECH_FORM, &INSTANT_RESPONSE],
    ..CHARGED
};
static MECH_CHARGED_II_FULL_CHARGE: Action = Action {
    node: Node::Skill,
    name: noted("Full Charge"),
    plays: &[
        play(M1210, "12102006 AM_AttackL01_GD").during(0, FULL_CHARGE_MECH),
        play(M1210, "12102009 AM_AttackL01_End_Ex_GD").later(FULL_CHARGE_MECH - CHARGE),
    ],
    input_priority: -1,
    holds: &[&MECH_FORM],
    form_of: Some(&MECH_CHARGED_II),
    ..CHARGED
};
static MECH_PLUNGE: Action = Action {
    plays: &[play(M1210, "12102008 AM_AirAttack_GD_End")],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 0,
    also: &[Input::SwapIn],
    ..MECH_BASIC
};
static MECH_DC: Action = Action { node: Node::Skill, plays: &[play(M1210, "12102005 AM_LimitDoge_A3_GD_New")], ..MECH };

static FORM_SWITCH_COOLDOWN: Cooldown = Cooldown { time: Time::frames(60), ..COOLDOWN };
// Her skill changes the form and hands over to an attack of the other one, which is what plays.
const FORM_SWITCH: Action = Action {
    input: Input::Skill,
    subcast: Cast::Skill,
    shared_cooldown: Some(&FORM_SWITCH_COOLDOWN),
    ..AEMEATH_ACTION
};
const SWITCH_TO_MECH: Action = Action {
    node: Node::Skill,
    holds: &[&AEMEATH_FORM],
    effect: Effect { at_cast: &[TO_MECH], ..BUFF },
    ..FORM_SWITCH
};
const SWITCH_TO_AEMEATH: Action =
    Action { holds: &[&MECH_FORM], effect: Effect { at_cast: &[TO_AEMEATH], ..BUFF }, ..FORM_SWITCH };
static MECH1_FORM_SWITCH: Action = Action {
    name: named("Mech").stage(1).note("Form Switch"),
    plays: MECH1.plays,
    input_priority: -1,
    cast_position: Grounded,
    form_of: Some(&MECH1),
    ..SWITCH_TO_MECH
};
static MECH_PLUNGE_FORM_SWITCH: Action = Action {
    name: named("Mech Plunge").note("Form Switch"),
    plays: MECH_PLUNGE.plays,
    input_priority: -1,
    cast_position: Midair,
    end_position: Grounded,
    form_of: Some(&MECH_PLUNGE),
    ..SWITCH_TO_MECH
};
static MECH3_FORM_SWITCH: Action = Action {
    name: named("Mech").stage(3).note("Form Switch"),
    plays: MECH3.plays,
    bullets: LAYS,
    after: &[&SONGS_ACROSS_THE_UNIVERSE],
    form_of: Some(&MECH3),
    ..SWITCH_TO_MECH
};
static BA1_FORM_SWITCH: Action = Action {
    name: named("Aemeath").stage(1).note("Form Switch"),
    plays: BA1.plays,
    input_priority: -1,
    cast_position: Grounded,
    form_of: Some(&BA1),
    ..SWITCH_TO_AEMEATH
};
static PLUNGE_FORM_SWITCH: Action = Action {
    name: named("Aemeath Plunge").note("Form Switch"),
    plays: PLUNGE.plays,
    input_priority: -1,
    cast_position: Midair,
    end_position: Grounded,
    form_of: Some(&PLUNGE),
    ..SWITCH_TO_AEMEATH
};
static BA2_FORM_SWITCH: Action = Action {
    name: named("Aemeath").stage(2).note("Form Switch"),
    plays: BA2.plays,
    after: &[&OVERDRIVE],
    form_of: Some(&BA2),
    ..SWITCH_TO_AEMEATH
};
static BA3_FORM_SWITCH: Action = Action {
    name: named("Aemeath").stage(3).note("Form Switch"),
    plays: BA3.plays,
    bullets: LAYS,
    after: &[&DEBUT_OF_METEORIC_RADIANCE],
    form_of: Some(&BA3),
    ..SWITCH_TO_AEMEATH
};

static ARMAMENT_MERGE: Action = Action {
    plays: &[play(M1210, "12101102 AM_Skill02_GD")],
    bullets: LAYS,
    after: &[&BA2, &BA3, &BA4, &AEMEATH_CHARGED_I, &AEMEATH_CHARGED_II, &DC],
    effect: Effect { at_cast: &[TO_MECH], ..BUFF },
    ..AEMEATH
};
static CALL_OF_DAWN: Action = Action {
    plays: &[play(M1210, "12102102 AM_Skill01")],
    bullets: LAYS,
    after: &[&MECH2, &MECH3, &MECH4, &MECH_CHARGED_I, &MECH_CHARGED_II, &MECH_DC],
    effect: Effect { at_cast: &[TO_AEMEATH], ..BUFF },
    ..MECH
};

fn duet_lands(f: &mut Fight) {
    if f.is_held(&S6) {
        f.apply_on(f.enemy(), if f.is_held(&MODE_BURST) { &FUSION_TRAIL } else { &RUPTUROUS_TRAIL }, 10);
    }
}
fn releases_trail(f: &mut Fight) {
    if !f.is_held(&MODE_RUPTURE) {
        return;
    }
    let enemy = f.enemy();
    f.apply_on(enemy, &RELEASED_TRAIL, f.enemy_stacks(&RUPTUROUS_TRAIL));
    if f.stacks_of(&STARDUST_RESONANCE) != 2 {
        f.revoke_on(enemy, &RUPTUROUS_TRAIL);
    }
}
const IN_STARDUST: Trigger = Trigger::Held(&STARDUST_RESONANCE);
const DUET_FLUMES: &[Change] = &[
    Change {
        when: Trigger::All(&[Trigger::Held(&MODE_RUPTURE), Trigger::Not(&IN_STARDUST)]),
        plays: &[&DUET_RUPTURE],
        ..CHANGE
    },
    Change {
        when: Trigger::All(&[Trigger::Held(&MODE_RUPTURE), IN_STARDUST]),
        plays: &[&DUET_RUPTURE_STARDUST],
        ..CHANGE
    },
];
const DUET_DETONATES: &[Change] = &[Change { when: Trigger::Held(&MODE_BURST), plays: &[&DUET_BURST], ..CHANGE }];
const FILLS_RATE: Change = Change {
    when: Trigger::All(&[Trigger::Held(&UNBOUND), Trigger::If(|f| f.forte(3) == 3.0)]),
    gives: &[own(&INSTANT_RESPONSE)],
    ..CHANGE
};
const DUET: Action = Action {
    node: Node::Forte,
    input_priority: 1,
    needs: &[Need::Least(Forte2, 10000.0)],
    casts: &[(Forte2, -10000.0), (Forte3, 1.0)],
    ..AEMEATH_ACTION
};
static OVERTURE: Action = Action {
    plays: &[play(M1210, "12101103 AM_Skill04_GD")],
    bullets: &[
        Bullet { at: At::Frame(160), on_hit: Some(duet_lands), ..EVENT },
        Bullet { at: At::Frame(166), on_hit: Some(releases_trail), at_hit: DUET_FLUMES, ..EVENT },
        Bullet { at: At::Frame(180), at_hit: DUET_DETONATES, ..EVENT },
    ],
    holds: &[&SERAPHIC_DUO, &AEMEATH_FORM],
    effect: Effect { at_cast: &[TO_MECH, FILLS_RATE], ..BUFF },
    ..DUET
};
static ENCORE: Action = Action {
    plays: &[play(M1210, "12102103 AM_Skill03")],
    bullets: &[
        Bullet { at: At::Frame(135), on_hit: Some(duet_lands), ..EVENT },
        Bullet { at: At::Frame(140), on_hit: Some(releases_trail), at_hit: DUET_FLUMES, ..EVENT },
        Bullet { at: At::Frame(145), at_hit: DUET_DETONATES, ..EVENT },
    ],
    holds: &[&SERAPHIC_DUO, &MECH_FORM],
    effect: Effect { at_cast: &[TO_AEMEATH, FILLS_RATE], ..BUFF },
    ..DUET
};
static SERAPHIC_DUET: Action = Action {
    name: named("Seraphic Duet Resolver"),
    input: Input::Skill,
    cast: Cast::Skill,
    resolve: Some(|f, _| Some(if f.is_held(&MECH_FORM) { &ENCORE } else { &OVERTURE })),
    ..ACTION
};
const fn from_launch<const N: usize>(play: Play, picks: [usize; N]) -> [Hit; N] {
    let launch = play.hits[picks[0]].at;
    let mut hits = [play.hits[picks[0]]; N];
    let mut n = 0;
    while n < N {
        hits[n] = play.hits[picks[n]];
        hits[n].at -= launch;
        n += 1;
    }
    hits
}
const ENCORE_RUPTURE: Play = play(M1210, "12102103 AM_Skill03 8b3e624b");
const ENCORE_STARDUST: Play = play(M1210, "12102103 AM_Skill03 ca575438");
const RUPTURE_PLAY: Play = Play { hits: &from_launch(ENCORE_RUPTURE, [8, 12, 14, 17, 20]), ..ENCORE_RUPTURE };
const STARDUST_PLAY: Play =
    Play { hits: &from_launch(ENCORE_STARDUST, [8, 9, 10, 11, 12, 13, 14, 15, 16, 17]), ..ENCORE_STARDUST };
const DUET_RUPTURE_DEF: Action = Action {
    name: named("Forte - Seraphic Duet: Tune Rupture"),
    node: Node::Forte,
    scaling: Scaling::Tune,
    plays: &[RUPTURE_PLAY.apart()],
    ..AEMEATH_ACTION
};
static DUET_RUPTURE: Action = DUET_RUPTURE_DEF;
static DUET_RUPTURE_STARDUST: Action =
    Action { plays: &[STARDUST_PLAY.apart()], form_of: Some(&DUET_RUPTURE), ..DUET_RUPTURE_DEF };
static DUET_BURST: Action = Action {
    name: named("Forte - Seraphic Duet: Fusion Burst"),
    element: FUSION,
    kind: STATUS,
    subtype: FUSION_BURST,
    scaling: Scaling::Dot,
    bullets: &[BULLET],
    ..ACTION
};
static STARBURST: Action = Action {
    name: named("Starburst"),
    input: Input::None,
    cast: Cast::RuptureResponse,
    node: Node::Forte,
    scaling: Scaling::Tune,
    end_skill: Some(0),
    plays: &[play(M1210, "damage 121099004").apart()],
    ..AEMEATH_ACTION
};

static OVERDRIVE: Action = Action {
    plays: &[play(M1210, "12101201 AM_Burst01")],
    lacks: &[&UNBOUND],
    casts: &[(Forte3, 1.0)],
    effect: Effect {
        at_cast: &[
            TO_MECH,
            Change { gives: &[own(&UNBOUND), own(&STARDUST_RESONANCE).n(2)], ..CHANGE },
            Change {
                when: Trigger::If(|f| f.forte(3) + if f.is_held(&STARLUME) { 2.0 } else { 1.0 } >= 4.0),
                gives: &[own(&INSTANT_RESPONSE)],
                ..CHANGE
            },
        ],
        ..BUFF
    },
    ..AEMEATH_ACTION
};
static FINALE: Action = Action {
    input: Input::Liberation,
    plays: &[play(M1210, "12101202 AM_Burst02")],
    also: &[Input::Skill],
    input_priority: 2,
    needs: &[Need::Least(Forte2, 20000.0), Need::Least(Forte3, 4.0)],
    casts: &[(Forte3, -4.0)],
    holds: &[&UNBOUND],
    effect: Effect { at_cast: &[TO_AEMEATH, Change { gives: &[own(&FINALE_ENDING)], ..CHANGE }], ..BUFF },
    ..AEMEATH_ACTION
};
// Her Basic gives nothing in Finale's window: the first comes out at its end, 4 frames behind the time stop.
static FINALE_ENDING: Effect = Effect {
    rows: rows(&[skill(12101202)]),
    duration: Duration::Frames(4),
    lost_at_cast: Trigger::Not(&Trigger::Action(&[&FINALE])),
    ..BUFF
};
static UNBOUND: Effect = Effect {
    name: "Aemeath: Heavenfall Edict - Unbound",
    rows: rows(&[buff(1210022001)]),
    duration: B1210.lasts(1210022001),
    lost_at_end: Trigger::Action(&[&FINALE]),
    lost_with_it: &[&INSTANT_RESPONSE],
    ..BUFF
};
static STARDUST_RESONANCE: Effect = Effect {
    name: "Aemeath: Stardust Resonance",
    rows: rows(&[buff(1210074001), buff(1210074003)]),
    max_stacks: 2,
    duration: B1210.lasts(1210074001),
    pays: &[
        Pay { when: Trigger::Action(&[&DUET_BURST]), stats: &[(MulMv, 200.0, ANY)], ..PAY },
        Pay { when: DUET_BURST_IN_S2, stats: &[(MulMv, 200.0, ANY)], by: Some(&S2), ..PAY },
    ],
    at_end: &[Change {
        when: Trigger::Action(&[&OVERTURE, &ENCORE]),
        takes: &[own(&STARDUST_RESONANCE).n(1)],
        ..CHANGE
    }],
    ..BUFF
};
const SECOND_CHARGES: Trigger = Trigger::Action(&[&AEMEATH_CHARGED_II, &MECH_CHARGED_II]);
static INSTANT_RESPONSE: Effect = Effect {
    name: "Aemeath: Instant Response",
    rows: rows(&[buff(1210021011), buff(1210021024)]),
    at_cast: &[Change {
        when: Trigger::All(&[SECOND_CHARGES, Trigger::Held(&UNBOUND)]),
        gains: &[(Forte2, 20000.0)],
        ..CHANGE
    }],
    lost_at_cast: Trigger::Action(&[&FINALE]),
    lost_at_end: SECOND_CHARGES,
    ..BUFF
};

const GIVES_STARLUME: Effect = Effect { at_cast: &[Change { gives: &[own(&STARLUME)], ..CHANGE }], ..BUFF };
static SONGS_ACROSS_THE_UNIVERSE: Action = Action {
    plays: &[play(M1210, "12101008 AM_SkillQTE_New")],
    bullets: LAYS,
    casts: &[(Concerto, 1000.0)],
    lacks: &[&MECH_FORM],
    effect: GIVES_STARLUME,
    ..AEMEATH_ACTION
};
static DEBUT_OF_METEORIC_RADIANCE: Action = Action {
    plays: &[play(M1210, "12101008 AM_SkillQTE_GD")],
    bullets: LAYS,
    casts: &[(Concerto, 1000.0)],
    effect: GIVES_STARLUME,
    ..MECH
};
static STARLUME: Effect = Effect {
    name: "Aemeath: Starlume Acceleration",
    rows: rows(&[buff(1210021015), buff(1210021016)]),
    duration: B1210.lasts(1210021015),
    at_cast: &[Change { when: Trigger::Action(&[&OVERDRIVE]), gains: &[(Forte3, 1.0)], ..CHANGE }],
    lost_at_end: Trigger::Action(&[&OVERDRIVE]),
    ..BUFF
};
static SILENT_PROTECTION: Action = Action {
    name: named("Silent Protection"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect {
        on_cast: Some(|f| {
            let buff = if f.is_held(&MODE_BURST) { &SILENT_PROTECTION_BURST } else { &SILENT_PROTECTION_RUPTURE };
            let own = f.who;
            for other in (0..f.team()).filter(|&i| i != own) {
                f.revoke_on(other, buff);
                f.apply_on(other, buff, 1);
            }
        }),
        ..BUFF
    },
    ..AEMEATH_ACTION
};
static SILENT_PROTECTION_RAISED: Effect = Effect {
    name: "Aemeath: Outro (inflicted)",
    rows: rows(&[buff(2002204006)]),
    duration: B1210.lasts(2002204006),
    ..BUFF
};
const SILENT_PROTECTION_BUFF: Effect = Effect {
    duration: B1210.lasts(2002204002),
    pays: &[
        Pay { when: Trigger::Not(&Trigger::Held(&SILENT_PROTECTION_RAISED)), stats: &[B1210.line(2002204002)], ..PAY },
        Pay { when: Trigger::Held(&SILENT_PROTECTION_RAISED), stats: &[B1210.line(2002204003)], ..PAY },
    ],
    lost_with_it: &[&SILENT_PROTECTION_RAISED],
    ..BUFF
};
static SILENT_PROTECTION_RUPTURE: Effect = Effect {
    name: "Aemeath: Outro (rupture)",
    rows: rows(&[buff(2002204002), buff(2002204003), buff(2002204005)]),
    grants: &[Change {
        when: Trigger::Inflicts(&[&RUPTURE_SHIFTING]),
        gives: &[own(&SILENT_PROTECTION_RAISED)],
        ..CHANGE
    }],
    ..SILENT_PROTECTION_BUFF
};
static SILENT_PROTECTION_BURST: Effect = Effect {
    name: "Aemeath: Outro (burst)",
    rows: rows(&[buff(2002204002), buff(2002204003), buff(2002204004)]),
    grants: &[Change { when: Trigger::Inflicts(&[&BURST]), gives: &[own(&SILENT_PROTECTION_RAISED)], ..CHANGE }],
    ..SILENT_PROTECTION_BUFF
};

static INHERENT_1: Effect =
    Effect { name: "Inherent: Before All Sounds", when: INSTANT_HEAVY, ..B1210.buff(1210075001).worn() };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Between the Stars",
    rows: rows(&[
        passive(1210075011),
        passive(1210075012),
        passive(1210075013),
        passive(1210075014),
        passive(1210075020),
        passive(1210075111),
    ]),
    every_hit: Some(|f| {
        let (stars, met) = if f.is_held(&MODE_BURST) {
            (&BETWEEN_THE_STARS_BURST, f.applied_by(&BURST, f.active) > 0)
        } else {
            (&BETWEEN_THE_STARS_RUPTURE, f.applied_by(&RUPTURE_SHIFTING, f.active) > 0 || f.is_type(RUPTURE))
        };
        let slot = 1 << f.active;
        if met && f.stacks_of(stars) & slot == 0 {
            f.apply(stars, slot);
        }
    }),
    ..PIECE
};
// The stacks are a bitmask: one bit per team slot that has triggered it.
fn between_the_stars(f: &Fight, row: &mut Payment, full: u32, each: StatLine, finale: StatLine) {
    let slots = f.stacks.count_ones().min(full);
    let paid = |slots: u32| [(each.0, each.1 * slots as f64, each.2)];
    let pays_finale = |row: &mut Payment| {
        if f.runs(&FINALE) {
            row.pay(&[finale], 1.0);
        }
    };
    if f.is_held(&S3) {
        row.credit(&S3, |row| {
            row.pay(&paid(full), 1.0);
            pays_finale(row);
        });
        return;
    }
    row.pay(&paid(slots), 1.0);
    if slots == full {
        pays_finale(row);
    }
}
static BETWEEN_THE_STARS_RUPTURE: Effect = Effect {
    name: "Inherent: Between the Stars (rupture)",
    rows: rows(&[buff(1210075016), buff(1210075017)]),
    shows: Shows::Bits(3),
    max_stacks: 1 + 2 + 4,
    apply: Some(|f, row| between_the_stars(f, row, 3, B1210.line(1210075016), B1210.line(1210075017))),
    ..BUFF
};
static BETWEEN_THE_STARS_BURST: Effect = Effect {
    name: "Inherent: Between the Stars (burst)",
    rows: rows(&[buff(1210075116), buff(1210075117)]),
    shows: Shows::Bits(2),
    max_stacks: 1 + 2 + 4,
    apply: Some(|f, row| between_the_stars(f, row, 2, B1210.line(1210075116), B1210.line(1210075117))),
    ..BUFF
};

static MODE_RUPTURE: Effect = Effect {
    name: "Resonance Mode - Tune Rupture",
    rows: rows(&[passive(1210072051), passive(1210072052)]),
    at_start: &[Change { gives: &[enemy(&TUNE_SHIFTABLE)], ..CHANGE }],
    every_hit: Some(|f| {
        if broke_into(f, &RUPTURE_INTERFERED) {
            f.queue(&STARBURST);
        }
        if f.is_type(RUPTURE) && !f.runs(&DUET_RUPTURE) {
            f.apply_on(f.enemy(), &RUPTUROUS_TRAIL, if f.is_held(&S6) { 20 } else { 10 });
        }
    }),
    ..PIECE
};
static RUPTUROUS_TRAIL: Effect = Effect {
    name: "Aemeath: Rupturous Trail",
    rows: rows(&[buff(1210072001)]),
    max_stacks: 30,
    duration: B1210.lasts(1210072001),
    ..BUFF
};
static RELEASED_TRAIL: Effect = Effect {
    name: "Aemeath: Rupturous Trail (released)",
    rows: rows(&[buff(1210072021)]),
    max_stacks: 60,
    duration: B1210.lasts(1210072021),
    stats: &[(MulMv, 4.0, ANY)],
    per_stack: true,
    when: Trigger::Action(&[&DUET_RUPTURE]),
    ..BUFF
};
static MODE_BURST: Effect = Effect {
    name: "Resonance Mode - Fusion Burst",
    rows: rows(&[buff(1210072004), passive(1210072053)]),
    at_start: &[
        Change { gives: &[own(&BURST_CHECK)], ..CHANGE },
        Change { when: Trigger::Held(&S6), gives: &[team(&S6_CRIT)], ..CHANGE },
    ],
    every_hit: Some(|f| {
        if f.enemy_stacks(&BURST) == 0 {
            f.apply_on(f.enemy(), &BURST, 1);
        }
        let landed = f.applied(&BURST);
        if landed > 0 {
            f.apply_on(f.enemy(), &FUSION_TRAIL, if f.is_held(&S6) { landed * 2 } else { landed });
        }
    }),
    ..PIECE
};
static BURST_CHECK: Effect = Effect {
    rows: rows(&[buff(1210072005)]),
    tick: Some(Tick {
        fire: Fire::Now(|f| {
            if f.enemy_stacks(&BURST) <= 5 {
                return;
            }
            f.queue_on_applier(&BURST, BURST_RUNGS[f.enemy_max(&BURST) as usize - 1]);
            f.revoke_on(f.enemy(), &BURST);
            f.apply_on(f.enemy(), &BURST, 1);
            f.apply_on(f.enemy(), &FUSION_TRAIL, if f.is_held(&S6) { 2 } else { 1 });
        }),
        ..B1210.ticks(1210072005)
    }),
    ..BUFF
};
static FUSION_TRAIL: Effect = Effect {
    name: "Aemeath: Fusion Trail",
    rows: rows(&[buff(1210072002), buff(1210072022), buff(1210072023), buff(1210072024), buff(1210072025)]),
    max_stacks: 30,
    duration: B1210.lasts(1210072002),
    pays: &[
        Pay { when: Trigger::Action(&[&DUET_BURST]), stats: &[(MulMv, 10.0, ANY)], per_stack: true, ..PAY },
        Pay { when: DUET_BURST_IN_S2, stats: &[(MulMv, 5.0, ANY)], per_stack: true, by: Some(&S2) },
    ],
    on_after_hit: Some(|f| {
        if f.runs(&DUET_BURST) && f.stacks_of(&STARDUST_RESONANCE) != 2 {
            f.revoke_on(f.enemy(), &FUSION_TRAIL);
        }
    }),
    ..BUFF
};

static BRILLIANCE: Effect = Effect {
    name: "Aemeath S1: Instant Response - Brilliance",
    rows: rows(&[buff(1210061006)]),
    at_cast: &[Change {
        when: Trigger::All(&[SECOND_CHARGES, Trigger::Not(&Trigger::Held(&UNBOUND))]),
        gains: &[(Forte2, 10000.0)],
        ..CHANGE
    }],
    lost_at_cast: Trigger::Action(&[&FINALE]),
    lost_at_end: SECOND_CHARGES,
    ..BUFF
};
const INSTANT_HEAVY: Trigger = Trigger::All(&[
    Trigger::Any(&[Trigger::Held(&INSTANT_RESPONSE), Trigger::Held(&BRILLIANCE)]),
    Trigger::Cast(&[Cast::Heavy]),
]);
static S1: Effect = Effect {
    name: "Aemeath S1: Gilded Glimmer of the First Dawn",
    rows: rows(&[buff(1210061004), buff(1210061005), buff(1210061007)]),
    at_start: &[Change { gives: &[own(&BRILLIANCE), own(&INSTANT_RESPONSE)], ..CHANGE }],
    stats: &[B1210.line(1210061007)],
    when: INSTANT_HEAVY,
    ..PIECE
};
const DUET_BURST_IN_S2: Trigger = Trigger::All(&[Trigger::Action(&[&DUET_BURST]), Trigger::Held(&S2)]);
static S2: Effect = Effect {
    name: "Aemeath S2: Downy Notes of Snowfluff",
    rows: rows(&[sequence(2), buff(1210062003)]),
    pays: &[
        Pay { when: Trigger::Action(&[&OVERTURE, &ENCORE]), stats: &[B1210.line(sequence(2))], ..PAY },
        Pay { when: Trigger::Action(&[&DUET_RUPTURE]), stats: &[(MulMv, 40.0, ANY)], ..PAY },
        Pay { when: Trigger::Action(&[&DUET_RUPTURE_STARDUST]), stats: &[(MulMv, 30.0, ANY)], ..PAY },
    ],
    ..PIECE
};
static S3: Effect = Effect {
    name: "Aemeath S3: Fervor Sightly Burns Bright as New",
    rows: rows(&[sequence(3)]),
    pays: &[
        Pay { when: Trigger::Action(&[&FINALE]), stats: &[B1210.line(sequence_skill(3, 12101202))], ..PAY },
        Pay { when: Trigger::Action(&[&OVERDRIVE]), stats: &[B1210.line(sequence_skill(3, 12101201))], ..PAY },
    ],
    ..PIECE
};
static S4: Effect = Effect {
    name: "Aemeath S4: Ethereal Waltz on Binary Tides",
    rows: rows(&[buff(1210064002)]),
    at_cast: &[Change {
        when: Trigger::Action(&[
            &SONGS_ACROSS_THE_UNIVERSE,
            &DEBUT_OF_METEORIC_RADIANCE,
            &ARMAMENT_MERGE,
            &CALL_OF_DAWN,
            &OVERTURE,
            &ENCORE,
        ]),
        gives: &[team(&ETHEREAL_WALTZ)],
        ..CHANGE
    }],
    ..PIECE
};
static ETHEREAL_WALTZ: Effect = Effect {
    name: "Aemeath S4: Ethereal Waltz on Binary Tides",
    ..buffs!(B1210, 1210064003, 1210064004, 1210064005, 1210064006, 1210064007, 1210064008)
};
static S5: Effect = Effect { name: "Aemeath S5: Voyage to the Astral Shore", ..PIECE };
// The 140 UniqueAmp1 is a fixed 80%/275% crit averaged out (0.2 + 0.8 x 2.75 = 2.4): Tune Rupture DMG has no subtype to
// scope a crit to.
static S6: Effect = Effect {
    name: "Aemeath S6: A Zephyr-Kissed Journey to You",
    rows: rows(&[buff(1210066002), buff(1210066004), buff(1210066005), buff(1210066008)]),
    every_cast: Some(|f| f.raise_max(if f.is_held(&MODE_BURST) { &FUSION_TRAIL } else { &RUPTUROUS_TRAIL }, 30)),
    stats: &[B1210.line(1210066008)],
    pays: &[Pay { when: Trigger::Action(&[&DUET_RUPTURE, &STARBURST]), stats: &[(UniqueAmp1, 140.0, ANY)], ..PAY }],
    ..PIECE
};
static S6_CRIT: Effect = Effect {
    name: "Aemeath S6: A Zephyr-Kissed Journey to You",
    rows: rows(&[buff(1210066003)]),
    stats: &[(CritRate, 80.0, FUSION_BURST), (CritDmg, 275.0, FUSION_BURST)],
    ..BUFF
};

static AEMEATH_BREAK: Action =
    Action { timestop: Some((0, 89)), lacks: &[&MECH_FORM], ..tune_break(90, 68, SWORD_BREAK) };
static MECH_BREAK: Action = Action {
    holds: &[&MECH_FORM],
    ..tune_break(94, 64, &[break_hit(4, 4, 17334.0), break_hit(48, 48, 22666.0), break_hit(74, 74, 120000.0)])
};
pub static AEMEATH_RESONATOR: Resonator = Resonator {
    forms: &[(&MECH_FORM, Body::FemaleZ2)],
    effect: Effect { name: "Aemeath", at_start: &[Change { gives: &[own(&AEMEATH_FORM)], ..CHANGE }], ..PIECE },
    max_forte: Some([0.0, 20000.0, 4.0]),
    ..resonator!(1210, "Aemeath")
};

fn visit(sequence: usize, after_finale: Vec<Word>) -> Vec<Vec<Word>> {
    let start = if sequence < 1 { vec![] } else { rotation![START, BA1.insta(), AEMEATH_CHARGED_II.insta(), SWAP] };
    let body = rotation![
        SONGS_ACROSS_THE_UNIVERSE,
        SIGILLUM,
        BA3,
        BA4,
        OVERDRIVE,
        MECH2,
        MECH3,
        MECH4,
        SERAPHIC_DUET,
        BA2,
        BA3,
        BA4,
        SERAPHIC_DUET,
        MECH_CHARGED_II,
        FINALE,
    ];
    vec![[start, body, after_finale, rotation![SILENT_PROTECTION]].concat()]
}
const AEMEATH_LOADOUT: Loadout = Loadout {
    resonator: &AEMEATH_RESONATOR,
    weapons: &[&EVERBRIGHT_POLESTAR, &EMERALD_OF_GENESIS, &FEATHER_EDGE],
    sets: &[five(&SIGILLUM_MAINSLOT, &TRAILBLAZING_STAR)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Fusion3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::Liberation, Sub::AtkPct, Sub::FlatAtk, Sub::Basic]),
    ..LOADOUT
};
pub static AEMEATH_RUPTURE: Loadout = Loadout {
    id: 12101,
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Basic, Sub::Skill])
    },
    rotations: |sequence| visit(sequence, rotation![BA1, BA2, BA3.insta()]),
    mode: Some(&MODE_RUPTURE),
    ..AEMEATH_LOADOUT
};
pub static AEMEATH_BURST: Loadout = Loadout {
    id: 12102,
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::Liberation, Sub::AtkPct, Sub::FlatAtk, Sub::Basic, Sub::Skill])
    },
    rotations: |sequence| visit(sequence, vec![]),
    mode: Some(&MODE_BURST),
    ..AEMEATH_LOADOUT
};
