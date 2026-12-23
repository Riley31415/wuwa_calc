use std::cell::RefCell;

use crate::site;

#[link(wasm_import_module = "page")]
unsafe extern "C" {
    fn progress(share: f64);
    fn panicked(text: *const u8, len: usize);
}
thread_local! {
    static ANSWER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

// The page writes its request where `room` says and calls `solve`, then reads the answer at `answer`.
#[unsafe(no_mangle)]
extern "C" fn room(len: usize) -> *mut u8 {
    ANSWER.with_borrow_mut(|all| {
        all.clear();
        all.resize(len, 0);
        all.as_mut_ptr()
    })
}
#[unsafe(no_mangle)]
extern "C" fn answer() -> *const u8 {
    ANSWER.with_borrow(|all| all.as_ptr())
}
#[unsafe(no_mangle)]
extern "C" fn solve() -> usize {
    std::panic::set_hook(Box::new(|info| {
        let text = info.to_string();
        unsafe { panicked(text.as_ptr(), text.len()) }
    }));
    let asked = String::from_utf8(ANSWER.take()).unwrap_or_default();
    let answered = site::solve(&asked, &mut |share| unsafe { progress(share) });
    ANSWER.set(answered.into_bytes());
    ANSWER.with_borrow(Vec::len)
}
