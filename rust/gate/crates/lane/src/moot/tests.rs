//! `make repair-moot` (464 T97) on lane-25's shape: a change handed in, carried onto main, ejected by a revert that main also holds,
//! then restored by hand with later work over it. Moot once restored, refused while only reverted; every refusal writes nothing.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put, repo};
use l7r_shared::builder_queue::repairs::open;
use l7r_shared::lane_log::{lines_of, mooted};
use l7r_shared::tempdir::TempDir;
use serde_json::{json, Value};

use super::{moot, SURVIVES};

const REASON: &str = "its code was restored onto main by hand";
const NOW: &str = "2026-11-30T03:00:00Z";
// the knob is a share strictly between none and all, held when the tests compile
const _: () = assert!(SURVIVES > 0.0 && SURVIVES < 1.0);
const CODE: &str = "fn a() {\n    one();\n    two();\n    three();\n}\n";

struct World {
    dir: TempDir,
    common: PathBuf,
    change: String,
}

fn head(dir: &Path) -> String {
    git(dir, &["rev-parse", "HEAD"])
}

fn main_at(dir: &Path, sha: &str) {
    git(dir, &["update-ref", "refs/remotes/origin/main", sha]);
}

fn lines(entries: &[Value]) -> String {
    entries
        .iter()
        .fold(String::new(), |t, l| t + &l.to_string() + "\n")
}

/// The change handed in as 464 T01 and ejected by a revert, both on main; `restored`: then put back, with a later edit over it.
fn world(tag: &str, restored: bool) -> World {
    let dir = repo(tag);
    let common = dir.path().join(".git");
    commit(dir.path(), "specs/464-x/tasks.md", "- [ ] T01 a task\n");
    put(dir.path(), "specs/464-x/plan.md", "### T01\n");
    commit(dir.path(), "rust/a.rs", CODE);
    let change = head(dir.path());
    git(dir.path(), &["revert", "--no-edit", &change]);
    if restored {
        commit(
            dir.path(),
            "rust/a.rs",
            "fn a() {\n    one();\n    two();\n    three();\n    four();\n}\n",
        );
    }
    main_at(dir.path(), &head(dir.path()));
    let done = json!({"utc": "2026-11-29T20:00:00Z", "event": "done", "handed_in": true, "detail": "464 T01", "commit": change, "tree": "/t"});
    put(dir.path(), ".git/builder-pool.log", &lines(&[done]));
    let eject = json!({"utc": "2026-11-29T23:37:45Z", "event": "eject", "batch": "lane-25", "change": change, "repair": "r51", "why": "red"});
    put(dir.path(), ".git/l7r-lane/lane.jsonl", &lines(&[eject]));
    let entry = json!({"utc": "2026-11-29T23:37:45Z", "repair": "r51", "feature": "464-x", "tasks": ["T01"], "kind": "fix", "ejected": [change], "batch": "lane-25", "why": "red", "units": [], "attempt": "/a.log"});
    put(dir.path(), ".git/l7r-lane/repairs.jsonl", &lines(&[entry]));
    World {
        dir,
        common,
        change,
    }
}

impl World {
    fn pool(&self) -> Vec<Value> {
        lines_of(&self.common.join(l7r_shared::builder_queue::LOG))
    }

    fn add_entry(&self, e: &Value) {
        let file = self.common.join("l7r-lane/repairs.jsonl");
        let text = std::fs::read_to_string(&file).unwrap() + &e.to_string() + "\n";
        std::fs::write(file, text).unwrap();
    }

    fn add_lane(&self, l: &Value) {
        let file = self.common.join("l7r-lane/lane.jsonl");
        let text = std::fs::read_to_string(&file).unwrap() + &l.to_string() + "\n";
        std::fs::write(file, text).unwrap();
    }

