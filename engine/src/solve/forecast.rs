use super::search::product;

// How many times each effect of two is worked out again from what the others leave.
const SWEEPS: usize = 2;
// The same for those of three. In one sweep, what the last of them are due has already gone to the first.
const SWEEPS_OF_THREE: usize = 5;
// How many teams without an effect of three count beside those that show it.
const DISBELIEF: f64 = 3.0;
// How much more a team may deal, of its logarithm, for each three that were in one fight so far. By fights, not by teams:
// all teams of a fight go the same way, so together they show a three only once.
const DOUBT: f64 = 0.005;

// Which of a member's ways to dress it is, and at which of their prices.
pub type Worn = [usize; 2];

// What a team would deal, by those played so far. Damage is close to a product, so its logarithm is taken for a sum of
// effects: one for each two of the members' ways to dress and prices, and a smaller one for each three.
pub struct Forecast {
    counts: Vec<Worn>,
    twos: Vec<Interaction>,
    threes: Vec<Interaction>,
    // What the effects of two leave of each team played.
    left: Vec<f64>,
    // The number of the fight whose teams are noted, from 1.
    fight: u32,
}
// Builds to ask about, every team of one of each member's.
pub struct Asked {
    // For each effect, each member and each of theirs, where in the lists of the effect it is: the sum over the members.
    places: Vec<Vec<Vec<u32>>>,
    // The same for each effect of three, where some are in one place only once.
    apart: Vec<Vec<Vec<u32>>>,
    // The same for the prices of a team.
    prices: Vec<Vec<u32>>,
}
struct Interaction {
    // Members, which part of what they wear, and how far apart two of those are in the lists below.
    of: Vec<(usize, usize, usize)>,
    size: Vec<f64>,
    count: Vec<f64>,
    // How many fights had each, and which was the last.
    fights: Vec<f64>,
    last: Vec<u32>,
    // The most each could well be.
    most: Vec<f64>,
    // Where each team played has it.
    at: Vec<u32>,
}
impl Interaction {
    fn new(of: &[(usize, usize)], counts: &[Worn]) -> Interaction {
        let mut all = 1;
        let step = |&(who, part): &(usize, usize)| {
            let step = all;
            all *= counts[who][part];
            (who, part, step)
        };
        let of = of.iter().map(step).collect();
        let none = vec![0.0; all];
        Interaction {
            of,
            size: none.clone(),
            count: none.clone(),
            fights: none.clone(),
            last: vec![0; all],
            most: none,
            at: Vec::new(),
        }
    }
    fn place(&self, team: &[Worn]) -> usize {
        self.of.iter().map(|&(who, part, step)| team[who][part] * step).sum()
    }
    fn note(&mut self, team: &[Worn], fight: u32) -> usize {
        let at = self.place(team);
        self.count[at] += 1.0;
        if self.last[at] != fight {
            self.last[at] = fight;
            self.fights[at] += 1.0;
        }
        self.at.push(at as u32);
        at
    }
    fn places(&self, group: &[Vec<Worn>]) -> Vec<Vec<u32>> {
        let place = |who: usize, worn: &Worn| {
            let own = self.of.iter().filter(|(of, ..)| *of == who);
            own.map(|&(_, part, step)| (worn[part] * step) as u32).sum()
        };
        group.iter().enumerate().map(|(who, own)| own.iter().map(|worn| place(who, worn)).collect()).collect()
    }
    fn is_of(&self, who: usize) -> bool {
        self.of.iter().any(|(of, ..)| *of == who)
    }
    // How many of those in a group no team had yet.
    fn unseen(&self, apart: &[Vec<u32>]) -> usize {
        let [first @ .., last] = apart else { return 0 };
        let from = product(first).into_iter().map(|on| on.into_iter().sum::<u32>());
        from.map(|from| last.iter().filter(|&place| self.count[(from + place) as usize] == 0.0).count()).sum()
    }
}
impl Forecast {
    // `counts`: how many ways and prices each member has.
    pub fn new(counts: &[Worn]) -> Forecast {
        let parts: Vec<(usize, usize)> = (0..counts.len()).flat_map(|who| [(who, 0), (who, 1)]).collect();
        let (mut twos, mut threes) = (Vec::new(), Vec::new());
        for a in 0..parts.len() {
            for b in 0..a {
                twos.push(Interaction::new(&[parts[a], parts[b]], counts));
                threes.extend((0..b).map(|c| Interaction::new(&[parts[a], parts[b], parts[c]], counts)));
            }
        }
        Forecast { counts: counts.to_vec(), twos, threes, left: Vec::new(), fight: 0 }
    }
    fn effects(&self) -> impl Iterator<Item = &Interaction> {
        self.twos.iter().chain(&self.threes)
    }
    pub fn ask(&self, group: &[Vec<Worn>]) -> Asked {
        let price = |(who, own): (usize, &Vec<Worn>)| {
            let step: usize = self.counts[who + 1..].iter().map(|[_, prices]| prices).product();
            own.iter().map(|[_, price]| (price * step) as u32).collect()
        };
        let places: Vec<Vec<Vec<u32>>> = self.effects().map(|effect| effect.places(group)).collect();
        let mut apart = places[self.twos.len()..].to_vec();
        for own in apart.iter_mut().flatten() {
            own.sort_unstable();
            own.dedup();
        }
        Asked { places, apart, prices: group.iter().enumerate().map(price).collect() }
    }
    // What is noted from here on comes from another fight.
    pub fn next_fight(&mut self) {
        self.fight += 1;
    }
    pub fn note(&mut self, team: &[Worn], dps: f64) {
        let mut left = dps.max(1.0).ln();
        for effect in &mut self.twos {
            let at = effect.note(team, self.fight);
            left -= effect.size[at];
        }
        for effect in &mut self.threes {
            effect.note(team, self.fight);
        }
        self.left.push(left);
    }
    pub fn fit(&mut self) {
        for _ in 0..SWEEPS {
            share(&mut self.twos, &mut self.left, 0.0);
        }
        self.threes.iter_mut().for_each(|effect| effect.size.fill(0.0));
        let mut left = self.left.clone();
        for _ in 0..SWEEPS_OF_THREE {
            share(&mut self.threes, &mut left, DISBELIEF);
        }
        for effect in &mut self.twos {
            effect.most.clone_from(&effect.size);
        }
        for effect in &mut self.threes {
            let most = effect.size.iter().zip(&effect.fights).map(|(size, fights)| size + DOUBT / fights);
            effect.most = most.collect();
        }
    }
    pub fn unseen(&self, asked: &Asked) -> usize {
        self.threes.iter().zip(&asked.apart).map(|(effect, apart)| effect.unseen(apart)).sum()
    }
    // How far any of these could well come above what is known at its price, of the logarithm of both: no end to it where
    // three of its parts were in no team yet.
    pub fn above(&self, asked: &Asked, known: &[f64]) -> f64 {
        let last = asked.prices.len() - 1;
        let count = |who: usize| asked.prices[who].len();
        let effects: Vec<(&Interaction, &Vec<Vec<u32>>)> = self.effects().zip(&asked.places).collect();
        let add = |line: &mut [f64], (effect, places): (&Interaction, &Vec<Vec<u32>>), from: u32| {
            let most = &effect.most[from as usize..];
            line.iter_mut().zip(&places[last]).for_each(|(sum, &place)| *sum += most[place as usize]);
        };
        // What has to do with no more than one member before the last is the same whatever the others wear.
        let before = |effect: &Interaction| (0..last).filter(|&who| effect.is_of(who)).count();
        let (few, many): (Vec<_>, Vec<_>) = effects.into_iter().partition(|(effect, _)| before(effect) < 2);
        let line = |who: usize, own: usize| {
            let mut line = vec![0.0; count(last)];
            for &(effect, places) in &few {
                if effect.is_of(who) || who == 0 && before(effect) == 0 {
                    add(&mut line, (effect, places), places[who][own]);
                }
            }
            line
        };
        let lines: Vec<Vec<Vec<f64>>> =
            (0..last).map(|who| (0..count(who)).map(|own| line(who, own)).collect()).collect();
        let mut above = f64::NEG_INFINITY;
        let mut sum = vec![0.0; count(last)];
        for on in product(&(0..last).map(|who| (0..count(who)).collect()).collect::<Vec<_>>()) {
            sum.fill(0.0);
            for (who, &own) in on.iter().enumerate() {
                sum.iter_mut().zip(&lines[who][own]).for_each(|(sum, more)| *sum += more);
            }
            let from = |places: &[Vec<u32>]| on.iter().zip(places).map(|(&own, places)| places[own]).sum::<u32>();
            many.iter().for_each(|&(effect, places)| add(&mut sum, (effect, places), from(places)));
            let known = &known[from(&asked.prices) as usize..];
            for (sum, &price) in sum.iter().zip(&asked.prices[last]) {
                above = above.max(sum - known[price as usize]);
            }
        }
        above
    }
}
// Moves from `left` to each effect what is alike in the teams that have it, one effect after the other.
fn share(effects: &mut [Interaction], left: &mut [f64], disbelief: f64) {
    let mut last: Option<(&[u32], Vec<f64>)> = None;
    for effect in effects {
        let mut more = vec![0.0; effect.size.len()];
        if let Some((at, gone)) = &last {
            for ((left, &at), &was) in left.iter_mut().zip(&effect.at).zip(*at) {
                *left -= gone[was as usize];
                more[at as usize] += *left;
            }
        } else {
            effect.at.iter().zip(&*left).for_each(|(&at, left)| more[at as usize] += left);
        }
        for ((more, count), size) in more.iter_mut().zip(&effect.count).zip(&effect.size) {
            *more = (*more - disbelief * size) / (count + disbelief).max(1.0);
        }
        effect.size.iter_mut().zip(&more).for_each(|(size, more)| *size += more);
        last = Some((&effect.at, more));
    }
    if let Some((at, gone)) = last {
        left.iter_mut().zip(at).for_each(|(left, &at)| *left -= gone[at as usize]);
    }
}
