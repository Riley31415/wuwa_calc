use crate::echoes::lahairoi::{SIGILLUM, SIGILLUM_MAINSLOT, TRAILBLAZING_STAR};
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::FEATHER_EDGE;
use crate::weapons::standard::EMERALD_OF_GENESIS;
use crate::weapons::sword::EVERBRIGHT_POLESTAR;

const AEMEATH_ACTION: Action =
    Action { element: FUSION, scaling: Scaling::Atk, renames: &[(Forte1, Kind::None)], ..ACTION };

static AEMEATH_FORM: Gear = Gear { name: "Aemeath: Aemeath Form", ..BUFF };
static MECH_FORM: Gear = Gear { name: "Aemeath: Mech Form", ..BUFF };
const TO_MECH: Change = Change { takes: &[own(&AEMEATH_FORM)], gives: &[own(&MECH_FORM)], ..CHANGE };
const TO_AEMEATH: Change = Change { takes: &[own(&MECH_FORM)], gives: &[own(&AEMEATH_FORM)], ..CHANGE };
const AEMEATH: Action = Action { holds: &[&AEMEATH_FORM], ..AEMEATH_ACTION };
const MECH: Action = Action { holds: &[&MECH_FORM], ..AEMEATH_ACTION };
const AEMEATH_BASIC: Action = Action { cast: Cast::Basic, input_priority: 1, ..AEMEATH };
const MECH_BASIC: Action = Action { cast: Cast::Basic, input_priority: 1, ..MECH };

static SERAPHIC_DUO: Gear = Gear { name: "Aemeath: Seraphic Duo", duration: Duration::Frames(60 * 5), ..BUFF };
const GIVES_DUO: Gear = Gear { at_cast: &[Change { gives: &[own(&SERAPHIC_DUO)], ..CHANGE }], ..BUFF };
const SPENDS_DUO: Change = Change { takes: &[own(&SERAPHIC_DUO)], ..CHANGE };

const EVENT: Bullet = Bullet { element: NONE, kind: NONE, subtype: NONE, ..BULLET };
fn lays(f: &mut Fight) {
    if f.is_held(&MODE_BURST) {
        f.apply_on(f.enemy(), &BURST, 1);
    } else {
        lay_shifting(f, &RUPTURE_SHIFTING);
    }
}
const LAY_COOLDOWN: Gear = Gear { name: "Aemeath: lay cooldown", duration: Duration::Frames(60 * 3), ..BUFF };
static LAY_COOLDOWNS: [(&Action, Gear); 8] = [
    (&ABA3, LAY_COOLDOWN),
    (&ABA4, LAY_COOLDOWN),
    (&MBA3, LAY_COOLDOWN),
    (&MBA4, LAY_COOLDOWN),
    (&ARMAMENT_MERGE, LAY_COOLDOWN),
    (&CALL_OF_DAWN, LAY_COOLDOWN),
    (&SONGS_ACROSS_THE_UNIVERSE, LAY_COOLDOWN),
    (&DEBUT_OF_METEORIC_RADIANCE, LAY_COOLDOWN),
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

static ABA1: Action = Action {
    label: "Aemeath 1",
    plays: &[play(M1210, "12101001 AM_Attack01")],
    cast_position: Grounded,
    lacks: &[&MECH_FORM],
    input_priority: 0,
    ..AEMEATH_BASIC
};
static ABA2: Action = Action {
    label: "Aemeath 2",
    plays: &[play(M1210, "12101002 AM_Attack02")],
    after: &[&ABA1, &AHA1, &AMA, &CALL_OF_DAWN, &DUET_ENCORE],
    ..AEMEATH_BASIC
};
static ABA2_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&AEMEATH_FORM], ..on_input(&ABA2, Input::SwapIn) };
static ABA3: Action = Action {
    label: "Aemeath 3",
    plays: &[play(M1210, "12101003 AM_Attack03")],
    bullets: LAYS,
    after: &[&ABA2, &AHA2, &SONGS_ACROSS_THE_UNIVERSE, &TUNE_BREAK],
    ..AEMEATH_BASIC
};
static ABA4: Action = Action {
    label: "Aemeath 4",
    plays: &[play(M1210, "12101004 AM_Attack04")],
    bullets: LAYS,
    after: &[&ABA3, &ADC],
    gear: GIVES_DUO,
    ..AEMEATH_BASIC
};
const CHARGED: Action = Action { cast: Cast::Heavy, bullets: LAYS_IN_S3, ..AEMEATH_ACTION };
static AHA1: Action = Action {
    label: "Aemeath: Charged I",
    plays: &[play(M1210, "12101009 AM_AttackL01_End1")],
    casts: &[(Stamina, -2000.0)],
    holds: &[&AEMEATH_FORM],
    ..CHARGED
};
static AHA2: Action = Action {
    label: "Aemeath: Charged II",
    plays: &[play(M1210, "12101011 AM_AttackL01_End2")],
    casts: &[(Stamina, -2000.0)],
    input_priority: 1,
    holds: &[&AEMEATH_FORM, &INSTANT_RESPONSE],
    ..CHARGED
};
const AMA_DEF: Action = Action {
    label: "Aemeath Plunge",
    plays: &[play(M1210, "12101007 AM_AirAttack_End midair")],
    cast_position: Midair,
    lacks: &[&MECH_FORM],
    end_position: Grounded,
    input_priority: 0,
    ..AEMEATH_BASIC
};
static AMA: Action = AMA_DEF;
static AMA_SWAP_IN: Action = Action { input: Input::SwapIn, form_of: Some(&AMA), ..AMA_DEF };
static ADC: Action = Action {
    label: "Aemeath",
    cast: Cast::DodgeCounter,
    plays: &[play(M1210, "12101006 AM_LmitDodge_A3_New")],
    ..AEMEATH
};

