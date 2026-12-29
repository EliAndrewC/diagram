// Every reason the tick refuses: the plan gate unescaped, a spec waiting on an open feature, an open tooling fix, several together, and a
// "landed" note over work not on main.

use karo_gate_core::ci::fixtures::task_files;
use karo_gate_core::ci::fixtures::{git, put};
use serde_json::json;

use super::{field, files_of, landed_refusal, refusal, state, truthy, waits, Ask};
use crate::ask::ask;
use crate::tests::{env_of, held_repo, root_of};

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn the_plan_gate_unescaped_refuses_and_its_message_is_kept_only_when_it_passes() {
    let dir = held_repo("plan-gate");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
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
    let env = env_of(&[("PLAN_REVIEW_OK", "x")]);
    let from = Ask::with_env(&root, &d, "T01", "n", &env);
    assert_eq!(from.escaped.as_deref(), Some("x"));
}

#[test]
fn a_spec_that_waits_on_an_open_feature_refuses() {
    // Asserts LANDING_TAKES_FINISHED_WORK.waits_on_holds_ticks.
    let dir = held_repo("waits");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    assert_eq!(waits(&root, &d).unwrap(), "");
    std::fs::remove_file(d.join("spec.md")).unwrap();
    assert_eq!(waits(&root, &d).unwrap(), "", "no spec, no wait");
    put(&d, "spec.md", "**Waits on**: 9003\n");
    assert_eq!(waits(&root, &d).unwrap(), "");
    put(
        &root,
        "specs/open/features/9003-other/spec.md",
        "**Status**: In progress\n",
    );
    task_files(
        &root.join("specs/open/features/9003-other"),
        "- [ ] T01 a\n",
    );
    assert_eq!(
        waits(&root, &d).unwrap(),
        "9001-x waits on feature 9003 (9003-other), which is still open - its spec says `**Waits on**: 9003`; take its tasks once that one has closed"
    );
    task_files(
        &root.join("specs/open/features/9003-other"),
        "- [x] T01 a\n",
    );
    put(
        &root,
        "specs/open/features/9003-other/spec.md",
        "**Status**: Done 2026-11-12\n",
    );
    assert_eq!(waits(&root, &d).unwrap(), "");
    put(&d, "spec.md", "no wait\n");
    assert_eq!(waits(&root, &d).unwrap(), "");
    // a feature state that cannot be read raises
    put(&d, "spec.md", "**Waits on**: 9003\n");
    put(&root, ".tooling/affects.json", "not json");
    assert!(waits(&root, &d).unwrap_err().starts_with("open-features: "));
    assert!(state(&d).is_err());
    std::fs::write(d.join("spec.md"), [0xff]).unwrap();
    assert!(waits(&root, &d).is_err());
}

#[test]
fn every_refusal_is_said_together_numbered() {
    let dir = held_repo("together");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    put(
        &d,
        "arbiter.jsonl",
        &format!(
            "{}\n",
            json!({"trigger": "round:x", "fix": "open", "tooling_fix": "the fix"})
        ),
    );
    crate::project::tests::holding(&root, "T03");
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
    std::fs::remove_dir_all(d.join("tasks")).unwrap();
    std::fs::remove_file(d.join("plan.md")).unwrap();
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
    let dir = held_repo("landed");
    let root = root_of(&dir);
    let landed = |note: &str| landed_refusal(&root, "9001-x", "T01", note).unwrap();
    assert_eq!(landed("verified"), "");
    // no run: work committed off main refuses, the feature's records and the run records do not
    assert_eq!(landed("landed"), "");
    put(&root, "specs/open/features/9001-x/n.md", "n\n");
    put(&root, "dev/r.md", "n\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "records"]);
    assert_eq!(landed("LANDED"), "");
    // another task's work off main is no evidence against this one: the staged clone stands at staging's tip, ahead of main by every other
    // task's hand-in
    put(&root, "Makefile", "x:\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9001 T02, T011: other work"]);
    assert_eq!(landed("landed"), "");
    // this task's own commit, named in its subject, refuses with its files alone
    put(&root, "scripts/a.py", "x = 2\n");
    // a process record is not work that has to land
    put(&root, "docs/process/A_RULE/history.md", "n\n");
    // ...nor is any other record
    put(&root, "docs/process/NO_POLLING/measurements/a.md", "n\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9001 T02, T01: work"]);
    assert_eq!(landed("landed"), "the NOTE says landed, but scripts/a.py is committed here and not on origin/main - land it (scripts/sync-with-main.sh done, or make land F= T=<task> NOTE=, which lands it and ticks nothing), then tick");
    // ...and passes once main holds it - an ancestor of origin/main
    git(&root, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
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
    git(&root, &["update-ref", "refs/karo/done/9001-T01", "HEAD"]);
    assert!(landed("landed").starts_with("the NOTE says landed, but scripts/c.py is committed"));
    git(&root, &["checkout", "-q", "-b", "side", "origin/main"]);
    git(&root, &["cherry-pick", "main"]);
    git(&root, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&root, &["checkout", "-q", "main"]);
    assert_eq!(landed("landed"), "");
}

