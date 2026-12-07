//! THE RUNNER'S ROUTINE MOOT (468 T77) on lane-78's shape (468 T62): a fix-up handed in after its batch ended, its done refs left
//! standing. Closed by the runner itself where its commit is carried; left to the session where it is not, where its batch still
//! runs, or where no done ref of it stands (an entry answered long ago).

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put, repo};
use l7r_shared::lane_log::{lines_of, mooted};
use l7r_shared::tempdir::TempDir;
use serde_json::{json, Value};

use super::sweep;

const NOW: &str = "2026-12-02T12:00:00Z";
const REFS: [&str; 2] = ["refs/l7r/done/463-T115", "refs/l7r/done/468-T55"];

struct World {
    dir: TempDir,
    common: PathBuf,
    fix: String,
}

fn lines(entries: &[Value]) -> String {
    entries
        .iter()
        .fold(String::new(), |t, l| t + &l.to_string() + "\n")
}

/// Fix-up r124 of batch lane-78 handed in as `fix`, its two done refs standing; `carried`: main holds it; `ended`: the batch ended.
fn world(tag: &str, carried: bool, ended: bool) -> World {
    let dir = repo(tag);
    let root = dir.path();
    let common = root.join(".git");
    commit(root, "rust/a.rs", "fn a() {\n    one();\n    two();\n}\n");
    if !carried {
        git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    }
    commit(
        root,
        "rust/a.rs",
        "fn a() {\n    one();\n    two();\n    three();\n}\n",
    );
    let fix = git(root, &["rev-parse", "HEAD"]);
    if carried {
        git(root, &["update-ref", "refs/remotes/origin/main", &fix]);
    }
    for r in REFS {
        git(root, &["update-ref", r, &fix]);
    }
    let done = json!({"utc": "2026-12-02T04:27:08Z", "event": "done", "commit": fix, "repair_of": "r124", "detail": "463 463:T115,468:T55"});
    put(root, ".git/builder-pool.log", &lines(&[done]));
    let entry = json!({"utc": "2026-12-02T04:00:00Z", "repair": "r124", "kind": "fixup", "feature": "463-x", "tasks": ["463:T115", "468:T55"], "batch": "lane-78", "why": "fixup"});
    put(root, ".git/l7r-lane/repairs.jsonl", &lines(&[entry]));
    let mut lane = vec![
        json!({"utc": "2026-12-02T03:50:00Z", "event": "batch", "batch": "lane-78", "changes": []}),
        json!({"utc": "2026-12-02T04:00:00Z", "event": "fixup", "batch": "lane-78", "repair": "r124"}),
    ];
    if ended {
        lane.push(json!({"utc": "2026-12-02T04:17:07Z", "event": "landed", "batch": "lane-78", "ended": {"why": "superseded"}}));
    }
    put(root, ".git/l7r-lane/lane.jsonl", &lines(&lane));
    World { dir, common, fix }
}

impl World {
    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn pool(&self) -> Vec<Value> {
        lines_of(&self.common.join(l7r_shared::builder_queue::LOG))
    }

    fn lane(&self) -> Vec<Value> {
        lines_of(&self.common.join("l7r-lane/lane.jsonl"))
    }

    /// No move made: nothing written to either log, the done refs standing.
    fn untouched(&self) {
        let (pool, lane) = (self.pool(), self.lane());
        assert!(sweep(&self.common, NOW).is_empty());
        assert_eq!((self.pool(), self.lane()), (pool, lane));
        for r in REFS {
            assert_eq!(git(self.root(), &["rev-parse", r]), self.fix);
        }
    }
}

