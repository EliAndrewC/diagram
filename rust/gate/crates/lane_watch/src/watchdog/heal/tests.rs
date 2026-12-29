// What the watchdog does with a held tree whose builder is gone: freed where its run-list builder ended since the hold with its
// report written and nothing left in it; left to its end's line where that end owed the session and work stands in it; else the
// orphan finding.

use std::path::{Path, PathBuf};

use karo_gate_task_tree::told;
use karo_text::builder_pool::Tree;
use serde_json::{json, Value};

use super::{clean, ended_in, free_closed, heal, repair_closed, repair_of, Heal};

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

// A run-list builder in `b1`, dispatched at 18:36:57Z, just before the hold's `since`, and ended at 18:59:41Z.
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

// Asserts BUILDER_TREES_FROM_POOL.ended_builders_tree_freed.
#[test]
fn the_end_read_is_the_run_builder_s_in_that_tree_since_its_hold() {
    let at = |s: &str| karo_os::iso::parse(s).unwrap();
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

// Asserts BUILDER_TREES_FROM_POOL.ended_builders_tree_freed.
#[test]
fn a_clean_tree_with_its_report_written_is_freed_a_working_one_left_to_its_end() {
    let at = |s: &str| karo_os::iso::parse(s).unwrap();
    let report = |w: f64| move |p: &str| (p == "/r/477-T531.md").then_some(w);
    let after = report(at("2026-12-14T18:59:30Z"));
    let yes = |_: &Path| true;
    let no = |_: &Path| false;
    // ended owing or not, its report written and nothing in the tree: freed
    assert_eq!(heal((&run(true), &[]), &b1(), &yes, &after), Heal::Release);
    assert_eq!(heal((&run(false), &[]), &b1(), &yes, &after), Heal::Release);
    // work stands in it: an owing end said it; a handed-in end that left work is the finding
    assert_eq!(heal((&run(true), &[]), &b1(), &no, &after), Heal::Said);
    assert_eq!(heal((&run(false), &[]), &b1(), &no, &after), Heal::Wake);
    // no report, or one older than the dispatch (an earlier run's): never freed
    assert_eq!(heal((&run(true), &[]), &b1(), &yes, &|_| None), Heal::Said);
    let stale = report(at("2026-12-14T12:29:00Z"));
    assert_eq!(heal((&run(false), &[]), &b1(), &yes, &stale), Heal::Wake);
    // no run-list builder ended in it: the finding
    assert_eq!(
        heal((&run(true)[..5], &[]), &b1(), &yes, &after),
        Heal::Wake
    );
}

// Asserts BUILDER_TREES_FROM_POOL.ended_builders_tree_freed.
#[test]
fn a_tree_is_clean_where_git_lists_nothing_untracked_files_included() {
    let t = told::dir("lane-watchdog-heal-clean");
    let tree = t.path().join("b1");
    std::fs::create_dir_all(&tree).unwrap();
    assert!(!clean(&tree), "not a repository: work it cannot read");
    let git = |args: &[&str]| {
        let mut git = std::process::Command::new("git");
        git.arg("-C")
            .arg(&tree)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args);
        let out = karo_gate_core::spawn::output(&mut git).unwrap();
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

// A tree `b2` held by a repair from 18:32:51Z, whose run-list builder is dispatched as `main r521 (repair r521)` and ends owing,
// and whose repair is closed by a `moot` line at 20:31:24Z.
fn b2() -> Tree {
    Tree {
        tree: PathBuf::from("/w/b2"),
        feature: "main".to_owned(),
        tasks: vec!["r521".to_owned()],
        since: "2026-12-14T18:32:51Z".to_owned(),
    }
}

fn r521_run() -> Vec<Value> {
    let out = "/agents/run-main-r521.log";
    vec![
        // a longer repair id's dispatch in the same tree is not this hold's
        mv(
            "2026-12-14T18:32:45Z",
            &json!({"move": "run-dispatch", "task": "main r5210 (repair r5210)", "agent_log": "/a/other.log", "builder": "/w/b2", "report": "/r/other.md"}),
        ),
        mv(
            "2026-12-14T18:33:00Z",
            &json!({"move": "run-ended", "task": "main r5210 (repair r5210)", "agent_log": "/a/other.log", "owes": true}),
        ),
        mv(
            "2026-12-14T18:32:45Z",
            &json!({"move": "run-dispatch", "task": "main r521 (repair r521)", "agent_log": out, "builder": "/w/b2", "report": "/r/main-r521.md"}),
        ),
        mv(
            "2026-12-14T18:34:08Z",
            &json!({"move": "run-ended", "task": "main r521 (repair r521)", "agent_log": out, "owes": true}),
        ),
    ]
}

fn r521_pool() -> Vec<Value> {
    vec![
        // an earlier hold of b2 briefed for another repair
        json!({"utc": "2026-12-14T10:00:00Z", "event": "brief", "tree": "/w/b2", "detail": "main r521", "repair": "r400"}),
        json!({"utc": "2026-12-14T18:32:51Z", "event": "brief", "tree": "/w/b2", "detail": "main r521", "kind": "fix", "repair": "r521"}),
        // another tree's brief, and this tree's brief of a task
        json!({"utc": "2026-12-14T18:40:00Z", "event": "brief", "tree": "/w/b3", "detail": "main r521", "repair": "r999"}),
        json!({"utc": "2026-12-14T18:41:00Z", "event": "brief", "tree": "/w/b2", "detail": "477 T5"}),
        json!({"utc": "2026-12-14T20:31:24Z", "event": "moot", "repair_of": "r521", "moot": "carried in substance", "detail": "main r521"}),
    ]
}

// Asserts BUILDER_TREES_FROM_POOL.ended_builders_tree_freed.
#[test]
fn a_repair_s_run_builder_ends_under_its_hold_s_holder() {
    let at = |s: &str| karo_os::iso::parse(s).unwrap();
    assert_eq!(
        ended_in(&r521_run(), &b2()),
        Some((
            at("2026-12-14T18:32:45Z"),
            "/r/main-r521.md".to_owned(),
            true
        ))
    );
    // its report written at its end and nothing in the tree: freed
    let after = |p: &str| (p == "/r/main-r521.md").then_some(at("2026-12-14T18:34:00Z"));
    let yes = |_: &Path| true;
    assert_eq!(heal((&r521_run(), &[]), &b2(), &yes, &after), Heal::Release);
}

// Asserts BUILDER_TREES_FROM_POOL.ended_builders_tree_freed.
#[test]
fn a_hold_whose_repair_closed_is_freed_clean_whatever_its_end() {
    let pool = r521_pool();
    assert_eq!(repair_of(&pool, &b2()).as_deref(), Some("r521"));
    assert!(repair_closed(&pool, &b2()));
    // open until its moot line, or a hand-in's done line, answers it
    assert!(!repair_closed(&pool[..4], &b2()));
    let mut done = pool[..4].to_vec();
    done.push(json!({"utc": "2026-12-14T20:00:00Z", "event": "done", "repair_of": "r521"}));
    assert!(repair_closed(&done, &b2()));
    // a task's hold, or a hold whose time does not parse, names no repair
    let task = Tree {
        feature: "477".to_owned(),
        tasks: vec!["T5".to_owned()],
        ..b2()
    };
    assert_eq!(repair_of(&pool, &task), None);
    let torn = Tree {
        since: "yesterday".to_owned(),
        ..b2()
    };
    assert_eq!(repair_of(&pool, &torn), None);
    assert!(!repair_closed(&pool, &torn));
    // each closure here is called, since one that never is would leave its line uncovered
    let yes = |_: &Path| true;
    let none = |_: &str| None;
    // an owing run-list end, no report, no closed repair: said, never freed
    assert_eq!(heal((&run(true), &[]), &b1(), &yes, &none), Heal::Said);
    // no run-list end read, no report: closed and clean is freed; closed with work in it is the finding
    assert_eq!(heal((&[], &pool), &b2(), &yes, &none), Heal::Release);
    assert_eq!(heal((&[], &pool), &b2(), &|_| false, &none), Heal::Wake);
    // still open: the finding as before
    assert_eq!(heal((&[], &pool[..4]), &b2(), &yes, &none), Heal::Wake);
}

// Asserts BUILDER_TREES_FROM_POOL.ended_builders_tree_freed.
#[test]
fn the_close_frees_its_repair_s_clean_tree_and_keeps_one_carrying_work() {
    let t = told::dir("lane-watchdog-heal-free-closed");
    let common = t.path();
    let tree = |n: &str, feature: &str, task: &str| Tree {
        tree: PathBuf::from(format!("/w/{n}")),
        feature: feature.to_owned(),
        tasks: vec![task.to_owned()],
        since: "2026-12-14T18:32:51Z".to_owned(),
    };
    let free = Tree {
        tasks: Vec::new(),
        ..tree("b5", "", "")
    };
    karo_text::builder_pool::write(
        common,
        &[
            tree("b2", "main", "r521"),
            tree("b3", "477", "T5"),
            tree("b4", "main", "r521"),
            free,
        ],
    )
    .unwrap();
    let brief = |n: &str, detail: &str, r: &str| json!({"utc": "2026-12-14T18:32:51Z", "event": "brief", "tree": format!("/w/{n}"), "detail": detail, "repair": r});
    let log: String = [
        brief("b2", "main r521", "r521"),
        brief("b3", "477 T5", "r9"),
        brief("b4", "main r521", "r521"),
    ]
    .iter()
    .map(|l| l.to_string() + "\n")
    .collect();
    std::fs::write(common.join(karo_text::names::POOL_LOG), log).unwrap();
    let freed = std::cell::RefCell::new(Vec::new());
    let release = |_: &Path, t: &Tree| {
        freed.borrow_mut().push(t.tree.display().to_string());
        karo_gate_core::Reply {
            stdout: format!("builder-tree: {} is free\n", t.tree.display()),
            stderr: "said\n".to_owned(),
            code: 0,
        }
    };
    let clean = |p: &Path| p != Path::new("/w/b4");
    let closed = |code: i32| karo_gate_core::Reply {
        stdout: "repair-moot: r521 answered moot\n".to_owned(),
        stderr: String::new(),
        code,
    };
    // a refused close frees nothing
    let r = free_closed(common, "r521", closed(1), &clean, &release);
    assert_eq!(r, closed(1));
    assert!(freed.borrow().is_empty());
    let r = free_closed(common, "r521", closed(0), &clean, &release);
    assert_eq!(freed.borrow().as_slice(), ["/w/b2"]);
    assert_eq!(
        r.stdout,
        "repair-moot: r521 answered moot\nbuilder-tree: /w/b2 is free\nrepair-moot: /w/b4 (held by main r521) carries work - kept; free it by hand once its work is saved\n"
    );
    assert_eq!(r.stderr, "said\n");
    assert_eq!(r.code, 0);
}

// A fix-up's stopped merge into `staging`, its builder gone, is no work, since the release puts it back. An unmarked merge is
// work.
// Asserts BUILDER_TREES_FROM_POOL.ended_builders_tree_freed.
#[test]
fn a_tree_stopped_in_a_fix_up_s_merge_is_clean_and_an_unmarked_merge_is_not() {
    use karo_gate_core::ci::fixtures::{commit, git};
    use karo_gate_task_tree::builder_tree::stopped_merge::{mark, Owed};
    let dir = told::repo("lane-watchdog-heal-merge");
    let p = dir.path();
    commit(p, "a.rs", "one\n");
    git(p, &["branch", "side"]);
    commit(p, "a.rs", "two\n");
    let main = git(p, &["rev-parse", "HEAD"]);
    git(p, &["checkout", "-q", "side"]);
    commit(p, "a.rs", "three\n");
    let mut git = std::process::Command::new("git");
    git.arg("-C").arg(p).args(["merge", "-q", &main]);
    let out = karo_gate_core::spawn::output(&mut git).unwrap();
    assert!(!out.status.success());
    assert!(!clean(p), "a merge no fix-up's hand-in left is work");
    let owed = Owed {
        repair: "r1".to_owned(),
        batch: "lane-1".to_owned(),
        commit: main,
    };
    mark(p, &owed).unwrap();
    assert!(clean(p));
}
