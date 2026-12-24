use crate::engine::prelude::*;

// The numbers of one of a resonator's buffs, as wuwa_extract writes them to `import/`.
#[derive(Clone, Copy)]
pub struct Row {
    stats: &'static [StatLine],
    frames: i32,
    stacks: i32,
    expires_by: i32,
    lost_on_swap: bool,
}

const fn row(of: &[(&str, Row)], id: &str) -> Row {
    let mut i = 0;
    while i < of.len() {
        let (a, b) = (of[i].0.as_bytes(), id.as_bytes());
        let mut same = a.len() == b.len();
        let mut k = 0;
        while same && k < a.len() {
            same = a[k] == b[k];
            k += 1;
        }
        if same {
            return of[i].1;
        }
        i += 1;
    }
    panic!("import/ has no such buff")
}

// Its stats are paid for each stack where it has more than one.
pub const fn buff(of: &[(&str, Row)], id: &str) -> Gear {
    let row = row(of, id);
    Gear {
        max_stacks: row.stacks,
        duration: Duration::Frames(row.frames),
        expires_by: row.expires_by,
        stats: row.stats,
        per_stack: row.stacks > 1,
        lost_on_swap: row.lost_on_swap,
        ..BUFF
    }
}

pub const fn line(of: &[(&str, Row)], id: &str) -> StatLine {
    let stats = row(of, id).stats;
    assert!(stats.len() == 1, "a buff of several stats");
    stats[0]
}

include!(concat!(env!("OUT_DIR"), "/buffs.rs"));