/// RED FIRST: the session was woken (its builders' hand-ins listing the done refs, `make repair-moot` named) for a repair the runner
/// can close from what it reads. Now the runner closes it: the moot line, the done refs parked, and its own `move` line logged.
#[test]
fn an_ended_batch_s_carried_fix_up_is_closed_moot_by_the_runner_and_logged() {
    let w = world("move-moot", true, true);
    let made = sweep(&w.common, NOW);
    assert_eq!(made.len(), 1, "{made:?}");
    let pool = w.pool();
    assert_eq!(pool.last().unwrap()["event"], "moot");
    assert!(mooted(&pool, "r124").is_some_and(|why| why.contains("468 T77")));
    assert_eq!(git(w.root(), &["for-each-ref", "refs/l7r/done/"]), "");
    assert_eq!(
        git(w.root(), &["rev-parse", "refs/l7r/fixup-ended/lane-78"]),
        w.fix
    );
    let moved = w.lane().last().unwrap().clone();
    assert_eq!(moved["event"], "move");
    assert_eq!(moved["move"], "moot");
    assert_eq!(moved["repair"], "r124");
    assert_eq!(moved["batch"], "lane-78");
    assert_eq!(moved["utc"], NOW);
    assert_eq!(moved["carried"][0]["on"], "origin/main");
    assert_eq!(moved["carried"][0]["change"], w.fix.as_str());
    assert_eq!(made[0], moved);
    // made once: the next poll finds nothing to close
    let lane = w.lane();
    assert!(sweep(&w.common, NOW).is_empty());
    assert_eq!(w.lane(), lane);
}

/// A commit no base carries may be lost work - the session's to carry or close - so the runner leaves it.
#[test]
fn a_fix_up_whose_commit_is_not_carried_is_left_to_the_session() {
    world("move-uncarried", false, true).untouched();
}

/// A batch still awaiting its fix-up is answered by the fix-up's own hand-in, never closed.
#[test]
fn a_fix_up_whose_batch_still_runs_is_left() {
    world("move-running", true, false).untouched();
}

/// An entry with no done ref standing at its commits (its carry spent them, or a moot parked them) is history: no move, no line.
#[test]
fn a_fix_up_with_no_done_ref_standing_is_history() {
    let w = world("move-history", true, true);
    for r in REFS {
        git(w.root(), &["update-ref", "-d", r]);
    }
    let (pool, lane) = (w.pool(), w.lane());
    assert!(sweep(&w.common, NOW).is_empty());
    assert_eq!((w.pool(), w.lane()), (pool, lane));
}

/// Only a fix-up's entry is the runner's to close: an entry of another kind, its done refs standing, is left to the session.
#[test]
fn an_entry_of_another_kind_is_left() {
    let w = world("move-kind", true, true);
    let entry = json!({"utc": "2026-12-02T04:00:00Z", "repair": "r124", "kind": "integrate", "feature": "463-x", "tasks": ["463:T115", "468:T55"], "batch": "lane-78", "why": "integrate"});
    put(w.root(), ".git/l7r-lane/repairs.jsonl", &lines(&[entry]));
    w.untouched();
}

/// The runner's step keeps its own result, the moves made after it whatever it was.
#[test]
fn after_a_step_the_moves_are_made_and_the_step_s_result_kept() {
    let w = world("move-after", true, true);
    assert_eq!(
        super::after(&w.common, Err("red".to_owned())),
        Err("red".to_owned())
    );
    assert_eq!(w.lane().last().unwrap()["event"], "move");
    assert_eq!(super::after(&w.common, Ok(true)), Ok(true));
}

/// RED FIRST (463 T156, step 9's unit B2i): a fix-up whose commit is kept on its handout's task branch alone (D5), no done ref
/// standing, is closed moot by the runner as one under its done refs is.
#[test]
fn an_ended_batch_s_carried_fix_up_kept_on_a_task_branch_is_closed_moot() {
    let w = world("move-moot-branch", true, true);
    for r in REFS {
        git(w.root(), &["update-ref", "-d", r]);
    }
    git(
        w.root(),
        &["update-ref", "refs/heads/task/463-T115+468-T55", &w.fix],
    );
    let made = sweep(&w.common, NOW);
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(mooted(&w.pool(), "r124").is_some_and(|why| why.contains("468 T77")));
    assert_eq!(w.lane().last().unwrap()["move"], "moot");
}

