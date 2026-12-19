// The unfiled Stop rule (494 T51), on a coordinator's tree of the develop branch layout whose `staging` lacks its filings.
// GUARD_EDIT_OK: feature 494 T51 - the unfiled Stop rule's tests

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

use crate::guards::escalation_hooks::judge;
use crate::protocol::{Answer, Event};
use crate::shared::builder_pool::{self, Tree, COORDINATOR};
use crate::shared::checks::git_stdout;
use crate::shared::session::Session;

const TASKS: &str = "specs/494-x/tasks.md";
const SWITCHES: &str = "docs/settings/switches.json";
const KEPT: &str = "refs/worktree/l7r-file-staged-kept";

fn git(dir: &Path, args: &[&str]) {
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let mut call = Command::new("git");
    let ran = call.arg("-C").arg(dir).args(who).args(args).output();
    let ran = ran.unwrap();
    let err = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert!(ran.status.success(), "{args:?}: {err}");
}

fn write(d: &Path, rel: &str, text: &str) {
    let at = d.join(rel);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// The checkout's coordinator's tree, detached at `staging`'s tip, with `hand-in-base` at `base`.
fn world(tag: &str, base: &str) -> crate::shared::tempdir::Held<PathBuf> {
    crate::shared::log::quiet();
    let d = crate::shared::tempdir::TempDir::new(&format!("guard-unfiled-{tag}"));
    let main = d.canonicalize().unwrap().join("diagram");
    std::fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q", "-b", "main"]);
    write(&main, TASKS, "- [ ] T01 one\n");
    let set = json!({"hand-in-base": {"state": base}});
    write(&main, SWITCHES, &set.to_string());
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-q", "-m", "base"]);
    git(&main, &["branch", "staging"]);
    let tree = main.join(".worktrees/coordinator");
    let at = tree.to_string_lossy().into_owned();
    git(
        &main,
        &["worktree", "add", "-q", "--detach", &at, "staging"],
    );
    let entry = Tree {
        tree: tree.clone(),
        feature: String::new(),
        tasks: vec![COORDINATOR.to_owned()],
        since: String::new(),
    };
    builder_pool::write(&main.join(".git"), &[entry]).unwrap();
    d.hold(tree)
}

fn checkout(d: &Path) -> PathBuf {
    d.ancestors().nth(2).unwrap().to_path_buf()
}

fn commit(d: &Path, text: &str, subject: &str) {
    write(d, TASKS, text);
    git(d, &["commit", "-q", "-am", subject]);
}

// What the Stop on `last` refuses, the harness listing `tasks` as running.
fn stop(d: &Path, last: &str, tasks: &Value) -> String {
    let e = Event {
        name: "Stop".to_owned(),
        input: json!({"session_id": "t", "transcript_path": d.join("none.jsonl"),
            "last_assistant_message": last, "background_tasks": tasks}),
    };
    let got = judge(&e, &Session::from_input(&e.input), d);
    got.iter()
        .map(|a| match a {
            Answer::Refuse(t) => t.clone(),
            other => format!("{other:?}"),
        })
        .collect()
}

fn idle(d: &Path) -> String {
    stop(d, "Done.", &json!([]))
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn the_coordinator_s_unfiled_commits_hold_the_stop() {
    let d = world("commits", "staged");
    assert_eq!(idle(&d), "");
    commit(&d, "- [ ] T01 one\n- [ ] T02 two\n", "494 T02: its line");
    let got = idle(&d);
    assert!(got.starts_with("FILINGS NOT FILED"), "{got}");
    assert!(got.contains("494 T02: its line"), "{got}");
    assert!(got.contains("make file-staged COMMITTED=1"), "{got}");
    // the same change on `staging` under another commit is filed
    let main = checkout(&d);
    git(&main, &["checkout", "-q", "staging"]);
    write(&main, "other.md", "x\n");
    git(&main, &["add", "other.md"]);
    git(&main, &["commit", "-q", "-m", "another hand-in"]);
    let head = git_stdout(&d, &["rev-parse", "HEAD"]);
    git(&main, &["cherry-pick", &head]);
    assert_eq!(idle(&d), "");
}

// A tracked edit of the files the coordinator keeps holds it; an agent's draft of another file does not.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn the_coordinator_s_unfiled_edits_hold_the_stop() {
    let d = world("edits", "staged");
    let set = json!({"hand-in-base": {"state": "staged"}, "x": 1});
    write(&d, SWITCHES, &set.to_string());
    assert_eq!(idle(&d), "");
    write(&d, TASKS, "- [ ] T01 one, corrected\n");
    let got = idle(&d);
    assert!(got.contains(TASKS) && !got.contains(SWITCHES), "{got}");
    assert!(got.contains("make file-staged MSG="), "{got}");
    // staged is unfiled all the same
    git(&d, &["add", TASKS]);
    assert!(idle(&d).contains(TASKS));
}

// A commit a filing held back is kept by ref until what it owes is paid; one made after it is not.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_held_directory_passes() {
    let d = world("held", "staged");
    commit(&d, "- [ ] T01 one\n- [ ] T02 two\n", "the held one");
    git(&d, &["update-ref", KEPT, "HEAD"]);
    assert_eq!(idle(&d), "");
    commit(&d, "- [ ] T02 two\n- [ ] T03 three\n", "a later one");
    let got = idle(&d);
    assert!(got.contains("a later one"), "{got}");
    assert!(!got.contains("the held one"), "{got}");
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_running_filing_passes() {
    let d = world("running", "staged");
    commit(&d, "- [ ] T02 two\n", "unfiled");
    let shell = |c: &str| json!({"id": "b1", "type": "shell", "command": c});
    for (t, passes) in [
        (shell("cd /d && make file-staged COMMITTED=1"), true),
        (shell("make -s task-add F=494 TITLE=x"), true),
        (shell("make watchdog"), false),
        (
            json!({"id": "a1", "type": "subagent", "description": "a count"}),
            false,
        ),
        (
            json!({"id": "w1", "type": "workflow", "name": "close-out"}),
            false,
        ),
    ] {
        let got = stop(&d, "Done.", &json!([t]));
        assert_eq!(got.is_empty(), passes, "{t}: {got}");
    }
    // another process's filing holds the tree's commit lock
    let own = git_stdout(&d, &["rev-parse", "--absolute-git-dir"]);
    let lock = Path::new(&own).join("l7r-clone-commit.lock");
    let held = crate::shared::tool::flock_within(&lock, 5.0);
    let held = held.unwrap().unwrap();
    assert_eq!(idle(&d), "");
    assert!(crate::shared::tool::flock(&held, "-u"));
    assert!(!idle(&d).is_empty());
}

// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn the_escape_is_a_line_with_its_reason() {
    let d = world("escape", "staged");
    commit(&d, "- [ ] T02 two\n", "unfiled");
    let with = |why: &str| stop(&d, &format!("Done.\nUNFILED_OK:{why}"), &json!([]));
    assert!(with("").starts_with("UNFILED_OK WITH NO REASON"));
    assert_eq!(with(" the GM reads it first"), "");
}

