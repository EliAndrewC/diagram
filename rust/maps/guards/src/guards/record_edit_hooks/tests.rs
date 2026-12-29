use std::path::Path;

use serde_json::{json, Value};

use super::{judge, GUARD};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::testkit::{clone_at, dir};

fn event(cwd: Option<&Path>, tool: &str, ti: &Value) -> Event {
    let mut input = json!({"tool_name": tool, "tool_input": ti, "session_id": "s"});
    if let Some(c) = cwd {
        input["cwd"] = json!(c);
    }
    Event {
        name: "PreToolUse".to_owned(),
        input,
    }
}

// The tree's gate launcher, stood in for: it prints `out`.
fn gate(tree: &Path, out: &'static str) {
    gate_ends(tree, 0, out);
}

// `gate`, ending with `code`.
fn gate_ends(tree: &Path, code: i32, out: &'static str) {
    let script = tree.join("scripts/gates/karo-gate.sh");
    karo_os::testkit::launcher(&script, move |_| karo_os::testkit::says(code, out));
}

fn call(e: &Event, here: &Path, tree: &Path) -> Vec<Answer> {
    judge(e, &Session::from_input(&e.input), here, tree)
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.page_frozen.
#[test]
fn a_plain_call_passes_and_a_frozen_page_is_refused() {
    karo_os::log::quiet();
    let root = clone_at("freeze");
    gate(&root, "");
    assert!(call(
        &event(Some(&root), "Bash", &json!({"command": "ls"})),
        &root,
        &root
    )
    .is_empty());
    assert!((GUARD.decide)(
        &event(Some(&root), "Bash", &json!({"command": "ls"})),
        &Session::from_input(&json!({}))
    )
    .is_empty());
    let page = json!({"file_path": "research/questions/0105-x.html", "old_string": "a", "new_string": "b"});
    std::fs::write(root.join(".git/checks-open.json"), json!({"feature": "999-x", "dispatches": {"a": {"check": "quote-check", "subjects": ["q:0105"], "state": "running", "t": 1e12}}}).to_string()).unwrap();
    assert!(
        matches!(&call(&event(Some(&root), "Edit", &page), &root, &root)[..], [Answer::Refuse(t)] if t.starts_with("BLOCKED: q:0105 is frozen"))
    );
    assert!(call(
        &event(None, "Bash", &json!({"command": "ls"})),
        &root,
        &root
    )
    .is_empty());
    assert!(call(
        &event(Some(&root), "Bash", &json!({"command": "make done"})),
        &root,
        &root
    )
    .is_empty());
    std::fs::write(root.join(".git/checks-open.json"), r#"{"dispatches": {}}"#).unwrap();
    assert!(call(&event(Some(&root), "Edit", &page), &root, &root).is_empty());
}

#[test]
fn the_route_rewrites_or_refuses() {
    karo_os::log::quiet();
    let root = dir("route");
    let page =
        json!({"file_path": "/r/research/site/q/x.html", "old_string": "o", "new_string": "n"});
    let rewrite = r#"{"verdict": "rewrite", "hook": {"hookSpecificOutput": {"updatedInput": {"file_path": "moved"}, "additionalContext": "re-aimed"}}}"#;
    gate(&root, rewrite);
    let e = event(Some(&root), "Edit", &page);
    assert!(
        matches!(&call(&e, &root, &root)[..], [Answer::Rewrite(v), Answer::Notice(n)] if v["file_path"] == "moved" && n == "re-aimed")
    );
    gate(
        &root,
        r#"{"verdict": "rewrite", "hook": {"updatedInput": {"file_path": "bare"}}}"#,
    );
    assert!(
        matches!(&call(&e, &root, &root)[..], [Answer::Rewrite(v)] if v["file_path"] == "bare")
    );
    gate(
        &root,
        r#"{"verdict": "refuse", "message": "no fragment", "rule": "text-in-no-fragment"}"#,
    );
    assert!(
        matches!(&call(&e, &root, &root)[..], [Answer::Refuse(t)] if t == "BLOCKED: no fragment\n(record-edit-hooks)\n")
    );
    gate(&root, r#"{"verdict": "refuse", "message": "m"}"#);
    assert!(matches!(&call(&e, &root, &root)[..], [Answer::Refuse(_)]));
    gate(&root, r#"{"verdict": "pass"}"#);
    assert!(call(&e, &root, &root).is_empty());
    gate(&root, "not json");
    assert!(call(&e, &root, &root).is_empty());
}

// The route is asked of the launcher by `bash`, not by its `#!/usr/bin/env bash`, whose `env` is one more program to start on every
// call, so a launcher with no shebang and no exec bit still answers.
#[test]
fn the_route_is_asked_of_the_launcher_by_bash_not_its_shebang() {
    karo_os::log::quiet();
    let root = dir("route-bash");
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    std::fs::write(
        root.join("scripts/gates/karo-gate.sh"),
        "cat >/dev/null\necho '{\"verdict\": \"refuse\", \"message\": \"by bash\"}'\n",
    )
    .unwrap();
    let page =
        json!({"file_path": "/r/research/site/q/x.html", "old_string": "o", "new_string": "n"});
    let e = event(Some(&root), "Edit", &page);
    assert!(matches!(&call(&e, &root, &root)[..], [Answer::Refuse(t)] if t.contains("by bash")));
}

// Catches a route printed by a gate that failed taken as its answer.
#[test]
fn a_gate_that_fails_routes_nothing() {
    karo_os::log::quiet();
    let root = dir("route-fails");
    let page =
        json!({"file_path": "/r/research/site/q/x.html", "old_string": "o", "new_string": "n"});
    let e = event(Some(&root), "Edit", &page);
    let said = r#"{"verdict": "refuse", "message": "no"}"#;
    gate_ends(&root, 0, said);
    assert_eq!(call(&e, &root, &root).len(), 1);
    gate_ends(&root, 1, said);
    assert!(call(&e, &root, &root).is_empty());
}

// Catches an edit of the record that goes unrouted in a project with no launcher of its own.
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_tree_with_no_launcher_has_its_route_from_the_running_build() {
    karo_os::log::quiet();
    let root = dir("route-kept");
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    std::fs::write(root.join("scripts/gates/karo-gate.sh"), "").unwrap();
    karo_os::testkit::tools_elsewhere(&root, &root.join("kept"));
    gate(
        &root.join("kept"),
        r#"{"verdict": "refuse", "message": "no"}"#,
    );
    let page =
        json!({"file_path": "/r/research/site/q/x.html", "old_string": "o", "new_string": "n"});
    let e = event(Some(&root), "Edit", &page);
    assert_eq!(call(&e, &root, &root).len(), 1);
}
