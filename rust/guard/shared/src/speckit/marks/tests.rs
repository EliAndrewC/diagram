//! The started-task marks (feature 451 T254): one a task, a tree's own newest, the legacy mark as the main worktree's oldest, the
//! set-down's clear of one tree's and the landing's removal.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{all, clear, end_in, of_tree, remove, tasks_of, write, LEGACY};
use crate::tempdir::TempDir;
use crate::tool::ask;

fn git(at: &Path, args: &[&str]) {
    let said = ask(at, "git", args, "");
    assert!(said.ok(), "git {args:?}: {}", said.err);
}

/// The develop branch layout as a real repository under `at` (476 T10): the checkout `diagram`, the coordinator's tree and a
/// builder's (`.worktrees/coordinator`, `.worktrees/b1`) linked worktrees of it, and the registry naming the coordinator's. Answers
/// the checkout and the two trees.
fn layout(at: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let checkout = at.join("diagram");
    std::fs::create_dir_all(&checkout).unwrap();
    git(&checkout, &["init", "-q"]);
    let id = ["-c", "user.email=t@t", "-c", "user.name=t"];
    let base = [&id[..], &["commit", "-q", "--allow-empty", "-m", "base"]].concat();
    git(&checkout, &base);
    let [coord, b1] = ["coordinator", "b1"].map(|r| checkout.join(".worktrees").join(r));
    for tree in [&coord, &b1] {
        let add = ["worktree", "add", "-q", "--detach", &tree.to_string_lossy()];
        git(&checkout, &add);
    }
    let entry = crate::builder_pool::Tree {
        tree: coord.clone(),
        feature: String::new(),
        tasks: vec![crate::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    crate::builder_pool::write(&checkout.join(".git"), &[entry]).unwrap();
    (checkout, coord, b1)
}

// GUARD_EDIT_OK: feature 476 T10 - step 11 unit R-G8: the marks' worlds built in the develop branch layout alone
/// RED FIRST: two worktrees each start a task; each tree reads its own, neither start moves the other's, and the coordinator's
/// tree, the one the registry names (463 T010), reads the one-mark file of before until its next start replaces it - never the
/// checkout, the mirror, though it holds the common directory.
#[test]
fn each_tree_keeps_its_own_mark() {
    let d = TempDir::new("guard-marks");
    let (checkout, at, other) = layout(&d.canonicalize().unwrap());
    let common = checkout.join(".git");
    assert!(of_tree(&at).unwrap().is_null());
    assert!(of_tree(Path::new("/no/such/dir")).unwrap().is_null());
    std::fs::write(common.join(LEGACY), r#"{"feature": "9-x", "task": "T01"}"#).unwrap();
    assert_eq!(of_tree(&at).unwrap()["task"], "T01");
    // the legacy mark is the coordinator's, its tree never gone, and neither another tree's nor the checkout's
    let legacy = &all(&common)[0];
    assert_eq!(legacy["tree"], json!(at.to_string_lossy()));
    assert!(!super::gone(&common, legacy));
    assert!(of_tree(&other).unwrap().is_null());
    assert!(of_tree(&checkout).unwrap().is_null());
    let theirs = json!({"feature": "9-x", "task": "T02"});
    write(&common, &other, theirs, "2026-11-25T10:00:00Z").unwrap();
    assert_eq!(of_tree(&at).unwrap()["task"], "T01");
    assert_eq!(of_tree(&other).unwrap()["task"], "T02");
    let bundle = json!({"feature": "9-x", "task": "T03", "tasks": ["T03", "T04"]});
    write(&common, &at, bundle, "2026-11-25T10:00:01Z").unwrap();
    // the main worktree's start replaces the legacy mark
    assert!(!common.join(LEGACY).exists());
    assert_eq!(of_tree(&at).unwrap()["task"], "T03");
    assert_eq!(of_tree(&other).unwrap()["task"], "T02");
    let tasks: Vec<Vec<String>> = all(&common).iter().map(tasks_of).collect();
    assert_eq!(
        tasks,
        [
            vec!["T02".to_owned()],
            vec!["T03".to_owned(), "T04".to_owned()]
        ]
    );
    // a set-down clears its own tree's marks of the feature, not another worktree's
    assert_eq!(clear(&common, &at, "8-y"), None);
    assert_eq!(clear(&common, &at, "9-x").as_deref(), Some("T03"));
    assert_eq!(of_tree(&other).unwrap()["task"], "T02");
    // ...and another worktree's set-down leaves the legacy mark, the main worktree's, where it is
    std::fs::write(common.join(LEGACY), r#"{"feature": "9-x", "task": "T09"}"#).unwrap();
    assert_eq!(clear(&common, &other, "8-y"), None);
    assert!(common.join(LEGACY).exists());
    std::fs::write(common.join(LEGACY), r#"{"feature": "9-x"}"#).unwrap();
    assert_eq!(clear(&common, &at, "9-x").as_deref(), Some("None"));
    // a landing removes its tasks' marks, its feature named by number
    remove(&common, "8", &["T02".to_owned()]);
    assert_eq!(all(&common).len(), 1);
    remove(&common, "9", &["T02".to_owned()]);
    assert!(all(&common).is_empty());
    // a legacy mark that is not JSON, or not an object, is none in the list, and read as written for its readers
    std::fs::write(common.join(LEGACY), "[1]").unwrap();
    assert!(all(&common).is_empty());
    assert!(of_tree(&at).unwrap().is_array());
    std::fs::write(common.join(LEGACY), "not json").unwrap();
    assert!(of_tree(&at).unwrap().is_null());
    std::fs::remove_file(common.join(LEGACY)).unwrap();
    std::os::unix::fs::symlink("/proc/self/mem", common.join(LEGACY)).unwrap();
    assert!(of_tree(&at).is_err());
    std::fs::remove_file(common.join(LEGACY)).unwrap();
    // a mark that cannot be written is the start's error
    std::fs::write(common.join(super::DIR).join("7-z"), "").unwrap();
    let blocked = json!({"feature": "7-z", "task": "T1"});
    assert!(write(&common, &at, blocked, "x").is_err());
    let key = super::tree_key(&at);
    std::fs::create_dir_all(common.join(super::DIR).join("6-w/T1").join(&key)).unwrap();
    let blocked = json!({"feature": "6-w", "task": "T1"});
    assert!(write(&common, &at, blocked, "x").is_err());
}

/// 451 T369 (its red is the task crate's `a_task_started_in_two_trees_keeps_each_tree_s_mark`): a task started in two trees keeps a mark in each - the second start moves no other tree's, a tree's own
/// next start replaces its own (in the layout of before T369 too), the landing's sweep removes every tree's, and a mark that cannot
/// be replaced is the start's error.
#[test]
fn a_task_started_in_two_trees_keeps_a_mark_in_each() {
    // the develop branch layout, the registry naming the coordinator's tree: it and a builder's start the task
    let checkout = crate::checks::testkit::new_layout("guard-marks-two", true);
    let common = checkout.join(".git");
    let (at, other) = (
        checkout.join(".worktrees/coordinator"),
        checkout.join(".worktrees/b1"),
    );
    let mark = || json!({"feature": "9-x", "task": "T01"});
    let trees = || -> Vec<String> {
        let all = all(&common);
        all.iter()
            .map(|m| m["tree"].as_str().unwrap_or_default().to_owned())
            .collect()
    };
    // this tree's mark in the layout of before T369, which its next start replaces
    let old = common.join(super::DIR).join("9-x/T01.json");
    std::fs::create_dir_all(old.parent().unwrap()).unwrap();
    let text = format!(
        r#"{{"feature": "9-x", "task": "T01", "tree": "{}", "utc": "2026-11-24T00:00:00Z"}}"#,
        at.display()
    );
    std::fs::write(&old, text).unwrap();
    assert_eq!(
        super::own_file(&common, "9-x", "T01", &at),
        Some(old.clone())
    );
    assert_eq!(super::own_file(&common, "9-x", "T01", &other), None);
    write(&common, &other, mark(), "2026-11-25T10:00:00Z").unwrap();
    write(&common, &at, mark(), "2026-11-25T10:00:01Z").unwrap();
    assert!(!old.exists());
    let both = vec![
        other.to_string_lossy().into_owned(),
        at.to_string_lossy().into_owned(),
    ];
    assert_eq!(trees(), both);
    // started again here: still one mark a tree
    write(&common, &at, mark(), "2026-11-25T10:00:02Z").unwrap();
    assert_eq!(trees(), both);
    assert_eq!(all(&common)[1]["utc"], "2026-11-25T10:00:02Z");
    // the set-down of one tree clears its own file alone
    assert_eq!(clear(&common, &at, "9-x").as_deref(), Some("T01"));
    assert_eq!(trees(), [other.to_string_lossy().into_owned()]);
    write(&common, &at, mark(), "2026-11-25T10:00:03Z").unwrap();
    // an empty id removes nothing; the landing's sweep removes every tree's mark of the task
    remove(&common, "9", &[String::new()]);
    assert_eq!(all(&common).len(), 2);
    remove(&common, "9", &["T01".to_owned()]);
    assert!(all(&common).is_empty());
    // this tree's earlier mark that cannot be removed is the start's error
    write(&common, &at, mark(), "2026-11-25T10:00:04Z").unwrap();
    let task = common.join(super::DIR).join("9-x/T01");
    let mode = |m: &str| {
        let chmod = std::process::Command::new("chmod")
            .args([m, &task.to_string_lossy()])
            .status();
        assert!(chmod.unwrap().success());
    };
    mode("555");
    let refused = write(&common, &at, mark(), "2026-11-25T10:00:05Z");
    mode("755");
    assert!(refused.is_err());
    // a tree that cannot be resolved is keyed by its path as written
    write(&common, Path::new("/no/such/tree"), mark(), "x").unwrap();
    assert!(task.join("_no_such_tree.json").is_file());
}

/// RED FIRST (451 T359): a start and the `unstart` row after it read as no start - EVERY earlier start of that feature and task in
/// that tree (the mark is the truth: one mark a task, gone at the unstart, however many times the task was started), another tree's
/// and a later one kept - and every other line stays as written.
#[test]
fn a_start_and_its_unstart_read_as_no_start() {
    use super::{live_starts, starts_text, STARTS};
    let start = |f: &str, t: &str, tree: &str| {
        format!(
            "{{\"feature\": \"{f}\", \"task\": \"{t}\", \"utc\": \"u\", \"tree\": \"{tree}\"}}\n"
        )
    };
    let undo = |f: &str, t: &str, tree: &str| {
        format!("{{\"tree\": \"{tree}\", \"unstart\": {{\"feature\": \"{f}\", \"task\": \"{t}\"}}, \"utc\": \"u\"}}\n")
    };
    // no undo: the text as written, a line that is no JSON among it
    let plain = format!("{}not json\n", start("9-x", "T1", "/a"));
    assert_eq!(live_starts(&plain), plain);
    // every earlier start of the task in the tree gone - started twice there, and once before rows named their tree (any tree's);
    // another tree's, another task's and another feature's kept
    let old = "{\"feature\": \"9-x\", \"task\": \"T1\", \"utc\": \"old\"}\n";
    let text = [
        old.to_owned(),
        start("9-x", "T1", "/a"),
        start("9-x", "T1", "/a"),
        start("9-x", "T1", "/b"),
        start("9-x", "T2", "/a"),
        start("8-y", "T1", "/a"),
        "not json\n".to_owned(),
        undo("9-x", "T1", "/a"),
    ]
    .concat();
    let want = [
        start("9-x", "T1", "/b"),
        start("9-x", "T2", "/a"),
        start("8-y", "T1", "/a"),
        "not json\n".to_owned(),
    ]
    .concat();
    assert_eq!(live_starts(&text), want);
    // a second undo finds nothing of its own left and takes no other tree's
    let twice = format!("{text}{}", undo("9-x", "T1", "/a"));
    assert_eq!(live_starts(&twice), want);
    // an undo with nothing to answer, a row whose `unstart` is no object, and a start made again after the undo
    assert_eq!(live_starts(&undo("9-x", "T7", "/a")), "");
    let no_object = "{\"unstart\": 1, \"feature\": \"9-x\", \"task\": \"T1\"}\n";
    assert_eq!(live_starts(no_object), no_object);
    let again = [
        start("9-x", "T1", "/a"),
        undo("9-x", "T1", "/a"),
        start("9-x", "T1", "/a"),
    ]
    .concat();
    assert_eq!(live_starts(&again), start("9-x", "T1", "/a"));
    // the log read under a directory, "" where there is none
    let d = TempDir::new("guard-marks-starts");
    assert_eq!(starts_text(&d), "");
    std::fs::write(d.join(STARTS), &again).unwrap();
    assert_eq!(starts_text(&d), start("9-x", "T1", "/a"));
}

/// 461 T110: a hand-in ends its tasks' marks in ITS tree - both layouts, a bundle's one mark with its first task, its feature named
/// by number - and leaves another tree's, another task's and another feature's.
#[test]
fn a_hand_in_ends_its_tree_s_marks_of_its_tasks_alone() {
    // the develop branch layout, the registry naming the coordinator's tree: a builder's tree hands in beside it
    let checkout = crate::checks::testkit::new_layout("guard-marks-end", true);
    let common = checkout.join(".git");
    let (at, pool) = (
        checkout.join(".worktrees/coordinator"),
        checkout.join(".worktrees/b1"),
    );
    let at_ = |tree: &Path, feature: &str, task: &str| {
        let mark = json!({"feature": feature, "task": task, "tasks": [task, "T09"]});
        write(&common, tree, mark, "2026-11-28T11:42:00Z").unwrap();
    };
    at_(&pool, "9-x", "T01");
    at_(&pool, "9-x", "T02");
    at_(&pool, "19-y", "T01");
    at_(&at, "9-x", "T01");
    // a mark of the layout of before 451 T369, the same tree's
    let old = json!({"feature": "9-x", "task": "T01", "tree": pool.to_string_lossy(), "utc": "2026-11-28T11:00:00Z"});
    std::fs::write(common.join("task-marks/9-x/T01.json"), old.to_string()).unwrap();
    assert_eq!(all(&common).len(), 5);
    assert_eq!(end_in(&common, &pool, "9", &["T01".to_owned()]), 2);
    let left: Vec<String> = all(&common)
        .iter()
        .map(|m| {
            let tree = if m["tree"] == json!(pool.to_string_lossy()) {
                "pool"
            } else {
                "coordinator"
            };
            format!(
                "{tree} {} {}",
                m["feature"].as_str().unwrap(),
                m["task"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(
        left,
        ["pool 19-y T01", "coordinator 9-x T01", "pool 9-x T02"]
    );
    assert_eq!(end_in(&common, &pool, "9-x", &["T01".to_owned()]), 0);
    assert_eq!(end_in(&common, &pool, "7", &["T02".to_owned()]), 0);
}