    /// Refused with `code`, its words holding `says`, nothing written.
    fn refused(&self, id: &str, reason: &str, code: i32, says: &str) {
        let before = self.pool();
        let r = moot(&self.common, Some(id), Some(reason), NOW);
        assert_eq!(r.code, code, "{}", r.stderr);
        assert!(r.stderr.contains(says), "{}", r.stderr);
        assert!(r.stdout.is_empty());
        assert_eq!(self.pool(), before);
    }
}

#[test]
fn a_restored_change_s_repair_is_answered_moot_and_closes() {
    let w = world("moot-restored", true);
    assert_eq!(open(&w.common).len(), 1);
    let r = moot(&w.common, Some("r51"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("r51 answered moot (1 on origin/main)"),
        "{}",
        r.stdout
    );
    assert!(
        r.stdout.contains("make tick now takes its tasks: 464 T01"),
        "{}",
        r.stdout
    );
    let pool = w.pool();
    let line = pool.last().unwrap();
    assert_eq!(line["event"], "moot");
    assert_eq!(line["utc"], NOW);
    assert_eq!(line["detail"], "464 T01");
    assert_eq!(line["changes"], json!([w.change]));
    assert_eq!(line["on_main"][0]["copy"], w.change.as_str());
    assert_eq!(line["on_main"][0]["lines"], "5/5");
    assert_eq!(mooted(&pool, "r51"), Some(REASON));
    // the queue's reader no longer offers it, and a second answer is refused as not open
    assert!(open(&w.common).is_empty());
    w.refused("r51", REASON, 1, "r51 is not open");
}

#[test]
fn a_change_only_reverted_is_refused_naming_its_lines() {
    let w = world("moot-reverted", false);
    w.refused(
        "r51",
        REASON,
        1,
        "only 0 of the 5 code lines it adds stand on origin/main",
    );
    w.refused("r51", REASON, 1, "rust/a.rs (0/5)");
}

#[test]
fn the_usage_an_unknown_entry_a_fixup_and_an_arbiter_s_are_refused() {
    let w = world("moot-refusals", true);
    let usage = "make repair-moot R=<repair id";
    w.refused("", REASON, 2, usage);
    w.refused("r51", "moot", 2, usage);
    assert_eq!(moot(&w.common, None, None, NOW).code, 2);
    w.refused("r99", REASON, 1, "no repair entry r99");
    w.add_entry(&json!({"repair": "r52", "kind": "fixup", "tasks": ["T01"], "batch": "lane-26", "why": "fixup"}));
    w.refused("r52", REASON, 1, "a batch's fix-up");
    w.add_entry(&json!({"repair": "r53", "kind": "fix", "tasks": ["T01"], "batch": "lane-26", "why": "arbiter", "feature": "464-x"}));
    w.refused("r53", REASON, 1, "the round arbiter's ruling");
    // filed and never ejected: not open
    w.add_entry(&json!({"repair": "r54", "kind": "fix", "tasks": ["T01"], "batch": "lane-26", "why": "red", "feature": "464-x", "ejected": [w.change]}));
    w.refused("r54", REASON, 1, "r54 is not open");
}

#[test]
fn a_change_main_holds_no_patch_of_is_refused_and_a_copy_is_found_by_patch_id() {
    let w = world("moot-patch", true);
    let at = head(w.dir.path());
    // a change made on a side line, never on main
    git(w.dir.path(), &["checkout", "-q", "-b", "side"]);
    commit(w.dir.path(), "rust/b.rs", "fn b() {\n    bee();\n}\n");
    let side = head(w.dir.path());
    let done = json!({"utc": "2026-11-29T21:00:00Z", "event": "done", "handed_in": true, "detail": "464 T02", "commit": side});
    let pool = std::fs::read_to_string(w.common.join("builder-pool.log")).unwrap();
    std::fs::write(
        w.common.join("builder-pool.log"),
        pool + &done.to_string() + "\n",
    )
    .unwrap();
    w.add_entry(&json!({"repair": "r55", "kind": "fix", "tasks": ["T02"], "batch": "lane-25", "why": "red", "feature": "464-x", "ejected": [side]}));
    w.add_lane(&json!({"utc": "2026-11-29T23:40:00Z", "event": "eject", "batch": "lane-25", "change": side, "repair": "r55", "why": "red"}));
    w.refused(
        "r55",
        REASON,
        1,
        "no commit of origin/main carries its patch",
    );
    w.refused("r55", REASON, 1, &side[..10]);
    // the same patch cherry-picked onto main as a new commit: found by its patch-id
    git(w.dir.path(), &["checkout", "-q", "main"]);
    git(w.dir.path(), &["reset", "-q", "--hard", &at]);
    // main moves first: a cherry-pick onto `at` itself within the same second reproduces `side`'s very commit (same tree, parent,
    // message and dates), so the copy found would be `side` by ancestry, not a copy by patch-id
    commit(w.dir.path(), "rust/c.rs", "fn c() {}\n");
    git(w.dir.path(), &["cherry-pick", &side]);
    let copy = head(w.dir.path());
    main_at(w.dir.path(), &copy);
    let r = moot(&w.common, Some("r55"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("464 T02"), "{}", r.stdout);
    let line = w.pool().last().unwrap().clone();
    assert_eq!(line["on_main"][0]["copy"], copy.as_str());
    assert_ne!(copy, side);
}

#[test]
fn a_change_of_the_record_alone_needs_its_patch_only() {
    let w = world("moot-record", true);
    commit(
        w.dir.path(),
        "specs/464-x/tasks.md",
        "- [ ] T01 a task\n- [ ] T03 more\n",
    );
    let rec = head(w.dir.path());
    main_at(w.dir.path(), &rec);
    w.add_entry(&json!({"repair": "r56", "kind": "fix", "tasks": ["T03"], "batch": "lane-25", "why": "red", "feature": "464-x", "ejected": [rec]}));
    w.add_lane(&json!({"utc": "2026-11-29T23:41:00Z", "event": "eject", "batch": "lane-25", "change": rec, "repair": "r56", "why": "red"}));
    let r = moot(&w.common, Some("r56"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    // no done line names it: no tasks said
    assert!(!r.stdout.contains("make tick"), "{}", r.stdout);
    assert_eq!(w.pool().last().unwrap()["on_main"][0]["lines"], "0/0");
}

/// A held change's entry filed with no change (a `why` `hold` entry is open with an empty `ejected`): refused, nothing to find.
#[test]
fn an_entry_naming_no_change_is_refused() {
    let w = world("moot-none", true);
    w.add_entry(&json!({"repair": "r64", "kind": "integrate", "why": "hold", "tasks": ["T01"], "batch": "lane-25", "feature": "464-x", "ejected": []}));
    assert!(open(&w.common).iter().any(|r| r.id == "r64"));
    w.refused(
        "r64",
        REASON,
        1,
        "it names no change to find on origin/main",
    );
}

/// Two ejected changes of one task: both found, the task said once.
#[test]
fn two_changes_of_one_task_name_it_once() {
    let w = world("moot-two", true);
    commit(
        w.dir.path(),
        "specs/464-x/tasks.md",
        "- [ ] T01 a task\n- [ ] T05 more\n",
    );
    let rec = head(w.dir.path());
    main_at(w.dir.path(), &rec);
    let done = json!({"utc": "2026-11-29T21:30:00Z", "event": "done", "handed_in": true, "detail": "464 T01", "commit": rec, "tree": "/t"});
    let pool = std::fs::read_to_string(w.common.join("builder-pool.log")).unwrap();
    std::fs::write(
        w.common.join("builder-pool.log"),
        pool + &done.to_string() + "\n",
    )
    .unwrap();
    w.add_entry(&json!({"repair": "r65", "kind": "fix", "tasks": ["T01"], "batch": "lane-27", "why": "red", "feature": "464-x", "ejected": [w.change, rec]}));
    for c in [&w.change, &rec] {
        w.add_lane(&json!({"utc": "2026-11-29T23:45:00Z", "event": "eject", "batch": "lane-27", "change": c, "repair": "r65", "why": "red"}));
    }
    let r = moot(&w.common, Some("r65"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let line = w.pool().last().unwrap().clone();
    assert_eq!(line["on_main"].as_array().unwrap().len(), 2);
    assert_eq!(line["handed"], json!(["464 T01"]));
}

#[test]
fn a_change_this_clone_does_not_hold_is_refused() {
    let w = world("moot-gone", true);
    let gone = "0123456789abcdef0123456789abcdef01234567";
    w.add_entry(&json!({"repair": "r57", "kind": "fix", "tasks": ["T04"], "batch": "lane-25", "why": "red", "feature": "464-x", "ejected": [gone]}));
    w.add_lane(&json!({"utc": "2026-11-29T23:42:00Z", "event": "eject", "batch": "lane-25", "change": gone, "repair": "r57", "why": "red"}));
    w.refused("r57", REASON, 1, "0123456789: no commit this clone holds");
}

#[test]
fn a_main_entry_is_moot_where_main_holds_the_commits_it_names() {
    let w = world("moot-main", true);
    let on = head(w.dir.path());
    w.add_entry(&json!({"repair": "r60", "feature": "464-x", "tasks": [], "kind": "integrate", "ejected": [], "batch": format!("main-{on}"), "why": "main", "units": [], "attempt": "/m.log"}));
    let off = "0123456789abcdef0123456789abcdef01234567";
    w.add_entry(&json!({"repair": "r61", "feature": "464-x", "tasks": [], "kind": "integrate", "ejected": [], "batch": format!("main-{on}-{off}"), "why": "main", "units": [], "attempt": "/m.log"}));
    w.add_entry(&json!({"repair": "r62", "feature": "464-x", "tasks": [], "kind": "integrate", "ejected": [], "batch": "main-", "why": "main", "units": [], "attempt": "/m.log"}));
    w.refused(
        "r61",
        REASON,
        1,
        "0123456789: not an ancestor of origin/main",
    );
    w.refused("r62", REASON, 1, "it names no commit");
    let r = moot(&w.common, Some("r60"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        w.pool().last().unwrap()["on_main"][0]["change"],
        on.as_str()
    );
    assert!(!open(&w.common).iter().any(|r| r.id == "r60"));
}

#[test]
fn a_main_entry_s_own_ends_are_its_main_and_snapshot_keys() {
    let w = world("moot-ends", true);
    let on = head(w.dir.path());
    w.add_entry(&json!({"repair": "r63", "feature": "464-x", "tasks": [], "kind": "integrate", "ejected": [], "batch": "main-x", "why": "main", "units": [], "attempt": "/m.log", "snapshot": on, "main": on}));
    let r = moot(&w.common, Some("r63"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        w.pool().last().unwrap()["on_main"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn an_unwritable_log_writes_nothing_and_says_so() {
    use std::os::unix::fs::PermissionsExt;
    let w = world("moot-unwritable", true);
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    std::fs::set_permissions(&log, std::fs::Permissions::from_mode(0o444)).unwrap();
    let r = moot(&w.common, Some("r51"), Some(REASON), NOW);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("builder-pool.log"), "{}", r.stderr);
}

#[test]
fn a_refusal_names_five_files_and_counts_the_rest() {
    assert_eq!(super::named(&["a".to_owned()]), "a");
    let many: Vec<String> = (0..7).map(|i| format!("f{i}")).collect();
    assert_eq!(super::named(&many), "f0, f1, f2, f3, f4 (+2 more)");
}

#[test]
fn the_verb_reads_r_and_reason_from_the_environment() {
    let w = world("moot-cli", true);
    let vars = [("R", "r51"), ("REASON", REASON)];
    let env = |k: &str| vars.iter().find(|v| v.0 == k).map(|v| v.1.to_owned());
    let said = crate::lane::cli(
        &["moot".to_owned()],
        w.dir.path(),
        Path::new("/nonexistent"),
        &env,
    );
    assert_eq!(said.code, 0, "{said:?}");
    assert_eq!(w.pool().last().unwrap()["event"], "moot");
}
