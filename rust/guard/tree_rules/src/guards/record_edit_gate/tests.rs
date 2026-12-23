// The gate over a fixture clone, the shell guard stubbed (`tests/hooks/test-record-edit-hooks.sh` drives the real one).

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::mode_for;
use l7r_hooks::protocol::Event;

fn world(tag: &str, guard: &str) -> l7r_base::tempdir::Held<PathBuf> {
    let d = l7r_base::tempdir::TempDir::new(&format!("guard-regate-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    std::fs::create_dir_all(d.join("scripts/hooks")).unwrap();
    std::fs::write(d.join("scripts/hooks/record-edit-hooks.sh"), guard).unwrap();
    let held = d.canonicalize().unwrap();
    d.hold(held)
}

fn event(tool: &str, input: &Value, at: &Path) -> Event {
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": tool, "cwd": at, "tool_input": input}),
    }
}

#[test]
fn a_plain_call_concerns_nothing_and_a_record_call_does() {
    let d = world("modes", "");
    let bash = |c: &str| mode_for(&event("Bash", &json!({"command": c}), &d), &d);
    let edit = |p: &str| mode_for(&event("Edit", &json!({"file_path": p}), &d), &d);
    assert_eq!(bash("ls"), None);
    assert_eq!(bash("make quick"), None);
    assert_eq!(bash("make done"), Some("pretool-bash"));
    assert_eq!(bash("FULL=1 make -s done"), Some("pretool-bash"));
    // feature 451 T02: the gate read by the one make detector, past `timeout` and `flock`
    assert_eq!(bash("timeout 2400 make done"), Some("pretool-bash"));
    assert_eq!(bash("flock /tmp/x make done"), Some("pretool-bash"));
    assert_eq!(bash("echo make done"), None);
    assert_eq!(bash("make apply-edits FROM=x"), Some("pretool-bash"));
    assert_eq!(edit("/r/notes.md"), None);
    assert_eq!(edit("/r/rust/guard/src/a.rs"), None);
    assert_eq!(edit("/r/research/site/q/x.html"), Some("pretool"));
    assert_eq!(edit("research/site/a.html"), Some("pretool"));
    assert_eq!(
        edit("/r/l7r/diagram/interactive/assets/modals/sheet/bath.md"),
        Some("pretool")
    );
    assert_eq!(
        edit("/r/l7r/diagram/interactive/assets/glossary.json"),
        Some("pretool")
    );
    std::fs::write(d.join(".git/checks-open.json"), r#"{"dispatches": {}}"#).unwrap();
    assert_eq!(bash("ls"), None);
    std::fs::write(
        d.join(".git/checks-open.json"),
        "{\n \"plan_holds\": {},\n \"x\": 1\n}",
    )
    .unwrap();
    assert_eq!(bash("ls"), None, "the key stays, empty, after every hold");
    std::fs::write(
        d.join(".git/checks-open.json"),
        r#"{"plan_holds": {}, "plan_snaps": {"a": "the state's \"plan_holds\": {\"t\": 1}"}}"#,
    )
    .unwrap();
    assert_eq!(bash("ls"), None);
    std::fs::write(
        d.join(".git/checks-open.json"),
        r#"{"plan_holds": {"t": {}}}"#,
    )
    .unwrap();
    assert_eq!(bash("ls"), Some("pretool-bash"));
    assert_eq!(edit("/r/notes.md"), None);
    assert_eq!(edit("/r/specs/449-x/plan.md"), Some("pretool"));
    let moved = "/r/specs/open/features/449-x/plan.md"; // 498 T05
    assert_eq!(edit(moved), Some("pretool"));
}

#[test]
fn a_worktree_is_resolved_and_no_repository_holds_nothing() {
    let d = world("worktree", "");
    let main_git = d.join("main.git");
    std::fs::create_dir_all(main_git.join("worktrees/w")).unwrap();
    std::fs::write(main_git.join("worktrees/w/commondir"), "../..\n").unwrap();
    std::fs::remove_dir_all(d.join(".git")).unwrap();
    std::fs::write(
        d.join(".git"),
        format!("gitdir: {}\n", main_git.join("worktrees/w").display()),
    )
    .unwrap();
    let ls = event("Bash", &json!({"command": "ls"}), &d);
    assert_eq!(mode_for(&ls, &d), None);
    std::fs::write(
        main_git.join("checks-open.json"),
        r#"{"plan_holds": {"t": {}}}"#,
    )
    .unwrap();
    assert_eq!(mode_for(&ls, &d), Some("pretool-bash"));
    std::fs::write(d.join(".git"), format!("gitdir: {}\n", main_git.display())).unwrap();
    assert_eq!(mode_for(&ls, &d), Some("pretool-bash"));
    std::fs::write(d.join(".git"), "not a gitdir line").unwrap();
    assert_eq!(mode_for(&ls, &d), None);
    assert_eq!(mode_for(&ls, Path::new("/")), None);
    let bare = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Edit"}),
    };
    assert_eq!(mode_for(&bare, Path::new("/")), None);
}
