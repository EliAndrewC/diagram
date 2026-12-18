// Every reason the tick refuses (feature 449 T131): the plan gate unescaped, a spec waiting on an open feature, an open tooling fix,
// several together, and a "landed" note over work not on main.

use l7r_gate_core::ci::fixtures::{git, put};
use serde_json::json;

use super::{field, files_of, landed_refusal, refusal, state, truthy, waits, Ask};
use crate::tests::{ask, env_of, repo, root_of};

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn the_plan_gate_unescaped_refuses_and_its_message_is_kept_only_when_it_passes() {
    let dir = repo("plan-gate");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    let mut a = ask(&root, &d, "T01", "n");
    a.escaped = None;
    let (why, message) = refusal(&a, true, false).unwrap();
    assert!(why.starts_with(
        "tick: refused - tick: refused - 9001-x's plan decisions have no current CLEAR review"
    ));
    assert_eq!(message, "");
    let (none, said) = refusal(&ask(&root, &d, "T01", "n"), true, false).unwrap();
    assert_eq!(none, "");
    assert!(said.contains("BYPASSED"));
    // the process's ask reads the environment
    let env = env_of(&[("PLAN_REVIEW_OK", "x"), ("L7R_GATE_TREE", "/t")]);
    let from = Ask::with_env(&root, &d, "T01", "n", &env);
    assert_eq!(
        (from.escaped.as_deref(), from.tree.to_str()),
        (Some("x"), Some("/t"))
    );
    let none = env_of(&[]);
    let cwd = Ask::with_env(&root, &d, "T01", "n", &none);
    assert_eq!(cwd.tree, std::env::current_dir().unwrap());
}

#[test]
fn a_spec_that_waits_on_an_open_feature_refuses() {
    let dir = repo("waits");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    assert_eq!(waits(&root, &d).unwrap(), "");
    std::fs::remove_file(d.join("spec.md")).unwrap();
    assert_eq!(waits(&root, &d).unwrap(), "", "no spec, no wait");
    put(&d, "spec.md", "**Waits on**: 9003\n");
    assert_eq!(waits(&root, &d).unwrap(), "");
    put(
        &root,
        "specs/9003-other/spec.md",
        "**Status**: In progress\n",
    );
    put(&root, "specs/9003-other/tasks.md", "- [ ] T01 a\n");
    assert_eq!(
        waits(&root, &d).unwrap(),
        "9001-x waits on feature 9003 (9003-other), which is still open - its spec says `**Waits on**: 9003`; take its tasks once that one has closed"
    );
    put(&root, "specs/9003-other/tasks.md", "- [x] T01 a\n");
    put(
        &root,
        "specs/9003-other/spec.md",
        "**Status**: Done 2026-11-12\n",
    );
    assert_eq!(waits(&root, &d).unwrap(), "");
    put(&d, "spec.md", "no wait\n");
    assert_eq!(waits(&root, &d).unwrap(), "");
    // a feature state that cannot be read raises, as `--each-state` failing did
    put(&d, "spec.md", "**Waits on**: 9003\n");
    put(&root, ".specify/affects.json", "not json");
    assert!(waits(&root, &d).unwrap_err().starts_with("speckit-todo: "));
    assert!(state(&d).is_err());
    std::fs::write(d.join("spec.md"), [0xff]).unwrap();
    assert!(waits(&root, &d).is_err());
}

#[test]
fn every_refusal_is_said_together_numbered() {
    let dir = repo("together");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    put(
        &d,
        "arbiter.jsonl",
        &format!(
            "{}\n",
            json!({"trigger": "round:x", "fix": "open", "tooling_fix": "the fix"})
        ),
    );
    let mut a = ask(&root, &d, "T03", "n");
    a.escaped = None;
    let (why, message) = refusal(&a, true, false).unwrap();
    assert!(why.starts_with("tick: refused - \n  (1) tick: refused - 9001-x's plan decisions"));
    assert!(
        why.contains("\n  (2) T03 is a `research: physical` task")
            && why.contains("\n  (3) the round arbiter's tooling fix is open")
    );
    assert_eq!(message, "");
    // no plan, no tasks: nothing but the fix
    std::fs::remove_file(d.join("plan.md")).unwrap();
    std::fs::remove_file(d.join("tasks.md")).unwrap();
    let (fix, _) = refusal(&ask(&root, &d, "T03", "n"), true, false).unwrap();
    assert!(fix.starts_with("tick: refused - \n  (1) the round arbiter's tooling fix is open"));
    assert!(fix.contains("\n  (2) T03 has no `### T03 Approach` block"));
    // an unreadable plan or tasks.md raises
    std::fs::write(d.join("plan.md"), [0xff]).unwrap();
    assert!(refusal(&ask(&root, &d, "T03", "n"), true, false).is_err());
    std::fs::remove_file(d.join("plan.md")).unwrap();
    std::fs::write(d.join("tasks.md"), [0xff]).unwrap();
    assert!(refusal(&ask(&root, &d, "T03", "n"), true, false).is_err());
}

