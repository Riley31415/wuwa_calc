pub mod fusion;
pub mod glacio;
pub mod spectro;

use crate::solve::loadout::Loadout;

pub static LOADOUTS: &[&Loadout] = &[
    &fusion::encore::ENCORE,
    &glacio::sanhua::SANHUA,
    &spectro::verina::VERINA,
];
pub fn loadout(id: u32) -> Option<&'static Loadout> {
    LOADOUTS.iter().copied().find(|l| l.id == id)
}
