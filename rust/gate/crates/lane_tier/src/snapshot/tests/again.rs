// The report of a test that failed in promotion and passed when run again alone (`snapshot/again.rs`), the filing program
// a stand-in that puts the task's file on `staging` as the lane's own filing does.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use karo_os::tool::Said;
use serde_json::{json, Value};

use super::super::{again, step, Tier};
use super::*;

const DAY: f64 = 86_400.0;
const TASKS: &str = "specs/open/standalone-tasks";

// The words of each filing asked for, and what the program answers in place of filing where that is set.
#[derive(Default)]
pub(super) struct Filer {
    asked: RefCell<Vec<Vec<String>>>,
    pub(super) refuses: RefCell<Option<Said>>,
}

impl Filer {
    // The value of the variable `key` in the `n`th filing.
    pub(super) fn told(&self, n: usize, key: &str) -> Option<String> {
        let asked = self.asked.borrow();
        let open = format!("{key}=");
        let found = asked[n].iter().find_map(|w| w.strip_prefix(&open));
        found.map(str::to_owned)
    }

    pub(super) fn count(&self) -> usize {
        self.asked.borrow().len()
    }
}

// `path` on `staging` with `text`, or gone from it.
pub(super) fn on_staging(root: &Path, path: &str, text: Option<&str>) {
    let side = root.with_file_name("hand");
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    if let Some(text) = text {
        commit(&side, path, text);
    } else {
        git(&side, &["rm", "-q", path]);
        git(&side, &["commit", "-q", "-m", "closed"]);
    }
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &sha]);
}

// The filing program of this thread, on the clone `w`.
pub(super) fn filer(w: &World) -> Rc<Filer> {
    let filer = Rc::new(Filer::default());
    let (own, root) = (Rc::clone(&filer), w.root.clone());
    karo_os::testkit::program("timeout", move |dir, args| {
        assert!(dir.ends_with("coordinator"), "{}", dir.display());
        let words: Vec<String> = args.iter().map(|&a| a.to_owned()).collect();
        assert_eq!(words[..4], ["-k", "10", "600", "env"]);
        own.asked.borrow_mut().push(words.clone());
        if let Some(said) = own.refuses.borrow().as_ref() {
            return Said {
                code: said.code,
                out: said.out.clone(),
                err: said.err.clone(),
            };
        }
        let n = own.asked.borrow().len();
        if let Some(into) = own.told(n - 1, "TASK_FOLD_INTO") {
            let out = format!("task-add: folded into {into} - a note\n");
            return karo_os::testkit::says(0, &out);
        }
        let at = words.iter().position(|a| a == "--section").unwrap();
        let text = std::fs::read_to_string(&words[at + 1]).unwrap();
        let id = format!("S{n}");
        let file = format!("{TASKS}/{id}.md");
        on_staging(&root, &file, Some(&text.replace("{T}", &id)));
        karo_os::testkit::says(0, &format!("task-add: {id} filed in {file}\n"))
    });
    filer
}

// A rerun's line, its two outputs written in the clone's common directory.
fn said(w: &World, passed: &[&str], failed: &[&str]) -> String {
    let kept = |name: &str| {
        let path = w.common.join(name);
        std::fs::write(&path, format!("the {name} output\n")).unwrap();
        path.display().to_string()
    };
    let r = json!({"crate": "rust/c", "passed": passed, "failed": failed, "first": kept("first"), "second": kept("again"),
                   "load": "9.1 8.2 7.3", "left": ["rust-checks: the tests left 1 entry"]});
    format!("rust-checks: AGAIN {r}\n")
}