// 477 T200: `tasks_text` is read in place of `dir`'s tasks.md - the lane batch's snapshot's, where the task's line is - so an
// unreadable tasks.md raises nothing, and the line it holds alone is asked.
#[test]
fn a_given_tasks_text_is_read_in_place_of_the_feature_s() {
    let dir = repo("tasks-text");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    std::fs::write(d.join("tasks.md"), [0xff]).unwrap();
    let mut a = ask(&root, &d, "T09", "n");
    a.tasks_text =
        Some("- [ ] T09 nine\n      research: physical\n      - [ ] research pass\n".to_owned());
    let (why, _) = refusal(&a, false, false).unwrap();
    let boxed = why.contains("T09 is a `research: physical` task with a research box unticked");
    assert!(boxed, "{why}");
}

fn tooling(root: &std::path::Path, rows: &[serde_json::Value]) {
    let mut text = String::new();
    for r in rows {
        text.push_str(&r.to_string());
        text.push('\n');
    }
    text.push_str("not json\n");
    std::fs::write(root.join(".git/land-tooling.jsonl"), text).unwrap();
}

#[test]
fn a_landed_note_over_work_off_main_refuses() {
    let dir = repo("landed");
    let root = root_of(&dir);
    let landed = |note: &str| landed_refusal(&root, "9001-x", "T01", note).unwrap();
    assert_eq!(landed("verified"), "");
    // no run: work committed off main refuses, the feature's records and the run records do not
    assert_eq!(landed("landed"), "");
    put(&root, "specs/9001-x/n.md", "n\n");
    put(&root, "dev/r.md", "n\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "records"]);
    assert_eq!(landed("LANDED"), "");
    // ANOTHER task's work off main is no evidence against this one (464 T109: the staged clone stands at staging's tip, ahead of
    // main with every other task's hand-in, and 13 ticks were refused so on 2026-11-30)
    put(&root, "Makefile", "x:\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9001 T02, T011: other work"]);
    assert_eq!(landed("landed"), "");
    // this task's own commit, named in its subject, refuses with its files alone
    put(&root, "scripts/a.py", "x = 2\n");
    // a process record, moved out of dev/ by 484 T10, is a record still
    put(&root, "docs/process/A_RULE/history.md", "n\n");
    // ...as is a record moved to docs/records/ by 484 T11
    put(&root, "docs/records/measurements/a.md", "n\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9001 T02, T01: work"]);
    assert_eq!(landed("landed"), "the NOTE says landed, but scripts/a.py is committed here and not on origin/main - land it (scripts/sync-with-main.sh done, or make land F= T=<task> NOTE=, which lands it and ticks nothing), then tick");
    // ...and passes once main holds it - an ancestor of origin/main
    git(&root, &["push", "-q", "origin", "HEAD:main"]);
    put(&root, "scripts/b.py", "y = 1\n");
    git(&root, &["add", "-A"]);
    git(
        &root,
        &["commit", "-qm", "9002 T01: another feature's task"],
    );
    assert_eq!(landed("landed"), "");
    // a done ref names the task's commit whatever its subject says; a commit of the same patch on main passes it
    put(&root, "scripts/c.py", "z = 1\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "a hand-in"]);
    git(&root, &["update-ref", "refs/l7r/done/9001-T01", "HEAD"]);
    assert!(landed("landed").starts_with("the NOTE says landed, but scripts/c.py is committed"));
    git(&root, &["checkout", "-q", "-b", "side", "origin/main"]);
    git(&root, &["cherry-pick", "main"]);
    git(&root, &["push", "-q", "origin", "HEAD:main"]);
    git(&root, &["checkout", "-q", "main"]);
    assert_eq!(landed("landed"), "");
}

