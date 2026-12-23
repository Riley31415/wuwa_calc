use std::collections::HashSet;
use std::sync::LazyLock;

use super::aero::aalto::AALTO;
use super::aero::cartethyia::CARTETHYIA;
use super::aero::ciaccona::CIACCONA;
use super::aero::iuno::{IUNO, IUNO_MDPS};
use super::aero::jianxin::JIANXIN;
use super::aero::jiyan::JIYAN;
use super::aero::qingxiao::QINGXIAO;
use super::aero::qiuyuan::{QIUYUAN, QIUYUAN_MDPS};
use super::aero::rover_aero::ROVER_AERO;
use super::aero::sigrika::SIGRIKA;
use super::aero::yangyang::YANGYANG;
use super::electro::augusta::AUGUSTA;
use super::electro::buling::BULING;
use super::electro::calcharo::CALCHARO;
use super::electro::hsin::{HSIN_FLARE, HSIN_UNISON};
use super::electro::rebecca::REBECCA;
use super::electro::rover_electro::{ROVER_ELECTRO, ROVER_ELECTRO_MDPS};
use super::electro::suoming::{SUOMING, SUOMING_MDPS};
// use super::electro::waybreaker::WAYBREAKER;
use super::electro::xiangli_yao::XIANGLI_YAO;
use super::electro::yinlin::YINLIN;
use super::fusion::aemeath::{AEMEATH_BURST as AMY_BURST, AEMEATH_RUPTURE as AMY_RUPTURE};
use super::fusion::anna::{ANNA_CONCORD, ANNA_RUPTURE, ANNA_RUPTURE_MDPS};
use super::fusion::brant::{BRANT, BRANT_MDPS};
use super::fusion::changli::CHANGLI;
use super::fusion::denia::{DENIA_BURST, DENIA_STRAIN};
use super::fusion::encore::ENCORE;
use super::fusion::galbrena::GALBRENA;
use super::fusion::jingran::JINGRAN;
use super::fusion::lupa::LUPA;
use super::fusion::mornye::MORNYE;
use super::fusion::mortefi::MORTEFI;
use super::glacio::baizhi::BAIZHI;
use super::glacio::carlotta::CARLOTTA;
use super::glacio::hiyuki::HIYUKI;
use super::glacio::lingyang::LINGYANG;
use super::glacio::lucilla::{LUCILLA, LUCILLA_CHAFE};
use super::glacio::sanhua::SANHUA;
use super::glacio::suisui::SUISUI;
use super::glacio::zhezhi::ZHEZHI;
use super::havoc::camellya::CAMELLYA_123_ALWAYS_OUTRO as CAMELLYA_123_ALWAYS;
use super::havoc::cantarella::CANTARELLA;
use super::havoc::chisa::CHISA;
use super::havoc::danjin::DANJIN;
use super::havoc::phrolova::PHROLOVA;
use super::havoc::roccia::{ROCCIA, ROCCIA_MDPS};
use super::havoc::rover_havoc::{ROVER_HAVOC as HROVER, ROVER_HAVOC_SUB};
use super::havoc::taoqi::TAOQI;
use super::havoc::xuanling::XUANLING;
use super::spectro::jinhsi::JINHSI;
use super::spectro::lily::LILY;
use super::spectro::lucielle::LUCIELLE;
use super::spectro::lucy::LUCY;
use super::spectro::luuk::LUUK;
use super::spectro::lynae::{LYNAE_RUPTURE, LYNAE_STRAIN};
use super::spectro::phoebe::{PHOEBE_ABSOLUTION, PHOEBE_CONFESSION};
use super::spectro::rover_spectro::ROVER_SPECTRO;
use super::spectro::shorekeeper::SHOREKEEPER;
use super::spectro::verina::VERINA;
use super::spectro::zani::ZANI;
use crate::solve::loadout::Loadout;
use crate::solve::search::{Member, product};

