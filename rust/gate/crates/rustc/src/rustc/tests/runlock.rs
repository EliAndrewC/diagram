// One run at a time in a target directory.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::json;

use super::{two_crates, world_with};
use crate::checks::scratch;
use crate::rustc::locked_dispatch;
use crate::rustc::runlock::{
    ceiling_of, dirs_of, mutex, run_of, take, Clock, Proc, Taker, Wall, MUTEX, RECORD,
};

// This process: its pid and its start, read as the lock reads them.
pub(super) fn me() -> Proc {
    let pid = u64::from(std::process::id());
    let text = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
    let start = text[text.rfind(')').unwrap() + 1..]
        .split_whitespace()
        .nth(19)
        .unwrap()
        .parse()
        .unwrap();
    Proc { pid, start }
}

// A taker of run `run` in this process, under the live `/proc`, quick to give up.
pub(super) fn taker(run: u64, ceiling_ms: u64) -> Taker {
    Taker {
        proc_root: "/proc".into(),
        run: Proc { pid: run, start: 7 },
        run_what: format!("make run-{run}"),
        me: me(),
        ceiling: Duration::from_millis(ceiling_ms),
        poll: Duration::from_millis(10),
        say_every: Duration::ZERO,
        mutex_s: 5.0,
        clock: Box::new(Wall(Instant::now())),
    }
}

// A clock that moves only when slept on, by the sleep: a wait's lines are counted against the ceiling over the poll, not against how
// long the host took to run them. A wait that never ends reads it past `READS` and panics, so that it does not hang.
#[derive(Default)]
pub(super) struct Stepped {
    at_ns: AtomicU64,
    reads: AtomicU64,
}

const READS: u64 = 100;

impl Clock for Stepped {
    fn now(&self) -> Duration {
        let n = self.reads.fetch_add(1, Ordering::Relaxed);
        assert!(
            n < READS,
            "the wait read the clock {READS} times: it never ended"
        );
        Duration::from_nanos(self.at_ns.load(Ordering::Relaxed))
    }

    fn sleep(&self, d: Duration) {
        self.at_ns
            .fetch_add(u64::try_from(d.as_nanos()).unwrap(), Ordering::Relaxed);
    }
}

// A live member of run `run` written into `dir`'s record: this process, as another run's check would be.
pub(super) fn stage(dir: &Path, run: u64, start: u64) {
    let m = me();
    std::fs::write(
        dir.join(RECORD),
        json!({"members": [{"token": "staged", "pid": m.pid, "start": start, "run": {"pid": run, "start": 7},
            "run_what": "make static", "cmd": "cover", "t": 0.0}]})
        .to_string(),
    )
    .unwrap();
}

// The clock a waiting run sleeps on lets the first run's hold go, and only then can the second join.
struct Frees(Mutex<Option<Box<dyn FnOnce() + Send>>>, Stepped);

impl Clock for Frees {
    fn now(&self) -> Duration {
        self.1.now()
    }

    fn sleep(&self, d: Duration) {
        if let Some(free) = self.0.lock().unwrap().take() {
            free();
        }
        self.1.sleep(d);
    }
}

