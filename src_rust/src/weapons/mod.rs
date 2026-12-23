pub mod battlepass;
pub mod broadblade;
pub mod gauntlet;
pub mod pistol;
pub mod rectifier;
mod shared;
pub mod standard;
pub mod sword;

// One weapon at each refinement: `R` is 0 to 4 in the body, buffs and all.
macro_rules! ranks {
    ($r:ident => $weapon:block) => {
        [
            {
                const $r: usize = 0;
                $weapon
            },
            {
                const $r: usize = 1;
                $weapon
            },
            {
                const $r: usize = 2;
                $weapon
            },
            {
                const $r: usize = 3;
                $weapon
            },
            {
                const $r: usize = 4;
                $weapon
            },
        ]
    };
}
pub(crate) use ranks;