// The fixture with `scripts/a.py` changed and committed here, not on `origin/main`: where the landed note's other tests start (feature
// 449 T167: each `landed` reading fetches `origin`, and the one test that read them all took over FR-008's tenth of a second).
fn worked(tag: &str) -> (l7r_shared::tempdir::TempDir, std::path::PathBuf) {
    let dir = repo(tag);
    let root = root_of(&dir);
    put(&root, "scripts/a.py", "x = 2\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9001 T01: work"]);
    (dir, root)
}

#[test]
fn a_failed_tooling_run_s_files_off_main_refuse_and_a_later_run_lands_them() {
    let (_dir, root) = worked("landed-runs");
    let landed = |note: &str| landed_refusal(&root, "9001-x", "T01", note).unwrap();
    // the last run failed: its files off main refuse; on main, it passes
    let row = |task: &str, outcome: &str, files: serde_json::Value| json!({"feature": "9001-x", "task": task, "outcome": outcome, "log": "/l", "files": files});
    tooling(&root, &[row("T01", "failed", json!(["scripts/a.py"]))]);
    assert_eq!(landed("landed"), "the NOTE says landed, but T01's last make land-tooling ended 'failed' (/l) - land it, then tick");
    tooling(
        &root,
        &[row(
            "T01",
            "landed",
            json!(["scripts/a.py", "docs/records/review-ledger/2026-11.md"]),
        )],
    );
    assert!(landed("landed").contains("scripts/a.py differs from origin/main"));
    tooling(&root, &[row("T01", "failed", json!(["specs/x"]))]);
    assert_eq!(landed("landed"), "");
    tooling(&root, &[json!({"feature": "9001-x", "task": "T01"})]);
    assert!(landed("landed").contains("ended 'None' (None)"));
    // a later run of the same files lands them
    tooling(
        &root,
        &[
            row("T01", "failed", json!(["scripts/a.py"])),
            row("T81", "landed", json!(["specs/y", "scripts/a.py"])),
            row("T82", "landed", json!(["other"])),
        ],
    );
    assert!(landed("landed").contains("differs from origin/main"));
}

#[test]
fn tooling_rows_python_could_not_read_raise_and_the_whole_refusal_asks_the_note_last() {
    let (dir, root) = worked("landed-rows");
    let row = |task: &str, outcome: &str, files: serde_json::Value| json!({"feature": "9001-x", "task": task, "outcome": outcome, "log": "/l", "files": files});
    // rows Python could not read raise
    tooling(&root, &[json!([1])]);
    assert!(landed_refusal(&root, "9001-x", "T01", "landed").is_err());
    tooling(&root, &[row("T01", "failed", json!(5))]);
    assert!(landed_refusal(&root, "9001-x", "T01", "landed").is_err());
    tooling(&root, &[row("T01", "failed", json!(["a"])), json!("text")]);
    assert!(landed_refusal(&root, "9001-x", "T01", "landed").is_err());
    std::fs::write(root.join(".git/land-tooling.jsonl"), [0xff]).unwrap();
    assert!(landed_refusal(&root, "9001-x", "T01", "landed").is_err());
    // outside a repository: no runs, and nothing ahead to read
    assert_eq!(landed_refusal(&dir, "9001-x", "T01", "landed").unwrap(), "");
    // the whole refusal asks it last, and only when nothing else refused
    std::fs::remove_file(root.join(".git/land-tooling.jsonl")).unwrap();
    let (why, _) = refusal(
        &ask(&root, &root.join("specs/9001-x"), "T01", "landed"),
        true,
        false,
    )
    .unwrap();
    assert!(why.contains("is committed here and not on origin/main"));
    assert_eq!(
        refusal(
            &ask(&root, &root.join("specs/9001-x"), "T01", "landed"),
            false,
            false
        )
        .unwrap()
        .0,
        ""
    );
}