// One step of the runner at `now` over a hand-in of `file`, its `rust-test` printing `text` and red where the tree holds `bad.txt`.
pub(super) fn batch(w: &World, now: f64, file: &str, text: &str) {
    w.hand_in(file);
    let checks = checks();
    let tree = |c: &str| brought(&w.common, c);
    let make = |tree: &Path, target: &str, attempt: &Path| {
        let had = std::fs::read_to_string(attempt).unwrap_or_default();
        let tests = target.starts_with("rust-test");
        let text = if tests { text } else { "" };
        std::fs::write(attempt, format!("{had}{text}ran {target}\n")).unwrap();
        2 * i32::from(tests && tree.join("bad.txt").exists())
    };
    let tier = Tier {
        common: &w.common,
        now: &|| now,
        wait_s: 0.0,
        checks: &checks,
        tree: &tree,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    assert!(step(&tier, &mut None).unwrap());
}

// The kept outputs of the batch `id`.
fn kept(w: &World, id: &str) -> PathBuf {
    w.common.join("karo-lane/again").join(id)
}

// Would catch a promotion held for its reports, a test of several left out, a task that does not say where to start or a row without it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn each_test_that_passed_again_is_a_task_of_its_own_and_develop_has_moved() {
    let w = World::new("again-two");
    let filer = filer(&w);
    commit_on_develop(&w, "rust/c/held.rs", "fn held() {}\n");
    let text = said(&w, &["t::held", "t::new"], &[]);
    batch(&w, 100.0, "rust/c/b.rs", &text);
    let change = w.tip(DEVELOP);
    assert!(holds(&w, DEVELOP, "rust/c/b.rs"));
    // nothing is filed between the two batches, where every change behind would wait for it
    assert_eq!((filer.count(), of(&w, "test-again").len()), (0, 0));
    batch(&w, 101.0, "next.txt", "");
    let rows = of(&w, "test-again");
    assert_eq!(rows.len(), 2);
    for (n, (row, test)) in rows.iter().zip(["t::held", "t::new"]).enumerate() {
        let id = format!("S{}", n + 1);
        assert_eq!(row["id"], "check-1");
        assert_eq!(
            (&row["crate"], &row["test"]),
            (&json!("rust/c"), &json!(test))
        );
        assert_eq!(
            (&row["passed"], &row["first"]),
            (&json!(true), &json!(false))
        );
        assert_eq!((&row["task"], &row["cases"]), (&json!(id), &json!(1)));
        assert_eq!(filer.told(n, "TASK_PRIORITY").as_deref(), Some("no"));
        assert_eq!(filer.told(n, "TASK_FILES").as_deref(), Some("rust/c"));
        let title = filer.told(n, "TASK_TITLE").unwrap();
        assert!(
            title.starts_with(&format!(
                "`{test}` in rust/c fails now and then: in check-1"
            )),
            "{title}"
        );
    }
    let dir = kept(&w, "check-1");
    let first = std::fs::read_to_string(dir.join("0-first.txt")).unwrap();
    assert_eq!(first, "the first output\n");
    assert!(dir.join("0-second.txt").is_file());
    let task = |id: &str| git(&w.root, &["show", &format!("{STAGING}:{TASKS}/{id}.md")]);
    let (held, new) = (task("S1"), task("S2"));
    assert!(
        held.starts_with("---\nagain: rust/c t::held\n---"),
        "{held}"
    );
    assert!(held.contains("`develop` holds the test"), "{held}");
    assert!(new.contains("`develop` does not hold the test"), "{new}");
    for part in [
        &format!("`{}`", dir.join("0-first.txt").display()),
        "the load 9.1 8.2 7.3, left behind by the failed run: rust-checks: the tests left 1 entry",
        &format!("- {} a hand-in of rust/c/b.rs", &change[..7]),
    ] {
        assert!(held.contains(part), "{part}: {held}");
    }
    assert!(of(&w, "owed").is_empty());
}

// `path` on `develop` and `staging` alike, before any batch.
pub(super) fn commit_on_develop(w: &World, path: &str, text: &str) {
    w.hand_in("seed.txt");
    on_staging(&w.root, path, Some(text));
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
}

// Would catch a second task for a test whose first is open, a repeat within the week left at the back of the queue or one past it put
// first, and outputs taken away from an open task or kept for a closed one.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_test_with_an_open_task_is_noted_in_it_and_its_outputs_go_with_the_task() {
    let w = World::new("again-fold");
    let filer = filer(&w);
    // another test's open task, whose header this one's opens
    w.hand_in("seed.txt");
    let other = "---\nagain: rust/c t::held_too\n---\n";
    on_staging(&w.root, &format!("{TASKS}/S0.md"), Some(other));
    let text = said(&w, &["t::held"], &[]);
    batch(&w, 0.0, "a1.txt", &text);
    // each batch's reruns are reported as the next begins: on days 1, 7 and 15
    batch(&w, DAY, "a2.txt", &text);
    batch(&w, 7.0 * DAY, "a3.txt", &text);
    batch(&w, 15.0 * DAY, "rust/c/d.rs", &text);
    let asked = |key: &str| (0..3).map(|n| filer.told(n, key)).collect::<Vec<_>>();
    let own = |s: &str| Some(s.to_owned());
    assert_eq!(asked("TASK_FOLD_INTO"), [None, own("S1"), own("S1")]);
    assert_eq!(asked("TASK_PRIORITY"), [own("no"), own("first"), own("no")]);
    let note = filer.told(1, "TASK_TITLE").unwrap();
    assert!(
        note.starts_with("it failed and passed again in check-2: at ")
            && note.contains(", the failed output `"),
        "{note}"
    );
    assert!(
        note.ends_with("the changes to the crate that the failed run held: none"),
        "{note}"
    );
    let tasks: Vec<Value> = of(&w, "test-again")
        .iter()
        .map(|r| r["task"].clone())
        .collect();
    assert_eq!(tasks, ["S1", "S1", "S1"]);
    assert!((1..4).all(|n| kept(&w, &format!("check-{n}")).is_dir()));
    // a note names the changes by their commits
    let change = w.tip(DEVELOP);
    batch(&w, 15.5 * DAY, "a4.txt", "");
    let note = filer.told(3, "TASK_TITLE").unwrap();
    assert!(
        note.ends_with(&format!("the failed run held: {}", &change[..7])),
        "{note}"
    );
    // the task closed: every folder that names it alone goes at the next batch
    on_staging(&w.root, &format!("{TASKS}/S1.md"), None);
    batch(&w, 16.0 * DAY, "a5.txt", "");
    assert!((1..5).all(|n| !kept(&w, &format!("check-{n}")).exists()));
}

