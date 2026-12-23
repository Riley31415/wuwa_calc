use std::sync::LazyLock;

use super::action::{ACTION, Action, BULLET, Bullet};
use super::fight::Fight;
use super::gear::*;
use super::stats::*;

// How many heals, HP losses and shields its holder has given: a kit asks whether one was, by `Applied`.
pub static HEALS: Gear = Gear { name: "Healed", max_stacks: 9999, ..BUFF };
pub static HP_LOSS: Gear = Gear { name: "Lost HP", max_stacks: 9999, ..BUFF };
pub static SHIELD: Gear = Gear { name: "Shield", max_stacks: 9999, ..BUFF };
static SHIELD_PAID: Gear = Gear { duration: Duration::Frames(30), ..BUFF };
static HEAL: Action = Action { label: "Heal", ..ACTION };
static LOSE_HP: Action = Action { label: "Lose HP", ..ACTION };
pub fn heal(f: &mut Fight) {
    f.moment(&HEAL, &HEALS);
}
pub fn lose_hp(f: &mut Fight) {
    f.moment(&LOSE_HP, &HP_LOSS);
}
pub fn gain_shield(f: &mut Fight) {
    if !f.is_held(&SHIELD_PAID) {
        f.apply(&SHIELD, 1);
        f.apply(&SHIELD_PAID, 1);
    }
}