// The supports a `..` in a slot adds: the site hides those until asked for.
static INTERCHANGEABLE: [&Loadout; 8] = [&SHOREKEEPER, &MORNYE, &SUISUI, &BULING, &VERINA, &LILY, &BAIZHI, &LUCIELLE];

struct Slot {
    main_dps: bool,
    named: Vec<&'static Loadout>,
    others: &'static [&'static Loadout],
}
macro_rules! slot {
    ($main:ident) => {
        Slot { main_dps: true, named: vec![&$main], others: &[] }
    };
    ([$($one:ident),+]) => {
        Slot { main_dps: false, named: vec![$(&$one),+], others: &[] }
    };
    ([$($one:ident),+, ..]) => {
        Slot { main_dps: false, named: vec![$(&$one),+], others: &INTERCHANGEABLE }
    };
}
macro_rules! teams {
    ($([$a:tt, $b:tt, $c:tt]),+ $(,)?) => {
        vec![$([slot!($a), slot!($b), slot!($c)]),+]
    };
}
pub struct Team {
    pub members: Vec<Member>,
    pub shown: bool,
}
pub static TEAMS: LazyLock<Vec<Team>> = LazyLock::new(|| {
    let mut teams: Vec<Team> = Vec::new();
    for slots in listed() {
        let options = slots.map(|slot| {
            let others = slot.others.iter().filter(|o| !slot.named.iter().any(|n| n.id == o.id));
            let of = |&of: &&'static Loadout| Member { of, main_dps: slot.main_dps };
            let named = slot.named.iter().map(|n| (of(n), true));
            named.chain(others.map(|o| (of(o), false))).collect::<Vec<_>>()
        });
        for team in product(&options) {
            let shown = team.iter().all(|(_, shown)| *shown);
            let members: Vec<Member> = team.into_iter().map(|(member, _)| member).collect();
            let twice =
                |(i, m): (usize, &Member)| members[..i].iter().any(|o| std::ptr::eq(o.of.resonator, m.of.resonator));
            if members.iter().enumerate().any(twice) {
                continue;
            }
            match teams.iter_mut().find(|t| t.members == members) {
                Some(known) => known.shown |= shown,
                None => teams.push(Team { members, shown }),
            }
        }
    }
    // One a `..` fills in gives way to one listed with the same resonators.
    let resonators = |t: &Team| t.members.iter().map(|m| (m.of.resonator.id, m.main_dps)).collect::<Vec<_>>();
    let listed: HashSet<_> = teams.iter().filter(|t| t.shown).map(resonators).collect();
    teams.retain(|t| t.shown || !listed.contains(&resonators(t)));
    teams
});

