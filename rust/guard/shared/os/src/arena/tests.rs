// The arenas counted in a child run of this test binary (`--exact <test>`, one thread): the test process's own threads have made
// their arenas already, and a cap holds only for arenas made after it.

use std::process::{Command, Stdio};

const CHILD: &str = "KARO_LANE_ARENA_CHILD";
const TEST: &str = "arena::tests::the_runner_s_threads_share_at_most_its_capped_arenas";
// Set in the run a test makes of itself alone, so that the run makes no other.
const ALONE: &str = "KARO_ARENA_TEST_ALONE";
const GIVES_BACK: &str = "arena::tests::a_wait_on_a_child_gives_freed_memory_back_first";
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
    let dir = crate::tempdir::TempDir::new("arena-child");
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

// Threads allocating at once under a cap share at most ARENA_MAX arenas. The run with no cap is the control: it shows that the
// count sees more arenas where there are more.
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
    let pin = [1_u8; 64];
    drop(held);
    assert!(super::trim());
    assert_eq!(pin.len(), 64);
}

// A child started through the shared spawn finds its parent's freed memory already given back: 64 MB is allocated and freed below
// a live block, then the child reads the parent's own `RssAnon`. The figure is the whole process's, and so is what the last trim left
// (`LEFT`), so tests running beside this one move both: it is measured in a run of this test alone.
// Asserts MEMORY_BOUGHT_WITH_TIME.waiting_gives_memory_back.
#[test]
fn a_wait_on_a_child_gives_freed_memory_back_first() {
    if std::env::var_os(ALONE).is_none() {
        let ran = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", GIVES_BACK, "--test-threads=1"])
            .env(ALONE, "1")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&ran.stdout);
        // a name that matches no test passes too, with none run
        let passed = ran.status.success() && said.contains("ok. 1 passed");
        assert!(passed, "{said}");
        return;
    }
    let held: Vec<Vec<u8>> = (0..65_536).map(|_| vec![1; 1000]).collect();
    let pin = std::hint::black_box(vec![1_u8; 1000]);
    let before = super::anonymous(&std::fs::read_to_string("/proc/self/statm").unwrap());
    drop(held);
    let script = "grep RssAnon /proc/$PPID/status";
    let out = crate::spawn::output(Command::new("sh").args(["-c", script])).unwrap();
    drop(pin);
    let said = String::from_utf8(out.stdout).unwrap();
    let kb: usize = said.split_whitespace().nth(1).unwrap().parse().unwrap();
    assert!(kb * 1024 + (32 << 20) < before, "{said} of {before}");
}

// A thread whose last look found nothing waits before its next, and one never made looks at once.
#[test]
fn a_look_that_found_nothing_is_not_made_again_at_once() {
    use super::{settle_often, NEXT};
    NEXT.set(None);
    let later = std::time::Instant::now() + std::time::Duration::from_secs(60);
    settle_often();
    NEXT.set(Some(later));
    settle_often();
    assert_eq!(NEXT.get(), Some(later));
}

// What a trim could not give back is not asked for again: only what was freed since is.
// Asserts MEMORY_BOUGHT_WITH_TIME.waiting_gives_memory_back.
#[test]
fn a_trim_is_worth_what_was_freed_since_the_last() {
    use super::{worth, SLACK};
    assert!(worth(SLACK, 0));
    assert!(!worth(SLACK - 1, 0));
    assert!(!worth(SLACK + 5, 6));
    assert!(worth(SLACK + 6, 6));
}

// A process's own pages are its resident ones less those of files; a line that states none counts as none, so nothing is trimmed.
#[test]
fn a_statm_line_states_the_anonymous_pages() {
    assert_eq!(super::anonymous("900 300 100 1 0 200 0\n"), 200 * 4096);
    assert_eq!(super::anonymous("900 100 300 1 0 200 0\n"), 0);
    assert_eq!(super::anonymous("900 300"), 0);
    assert_eq!(super::anonymous(""), 0);
}
