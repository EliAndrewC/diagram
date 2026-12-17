// The arenas counted in a child run of this test binary (`--exact <test>`, one thread): the test process's own threads have made
// their arenas already, and a cap holds only for arenas made after it.

use std::process::{Command, Stdio};

const CHILD: &str = "L7R_LANE_ARENA_CHILD";
const TEST: &str = "runner::arena::tests::the_runner_s_threads_share_at_most_its_capped_arenas";
// Threads allocating at once, each in an arena of its own where nothing caps them (glibc's default cap is 8 a core).
const THREADS: usize = 8;

extern "C" {
    fn fopen(path: *const std::ffi::c_char, mode: *const std::ffi::c_char)
        -> *mut std::ffi::c_void;
    fn fclose(file: *mut std::ffi::c_void) -> i32;
    fn malloc_info(options: i32, file: *mut std::ffi::c_void) -> i32;
}

// In the child: capped where `mode` is `cap`, THREADS threads holding their allocations at once, then malloc's own account of its
// arenas written to `note`.
fn child(mode: &str, note: &str) {
    if mode == "cap" {
        assert!(super::cap());
    }
    let met = std::sync::Barrier::new(THREADS);
    std::thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                let held: Vec<Vec<u8>> = (0..2_000).map(|i| vec![1; 512 + i % 7]).collect();
                met.wait();
                drop(held);
            });
        }
    });
    let path = std::ffi::CString::new(note).unwrap();
    // SAFETY: a file opened for writing, malloc's report written to it and closed
    unsafe {
        let file = fopen(path.as_ptr(), c"w".as_ptr());
        assert!(!file.is_null());
        malloc_info(0, file);
        fclose(file);
    }
}

// The arenas the child run counted, by `<heap nr=` of its report.
fn arenas_in_a_child(mode: &str) -> usize {
    let dir = l7r_shared::tempdir::TempDir::new("lane-arena-child");
    let note = dir.join("info.xml");
    let ran = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", TEST, "--test-threads=1"])
        .env(CHILD, format!("{mode}:{}", note.display()))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(ran.success(), "{ran}");
    std::fs::read_to_string(&note)
        .unwrap()
        .matches("<heap nr=")
        .count()
}

// 477 T732, RED FIRST: threads allocating at once beside a cap share ARENA_MAX arenas; with no cap each took its own (the
// control, so the count is seen to see arenas at all).
#[test]
fn the_runner_s_threads_share_at_most_its_capped_arenas() {
    if let Some((mode, note)) = std::env::var(CHILD)
        .ok()
        .as_deref()
        .and_then(|v| v.split_once(':'))
    {
        child(mode, note);
        return;
    }
    let free = arenas_in_a_child("none");
    assert!(free > 2, "{free}");
    let capped = arenas_in_a_child("cap");
    assert!(capped <= super::ARENA_MAX as usize, "{capped} of {free}");
}

// Memory a thread freed is given back by a trim.
#[test]
fn a_trim_gives_freed_memory_back() {
    let held: Vec<Vec<u8>> = (0..20_000).map(|i| vec![1; 1_000 + i % 13]).collect();
    // a block above them, so the freed run is no arena top that a free gives back itself
    let pin = vec![1_u8; 64];
    drop(held);
    assert!(super::trim());
    assert_eq!(pin.len(), 64);
}
