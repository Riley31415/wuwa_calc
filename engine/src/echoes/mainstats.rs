use crate::engine::prelude::*;

macro_rules! mains {
    ($($name:ident = $cost:literal $stat:ident $value:literal $tag:ident),* $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Main { $($name),* }
        impl Main {
            pub const ALL: &[Main] = &[$(Main::$name),*];
            pub const fn cost(self) -> i32 {
                match self { $(Main::$name => $cost),* }
            }
            const fn line(self) -> StatLine {
                match self { $(Main::$name => ($stat, $value, $tag)),* }
            }
        }
    };
}
mains! {
    CR4 = 4 CritRate 22.0 ANY, CD4 = 4 CritDmg 44.0 ANY,
    ATK4 = 4 BonusAtk 33.0 ANY, HP4 = 4 BonusHp 33.0 ANY, DEF4 = 4 BonusDef 41.8 ANY,
    ER3 = 3 ER 32.0 ANY, ATK3 = 3 BonusAtk 30.0 ANY, HP3 = 3 BonusHp 30.0 ANY, DEF3 = 3 BonusDef 38.0 ANY,
    Glacio3 = 3 DmgBonus 30.0 GLACIO, Fusion3 = 3 DmgBonus 30.0 FUSION, Electro3 = 3 DmgBonus 30.0 ELECTRO,
    Aero3 = 3 DmgBonus 30.0 AERO, Spectro3 = 3 DmgBonus 30.0 SPECTRO, Havoc3 = 3 DmgBonus 30.0 HAVOC,
    ATK1 = 1 BonusAtk 18.0 ANY, HP1 = 1 BonusHp 22.8 ANY, DEF1 = 1 BonusDef 18.0 ANY,
}
impl Main {
    pub fn name(self) -> String {
        let name = format!("{self:?}").trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
        if self.cost() == 1 { name.to_lowercase() } else { name }
    }
    // Its own, then what every echo of its cost has.
    pub fn lines(self) -> [StatLine; 2] {
        let (stat, value) = match self.cost() {
            4 => (FlatAtk, 150.0),
            3 => (FlatAtk, 100.0),
            _ => (FlatHp, 2280.0),
        };
        [self.line(), (stat, value, ANY)]
    }
}

// Every way to take `n` of them, in order, repeats allowed.
fn picks(of: &[Main], n: usize) -> Vec<Vec<Main>> {
    if n == 0 {
        return vec![vec![]];
    }
    let from = |i: usize| picks(&of[i..], n - 1).into_iter().map(move |rest| [vec![of[i]], rest].concat());
    (0..of.len()).flat_map(from).collect()
}
// Every 43311, 44111 and, with HP 1-costs, 41111 of these; ER 3-costs the list leaves out go last.
pub fn main_options(options: &[Main]) -> Vec<Vec<Main>> {
    let of = |cost| options.iter().copied().filter(|m| m.cost() == cost).collect::<Vec<_>>();
    let (c4, c3, c1) = (of(4), of(3), of(1));
    let builds = |fours: Vec<Vec<Main>>, threes: Vec<Vec<Main>>, ones: Vec<Vec<Main>>| {
        let mut out = Vec::new();
        for four in &fours {
            for three in &threes {
                out.extend(ones.iter().map(|one| [&four[..], three, one].concat()));
            }
        }
        out
    };
    let none = || vec![vec![]];
    let mut out = builds(picks(&c4, 1), picks(&c3, 2), picks(&c1, 2));
    out.extend(builds(picks(&c4, 2), none(), picks(&c1, 3)));
    if c1.contains(&Main::HP1) {
        out.extend(builds(picks(&c4, 1), none(), picks(&c1, 4)));
    }
    if !c3.contains(&Main::ER3) {
        let mut with_er = picks(&[&c3[..], &[Main::ER3]].concat(), 2);
        with_er.retain(|three| three.contains(&Main::ER3));
        out.extend(builds(picks(&c4, 1), with_er, picks(&c1, 2)));
    }
    out
}