// The done ref a task got before it became a standalone one still names its commit, whatever the subject says: missed, a tick is let
// through over work that never landed.
#[test]
fn a_ref_from_before_a_task_became_standalone_keeps_its_unlanded_file_in_sight() {
    let dir = held_repo("landed-moved");
    let root = root_of(&dir);
    put(&root, "specs/task-map.tsv", "9001 T01\tS12\t2026-12-20\n");
    put(&root, "scripts/a.py", "x = 2\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "a hand-in"]);
    let landed = || landed_refusal(&root, "standalone-tasks", "S12", "landed").unwrap();
    assert_eq!(landed(), "");
    git(&root, &["update-ref", "refs/karo/done/9001-T01", "HEAD"]);
    assert!(landed().starts_with("the NOTE says landed, but scripts/a.py is committed"));
}

// The fixture with `scripts/a.py` changed and committed here, not on `origin/main`: where the landed note's other tests start. Each
// `landed` reading fetches `origin`, so the readings are split among several tests to keep each one fast.
fn worked(tag: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let dir = held_repo(tag);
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
            json!(["scripts/a.py", ".tooling/logs/review-ledger/2026-11.md"]),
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
    // rows that cannot be read raise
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
        &ask(
            &root,
            &root.join("specs/open/features/9001-x"),
            "T01",
            "landed",
        ),
        true,
        false,
    )
    .unwrap();
    assert!(why.contains("is committed here and not on origin/main"));
    assert_eq!(
        refusal(
            &ask(
                &root,
                &root.join("specs/open/features/9001-x"),
                "T01",
                "landed"
            ),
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

#[test]
fn a_landed_note_over_a_commit_its_task_branch_keeps_refuses_as_its_done_ref_s() {
    // a hand-in kept on its handout's task branch, here as its second task, is the task's own commit as its done ref's is, whatever its
    // subject says
    let dir = held_repo("landed-branch");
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

// T01 is ejected, its repair r3 open as an integrate repair. A hand-in whose tree was briefed for r3 is r3's own and passes; any other is
// refused, naming r3's kind in the brief that lands it.
#[test]
fn an_ejected_task_passes_for_its_own_repair_s_hand_in_and_names_the_repair_s_kind_otherwise() {
    let dir = held_repo("tick-ejected-own-repair");
    let root = root_of(&dir);
    let common = root.join(".git");
    let sha = git(&root, &["rev-parse", "HEAD"]);
    let done = format!("{{\"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9001 T01\", \"commit\": \"{sha}\", \"handed_in\": true}}\n");
    put(&root, ".git/builder-pool.log", &done);
    put(&root, ".git/karo-lane/lane.jsonl", &format!("{{\"utc\": \"2026-12-16T16:10:24Z\", \"event\": \"eject\", \"batch\": \"check-1\", \"change\": \"{sha}\", \"repair\": \"r3\", \"why\": \"red\"}}\n"));
    put(&root, ".git/karo-lane/repairs.jsonl", &format!("{{\"utc\": \"2026-12-16T16:10:24Z\", \"repair\": \"r3\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"integrate\", \"ejected\": [\"{sha}\"], \"batch\": \"check-1\", \"why\": \"red\", \"units\": [\"rust/x test\"], \"attempt\": \"a.log\"}}\n"));
    assert!(karo_queue::builder_queue::repairs::open(&common)
        .iter()
        .any(|r| r.id == "r3"));
    let d = root.join("specs/open/features/9001-x");
    let own = super::ejected_refusal(&root, &d, "T01", Some("r3"));
    assert_eq!(own, "");
    let other = super::ejected_refusal(&root, &d, "T01", Some("r4"));
    let brief = "make builder-brief T=T01 F=9001 KIND=integrate REPAIR=r3";
    assert!(other.contains(brief), "{other}");
}

// Catches git's quoted form of a name taken as a path: the file was then compared under a name no branch holds, so a landed file was
// refused as not landed.
#[test]
fn a_landed_file_whose_name_is_not_ascii_is_found_landed() {
    let dir = held_repo("landed-name");
    let root = root_of(&dir);
    let landed = || landed_refusal(&root, "9001-x", "T01", "landed").unwrap();
    put(&root, "map-data/gō.json", "{}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9001 T01: an entry"]);
    assert!(landed().contains(" but map-data/gō.json is committed"));
    // the branch holds the same file by another commit
    git(&root, &["checkout", "-q", "-b", "other", "origin/main"]);
    put(&root, "map-data/gō.json", "{}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "tooling landed"]);
    git(&root, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&root, &["checkout", "-q", "main"]);
    assert_eq!(landed(), "");
}
