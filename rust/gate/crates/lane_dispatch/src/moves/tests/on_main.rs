// AN OWED REPAIR WHOSE CHANGE `origin/main` ALREADY HOLDS, closed by the lane on its own: the lane ejected the change by a revert, a
// later carry put its line back, and both reached `origin/main`.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};
use karo_gate_task_tree::told::{repo, Told};
use karo_lane::lane_log::{lines_of, mooted};
use karo_os::tempdir::TempDir;
use karo_queue::builder_queue::repairs::open;
use serde_json::{json, Value};

use super::super::{before_next, sweep, ON_MAIN_REASON};

const NOW: &str = "2026-12-07T14:06:00Z";
const STOOD: &str = "rust/gate/crates/rustc/src/rustc/kept/stood.rs";
const BARE: &str = "const KEEP: usize = 8;\n";
const GUESS: &str = "// PROCESS: GUESS\nconst KEEP: usize = 8;\n";

struct World {
    dir: Told,
    common: PathBuf,
    change: String,
}

fn lines(entries: &[Value]) -> String {
    entries
        .iter()
        .fold(String::new(), |t, l| t + &l.to_string() + "\n")
}

fn head(root: &Path) -> String {
    git(root, &["rev-parse", "HEAD"])
}

// The repair's entry, its eject line and its change's hand-in: the change, its ejecting revert and (`restored`) the later carry
// putting its line back, `origin/main` at the last.
fn world(tag: &str, restored: bool) -> World {
    let dir = repo(tag);
    let root = dir.path();
    let common = root.join(".git");
    commit(root, STOOD, BARE);
    commit(root, STOOD, GUESS);
    let change = head(root);
    git(root, &["revert", "--no-edit", &change]);
    if restored {
        commit(root, STOOD, &format!("{GUESS}const MORE: usize = 1;\n"));
    }
    git(
        root,
        &["update-ref", "refs/remotes/origin/main", &head(root)],
    );
    let done = json!({"utc": "2026-12-07T13:50:00Z", "event": "done", "handed_in": true, "detail": "main r326", "commit": change, "repair_of": "r326", "tree": "/t"});
    put(root, ".git/builder-pool.log", &lines(&[done]));
    let eject = json!({"utc": "2026-12-07T14:05:26Z", "event": "eject", "batch": "lane-267", "change": change, "repair": "r329", "why": "with", "with": "r328"});
    put(root, ".git/karo-lane/lane.jsonl", &lines(&[eject]));
    let entry = json!({"utc": "2026-12-07T14:05:26Z", "repair": "r329", "feature": "", "tasks": [], "kind": "integrate", "ejected": [change], "batch": "lane-267", "why": "with", "units": ["rust/gate/crates/rustc/src/rustc/kept/stood.rs (added or deleted by one side)"], "attempt": "reverted with c95a7d6971 (repair r328) and carried back onto refs/heads/staging 4875283ab0, it stops - it rests on that change's lines"});
    put(root, ".git/karo-lane/repairs.jsonl", &lines(&[entry]));
    World {
        dir,
        common,
        change,
    }
}

impl World {
    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn pool(&self) -> Vec<Value> {
        lines_of(&self.common.join(karo_text::names::POOL_LOG))
    }

    fn lane(&self) -> Vec<Value> {
        lines_of(&self.common.join("karo-lane/lane.jsonl"))
    }

    // No move made, both logs as they were, the entry still open.
    fn left(&self) {
        let (pool, lane) = (self.pool(), self.lane());
        assert!(sweep(&self.common, NOW).is_empty());
        assert_eq!((self.pool(), self.lane()), (pool, lane));
        assert_eq!(open(&self.common).len(), 1);
    }
}