// Asserts ONE_RUN_IN_A_TARGET_DIRECTORY.checks_take_turns.
#[test]
fn two_runs_in_one_target_directory_take_turns() {
    let dir = scratch("runlock-turns");
    let dirs = [dir.to_path_buf()];
    let record = dir.join(RECORD);
    let members = move || std::fs::read_to_string(&record).unwrap();
    let first: &'static Taker = Box::leak(Box::new(taker(900_001, 0)));
    let held = take(&dirs, first, "lint", &mut |_| {}).ok().unwrap();
    let waiting = members.clone();
    let free = move || {
        // the second run is in its wait, the first alone inside
        let inside = waiting();
        assert!(inside.contains("\"pid\":900001"), "{inside}");
        assert!(!inside.contains("\"pid\":900002"), "{inside}");
        drop(held);
    };
    let second = Taker {
        clock: Box::new(Frees(Mutex::new(Some(Box::new(free))), Stepped::default())),
        ..taker(900_002, 60_000)
    };
    let mut said = Vec::new();
    let held = take(&dirs, &second, "lint", &mut |l| said.push(l.to_owned()));
    assert!(held.is_ok());
    assert_eq!(said.len(), 1, "one look found the first inside: {said:?}");
    let inside = members();
    assert!(inside.contains("\"pid\":900002") && !inside.contains("\"pid\":900001"));
    drop(held);
    // each left the record as it found it
    assert_eq!(members(), r#"{"members":[]}"#);
}

// Asserts ONE_RUN_IN_A_TARGET_DIRECTORY.run_is_outermost_make.
#[test]
fn a_check_of_the_same_run_joins_without_waiting() {
    let dir = scratch("runlock-join");
    stage(&dir, 900_003, me().start);
    let t = taker(900_003, 0);
    let mut said = Vec::new();
    let held = take(&[dir.to_path_buf()], &t, "test-counters", &mut |l| {
        said.push(l.to_owned());
    });
    assert!(held.is_ok());
    assert!(said.is_empty(), "{said:?}");
    let record = std::fs::read_to_string(dir.join(RECORD)).unwrap();
    assert_eq!(record.matches("\"pid\":900003").count(), 2, "{record}");
    drop(held);
    let record = std::fs::read_to_string(dir.join(RECORD)).unwrap();
    assert!(
        record.contains("staged") && record.matches("token").count() == 1,
        "{record}"
    );
}

// Asserts ONE_RUN_IN_A_TARGET_DIRECTORY.checks_take_turns and ONE_RUN_IN_A_TARGET_DIRECTORY.wait_bounded.
#[test]
fn another_runs_holder_is_waited_for_named_and_past_the_ceiling_refused() {
    let dir = scratch("runlock-wait");
    stage(&dir, 900_004, me().start);
    let t = Taker {
        clock: Box::new(Stepped::default()),
        ..taker(900_005, 60)
    };
    let mut said = Vec::new();
    let held = take(&[dir.to_path_buf()], &t, "cover", &mut |l| {
        said.push(l.to_owned());
    });
    let why = held.err().unwrap();
    // a 60 ms ceiling at a 10 ms poll: waited 0, 10, ... 50 ms, a line each at say_every 0, refused at 60
    assert_eq!(said.len(), 6, "said each poll at say_every 0: {said:?}");
    assert!(
        said[0].starts_with("rust-checks: waiting 0 s for "),
        "{}",
        said[0]
    );
    let pid = me().pid;
    let named = format!("held by pid {pid} (`rust cover`), of the run `make static` (pid 900004), since 00:00:00 UTC");
    assert!(said[0].contains(&named), "{}", said[0]);
    assert!(why.starts_with("rust-checks: REFUSED - "), "{why}");
    assert!(
        why.contains("still held after 0 s by pid")
            && karo_gate_rustc_base::refused_by(&why) == Some(900_004),
        "{why}"
    );
}

// The check's run stands in the record for as long as its cargo runs, and is gone from it after.
// Asserts ONE_RUN_IN_A_TARGET_DIRECTORY.checks_take_turns.
#[test]
fn a_check_holds_the_directory_while_its_cargo_runs() {
    let (root, _, _) = two_crates();
    let mut world = world_with(
        &root,
        "d=${0%/*}; read -r l < \"$d/rust-checks-run.json\"; echo \"$l\" > \"$d/seen\"",
    );
    world.no_reuse = true;
    let words = ["lint", "--crate", "rust/a"].map(str::to_owned);
    locked_dispatch(&world, &words, &taker(900_012, 0));
    let seen = std::fs::read_to_string(world.target.join("seen")).unwrap();
    assert!(seen.contains("\"pid\":900012"), "{seen}");
    let record = std::fs::read_to_string(world.target.join(RECORD)).unwrap();
    assert_eq!(record, r#"{"members":[]}"#);
}

// Asserts ONE_RUN_IN_A_TARGET_DIRECTORY.checks_take_turns.
#[test]
fn a_member_whose_process_is_gone_holds_nothing() {
    let dir = scratch("runlock-dead");
    // this pid, but another start: a pid the kernel gave to another process
    stage(&dir, 900_006, me().start + 1);
    let t = taker(900_007, 0);
    assert!(take(&[dir.to_path_buf()], &t, "lint", &mut |_| {}).is_ok());
}

// Asserts ONE_RUN_IN_A_TARGET_DIRECTORY.checks_take_turns and ONE_RUN_IN_A_TARGET_DIRECTORY.wait_bounded.
#[test]
fn a_refusal_is_the_checks_reply_and_a_usage_error_takes_no_lock() {
    let (root, _, _) = two_crates();
    let world = world_with(&root, "exit 0");
    stage(&world.target, 900_008, me().start);
    // waited on (said on stderr) for 30 ms, then refused
    let reply = locked_dispatch(&world, &["dead".to_owned()], &taker(900_009, 30));
    let t = taker(900_009, 0);
    assert_eq!(reply.code, 1);
    assert!(reply.stderr.contains("REFUSED"), "{}", reply.stderr);
    // `test-times` is a check too; a word that is none is the usage, with the holder still there
    let reply = locked_dispatch(
        &world,
        &[
            "test-times".to_owned(),
            "--crate".to_owned(),
            "rust/a".to_owned(),
        ],
        &t,
    );
    assert!(reply.stderr.contains("REFUSED"), "{}", reply.stderr);
    let reply = locked_dispatch(&world, &["nothing".to_owned()], &t);
    assert_eq!(reply.code, 2);
}

// Asserts ONE_RUN_IN_A_TARGET_DIRECTORY.run_is_outermost_make.
#[test]
fn the_run_is_the_outermost_make_above_the_process() {
    let proc_root = scratch("runlock-proc");
    // 50 karo-rust <- 40 sh <- 30 make static <- 20 make done <- 10 bash <- 1
    for (pid, comm, ppid, line) in [
        (50, "karo-rust", 40, "karo-rust\0cover\0"),
        (40, "sh", 30, "sh\0-c\0x\0"),
        (30, "make", 20, "make\0static\0"),
        (20, "make", 10, "make\0NOTE=two words\0done\0"),
        (10, "bash (x)", 1, "bash\0"),
    ] {
        let d = proc_root.join(pid.to_string());
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("comm"), format!("{comm}\n")).unwrap();
        let rest: Vec<String> = (0..20).map(|i| (pid * 100 + i).to_string()).collect();
        std::fs::write(
            d.join("stat"),
            format!("{pid} ({comm}) S {ppid} {}\n", rest[2..].join(" ")),
        )
        .unwrap();
        std::fs::write(d.join("cmdline"), line).unwrap();
    }
    let (run, what) = run_of(&proc_root, 50);
    // a word holding a space is quoted, so the run's target is read past it
    assert_eq!((run.pid, what.as_str()), (20, "make 'NOTE=two words' done"));
    assert_eq!(super::super::phase::run_target(&what, "test"), "done");
    assert_eq!(run.start, 2019);
    // a make's own shell is of the same run; a make is its own outermost one
    assert_eq!(run_of(&proc_root, 40).0.pid, 20);
    assert_eq!(run_of(&proc_root, 20).0.pid, 20);
    // no make above: the process is its own run
    let (run, what) = run_of(&proc_root, 10);
    assert_eq!((run.pid, run.start, what.as_str()), (10, 1019, "bash"));
    // a process with no record is its own run, its start unknown
    let (run, _) = run_of(&proc_root, 99);
    assert_eq!((run.pid, run.start), (99, 0));
}

// Asserts ONE_RUN_IN_A_TARGET_DIRECTORY.checks_take_turns.
#[test]
fn every_directory_a_run_writes_is_taken_once_in_order() {
    let (root, _, _) = two_crates();
    let mut world = world_with(&root, "exit 0");
    assert_eq!(dirs_of(&world), [world.target.clone()]);
    world.target_override = Some("/b".to_owned());
    world.cover_work = Some("/a".into());
    assert_eq!(
        dirs_of(&world),
        ["/a".into(), "/b".into(), world.target.clone()]
    );
    world.cover_work = Some(world.target.clone());
    assert_eq!(dirs_of(&world).len(), 2);
}

// A run given `CARGO_TARGET_DIR` takes that directory as its target, with its run lock and record there and its coverage families under
// it, and the home cache only where none (or an empty one) is given. A test run with a scratch target would otherwise write both files
// under HOME's `.cache/l7r-cargo-target/<tree>/`.
// Asserts ONE_RUN_IN_A_TARGET_DIRECTORY.checks_take_turns.
#[test]
fn a_target_directory_given_is_the_run_s_target() {
    let home = Path::new("/h");
    let cache = Path::new("/h/.cache/l7r-cargo-target/b1");
    assert_eq!(crate::rustc::target_of(home, "b1", None), cache);
    assert_eq!(crate::rustc::target_of(home, "b1", Some("")), cache);
    assert_eq!(
        crate::rustc::target_of(home, "b1", Some("/s/t")),
        Path::new("/s/t")
    );
    // so a run under such a world writes its lock where cargo builds, and nothing under the home cache
    let (root, _, _) = two_crates();
    let mut world = world_with(&root, "exit 0");
    let scratch_target = world.target.join("given");
    world.target = scratch_target.clone();
    world.target_override = Some(scratch_target.display().to_string());
    assert_eq!(dirs_of(&world), [scratch_target]);
}

#[test]
fn a_directory_that_cannot_be_made_or_locked_is_said() {
    let dir = scratch("runlock-bad");
    let file = dir.join("file");
    std::fs::write(&file, "").unwrap();
    let t = taker(900_010, 0);
    let why = take(&[file.join("under")], &t, "lint", &mut |_| {})
        .err()
        .unwrap();
    assert!(why.starts_with("rust-checks: cannot make "), "{why}");
    let why = mutex(&file, 0.1).err().unwrap();
    assert!(why.contains("cannot open the lock record"), "{why}");
    // the record's own lock held elsewhere: said, not waited on forever
    let _other = karo_os::tool::flock_within(&dir.join(MUTEX), 1.0)
        .unwrap()
        .unwrap();
    let why = mutex(&dir, 0.05).err().unwrap();
    assert!(why.contains("was held past 0.05 s"), "{why}");
}

// Asserts ONE_RUN_IN_A_TARGET_DIRECTORY.wait_bounded.
#[test]
fn the_ceiling_is_a_knob_in_seconds() {
    assert_eq!(ceiling_of(Some("90")), Duration::from_secs(90));
    assert_eq!(ceiling_of(Some("soon")), Duration::from_secs(1800));
    assert_eq!(ceiling_of(None), Duration::from_secs(1800));
}

// Asserts ONE_RUN_IN_A_TARGET_DIRECTORY.checks_take_turns.
#[test]
fn a_one_file_format_takes_no_lock_and_never_waits_on_another_run() {
    let (root, _, _) = two_crates();
    let world = world_with(&root, "exit 0");
    crate::write_executable(&world.path_dir.join("rustfmt"), "#!/bin/sh\ncat\n");
    stage(&world.target, 900_010, me().start);
    // another run holds the target directory: a check is refused at once (ceiling 0), the one-file format runs
    let held = locked_dispatch(&world, &["dead".to_owned()], &taker(900_011, 0));
    assert!(held.stderr.contains("REFUSED"), "{}", held.stderr);
    let words = ["format", "--file", "rust/a/src/lib.rs"].map(str::to_owned);
    let done = locked_dispatch(&world, &words, &taker(900_011, 0));
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(done.stdout.contains("already formatted"), "{}", done.stdout);
}

// A fake `/proc` entry: `comm`, its parent, its command line and, where given, its working directory (a link); its start is
// `pid * 100 + 19`, so a lower pid started first.
fn fake_proc(proc_root: &Path, pid: u64, comm: &str, parent: u64, line: &str, cwd: Option<&Path>) {
    let d = proc_root.join(pid.to_string());
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("comm"), format!("{comm}\n")).unwrap();
    let rest: Vec<String> = (0..20).map(|i| (pid * 100 + i).to_string()).collect();
    std::fs::write(
        d.join("stat"),
        format!("{pid} ({comm}) S {parent} {}\n", rest[2..].join(" ")),
    )
    .unwrap();
    std::fs::write(d.join("cmdline"), line).unwrap();
    if let Some(cwd) = cwd {
        std::os::unix::fs::symlink(cwd, d.join("cwd")).unwrap();
    }
}