/// A stand-in for a headless agent that will not exit (477 T05: lane-224's tier review, held open 10 h 46 min by a Stop hook's
/// waiter): `sh` with a child `sleep` under it, in a process group of its own, the batch's marker on it, reaped by a thread so its
/// end reads as ended. The test kills it itself at its end, whatever the sweep did.
fn lingering(batch: &str) -> std::process::Child {
    use std::os::unix::process::CommandExt as _;
    std::process::Command::new("sh")
        .args(["-c", "sleep 300 & wait"])
        .env(l7r_shared::lane_wake::agent::ENV, batch)
        .stdin(std::process::Stdio::null())
        .process_group(0)
        .spawn()
        .unwrap()
}

/// Whether `done` holds within 5 s, asked every 20 ms - each line reached on the passing path too, so the batch gate's coverage
/// never reads a timeout's own line as unreached (lane-242's r286).
fn within_5s(done: impl Fn() -> bool) -> bool {
    let start = std::time::Instant::now();
    let mut held = false;
    let _ = (0..=250).any(|_| {
        held = done();
        let late = start.elapsed() >= std::time::Duration::from_secs(5);
        let pause = if held || late { 0 } else { 20 };
        std::thread::sleep(std::time::Duration::from_millis(pause));
        held || late
    });
    held
}

/// The lingering agent's group killed whether or not the sweep ended it (a no-op where it did), before its waiter is joined - one
/// line, so no arm of the test is left unreached while it passes (lane-242's r286).
fn end_group(pid: u32) {
    l7r_shared::signal::send(
        l7r_shared::signal::Target::Group(pid),
        l7r_shared::signal::SIGKILL,
    );
}

/// RED FIRST (477 T05): the runner's tier-cycle agent whose reply was recorded hours ago, its process still alive (lane-224's
/// review, pid 949677, alive 10 h 46 min after it started, killed by hand). The sweep now ends it and logs the reap.
#[test]
fn a_runner_agent_alive_long_after_its_reply_is_recorded_is_reaped_and_logged() {
    let t = TempDir::new("t05-reap-red");
    let common = t.path().join(".git");
    let child = lingering("lane-224");
    let pid = child.id();
    let mut child = child;
    let waiter = std::thread::spawn(move || {
        let _ = child.wait();
    });
    let lane = [
        json!({"utc": "2026-12-06T04:00:00Z", "event": "batch", "batch": "lane-224", "changes": ["a"]}),
        json!({"utc": "2026-12-06T04:09:00Z", "event": "owed", "batch": "lane-224", "line": "lane: batch lane-224 waits - its tier review is owed", "review": "/r/lane-224.md", "moved": true, "pid": pid, "agent_log": "/no/such/lane-224.log"}),
    ];
    put(t.path(), ".git/l7r-lane/lane.jsonl", &lines(&lane));
    let reply = json!({"utc": "2026-12-06T04:30:00Z", "event": "reviewed", "batch": "lane-224"});
    put(t.path(), ".git/l7r-lane/findings.jsonl", &lines(&[reply]));
    let alive =
        |p: u32| l7r_shared::lane_wake::agent::lives(Path::new("/proc"), u64::from(p), "lane-224");
    // its marker readable once the exec is done (read at once, it raced the spawn: 477 T09's run, red once)
    assert!(within_5s(|| alive(pid)));
    let made = sweep(&common, "2026-12-06T14:55:00Z");
    let ended = within_5s(|| !alive(pid));
    // the old code leaves it: end it here, by the test's own child's pid
    end_group(pid);
    let _ = waiter.join();
    assert!(ended, "the agent still lives after the sweep: {made:?}");
    let reap = made.iter().find(|l| l["move"] == "reap").unwrap();
    assert_eq!(reap["pid"], pid);
    assert_eq!(reap["batch"], "lane-224");
}

