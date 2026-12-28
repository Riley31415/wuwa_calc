extern crate self as phrololab;

#[path = "../../rust/src/bench.rs"]
mod bench;
#[allow(dead_code)]
mod engine;

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let start = std::time::Instant::now();
    print!("{}", bench::report(|| start.elapsed().as_nanos() as u64));
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(target_arch = "wasm32")]
mod page {
    #[link(wasm_import_module = "env")]
    unsafe extern "C" {
        safe fn now() -> u64;
        fn say(text: *const u8, len: usize);
    }
    #[unsafe(no_mangle)]
    extern "C" fn bench() {
        let text = crate::bench::report(|| now());
        unsafe { say(text.as_ptr(), text.len()) }
    }
}
