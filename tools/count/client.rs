#![no_std]
#![allow(non_upper_case_globals)]
use core::{
    ffi::{CStr, c_char, c_void},
    ptr::{addr_of, addr_of_mut, null, null_mut},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

type P = *mut c_void;

#[link(name = "dynamorio", kind = "raw-dylib")]
unsafe extern "C" {
    fn dr_get_options(id: u32) -> *const c_char;
    fn dr_get_stderr_file() -> P;
    fn dr_open_file(name: *const c_char, mode: u32) -> P;
    fn dr_write_file(file: P, from: *const c_void, n: usize) -> isize;
    fn dr_close_file(file: P);
    fn dr_fprintf(file: P, format: *const c_char, ...) -> isize;
    fn dr_abort();
    fn dr_get_proc_address(module: u64, name: *const c_char) -> u64;
    fn dr_register_module_load_event(f: unsafe extern "C" fn(P, *const Module, bool));
    fn instrlist_first_app(block: P) -> P;
    fn instr_get_next_app(instruction: P) -> P;
    fn instr_get_app_pc(instruction: P) -> u64;
}

type Analysis = unsafe extern "C" fn(P, P, P, bool, bool, *mut usize) -> u32;
type Insertion = unsafe extern "C" fn(P, P, P, P, bool, bool, usize) -> u32;

#[link(name = "drmgr", kind = "raw-dylib")]
unsafe extern "C" {
    fn drmgr_init() -> bool;
    fn drmgr_register_exit_event(f: unsafe extern "C" fn()) -> bool;
    fn drmgr_register_bb_instrumentation_event(a: Analysis, i: Insertion, priority: *const c_void) -> bool;
    fn drmgr_is_first_instr(context: P, instruction: P) -> bool;
}

#[link(name = "drreg", kind = "raw-dylib")]
unsafe extern "C" {
    fn drreg_init(options: *const Registers) -> i32;
}

#[link(name = "drx", kind = "raw-dylib")]
unsafe extern "C" {
    fn drx_init() -> bool;
    fn drx_insert_counter_update(ctx: P, block: P, at: P, slot: i32, counter: *mut u64, by: i32, flags: u32) -> bool;
}

#[link(name = "drwrap", kind = "raw-dylib")]
unsafe extern "C" {
    fn drwrap_init() -> bool;
    fn drwrap_replace(at: u64, with: *const c_void, over: bool) -> bool;
}

#[repr(C)]
struct Registers {
    size: usize,
    slots: u32,
    conservative: bool,
    error: *const c_void,
    no_sum: bool,
}

#[repr(C)]
struct Module {
    start: u64,
    end: u64,
    entry: u64,
    flags: u32,
    names: [*const c_char; 4],
    path: *const c_char,
}

const DR_FILE_WRITE_OVERWRITE: u32 = 0x8;
const DR_FILE_ALLOW_LARGE: u32 = 0x10;
const DR_EMIT_STORE_TRANSLATIONS: u32 = 1;
const SPILL_SLOT_MAX: i32 = 16;
const DRX_COUNTER_64BIT: u32 = 1;

const BLOCKS: usize = 1 << 20;
const ADDRESSES: usize = 1 << 23;
static mut COUNT: [u64; BLOCKS] = [0; BLOCKS];
static mut SPAN: [[u32; 2]; BLOCKS] = [[0; 2]; BLOCKS];
static mut ADDRESS: [u64; ADDRESSES] = [0; ADDRESSES];
static BLOCK_N: AtomicUsize = AtomicUsize::new(0);
static ADDRESS_N: AtomicUsize = AtomicUsize::new(0);
static mut FILE: P = null_mut();

#[unsafe(no_mangle)]
pub static _USES_DR_VERSION_: i32 = 1192;

unsafe fn stopped(why: &CStr) {
    unsafe {
        dr_fprintf(dr_get_stderr_file(), c"%s\n".as_ptr(), why.as_ptr());
        dr_abort();
    }
}

unsafe extern "C" fn analysed(_: P, _: P, block: P, _: bool, _: bool, own: *mut usize) -> u32 {
    unsafe {
        let (mut n, mut instruction) = (0, instrlist_first_app(block));
        while !instruction.is_null() {
            n += 1;
            instruction = instr_get_next_app(instruction);
        }
        let (place, from) = (BLOCK_N.fetch_add(1, Relaxed), ADDRESS_N.fetch_add(n, Relaxed));
        if place >= BLOCKS || from + n > ADDRESSES {
            stopped(c"the program has more code than the counter has room for");
        }
        *addr_of_mut!(SPAN).cast::<[u32; 2]>().add(place) = [from as u32, n as u32];
        instruction = instrlist_first_app(block);
        for at in from..from + n {
            *addr_of_mut!(ADDRESS).cast::<u64>().add(at) = instr_get_app_pc(instruction);
            instruction = instr_get_next_app(instruction);
        }
        *own = place;
    }
    DR_EMIT_STORE_TRANSLATIONS
}

unsafe extern "C" fn inserted(ctx: P, _: P, block: P, at: P, _: bool, _: bool, place: usize) -> u32 {
    unsafe {
        if drmgr_is_first_instr(ctx, at) {
            let counter = addr_of_mut!(COUNT).cast::<u64>().add(place);
            if !drx_insert_counter_update(ctx, block, at, SPILL_SLOT_MAX + 1, counter, 1, DRX_COUNTER_64BIT) {
                stopped(c"a block of code got no counter");
            }
        }
    }
    DR_EMIT_STORE_TRANSLATIONS
}

unsafe extern "C" fn loaded(_: P, module: *const Module, _: bool) {
    unsafe {
        dr_fprintf(FILE, c"%llx %llx %s\n".as_ptr(), (*module).start, (*module).end, (*module).path);
        // The seed of std's hash maps, so that they are walked and probed the same way each time.
        let seed = dr_get_proc_address((*module).start, c"ProcessPrng".as_ptr());
        if seed != 0 && !drwrap_replace(seed, seeded as *const c_void, false) {
            stopped(c"the seed of the hash maps was not held");
        }
    }
}

unsafe extern "C" fn seeded(to: *mut u8, n: usize) -> i32 {
    (0..n).for_each(|at| unsafe { to.add(at).write_volatile(at as u8) });
    1
}

unsafe extern "C" fn left() {
    unsafe {
        let sizes = [BLOCK_N.load(Relaxed), ADDRESS_N.load(Relaxed)];
        dr_fprintf(FILE, c"counts\n".as_ptr());
        dr_write_file(FILE, sizes.as_ptr().cast(), 16);
        dr_write_file(FILE, addr_of!(SPAN).cast(), sizes[0] * 8);
        dr_write_file(FILE, addr_of!(COUNT).cast(), sizes[0] * 8);
        dr_write_file(FILE, addr_of!(ADDRESS).cast(), sizes[1] * 8);
        dr_close_file(FILE);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn dr_client_main(id: u32, _: i32, _: *const *const c_char) {
    let registers =
        Registers { size: size_of::<Registers>(), slots: 1, conservative: false, error: null(), no_sum: false };
    unsafe {
        FILE = dr_open_file(dr_get_options(id), DR_FILE_WRITE_OVERWRITE | DR_FILE_ALLOW_LARGE);
        if FILE.is_null() || !drmgr_init() || !drwrap_init() || !drx_init() || drreg_init(&registers) != 0 {
            stopped(c"the counter did not start");
        }
        dr_register_module_load_event(loaded);
        if !drmgr_register_exit_event(left) || !drmgr_register_bb_instrumentation_event(analysed, inserted, null()) {
            stopped(c"the counter was not taken on");
        }
    }
}

#[panic_handler]
fn panicked(_: &core::panic::PanicInfo) -> ! {
    unsafe { dr_abort() };
    loop {}
}