// A second run of one make command in one tree is refused at once, naming the first. Left to take turns with it step by step, the two
// wait on each other for minutes and read as a deadlock. The first run is not refused, nor a run of another command or in another tree.
// Asserts ONE_RUN_IN_A_TARGET_DIRECTORY.second_same_run_refused.
#[test]
fn a_second_run_of_the_same_make_in_one_tree_is_refused_naming_the_first() {
    let proc_root = scratch("runlock-twin");
    let tree = scratch("runlock-twin-tree");
    let elsewhere = scratch("runlock-twin-else");
    let line = "make\0builder-checks\0CRATE=rust/guard rust/guard/shared\0";
    fake_proc(&proc_root, 30, "make", 1, line, Some(&*tree));
    fake_proc(&proc_root, 60, "make", 1, line, Some(&*tree));
    fake_proc(&proc_root, 70, "make", 1, line, Some(&*elsewhere));
    fake_proc(&proc_root, 80, "make", 1, "make\0rust-test\0", Some(&*tree));
    let target = scratch("runlock-twin-target");
    let dir = target.to_path_buf();
    let of = |pid: u64| {
        let (run, run_what) = run_of(&proc_root, pid);
        Taker {
            proc_root: proc_root.to_path_buf(),
            run,
            run_what,
            ..taker(pid, 0)
        }
    };
    // the second: refused before it joins, the first named with the wait and the stop
    let why = take(&[dir.clone()], &of(60), "test", &mut |_| {})
        .err()
        .expect("the second run is refused");
    assert!(why.starts_with("rust-checks: REFUSED - "), "{why}");
    assert!(
        why.contains("`make builder-checks 'CRATE=rust/guard rust/guard/shared'`")
            && why.contains("pid 30")
            && why.contains("`timeout 170 tail --pid=30 -f /dev/null`")
            && karo_gate_rustc_base::refused_by(&why) == Some(30),
        "{why}"
    );
    assert!(!dir.join(RECORD).exists(), "nothing joined");
    // the first, a run in another tree and a run of another command each take the directory
    for pid in [30, 70, 80] {
        let t = of(pid);
        assert!(
            take(&[dir.clone()], &t, "test", &mut |_| {}).is_ok(),
            "{pid}"
        );
    }
}