// Only the coordinator's tree, and only while filings go to `staging`.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn another_tree_or_base_is_not_judged() {
    let d = world("origin", "origin");
    commit(&d, "- [ ] T02 two\n", "unfiled");
    assert_eq!(idle(&d), "");
    let d = world("other", "staged");
    let main = checkout(&d);
    commit(&main, "- [ ] T02 two\n", "main's own");
    assert_eq!(idle(&main), "");
    // the coordinator's tree is judged wherever its turn ends
    commit(&d, "- [ ] T03 three\n", "unfiled");
    let got = idle(&main);
    assert!(got.contains("unfiled"), "{got}");
    assert!(!got.contains("main's own"), "{got}");
}

// An agent that commits in the tree passes what its own work writes - its feature's directory, the review ledger, a tier-cycle's or
// verdict-apply's decision records - and nothing beside it.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_running_agent_passes_its_own_work_alone() {
    let d = world("agent", "staged");
    // its kind and its feature stand in its meta and its prompt, the entry naming neither
    let of = |id: &str, kind: &str, description: &str, prompt: &str| {
        let at = format!("none/subagents/agent-{id}");
        let meta = json!({"agentType": kind, "description": description});
        write(&d, &format!("{at}.meta.json"), &meta.to_string());
        let first = json!({"type": "user", "message": {"role": "user", "content": prompt}});
        write(&d, &format!("{at}.jsonl"), &format!("{first}\n"));
        json!([{"id": id, "type": "subagent"}])
    };
    let mine = of("a1", "spec-cycle", "494: drop a step", "go");
    let prompted = of("a2", "spec-cycle", "drop a step", "FEATURE: specs/494-x");
    let other = of("a3", "spec-cycle", "496: drop a step", "go");
    let count = of("a4", "measure-reader", "494: a count", "go");
    let verdicts = of("a5", "verdict-apply", "apply the verdict", "go");
    commit(&d, "- [ ] T02 two\n", "494 T02: its line");
    assert_eq!(stop(&d, "Done.", &mine), "");
    assert_eq!(stop(&d, "Done.", &prompted), "");
    for tasks in [&other, &count, &verdicts] {
        let got = stop(&d, "Done.", tasks);
        assert!(got.contains("494 T02: its line"), "{tasks}: {got}");
    }
    // the same for an edit, and the cycle's ledger rows pass
    write(&d, TASKS, "- [ ] T02 two, corrected\n");
    write(&d, "docs/records/review-ledger/2026-12.md", "| a row |\n");
    git(&d, &["add", "docs"]);
    assert_eq!(stop(&d, "Done.", &mine), "");
    assert!(stop(&d, "Done.", &other).contains(TASKS));
    // the coordinator's own filing beside it is held, whole where one commit mixes the two
    write(&d, "specs/495-y/tasks.md", "- [ ] T01 one\n");
    git(&d, &["add", "specs"]);
    git(&d, &["commit", "-q", "-am", "495 T01: filed"]);
    let got = stop(&d, "Done.", &mine);
    assert!(got.contains("495 T01: filed"), "{got}");
    assert!(!got.contains("494 T02"), "{got}");
    // a decision's directory is a verdict-apply's
    git(&d, &["update-ref", KEPT, "HEAD"]);
    write(&d, "docs/process/SOME_IDENT/why.md", "x\n");
    git(&d, &["add", "docs"]);
    git(&d, &["commit", "-q", "-m", "a verdict applied"]);
    assert_eq!(stop(&d, "Done.", &verdicts), "");
    assert!(!stop(&d, "Done.", &mine).is_empty());
}
