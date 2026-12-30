use crate::buffs::B1102;
use crate::bullets::F1102;
use crate::echoes::jinzhou::*;
use crate::echoes::mainstats::{Main, main_options};
use crate::echoes::substats::{Sub, high_subs, substats};
use crate::engine::prelude::*;
use crate::solve::loadout::{LOADOUT, Loadout, five};
use crate::weapons::battlepass::{FEATHER_EDGE, LUMINGLOSS};
use crate::weapons::standard::{EMERALD_OF_GENESIS, OVERTURE};
use crate::weapons::sword::BLAZING_BRILLIANCE;

presses!(1102, tag(-693023716): never, tag(-632499539): never, tag(1605467167): never);

static BA5: Action =
    Action { effect: Effect { at_cast: &[Change { gives: &[own(&CLARITY)], ..CHANGE }], ..BUFF }, ..presses::BA5 };
static FREEZING_THORNS: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&THORN), own(&CLARITY)], ..CHANGE }], ..BUFF },
    ..presses::FREEZING_THORNS
};
static SILVERSNOW: Action = Action {
    name: named("Silversnow"),
    input: Input::SwapOut,
    cast: Cast::Outro,
    end_skill: Some(0),
    effect: Effect { at_cast: &[Change { gives: &[qte(&SANHUA_OUTRO)], ..CHANGE }], ..BUFF },
    ..ACTION
};
static ETERNAL_FROST: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&PRISM), own(&CLARITY)], ..CHANGE }], ..BUFF },
    ..presses::ETERNAL_FROST
};
static GLACIAL_GAZE: Action = Action {
    effect: Effect { at_cast: &[Change { gives: &[own(&GLACIER), own(&CLARITY).n(2)], ..CHANGE }], ..BUFF },
    ..presses::GLACIAL_GAZE
};

static DETONATE: Action = Action {
    bullets: &[Bullet {
        at: At::Hit(1),
        on_hit: Some(|f| {
            for (ice, burst) in [(&THORN, &BURST_THORN), (&PRISM, &BURST_PRISM), (&GLACIER, &BURST_GLACIER)] {
                for _ in 0..f.stacks_of(ice) {
                    f.queue(burst);
                }
                f.revoke(ice);
            }
        }),
        ..BULLET
    }],
    effect: Effect {
        at_cast: &[Change { takes: &[own(&CLARITY)], ..CHANGE }],
        on_cast: Some(|f| {
            if f.is_held(&S2) {
                f.add_stamina(1000.0);
            }
        }),
        ..BUFF
    },
    ..presses::DETONATE
};
const ICE_BURST: Action = Action { node: Node::Normal, ..ACTION };
const THORN_HIT: Hit = play(M1102, "bullet 1102040010").hits[0];
const PRISM_HIT: Hit = play(M1102, "bullet 1102020003").hits[0];
const GLACIER_HIT: Hit = play(M1102, "bullet 1102030010").hits[0];
const BURST_CONCERTO: (Kind, f64) = (Concerto, 1500.0);
static BURST_THORN: Action = Action {
    name: named("Forte - Ice Burst").note("Thorn"),
    element: GLACIO,
    kind: SKILL,
    scaling: Scaling::Atk,
    bullets: &[Bullet { at: At::Frame(75), mv: Some(THORN_HIT.mv), gives: THORN_HIT.gives, ..BULLET }],
    ..ICE_BURST
};
static BURST_PRISM: Action = Action {
    name: named("Forte - Ice Burst").note("Prism"),
    element: GLACIO,
    kind: SKILL,
    scaling: Scaling::Atk,
    bullets: &[Bullet {
        at: At::Frame(62),
        mv: Some(PRISM_HIT.mv),
        gives: &[PRISM_HIT.gives[0], BURST_CONCERTO],
        ..BULLET
    }],
    ..ICE_BURST
};
static BURST_GLACIER: Action = Action {
    name: named("Forte - Ice Burst").note("Glacier"),
    element: GLACIO,
    kind: SKILL,
    scaling: Scaling::Atk,
    bullets: &[Bullet {
        at: At::Frame(75),
        mv: Some(GLACIER_HIT.mv),
        gives: &[GLACIER_HIT.gives[0], BURST_CONCERTO],
        ..BULLET
    }],
    ..ICE_BURST
};
const BURSTS: Trigger = Trigger::Action(&[&BURST_THORN, &BURST_PRISM, &BURST_GLACIER]);
static CLARITY: Effect = Effect { name: "Sanhua: Clarity", ..B1102.buff(1102012003) };
static THORN: Effect =
    Effect { name: "Sanhua: Ice Thorn", rows: rows(&[bullet(1102040001)]), duration: F1102.lasts(1102040001), ..BUFF };
static PRISM: Effect =
    Effect { name: "Sanhua: Ice Prism", rows: rows(&[bullet(1102020002)]), duration: F1102.lasts(1102020002), ..BUFF };
static GLACIER: Effect = Effect {
    name: "Sanhua: Glacier",
    rows: rows(&[bullet(1102030001)]),
    max_stacks: 2,
    duration: F1102.lasts(1102030001),
    ..BUFF
};

static SANHUA_OUTRO: Effect = Effect { name: "Sanhua: Outro", ..B1102.buff(2002200611) };

