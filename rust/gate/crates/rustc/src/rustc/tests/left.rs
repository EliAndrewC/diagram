// A crate's test run that leaves a process behind fails by name, and the process is ended (`left.rs`).

use super::*;

mod e2e;

// `marked` over a fake `/proc`: a process holding the run's `TMPDIR` is named; a zombie, one gone mid-read, one whose `TMPDIR` only
// starts with the run's, this process, and an entry that is no pid are not.
// Asserts COMPILER_RUNS_SUPERVISED.leaks_named.
#[test]
fn the_left_processes_are_read_from_proc_by_the_run_s_tmpdir() {
    use super::super::left::marked;
    let dir = scratch("left-proc");
    let proc = dir.join("proc");
    let fake = |pid: &str, state: &str, tmp: &str| {
        let at = proc.join(pid);
        std::fs::create_dir_all(&at).unwrap();
        let stat = format!("{pid} (s h) {state} 1 {}0\n", "0 ".repeat(18));
        std::fs::write(at.join("stat"), stat).unwrap();
        std::fs::write(at.join("environ"), format!("A=1\0TMPDIR={tmp}\0")).unwrap();
        std::fs::write(at.join("cmdline"), "sleep\x005\0").unwrap();
    };
    fake("30", "S", "/t/run");
    fake("31", "Z", "/t/run");
    fake("32", "S", "/t/run-other");
    fake("33", "S", "/t/run");
    std::fs::remove_file(proc.join("33/stat")).unwrap();
    fake("34", "S", "/t/run");
    std::fs::create_dir_all(proc.join("self")).unwrap();
    let found = marked(&proc, Path::new("/t/run"), 34);
    assert_eq!(found, [(30, "pid 30 (sleep 5)".to_owned())]);
}
