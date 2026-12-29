pub mod battlepass;
pub mod broadblade;
pub mod gauntlet;
pub mod pistol;
pub mod rectifier;
mod shared;
pub mod standard;
pub mod sword;

// A weapon's effect at each refinement: `R` is 0 to 4 in the body, buffs and all.
macro_rules! ranks {
    ($r:ident => $effect:block) => {
        [
            {
                const $r: usize = 0;
                $effect
            },
            {
                const $r: usize = 1;
                $effect
            },
            {
                const $r: usize = 2;
                $effect
            },
            {
                const $r: usize = 3;
                $effect
            },
            {
                const $r: usize = 4;
                $effect
            },
        ]
    };
}
pub(crate) use ranks;
