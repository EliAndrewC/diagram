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
