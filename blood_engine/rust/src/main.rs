mod bench;

use std::time::Instant;

fn main() {
    let start = Instant::now();
    print!("{}", bench::report(|| start.elapsed().as_nanos() as u64));
}
