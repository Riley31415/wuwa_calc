use super::gear::Convert;
use super::stats::{Adds, Converts, STATS, split};

// What an outfit adds to a hit: a column holds a stat on each of its mainstats.
// How many numbers vector instructions take at a time, at most.
pub const LANES: usize = 4;

#[derive(Default)]
pub struct Added {
    pub wide: usize,
    // How long a column is, so that none are left over.
    room: usize,
    // A bit for each stat they add to.
    pub stats: u64,
    of: Vec<f64>,
}
impl Added {
    pub fn new(mainstats: &[Adds]) -> Added {
        let (wide, room) = (mainstats.len(), mainstats.len().next_multiple_of(LANES));
        let mut added = Added { wide, room, stats: 0, of: vec![0.0; STATS * room] };
        for (on, adds) in mainstats.iter().enumerate() {
            for &(stat, value) in adds {
                added.stats |= 1 << stat;
                added.of[stat * room + on] += value;
            }
        }
        added
    }
    pub fn column(&self, stat: usize) -> &[f64] {
        &self.of[stat * self.room..][..self.room]
    }
}
// What somebody is paid beside the fight, but for their main stats and substats.
pub struct Extra<'a> {
    pub adds: &'a Adds,
    pub converts: &'a Converts,
}

pub fn each_bit(mut bits: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        let first = (bits != 0).then(|| bits.trailing_zeros() as usize);
        bits &= bits.wrapping_sub(1);
        first
    })
}
// Only those that matter to a hit, in order, those that no main stat or substat has a part in first. A bit for each stat
// that does: `counts`, and what they read.
pub fn reaching(converts: &mut Vec<(&Convert, f64, Option<usize>)>, word: u32, mut counts: u64) -> u64 {
    if converts.is_empty() {
        return counts;
    }
    converts.sort_by_key(|(convert, ..)| (!convert.from.off_echoes(), convert.late));
    converts.reverse();
    converts.retain(|(convert, ..)| {
        let (stat, tag) = convert.to;
        let mut to = [Some(stat), split(stat, tag)].into_iter().flatten();
        let reaches = tag.tags(word) && to.any(|stat| counts & 1 << stat as u64 != 0);
        counts |= if reaches { convert.from.bits() } else { 0 };
        reaches
    });
    converts.reverse();
    counts
}