static MBA1: Action = Action {
    label: "Mech 1",
    plays: &[play(M1210, "12102001 AM_Attack01_GD")],
    cast_position: Grounded,
    input_priority: 0,
    ..MECH_BASIC
};
static MBA2: Action = Action {
    label: "Mech 2",
    plays: &[play(M1210, "12102002 AM_Attack02_GD")],
    after: &[&MBA1, &MMA, &MHA1, &ARMAMENT_MERGE, &OVERDRIVE, &DUET_OVERTURE],
    ..MECH_BASIC
};
static MBA2_SWAP_IN: Action =
    Action { cast_position: Grounded, holds: &[&MECH_FORM], ..on_input(&MBA2, Input::SwapIn) };
static MBA3: Action = Action {
    label: "Mech 3",
    plays: &[play(M1210, "12102003 AM_Attack03_GD")],
    bullets: LAYS,
    after: &[&MBA2, &MHA2, &DEBUT_OF_METEORIC_RADIANCE, &TUNE_BREAK],
    ..MECH_BASIC
};
static MBA4: Action = Action {
    label: "Mech 4",
    plays: &[play(M1210, "12102004 AM_Attack04_GD")],
    bullets: LAYS,
    after: &[&MBA3, &MDC],
    gear: GIVES_DUO,
    ..MECH_BASIC
};
static MHA1: Action = Action {
    label: "Mech: Charged I",
    plays: &[play(M1210, "12102007 AM_AttackL01_End_GD_Child")],
    holds: &[&MECH_FORM],
    ..CHARGED
};
static MHA2: Action = Action {
    label: "Mech: Charged II",
    plays: &[play(M1210, "12102009 AM_AttackL01_End_Ex_GD")],
    input_priority: 1,
    holds: &[&MECH_FORM, &INSTANT_RESPONSE],
    ..CHARGED
};
const MMA_DEF: Action = Action {
    label: "Mech Plunge",
    plays: &[play(M1210, "12102008 AM_AirAttack_GD_End")],
    cast_position: Midair,
    end_position: Grounded,
    input_priority: 0,
    ..MECH_BASIC
};
static MMA: Action = MMA_DEF;
static MMA_SWAP_IN: Action = Action { input: Input::SwapIn, form_of: Some(&MMA), ..MMA_DEF };
static MDC: Action = Action {
    label: "Mech",
    cast: Cast::DodgeCounter,
    plays: &[play(M1210, "12102005 AM_LimitDoge_A3_GD_New")],
    ..MECH
};

