//! A held tree the watchdog mends itself (477 T547): freed where its run-list builder ended since the hold with its report written
//! and nothing left in it, left to its end's line where that end owed the session and work stands in it, else the orphan finding.

use std::path::{Path, PathBuf};

use l7r_shared::builder_pool::Tree;
use l7r_shared::tempdir::TempDir;
use serde_json::{json, Value};

use super::{clean, ended_in, heal, Heal};

fn b1() -> Tree {
    Tree {
        tree: PathBuf::from("/w/b1"),
        feature: "477".to_owned(),
        tasks: vec!["T531".to_owned()],
        since: "2026-12-14T18:37:06Z".to_owned(),
    }
}

fn mv(utc: &str, fields: &Value) -> Value {
    let mut l = json!({"utc": utc, "event": "move"});
    for (k, v) in fields.as_object().unwrap() {
        l[k] = v.clone();
    }
    l
}

/// 477 T531's b1 on 2026-12-14: dispatched 18:36:57Z (before its `since`, the sweep's stamp), ended 18:59:41Z.
fn run(owes: bool) -> Vec<Value> {
    let out = "/agents/run-477-T531.log";
    vec![
        // an earlier run of the same task in another tree, and one ended before this hold
        mv(
            "2026-12-14T10:00:00Z",
            &json!({"move": "run-dispatch", "task": "477 T531", "agent_log": "/a/old.log", "builder": "/w/b2", "report": "/r/old.md"}),
        ),
        mv(
            "2026-12-14T10:20:00Z",
            &json!({"move": "run-ended", "task": "477 T531", "agent_log": "/a/old.log", "owes": false}),
        ),
        mv(
            "2026-12-14T12:00:00Z",
            &json!({"move": "run-dispatch", "task": "477 T531", "agent_log": "/a/earlier.log", "builder": "/w/b1", "report": "/r/earlier.md"}),
        ),
        mv(
            "2026-12-14T12:30:00Z",
            &json!({"move": "run-ended", "task": "477 T531", "agent_log": "/a/earlier.log", "owes": false}),
        ),
        mv(
            "2026-12-14T18:36:57Z",
            &json!({"move": "run-dispatch", "task": "477 T531", "agent_log": out, "builder": "/w/b1", "report": "/r/477-T531.md"}),
        ),
        mv(
            "2026-12-14T18:59:41Z",
            &json!({"move": "run-ended", "task": "477 T531", "agent_log": out, "owes": owes}),
        ),
    ]
}

#[test]
fn the_end_read_is_the_run_builder_s_in_that_tree_since_its_hold() {
    let at = |s: &str| l7r_shared::iso::parse(s).unwrap();
    let lines = run(true);
    assert_eq!(
        ended_in(&lines, &b1()),
        Some((
            at("2026-12-14T18:36:57Z"),
            "/r/477-T531.md".to_owned(),
            true
        ))
    );
    // still running: its earlier end in this tree came before the hold
    assert_eq!(ended_in(&lines[..5], &b1()), None);
    // another task's hold, another tree, or a hold whose time does not parse reads no end
    let other = Tree {
        tasks: vec!["T532".to_owned()],
        ..b1()
    };
    assert_eq!(ended_in(&lines, &other), None);
    let b3 = Tree {
        tree: PathBuf::from("/w/b3"),
        ..b1()
    };
    assert_eq!(ended_in(&lines, &b3), None);
    let torn = Tree {
        since: "yesterday".to_owned(),
        ..b1()
    };
    assert_eq!(ended_in(&lines, &torn), None);
    // an end with no time, or no `owes`, reads as owing and no end; a dispatch with no time stands at the hold
    let mut bare = run(true);
    bare[5].as_object_mut().unwrap().remove("owes");
    bare[4].as_object_mut().unwrap().remove("utc");
    assert_eq!(
        ended_in(&bare, &b1()),
        Some((
            at("2026-12-14T18:37:06Z"),
            "/r/477-T531.md".to_owned(),
            true
        ))
    );
    bare[5].as_object_mut().unwrap().remove("utc");
    assert_eq!(ended_in(&bare, &b1()), None);
}

#[test]
fn a_clean_tree_with_its_report_written_is_freed_a_working_one_left_to_its_end() {
    let at = |s: &str| l7r_shared::iso::parse(s).unwrap();
    let report = |w: f64| move |p: &str| (p == "/r/477-T531.md").then_some(w);
    let after = report(at("2026-12-14T18:59:30Z"));
    let yes = |_: &Path| true;
    let no = |_: &Path| false;
    // ended owing or not, its report written and nothing in the tree: freed
    assert_eq!(heal(&run(true), &b1(), &yes, &after), Heal::Release);
    assert_eq!(heal(&run(false), &b1(), &yes, &after), Heal::Release);
    // work stands in it: an owing end said it; a handed-in end that left work is the finding
    assert_eq!(heal(&run(true), &b1(), &no, &after), Heal::Said);
    assert_eq!(heal(&run(false), &b1(), &no, &after), Heal::Wake);
    // no report, or one older than the dispatch (an earlier run's): never freed
    assert_eq!(heal(&run(true), &b1(), &yes, &|_| None), Heal::Said);
    let stale = report(at("2026-12-14T12:29:00Z"));
    assert_eq!(heal(&run(false), &b1(), &yes, &stale), Heal::Wake);
    // no run-list builder ended in it: the finding
    assert_eq!(heal(&run(true)[..5], &b1(), &yes, &after), Heal::Wake);
}

#[test]
fn a_tree_is_clean_where_git_lists_nothing_untracked_files_included() {
    let t = TempDir::new("lane-watchdog-heal-clean");
    let tree = t.path().join("b1");
    std::fs::create_dir_all(&tree).unwrap();
    assert!(!clean(&tree), "not a repository: work it cannot read");
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&tree)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}");
    };
    git(&["init", "-q"]);
    std::fs::write(tree.join("a.rs"), "a\n").unwrap();
    git(&["add", "a.rs"]);
    git(&["commit", "-q", "-m", "a"]);
    assert!(clean(&tree));
    std::fs::write(tree.join("new.rs"), "b\n").unwrap();
    assert!(!clean(&tree), "an untracked file is work");
    std::fs::remove_file(tree.join("new.rs")).unwrap();
    std::fs::write(tree.join("a.rs"), "changed\n").unwrap();
    assert!(!clean(&tree));
}
