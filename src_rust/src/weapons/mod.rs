pub mod battlepass;
pub mod broadblade;
pub mod gauntlet;
pub mod pistol;
pub mod rectifier;
mod shared;
pub mod standard;
pub mod sword;

// A weapon's gear at each refinement: `R` is 0 to 4 in the body, buffs and all.
macro_rules! ranks {
    ($r:ident => $gear:block) => {
        [
            {
                const $r: usize = 0;
                $gear
            },
            {
                const $r: usize = 1;
                $gear
            },
            {
                const $r: usize = 2;
                $gear
            },
            {
                const $r: usize = 3;
                $gear
            },
            {
                const $r: usize = 4;
                $gear
            },
        ]
    };
}
pub(crate) use ranks;
