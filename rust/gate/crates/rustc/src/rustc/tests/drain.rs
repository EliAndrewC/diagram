// A run ends at its program's exit, not at the end of its output pipe (`drain.rs`).

use std::cell::Cell;
use std::io::Write as _;

use super::super::drain::{ended_by, holders, Reader, HELD};
use super::procs::{holds, link, process};
use super::*;

// What a program writes past a pipe's buffer, and its exit code, all come back, and a run whose pipes end names nothing.
// Asserts COMPILER_RUNS_SUPERVISED.pipes_drained.
#[test]
fn a_run_reads_past_the_pipe_s_buffer_and_keeps_the_exit_code() {
    let ran = run(
        "sh",
        &own(&[
            "-c",
            "head -c 300000 /dev/zero | tr '\\0' x; echo e >&2; exit 3",
        ]),
        &BTreeMap::new(),
    );
    assert!(ran.code == 3 && ran.stdout.len() == 300_000 && ran.stderr == "e\n");
}

// A run killed by a signal has no exit code, and is a failure.
// Asserts COMPILER_RUNS_SUPERVISED.pipes_drained.
#[test]
fn a_run_killed_by_a_signal_fails() {
    let ran = run("sh", &own(&["-c", "kill -9 $$"]), &BTreeMap::new());
    assert_eq!(ran.code, 1);
}

// A run's two pipes, the program's standard error ended and its output still open at the end given back.
fn pipes() -> (Reader, Reader, std::io::PipeWriter) {
    let ((out, open), (err, ended)) = (std::io::pipe().unwrap(), std::io::pipe().unwrap());
    drop(ended);
    (Reader::start(out), Reader::start(err), open)
}

// `ended_by` with no wait of its own, who holds a pipe answered by `holders`.
fn read(out: &Reader, err: &Reader, holders: &dyn Fn(&[u64]) -> Vec<String>) -> (String, String) {
    let none = std::time::Duration::ZERO;
    ended_by("x", (out, err), (none, none), holders)
}

// A pipe still open past the drain that no other process holds is a late reader, never a leak: the run waits for its end, every byte
// read, and names nothing. The last bytes here are written only once the run has asked who holds the pipe; a holder found once and not
// again is none, a spawn's child caught between its exec and the drop of what it copied.
// Asserts COMPILER_RUNS_SUPERVISED.pipes_drained.
#[test]
fn a_late_reader_with_no_holder_is_waited_for_not_cut() {
    for seen_once in [false, true] {
        let (out, err, open) = pipes();
        let (open, asked) = (Cell::new(Some(open)), Cell::new(0));
        let (stdout, stderr) = read(&out, &err, &|_| {
            asked.set(asked.get() + 1);
            if seen_once && asked.get() == 1 {
                return vec!["pid 7 (a)".to_owned()];
            }
            let mut last = open.take().unwrap();
            last.write_all(b"late\n").unwrap();
            Vec::new()
        });
        assert!(stdout == "late\n" && stderr.is_empty(), "{stderr}");
        assert_eq!(asked.get(), 1 + i32::from(seen_once));
    }
}

// A pipe another process holds, found twice, is cut: what was read is taken and the holder named, the pipe's end not waited for.
// Asserts COMPILER_RUNS_SUPERVISED.pipes_drained.
#[test]
fn a_pipe_another_process_holds_is_cut_and_its_holder_named() {
    let (out, err, mut open) = pipes();
    open.write_all(b"said\n").unwrap();
    let seen = out.seen();
    let read_in = || seen.lock().unwrap().len() == 5;
    let five = std::time::Duration::from_secs(5);
    assert!(karo_base::poll::until(five, five / 5000, read_in));
    let (stdout, stderr) = read(&out, &err, &|_| vec!["pid 7 (sleep 30)".to_owned()]);
    assert_eq!(stdout, "said\n");
    assert!(
        stderr.starts_with(HELD)
            && stderr.contains("x exited, but its output is still held by pid 7 (sleep 30)"),
        "{stderr}"
    );
    drop(open);
}

// Who holds a pipe, read from a `/proc` of the test's own: any other process with a descriptor on it, but for a child of this process
// that still runs this program, which has forked and not yet exec'd and holds a copy of every descriptor here until it does. A child
// that runs another program, and a process of this program's that is no child, are holders.
// Asserts COMPILER_RUNS_SUPERVISED.pipes_drained.
#[test]
fn a_child_of_this_process_between_its_fork_and_its_exec_is_no_holder() {
    let proc = scratch("drain-proc");
    let (mine, other) = (Path::new("/bin/checks"), Path::new("/bin/sleep"));
    for (pid, comm, parent, exe, pipe) in [
        (10, "checks", 1, mine, "pipe:[5]"),
        (11, "checks", 10, mine, "pipe:[5]"),
        (12, "sleep", 10, other, "pipe:[5]"),
        (13, "checks", 1, mine, "pipe:[6]"),
        (14, "sleep", 1, other, "pipe:[77]"),
    ] {
        let at = process(&proc, pid, comm, parent);
        link(&at, "exe", exe);
        holds(&at, 1, Path::new(pipe), "");
    }
    std::fs::create_dir_all(proc.join("sys")).unwrap();
    assert_eq!(
        holders(&proc, &[5, 6], 10),
        ["pid 12 (sleep 30)", "pid 13 (checks 30)"]
    );
}