#[test]
fn python_s_reading_of_a_row() {
    assert!(!truthy(None));
    for (v, t) in [
        (json!(null), false),
        (json!(true), true),
        (json!(0), false),
        (json!(1.5), true),
        (json!(""), false),
        (json!("a"), true),
        (json!([]), false),
        (json!([1]), true),
        (json!({}), false),
        (json!({"a": 1}), true),
    ] {
        assert_eq!(truthy(Some(&v)), t, "{v}");
    }
    for (v, kind) in [
        (json!([]), "list"),
        (json!("s"), "str"),
        (json!(true), "bool"),
        (json!(null), "NoneType"),
        (json!(1), "number"),
    ] {
        assert!(field(&v, "x").unwrap_err().contains(&format!("'{kind}'")));
    }
    assert_eq!(files_of(&json!({"files": "ab"})).unwrap(), vec!["a", "b"]);
    assert_eq!(files_of(&json!({"files": {"k": 1}})).unwrap(), vec!["k"]);
    assert_eq!(
        files_of(&json!({"files": [1, "x"]})).unwrap(),
        vec!["1", "x"]
    );
    assert_eq!(files_of(&json!({})).unwrap(), Vec::<String>::new());
    assert!(files_of(&json!({"files": true})).is_err());
}

// A clone whose git fails (lane-74's fix-up r118): whether the lane ejected the task cannot be ruled out, so it is refused naming
// git's words.
#[test]
fn an_ejection_unreadable_where_git_fails_refuses() {
    let dir = repo("tick-ejected-git-fails");
    let root = root_of(&dir);
    std::fs::write(root.join(".git/config"), "[[[bad\n").unwrap();
    let said = super::ejected_refusal(&root, &root.join("specs/9001-x"), "T01", None);
    let words =
        said.contains("cannot be read against the lane's log") && said.contains("bad config");
    assert!(words, "{said}");
}

#[test]
fn a_landed_note_over_a_commit_its_task_branch_keeps_refuses_as_its_done_ref_s() {
    // 463 T152 (step 9, unit B2e): a hand-in kept on its handout's task branch, here as its second task, is the task's own commit
    // as its done ref is, whatever its subject says
    let dir = repo("landed-branch");
    let root = root_of(&dir);
    put(&root, "scripts/c.py", "z = 1\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "a hand-in"]);
    let landed = || landed_refusal(&root, "9001-x", "T01", "landed").unwrap();
    assert_eq!(landed(), "");
    git(
        &root,
        &["update-ref", "refs/heads/task/9001-T02+T01", "HEAD"],
    );
    assert!(landed().starts_with("the NOTE says landed, but scripts/c.py is committed"));
}

// 477 T653 (ask:r576-cannot-tick): T01 ejected, its repair r3 open as a fix-up's kind; a hand-in whose tree was briefed for r3 is
// r3's own and passes, and any other is refused naming r3's kind in the brief that lands it.
#[test]
fn an_ejected_task_passes_for_its_own_repair_s_hand_in_and_names_the_repair_s_kind_otherwise() {
    let dir = repo("tick-ejected-own-repair");
    let root = root_of(&dir);
    let common = root.join(".git");
    let sha = git(&root, &["rev-parse", "HEAD"]);
    let done = format!("{{\"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9001 T01\", \"commit\": \"{sha}\", \"handed_in\": true}}\n");
    put(&root, ".git/builder-pool.log", &done);
    put(&root, ".git/l7r-lane/lane.jsonl", &format!("{{\"utc\": \"2026-12-16T16:10:24Z\", \"event\": \"eject\", \"batch\": \"check-1\", \"change\": \"{sha}\", \"repair\": \"r3\", \"why\": \"red\"}}\n"));
    put(&root, ".git/l7r-lane/repairs.jsonl", &format!("{{\"utc\": \"2026-12-16T16:10:24Z\", \"repair\": \"r3\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"integrate\", \"ejected\": [\"{sha}\"], \"batch\": \"check-1\", \"why\": \"red\", \"units\": [\"rust/x test\"], \"attempt\": \"a.log\"}}\n"));
    assert!(l7r_shared::builder_queue::repairs::open(&common)
        .iter()
        .any(|r| r.id == "r3"));
    let d = root.join("specs/9001-x");
    let own = super::ejected_refusal(&root, &d, "T01", Some("r3"));
    assert_eq!(own, "");
    let other = super::ejected_refusal(&root, &d, "T01", Some("r4"));
    let brief = "make builder-brief T=T01 F=9001 KIND=integrate REPAIR=r3";
    assert!(other.contains(brief), "{other}");
}
