// RED FIRST (497 T22): a run-list builder whose report is a draft is at work, never finished. The runner ended 497 T07's twice on
// 2026-12-19 in the middle of its checks (22:08:07Z, 909 s after its report's write, and 22:40:50Z, 915 s), each report saying its
// checks and its hand-in were open. A report counts where its task was handed in or it says it stops; a live `make` of the
// builder's, under it or standing in its tree, holds its end up to `CHECKING_S` of that make's own run.

use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_base::signal::{send, Target, SIGKILL};
use l7r_base::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::report::{checking, stops, Checking, CHECKING_S, OVERDUE};
use super::super::{ended, outlived, DISPATCHED, REPORTED};
use super::{repo, within, Lingering};
use crate::dispatch::builder::FIELD;
use crate::dispatch::reap::REAP_S;
use crate::{log, moves};

const MARK: &str = "run-497-T07";
// 497 T07's report as its fifth end left it, cut to what is read.
const DRAFT: &str = "STATE: 497 T07 (part A). NOT met: the first tier's checks and the hand-in are still open; tree /diagram/.worktrees/b7; nothing staged or committed.\n\nCHECKS: open.\n\nCOMMIT: open.\n\nFOR THE SESSION: none\n";
const HANDED: &str = "STATE: 497 T07; STOP POINT met; handed in: refs/heads/task/497-T07 6b2664addf\nCHECKS: GREEN\nFOR THE SESSION: nothing owed\n";
const STOPPED: &str = "STATE: 497 T07; STOP POINT NOT met: stopped at the context cap before any test was written\nCHECKS: none run\nCOMMIT: none\nFOR THE SESSION: a fresh builder\n";

// A clone, a tree, and 497 T07's builder alive in it.
struct World {
    t: TempDir,
    common: PathBuf,
    tree: PathBuf,
    builder: Lingering,
    began: u64,
}

impl World {
    fn new(tag: &str, report: &str) -> Self {
        let (t, common) = repo(tag);
        let tree = t.path().join("b7");
        std::fs::create_dir_all(&tree).unwrap();
        let builder = Lingering::start(MARK);
        let began = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let path = common.join("l7r-reports/497-T07.md");
        let mv = json!({"move": DISPATCHED, "task": "497 T07", "run": "u", "pid": builder.0, "agent_log": "/a/7.log", FIELD: tree.to_string_lossy(), "marker": MARK, "report": path.to_string_lossy()});
        log::append(&common, &l7r_base::iso::utc(began - 60), moves::MOVE, &mv).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, report).unwrap();
        Self {
            t,
            common,
            tree,
            builder,
            began,
        }
    }

    // A line of the pool's log: a hand-in from `tree`, `late` seconds after this world began.
    fn done(&self, tree: &Path, late: i64) {
        let at = l7r_base::iso::utc(self.began.checked_add_signed(late).unwrap());
        let line = json!({"utc": at, "event": "done", "tree": tree.to_string_lossy(), "detail": "497 T07"});
        let file = self.common.join(l7r_base::names::POOL_LOG);
        let was = std::fs::read_to_string(&file).unwrap_or_default();
        std::fs::write(&file, format!("{was}{line}\n")).unwrap();
    }

    // What the sweep `late` seconds on ends.
    fn swept(&self, late: f64) -> Vec<Value> {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a test's own small count of seconds"
        )]
        let now = l7r_base::iso::utc(self.began + late as u64);
        outlived(&self.common, &now, Path::new("/proc"), REAP_S)
    }
}

// A check of the builder's that went on without its call (489 T68): a process named `make` standing in the tree, the builder's marker
// on it, in a group of its own, under no process of the builder's; a second `make` under it, as a recipe's own. Killed when dropped.
struct Check(std::process::Child);

impl Check {
    fn start(tree: &Path, mark: &str) -> Self {
        use std::os::unix::process::CommandExt as _;
        let child = Command::new("bash")
            .args([
                "-c",
                "exec -a make bash -c '(exec -a make sleep 300) & wait'",
            ])
            .current_dir(tree)
            .env(l7r_lane::lane_wake::agent::ENV, mark)
            .stdin(std::process::Stdio::null())
            .process_group(0)
            .spawn()
            .unwrap();
        let proc = Path::new("/proc");
        let id = child.id();
        assert!(within(|| {
            let below = crate::dispatch::builder::descendants(proc, id);
            let named = |p: u32| {
                std::fs::read(proc.join(p.to_string()).join("cmdline"))
                    .is_ok_and(|c| c.starts_with(b"make\0"))
            };
            named(id) && below.iter().any(|p| named(*p))
        }));
        Self(child)
    }
}

