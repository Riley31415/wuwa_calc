pub mod buffs;
pub mod bullets;
pub mod cooldowns;
pub mod echoes;
pub mod engine;
pub mod gear;
pub mod resonators;
pub mod site;
pub mod solve;
#[cfg(target_arch = "wasm32")]
mod wasm;
pub mod weapons;

// A row of a table that the data export writes, by its id.
const fn find<T>(rows: &'static [(u64, T)], id: u64) -> Option<&'static (u64, T)> {
    let mut i = 0;
    while i < rows.len() {
        if rows[i].0 == id {
            return Some(&rows[i]);
        }
        i += 1;
    }
    None
}
