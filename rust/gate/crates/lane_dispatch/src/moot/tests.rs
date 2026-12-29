// `make repair-moot` on a change handed in, carried onto main, ejected by a revert that main also holds, then restored by hand with
// later work over it. Moot once restored, refused while only reverted; every refusal writes nothing.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};
use karo_gate_task_tree::told::{repo, Told};
use karo_lane::lane_log::{lines_of, mooted};
use karo_queue::builder_queue::repairs::open;
use serde_json::{json, Value};

use super::{moot, RECHECK, SURVIVES};

const REASON: &str = "its code was restored onto main by hand";
const NOW: &str = "2026-11-30T03:00:00Z";
// The knob is a share strictly between none and all, held when the tests compile.
const _: () = assert!(SURVIVES > 0.0 && SURVIVES < 1.0);
const CODE: &str = "fn a() {\n    one();\n    two();\n    three();\n}\n";

struct World {
    dir: Told,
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

// The change handed in and ejected by a revert, both on main; `restored`: then put back, with a later edit over it.
fn world(tag: &str, restored: bool) -> World {
    let dir = repo(tag);
    let common = dir.path().join(".git");
    karo_gate_core::ci::fixtures::tasks(dir.path(), "specs/open/features/464-x", &["T01 a task"]);
    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-qm", "c"]);
    put(dir.path(), "specs/open/features/464-x/plan.md", "### T01\n");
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
    put(dir.path(), ".git/karo-lane/lane.jsonl", &lines(&[eject]));
    let entry = json!({"utc": "2026-11-29T23:37:45Z", "repair": "r51", "feature": "464-x", "tasks": ["T01"], "kind": "fix", "ejected": [change], "batch": "lane-25", "why": "red", "units": [], "attempt": "/a.log"});
    put(dir.path(), ".git/karo-lane/repairs.jsonl", &lines(&[entry]));
    World {
        dir,
        common,
        change,
    }
}

impl World {
    fn pool(&self) -> Vec<Value> {
        lines_of(&self.common.join(karo_text::names::POOL_LOG))
    }

    fn add_entry(&self, e: &Value) {
        let file = self.common.join("karo-lane/repairs.jsonl");
        let text = std::fs::read_to_string(&file).unwrap() + &e.to_string() + "\n";
        std::fs::write(file, text).unwrap();
    }

    fn add_lane(&self, l: &Value) {
        let file = self.common.join("karo-lane/lane.jsonl");
        let text = std::fs::read_to_string(&file).unwrap() + &l.to_string() + "\n";
        std::fs::write(file, text).unwrap();
    }