/// RED FIRST (477 T05): a runner agent whose batch has ended (landed), its reply never recorded, lingers on: the sweep ends it too.
#[test]
fn a_runner_agent_alive_long_after_its_batch_ended_is_reaped() {
    let t = TempDir::new("t05-reap-red-ended");
    let common = t.path().join(".git");
    let mut child = lingering("lane-225");
    let pid = child.id();
    let waiter = std::thread::spawn(move || {
        let _ = child.wait();
    });
    let lane = [
        json!({"utc": "2026-12-06T04:00:00Z", "event": "batch", "batch": "lane-225", "changes": ["a"]}),
        json!({"utc": "2026-12-06T04:09:00Z", "event": "owed", "batch": "lane-225", "line": "lane: batch lane-225 waits - its tier review is owed", "review": "/r/lane-225.md", "moved": true, "pid": pid, "agent_log": "/no/such/lane-225.log"}),
        json!({"utc": "2026-12-06T05:00:00Z", "event": "landed", "batch": "lane-225", "landed": ["a"]}),
    ];
    put(t.path(), ".git/l7r-lane/lane.jsonl", &lines(&lane));
    let alive =
        |p: u32| l7r_shared::lane_wake::agent::lives(Path::new("/proc"), u64::from(p), "lane-225");
    // its marker readable before the sweep asks it (477 T09: read unforked, the sweep passed it over)
    assert!(within_5s(|| alive(pid)));
    let made = sweep(&common, "2026-12-06T14:55:00Z");
    let ended = within_5s(|| !alive(pid));
    end_group(pid);
    let _ = waiter.join();
    assert!(ended, "the agent still lives after the sweep: {made:?}");
    let reaped = made.iter().any(|l| l["move"] == "reap" && l["pid"] == pid);
    assert!(reaped, "{made:?}");
}

/// RED FIRST (477 T40, lane-254's r299): `make lane-end` carried the fix-up 00a315b30e onto staging as bdebc2702d - its delta on
/// staging's tip, under the lane's own subject, so a patch-id of its own (other context) - and the correctness tier then ejected
/// that copy (check-1522's revert, its own repair r300). No base held a copy by patch-id, so the runner left r299 to the session,
/// and the hand-ins named it "none carries it". The lane's recorded carry is the evidence: closed, its done refs parked.
#[test]
fn an_ended_batch_s_fix_up_carried_by_the_lane_s_end_is_closed_though_its_copy_s_patch_differs() {
    let w = world("move-moot-lane-end", false, true);
    let root = w.root();
    // staging stood at main and moved on (another hand-in rewrote a line of the fix-up's context)
    git(
        root,
        &["checkout", "-q", "--detach", "refs/remotes/origin/main"],
    );
    commit(root, "rust/a.rs", "fn a() {\n    zero();\n    two();\n}\n");
    let base = format!("--merge-base={}^", w.fix);
    let merged = git(root, &["merge-tree", "--write-tree", &base, "HEAD", &w.fix]);
    let subject = format!(
        "lane-end: batch lane-78's fix-up r124 ({}) carried onto staging - c",
        &w.fix[..10]
    );
    let tree = merged.lines().next().unwrap().to_owned();
    let copy = git(root, &["commit-tree", &tree, "-p", "HEAD", "-m", &subject]);
    git(root, &["checkout", "-q", "--detach", &copy]);
    // the correctness tier ejected the copy (check-1522): reverted on staging, a repair of its own
    git(root, &["revert", "--no-edit", &copy]);
    git(root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let made = sweep(&w.common, NOW);
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(mooted(&w.pool(), "r124").is_some_and(|why| why.contains("468 T77")));
    assert_eq!(git(root, &["for-each-ref", "refs/l7r/done/"]), "");
    let carried = &made[0]["carried"][0];
    assert_eq!(carried["change"], w.fix.as_str());
    assert_eq!(carried["copy"], copy.as_str());
    assert_eq!(carried["on"], "staging");
    assert_eq!(carried["by"], "lane-end");
}

/// A lane-end carry of ANOTHER commit is no carry of this one: left to the session.
#[test]
fn a_lane_end_carry_of_another_commit_carries_nothing_of_this_one() {
    let w = world("move-moot-lane-end-other", false, true);
    let root = w.root();
    let subject = "lane-end: batch lane-78's fix-up r124 (0123456789) carried onto staging - c";
    let copy = git(
        root,
        &[
            "commit-tree",
            "refs/remotes/origin/main^{tree}",
            "-p",
            "refs/remotes/origin/main",
            "-m",
            subject,
        ],
    );
    git(root, &["update-ref", "refs/heads/staging", &copy]);
    w.untouched();
}

mod on_main;