static CONDENSATION: Effect = Effect { name: "Inherent: Condensation", ..B1102.buff(1102951002) };
static INHERENT_1: Effect = Effect {
    name: "Inherent: Condensation",
    rows: rows(&[buff(1102951001)]),
    at_cast: &[Change { when: Trigger::Action(&[&FREEZING_THORNS]), gives: &[own(&CONDENSATION)], ..CHANGE }],
    ..PIECE
};
static AVALANCHE: Effect = Effect { name: "Inherent: Avalanche", when: BURSTS, ..B1102.buff(1102952002) };
static INHERENT_2: Effect = Effect {
    name: "Inherent: Avalanche",
    rows: rows(&[buff(1102952001)]),
    at_cast: &[Change { when: Trigger::Action(&[&BA5]), gives: &[own(&AVALANCHE)], ..CHANGE }],
    ..PIECE
};

static S1: Effect = Effect {
    name: "Sanhua S1: Solitude's Embrace",
    rows: rows(&[buff(1102901001)]),
    at_cast: &[Change { when: Trigger::Action(&[&BA5]), gives: &[own(&S1_CRIT)], ..CHANGE }],
    ..PIECE
};
static S1_CRIT: Effect = Effect { name: "Sanhua S1: Solitude's Embrace", ..B1102.buff(1102901002) };
static S2: Effect = Effect { name: "Sanhua S2: Snowy Clarity", ..PIECE };
static S3: Effect =
    Effect { name: "Sanhua S3: Anomalous Vision", stats: &[(DmgBonus, 24.5, ANY)], ..B1102.buff(1102903001).worn() };
static S4: Effect = Effect {
    name: "Sanhua S4: Blade Mastery",
    rows: rows(&[buff(1102904001)]),
    at_cast: &[Change {
        when: Trigger::Action(&[&GLACIAL_GAZE]),
        gives: &[own(&S4_WINDOW).n(2)],
        gains: &[(Energy, 1000.0)],
        ..CHANGE
    }],
    ..PIECE
};
static S4_WINDOW: Effect = Effect {
    name: "Sanhua S4: Blade Mastery",
    rows: rows(&[buff(1102904003)]),
    max_stacks: 2,
    duration: B1102.lasts(1102904003),
    stats: &[(DmgBonus, 120.0, ANY)],
    when: Trigger::Action(&[&DETONATE]),
    after_hit: &[Change { when: Trigger::Action(&[&DETONATE]), takes: &[own(&S4_WINDOW).n(1)], ..CHANGE }],
    ..BUFF
};
static S5: Effect = Effect {
    name: "Sanhua S5: Unraveling Fate",
    when: BURSTS,
    at_cast: &[Change { when: Trigger::Action(&[&GLACIAL_GAZE]), gives: &[own(&GLACIER)], ..CHANGE }],
    ..B1102.buff(1102905001).worn()
};
static S6: Effect = Effect {
    name: "Sanhua S6: Daybreak Radiance",
    rows: rows(&[buff(1102906001)]),
    at_cast: &[Change { when: Trigger::Action(&[&BURST_PRISM, &BURST_GLACIER]), gives: &[team(&S6_ATK)], ..CHANGE }],
    ..PIECE
};
const HERSELF: Trigger = Trigger::Held(&SANHUA_RESONATOR.effect);
static S6_ATK: Effect = Effect {
    name: "Sanhua S6: Daybreak Radiance",
    when: Trigger::Not(&HERSELF),
    at_cast: &[Change {
        when: Trigger::All(&[Trigger::Cast(&[Cast::Intro]), HERSELF]),
        takes: &[team(&S6_ATK)],
        ..CHANGE
    }],
    ..B1102.buff(1102906002)
};

static SANHUA_BREAK: Action = tune_break(92, 70, SWORD_BREAK);
pub static SANHUA_RESONATOR: Resonator = Resonator { tier: Rarity::FreeS6, ..resonator!(1102, "Sanhua") };

pub static SANHUA: Loadout = Loadout {
    id: 11021,
    resonator: &SANHUA_RESONATOR,
    weapons: &[&EMERALD_OF_GENESIS, &BLAZING_BRILLIANCE, &OVERTURE, &LUMINGLOSS, &FEATHER_EDGE],
    sets: &[five(&HERON_MAINSLOT, &MOONLIT_CLOUDS), five(&BELL_BORNE_GEOCHELONE_MAINSLOT, &MOONLIT_CLOUDS)],
    mainstats: || main_options(&[Main::CR4, Main::CD4, Main::ATK3, Main::Glacio3, Main::ATK1]),
    substats: || substats([Sub::CritDmg, Sub::CritRate, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation]),
    high_substats: || {
        high_subs([Sub::CritRate, Sub::CritDmg, Sub::AtkPct, Sub::Skill, Sub::FlatAtk, Sub::Liberation, Sub::Heavy])
    },
    rotations: |sequence| {
        let visit = rotation![
            ETERNAL_FROST,
            GLACIAL_GAZE,
            DETONATE_WITH_2_CLARITY,
            HERON.insta(),
            BELL_BORNE_GEOCHELONE,
            SILVERSNOW,
        ];
        vec![if sequence < 5 {
            let opener = [rotation![SWAP_IN, BA2, BA3, BA4], visit.clone()].concat();
            [opener, rotation![FREEZING_THORNS, DETONATE_WITH_CLARITY], visit].concat()
        } else {
            [rotation![SWAP_IN, BA2, BA3, FREEZING_THORNS], visit].concat()
        }]
    },
    ..LOADOUT
};
