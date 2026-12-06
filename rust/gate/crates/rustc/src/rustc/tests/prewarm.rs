//! The pre-warm of a pool tree (feature 451 T316): the test builds of the crates the commits since a handout moved, asked as a real
//! run asks them; ended by a real run in its tree and starting nothing while no slot is spare, each only once the build in flight
//! is done - a build is never cut (feature 451 T336) - never in the slots' queue, off at `L7R_PREWARM=0`, one a tree, and exit 0
//! whatever cargo said.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use super::alone::{fixture, lane_world, put, since as slot_lines};
use super::lint::{both_held, lint, passes_of, SMALL};
use super::phases::phases;
use super::runlock::{me, stage};
use super::slot::quick;
use super::{answer, calls, kept_crates, world_with, World};
use crate::checks::scratch;
use crate::rustc::kept::alone::DIR;
use crate::rustc::prewarm::{run, Knobs, STEP};
use crate::rustc::runlock::RECORD;
use crate::rustc::slot::{spare, take, Slots};
use l7r_shared::tempdir::TempDir;

pub(super) fn git(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// Two crates in a repository, `b` building on `a`, committed; then `edited`'s library changed and committed. The first commit comes
/// back: what a handout would name as `--since`.
pub(super) fn moved_tree(edited: &str) -> (TempDir, String) {
    let (root, _, b) = kept_crates();
    std::fs::write(&b, "[package]\n[dependencies]\na = { path = \"../a\" }\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "one"]);
    let since = git(&root, &["rev-parse", "HEAD"]);
    std::fs::write(root.join(format!("rust/{edited}/src/lib.rs")), "//! y\n").unwrap();
    std::fs::write(root.join("notes.md"), "a note\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "two"]);
    (root, since)
}

/// A ceiling no load reaches before the pre-warm asks its first build (468 T262): its clock starts before its first look at the tree, so
/// 50 ms passed with no build asked under the correctness tier's load (check-1365) and `until_calls` waited out its minute. A test of
/// the ceiling passing mid-build sleeps it out after the first build is seen asked, so it has passed before that build ends.
const CEILING_MS: u64 = 2_000;

pub(super) fn knobs(ceiling_ms: u64) -> Knobs {
    Knobs {
        poll: Duration::from_millis(10),
        ceiling: Duration::from_millis(ceiling_ms),
        proc_root: PathBuf::from("/proc"),
        lock_s: 30.0,
        hung: Duration::from_secs(60),
        // no stranded build is swept from the machine's real `/proc` by a test (470 T84; `prewarm_stranded.rs` sweeps its own)
        strays: PathBuf::new(),
    }
}

/// A slot taken by a later compile while the pre-warm's build is in flight, waited for `secs` at most.
fn third(slots: &Slots, secs: u64) -> Option<crate::rustc::slot::Hold> {
    let slots = Slots {
        ceiling: Duration::from_secs(secs),
        ..quick(&slots.dir, slots.count)
    };
    take(&slots, "a third compile\n", &mut |_| {}).hold
}

pub(super) fn since(commit: &str) -> Vec<String> {
    vec!["--since".to_owned(), commit.to_owned()]
}

/// The builds asked of the fake cargo (its `--version`, which a key reads, left out).
pub(super) fn builds(world: &World) -> Vec<String> {
    let all = calls(world);
    all.into_iter().filter(|c| c.starts_with("test")).collect()
}

/// The fake cargo's calls so far, waited for until there are `n` (a bound no load reaches).
pub(super) fn until_calls(world: &World, n: usize) {
    let began = Instant::now();
    while builds(world).len() < n {
        assert!(began.elapsed().as_secs() < 60);
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The codes of the tree's `prewarm` phase lines.
fn codes(root: &Path) -> Vec<i64> {
    phases(root)
        .iter()
        .filter(|l| l["step"] == STEP)
        .map(|l| l["code"].as_i64().unwrap())
        .collect()
}

/// Is the one slot under `dir` let go? Asked of a taker that waits, a minute at most: a slot just let go can read held for a moment, a
/// child another test's thread is starting holding a copy of its open file until its exec (`slot.rs`) - so a bare `spare` straight
/// after a pre-warm failed once inside a batch gate's coverage run (451 T424), where a hold never let go still fails here.
fn let_go(dir: &Path) -> bool {
    let slots = Slots {
        ceiling: Duration::from_secs(60),
        ..quick(dir, 1)
    };
    take(&slots, "a later run\n", &mut |_| {}).hold.is_some()
}

/// A fake cargo that stays in a build for as long as `slow` lies beside it - for 30 s at most, so a test that fails before it
/// removes the file ends red instead of holding the suite (it held a batch's checks for 9 minutes on 2026-11-26).
pub(super) const SLOW: &str =
    "i=0\n[ \"$1\" = test ] && while [ -f \"$(dirname \"$0\")/slow\" ] && [ $i -lt 600 ]; do sleep 0.05; i=$((i+1)); done\nexit 0";

/// `SLOW`'s `slow` file, laid beside it and removed when this drops - by the test where its build should end, or by the unwind of an
/// assertion failed inside a `std::thread::scope`, which drops the scope's locals before the scope joins the pre-warm run. Laid
/// inside the scope's closure, so a red test frees the stand-in within one poll: the old shape, `slow` removed by a line after the
/// assertions, left the joined run waiting on each build's 600 polls (69.9 s for one red at load 17, 451 T454).
pub(super) struct Slow(PathBuf);

impl Slow {
    pub(super) fn lay(world: &World) -> Slow {
        let file = world.target.join("slow");
        std::fs::write(&file, "").unwrap();
        Slow(file)
    }
}

impl Drop for Slow {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn the_moved_crates_test_builds_are_asked_as_a_real_run_asks_them_a_crate_before_its_dependents() {
    // only `b` moved: `a`, which builds from nothing of it, is left alone
    let (root, from) = moved_tree("b");
    let world = world_with(&root, "exit 0");
    let done = run(&world, &since(&from), &knobs(60_000));
    assert_eq!(done.code, 0);
    assert!(
        done.stdout.starts_with(&format!(
            "prewarm: 1 crate(s) whose build moved since {from}\n"
        )),
        "{}",
        done.stdout
    );
    assert!(done
        .stdout
        .contains("prewarm: rust/b - its test build is warm ("));
    let b = root.join("rust/b/Cargo.toml");
    let asked = format!(
        "test --no-run --quiet --message-format=json-render-diagnostics --manifest-path {}",
        b.display()
    );
    assert_eq!(builds(&world), [asked.clone()]);
    // one phase line a build - the test build's, then each lint pass's (451 T411) - its step and crate named: never a `build`,
    // which the readers book as the task's compile
    let lines = phases(&root);
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert_eq!(
        (&lines[0]["step"], &lines[0]["crates"][0], &lines[0]["code"]),
        (&STEP.into(), &"rust/b".into(), &0.into())
    );
    // `a` moved: `b` builds from it, so both, `a` first
    let (root, from) = moved_tree("a");
    let world = world_with(&root, "exit 0");
    let done = run(&world, &since(&from), &knobs(60_000));
    let a = root.join("rust/a/Cargo.toml");
    assert!(done.stdout.starts_with("prewarm: 2 crate(s)"));
    assert_eq!(
        builds(&world),
        [
            format!(
                "test --no-run --quiet --message-format=json-render-diagnostics --manifest-path {}",
                a.display()
            ),
            format!(
                "test --no-run --quiet --message-format=json-render-diagnostics --manifest-path {}",
                root.join("rust/b/Cargo.toml").display()
            )
        ]
    );
}

/// The pre-warm's build in flight has gone on for a while with nothing written of it: no phase line, so no cut.
pub(super) fn still_building(root: &Path) {
    std::thread::sleep(Duration::from_millis(150));
    assert!(codes(root).is_empty(), "{:?}", codes(root));
}

#[test]
fn a_real_run_in_its_tree_ends_it_once_the_build_in_flight_is_done() {
    let (root, from) = moved_tree("a");
    let world = world_with(&root, SLOW);
    let done = std::thread::scope(|s| {
        let slow = Slow::lay(&world);
        let going = s.spawn(|| run(&world, &since(&from), &knobs(60_000)));
        // cargo is in the first crate's build when a run of the checks joins the tree's record: the build is not cut (a rustc
        // killed mid-write leaves a session no later build links from, feature 451 T336)
        until_calls(&world, 1);
        stage(&world.target, 4242, me().start);
        still_building(&root);
        drop(slow);
        going.join().unwrap()
    });
    assert_eq!(done.code, 0);
    let said = &done.stdout;
    let after = " s of it finishing after a run started, no slot was spare or the ceiling passed)\nprewarm: a run of the checks started in this tree and has the build from here - 1 crate(s) left to it, and 4 lint pass(es) with them\n";
    assert!(
        said.contains("prewarm: rust/a - its test build is warm ("),
        "{said}"
    );
    assert!(said.contains(after), "{said}");
    // the build ended as cargo ended it, and the second crate was never asked
    assert_eq!(builds(&world).len(), 1);
    assert_eq!(codes(&root), [0]);
    // and one started while a run is at work asks cargo nothing - `a`, kept warm by the first (468 T237), not counted as left
    let again = run(&world, &since(&from), &knobs(600_000));
    let said = again.stdout;
    assert!(said.contains("1 crate(s) left to it"), "{said}");
    assert_eq!(builds(&world).len(), 1);
    std::fs::remove_file(world.target.join(RECORD)).unwrap();
}

#[test]
fn it_starts_a_crate_only_while_a_slot_is_spare_and_never_cuts_the_one_in_flight() {
    let (root, from) = moved_tree("a");
    let mut world = world_with(&root, SLOW);
    let slots = scratch("prewarm-slots");
    world.slots = Slots::at(slots.to_path_buf(), 2);
    let done = std::thread::scope(|s| {
        let slow = Slow::lay(&world);
        let going = s.spawn(|| run(&world, &since(&from), &knobs(60_000)));
        until_calls(&world, 1);
        // it holds one slot, signed as a pre-warm, with the other spare
        let signed = std::fs::read_to_string(slots.join("slot-0")).unwrap();
        assert!(
            signed.contains("pre-warm): cargo test --no-run"),
            "{signed}"
        );
        // and its hold's start mark, step `prewarm`, written before its build (470 T49)
        let marks = std::fs::read_to_string(slots.join(crate::rustc::slot::mark::FILE)).unwrap();
        assert!(
            marks.contains(r#""step":"prewarm""#) && marks.contains(r#""slot":"wide""#),
            "{marks}"
        );
        // a real compile takes the last slot: the build in flight goes on, ends as cargo ends it and keeps its slot to that end
        // (470 T42: a slot given back let a third compile start beside the build, unbounded by any slot), so a third waits
        let real = take(&world.slots, "a real run\n", &mut |_| {});
        // (it may wait a moment: the pre-warm's own look for a spare slot holds the slot's lock while it looks)
        assert!(real.hold.is_some());
        let next = third(&world.slots, 1);
        assert!(next.is_none(), "the pre-warm gave its slot back mid-build");
        still_building(&root);
        assert!(!spare(&world.slots));
        drop(slow);
        let began = Instant::now();
        while codes(&root).is_empty() {
            assert!(began.elapsed().as_secs() < 60);
            std::thread::sleep(Duration::from_millis(5));
        }
        // and while that compile lasts the next crate is not asked
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(builds(&world).len(), 1);
        drop((real, next));
        going.join().unwrap()
    });
    let said = done.stdout;
    let after = " s of it finishing after a run started, no slot was spare or the ceiling passed)\nprewarm: rust/b - its test build is warm (";
    assert!(
        said.contains(after) && !said.contains("cut short"),
        "{said}"
    );
    assert_eq!(builds(&world).len(), 2);
    // each crate's test build, then its two lint passes
    assert_eq!(codes(&root), [0; 6]);
}

#[test]
fn the_ceiling_passing_mid_build_ends_it_after_that_build() {
    let (root, from) = moved_tree("a");
    let world = world_with(&root, SLOW);
    let done = std::thread::scope(|s| {
        let slow = Slow::lay(&world);
        let going = s.spawn(|| run(&world, &since(&from), &knobs(CEILING_MS)));
        until_calls(&world, 1);
        still_building(&root);
        std::thread::sleep(Duration::from_millis(CEILING_MS));
        drop(slow);
        going.join().unwrap()
    });
    let said = done.stdout;
    let stopped =
        "prewarm: stopped at its ceiling of 2 s (L7R_PREWARM_CEILING) - 1 crate(s) not built";
    assert!(
        said.contains("prewarm: rust/a - its test build is warm ("),
        "{said}"
    );
    assert!(said.contains(stopped), "{said}");
    assert_eq!((builds(&world).len(), codes(&root)), (1, vec![0]));
}

#[test]
fn a_build_past_its_hung_bound_is_killed_gives_its_slot_back_and_ends_the_pre_warm() {
    // 470 T18: a pre-warm's cargo of `rust/guard` sat in its build 5h36m on 2026-12-01, holding one of the two slots
    let (root, from) = moved_tree("a");
    let mut world = world_with(&root, SLOW);
    let slots = scratch("prewarm-hung");
    world.slots = Slots::at(slots.to_path_buf(), 2);
    let quick_bound = Knobs {
        hung: Duration::from_millis(200),
        ..knobs(60_000)
    };
    // the build directory's lock, as cargo leaves it (470 T20: the record names it and who holds it)
    let lock = world.target.join("debug/.cargo-lock");
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, "").unwrap();
    let done = std::thread::scope(|s| {
        let slow = Slow::lay(&world);
        let going = s.spawn(|| run(&world, &since(&from), &quick_bound));
        until_calls(&world, 1);
        // past the bound, with the stand-in still in its build: the build is killed and the slot let go
        std::thread::sleep(Duration::from_millis(1500));
        let free = let_go(&slots);
        drop(slow);
        let done = going.join().unwrap();
        assert!(free, "the hung build's slot was never let go");
        done
    });
    assert_eq!(done.code, 0);
    let said = done.stdout;
    let record = read_first(
        &said,
        "its test build ran past 0 s",
        "1 crate(s) not built, and 4 lint pass(es) not run",
    );
    // 470 T20: what it waited on, read before the kill - the stand-in cargo's process, its wait channel, the build directory's lock
    let head = "=== prewarm: rust/a - its test build hung, read before its kill: pid ";
    assert!(record.starts_with(head), "{record}");
    assert!(record.contains(" wchan "), "{record}");
    assert!(
        record.contains(&format!("=== cargo's locks\n{}: inode ", lock.display())),
        "{record}"
    );
    // the second crate was never asked, and the killed build's line carries the kill's code
    assert_eq!((builds(&world).len(), codes(&root)), (1, vec![137]));
}

/// The record a hung build's line names (470 T20), read; the line's other words held to `ran` and the next line's to `left`.
fn read_first(said: &str, ran: &str, left: &str) -> String {
    let before = format!("prewarm: rust/a - {ran} (L7R_PREWARM_HUNG) and was killed; its processes and cargo's locks read before the kill: ");
    let after = "; a link it leaves mixed is healed by the builder's next build\n";
    let at = said.find(&before).unwrap_or_else(|| panic!("{said}")) + before.len();
    let end = at + said[at..].find(after).unwrap_or_else(|| panic!("{said}"));
    assert!(
        said[end..].starts_with(&format!("{after}prewarm: a build hung - {left}\n")),
        "{said}"
    );
    std::fs::read_to_string(&said[at..end])
        .unwrap_or_else(|_| panic!("no record at {}", &said[at..end]))
}

/// `SLOW` for a lint pass: the test builds end at once, each clippy call stays in its build while `slow` lies beside it (30 s at most).
const SLOW_LINT: &str =
    "i=0\n[ \"$1\" = clippy ] && while [ -f \"$(dirname \"$0\")/slow\" ] && [ $i -lt 600 ]; do sleep 0.05; i=$((i+1)); done\nexit 0";

/// The clippy calls of the fake cargo so far.
fn lint_calls(world: &World) -> usize {
    calls(world)
        .iter()
        .filter(|c| c.starts_with("clippy"))
        .count()
}

/// Waits, a minute at most, for the pre-warm's first lint pass to be asked.
fn until_lint(world: &World) {
    let began = Instant::now();
    while lint_calls(world) == 0 {
        assert!(began.elapsed().as_secs() < 60);
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_lint_pass_in_flight_keeps_its_slot_as_a_test_build_does() {
    // 470 T07: the lint's warm is asked in the same slot as a test build and keeps its rules (470 T42: its slot to its end)
    let (root, from) = moved_tree("a");
    let mut world = world_with(&root, SLOW_LINT);
    let slots = scratch("prewarm-lint-slots");
    world.slots = Slots::at(slots.to_path_buf(), 2);
    let done = std::thread::scope(|s| {
        let slow = Slow::lay(&world);
        let going = s.spawn(|| run(&world, &since(&from), &knobs(60_000)));
        until_lint(&world);
        let signed = std::fs::read_to_string(slots.join("slot-0")).unwrap()
            + &std::fs::read_to_string(slots.join("slot-1")).unwrap_or_default();
        assert!(signed.contains("pre-warm): cargo clippy"), "{signed}");
        // a real compile takes the last slot, and the next one to ask waits: the pass keeps its slot while it goes on
        let real = take(&world.slots, "a real run\n", &mut |_| {});
        assert!(real.hold.is_some());
        let next = third(&world.slots, 1);
        assert!(next.is_none(), "the lint pass gave its slot back mid-pass");
        drop(slow);
        drop((real, next));
        going.join().unwrap()
    });
    let said = done.stdout;
    let gave = " s of it finishing after a run started, no slot was spare or the ceiling passed)";
    let first = said
        .lines()
        .find(|l| l.contains("its lint pass --all-targets is warm ("))
        .unwrap_or_default();
    assert!(first.ends_with(gave), "{said}");
    // both test builds, then the four passes, the one in flight never cut
    assert_eq!(codes(&root), [0; 6]);
}

#[test]
fn a_lint_pass_past_its_hung_bound_is_killed_and_ends_the_pre_warm() {
    let (root, from) = moved_tree("a");
    let mut world = world_with(&root, SLOW_LINT);
    let slots = scratch("prewarm-lint-hung");
    world.slots = Slots::at(slots.to_path_buf(), 2);
    // a bound the instant test builds stay well under, even at a batch gate's load
    let bound = Knobs {
        hung: Duration::from_millis(1000),
        ..knobs(60_000)
    };
    let done = std::thread::scope(|s| {
        let slow = Slow::lay(&world);
        let going = s.spawn(|| run(&world, &since(&from), &bound));
        until_lint(&world);
        std::thread::sleep(Duration::from_millis(2500));
        let free = let_go(&slots);
        drop(slow);
        let done = going.join().unwrap();
        assert!(free, "the hung lint pass's slot was never let go");
        done
    });
    assert_eq!(done.code, 0);
    let said = done.stdout;
    let record = read_first(
        &said,
        "its lint pass --all-targets ran past 1 s",
        "0 crate(s) not built, and 3 lint pass(es) not run",
    );
    assert!(
        record.starts_with(
            "=== prewarm: rust/a - its lint pass --all-targets hung, read before its kill: pid "
        ),
        "{record}"
    );
    assert_eq!((lint_calls(&world), codes(&root)), (1, vec![0, 0, 137]));
}

#[test]
fn it_never_waits_in_the_slots_queue_and_stops_at_its_ceiling() {
    let (root, from) = moved_tree("b");
    let mut world = world_with(&root, "exit 0");
    let slots = scratch("prewarm-held");
    // one slot on the machine: one is never spare beside the pre-warm's own, so it builds nothing and holds nothing
    world.slots = Slots::at(slots.to_path_buf(), 1);
    let done = run(&world, &since(&from), &knobs(50));
    assert_eq!(done.code, 0);
    let said = done.stdout;
    assert!(
        said.contains(
            "prewarm: stopped at its ceiling of 0 s (L7R_PREWARM_CEILING) - 1 crate(s) not built"
        ),
        "{said}"
    );
    assert!(builds(&world).is_empty() && let_go(&slots));
    // two, one held by a real compile: the same
    world.slots = Slots::at(slots.to_path_buf(), 2);
    let real = take(&world.slots, "a real run\n", &mut |_| {});
    let held = run(&world, &since(&from), &knobs(50));
    assert!(held.stdout.contains("stopped at its ceiling") && builds(&world).is_empty());
    drop(real);
}

#[test]
fn it_is_off_at_the_knob_one_a_tree_and_a_crate_that_does_not_build_fails_nothing() {
    let (root, from) = moved_tree("a");
    let mut world = world_with(&root, "exit 1");
    assert_eq!(run(&world, &[], &knobs(1000)).code, 2);
    let wrong = run(&world, &["--from".to_owned(), from.clone()], &knobs(1000));
    assert_eq!(
        (wrong.code, wrong.stdout.as_str()),
        (
            2,
            "usage: l7r-gate rust prewarm --since <commit> [--cover [<red crate dir> ...]]\n"
        )
    );
    // another pre-warm of the tree at work: nothing started
    let one = l7r_shared::tool::flock_within(&world.target.join("prewarm.lock"), 30.0).unwrap();
    assert!(one.is_some());
    let hasty = Knobs {
        lock_s: 0.0,
        ..knobs(1000)
    };
    let second = run(&world, &since(&from), &hasty);
    assert_eq!(
        (second.code, second.stdout.as_str()),
        (
            0,
            "prewarm: another pre-warm of this tree is at work - nothing started\n"
        )
    );
    drop(one);
    // a build that fails is said and the next crate is still built; the exit is 0
    let failed = run(&world, &since(&from), &knobs(60_000));
    assert_eq!(failed.code, 0);
    assert!(failed.stdout.contains("prewarm: rust/a - cargo test --no-run exited 1; left to the builder's own run, which says why\nprewarm: rust/b - cargo test --no-run exited 1"), "{}", failed.stdout);
    // and each crate's first lint pass, red, its last (451 T411)
    assert_eq!(codes(&root), [1, 1, 1, 1]);
    // a cargo that cannot start is the same
    let cargo = std::mem::replace(&mut world.cargo, "/nonexistent/cargo".to_owned());
    let none = run(&world, &since(&from), &knobs(60_000));
    assert!(none
        .stdout
        .contains("rust/a - cargo test --no-run exited 127"));
    world.cargo = cargo;
    // off: cargo asked nothing more
    let before = builds(&world).len();
    world.root = l7r_shared::env::Rooted::with(
        &*root,
        &[("L7R_PREWARM", "0"), ("L7R_PREWARM_CEILING", "7")],
    );
    let off = run(&world, &since(&from), &knobs(60_000));
    assert_eq!(
        (off.code, off.stdout.as_str()),
        (0, "prewarm: off (L7R_PREWARM=0)\n")
    );
    assert_eq!(builds(&world).len(), before);
    // the ceiling is a knob in seconds, fifteen minutes where unset
    assert_eq!(Knobs::of(&world).ceiling, Duration::from_secs(7));
    world.root = l7r_shared::env::Rooted::with(&*root, &[]);
    assert_eq!(Knobs::of(&world).ceiling, Duration::from_secs(900));
    // the hung bound too (470 T18)
    assert_eq!(Knobs::of(&world).hung, Duration::from_secs(900));
    world.root = l7r_shared::env::Rooted::with(&*root, &[("L7R_PREWARM_HUNG", "8")]);
    assert_eq!(Knobs::of(&world).hung, Duration::from_secs(8));
    // the command line: no run lock taken, a usage error its own
    let usage = crate::rustc::cli(&[STEP.to_owned()]);
    assert_eq!(usage.code, 2);
}

/// `fixture`'s crates committed, then `a`'s code edited and committed: the first commit comes back, as a handout names it.
pub(super) fn handed_out(root: &Path) -> String {
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "one"]);
    let since = git(root, &["rev-parse", "HEAD"]);
    put(root, "rust/a/src/lib.rs", "pub const A: u8 = 1;\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "two"]);
    since
}

/// The cargo calls of a world's fake cargo but its `--version`, which a key reads.
fn asked(world: &World) -> Vec<String> {
    let mut all = calls(world);
    all.retain(|c| c != "--version");
    all
}

/// The keys kept under a world's target directory, by name.
fn keys(world: &World) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(world.target.join(DIR))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// A builder's first test run of `a`: the telling and lane of its binary key's build (its run's own `cargo test` after it left out).
fn first_test(world: &World, root: &Path) -> Vec<String> {
    let before = phases(root).len();
    assert_eq!(answer(world, "test", &["rust/a".to_owned()], false).code, 0);
    slot_lines(root, before)[..2].to_vec()
}

/// A fake cargo whose test builds fail while `fail-test` lies beside it, and whose clippy calls fail while `fail-clippy` does.
const FAILS: &str = "[ -f \"$(dirname \"$0\")/fail-$1\" ] && exit 101\nexit 0";

#[test]
fn the_pre_warm_keeps_the_keys_a_builders_first_test_build_and_lint_are_told_alone_by() {
    let (root, _) = fixture();
    let from = handed_out(&root);
    let dir = scratch("prewarm-keys");
    let world = lane_world(&root, "exit 0", &dir);
    let done = run(&world, &since(&from), &knobs(60_000));
    let warmed = asked(&world);
    // with both wide slots held, the builder's first test build takes the lane (451 T367) and so does each pass of its first
    // lint (451 T411)
    let _held = both_held(&dir);
    assert_eq!(first_test(&world, &root), SMALL);
    assert_eq!(lint(&world, &root, "one"), (0, passes_of(2, SMALL)));
    // the pre-warm asked the test build, then each pass of the lint in the words the lint asks
    let m = root.join("rust/a/Cargo.toml").display().to_string();
    let lint_of = |pass: &str| {
        format!("clippy --quiet {pass} --message-format=json-render-diagnostics --manifest-path {m} -- -D warnings --no-deps")
    };
    assert_eq!(
        warmed,
        [
            format!("test --no-run --quiet --message-format=json-render-diagnostics --manifest-path {m}"),
            lint_of("--all-targets"),
            lint_of("--all-targets --all-features")
        ]
    );
    let said = &done.stdout;
    assert!(
        said.contains("prewarm: rust/a - its test build is warm ("),
        "{said}"
    );
    assert!(
        said.contains("prewarm: rust/a - its lint pass --all-targets --all-features is warm ("),
        "{said}"
    );
    assert_eq!(codes(&root), [0, 0, 0]);
}

#[test]
fn a_red_build_or_pass_keeps_no_key_and_a_pre_warm_told_alone_leaves_its_key_as_it_was() {
    let (root, _) = fixture();
    let from = handed_out(&root);
    let dir = scratch("prewarm-red");
    let world = lane_world(&root, FAILS, &dir);
    for red in ["fail-test", "fail-clippy"] {
        std::fs::write(world.target.join(red), "").unwrap();
    }
    let done = run(&world, &since(&from), &knobs(60_000));
    let said = &done.stdout;
    let stopped = "prewarm: rust/a - cargo clippy --all-targets exited 101; its later passes left to the builder's own lint, which says why\n";
    assert!(said.contains(stopped), "{said}");
    // a red pass is the lint's last: no later pass is asked, and nothing is kept, nor left beside a key
    assert_eq!(asked(&world).len(), 2);
    assert!(keys(&world).is_empty(), "{:?}", keys(&world));
    for red in ["fail-test", "fail-clippy"] {
        std::fs::remove_file(world.target.join(red)).unwrap();
    }
    run(&world, &since(&from), &knobs(60_000));
    let all = [
        "rust_a-lint--all-targets",
        "rust_a-lint--all-targets--all-features",
        "rust_a-test",
    ];
    assert_eq!(keys(&world), all);
    // a pre-warm told alone builds, and leaves each key as it was: its time is the build's that kept it
    let test_key = world.target.join(DIR).join("rust_a-test");
    let when = std::fs::metadata(&test_key).unwrap().modified().unwrap();
    run(&world, &since(&from), &knobs(60_000));
    assert_eq!(asked(&world).len(), 8);
    assert_eq!(
        std::fs::metadata(&test_key).unwrap().modified().unwrap(),
        when
    );
    assert_eq!(keys(&world), all);
}

#[test]
fn a_crate_that_names_itself_is_warmed_at_all_three_passes_and_the_lint_is_off_at_its_knob() {
    let (root, _) = fixture();
    let itself = format!(
        "{}\n[dev-dependencies]\na = {{ path = \".\", features = [\"kit\"] }}\n",
        super::alone::A_BUILDS_FROM_B
    );
    put(&root, "rust/a/Cargo.toml", &itself);
    let from = handed_out(&root);
    // no lane: each pass is asked, and no key is kept
    let mut world = world_with(&root, "exit 0");
    run(&world, &since(&from), &knobs(60_000));
    let passes: Vec<String> = asked(&world)
        .iter()
        .map(|c| {
            c.split(" --manifest-path")
                .next()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert_eq!(
        passes[1..],
        [
            "clippy --quiet --all-targets --message-format=json-render-diagnostics",
            "clippy --quiet --all-targets --all-features --message-format=json-render-diagnostics",
            "clippy --quiet --lib --message-format=json-render-diagnostics"
        ]
    );
    assert!(!world.target.join(DIR).exists());
    // `L7R_PREWARM_LINT=0`: the test builds alone
    world.root = l7r_shared::env::Rooted::with(&*root, &[("L7R_PREWARM_LINT", "0")]);
    let off = run(&world, &since(&from), &knobs(60_000));
    assert_eq!(asked(&world).len(), 5);
    assert!(!off.stdout.contains("lint pass"), "{}", off.stdout);
}

/// Each pre-warm build's line names the crates cargo compiled (451 T528): the test build one, each lint pass two.
#[test]
fn each_pre_warm_build_writes_the_crates_cargo_compiled() {
    let (root, _) = fixture();
    let from = handed_out(&root);
    let dir = scratch("prewarm-compiled");
    let world = lane_world(&root, super::compiled::JSON_CARGO, &dir);
    assert_eq!(run(&world, &since(&from), &knobs(60_000)).code, 0);
    let counted: Vec<serde_json::Value> = phases(&root)
        .iter()
        .filter(|l| l["step"] == STEP)
        .map(|l| l["compiled"].clone())
        .collect();
    assert_eq!(counted, [1, 2, 2].map(serde_json::Value::from));
}

/// The commit the tree's own git directory keeps as its cache's warm one (470 T08), empty where none is kept.
pub(super) fn built(root: &Path) -> String {
    std::fs::read_to_string(root.join(".git/prewarm-built"))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

#[test]
fn it_advances_the_tree_s_warm_commit_only_where_it_built_everything_it_was_asked() {
    // every build green: the commit it measured from is the cache's warm one, for the next handout to count from (470 T08)
    let (root, from) = moved_tree("a");
    let world = world_with(&root, "exit 0");
    assert_eq!(run(&world, &since(&from), &knobs(60_000)).code, 0);
    assert_eq!(built(&root), git(&root, &["rev-parse", "HEAD"]));
    // its ceiling passed with a crate left: nothing advanced
    let (root, from) = moved_tree("a");
    let world = world_with(&root, "exit 0");
    let mut short = run(&world, &since(&from), &knobs(0));
    assert!(
        short.stdout.contains("stopped at its ceiling"),
        "{}",
        short.stdout
    );
    assert_eq!(built(&root), "");
    // a build that did not end green built nothing to count from
    let world = world_with(&root, "exit 1");
    short = run(&world, &since(&from), &knobs(60_000));
    assert!(short.stdout.contains("exited 1"), "{}", short.stdout);
    assert_eq!(built(&root), "");
}

#[test]
fn the_locks_section_names_each_cargo_lock_and_who_holds_or_waits_on_it() {
    // 470 T20: a lock wait shows as a holder in `/proc/locks` beside the waiter's `->` line, matched by the file's inode
    use crate::rustc::prewarm::hung::locks;
    use std::os::unix::fs::MetadataExt as _;
    let dir = scratch("prewarm-locks");
    let (held, free) = (
        dir.join("debug/.cargo-lock"),
        dir.join("release/.cargo-lock"),
    );
    for f in [&held, &free] {
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, "").unwrap();
    }
    let ino = std::fs::metadata(&held).unwrap().ino();
    let proc = dir.join("proc");
    std::fs::create_dir_all(proc.join("41")).unwrap();
    std::fs::write(proc.join("41/cmdline"), "cargo\0test\0").unwrap();
    let table = format!("1: FLOCK  ADVISORY  WRITE 41 08:01:{ino} 0 EOF\n1: -> FLOCK  ADVISORY  WRITE 42 08:01:{ino} 0 EOF\n2: POSIX  ADVISORY  WRITE 7 08:01:999999999 0 EOF\n3: FLOCK short\n");
    std::fs::write(proc.join("locks"), table).unwrap();
    let said = locks(&proc, &[held.clone(), free.clone(), dir.join("gone")]);
    let want = format!(
        "=== cargo's locks\n{}: inode {ino}\n    held: FLOCK WRITE by pid 41 cargo test\n    waits: FLOCK WRITE by pid 42 \n{}: inode {}\n    no lock on it\n",
        held.display(),
        free.display(),
        std::fs::metadata(&free).unwrap().ino()
    );
    assert_eq!(said, want);
    assert_eq!(
        locks(&proc, &[]),
        "=== cargo's locks\n    no lock file found\n"
    );
}

/// A hung build whose record could not be written says so on its line (470 T20's `none written`).
#[test]
fn a_hung_build_with_no_record_says_none_written() {
    use crate::rustc::prewarm::{said_of, End, Job};
    let end = End {
        code: 137,
        past: None,
        hung: true,
        record: None,
    };
    let hung = Duration::from_secs(8);
    let said = said_of("rust/a", Job::Test, &[], &end, hung, hung);
    assert!(said.contains("ran past 8 s (L7R_PREWARM_HUNG) and was killed; its processes and cargo's locks read before the kill: none written; "), "{said}");
}

#[test]
fn a_pre_warm_that_takes_a_room_slot_marks_it_room() {
    // lane-147's review f203: with the counted slot held, the pre-warm's `free_now` takes a room slot (two room slots here, so one
    // is spare beside it) - its start mark says `room`, step `prewarm`, never `wide`
    let (root, from) = moved_tree("a");
    let mut world = world_with(&root, "exit 0");
    let slots = scratch("prewarm-room");
    let data = scratch("prewarm-room-samples");
    world.slots = Slots {
        room: Some(crate::rustc::slot::room::Room {
            extra: 2,
            samples: super::room::samples(&data, super::room::GIB),
        }),
        ..quick(&slots, 1)
    };
    let real = take(&world.slots, "a real run\n", &mut |_| {});
    assert!(real.hold.as_ref().is_some_and(|h| !h.room()));
    let done = run(&world, &since(&from), &knobs(60_000));
    assert_eq!(done.code, 0, "{}", done.stdout);
    let marks = super::room::marked(&slots);
    assert!(!marks.is_empty());
    assert!(
        marks
            .iter()
            .all(|(slot, step)| slot == "room" && step == "prewarm"),
        "{marks:?}"
    );
    drop(real);
}

/// 468 T189: a hung build's kill starts no process, so a container at its process limit still ends it - the group's leader and its
/// member alike. Only a real child's pid is ever passed here: the old body, handed 4294967295, ran `kill -s KILL -- -4294967295
/// 4294967295`, which procps reads as -1, and ended the container twice (2026-12-05 14:04Z, 14:08Z).
#[test]
fn a_hung_build_s_kill_starts_no_process_and_ends_its_group() {
    use std::os::unix::process::CommandExt as _;
    let mut leader = Command::new("sleep")
        .arg("30")
        .process_group(0)
        .spawn()
        .unwrap();
    let mut member = Command::new("sleep")
        .arg("30")
        .process_group(i32::try_from(leader.id()).unwrap())
        .spawn()
        .unwrap();
    crate::rustc::prewarm::kill_group(leader.id());
    assert!(!leader.wait().unwrap().success());
    assert!(!member.wait().unwrap().success());
}

/// 468 T189, T193: no pid that is not a child's is ever sent a signal - 0 (the caller's own group), 1 (init, its group everything),
/// past `i32` (the old program's -1) - the targets asked of `kill_targets` and read through the shared guard's `arg`, so no signal
/// is sent whatever the answer.
#[test]
fn a_hung_build_s_kill_targets_no_group_but_a_child_s() {
    use crate::rustc::prewarm::kill_targets;
    use l7r_shared::signal::{arg, Target};
    for refused in [0, 1, u32::MAX, 1 << 31] {
        assert_eq!(kill_targets(refused).map(arg), [None, None], "{refused}");
    }
    assert_eq!(
        kill_targets(4242),
        [Target::Group(4242), Target::Process(4242)]
    );
    assert_eq!(kill_targets(2).map(arg), [Some(-2), Some(2)]);
}

/// `--since <commit> --cover`: a fix-up's pre-warm (468 T229).
fn covered(commit: &str) -> Vec<String> {
    vec![
        "--since".to_owned(),
        commit.to_owned(),
        "--cover".to_owned(),
    ]
}

/// A fake cargo that notes each build's target directory in `targets` beside itself, then does `rest`.
fn noting_targets(rest: &str) -> String {
    format!(
        "[ \"$1\" = test ] && echo \"$CARGO_TARGET_DIR\" >> \"$(dirname \"$0\")/targets\"\n{rest}"
    )
}

/// 468 T229: a fix-up's tree is handed out at its batch's commit and its first `make crate-checks` compiled the coverage build cold
/// (20 to 38 crates, 218-432 s, 11 fix-ups on 2026-12-05) - so `--cover` warms each moved crate's coverage build too, after the test
/// builds and before the lint passes, in the crate's cover directory and with the coverage run's own words, so that run finds it fresh.
#[test]
fn a_fixup_s_pre_warm_warms_the_moved_crates_coverage_builds_where_the_coverage_run_builds_them() {
    let (root, from) = moved_tree("b");
    let world = world_with(&root, &noting_targets("exit 0"));
    let done = run(&world, &covered(&from), &knobs(60_000));
    assert_eq!(done.code, 0, "{}", done.stdout);
    let b = root.join("rust/b/Cargo.toml");
    assert_eq!(
        builds(&world),
        [
            format!(
                "test --no-run --quiet --message-format=json-render-diagnostics --manifest-path {}",
                b.display()
            ),
            format!(
                "test --no-run --lib --quiet -j 10 --message-format=json-render-diagnostics --manifest-path {}",
                b.display()
            )
        ]
    );
    let targets = std::fs::read_to_string(world.target.join("targets")).unwrap();
    assert_eq!(
        targets,
        format!(
            "{}\n{}\n",
            world.target.display(),
            world.target.join("cover-b/target").display()
        )
    );
    let said = done.stdout;
    let test = said
        .find("prewarm: rust/b - its test build is warm (")
        .unwrap();
    let cover = said
        .find("prewarm: rust/b - its coverage build is warm (")
        .unwrap();
    let lint = said.find("prewarm: rust/b - its lint pass").unwrap();
    assert!(test < cover && cover < lint, "{said}");
    // its line booked as the pre-warm's, as every build of it is
    assert_eq!(codes(&root), vec![0; 4]);
}

#[test]
fn a_red_coverage_build_is_left_to_the_builder_s_coverage_run_and_what_is_left_counts_it() {
    let (root, from) = moved_tree("b");
    let world = world_with(
        &root,
        &noting_targets("case \"$*\" in *--lib*) exit 101;; esac\nexit 0"),
    );
    let done = run(&world, &covered(&from), &knobs(60_000));
    assert_eq!(done.code, 0);
    assert!(
        done.stdout.contains("prewarm: rust/b - cargo test --no-run --lib (coverage) exited 101; left to the builder's own coverage run, which says why\n"),
        "{}",
        done.stdout
    );
    // a coverage build left by a ceiling is said with the rest
    let (root, from) = moved_tree("b");
    let world = world_with(&root, SLOW);
    let done = std::thread::scope(|s| {
        let slow = Slow::lay(&world);
        let going = s.spawn(|| run(&world, &covered(&from), &knobs(CEILING_MS)));
        until_calls(&world, 1);
        still_building(&root);
        std::thread::sleep(Duration::from_millis(CEILING_MS));
        drop(slow);
        going.join().unwrap()
    });
    assert!(
        done.stdout.contains(
            "- 0 crate(s) not built, 1 coverage build(s) not run, and 2 lint pass(es) not run\n"
        ),
        "{}",
        done.stdout
    );
}

#[test]
fn a_flag_after_since_other_than_cover_is_a_usage_error() {
    let (root, from) = moved_tree("b");
    let world = world_with(&root, "exit 0");
    let mut args = since(&from);
    args.push("--lint".to_owned());
    let done = run(&world, &args, &knobs(60_000));
    assert_eq!(done.code, 2);
    assert!(
        done.stdout.starts_with(
            "usage: l7r-gate rust prewarm --since <commit> [--cover [<red crate dir> ...]]"
        ),
        "{}",
        done.stdout
    );
    assert!(builds(&world).is_empty());
}

/// 468 T229: a named crate's coverage build is asked by its package (`-p`), as the coverage run asks it - lane-220's uncovered
/// `-p`, the tree above naming no package.
#[test]
fn a_named_crate_s_coverage_build_is_asked_by_its_package() {
    let (root, _) = moved_tree("b");
    let world = world_with(&root, "exit 0");
    let named = root.join("rust/b/Cargo.toml");
    std::fs::write(&named, "[package]\nname = \"l7r_b\"\n").unwrap();
    assert_eq!(
        crate::rustc::cover::warm_words(&world, &named),
        ["test", "--no-run", "--lib", "--quiet", "-j", "10", "-p", "l7r_b"]
    );
}