// Would catch a folder taken away with the first of its tasks.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_batch_s_outputs_stay_while_one_task_filed_from_it_is_open() {
    let w = World::new("again-swept");
    let _filer = filer(&w);
    batch(&w, 0.0, "a1.txt", &said(&w, &["t::one", "t::two"], &[]));
    batch(&w, 0.5, "a2.txt", "");
    for (n, id) in ["S1", "S2"].iter().enumerate() {
        assert!(kept(&w, "check-1").is_dir());
        on_staging(&w.root, &format!("{TASKS}/{id}.md"), None);
        batch(&w, 1.0, &format!("b{n}.txt"), "");
    }
    assert!(!kept(&w, "check-1").exists());
}

// Would catch a filing that failed and that nobody hears of, its outputs lost, or a batch held for it.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_filing_that_fails_owes_its_command_and_keeps_its_outputs() {
    let w = World::new("again-owed");
    let filer = filer(&w);
    *filer.refuses.borrow_mut() = Some(Said {
        code: 2,
        out: String::new(),
        err: "task-add: no\nthe last word\n\n".to_owned(),
    });
    let text = said(&w, &["t::held"], &[]);
    std::fs::remove_file(w.common.join("again")).unwrap();
    batch(&w, 0.0, "a1.txt", &text);
    batch(&w, 0.5, "a3.txt", "");
    assert!(holds(&w, DEVELOP, "a1.txt") && holds(&w, DEVELOP, "a3.txt"));
    let row = &of(&w, "test-again")[0];
    assert_eq!((&row["passed"], &row["task"]), (&json!(true), &Value::Null));
    let owed = of(&w, "owed");
    assert_eq!(owed.len(), 1);
    assert_eq!(owed[0]["why"], "test-again");
    let line = owed[0]["line"].as_str().unwrap();
    let section = kept(&w, "check-1").join("0.md");
    for part in [
        "(exit 2: the last word)",
        "make task-add PRIORITY=\"no\" TITLE=\"\\`t::held\\` in rust/c",
        &format!("FORM=file SECTION=\"{}\"", section.display()),
    ] {
        assert!(line.contains(part), "{part}: {line}");
    }
    let task = std::fs::read_to_string(&section).unwrap();
    assert!(task.contains("the second one not kept"), "{task}");
    // reported once, and its folder kept
    batch(&w, 1.0, "a2.txt", "");
    assert_eq!((filer.count(), of(&w, "owed").len()), (1, 1));
    assert!(section.is_file());
}

// Would catch a report lost with a runner stopped before it filed, one made twice, or another batch's file read as this one's.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_rerun_a_stopped_runner_left_is_reported_by_the_next_batch_once() {
    let w = World::new("again-stopped");
    let filer = filer(&w);
    batch(&w, 0.0, "a1.txt", "");
    let attempts = w.common.join("karo-lane/attempts");
    std::fs::write(attempts.join("check-1-p1.log"), said(&w, &["t::held"], &[])).unwrap();
    std::fs::write(attempts.join("check-12.log"), said(&w, &["t::other"], &[])).unwrap();
    batch(&w, 1.0, "a2.txt", "");
    batch(&w, 2.0, "a3.txt", "");
    let rows = of(&w, "test-again");
    assert_eq!((rows.len(), filer.count()), (1, 1));
    assert_eq!(
        (&rows[0]["id"], &rows[0]["test"]),
        (&json!("check-1"), &json!("t::held"))
    );
}

