use std::collections::HashMap;
use std::rc::Rc;

use super::loadout::{Loadout, Pick};
use super::print::ByParts;
use super::team::tier_past;
use crate::engine::columns::Added;
use crate::engine::stats::{Row, Stat, StatLine};

// A member's main stats and substats on some mainstats, each at some ER, and what they add to a hit by its tags.
#[derive(Default)]
struct Outfit {
    lines: Vec<Vec<StatLine>>,
    by_word: Vec<(u32, Rc<Added>)>,
}
// Everything one member's main stats and substats ever come to, whatever fight they are in.
#[derive(Default)]
pub struct Outfits {
    at: HashMap<(bool, Vec<(usize, usize)>), usize, ByParts>,
    all: Vec<Outfit>,
}
impl Outfits {
    // What they wear on each of those mainstats where a Liberation asks for that much ER, and their constant ER on it.
    pub fn place(
        &mut self,
        of: &'static Loadout,
        pick: Pick,
        need: f64,
        mainstats: impl Iterator<Item = usize>,
    ) -> (usize, Vec<f64>) {
        let bare = pick.bare(of, Stat::ER, |_| true);
        let on = |mainstat| (mainstat, tier_past(&(of, Pick { mainstat, ..pick }), bare, need));
        let (worn, er): (Vec<(usize, usize)>, Vec<f64>) =
            mainstats.map(on).map(|(mainstat, (tier, er))| ((mainstat, tier), er)).unzip();
        let at = *self.at.entry((pick.high_subs, worn)).or_insert_with_key(|(_, worn)| {
            let on = |&(mainstat, tier): &(usize, usize)| Pick { mainstat, ..pick }.echoes(of, tier).collect();
            let lines = worn.iter().map(on).collect();
            self.all.push(Outfit { lines, ..Outfit::default() });
            self.all.len() - 1
        });
        (at, er)
    }
    pub fn mainstats(&self, outfit: usize) -> usize {
        self.all[outfit].lines.len()
    }
    pub fn columns(&mut self, outfit: usize, word: u32) -> Rc<Added> {
        let Outfit { lines, by_word } = &mut self.all[outfit];
        if let Some((_, known)) = by_word.iter().find(|(of, _)| *of == word) {
            return known.clone();
        }
        let adds: Vec<_> = lines.iter().map(|lines| Row::paid(word, lines).adds()).collect();
        let added = Rc::new(Added::new(&adds));
        by_word.push((word, added.clone()));
        added
    }
}
