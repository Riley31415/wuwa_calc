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

type Table = &'static [(&'static str, Row)];

const fn row(of: Table, id: &str) -> Row {
    at(of, id).1
}
const fn at(of: Table, id: &str) -> &'static (&'static str, Row) {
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
            return &of[i];
        }
        i += 1;
    }
    panic!("import/ has no such buff")
}

// Its stats are paid for each stack where it has more than one.
pub const fn buff(of: Table, id: &str) -> Gear {
    let (id, row) = at(of, id);
    Gear {
        rows: std::slice::from_ref(id),
        max_stacks: row.stacks,
        duration: Duration::Frames(row.frames),
        expires_by: row.expires_by,
        stats: row.stats,
        per_stack: row.stacks > 1,
        lost_on_swap: row.lost_on_swap,
        ..BUFF
    }
}

pub const fn line(of: Table, id: &str) -> StatLine {
    let stats = row(of, id).stats;
    assert!(stats.len() == 1, "a buff of several stats");
    stats[0]
}

// The first of them, where all of them last alike.
pub const fn alike(of: Table, ids: &[&str]) -> Gear {
    let one = row(of, ids[0]);
    let mut i = 1;
    while i < ids.len() {
        let other = row(of, ids[i]);
        assert!(one.frames == other.frames && one.stacks == other.stacks, "they don't last alike");
        assert!(one.expires_by == other.expires_by && one.lost_on_swap == other.lost_on_swap, "they don't go alike");
        i += 1;
    }
    buff(of, ids[0])
}
// Several of a resonator's buffs that come and go together, as one.
#[macro_export]
macro_rules! buffs {
    ($of:ident, $($id:literal),+) => {
        Gear { rows: rows(&[$($id),+]), stats: &[$($crate::buffs::line($of, $id)),+], ..$crate::buffs::alike($of, &[$($id),+]) }
    };
}

include!(concat!(env!("OUT_DIR"), "/buffs.rs"));