// Would catch a test that failed twice filed as one that fails now and then, or a rerun that no row counts.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_test_that_failed_again_has_a_row_and_no_task() {
    let w = World::new("again-red");
    let filer = filer(&w);
    batch(&w, 0.0, "bad.txt", &said(&w, &[], &["t::real"]));
    batch(&w, 1.0, "good.txt", "");
    let rows = of(&w, "test-again");
    // one a batch: the line its run and its search both hold is one case, and that of the snapshot without the change another's
    let ids: Vec<&str> = rows.iter().filter_map(|r| r["id"].as_str()).collect();
    assert_eq!((ids, filer.count()), (vec!["check-1", "check-2"], 0));
    assert_eq!(rows[0]["cases"], 1);
    assert!(rows
        .iter()
        .all(|r| r["test"] == "t::real" && r["passed"] == false));
    assert!(!holds(&w, DEVELOP, "bad.txt"));
}

// Would catch a filing that holds the runner past its limit through a process it started, which keeps the output open.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_filing_past_its_limit_is_ended_with_what_it_started() {
    let dir = karo_os::tempdir::TempDir::new("again-limit");
    let start = Instant::now();
    let words = ["sh", "-c", "sleep 60 & echo begun; wait"];
    let said = again::within(&dir, "0.5", &words);
    assert_eq!((said.code, said.out.as_str()), (124, "begun"));
    assert!(start.elapsed() < Duration::from_secs(30));
}

// Would catch a test that failed twice and passed at last reported nowhere, as a failure, or without what tells the machine is the cause.
// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn a_test_that_passed_only_the_third_time_is_filed_as_passed_and_says_so() {
    let w = World::new("again-third");
    let filer = filer(&w);
    let run = said(&w, &[], &["t::x"]);
    batch(&w, 100.0, "rust/c/b.rs", &run);
    let third = w.common.join("karo-lane/attempts/check-1-third.log");
    std::fs::write(&third, "").unwrap();
    crate::snapshot::again::third(&third, &run, "rust/c", &["t::x".to_owned()]).unwrap();
    batch(&w, 200.0, "rust/d/b.rs", "");
    assert_eq!(filer.count(), 1);
    let rows = of(&w, "test-again");
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(
        (&rows[0]["test"], &rows[0]["passed"]),
        (&json!("t::x"), &json!(true))
    );
    let text = std::fs::read_to_string(kept(&w, "check-1").join("0.md")).unwrap();
    assert!(text.contains("`develop` passed it"), "{text}");
    assert!(text.contains("the cause is likely the machine"), "{text}");
}

// The task of `t::held` in the tests of a mend.
const HELD: &str = "---\nagain: rust/c t::held\n---\n";