impl Drop for Check {
    fn drop(&mut self) {
        // the test's own child's group
        send(Target::Group(self.0.id()), SIGKILL);
        let _ = self.0.wait();
    }
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_draft_is_no_end_with_a_live_check_or_with_none() {
    let w = World::new("t22-draft", DRAFT);
    let check = Check::start(&w.tree, MARK);
    assert!(w.swept(1000.0).is_empty());
    drop(check);
    assert!(w.swept(1000.0).is_empty());
    // a hand-in older than its dispatch, and one from another tree, are no hand-in of its own
    w.done(&w.tree, -3600);
    w.done(w.t.path(), 1);
    assert!(w.swept(1000.0).is_empty());
    // its own hand-in, its report not yet put right: finished
    w.done(&w.tree, 1);
    let made = w.swept(1000.0);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["why"], REPORTED);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_report_that_says_it_stops_is_an_end() {
    let w = World::new("t22-stops", STOPPED);
    assert!(w.swept(800.0).is_empty());
    let made = w.swept(1000.0);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(
        (&made[0]["why"], &made[0]["pid"]),
        (&json!(REPORTED), &json!(w.builder.0))
    );
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_finished_report_waits_for_a_live_check_up_to_its_bound() {
    let w = World::new("t22-bound", HANDED);
    w.done(&w.tree, 1);
    let check = Check::start(&w.tree, MARK);
    // a `make` in the tree that is another's holds nothing and is never ended
    let other = Check::start(&w.tree, "run-497-T99");
    assert!(w.swept(CHECKING_S - 100.0).is_empty());
    let made = w.swept(CHECKING_S + 100.0);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["why"], REPORTED);
    // the check past its bound is ended with it: it is under no process of the builder's
    let lives = |c: &Check, mark: &str| {
        l7r_lane::lane_wake::agent::lives(Path::new("/proc"), u64::from(c.0.id()), mark)
    };
    assert!(within(|| !lives(&check, MARK)));
    assert!(lives(&other, "run-497-T99"));
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_draft_whose_check_runs_past_its_bound_is_ended_and_its_end_says_so() {
    let w = World::new("t22-overdue", DRAFT);
    let check = Check::start(&w.tree, MARK);
    let made = w.swept(CHECKING_S + 100.0);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["why"], OVERDUE);
    let proc = Path::new("/proc");
    let pid = u64::from(w.builder.0);
    assert!(within(|| !l7r_lane::lane_wake::agent::lives(
        proc, pid, MARK
    )));
    let late = "2030-01-01T00:00:00Z";
    let ends = ended(&w.common, &crate::dispatch::tests::no_env, late, proc);
    let line = ends[0]["line"].as_str().unwrap();
    assert!(
        line.contains("its check ran past its bound and the runner ended both"),
        "{line}"
    );
    drop(check);
}

// A `make` whose start can no longer be read, as one that ends while it is asked of, holds nothing.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_make_that_ended_as_it_was_read_is_no_live_check() {
    let t = TempDir::new("t22-vanished");
    let (proc, tree) = (t.path().join("proc"), t.path().join("b7"));
    let own = proc.join("41");
    std::fs::create_dir_all(&own).unwrap();
    std::fs::create_dir_all(&tree).unwrap();
    std::os::unix::fs::symlink(&tree, own.join("cwd")).unwrap();
    let marker = format!("{}={MARK}\0", l7r_lane::lane_wake::agent::ENV);
    std::fs::write(own.join("environ"), marker).unwrap();
    std::fs::write(own.join("cmdline"), "make\0").unwrap();
    let stat = |rest: &str| std::fs::write(own.join("stat"), format!("41 (make) S{rest}")).unwrap();
    std::fs::write(proc.join("stat"), "btime 1000\n").unwrap();
    let d = json!({FIELD: tree.to_string_lossy(), "marker": MARK});
    // started 5 s after the boot
    stat(&format!("{} 500", " 0".repeat(18)));
    assert_eq!(checking(&proc, &d, 1006.0), Checking::Waits);
    stat(" 0");
    assert_eq!(checking(&proc, &d, 1006.0), Checking::No);
}

// The reports of the 22 reaps to 2026-12-19, cut to what is read: six were drafts, each in words of its own.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_report_s_own_words_tell_a_stop_from_a_draft() {
    for text in [
        STOPPED,
        // 491 T05, 496 T18
        "STATE: 491 T05 - NOT BUILT; NOT met: all of it\nCHECKS: `make builder-checks` not run\nCOMMIT: none; tree b4\n",
        "STATE: 496 T18; NOT met: one test red\nCHECKS: `make builder-checks` RED. No run of it finished\nCOMMIT: none\n",
        // 477 T468, 489 T06
        "STATE: 477 T468, third dispatch. Stopped before building because it was already built.\nCHECKS: not run\nCOMMIT: none\n",
        "STATE: 486 T17; STOP POINT met; refused: it holds no pool tree\nCHECKS: GREEN\nCOMMIT: every open entry waits\n",
        "STATE: 486 T17; STOP POINT met; conflict: a.rs\n",
    ] {
        assert!(stops(text), "{text}");
    }
    for text in [
        DRAFT,
        HANDED,
        "",
        // 496 T28, 495 T22, 494 T83, 494 T63
        "STATE: 496 T28; STOP POINT met; tree b6; HANDIN_PENDING\nCHECKS: GREEN, 3 runs\nCOMMIT: HANDIN_PENDING\n",
        "STATE: 495 T22; STOP POINT NOT met: the final `make builder-checks` is running; DRAFT\nCHECKS: PENDING\nCOMMIT: PENDING\n",
        "STATE: 494 T83: @@STATE@@\nCHECKS: @@CHECKS@@\nCOMMIT: @@COMMIT@@\n",
        "STATE: 494 T63; NOT met: the last `make builder-checks` still running\nCHECKS: `make builder-checks` still running at this writing\nCOMMIT: tree b2\n",
        "STATE: x; NOT met: the hand-in\nCHECKS: GREEN\nCOMMIT:\n- **open**\n",
        // no reason given
        "STATE: 497 T07; STOP POINT NOT met:\nCHECKS: none run\nCOMMIT: none\n",
    ] {
        assert!(!stops(text), "{text}");
    }
}
