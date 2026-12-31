use std::{
    collections::{BTreeMap, HashMap},
    env, fs,
    io::{BufWriter, Write},
};

use pdb_addr2line::{ContextPdbData, pdb::PDB};

const MARK: &[u8] = b"counts\n";

struct Module {
    start: u64,
    end: u64,
    name: String,
}

fn module(line: &str) -> Module {
    let mut parts = line.splitn(3, ' ');
    let mut part = || parts.next().expect("a module's start, end and path");
    let [start, end] = [part(), part()].map(|at| u64::from_str_radix(at, 16).expect("an address"));
    Module { start, end, name: part().rsplit(['/', '\\']).next().unwrap_or_default().to_lowercase() }
}

fn runs_by_address(body: &[u8]) -> HashMap<u64, u64> {
    let long = |at: usize| u64::from_le_bytes(body[at..at + 8].try_into().unwrap());
    let short = |at: usize| u32::from_le_bytes(body[at..at + 4].try_into().unwrap()) as usize;
    let blocks = long(0) as usize;
    let (spans, counts, addresses) = (16, 16 + 8 * blocks, 16 + 16 * blocks);
    let mut runs = HashMap::new();
    for block in 0..blocks {
        let (count, from, n) = (long(counts + 8 * block), short(spans + 8 * block), short(spans + 8 * block + 4));
        if count > 0 {
            (from..from + n).for_each(|at| *runs.entry(long(addresses + 8 * at)).or_default() += count);
        }
    }
    runs
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let [pdb, program, counts, out] = &args[..] else { panic!("lines <pdb> <program's file name> <counts> <out>") };
    let raw = fs::read(counts).expect("the counts");
    let split = raw.windows(MARK.len()).position(|w| w == MARK).expect("counts written to their end");
    let mut modules: Vec<Module> = String::from_utf8_lossy(&raw[..split]).lines().map(module).collect();
    modules.sort_by_key(|m| m.start);
    let data = PDB::open(fs::File::open(pdb).expect("the program's PDB")).expect("a PDB");
    let data = ContextPdbData::try_from_pdb(data).expect("a PDB with lines");
    let context = data.make_context().expect("a PDB with lines");
    let mut found: BTreeMap<String, BTreeMap<u32, u64>> = BTreeMap::new();
    for (&at, &count) in &runs_by_address(&raw[split + MARK.len()..]) {
        let after = modules.partition_point(|m| m.start <= at);
        let Some(module) = modules[..after].last().filter(|m| at < m.end) else { continue };
        let (file, line) = if module.name == *program {
            let frames = context.find_frames((at - module.start) as u32).expect("lines that can be read");
            let inner = frames.as_ref().and_then(|f| f.frames.first());
            let file = inner.and_then(|f| f.file.as_ref()).map_or("?".into(), |file| file.to_string());
            (file, inner.and_then(|f| f.line).unwrap_or(0))
        } else if module.name == "vcruntime140.dll" {
            // It copies and compares memory for the program. The others start the process, no two times the same.
            (module.name.clone(), 0)
        } else {
            continue;
        };
        *found.entry(file).or_default().entry(line).or_default() += count;
    }
    let mut to = BufWriter::new(fs::File::create(out).expect("a file to write"));
    for (file, lines) in &found {
        writeln!(to, "fl={file}").expect("written");
        lines.iter().for_each(|(line, count)| writeln!(to, "{line} {count}").expect("written"));
    }
    to.flush().expect("written");
}