    // Refused with `code`, its words holding `says`, nothing written.
    fn refused(&self, id: &str, reason: &str, code: i32, says: &str) {
        let before = self.pool();
        let r = moot(&self.common, Some(id), Some(reason), NOW);
        assert_eq!(r.code, code, "{}", r.stderr);
        assert!(r.stderr.contains(says), "{}", r.stderr);
        assert!(r.stdout.is_empty());
        assert_eq!(self.pool(), before);
    }
}

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.change_stands.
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

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.change_stands.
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
    // an arbiter's repair with no ruling to read, and one ruled a process fault: the process may be owed a repair no commit answers
    w.add_entry(&json!({"repair": "r53", "kind": "fix", "tasks": ["T01"], "batch": "lane-26", "why": "arbiter", "feature": "464-x"}));
    w.refused("r53", REASON, 1, "the round arbiter's ruling");
    w.add_entry(&json!({"repair": "r56", "kind": "fix", "tasks": ["T01"], "batch": "lane-26", "why": "arbiter", "feature": "464-x",
        "ejected": [w.change], "units": ["process-fault: build the tooling fix below with its test"], "attempt": "ask:lane-464-T01"}));
    w.add_lane(&json!({"utc": "2026-11-30T01:00:00Z", "event": "eject", "of_batch": "lane-26", "change": w.change, "repair": "r56", "why": "arbiter"}));
    w.refused("r56", REASON, 1, "process-fault");
    // A `continue` that asks work of the change, alone and beside an `accept`: the change's unfixed lines on main do not answer it.
    let r116 = "continue: File T069's second repair and do this: (1) run the suite alone. (2) If it blocks only with T069, fix the hang and resubmit.";
    w.add_entry(&json!({"repair": "r57", "kind": "fix", "tasks": ["T01"], "batch": "lane-26", "why": "arbiter", "feature": "464-x",
        "ejected": [w.change], "units": [r116], "attempt": "ask:lane-464-T01"}));
    w.add_lane(&json!({"utc": "2026-11-30T01:00:00Z", "event": "eject", "of_batch": "lane-26", "change": w.change, "repair": "r57", "why": "arbiter"}));
    w.refused("r57", REASON, 1, "a continue asking work of the change");
    w.add_entry(&json!({"repair": "r58", "kind": "fix", "tasks": ["T01"], "batch": "lane-26", "why": "arbiter", "feature": "464-x",
        "ejected": [w.change], "units": ["accept: the red is the host's", r116], "attempt": "ask:lane-464-T01"}));
    w.add_lane(&json!({"utc": "2026-11-30T01:00:00Z", "event": "eject", "of_batch": "lane-26", "change": w.change, "repair": "r58", "why": "arbiter"}));
    w.refused("r58", REASON, 1, "the round arbiter's ruling");
    // filed and never ejected: not open
    w.add_entry(&json!({"repair": "r54", "kind": "fix", "tasks": ["T01"], "batch": "lane-26", "why": "red", "feature": "464-x", "ejected": [w.change]}));
    w.refused("r54", REASON, 1, "r54 is not open");
}

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.change_stands.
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

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.change_stands.
#[test]
fn a_change_of_the_record_alone_needs_its_patch_only() {
    let w = world("moot-record", true);
    karo_gate_core::ci::fixtures::tasks(w.dir.path(), "specs/open/features/464-x", &["T03 more"]);
    git(w.dir.path(), &["add", "-A"]);
    git(w.dir.path(), &["commit", "-qm", "c"]);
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

// A held change's entry filed with no change (a `why` `hold` entry is open with an empty `ejected`): refused, nothing to find.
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

// Two ejected changes of one task: both found, the task said once.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.change_stands.
#[test]
fn two_changes_of_one_task_name_it_once() {
    let w = world("moot-two", true);
    karo_gate_core::ci::fixtures::tasks(w.dir.path(), "specs/open/features/464-x", &["T05 more"]);
    git(w.dir.path(), &["add", "-A"]);
    git(w.dir.path(), &["commit", "-qm", "c"]);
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

// Asserts REPAIR_CLOSED_WITHOUT_BUILD.change_stands.
#[test]
fn a_change_this_repository_does_not_hold_is_refused() {
    let w = world("moot-gone", true);
    let gone = "0123456789abcdef0123456789abcdef01234567";
    w.add_entry(&json!({"repair": "r57", "kind": "fix", "tasks": ["T04"], "batch": "lane-25", "why": "red", "feature": "464-x", "ejected": [gone]}));
    w.add_lane(&json!({"utc": "2026-11-29T23:42:00Z", "event": "eject", "batch": "lane-25", "change": gone, "repair": "r57", "why": "red"}));
    w.refused(
        "r57",
        REASON,
        1,
        "0123456789: no commit this repository holds",
    );
}

// A `why` `main` entry's line, filed at `utc`, its batch `batch` and `extra` keys over it.
fn main_entry(id: &str, utc: &str, batch: &str, extra: &Value) -> Value {
    let mut e = json!({"utc": utc, "repair": id, "feature": "464-x", "tasks": [], "kind": "integrate", "ejected": [], "batch": batch, "why": "main", "units": [], "attempt": "/m.log"});
    for (k, v) in extra.as_object().unwrap() {
        e[k] = v.clone();
    }
    e
}

// The correctness tier's full run of `snapshot` at `utc`, green or not.
fn check_run(utc: &str, snapshot: &str, green: bool) -> Value {
    let (code, red) = if green {
        (0, json!([]))
    } else {
        (1, json!(["rust/a lint"]))
    };
    json!({"utc": utc, "event": "run", "tier": "check", "id": "check-9", "snapshot": snapshot, "code": code, "red": red, "minutes": 1.0, "attempt": "/c.log"})
}

// The bisection's red merge is on main the moment it is filed (it took main), so main holding it is no evidence. A green correctness
// run after the filing, of a snapshot holding it, is. Here the merge is main's very tip at the filing.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.red_since_passed.
#[test]
fn a_red_merge_s_entry_is_moot_only_on_a_later_green_run_holding_it() {
    let w = world("moot-main-red", true);
    let merge = head(w.dir.path());
    w.add_entry(&main_entry(
        "r60",
        "2026-11-30T02:00:00Z",
        &format!("main-{merge}"),
        &json!({}),
    ));
    w.refused("r60", REASON, 1, "no green correctness run holds it since");
    // a green run from before the filing, a red one after, and a green one of a snapshot without the merge: none is evidence
    commit(w.dir.path(), "rust/z.rs", "fn z() {}\n");
    let later = head(w.dir.path());
    git(
        w.dir.path(),
        &["checkout", "-q", "-b", "before", &format!("{merge}^")],
    );
    commit(w.dir.path(), "rust/y.rs", "fn y() {}\n");
    let without = head(w.dir.path());
    git(w.dir.path(), &["checkout", "-q", "main"]);
    w.add_lane(&check_run("2026-11-30T01:00:00Z", &merge, true));
    w.add_lane(&check_run("2026-11-30T03:00:00Z", &later, false));
    w.add_lane(&check_run("2026-11-30T03:10:00Z", &without, true));
    w.refused("r60", REASON, 1, "no green correctness run holds it since");
    w.add_lane(&check_run("2026-11-30T04:00:00Z", &later, true));
    let r = moot(&w.common, Some("r60"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let line = w.pool().last().unwrap().clone();
    assert_eq!(line["on_main"][0]["change"], merge.as_str());
    assert_eq!(line["on_main"][0]["green"], later.as_str());
    assert!(!open(&w.common).iter().any(|r| r.id == "r60"));
}

// A red merge that has not reached origin/main (develop short of main, the merge on staging alone) is moot on a later green run of a
// snapshot holding it, without waiting on main. Before that run it is refused, naming the run.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.red_since_passed.
#[test]
fn a_red_merge_not_yet_on_main_is_moot_on_a_later_green_run() {
    let w = world("moot-main-red-staging", true);
    let base = head(w.dir.path());
    commit(w.dir.path(), "rust/m.rs", "fn m() {}\n");
    let merge = head(w.dir.path());
    commit(
        w.dir.path(),
        "specs/open/features/464-x/tasks.md",
        "# Tasks, fixed\n",
    );
    let fixed = head(w.dir.path());
    main_at(w.dir.path(), &base);
    w.add_entry(&main_entry(
        "r152",
        "2026-12-02T02:00:00Z",
        &format!("main-{merge}"),
        &json!({}),
    ));
    w.refused("r152", REASON, 1, "no green correctness run holds it since");
    w.add_lane(&check_run("2026-12-02T03:00:00Z", &fixed, true));
    let r = moot(&w.common, Some("r152"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let line = w.pool().last().unwrap().clone();
    assert_eq!(line["on_main"][0]["green"], fixed.as_str());
    assert!(!open(&w.common).iter().any(|r| r.id == "r152"));
}

// A `why` `develop` entry's line (develop's own red, `lane_tier::snapshot::red`), filed at `utc` for snapshot run `batch`.
fn develop_entry(id: &str, utc: &str, batch: &str) -> Value {
    json!({"utc": utc, "repair": id, "feature": "", "tasks": [], "kind": "integrate", "ejected": [], "batch": batch, "why": "develop", "units": ["rust/gate/crates/checks test"], "attempt": "/d.log"})
}

// Develop's own red, cured by another task's hand-in, names no change to find. It is moot on a later green correctness run of a
// snapshot holding the red one, never on one from before the filing, a red one, or one of a snapshot without the red one.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.red_since_passed.
#[test]
fn a_develop_red_is_moot_on_a_later_green_run_holding_its_snapshot() {
    let w = world("moot-develop-red", true);
    let red = head(w.dir.path());
    let mut run = check_run("2026-12-07T17:50:10Z", &red, false);
    run["id"] = json!("check-1670");
    w.add_lane(&run);
    w.add_entry(&develop_entry("r335", "2026-12-07T17:50:16Z", "check-1670"));
    assert!(open(&w.common).iter().any(|r| r.id == "r335"));
    w.refused("r335", REASON, 1, "no green correctness run holds it since");
    commit(w.dir.path(), "rust/cure.rs", "fn cure() {}\n");
    let cured = head(w.dir.path());
    git(
        w.dir.path(),
        &["checkout", "-q", "-b", "aside", &format!("{red}^")],
    );
    commit(w.dir.path(), "rust/x.rs", "fn x() {}\n");
    let without = head(w.dir.path());
    git(w.dir.path(), &["checkout", "-q", "main"]);
    w.add_lane(&check_run("2026-12-07T17:40:00Z", &red, true));
    w.add_lane(&check_run("2026-12-07T17:55:00Z", &cured, false));
    w.add_lane(&check_run("2026-12-07T17:56:00Z", &without, true));
    w.refused("r335", REASON, 1, "no green correctness run holds it since");
    w.add_lane(&check_run("2026-12-07T17:57:00Z", &cured, true));
    let r = moot(&w.common, Some("r335"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("r335 answered moot (1 on staging)"),
        "{}",
        r.stdout
    );
    let line = w.pool().last().unwrap().clone();
    assert_eq!(line["on_main"][0]["change"], red.as_str());
    assert_eq!(line["on_main"][0]["green"], cured.as_str());
    assert!(!open(&w.common).iter().any(|r| r.id == "r335"));
}

// A `develop` entry whose snapshot run the lane's log does not hold has no red snapshot to find a later green run over.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.red_since_passed.
#[test]
fn a_develop_red_with_no_snapshot_run_is_refused() {
    let w = world("moot-develop-none", true);
    w.add_entry(&develop_entry("r336", "2026-12-07T17:50:16Z", "check-8"));
    w.add_lane(&check_run(
        "2026-12-07T18:00:00Z",
        &head(w.dir.path()),
        true,
    ));
    w.refused(
        "r336",
        REASON,
        1,
        "the lane's log holds no run of its snapshot check-8",
    );
}

// The taking of main names main's own tip, an ancestor of every later main: refused whatever the runs say.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.main_repairs_apart.
#[test]
fn a_taking_s_entry_is_refused_as_answered_by_its_hand_in() {
    let w = world("moot-main-take", true);
    let tip = head(w.dir.path());
    w.add_entry(&main_entry(
        "r66",
        "2026-11-30T02:00:00Z",
        &format!("main-{tip}"),
        &json!({}),
    ));
    w.add_lane(
        &json!({"utc": "2026-11-30T02:00:00Z", "event": "take-main", "main": tip, "repair": "r66"}),
    );
    w.add_lane(&check_run("2026-11-30T04:00:00Z", &tip, true));
    w.refused(
        "r66",
        REASON,
        1,
        "a `main` entry is answered by its hand-in",
    );
}

// Develop's snapshot that did not merge clean with main is moot once main holds the snapshot, never where the snapshot end is main's
// own (or under it), which main held from the filing.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.main_repairs_apart.
#[test]
fn an_unmerged_entry_is_moot_once_main_holds_a_snapshot_it_lacked() {
    let w = world("moot-main-unmerged", true);
    let m = head(w.dir.path());
    // its ends the same commit, main's tip: held from the start
    w.add_entry(&main_entry(
        "r63",
        "2026-11-30T02:00:00Z",
        "main-x",
        &json!({"snapshot": m, "main": m}),
    ));
    w.refused(
        "r63",
        REASON,
        1,
        "a `main` entry is answered by its hand-in",
    );
    // a snapshot off main, not yet on it, then merged
    git(
        w.dir.path(),
        &["checkout", "-q", "-b", "develop", &format!("{m}^")],
    );
    commit(w.dir.path(), "rust/d.rs", "fn d() {}\n");
    let d = head(w.dir.path());
    git(w.dir.path(), &["checkout", "-q", "main"]);
    w.add_entry(&main_entry(
        "r67",
        "2026-11-30T02:00:00Z",
        "main-x",
        &json!({"snapshot": d, "main": m}),
    ));
    w.refused("r67", REASON, 1, "not an ancestor of origin/main");
    git(w.dir.path(), &["merge", "-q", "--no-edit", &d]);
    main_at(w.dir.path(), &head(w.dir.path()));
    let r = moot(&w.common, Some("r67"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        w.pool().last().unwrap()["on_main"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    // An entry with neither a `snapshot` nor a `main` key: the batch's two shas are read, and the one not on main named.
    let off = "0123456789abcdef0123456789abcdef01234567";
    w.add_entry(&main_entry(
        "r61",
        "2026-11-30T02:00:00Z",
        &format!("main-{off}-{m}"),
        &json!({}),
    ));
    w.refused(
        "r61",
        REASON,
        1,
        "0123456789: not an ancestor of origin/main",
    );
    w.add_entry(&main_entry(
        "r62",
        "2026-11-30T02:00:00Z",
        "main-",
        &json!({}),
    ));
    w.refused("r62", REASON, 1, "it names no commit");
}

// A code change that only deletes adds no line to measure, and its patch on main would pass it reverted or not, so it is refused
// naming its files.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.change_stands.
#[test]
fn a_deleting_change_reverted_is_refused_naming_its_files() {
    let w = world("moot-delete", true);
    commit(w.dir.path(), "rust/e.rs", "fn e() {\n    eee();\n}\n");
    git(w.dir.path(), &["rm", "-q", "rust/e.rs"]);
    git(w.dir.path(), &["commit", "-qm", "c"]);
    let gone = head(w.dir.path());
    git(w.dir.path(), &["revert", "--no-edit", &gone]);
    main_at(w.dir.path(), &head(w.dir.path()));
    w.add_entry(&json!({"repair": "r68", "kind": "fix", "tasks": ["T06"], "batch": "lane-25", "why": "red", "feature": "464-x", "ejected": [gone]}));
    w.add_lane(&json!({"utc": "2026-11-29T23:46:00Z", "event": "eject", "batch": "lane-25", "change": gone, "repair": "r68", "why": "red"}));
    w.refused("r68", REASON, 1, "adds no code line to measure");
    w.refused("r68", REASON, 1, "rust/e.rs");
}

// A rename with an edit, reverted: its new file's lines are counted (no rename detection), and are not on main.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.change_stands.
#[test]
fn a_renaming_change_reverted_is_refused_on_its_lines() {
    let w = world("moot-rename", true);
    commit(
        w.dir.path(),
        "rust/f.rs",
        "fn f() {\n    one();\n    two();\n    three();\n    four();\n}\n",
    );
    git(w.dir.path(), &["mv", "rust/f.rs", "rust/g.rs"]);
    put(
        w.dir.path(),
        "rust/g.rs",
        "fn f() {\n    one();\n    two();\n    three();\n    five();\n}\n",
    );
    git(w.dir.path(), &["add", "-A"]);
    git(w.dir.path(), &["commit", "-qm", "c"]);
    let moved = head(w.dir.path());
    git(w.dir.path(), &["revert", "--no-edit", &moved]);
    main_at(w.dir.path(), &head(w.dir.path()));
    w.add_entry(&json!({"repair": "r69", "kind": "fix", "tasks": ["T07"], "batch": "lane-25", "why": "red", "feature": "464-x", "ejected": [moved]}));
    w.add_lane(&json!({"utc": "2026-11-29T23:47:00Z", "event": "eject", "batch": "lane-25", "change": moved, "repair": "r69", "why": "red"}));
    w.refused("r69", REASON, 1, "rust/g.rs (0/6)");
}

// A change on main that no revert names, three of its five lines reworded by a later landed task: the reworded lines stand, so it is
// moot, though only two of the five are there word for word.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.change_stands.
#[test]
fn a_change_reworded_by_later_work_stands_and_is_moot() {
    let w = world("moot-reworded", true);
    commit(
        w.dir.path(),
        "rust/h.rs",
        "fn h() {\n    one();\n    two();\n    three();\n}\n",
    );
    let change = head(w.dir.path());
    commit(
        w.dir.path(),
        "rust/h.rs",
        "fn h() {\n    uno();\n    dos();\n    tres();\n}\n",
    );
    main_at(w.dir.path(), &head(w.dir.path()));
    w.add_entry(&json!({"repair": "r70", "kind": "fix", "tasks": ["T08"], "batch": "lane-11", "why": "red", "feature": "464-x", "ejected": [change]}));
    w.add_lane(&json!({"utc": "2026-11-29T23:48:00Z", "event": "eject", "batch": "lane-11", "change": change, "repair": "r70", "why": "red"}));
    let r = moot(&w.common, Some("r70"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let line = w.pool().last().unwrap().clone();
    assert_eq!(line["on_main"][0]["lines"], "5/5");
    assert_eq!(line["on_main"][0]["reworded"], 3);
}

// A line its revert took out is not credited, though a later commit put back a reworded line in its place.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.change_stands.
#[test]
fn a_reverted_change_put_back_reworded_is_still_refused() {
    let w = world("moot-revert-reworded", false);
    commit(
        w.dir.path(),
        "rust/a.rs",
        "fn a() {\n    uno();\n    dos();\n    tres();\n}\n",
    );
    main_at(w.dir.path(), &head(w.dir.path()));
    w.refused(
        "r51",
        REASON,
        1,
        "only 2 of the 5 code lines it adds stand on origin/main",
    );
}

#[test]
fn an_unwritable_log_writes_nothing_and_says_so() {
    use std::os::unix::fs::PermissionsExt;
    let w = world("moot-unwritable", true);
    let log = w.common.join(karo_text::names::POOL_LOG);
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
    let said = crate::moot::cli(&w.common, w.dir.path(), &env);
    assert_eq!(said.code, 0, "{said:?}");
    assert_eq!(w.pool().last().unwrap()["event"], "moot");
}

// An arbiter's repair ruled `continue`, to resubmit the change as it stands, whose change a later task put back on main. Its ruling
// asks nothing of the process, so it closes moot like any other; a ruling naming a process fault does not.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.ruled_work_done.
#[test]
fn an_arbiter_s_continue_repair_whose_change_stands_on_main_is_moot() {
    let w = world("moot-arbiter-continue", true);
    w.add_entry(&json!({"utc": "2026-11-30T01:00:06Z", "repair": "r117", "feature": "464-x", "tasks": ["T01"], "kind": "fix",
        "ejected": [w.change], "batch": "lane-26", "why": "arbiter", "attempt": "ask:lane-464-T01",
        "units": ["continue: Resubmit 464 T01 with no repair, on a develop that already holds the fix."]}));
    w.add_lane(&json!({"utc": "2026-11-30T01:00:06Z", "event": "eject", "of_batch": "lane-26", "change": w.change, "repair": "r117", "why": "arbiter"}));
    assert!(open(&w.common).iter().any(|r| r.id == "r117"));
    let r = moot(&w.common, Some("r117"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("r117 answered moot (1 on origin/main)"),
        "{}",
        r.stdout
    );
    let pool = w.pool();
    assert_eq!(mooted(&pool, "r117"), Some(REASON));
    assert!(!open(&w.common).iter().any(|r| r.id == "r117"));
}

// An arbiter's repair ruled `accept:` asks nothing of the change or the process: it closes moot once its change stands on main.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.ruled_work_done.
#[test]
fn an_arbiter_s_accept_repair_whose_change_stands_on_main_is_moot() {
    let w = world("moot-arbiter-accept", true);
    w.add_entry(&json!({"utc": "2026-11-30T01:00:06Z", "repair": "r118", "feature": "464-x", "tasks": ["T01"], "kind": "fix",
        "ejected": [w.change], "batch": "lane-26", "why": "arbiter", "attempt": "ask:lane-464-T01",
        "units": ["accept: the red was the host's load, not the change's."]}));
    w.add_lane(&json!({"utc": "2026-11-30T01:00:06Z", "event": "eject", "of_batch": "lane-26", "change": w.change, "repair": "r118", "why": "arbiter"}));
    let r = moot(&w.common, Some("r118"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(mooted(&w.pool(), "r118"), Some(REASON));
}

// A change reverted on main but put back on `staging` alone (develop not yet on main) is moot on staging's evidence, its line saying
// where. It is refused while staging too holds it only reverted.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.change_stands.
#[test]
fn a_change_restored_on_staging_alone_is_moot_there() {
    let w = world("moot-staging", false);
    // staging, at main's revert: still only reverted - refused, naming both
    git(w.dir.path(), &["update-ref", "refs/heads/staging", "HEAD"]);
    w.refused(
        "r51",
        REASON,
        1,
        "only 0 of the 5 code lines it adds stand on staging",
    );
    commit(
        w.dir.path(),
        "rust/a.rs",
        "fn a() {\n    one();\n    two();\n    three();\n    four();\n}\n",
    );
    git(w.dir.path(), &["update-ref", "refs/heads/staging", "HEAD"]);
    let r = moot(&w.common, Some("r51"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("r51 answered moot (1 on staging)"),
        "{}",
        r.stdout
    );
    let pool = w.pool();
    let line = pool.last().unwrap();
    assert_eq!(line["on_main"][0]["on"], "staging");
    assert_eq!(line["on_main"][0]["lines"], "5/5");
    assert!(open(&w.common).is_empty());
}

// A fix-up handed in after the lane ended its batch is moot on the ending alone: a moot line, and its done refs parked at
// `refs/karo/fixup-ended/<batch>`. One whose batch still runs is refused.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.fixup_ends_with_batch.
#[test]
fn a_fix_up_whose_batch_ended_is_answered_moot_and_its_done_refs_parked() {
    let w = world("moot-ended-fixup", true);
    let root = w.dir.path();
    w.add_entry(&json!({"repair": "r124", "kind": "fixup", "feature": "463-x", "tasks": ["463:T115", "468:T55"], "batch": "lane-78", "why": "fixup"}));
    w.add_lane(&json!({"event": "fixup", "batch": "lane-78", "repair": "r124"}));
    w.refused(
        "r124",
        REASON,
        1,
        "a batch's fix-up whose batch has not ended",
    );
    let fix = head(root);
    for r in ["refs/karo/done/463-T115", "refs/karo/done/468-T55"] {
        git(root, &["update-ref", r, &fix]);
    }
    let pool = std::fs::read_to_string(w.common.join(karo_text::names::POOL_LOG)).unwrap();
    let answer = json!({"event": "done", "commit": fix, "repair_of": "r124", "detail": "463 463:T115,468:T55"});
    put(root, ".git/builder-pool.log", &format!("{pool}{answer}\n"));
    w.add_lane(&json!({"event": "landed", "batch": "lane-78", "ended": {"why": "superseded"}}));
    let r = moot(&w.common, Some("r124"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("r124 answered moot (its batch lane-78 has ended): refs/karo/done/463-T115, refs/karo/done/468-T55 parked at refs/karo/fixup-ended/lane-78"),
        "{}",
        r.stdout
    );
    let pool = w.pool();
    let line = pool.last().unwrap();
    assert_eq!(line["event"], "moot");
    assert_eq!(line["repair_of"], "r124");
    assert_eq!(line["batch"], "lane-78");
    assert_eq!(line["changes"], json!([fix]));
    assert_eq!(mooted(&pool, "r124"), Some(REASON));
    assert_eq!(git(root, &["for-each-ref", "refs/karo/done/"]), "");
    assert_eq!(
        git(root, &["rev-parse", "refs/karo/fixup-ended/lane-78"]),
        fix
    );
    // answered once: a second is refused
    w.refused("r124", REASON, 1, "r124 is not open");
}

// An ended batch's fix-up never handed in parks nothing and says so; an unwritable log writes nothing.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.fixup_ends_with_batch.
#[test]
fn an_ended_fix_up_never_handed_in_parks_nothing_and_an_unwritable_log_refuses() {
    use std::os::unix::fs::PermissionsExt;
    let w = world("moot-ended-unbuilt", true);
    w.add_entry(&json!({"repair": "r130", "kind": "fixup", "tasks": ["T01"], "batch": "lane-90", "why": "fixup"}));
    w.add_lane(&json!({"event": "fixup", "batch": "lane-90", "repair": "r130"}));
    w.add_lane(&json!({"event": "stop", "batch": "lane-90"}));
    let log = w.common.join(karo_text::names::POOL_LOG);
    std::fs::set_permissions(&log, std::fs::Permissions::from_mode(0o444)).unwrap();
    let r = moot(&w.common, Some("r130"), Some(REASON), NOW);
    assert_eq!((r.code, r.stdout.as_str()), (1, ""));
    assert!(r.stderr.contains("builder-pool.log"), "{}", r.stderr);
    std::fs::set_permissions(&log, std::fs::Permissions::from_mode(0o644)).unwrap();
    let r = moot(&w.common, Some("r130"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains(
            "r130 answered moot (its batch lane-90 has ended): no done ref stood at its commits"
        ),
        "{}",
        r.stdout
    );
    assert_eq!(w.pool().last().unwrap()["parked"], json!([]));
}

// The reply's count of where each change was found: main alone, staging alone, or both counted.
#[test]
fn where_found_counts_each_base() {
    let at = |on: &str| json!({"on": on});
    assert_eq!(super::where_found(&[at("origin/main")]), "1 on origin/main");
    assert_eq!(super::where_found(&[at("staging")]), "1 on staging");
    assert_eq!(
        super::where_found(&[at("origin/main"), at("staging"), at("staging")]),
        "1 on origin/main, 2 on staging"
    );
}

// A moot BY CHANGE is refused, with nothing written, without a change or a reason, for a sha the repository lacks, a change never
// ejected and one already mooted so. For an ejected change it is written once, naming its repair, and read by `change_mooted`.
#[test]
fn a_moot_by_change_answers_an_ejected_change_once() {
    let w = world("moot-change", false);
    let before = w.pool();
    let no = |change: Option<&str>, reason: Option<&str>, code: i32, says: &str| {
        let r = super::moot_change(&w.common, change, reason, NOW);
        assert_eq!(r.code, code, "{}", r.stderr);
        assert!(r.stderr.contains(says), "{}", r.stderr);
        assert_eq!(w.pool(), before);
    };
    no(None, Some(REASON), 2, "C=<the ejected change's sha>");
    no(Some(&w.change), Some("short"), 2, "two words or more");
    no(
        Some("0123456789"),
        Some(REASON),
        1,
        "no commit this repository holds",
    );
    let tasks = git(w.dir.path(), &["rev-parse", "HEAD~2"]);
    no(Some(&tasks), Some(REASON), 1, "is not ejected by the lane");
    assert!(!super::change_mooted(&before, &w.change));
    let r = super::moot_change(&w.common, Some(&w.change[..10]), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("its repair r51 stays"), "{}", r.stdout);
    let line = w.pool().last().unwrap().clone();
    assert_eq!(line[super::CHANGE_OF], w.change.as_str());
    assert_eq!(line["repair"], "r51");
    assert!(super::change_mooted(&w.pool(), &w.change));
    // it closes no repair entry: r51 is still open
    assert!(open(&w.common).iter().any(|r| r.id == "r51"));
    let after = w.pool();
    let again = super::moot_change(&w.common, Some(&w.change), Some(REASON), NOW);
    assert_eq!(again.code, 1);
    assert!(
        again.stderr.contains("answered moot by change already"),
        "{}",
        again.stderr
    );
    assert_eq!(w.pool(), after);
}

// A held change names no repair, and the verb routes `C=` with no `R=` to the moot by change.
#[test]
fn the_verb_routes_c_to_a_moot_by_change_of_a_held_change() {
    let w = world("moot-cli-change", false);
    let lane = w.common.join("karo-lane/lane.jsonl");
    let held = std::fs::read_to_string(&lane)
        .unwrap()
        .replace("\"repair\":\"r51\"", "\"repair\":null");
    std::fs::write(&lane, held).unwrap();
    let vars = [("C", w.change.as_str()), ("REASON", REASON)];
    let env = |k: &str| vars.iter().find(|v| v.0 == k).map(|v| v.1.to_owned());
    let said = crate::moot::cli(&w.common, w.dir.path(), &env);
    assert_eq!(said.code, 0, "{said:?}");
    assert!(
        said.stdout
            .contains("it names no repair (held for the round arbiter)"),
        "{}",
        said.stdout
    );
    assert_eq!(w.pool().last().unwrap()["repair"], "");
}

// A moot by change whose pool log cannot be written refuses, naming the log, and writes nothing.
#[test]
fn a_moot_by_change_with_an_unwritable_log_refuses() {
    use std::os::unix::fs::PermissionsExt;
    let w = world("moot-change-unwritable", false);
    let log = w.common.join(karo_text::names::POOL_LOG);
    std::fs::set_permissions(&log, std::fs::Permissions::from_mode(0o444)).unwrap();
    let r = super::moot_change(&w.common, Some(&w.change), Some(REASON), NOW);
    assert_eq!((r.code, r.stdout.as_str()), (1, ""));
    assert!(r.stderr.contains("builder-pool.log"), "{}", r.stderr);
}

// The round arbiter's `continue` asked another route of the change, and a hand-in had carried it out before the repair was filed.
// `make repair-moot` alone refuses it as a ruling asking work of the change; `BY=<the hand-in's commit>` closes it on that hand-in.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.ruled_work_done.
#[test]
fn the_verb_closes_an_arbiter_s_repair_by_the_hand_in_named_in_by() {
    let w = world("moot-cli-by", false);
    w.add_entry(&json!({"utc": "2026-11-30T01:00:06Z", "repair": "r359", "feature": "464-x", "tasks": ["T01"], "kind": "fix",
        "ejected": [w.change], "batch": "lane-26", "why": "arbiter", "attempt": "ask:lane-464-T01",
        "units": ["continue: Re-apply the change's content as a 477 task and land it under that id."]}));
    w.add_lane(&json!({"utc": "2026-11-30T01:00:00Z", "event": "eject", "of_batch": "lane-26", "change": w.change, "repair": "r359", "why": "arbiter"}));
    commit(w.dir.path(), "rust/b.rs", CODE);
    let by = head(w.dir.path());
    git(w.dir.path(), &["update-ref", "refs/heads/staging", &by]);
    let done = json!({"utc": "2026-11-30T00:30:00Z", "event": "done", "handed_in": true, "detail": "477 T165", "commit": by, "tree": "/t"});
    let log = w.common.join(karo_text::names::POOL_LOG);
    std::fs::write(
        &log,
        std::fs::read_to_string(&log).unwrap() + &done.to_string() + "\n",
    )
    .unwrap();
    let vars = [("R", "r359"), ("REASON", REASON), ("BY", &by[..10])];
    let env = |k: &str| vars.iter().find(|v| v.0 == k).map(|v| v.1.to_owned());
    let said = crate::moot::cli(&w.common, w.dir.path(), &env);
    assert_eq!(said.code, 0, "{said:?}");
    let pool = w.pool();
    assert_eq!(mooted(&pool, "r359"), Some(REASON));
    assert_eq!(pool.last().unwrap()["carried_by"], by.as_str());
    assert!(!open(&w.common).iter().any(|r| r.id == "r359"));
}

// A fix-up whose stopped carry its batch's end filed is answered moot by that filing; a repair that is no fix-up is not.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.fixup_ends_with_batch.
#[test]
fn a_fix_up_filed_by_its_batch_s_end_is_answered_by_the_filing() {
    let w = world("moot-filed", true);
    w.add_entry(&json!({"repair": "r331", "kind": "fixup", "tasks": ["T01"], "batch": "lane-280", "why": "fixup"}));
    w.add_lane(&json!({"event": "fixup", "batch": "lane-280", "repair": "r331"}));
    w.add_lane(&json!({"event": "stop", "batch": "lane-280"}));
    assert!(!super::filed(&w.common, "r51", "lane-280", "r332", NOW));
    assert!(super::filed(&w.common, "r331", "lane-280", "r332", NOW));
    let reason = "its delta filed as integrate repair r332 by its batch's end (477 T127)";
    assert_eq!(mooted(&w.pool(), "r331"), Some(reason));
}

// The same entry is moot on its red tests run green on `staging`'s tip since its filing: never on a run of another repair, one from
// before the filing, or one a later red run follows.
// Asserts REPAIR_CLOSED_WITHOUT_BUILD.red_since_passed.
#[test]
fn a_develop_red_is_moot_on_its_own_tests_run_green_on_the_tip_since_its_filing() {
    let w = world("moot-develop-tip", true);
    w.add_entry(&develop_entry("r335", "2026-12-07T17:50:16Z", "check-1670"));
    let ran = |repair: &str, utc: &str, code: i32| {
        w.add_lane(&json!({"utc": utc, "event": RECHECK, "tier": "check", "id": "check-1670", "snapshot": "aa", "staging": "bb", "repair": repair, "code": code, "attempt": "/t.log"}));
    };
    let missing = "holds no run of its snapshot check-1670";
    ran("r336", "2026-12-07T17:51:00Z", 0);
    w.refused("r335", REASON, 1, missing);
    ran("r335", "2026-12-07T17:50:00Z", 0);
    w.refused("r335", REASON, 1, missing);
    ran("r335", "2026-12-07T17:52:00Z", 0);
    ran("r335", "2026-12-07T17:53:00Z", 2);
    w.refused("r335", REASON, 1, missing);
    ran("r335", "2026-12-07T17:54:00Z", 0);
    let r = moot(&w.common, Some("r335"), Some(REASON), NOW);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("1 on staging"), "{}", r.stdout);
}

// Would catch an added line that opens as a diff's header does taken for the next file's name, the lines after it counted under that.
#[test]
fn an_added_line_that_opens_with_plus_signs_is_its_file_s() {
    let w = world("moot-plus-signs", false);
    commit(w.dir.path(), "rust/b.rs", "one\n++ b/two\nthree\n");
    let lines = ["one", "++ b/two", "three"].map(str::to_owned).to_vec();
    assert_eq!(
        super::added(w.dir.path(), &head(w.dir.path())),
        [("rust/b.rs".to_owned(), lines)]
    );
}