// A status's damage for each number of stacks, one first.
pub type Rungs = LazyLock<Vec<&'static Action>>;
pub fn rungs(name: &str, element: Tag, subtype: Tag, mvs: &[f64]) -> Vec<&'static Action> {
    let rung = |(i, &mv): (usize, &f64)| -> &'static Action {
        let label = format!("{name} - {} Stack{}", i + 1, if i > 0 { "s" } else { "" }).leak();
        let bullets = vec![Bullet { mv: Some(mv), ..BULLET }].leak();
        let kind = Some(STATUS);
        Box::leak(Box::new(Action { label, element, kind, subtype, scaling: Scaling::Dot, bullets, ..ACTION }))
    };
    mvs.iter().enumerate().map(rung).collect()
}
// None where no stack is left; the last one where a kit raised the cap past them.
pub fn rung(of: &[&'static Action], stacks: i32) -> Option<&'static Action> {
    if stacks < 1 { None } else { Some(of[(stacks as usize).min(of.len()) - 1]) }
}
pub fn mv_of(action: &'static Action) -> f64 {
    action.press().shots[0].mv
}
impl Fight {
    pub fn queue_on_applier(&mut self, status: G, rung: &'static Action) {
        self.queue_on(self.source_of(status).unwrap_or(self.who), rung);
    }
}

pub static HAVOC_BANE: Gear = Gear {
    name: "Havoc Bane",
    max_stacks: 3,
    duration: Duration::Frames(60 * 25),
    stats: &[(Stat::DefReduce, 2.0, ANY)],
    per_stack: true,
    ..BUFF
};

pub static CHAFE_RUNGS: Rungs = LazyLock::new(|| {
    let mvs = [
        2450.0, 4442.0, 6434.0, 8426.0, 10417.0, 12409.0, 14401.0, 16393.0, 18385.0, 20377.0, 27169.0, 33961.0,
        40753.0, 47546.0, 54338.0, 61130.0,
    ];
    rungs("Glacio Chafe", GLACIO, GLACIO_CHAFE, &mvs)
});
static FROZEN: Gear = Gear {
    name: "Frozen",
    duration: Duration::By(|f, _| 240 + 30 * (f.enemy_max(&CHAFE) - 10).min(3)),
    ..BUFF
};
pub static CHAFE: Gear = Gear {
    name: "Glacio Chafe",
    max_stacks: 10,
    duration: Duration::Frames(60 * 15),
    barred_by: Some(&FROZEN),
    every_hit: Some(|f| {
        let held = f.enemy_stacks(&CHAFE);
        let applier = f.source_of(&CHAFE).unwrap_or(f.who);
        let own = f.members[applier].resonator.chafe.filter(|_| f.on_field == Some(applier));
        for n in (held - f.applied(&CHAFE) + 1).max(1)..=held {
            let k = n as usize - 1;
            f.queue_on(applier, own.map_or(CHAFE_RUNGS[k], |own| &own[k]));
        }
        if held >= f.enemy_max(&CHAFE) {
            f.revoke_on(f.enemy(), &CHAFE);
            f.apply_on(f.enemy(), &FROZEN, 1);
        }
    }),
    ..BUFF
};

pub static BURST_RUNGS: Rungs = LazyLock::new(|| {
    let mvs = [
        8400.0, 15229.0, 22058.0, 28888.0, 35717.0, 42546.0, 49375.0, 56204.0, 63034.0, 69863.0, 93150.0, 116438.0,
        139726.0, 163013.0, 186301.0, 209588.0,
    ];
    rungs("Fusion Burst", FUSION, FUSION_BURST, &mvs)
});
// Whether the running hit is a kit's own of this status: with no value written, it is worth a rung.
fn worth_a_rung(f: &Fight, status: Tag) -> bool {
    f.is_type(status) && f.hit().is_some_and(|hit| hit.mv == 0.0)
}
pub static BURST: Gear = Gear {
    name: "Fusion Burst",
    max_stacks: 10,
    duration: Duration::Frames(60 * 15),
    apply: Some(|f, row| {
        if worth_a_rung(f, FUSION_BURST)
            && let Some(rung) = BURST_RUNGS.get(f.enemy_max(&BURST) as usize - 1)
        {
            row.add(Stat::AddMv, mv_of(rung), ANY);
        }
    }),
    on_hit: Some(|f| {
        if f.stacks >= f.enemy_max(&BURST) {
            f.queue_on_applier(&BURST, BURST_RUNGS[f.stacks as usize - 1]);
            f.consume(&BURST, f.enemy_stacks(&BURST));
        }
    }),
    ..BUFF
};

pub static EROSION_RUNGS: Rungs = LazyLock::new(|| {
    let mvs = [
        4500.0, 11250.0, 22500.0, 33750.0, 45000.0, 56250.0, 67500.0, 78750.0, 90000.0, 101250.0, 112500.0, 123750.0,
        135000.0, 146250.0, 157500.0,
    ];
    rungs("Aero Erosion", AERO, AERO_EROSION, &mvs)
});
pub static EROSION: Gear = Gear {
    name: "Aero Erosion",
    max_stacks: 3,
    duration: Duration::Frames(888),
    tick: Some(Tick {
        every: Every::By(|f| if f.enemy_stacks(&EROSION_HASTE) > 0 { 90 } else { 180 }),
        first: Some(1.2),
        fire: Fire::Now(|f| {
            if let Some(rung) = rung(&EROSION_RUNGS, f.enemy_stacks(&EROSION)) {
                f.queue_on_applier(&EROSION, rung);
            }
        }),
        ..TICK
    }),
    ..BUFF
};
pub static EROSION_HASTE: Gear = BUFF;

const FRAZZLE_MVS: [f64; 16] = [
    3000.0, 5439.0, 7878.0, 10317.0, 12756.0, 15195.0, 17634.0, 20073.0, 22512.0, 24951.0, 33268.0, 41585.0, 49902.0,
    58219.0, 66536.0, 74853.0,
];
pub static FRAZZLE_RUNGS: Rungs =
    LazyLock::new(|| rungs("Spectro Frazzle", SPECTRO, SPECTRO_FRAZZLE, &FRAZZLE_MVS));
pub static FRAZZLE_SLOWED: Gear = BUFF;
pub static SHIMMER: Gear = Gear { name: "Shimmer", duration: Duration::Frames(60 * 9), ..BUFF };
pub static FRAZZLE: Gear = Gear {
    name: "Spectro Frazzle",
    max_stacks: 10,
    tick: Some(Tick {
        every: Every::By(|f| if f.enemy_stacks(&FRAZZLE_SLOWED) > 0 { 270 } else { 180 }),
        fire: Fire::Now(|f| {
            if let Some(rung) = rung(&FRAZZLE_RUNGS, f.enemy_stacks(&FRAZZLE)) {
                f.queue_on_applier(&FRAZZLE, rung);
                if f.enemy_stacks(&SHIMMER) == 0 {
                    f.remove_on(f.enemy(), &FRAZZLE, 1);
                }
            }
        }),
        ..TICK
    }),
    ..BUFF
};
// What a Spectro Frazzle turned into, no Negative Status itself.
pub static EMBER: Gear = Gear {
    name: "Heliacal Ember",
    max_stacks: 60,
    tick: Some(Tick {
        every: Every::Frames(360),
        fire: Fire::Now(|f| f.remove_on(f.enemy(), &EMBER, 1)),
        ..TICK
    }),
    ..BUFF
};
// Worth every rung of Spectro Frazzle up to its own.
pub static EMBER_RUNGS: Rungs = LazyLock::new(|| {
    let mut sum = 0.0;
    let mvs = FRAZZLE_MVS.map(|mv| {
        sum += mv;
        sum
    });
    rungs("Heliacal Ember", SPECTRO, SPECTRO_FRAZZLE, &mvs)
});

const FLARE_MVS: [f64; 16] = [
    5000.0, 9065.0, 13130.0, 17195.0, 21260.0, 25325.0, 29390.0, 33455.0, 37520.0, 41585.0, 55447.0, 69308.0, 83170.0,
    97032.0, 110893.0, 124755.0,
];
pub static FLARE_RUNGS: Rungs = LazyLock::new(|| rungs("Electro Flare", ELECTRO, ELECTRO_FLARE, &FLARE_MVS));
pub static RAGE_RUNGS: Rungs = LazyLock::new(|| rungs("Electro Rage", ELECTRO, ELECTRO_FLARE, &FLARE_MVS));
pub static RAGE: Gear = Gear { name: "Electro Rage", max_stacks: 10, ..BUFF };
pub static FLARE_RETAINED: Gear = BUFF;
pub static FLARE: Gear = Gear {
    name: "Electro Flare",
    max_stacks: 10,
    duration: Duration::Frames(60 * 15),
    apply: Some(|f, row| {
        if worth_a_rung(f, ELECTRO_FLARE)
            && let Some(rung) = rung(&FLARE_RUNGS, f.stacks)
        {
            row.add(Stat::AddMv, mv_of(rung), ANY);
        }
    }),
    tick: Some(Tick {
        every: Every::Frames(300),
        fire: Fire::Now(|f| {
            let (enemy, held) = (f.enemy(), f.enemy_stacks(&FLARE));
            let Some(own) = rung(&FLARE_RUNGS, held) else { return };
            f.queue_on_applier(&FLARE, own);
            if let Some(rage) = rung(&RAGE_RUNGS, f.enemy_stacks(&RAGE)) {
                f.queue_on_applier(&FLARE, rage);
                f.revoke_on(enemy, &RAGE);
            }
            if f.enemy_stacks(&FLARE_RETAINED) == 0 {
                f.remove_on(enemy, &FLARE, held - held / 2);
            }
        }),
        ..TICK
    }),
    ..BUFF
};
// What the cap leaves out goes to Electro Rage.
pub fn inflict_flare(f: &mut Fight, n: i32) {
    let (enemy, before) = (f.enemy(), f.enemy_stacks(&FLARE));
    f.apply_on(enemy, &FLARE, n);
    let over = n - (f.enemy_stacks(&FLARE) - before);
    if over > 0 {
        f.apply_on(enemy, &RAGE, over);
    }
}

pub const NEGATIVE_STATUSES: [G; 6] = [&HAVOC_BANE, &CHAFE, &FLARE, &BURST, &EROSION, &FRAZZLE];
impl Fight {
    pub fn has_negative_status(&self) -> bool {
        NEGATIVE_STATUSES.iter().any(|g| self.enemy_stacks(g) > 0)
    }
}
