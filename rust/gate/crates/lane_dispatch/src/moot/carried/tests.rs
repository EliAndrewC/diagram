// `make repair-moot BY=` on a change handed in, ejected and reverted, the round arbiter's `continue` asking another route of the
// change, and a later hand-in carrying that route out, on `staging` (or main). Every refusal writes nothing.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};
use karo_gate_task_tree::told::{repo, Told};
use karo_lane::lane_log::{lines_of, mooted};
use karo_queue::builder_queue::repairs::open;
use serde_json::{json, Value};

use super::moot_by;

const REASON: &str = "its route was carried out by 477 T165";
const NOW: &str = "2026-12-08T08:00:00Z";
const EJECTED: &str = "2026-12-08T06:43:04Z";
const ROUTE: &str =
    "continue: Re-apply the change's content as a 477 task and land it under that id.";

struct World {
    dir: Told,
    common: PathBuf,
    change: String,
    by: String,
}

fn head(dir: &Path) -> String {
    git(dir, &["rev-parse", "HEAD"])
}

fn line(l: &Value) -> String {
    l.to_string() + "\n"
}

// The change handed in and reverted; the arbiter's repair of it; a later hand-in re-applying it, handed in at `handed` and standing
// on `staging` alone. `done_of_change`: whether the pool's log holds the change's own done line.
fn world(tag: &str, handed: &str, done_of_change: bool) -> World {
    let dir = repo(tag);
    let common = dir.path().join(".git");
    karo_gate_core::ci::fixtures::tasks(dir.path(), "specs/open/features/484-x", &["T09 a task"]);
    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-qm", "c"]);
    commit(dir.path(), "rust/a.rs", "fn a() {}\n");
    let change = head(dir.path());
    git(dir.path(), &["revert", "--no-edit", &change]);
    git(
        dir.path(),
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    commit(dir.path(), "rust/spent.rs", "fn spent() {}\n");
    let by = head(dir.path());
    git(dir.path(), &["update-ref", "refs/heads/staging", &by]);
    let mut pool = line(
        &json!({"utc": handed, "event": "done", "handed_in": true, "detail": "477 T165", "commit": by, "tree": "/t"}),
    );
    if done_of_change {
        pool = line(
            &json!({"utc": "2026-12-08T05:00:00Z", "event": "done", "handed_in": true, "detail": "484 T09", "commit": change, "tree": "/t"}),
        ) + &pool;
    }
    put(dir.path(), ".git/builder-pool.log", &pool);
    put(
        dir.path(),
        ".git/karo-lane/lane.jsonl",
        &line(
            &json!({"utc": EJECTED, "event": "eject", "of_batch": "lane-309", "change": change, "repair": "r359", "why": "arbiter"}),
        ),
    );
    let entry = json!({"utc": "2026-12-08T06:54:25Z", "repair": "r359", "feature": "484-x", "tasks": ["T09"], "kind": "fix", "ejected": [change], "batch": "lane-309", "why": "arbiter", "units": [ROUTE], "attempt": "ask:lane-484-T09"});
    put(dir.path(), ".git/karo-lane/repairs.jsonl", &line(&entry));
    World {
        dir,
        common,
        change,
        by,
    }
}

impl World {
    fn pool(&self) -> Vec<Value> {
        lines_of(&self.common.join(karo_text::names::POOL_LOG))
    }

    fn add(&self, rel: &str, l: &Value) {
        let file = self.common.join(rel);
        std::fs::write(&file, std::fs::read_to_string(&file).unwrap() + &line(l)).unwrap();
    }

    // Refused with `code`, its words holding `says`, nothing written.
    fn refused(&self, id: &str, reason: &str, by: &str, code: i32, says: &str) {
        let before = self.pool();
        let r = moot_by(&self.common, Some(id), Some(reason), by, NOW);
        assert_eq!(r.code, code, "{}", r.stderr);
        assert!(r.stderr.contains(says), "{}", r.stderr);
        assert!(r.stdout.is_empty());
        assert_eq!(self.pool(), before);
    }
}

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.ruled_work_done.
#[test]
fn a_route_carried_out_on_staging_closes_the_repair_naming_its_hand_in() {
    let w = world("moot-by-staging", "2026-12-08T06:51:59Z", true);
    assert!(open(&w.common).iter().any(|r| r.id == "r359"));
    let r = moot_by(&w.common, Some("r359"), Some(REASON), &w.by[..7], NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout
            .contains("r359 answered moot, its ruling's route carried out by 477 T165"),
        "{}",
        r.stdout
    );
    assert!(r.stdout.contains("on staging"), "{}", r.stdout);
    assert!(
        r.stdout.contains("make tick now takes its tasks: 484 T09"),
        "{}",
        r.stdout
    );
    let pool = w.pool();
    let moot = pool.last().unwrap();
    assert_eq!(mooted(&pool, "r359"), Some(REASON));
    assert_eq!(moot["carried_by"], w.by.as_str());
    assert_eq!(moot["changes"], json!([w.change]));
    assert_eq!(moot["on_main"][0]["by"], "hand-in");
    assert_eq!(moot["on_main"][0]["on"], "staging");
    assert_eq!(moot["on_main"][0]["detail"], "477 T165");
    assert!(open(&w.common).is_empty());
    w.refused("r359", REASON, &w.by, 1, "r359 is not open");
}

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.ruled_work_done.
#[test]
fn a_route_carried_out_on_main_closes_it_there_with_no_tasks_to_tick() {
    let w = world("moot-by-main", "2026-12-08T06:51:59Z", false);
    git(
        w.dir.path(),
        &["update-ref", "refs/remotes/origin/main", &w.by],
    );
    let r = moot_by(&w.common, Some("r359"), Some(REASON), &w.by, NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("on origin/main"), "{}", r.stdout);
    assert!(!r.stdout.contains("make tick"), "{}", r.stdout);
    assert_eq!(w.pool().last().unwrap()["on_main"][0]["on"], "origin/main");
}

#[test]
fn the_usage_an_unknown_entry_another_kind_and_an_unopened_one_are_refused() {
    let w = world("moot-by-refusals", "2026-12-08T06:51:59Z", true);
    let usage = "BY=<the hand-in's commit";
    w.refused("", REASON, &w.by, 2, usage);
    w.refused("r359", "moot", &w.by, 2, usage);
    w.refused("r359", REASON, "1d5aef", 2, usage);
    assert_eq!(moot_by(&w.common, None, None, &w.by, NOW).code, 2);
    w.refused("r99", REASON, &w.by, 1, "no repair entry r99");
    w.add("karo-lane/repairs.jsonl", &json!({"repair": "r51", "kind": "fix", "tasks": ["T09"], "batch": "lane-25", "why": "red", "feature": "484-x", "ejected": [w.change]}));
    w.refused(
        "r51",
        REASON,
        &w.by,
        1,
        "BY= closes only the round arbiter's repair, and r51 is not one",
    );
    w.add("karo-lane/repairs.jsonl", &json!({"repair": "r54", "kind": "fix", "tasks": ["T09"], "batch": "lane-26", "why": "arbiter", "feature": "484-x", "ejected": [w.change], "units": [ROUTE]}));
    w.refused("r54", REASON, &w.by, 1, "r54 is not open");
}

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.ruled_work_done.
#[test]
fn a_hand_in_not_found_once_the_change_itself_and_one_before_the_eject_are_refused() {
    let w = world("moot-by-hand-in", "2026-12-08T06:51:59Z", true);
    w.refused("r359", REASON, "0000000000", 1, "0 hand-in done lines");
    w.refused(
        "r359",
        REASON,
        &w.change,
        1,
        "is r359's ejected change itself",
    );
    // A second hand-in line of the same commit (a resume's) leaves `BY=` naming two.
    w.add("builder-pool.log", &json!({"utc": NOW, "event": "done", "handed_in": true, "detail": "477 T165", "commit": w.by}));
    w.refused("r359", REASON, &w.by, 1, "2 hand-in done lines");
    let early = world("moot-by-early", "2026-12-08T06:40:00Z", false);
    early.refused("r359", REASON, &early.by, 1, "was handed in at 2026-12-08T06:40:00Z, not after r359's change was ejected at 2026-12-08T06:43:04Z");
}

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.ruled_work_done.
#[test]
fn a_hand_in_on_neither_base_is_refused() {
    let w = world("moot-by-unlanded", "2026-12-08T06:51:59Z", false);
    git(
        w.dir.path(),
        &[
            "update-ref",
            "refs/heads/staging",
            "refs/remotes/origin/main",
        ],
    );
    w.refused(
        "r359",
        REASON,
        &w.by,
        1,
        "is not on origin/main nor staging",
    );
}

#[test]
fn an_unwritable_log_writes_nothing_and_says_so() {
    use std::os::unix::fs::PermissionsExt;
    let w = world("moot-by-unwritable", "2026-12-08T06:51:59Z", false);
    let log = w.common.join(karo_text::names::POOL_LOG);
    std::fs::set_permissions(&log, std::fs::Permissions::from_mode(0o444)).unwrap();
    let r = moot_by(&w.common, Some("r359"), Some(REASON), &w.by, NOW);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("builder-pool.log"), "{}", r.stderr);
}