fn listed() -> Vec<[Slot; 3]> {
    teams! {
        [[LUCIELLE, MORNYE], [SANHUA, LYNAE_RUPTURE], ANNA_RUPTURE_MDPS],
        [[DENIA_BURST, MORNYE, LUCIELLE], [LUPA], ANNA_RUPTURE_MDPS],
        [[MORNYE], [LUCIELLE], ANNA_RUPTURE_MDPS],
        [[LUPA], ANNA_RUPTURE_MDPS, [LYNAE_RUPTURE]],

        [[SHOREKEEPER, ..], [SANHUA], SUOMING_MDPS],
        [[SHOREKEEPER, ..], [JINHSI], SUOMING_MDPS],
        [[MORNYE, LUCIELLE, SHOREKEEPER, ..], [LYNAE_RUPTURE, REBECCA], SUOMING_MDPS],
        [[LUCIELLE, MORNYE, SHOREKEEPER, ..], [ANNA_CONCORD], SUOMING_MDPS],

        [[SHOREKEEPER, ..], [SUOMING], HSIN_UNISON],
        [[LILY], [SUOMING], HSIN_UNISON],
        [[BULING], [SUOMING], HSIN_UNISON],
        [[SUOMING], HSIN_UNISON, [JINHSI]],
        // [[SUOMING], HSIN_UNISON, [SANHUA]], // missing 10 concerto suoming no unison intro
        [[LILY], [JINHSI], HSIN_UNISON],
        [[BULING], [JINHSI], HSIN_UNISON],
        [[SHOREKEEPER, ..], [JINHSI], HSIN_UNISON],

        [[SUISUI, CHISA, ..], [ROVER_ELECTRO, CHISA], HSIN_FLARE],
        [[BAIZHI], [CHISA], HSIN_FLARE],
        [[BULING], [CHISA, ROVER_ELECTRO], HSIN_FLARE],
        [[SUISUI, CHISA, ..], [LYNAE_RUPTURE, REBECCA], HSIN_FLARE],
        [[BULING, CHISA], [LYNAE_RUPTURE, REBECCA], HSIN_FLARE],

        [[MORNYE, LUCIELLE, CHISA, ..], [LYNAE_RUPTURE, REBECCA], ROVER_ELECTRO_MDPS],
        [[MORNYE], [ANNA_RUPTURE], ROVER_ELECTRO_MDPS],
        [[LUCIELLE, CHISA, ..], [ANNA_CONCORD], ROVER_ELECTRO_MDPS],

        [[LUPA], [MORTEFI, BRANT], JINGRAN],
        [[SHOREKEEPER, LUPA, ..], [IUNO, MORTEFI], JINGRAN],
        [[MORNYE, LUPA, ..], [LUPA, REBECCA], JINGRAN],
        [[MORNYE], [LYNAE_RUPTURE], JINGRAN],
        [[MORNYE, LUPA], [ANNA_RUPTURE], JINGRAN],
        [[LUCIELLE], [ANNA_CONCORD], JINGRAN],

        [[MORNYE, CIACCONA, ..], [CIACCONA, JIANXIN], QINGXIAO],
        [[MORNYE, CIACCONA, ..], [LYNAE_STRAIN, MORTEFI, REBECCA, AALTO], QINGXIAO],
        [[MORNYE, CIACCONA, ..], [DENIA_STRAIN, SANHUA], QINGXIAO],
        [[LUCIELLE, ..], [ANNA_CONCORD], QINGXIAO],

        [[SUISUI, CHISA, ..], [MORTEFI, REBECCA, IUNO, CHISA], XUANLING],
        [[SUISUI, CHISA, ..], [PHROLOVA], XUANLING],

        [[MORNYE, ..], [REBECCA], LUCY],
        [[SHOREKEEPER, ..], [REBECCA, MORTEFI], LUCY],

        [[SUISUI], [PHROLOVA], HIYUKI],
        // [[SUISUI], [LINGYANG], HIYUKI],
        [[PHROLOVA], [LUCILLA], HIYUKI],
        // [[SUISUI], [CARLOTTA], HIYUKI],
        // [HIYUKI, [CARLOTTA], [LUCILLA_CHAFE]],
        [[SUISUI, CHISA, ..], [LUCILLA_CHAFE, CHISA, JIANXIN, ROVER_ELECTRO], HIYUKI],
        [[SUISUI, CHISA, MORNYE, ..], [LYNAE_RUPTURE], HIYUKI],
        [[SUISUI, CHISA, LUCIELLE, ..], [ANNA_CONCORD], HIYUKI],
        [[ANNA_RUPTURE], [LYNAE_RUPTURE], HIYUKI],

        // geeek double dont publish
        // [[SHOREKEEPER], [QIUYUAN, LUCILLA], SIGRIKA_DOUBLE],
        // [[LILY], [QIUYUAN, LUCILLA], SIGRIKA_DOUBLE],
        // [[SHOREKEEPER], [QIUYUAN], SIGRIKA_DOUBLE],
        // [[VERINA], [QIUYUAN], SIGRIKA_DOUBLE],

        [[SHOREKEEPER, LILY, ..], [CIACCONA, CANTARELLA, QIUYUAN], SIGRIKA],
        [[SHOREKEEPER, LILY, ..], [LUCILLA /*, WAYBREAKER */], SIGRIKA],
        [[QIUYUAN], [LUCILLA /*, WAYBREAKER */], SIGRIKA],
        [[SHOREKEEPER, LILY, ..], [PHROLOVA], SIGRIKA],
        [[PHROLOVA], [QIUYUAN, LUCILLA /*, WAYBREAKER */], SIGRIKA],
        [[MORNYE, LILY], [LYNAE_RUPTURE], SIGRIKA],
        [[CIACCONA], [QIUYUAN, LUCILLA /*, WAYBREAKER */], SIGRIKA],
        [[SHOREKEEPER, LILY, ..], [ROVER_AERO, AALTO], SIGRIKA],
        [[QIUYUAN], SIGRIKA, [IUNO]],

        [[MORNYE, ..], [SANHUA], LUUK],
        [[MORNYE, ..], [DENIA_STRAIN], LUUK],
        [[MORNYE, ..], [LYNAE_STRAIN], LUUK],
        [[LUCIELLE, ..], [ANNA_CONCORD], LUUK],

        [[MORNYE, LUCIELLE, ..], [LYNAE_RUPTURE, ANNA_RUPTURE], AMY_RUPTURE],
        [[MORNYE, ..], [LUPA], AMY_RUPTURE],
        [[LUPA], [LYNAE_RUPTURE, ANNA_RUPTURE], AMY_RUPTURE],
        [[ANNA_RUPTURE], [LYNAE_RUPTURE], AMY_RUPTURE],
        [[MORNYE], [LUCIELLE], AMY_RUPTURE],

        [[CHISA], [DENIA_BURST], AMY_BURST],
        [[DENIA_BURST], [LYNAE_RUPTURE, LUPA], AMY_BURST],
        [[LUPA], [BRANT], AMY_BURST],
        [[SUISUI, ..], [DENIA_BURST], AMY_BURST],
        [[SUISUI, LUPA, DENIA_BURST, CHISA, ..], [ROVER_ELECTRO], AMY_BURST],
        [[LUPA, DENIA_BURST, CHISA], [LUPA], AMY_BURST],

        [[SHOREKEEPER, LILY, CIACCONA, ..], [MORTEFI, IUNO, CIACCONA, LUCILLA, AALTO /*, WAYBREAKER */], QIUYUAN_MDPS],
        [[MORNYE, CIACCONA, LILY, ..], [REBECCA, LYNAE_RUPTURE], QIUYUAN_MDPS],
        [[SHOREKEEPER, LILY, ..], [PHROLOVA], QIUYUAN_MDPS],

        [[SHOREKEEPER, LUPA, LILY, ..], [QIUYUAN], GALBRENA],
        [[SHOREKEEPER, LILY, ..], [LUCILLA], GALBRENA],
        [[QIUYUAN, LUPA], [LUCILLA /*, WAYBREAKER */], GALBRENA],
        // [[SHOREKEEPER, LILY, ..], [WAYBREAKER], GALBRENA],
        [[PHROLOVA], [QIUYUAN /*, WAYBREAKER */], GALBRENA],

        [[LILY, LUPA, SHOREKEEPER], [PHROLOVA], GALBRENA],
        [[SHOREKEEPER, LUPA, LILY, ..], [MORTEFI, IUNO], GALBRENA],
        [[LUPA], [BRANT], GALBRENA],
        [[MORNYE, LILY, DENIA_BURST, ..], [LUPA], GALBRENA],
        [[MORNYE, LILY, ..], [REBECCA], GALBRENA],
        [[MORNYE, LILY], [LYNAE_RUPTURE], GALBRENA],
        [[LUPA, LILY, LUCIELLE], [ANNA_CONCORD], GALBRENA],
        [[MORNYE], [ANNA_RUPTURE], GALBRENA],

        [[SHOREKEEPER, CIACCONA, ..], [CIACCONA, JIANXIN, AALTO], IUNO_MDPS],
        [[MORNYE, CIACCONA, ANNA_RUPTURE, ..], [LYNAE_RUPTURE], IUNO_MDPS],

        [[SHOREKEEPER, ..], [IUNO, MORTEFI, YINLIN], AUGUSTA],
        [[MORNYE, ..], [REBECCA], AUGUSTA],
        [[MORNYE, ..], [LYNAE_RUPTURE], AUGUSTA],
        [[LUCIELLE, ..], [ANNA_CONCORD], AUGUSTA],

        [PHROLOVA, [JINHSI, QIUYUAN, ROCCIA /*, WAYBREAKER */], [CANTARELLA]],
        [PHROLOVA, [DANJIN, LUCILLA, LYNAE_RUPTURE, ANNA_CONCORD, REBECCA], [CANTARELLA]],
        [PHROLOVA, [ROCCIA], [QIUYUAN]],
        [PHROLOVA, [DANJIN], [QIUYUAN]],
        [PHROLOVA, [ROCCIA], [LUCILLA /*, WAYBREAKER */]],
        [PHROLOVA, [QIUYUAN], [LUCILLA /*, WAYBREAKER */]],
        // [PHROLOVA, [WAYBREAKER], [LUCILLA]],
        [PHROLOVA, [DANJIN], [LUCILLA]],

        [PHROLOVA, [QIUYUAN, ROCCIA], [LYNAE_RUPTURE, ANNA_CONCORD, REBECCA]],
        [PHROLOVA, [DANJIN, LUCILLA], [LYNAE_RUPTURE, ANNA_CONCORD, REBECCA]],
        [PHROLOVA, [ANNA_RUPTURE], [LYNAE_RUPTURE]],

        [PHROLOVA, [SHOREKEEPER, LILY, ..], [QIUYUAN, CANTARELLA /*, WAYBREAKER */]],
        [PHROLOVA, [SHOREKEEPER, LILY, ..], [LUCILLA, DANJIN]],
        [PHROLOVA, [QIUYUAN, ROCCIA], [SHOREKEEPER, LILY, ..]],
        [PHROLOVA, [DANJIN, LUCILLA], [SHOREKEEPER, LILY, ..]],
        [PHROLOVA, [MORNYE, LUCIELLE, ..], [LYNAE_RUPTURE, ANNA_CONCORD, REBECCA]],

        [[SUISUI, CHISA, CIACCONA, ROVER_AERO, ..], [SANHUA, ROVER_AERO, CHISA, AALTO], CARTETHYIA],
        [[SUISUI, ..], [CIACCONA], CARTETHYIA],
        [[CHISA, ROVER_AERO, CIACCONA, LUCIELLE], [ANNA_CONCORD], CARTETHYIA],
        [[CHISA, ROVER_AERO, CIACCONA, LUCIELLE, MORNYE], [LYNAE_RUPTURE], CARTETHYIA],

        [[SHOREKEEPER, CHISA, ..], [ROVER_SPECTRO, PHOEBE_CONFESSION], ZANI],
        [[CIACCONA], [PHOEBE_CONFESSION], ZANI],
        [[CIACCONA, PHOEBE_CONFESSION], [ROVER_SPECTRO], ZANI],

        [[ROVER_SPECTRO, CIACCONA, PHOEBE_CONFESSION], [LYNAE_RUPTURE, MORTEFI, REBECCA, ANNA_CONCORD], ZANI],

        // [[SHOREKEEPER], [SANHUA, ROCCIA], CANTARELLA_MDPS],
        // [[SHOREKEEPER, ..], [SANHUA, ROCCIA], CANTARELLA_MDPS],
        // [[LILY], [SANHUA, ROCCIA], CANTARELLA_MDPS],
        // [[MORNYE], [REBECCA], CANTARELLA_MDPS],
        // [[MORNYE], [LYNAE_RUPTURE], CANTARELLA_MDPS],
        // [[LUCIELLE, ..], [ANNA_CONCORD], CANTARELLA_MDPS],

        [[SHOREKEEPER, DENIA_BURST, ..], [SANHUA], BRANT_MDPS],
        [[MORNYE, DENIA_BURST, ..], [LUPA], BRANT_MDPS],
        [[LUPA], [ANNA_CONCORD], BRANT_MDPS],

        [[SHOREKEEPER, CHISA, ..], [ROVER_SPECTRO, CIACCONA], PHOEBE_ABSOLUTION],
        [[ROVER_SPECTRO, CIACCONA], [LYNAE_RUPTURE, MORTEFI, REBECCA], PHOEBE_ABSOLUTION],
        [[CIACCONA], [ROVER_SPECTRO], PHOEBE_ABSOLUTION],

        [[SHOREKEEPER, ..], [MORTEFI, IUNO], ROCCIA_MDPS],
        [[MORNYE, ..], [REBECCA], ROCCIA_MDPS],
        [[MORNYE], [LYNAE_RUPTURE], ROCCIA_MDPS],

        [[SHOREKEEPER, ..], [ZHEZHI, LUCILLA_CHAFE, YANGYANG, BRANT, TAOQI], CARLOTTA],
        [[MORNYE, ..], [LYNAE_RUPTURE, REBECCA], CARLOTTA],
        [[LUCIELLE, ..], [ANNA_RUPTURE], CARLOTTA],

        [[SHOREKEEPER, ..], [SANHUA, ROCCIA], CAMELLYA_123_ALWAYS],
        [[MORNYE], [LYNAE_RUPTURE], CAMELLYA_123_ALWAYS],
        [[LUCIELLE], [ANNA_CONCORD], CAMELLYA_123_ALWAYS],

        [[SHOREKEEPER, ..], [YINLIN, JIANXIN], XIANGLI_YAO],
        [[MORNYE, ..], [LYNAE_RUPTURE, REBECCA], XIANGLI_YAO],

        [[SHOREKEEPER, ..], [YINLIN], CALCHARO],
        [[MORNYE, ..], [LYNAE_RUPTURE, REBECCA], CALCHARO],

        [[SHOREKEEPER, ..], [CANTARELLA, YINLIN, SUOMING], JINHSI],
        [[LILY], [CANTARELLA, YINLIN, SUOMING], JINHSI],
        [[MORNYE, ..], [LYNAE_RUPTURE], JINHSI],
        [[LILY], [LYNAE_RUPTURE], JINHSI],
        [[MORNYE, ..], [REBECCA], JINHSI],
        [[LILY], [REBECCA], JINHSI],

        [[SHOREKEEPER, ..], [ZHEZHI], JINHSI],
        [[LILY], [ZHEZHI], JINHSI],

        [[DENIA_BURST], [LUPA], CHANGLI],
        [[LUPA], [BRANT], CHANGLI],

        [[SHOREKEEPER, CIACCONA, ..], [MORTEFI, IUNO, CIACCONA, AALTO], JIYAN],
        [[SHOREKEEPER, CIACCONA, ..], [PHROLOVA], JIYAN],
        [[MORNYE, CIACCONA, ..], [REBECCA], JIYAN],
        [[MORNYE], [LYNAE_RUPTURE], JIYAN],

        [[SHOREKEEPER, ..], [SANHUA, ZHEZHI], LINGYANG],
        [[MORNYE, ..], [LYNAE_RUPTURE, REBECCA], LINGYANG],
        [[LUCIELLE, ..], [ANNA_CONCORD], LINGYANG],

        [[SHOREKEEPER, ..], [SANHUA], ENCORE],
        [[MORNYE, DENIA_BURST, ..], [LUPA], ENCORE],
        [[LUCIELLE, LUPA, ..], [ANNA_CONCORD], ENCORE],
        [[LUPA], ENCORE, [BRANT]],

        [[SHOREKEEPER, ..], [ROCCIA, CANTARELLA], HROVER],
        [[SHOREKEEPER, ..], [DANJIN, SANHUA], HROVER],
        [[MORNYE, ..], [LYNAE_RUPTURE, REBECCA], HROVER],
        [[LUCIELLE, ..], [ANNA_CONCORD], HROVER],
        [[SHOREKEEPER, ..], PHROLOVA, [ROVER_HAVOC_SUB]],
    }
}