// A batch of six changes, the fifth red, whose fourth closes `task`, S9: its snapshot's run and each prefix's printed as failing and
// passing again where `fails` says so of the tree, each at a load of its own. The six commits, once the next batch has reported it.
fn mended_in_the_batch(w: &World, task: &str, fails: &dyn Fn(&Path) -> bool) -> Vec<String> {
    let (open, closed) = (
        format!("{TASKS}/S9.md"),
        "specs/closed/standalone-tasks/S9.md",
    );
    commit_on_develop(w, &open, task);
    let mut chain: Vec<String> = ["rust/c/a.rs", "b.txt", "c.txt"]
        .map(|f| w.hand_in(f))
        .to_vec();
    let side = w.root.with_file_name("hand");
    std::fs::create_dir_all(side.join("specs/closed/standalone-tasks")).unwrap();
    git(&side, &["mv", &open, closed]);
    git(&side, &["commit", "-q", "-m", "S9: mended"]);
    chain.push(git(&side, &["rev-parse", "HEAD"]));
    git(&w.root, &["update-ref", STAGING, &chain[3]]);
    chain.extend(["bad.txt", "rust/c/late.rs"].map(|f| w.hand_in(f)));
    let checks = checks();
    let tree = |c: &str| brought(&w.common, c);
    let make = |tree: &Path, target: &str, attempt: &Path| {
        let had = std::fs::read_to_string(attempt).unwrap_or_default();
        let tests = target.starts_with("rust-test");
        let load = attempt.file_name().unwrap().to_string_lossy().into_owned();
        let text = if tests && fails(tree) {
            said(w, &["t::held"], &[]).replace("9.1 8.2 7.3", &load)
        } else {
            String::new()
        };
        std::fs::write(attempt, format!("{had}{text}ran {target}\n")).unwrap();
        2 * i32::from(tests && tree.join("bad.txt").exists())
    };
    let tier = Tier {
        common: &w.common,
        now: &|| 0.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &tree,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    assert!(step(&tier, &mut None).unwrap());
    batch(w, 1.0, "next.txt", "");
    chain
}

// Whether the tree holds the first change alone of those of [`mended_in_the_batch`] that matter: neither the mend nor the red.
fn lacks_the_mend(tree: &Path) -> bool {
    tree.join("rust/c/a.rs").exists() && !tree.join("specs/closed/standalone-tasks/S9.md").exists()
}

// Would catch a builder sent to a test that a later change of the same batch had mended already (S2079), or one failure told twice where a
// prefix took another's answer.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_failure_in_a_prefix_that_lacks_its_mend_is_filed_nowhere_and_its_row_says_why() {
    let w = World::new("again-mended");
    let filer = filer(&w);
    let chain = mended_in_the_batch(&w, HELD, &lacks_the_mend);
    let copied = prefix_runs(&w, "check-1");
    assert!(copied.iter().any(|r| r["same"] == chain[2]), "{copied:?}");
    let rows = of(&w, "test-again");
    assert_eq!((rows.len(), filer.count()), (1, 0), "{rows:?}");
    assert_eq!(
        (&rows[0]["passed"], &rows[0]["task"], &rows[0]["cases"]),
        (&json!(true), &Value::Null, &json!(1))
    );
    let why = format!(
        "S9 was closed by {}, which the failed run, at {}, did not hold",
        &chain[3][..10],
        &chain[2][..10]
    );
    assert_eq!(rows[0]["why"], why);
    assert!(!kept(&w, "check-1").exists());
    assert!(of(&w, "owed").iter().all(|r| r["why"] != "test-again"));
}

// Would catch a failure that its mend did not end passed over, or told with the cases that the mend answers.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_failure_in_a_run_that_holds_the_mend_is_filed_with_the_commit_that_ran() {
    let w = World::new("again-unmended");
    let filer = filer(&w);
    let chain = mended_in_the_batch(&w, HELD, &|_| true);
    // check-2 is the snapshot without the red change, in which the test fails too: a note in the task check-1 filed
    let into = |n: usize| filer.told(n, "TASK_FOLD_INTO");
    assert_eq!((into(0), into(1)), (None, Some("S1".to_owned())));
    let text = std::fs::read_to_string(kept(&w, "check-1").join("0.md")).unwrap();
    let at = |n: usize| format!("- In check-1: at {}, the failed output", &chain[n][..10]);
    assert!(text.contains(&at(5)) && !text.contains(&at(2)), "{text}");
    assert!(text.contains("a hand-in of rust/c/late.rs"), "{text}");
}

// Would catch a change named as a likely cause that the failed run did not hold.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn the_changes_named_are_those_the_failed_run_held() {
    let w = World::new("again-held");
    let filer = filer(&w);
    let chain = mended_in_the_batch(&w, HELD, &|tree| {
        // the mend put out of `staging` since: its task is open again
        let put_out = git(
            &w.root,
            &["ls-tree", "--name-only", STAGING, &format!("{TASKS}/S9.md")],
        );
        if put_out.is_empty() {
            on_staging(&w.root, "specs/closed/standalone-tasks/S9.md", None);
            on_staging(&w.root, &format!("{TASKS}/S9.md"), Some(HELD));
        }
        lacks_the_mend(tree)
    });
    assert_eq!(filer.told(0, "TASK_FOLD_INTO").as_deref(), Some("S9"));
    let note = filer.told(0, "TASK_TITLE").unwrap();
    assert!(note.contains(&format!("at {}", &chain[2][..10])), "{note}");
    let held = format!("the failed run held: {}", &chain[0][..7]);
    assert!(note.ends_with(&held), "{note}");
}

// Would catch a task withdrawn, which mended nothing, read as the mend.
// Asserts RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone.
#[test]
fn a_failure_whose_earlier_task_was_withdrawn_is_filed() {
    let w = World::new("again-withdrawn");
    let filer = filer(&w);
    let task = "---\nagain: rust/c t::held\nwithdrawn: 2026-12-27: already built\n---\n";
    mended_in_the_batch(&w, task, &lacks_the_mend);
    assert_eq!(filer.count(), 1);
    assert_eq!(of(&w, "test-again")[0]["task"], "S1");
}