static ARMAMENT_MERGE: Action = Action {
    label: "Sync Strike: Armament Merge",
    cast: Cast::Skill,
    plays: &[play(M1210, "12101102 AM_Skill02_GD")],
    bullets: LAYS,
    after: &[&ABA2, &ABA3, &ABA4, &AHA1, &AHA2, &ADC],
    gear: Gear { at_cast: &[TO_MECH], ..BUFF },
    ..AEMEATH
};
static CALL_OF_DAWN: Action = Action {
    label: "Sync Strike: Call of Dawn",
    cast: Cast::Skill,
    plays: &[play(M1210, "12102102 AM_Skill01")],
    bullets: LAYS,
    after: &[&MBA2, &MBA3, &MBA4, &MHA1, &MHA2, &MDC],
    gear: Gear { at_cast: &[TO_AEMEATH], ..BUFF },
    ..MECH
};

fn duet_lands(f: &mut Fight) {
    if f.is_held(&S6) {
        f.apply_on(f.enemy(), if f.is_held(&MODE_BURST) { &FUSION_TRAIL } else { &RUPTUROUS_TRAIL }, 10);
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
const DUET: Action = Action {
    cast: Cast::Skill,
    node: Node::Forte,
    input_priority: 1,
    needs: &[Need::Least(Forte2, 10000.0)],
    casts: &[(Forte2, -10000.0)],
    ..AEMEATH_ACTION
};
static DUET_OVERTURE: Action = Action {
    label: "Seraphic Duet: Overture",
    plays: &[play(M1210, "12101103 AM_Skill04_GD")],
    bullets: &[
        Bullet { at: At::Hit(13), gives: &[(Forte3, 1.0)], ..BULLET },
        Bullet { at: At::Frame(160), on_hit: Some(duet_lands), ..EVENT },
        Bullet { at: At::Frame(166), at_hit: DUET_FLUMES, ..EVENT },
        Bullet { at: At::Frame(180), at_hit: DUET_DETONATES, ..EVENT },
    ],
    holds: &[&SERAPHIC_DUO, &AEMEATH_FORM],
    gear: Gear { at_cast: &[TO_MECH, SPENDS_DUO], ..BUFF },
    ..DUET
};
static DUET_ENCORE: Action = Action {
    label: "Seraphic Duet: Encore",
    plays: &[play(M1210, "12102103 AM_Skill03")],
    bullets: &[
        Bullet { at: At::Hit(8), gives: &[(Forte3, 1.0)], ..BULLET },
        Bullet { at: At::Frame(135), on_hit: Some(duet_lands), ..EVENT },
        Bullet { at: At::Frame(140), at_hit: DUET_FLUMES, ..EVENT },
        Bullet { at: At::Frame(145), at_hit: DUET_DETONATES, ..EVENT },
    ],
    holds: &[&SERAPHIC_DUO, &MECH_FORM],
    gear: Gear { at_cast: &[TO_AEMEATH, SPENDS_DUO], ..BUFF },
    ..DUET
};
static SERAPHIC_DUET: Action = Action {
    label: "Seraphic Duet Resolver",
    cast: Cast::Skill,
    resolve: Some(|f, _| Some(if f.is_held(&MECH_FORM) { &DUET_ENCORE } else { &DUET_OVERTURE })),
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
    label: "Forte - Seraphic Duet: Tune Rupture",
    node: Node::Forte,
    scaling: Scaling::Tune,
    plays: &[RUPTURE_PLAY.apart()],
    ..AEMEATH_ACTION
};
static DUET_RUPTURE: Action = DUET_RUPTURE_DEF;
static DUET_RUPTURE_STARDUST: Action =
    Action { plays: &[STARDUST_PLAY.apart()], form_of: Some(&DUET_RUPTURE), ..DUET_RUPTURE_DEF };
static DUET_BURST: Action = Action {
    label: "Forte - Seraphic Duet: Fusion Burst",
    element: FUSION,
    kind: STATUS,
    subtype: FUSION_BURST,
    scaling: Scaling::Dot,
    bullets: &[BULLET],
    ..ACTION
};
static STARBURST: Action = Action {
    label: "Starburst",
    cast: Cast::RuptureResponse,
    kind: RUPTURE,
    node: Node::Forte,
    scaling: Scaling::Tune,
    end_skill: Some(0),
    bullets: &[Bullet { mv: Some(59643.0), ..BULLET }],
    ..AEMEATH_ACTION
};

static OVERDRIVE: Action = Action {
    label: "Heavenfall Edict: Overdrive",
    cast: Cast::Liberation,
    plays: &[play(M1210, "12101201 AM_Burst01")],
    casts: &[(Forte3, 1.0)],
    gear: Gear {
        at_cast: &[TO_MECH, Change { gives: &[own(&UNBOUND), own(&STARDUST_RESONANCE).n(2)], ..CHANGE }],
        ..BUFF
    },
    ..AEMEATH_ACTION
};
static FINALE: Action = Action {
    label: "Heavenfall Edict: Finale",
    cast: Cast::Liberation,
    plays: &[play(M1210, "12101202 AM_Burst02")],
    input_priority: 1,
    needs: &[Need::Least(Forte2, 20000.0), Need::Least(Forte3, 4.0)],
    casts: &[(Forte3, -4.0)],
    holds: &[&UNBOUND],
    gear: Gear { at_cast: &[TO_AEMEATH, SPENDS_DUO], ..BUFF },
    ..AEMEATH_ACTION
};
// Instant Response ends here, not in its own hook, so that can't race the re-entry below.
static UNBOUND: Gear = Gear {
    name: "Aemeath: Heavenfall Edict - Unbound",
    duration: Duration::Frames(60 * 60),
    on_end: Some(|f| {
        if f.runs_any(&[&AHA2, &MHA2, &FINALE]) {
            f.revoke(&INSTANT_RESPONSE);
        }
        if f.runs(&FINALE) {
            f.revoke(&UNBOUND);
        } else if f.forte(3) >= 4.0 {
            f.apply(&INSTANT_RESPONSE, 1);
        }
    }),
    ..BUFF
};
static STARDUST_RESONANCE: Gear = Gear {
    name: "Aemeath: Stardust Resonance",
    max_stacks: 2,
    duration: Duration::Frames(60 * 30),
    pays: &[
        Pay { when: Trigger::Action(&[&DUET_BURST]), stats: &[(MulMv, 200.0, ANY)], ..PAY },
        Pay { when: DUET_BURST_IN_S2, stats: &[(MulMv, 200.0, ANY)], by: Some(&S2), ..PAY },
    ],
    at_end: &[Change {
        when: Trigger::Action(&[&DUET_RUPTURE, &DUET_BURST]),
        takes: &[own(&STARDUST_RESONANCE).n(1)],
        ..CHANGE
    }],
    ..BUFF
};
const SECOND_CHARGES: Trigger = Trigger::Action(&[&AHA2, &MHA2]);
static INSTANT_RESPONSE: Gear = Gear {
    name: "Aemeath: Instant Response",
    at_cast: &[Change {
        when: Trigger::All(&[SECOND_CHARGES, Trigger::Held(&UNBOUND)]),
        gains: &[(Forte2, 20000.0)],
        ..CHANGE
    }],
    lost_after: Trigger::All(&[Trigger::Not(&Trigger::Held(&UNBOUND)), Trigger::Action(&[&AHA2, &MHA2, &FINALE])]),
    ..BUFF
};

const GIVES_STARLUME: Gear = Gear { at_cast: &[Change { gives: &[own(&STARLUME)], ..CHANGE }], ..BUFF };
static SONGS_ACROSS_THE_UNIVERSE: Action = Action {
    label: "Songs Across the Universe",
    cast: Cast::Intro,
    plays: &[play(M1210, "12101008 AM_SkillQTE_New")],
    bullets: LAYS,
    casts: &[(Concerto, 1000.0)],
    lacks: &[&MECH_FORM],
    gear: GIVES_STARLUME,
    ..AEMEATH_ACTION
};
static DEBUT_OF_METEORIC_RADIANCE: Action = Action {
    label: "Debut of Meteoric Radiance",
    cast: Cast::Intro,
    plays: &[play(M1210, "12101008 AM_SkillQTE_GD")],
    bullets: LAYS,
    casts: &[(Concerto, 1000.0)],
    gear: GIVES_STARLUME,
    ..MECH
};
static STARLUME: Gear = Gear {
    name: "Aemeath: Starlume Acceleration",
    duration: Duration::Frames(60 * 15),
    at_cast: &[Change { when: Trigger::Action(&[&OVERDRIVE]), gains: &[(Forte3, 1.0)], ..CHANGE }],
    lost_after: Trigger::Action(&[&OVERDRIVE]),
    ..BUFF
};
static SILENT_PROTECTION: Action = Action {
    label: "Silent Protection",
    cast: Cast::Outro,
    end_skill: Some(0),
    gear: Gear {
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
const SILENT_PROTECTION_BUFF: Gear = Gear {
    max_stacks: 2,
    duration: Duration::Frames(60 * 20),
    apply: Some(|f, row| row.add(Amp, if f.stacks == 2 { 20.0 } else { 10.0 }, ANY)),
    ..BUFF
};
static SILENT_PROTECTION_RUPTURE: Gear = Gear {
    name: "Aemeath: Outro (rupture)",
    grants: &[Change {
        when: Trigger::Inflicts(&[&RUPTURE_SHIFTING]),
        gives: &[own(&SILENT_PROTECTION_RUPTURE)],
        ..CHANGE
    }],
    ..SILENT_PROTECTION_BUFF
};
static SILENT_PROTECTION_BURST: Gear = Gear {
    name: "Aemeath: Outro (burst)",
    grants: &[Change { when: Trigger::Inflicts(&[&BURST]), gives: &[own(&SILENT_PROTECTION_BURST)], ..CHANGE }],
    ..SILENT_PROTECTION_BUFF
};

static INHERENT_1: Gear =
    Gear { name: "Inherent: Before All Sounds", stats: &[(Amp, 200.0, ANY)], when: INSTANT_HEAVY, ..PIECE };
static INHERENT_2: Gear = Gear {
    name: "Inherent: Between the Stars",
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
fn between_the_stars(f: &Fight, row: &mut Row, full: u32) {
    let slots = f.stacks.count_ones().min(full);
    let amp = if f.runs(&FINALE) { 25.0 } else { 0.0 };
    if f.is_held(&S3) {
        row.credit(&S3, |row| row.pay(&[(CritDmg, 60.0, ANY), (Amp, amp, ANY)], 1.0));
        return;
    }
    row.add(CritDmg, (60 / full * slots) as f64, ANY);
    if slots == full {
        row.add(Amp, amp, ANY);
    }
}
static BETWEEN_THE_STARS_RUPTURE: Gear = Gear {
    name: "Inherent: Between the Stars (rupture)",
    shows: Shows::Bits(3),
    max_stacks: 1 + 2 + 4,
    apply: Some(|f, row| between_the_stars(f, row, 3)),
    ..BUFF
};
static BETWEEN_THE_STARS_BURST: Gear = Gear {
    name: "Inherent: Between the Stars (burst)",
    shows: Shows::Bits(2),
    max_stacks: 1 + 2 + 4,
    apply: Some(|f, row| between_the_stars(f, row, 2)),
    ..BUFF
};

static MODE_RUPTURE: Gear = Gear {
    name: "Resonance Mode - Tune Rupture",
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
static RUPTUROUS_TRAIL: Gear = Gear {
    name: "Aemeath: Rupturous Trail",
    max_stacks: 30,
    duration: Duration::Frames(60 * 30),
    stats: &[(MulMv, 4.0, ANY)],
    per_stack: true,
    when: Trigger::Action(&[&DUET_RUPTURE]),
    on_dealt: Some(|f| {
        if f.runs(&DUET_RUPTURE) && f.last_hit() && f.stacks_of(&STARDUST_RESONANCE) != 2 {
            f.revoke_on(f.enemy(), &RUPTUROUS_TRAIL);
        }
    }),
    ..BUFF
};
static MODE_BURST: Gear = Gear {
    name: "Resonance Mode - Fusion Burst",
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
static BURST_CHECK: Gear = Gear {
    tick: Some(Tick {
        every: Every::Frames(12),
        fire: Fire::Now(|f| {
            if f.enemy_stacks(&BURST) <= 5 {
                return;
            }
            f.queue_on_applier(&BURST, BURST_RUNGS[f.enemy_max(&BURST) as usize - 1]);
            f.revoke_on(f.enemy(), &BURST);
            f.apply_on(f.enemy(), &BURST, 1);
            f.apply_on(f.enemy(), &FUSION_TRAIL, if f.is_held(&S6) { 2 } else { 1 });
        }),
        ..TICK
    }),
    ..BUFF
};
static FUSION_TRAIL: Gear = Gear {
    name: "Aemeath: Fusion Trail",
    max_stacks: 30,
    duration: Duration::Frames(60 * 30),
    pays: &[
        Pay { when: Trigger::Action(&[&DUET_BURST]), stats: &[(MulMv, 10.0, ANY)], per_stack: true, ..PAY },
        Pay { when: DUET_BURST_IN_S2, stats: &[(MulMv, 5.0, ANY)], per_stack: true, by: Some(&S2) },
    ],
    on_dealt: Some(|f| {
        if f.runs(&DUET_BURST) && f.stacks_of(&STARDUST_RESONANCE) != 2 {
            f.revoke_on(f.enemy(), &FUSION_TRAIL);
        }
    }),
    ..BUFF
};

static BRILLIANCE: Gear = Gear {
    name: "Aemeath S1: Instant Response - Brilliance",
    at_cast: &[Change {
        when: Trigger::All(&[SECOND_CHARGES, Trigger::Not(&Trigger::Held(&UNBOUND))]),
        gains: &[(Forte2, 10000.0)],
        ..CHANGE
    }],
    lost_after: Trigger::Action(&[&AHA2, &MHA2, &FINALE]),
    ..BUFF
};
const INSTANT_HEAVY: Trigger = Trigger::All(&[
    Trigger::Any(&[Trigger::Held(&INSTANT_RESPONSE), Trigger::Held(&BRILLIANCE)]),
    Trigger::Cast(&[Cast::Heavy]),
]);
static S1: Gear = Gear {
    name: "Aemeath S1: Gilded Glimmer of the First Dawn",
    at_start: &[Change { gives: &[own(&BRILLIANCE), own(&INSTANT_RESPONSE)], ..CHANGE }],
    stats: &[(CritDmg, 300.0, ANY)],
    when: INSTANT_HEAVY,
    ..PIECE
};
const DUET_BURST_IN_S2: Trigger = Trigger::All(&[Trigger::Action(&[&DUET_BURST]), Trigger::Held(&S2)]);
static S2: Gear = Gear {
    name: "Aemeath S2: Downy Notes of Snowfluff",
    pays: &[
        Pay { when: Trigger::Action(&[&DUET_OVERTURE, &DUET_ENCORE]), stats: &[(MulMv, 100.0, ANY)], ..PAY },
        Pay { when: Trigger::Action(&[&DUET_RUPTURE]), stats: &[(MulMv, 40.0, ANY)], ..PAY },
        Pay {
            when: Trigger::All(&[Trigger::Action(&[&DUET_RUPTURE]), Trigger::Held(&STARDUST_RESONANCE)]),
            stats: &[(MulMv, 30.0, ANY)],
            ..PAY
        },
    ],
    ..PIECE
};
static S3: Gear = Gear {
    name: "Aemeath S3: Fervor Sightly Burns Bright as New",
    pays: &[
        Pay { when: Trigger::Action(&[&FINALE]), stats: &[(MulMv, 100.0, ANY)], ..PAY },
        Pay { when: Trigger::Action(&[&OVERDRIVE]), stats: &[(MulMv, 40.0, ANY)], ..PAY },
    ],
    ..PIECE
};
static S4: Gear = Gear {
    name: "Aemeath S4: Ethereal Waltz on Binary Tides",
    at_cast: &[Change {
        when: Trigger::Action(&[
            &SONGS_ACROSS_THE_UNIVERSE,
            &DEBUT_OF_METEORIC_RADIANCE,
            &ARMAMENT_MERGE,
            &CALL_OF_DAWN,
            &DUET_OVERTURE,
            &DUET_ENCORE,
        ]),
        gives: &[team(&ETHEREAL_WALTZ)],
        ..CHANGE
    }],
    ..PIECE
};
static ETHEREAL_WALTZ: Gear = Gear {
    name: "Aemeath S4: Ethereal Waltz on Binary Tides",
    duration: Duration::Frames(60 * 30),
    stats: &[(DmgBonus, 20.0, ANY)],
    ..BUFF
};
static S5: Gear = Gear { name: "Aemeath S5: Voyage to the Astral Shore", ..PIECE };
// The 140 UniqueAmp1 is a fixed 80%/275% crit averaged out (0.2 + 0.8 x 2.75 = 2.4): Tune Rupture DMG has no subtype to
// scope a crit to.
static S6: Gear = Gear {
    name: "Aemeath S6: A Zephyr-Kissed Journey to You",
    every_cast: Some(|f| f.raise_max(if f.is_held(&MODE_BURST) { &FUSION_TRAIL } else { &RUPTUROUS_TRAIL }, 30)),
    stats: &[(DamageReduce, -40.0, LIBERATION)],
    pays: &[Pay { when: Trigger::Action(&[&DUET_RUPTURE, &STARBURST]), stats: &[(UniqueAmp1, 140.0, ANY)], ..PAY }],
    ..PIECE
};
static S6_CRIT: Gear = Gear {
    name: "Aemeath S6: A Zephyr-Kissed Journey to You",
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
    id: 1210,
    name: "Aemeath",
    forms: &[(&MECH_FORM, Body::FemaleZ2)],
    gear: Gear { name: "Aemeath", at_start: &[Change { gives: &[own(&AEMEATH_FORM)], ..CHANGE }], ..PIECE },
    inherents: [&INHERENT_1, &INHERENT_2],
    max_forte: Some([0.0, 20000.0, 4.0]),
    actions: &[
        &ABA1,
        &ABA2,
        &ABA2_SWAP_IN,
        &ABA3,
        &ABA4,
        &AHA1,
        &AHA2,
        &AMA,
        &AMA_SWAP_IN,
        &ADC,
        &MBA1,
        &MMA,
        &MMA_SWAP_IN,
        &MBA2,
        &MBA2_SWAP_IN,
        &MBA3,
        &MBA4,
        &MHA1,
        &MHA2,
        &MDC,
        &ARMAMENT_MERGE,
        &CALL_OF_DAWN,
        &DUET_OVERTURE,
        &DUET_ENCORE,
        &OVERDRIVE,
        &FINALE,
        &SONGS_ACROSS_THE_UNIVERSE,
        &DEBUT_OF_METEORIC_RADIANCE,
        &SILENT_PROTECTION,
        &AEMEATH_BREAK,
        &MECH_BREAK,
    ],
    ..RESONATOR
};

fn visit(sequence: usize, after_finale: Vec<Word>) -> Vec<Vec<Word>> {
    let start = if sequence < 1 { vec![] } else { rotation![START, ABA1.insta(), AHA2.insta(), SWAP] };
    let body = rotation![
        SONGS_ACROSS_THE_UNIVERSE,
        SIGILLUM,
        ABA3,
        ABA4,
        OVERDRIVE,
        MBA2,
        MBA3,
        MBA4,
        SERAPHIC_DUET,
        ABA2,
        ABA3,
        ABA4,
        SERAPHIC_DUET,
        MHA2,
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
    sequences: &[&S1, &S2, &S3, &S4, &S5, &S6],
    ..LOADOUT
};
pub static AEMEATH_RUPTURE: Loadout = Loadout {
    id: 12101,
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Liberation, Sub::FlatAtk, Sub::Basic, Sub::Skill])
    },
    rotations: |sequence| visit(sequence, rotation![ABA1, ABA2, ABA3.insta()]),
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
