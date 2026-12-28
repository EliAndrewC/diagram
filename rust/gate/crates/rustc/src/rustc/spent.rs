// THE PROCESSOR SECONDS OF A STEP'S OWN PROGRAMS (S2558), which its `Phase` line says beside its span as `cpu`: a compile of 40 s that
// used 5 waited for its turn, and one that used 38 was slow. S2551 had the clock alone, 4.24 s quiet and 41.2 s with twelve builders.
//
// WHY NOT THE PROCESS'S OWN COUNT, which `phase.rs`'s `stretch` and the hand-in read: tests run several crates at once and beside a build,
// and a child is added to that count as it ends, so each step would be given its neighbors' too. A program is therefore read as it
// ends, by the thread that waited for it, and a step adds up those its own thread saw end since it began ([`since`]).
//
// WHAT IS COUNTED: the program and every process below it that was waited for - cargo's compilers and their linkers, a test program's
// children. The shared cache has each compile done below cargo (`shared.rs`), so a compile is here whether or not the cache was asked. Not
// counted: a process left behind, and the cache's server, whose own seconds are on the `shared-build` line.

use std::cell::RefCell;
use std::path::Path;
use std::time::SystemTime;

// The clock ticks a second in which `/proc` counts processor time, the same on every Linux this runs on.
// PROCESS: NONE
const TICKS: f64 = 100.0;

thread_local! {
    // The programs this thread waited for: when each had ended, and what it used.
    static ENDED: RefCell<Vec<(SystemTime, f64)>> = const { RefCell::new(Vec::new()) };
}

extern "C" {
    fn waitid(which: i32, id: u32, info: *mut u8, options: i32) -> i32;
}
// PROCESS: NONE - the kernel's own numbers: one process, its exit, and it left unreaped
const P_PID: i32 = 1;
// PROCESS: NONE
const EXITED_UNREAPED: i32 = 0x0100_0004;

// The processor seconds a `/proc/<pid>/stat` says its process and the children it waited for have used; none where it does not say.
pub(super) fn of(stat: &Path) -> Option<f64> {
    let said = std::fs::read_to_string(stat).ok()?;
    // the name in brackets may hold a space; after it the state is the first word, and the four times the twelfth to the fifteenth
    let words = said.rsplit_once(')')?.1.split_whitespace();
    let ticks: Vec<u32> = words.skip(11).take(4).flat_map(str::parse).collect();
    (ticks.len() == 4).then(|| f64::from(ticks.iter().sum::<u32>()) / TICKS)
}

// Waits for this process's child `pid` to end and notes what it used, leaving it for its owner to reap: its `/proc` entry stands till then.
pub(super) fn ended(pid: u32) {
    // the system's info block, 128 bytes, which nothing here reads
    let mut info = [0u64; 16];
    let to = info.as_mut_ptr().cast();
    // SAFETY: waitid(2) writes at most its info block, which `info` holds; it reaps nothing with this option
    while unsafe { waitid(P_PID, pid, to, EXITED_UNREAPED) } != 0
        && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted
    {}
    let used = of(&Path::new("/proc").join(pid.to_string()).join("stat"));
    ENDED.with_borrow_mut(|all| all.extend(used.map(|s| (SystemTime::now(), s))));
}

// The processor seconds of the programs that ended on this thread since `began`; none where none did, which is not 0.
pub(super) fn since(began: SystemTime) -> Option<f64> {
    ENDED.with_borrow(|all| {
        let its = all.iter().filter(|(at, _)| *at >= began).map(|(_, s)| *s);
        its.reduce(|a, b| a + b).map(rounded)
    })
}

// To the hundredth, which is as fine as the ticks are.
pub(super) fn rounded(secs: f64) -> f64 {
    (secs * TICKS).round() / TICKS
}