// The runner's sweep closes the entry moot, with its moot line on origin/main's evidence and its own `move` line, so the queue's
// reader no longer offers it, and the next poll finds nothing.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.lane_closes_plain_cases.
#[test]
fn r329_s_change_standing_on_origin_main_is_closed_moot_by_the_runner() {
    let w = world("on-main-r329", true);
    assert_eq!(open(&w.common).len(), 1);
    let made = sweep(&w.common, NOW);
    assert_eq!(made.len(), 1, "{made:?}");
    let pool = w.pool();
    let line = pool.last().unwrap();
    assert_eq!(line["event"], "moot");
    assert_eq!(line["on_main"][0]["on"], "origin/main");
    assert_eq!(line["on_main"][0]["change"], w.change.as_str());
    assert_eq!(mooted(&pool, "r329"), Some(ON_MAIN_REASON));
    let moved = w.lane().last().unwrap().clone();
    assert_eq!(
        (
            &moved["event"],
            &moved["move"],
            &moved["repair"],
            &moved["batch"]
        ),
        (
            &json!("move"),
            &json!("moot"),
            &json!("r329"),
            &json!("lane-267")
        )
    );
    assert_eq!(moved["carried"][0]["change"], w.change.as_str());
    assert!(moved["said"]
        .as_str()
        .unwrap()
        .contains("r329 answered moot (1 on origin/main)"));
    assert_eq!(made[0], moved);
    assert!(open(&w.common).is_empty());
    let before = w.lane();
    assert!(sweep(&w.common, NOW).is_empty());
    assert_eq!(w.lane(), before);
}

// The same close is made before `make builder-next` reads the queue, from any tree of the clone; outside a repository, nothing.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.lane_closes_plain_cases.
#[test]
fn builder_next_closes_it_first() {
    let w = world("on-main-next", true);
    assert!(before_next(w.root()));
    assert!(mooted(&w.pool(), "r329").is_some());
    assert!(open(&w.common).is_empty());
    assert!(!before_next(w.root()), "nothing is left to close");
    let nowhere = TempDir::new("on-main-nowhere");
    assert!(!before_next(nowhere.path()));
}

// A change only reverted on main, its line gone, is not moot: the entry is left owed.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.lane_closes_plain_cases.
#[test]
fn a_change_main_holds_only_reverted_is_left() {
    world("on-main-reverted", false).left();
}

// A change on `staging` alone is not origin/main's: left (the queue passes it over, naming `make repair-moot`).
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.lane_closes_plain_cases.
#[test]
fn a_change_on_staging_alone_is_left() {
    let w = world("on-main-staging", true);
    let root = w.root();
    git(root, &["update-ref", "refs/heads/staging", &head(root)]);
    git(
        root,
        &[
            "update-ref",
            "refs/remotes/origin/main",
            &format!("{}^", w.change),
        ],
    );
    w.left();
}

// A builder already holding the repair's tree is left its work: closing the entry under it would refuse its hand-in.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.lane_closes_plain_cases.
#[test]
fn an_entry_in_flight_is_left() {
    let w = world("on-main-flight", true);
    let pool =
        json!({"trees": [{"tree": "/t/b1", "feature": "main", "tasks": ["r329"], "since": NOW}]});
    put(w.root(), ".git/builder-pool.json", &pool.to_string());
    w.left();
}

// An arbiter's repair whose ruling asks work of the change, and an entry no eject line names, are not the lane's to close.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.lane_closes_plain_cases.
#[test]
fn an_arbiter_s_work_and_an_unejected_entry_are_left() {
    let w = world("on-main-arbiter", true);
    let entry = json!({"utc": "2026-12-07T14:05:26Z", "repair": "r329", "feature": "", "tasks": [], "kind": "fix", "ejected": [w.change], "batch": "lane-267", "why": "arbiter", "units": ["continue: fix the hang and resubmit"], "attempt": "t"});
    put(w.root(), ".git/karo-lane/repairs.jsonl", &lines(&[entry]));
    w.left();
    let w = world("on-main-unejected", true);
    put(w.root(), ".git/karo-lane/lane.jsonl", "");
    let (pool, lane) = (w.pool(), w.lane());
    assert!(sweep(&w.common, NOW).is_empty());
    assert_eq!((w.pool(), w.lane()), (pool, lane));
}
