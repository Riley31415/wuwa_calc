use std::{
    alloc::{GlobalAlloc, Layout},
    env,
    ffi::c_void,
    fs,
    hint::black_box,
    ptr::{addr_of_mut, copy_nonoverlapping, null_mut},
    sync::atomic::{
        AtomicBool,
        Ordering::{Acquire, Release},
    },
    time::Instant,
};

use phrololab::{
    resonators::teams::TEAMS,
    site::{self, reach::Reach, states},
    solve::search::Member,
};

#[repr(align(4096))]
struct Page([u8; 4096]);

// How memory is copied goes by how the stack is aligned, and the system starts a stack anywhere.
fn main() {
    let page = Page([0; 4096]);
    black_box(&page.0);
    run();
    black_box(&page.0);
}

#[inline(never)]
fn run() {
    let args: Vec<String> = env::args().skip(1).collect();
    match &args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => listed(),
        ["keys"] => keys(),
        ["ask", file, places @ ..] => asked(file, places),
        [mode, states, places @ ..] => solved(*mode == "time", states, places),
        _ => panic!("count [keys | ask <file> <line>..., solve|time <states> <team>...]"),
    }
}

fn place(at: &str) -> usize {
    at.parse().expect("a place, from 0")
}

fn listed() {
    let of = |m: &Member| format!("{}{}\t{}", m.of.id, if m.main_dps { "m" } else { "" }, m.of.resonator.name);
    TEAMS.iter().for_each(|t| println!("{}", t.members.iter().map(of).collect::<Vec<_>>().join("\t")));
}

// What each team's solves come from, hashed: the same on both sides where a change cannot move them.
fn keys() {
    let teams = TEAMS.iter().map(|t| (&t.members[..], t.shown));
    Reach::new().keys(teams).iter().for_each(|key| println!("{key}"));
}

fn asked(file: &str, places: &[&str]) {
    let requests = fs::read_to_string(file).expect("a file of requests");
    let requests: Vec<&str> = requests.lines().collect();
    places.iter().for_each(|at| println!("{at}\t{}", site::solve(requests[place(at)], &mut |_| ())));
}

fn solved(timed: bool, names: &str, places: &[&str]) {
    let names: Vec<String> = names.split(',').map(String::from).collect();
    let states = states::named(&names).expect("states of the precompute");
    for at in places {
        let (team, started) = (&TEAMS[place(at)], Instant::now());
        let parts = states::solved(&team.members, team.shown, &states);
        if timed {
            println!("{at} {}", started.elapsed().as_secs_f64());
        } else {
            parts.iter().for_each(|(state, p)| println!("{at}\t{state}\t{:?}\t{}\t{}", p.error, p.best, p.solve));
        }
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn VirtualAlloc(at: usize, size: usize, kind: u32, protection: u32) -> *mut c_void;
}

const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const PAGE_READWRITE: u32 = 4;

// Hands out the same addresses each time, so that what goes by an address, as a map by pointers does, goes the same way.
struct Steady;
const START: usize = 1 << 45;
const SPACE: usize = 1 << 40;
const STEP: usize = 1 << 26;
static HELD: AtomicBool = AtomicBool::new(false);
static mut FREE: [*mut u8; 64] = [null_mut(); 64];
static mut NEXT: usize = START;
static mut READY: usize = START;

fn sized(of: Layout) -> usize {
    of.size().max(of.align()).max(64).next_power_of_two()
}

unsafe fn fresh(size: usize) -> *mut u8 {
    unsafe {
        let at = NEXT.next_multiple_of(size);
        if at + size > READY {
            if READY == START && VirtualAlloc(START, SPACE, MEM_RESERVE, PAGE_READWRITE).is_null() {
                return null_mut();
            }
            let more = (at + size - READY).next_multiple_of(STEP);
            if VirtualAlloc(READY, more, MEM_COMMIT, PAGE_READWRITE).is_null() {
                return null_mut();
            }
            READY += more;
        }
        NEXT = at + size;
        at as *mut u8
    }
}

unsafe impl GlobalAlloc for Steady {
    unsafe fn alloc(&self, of: Layout) -> *mut u8 {
        let size = sized(of);
        while HELD.swap(true, Acquire) {}
        let got = unsafe {
            let free = &mut *addr_of_mut!(FREE).cast::<*mut u8>().add(size.trailing_zeros() as usize);
            let got = *free;
            if got.is_null() {
                fresh(size)
            } else {
                *free = *got.cast::<*mut u8>();
                got
            }
        };
        HELD.store(false, Release);
        got
    }

    unsafe fn dealloc(&self, at: *mut u8, of: Layout) {
        while HELD.swap(true, Acquire) {}
        unsafe {
            let free = &mut *addr_of_mut!(FREE).cast::<*mut u8>().add(sized(of).trailing_zeros() as usize);
            *at.cast::<*mut u8>() = *free;
            *free = at;
        }
        HELD.store(false, Release);
    }

    unsafe fn realloc(&self, at: *mut u8, of: Layout, size: usize) -> *mut u8 {
        unsafe {
            let to = Layout::from_size_align_unchecked(size, of.align());
            if sized(to) == sized(of) {
                return at;
            }
            let new = self.alloc(to);
            copy_nonoverlapping(at, new, of.size().min(size));
            self.dealloc(at, of);
            new
        }
    }
}

#[global_allocator]
static STEADY: Steady = Steady;
