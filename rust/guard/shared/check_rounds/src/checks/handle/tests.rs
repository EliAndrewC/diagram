use std::path::Path;

use serde_json::{json, Value};

use super::{batch_refusal, blocked_text, close, escape_for, escaped, handle};
use crate::checks::{load, save};
use l7r_os::testkit::memory_clone_at as clone_at;

const MANIFEST: &str = "unit: quote-check:0105.drawing#bath abc\n";

fn setup(
    tag: &str,
) -> (
    l7r_os::tempdir::Held<std::path::PathBuf>,
    std::path::PathBuf,
) {
    l7r_os::log::quiet();
    let root = clone_at(tag);
    let manifest = root.join("MANIFEST.md");
    std::fs::write(&manifest, MANIFEST).unwrap();
    (root, manifest)
}

fn agent(root: &Path, sub: &str, prompt: &str, tid: &str) -> Value {
    json!({"cwd": root, "tool_name": "Agent", "tool_use_id": tid, "tool_input": {"subagent_type": sub, "prompt": prompt}})
}

fn state(root: &Path) -> Value {
    load(&root.join(".git/checks-open.json"))
}

fn holds(root: &Path) -> Value {
    load(&root.join(".git/plan-holds.json"))
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.page_frozen.
// Asserts CHECKS_DECIDE_THEN_FREEZE.round_edits_alone.
// Asserts CHECKS_DECIDE_THEN_FREEZE.silent_check_closed.
#[test]
fn a_check_round_goes_through_every_mode() {
    let (root, manifest) = setup("round");
    let prompt = format!("Read {}", manifest.display());
    assert_eq!(
        handle(
            "dispatch",
            &agent(&root, "quote-check", &prompt, "t1"),
            Some(1000.0)
        ),
        ""
    );
    assert_eq!(state(&root)["dispatches"]["t1"]["state"], json!("pending"));
    let launched = json!({"cwd": root, "tool_name": "Agent", "tool_use_id": "t1", "tool_input": {}, "tool_response": {"status": "async_launched", "agentId": "ag1"}});
    assert_eq!(handle("launched", &launched, Some(1000.0)), "");
    assert_eq!(state(&root)["dispatches"]["t1"]["state"], json!("running"));
    let page = json!({"cwd": root, "tool_name": "Edit", "tool_input": {"file_path": "research/questions/0105-x.html", "old_string": "a", "new_string": "b"}});
    assert!(handle("edit", &page, Some(1000.0)).contains("frozen while its checks run"));
    let escaped_edit = json!({"cwd": root, "tool_name": "Edit", "tool_input": {"file_path": "research/questions/0105-x.html", "old_string": "FREEZE_OK=\"a hand fix here\"", "new_string": "b"}});
    assert_eq!(handle("edit", &escaped_edit, Some(1000.0)), "");
    let other_tool = json!({"cwd": root, "tool_name": "Read", "tool_input": {"file_path": "x"}});
    assert_eq!(handle("edit", &other_tool, Some(1000.0)), "");
    let done = json!({"cwd": root, "agent_id": "ag1", "agent_type": "quote-check", "last_assistant_message": "q: 1\n\nEDIT research/questions/0105-x.html\n<<<\na\n===\nb\n>>>\n"});
    assert_eq!(handle("returned", &done, Some(1000.0)), "");
    assert_eq!(state(&root)["dispatches"]["t1"]["state"], json!("returned"));
    assert_eq!(handle("edit", &page, Some(1000.0)), "");
    assert_eq!(handle("unknown", &page, Some(1000.0)), "");
    let stop = json!({"cwd": root, "tool_name": "TaskStop", "tool_input": {"task_id": "ag9"}, "tool_response": {}});
    assert_eq!(
        handle(
            "dispatch",
            &agent(&root, "record-format", "no manifest", "t2"),
            Some(1000.0)
        ),
        ""
    );
    let mut s = state(&root);
    s["dispatches"]["t2"]["aid"] = json!("ag9");
    s["dispatches"]["t2"]["state"] = json!("running");
    save(&root.join(".git/checks-open.json"), &s).unwrap();
    assert_eq!(handle("launched", &stop, Some(1000.0)), "");
    assert_eq!(
        state(&root)["dispatches"]["t2"]["closed"],
        json!("stopped by the session (TaskStop)")
    );
    let shell = json!({"cwd": root, "tool_name": "TaskStop", "tool_input": {"shell_id": "ag8"}, "tool_response": {}});
    assert_eq!(handle("launched", &shell, Some(1000.0)), "");
    assert_eq!(
        handle(
            "dispatch",
            &json!({"cwd": root, "tool_name": "Bash"}),
            Some(1000.0)
        ),
        ""
    );
    assert_eq!(
        handle(
            "launched",
            &json!({"cwd": root, "tool_name": "Bash"}),
            Some(1000.0)
        ),
        ""
    );
    assert_eq!(
        handle(
            "dispatch",
            &json!({"cwd": "/nonexistent-l7r", "tool_name": "Agent"}),
            Some(1.0)
        ),
        ""
    );
    assert_eq!(handle("edit", &json!({}), None), "");
    assert_eq!(
        handle(
            "launched",
            &json!({"cwd": root, "tool_name": "Agent", "tool_response": 3}),
            Some(1.0)
        ),
        ""
    );
    let write = json!({"cwd": root, "tool_name": "Write", "tool_input": {"file_path": "research/questions/0105-x.html", "content": "b"}});
    assert!(handle("edit", &write, Some(1000.0)).contains("none of the 1 edit(s)"));
    let worktree = clone_at("wt-owner");
    let common = worktree.join("x.git");
    std::fs::create_dir_all(common.join("worktrees/w")).unwrap();
    std::fs::write(common.join("worktrees/w/commondir"), "../..\n").unwrap();
    let wt = worktree.join("wt");
    std::fs::create_dir_all(&wt).unwrap();
    std::fs::write(
        wt.join(".git"),
        format!("gitdir: {}\n", common.join("worktrees/w").display()),
    )
    .unwrap();
    assert_eq!(
        handle(
            "dispatch",
            &json!({"cwd": wt, "tool_name": "Agent", "tool_input": {"subagent_type": "quote-check", "prompt": "plain"}}),
            Some(1.0)
        ),
        ""
    );
    assert_eq!(load(&common.join("checks-open.json"))["feature"], json!(""));
}

#[test]
fn a_new_feature_keeps_the_counts_their_home_and_the_dispatches() {
    let (root, _) = setup("feature");
    save(
        &root.join(".git/checks-open.json"),
        &json!({"feature": "000-old", "rounds": {"x": 9}, "dispatches": {"a": {}}}),
    )
    .unwrap();
    assert_eq!(
        handle(
            "dispatch",
            &agent(&root, "quote-check", "plain", "tx"),
            Some(1000.0)
        ),
        ""
    );
    let s = state(&root);
    assert_eq!(s["feature"], json!("999-x"));
    // a count follows its unit
    assert_eq!(s["rounds"]["x"], json!(9));
    assert_eq!(s["round_home"]["x"], json!("000-old"));
    assert!(s["dispatches"].get("a").is_some() && s["dispatches"].get("tx").is_some());
}

// Asserts GUARD_ESCAPE_STATES_REASON.reason_floor.
#[test]
fn escapes_and_their_rules() {
    let (root, manifest) = setup("escapes");
    let modal = root.join("mm/MANIFEST.md");
    std::fs::create_dir_all(modal.parent().unwrap()).unwrap();
    std::fs::write(&modal, "unit: modal-form:sheet/bath fp\n").unwrap();
    let kinds = json!({"utc": 1.0, "batches": {"modal-form": ["sheet/bath", "sheet/well"]}});
    std::fs::write(root.join(".git/modal-batches.json"), kinds.to_string()).unwrap();
    let batched = handle(
        "dispatch",
        &agent(
            &root,
            "modal-form",
            &format!("Read {}", modal.display()),
            "mf",
        ),
        Some(10.0),
    );
    assert!(batched.ends_with(", batched"));
    assert!(!escaped("X_OK", "no token"));
    assert!(!escaped("X_OK", "X_OK=\"short\""));
    // two words joined by a hyphen are two, as every guard counts them
    assert!(!escaped("X_OK", "X_OK=\"onewordlongenough\""));
    assert!(escaped("X_OK", "X_OK=\"read-only\""));
    assert!(escaped("X_OK", "X_OK=\"two words enough\""));
    assert_eq!(escape_for("a, batched"), "BATCH_OK");
    assert_eq!(escape_for("the arbiter said"), "ARBITER_OK");
    assert_eq!(escape_for("a freeze"), "FREEZE_OK");
    assert!(blocked_text("the arbiter").ends_with(
        "\n(escape ARBITER_OK=\"<reason: 2+ words, 8+ characters>\" in the prompt or the edit)\n"
    ));
    let named = "the arbiter, or ARBITER_OK=\"<reason>\" - logged";
    assert_eq!(blocked_text(named), format!("BLOCKED: {named}\n"));
    let prompt = format!("Read {} BATCH_OK=\"a single pop-up here\" FREEZE_OK=\"a hand fix here\" ARBITER_OK=\"the arbiter ruled it\"", manifest.display());
    assert_eq!(
        handle(
            "dispatch",
            &agent(&root, "record-format", &prompt, "t3"),
            Some(1000.0)
        ),
        ""
    );
    let wave = format!("Read {}", manifest.display());
    assert_eq!(
        handle(
            "dispatch",
            &agent(&root, "quote-check", &wave, "wave:1"),
            Some(1000.0)
        ),
        ""
    );
    assert!(state(&root)["dispatches"]["wave:1"].get("wave").is_some());
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one clone walked through every branch of a dispatch"
)]
fn the_round_arbiter_and_budget_and_plan_holds_are_handled() {
    let (root, _) = setup("branches");
    std::fs::write(
        root.join("specs/open/features/999-x/arbiter.jsonl"),
        "{\"trigger\": \"ask:done\", \"ruling\": \"accept\"}\n",
    )
    .unwrap();
    let bundle = root.join("arb-MANIFEST.md");
    std::fs::write(&bundle, "trigger: ask:done\n").unwrap();
    let said = handle(
        "dispatch",
        &agent(
            &root,
            "round-arbiter",
            &format!("Read {}", bundle.display()),
            "r",
        ),
        Some(1.0),
    );
    assert!(said.contains("already ruled"));
    // a ruling is final: no escape passes this refusal, so the hook offers none
    assert_eq!(blocked_text(&said), format!("BLOCKED: {said}\n"));
    std::fs::write(&bundle, "trigger: ask:other\n").unwrap();
    assert_eq!(
        handle(
            "dispatch",
            &agent(
                &root,
                "round-arbiter",
                &format!("Read {}", bundle.display()),
                "r"
            ),
            Some(1.0)
        ),
        ""
    );
    assert_eq!(
        handle(
            "dispatch",
            &agent(&root, "round-arbiter", "no manifest", "r"),
            Some(1.0)
        ),
        ""
    );
    assert_eq!(
        handle(
            "dispatch",
            &agent(&root, "work-budget", "no stage here", "w"),
            Some(1.0)
        ),
        ""
    );
    assert_eq!(
        handle(
            "dispatch",
            &agent(&root, "settlement-review", "x", "v"),
            Some(1.0)
        ),
        ""
    );
    let phases = root.join("specs/open/features/999-x/phases");
    std::fs::create_dir_all(&phases).unwrap();
    for v in 1..=2 {
        std::fs::write(phases.join(format!("field.verdict-{v}.txt")), "x").unwrap();
    }
    let budget = "Read /tmp/l7r-check/work-budget-budget-field/MANIFEST.md";
    assert!(handle(
        "dispatch",
        &agent(&root, "work-budget", budget, "w"),
        Some(1.0)
    )
    .contains("passes its cap"));
    assert_eq!(
        handle(
            "dispatch",
            &agent(
                &root,
                "work-budget",
                &format!("{budget} ARBITER_OK=\"the arbiter ruled it\""),
                "w"
            ),
            Some(1.0)
        ),
        ""
    );
    let plan_bundle = root.join("plan-900-a-T01");
    std::fs::create_dir_all(&plan_bundle).unwrap();
    let prompt = format!("Review {}/MANIFEST.md", plan_bundle.display());
    assert_eq!(
        handle(
            "dispatch",
            &agent(&root, "spec-fidelity", &prompt, "h"),
            Some(1000.0)
        ),
        ""
    );
    assert_eq!(holds(&root)["plan_holds"]["h"]["state"], json!("pending"));
    assert_eq!(
        handle(
            "dispatch",
            &agent(&root, "spec-fidelity", "no bundle", ""),
            Some(1000.0)
        ),
        ""
    );
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        "# p\n\n## T01 x\n\nbody long enough to hold\n",
    )
    .unwrap();
    let launched = json!({"cwd": root, "tool_name": "Agent", "tool_use_id": "h", "transcript_path": "/s/one.jsonl", "tool_input": {}, "tool_response": {"status": "async_launched", "agentId": "agh"}});
    assert_eq!(handle("launched", &launched, Some(1000.0)), "");
    let mut s = holds(&root);
    assert_eq!(
        s["plan_holds"]["h"]["meta"],
        json!("/s/one/subagents/agent-agh.meta.json")
    );
    s["plan_holds"]["h"]["t"] = json!(1000.0);
    save(&root.join(".git/plan-holds.json"), &s).unwrap();
    let edit = json!({"cwd": root, "tool_name": "Edit", "tool_use_id": "e1", "tool_input": {"file_path": root.join("specs/open/features/900-a/plan.md"), "old_string": "body long", "new_string": "z"}});
    let held = handle("edit", &edit, Some(1000.0));
    assert!(held.contains("plan review"));
    assert!(holds(&root)["plan_snaps"]
        .as_object()
        .is_some_and(|m| m.keys().any(|k| k.starts_with("tree:"))));
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        "# p\n\n## T01 x\n\nchanged\n",
    )
    .unwrap();
    let after = json!({"cwd": root, "tool_name": "Edit", "tool_use_id": "e1", "tool_input": {}});
    let msg = handle("after", &after, Some(1000.0));
    assert!(msg.contains("written back"));
    assert!(std::fs::read_to_string(root.join(".git/tool-usage.jsonl"))
        .unwrap()
        .contains("planhold-restore"));
    let edit2 = json!({"cwd": root, "tool_name": "Bash", "tool_use_id": "e2", "tool_input": {"command": "ls"}});
    assert_eq!(handle("edit", &edit2, Some(1000.0)), "");
    let empty_after = handle(
        "after",
        &json!({"cwd": root, "tool_name": "Bash", "tool_use_id": "e2"}),
        Some(1000.0),
    );
    assert_eq!(empty_after, "");
}

#[test]
fn the_gate_held_and_apply_edits_are_refused_for_a_bash_call() {
    let (root, _) = setup("bash");
    std::fs::write(
        root.join(".git/arbiter-owed.json"),
        json!({"red-gate@t": {"kind": "red-gate", "feature": "999-x"}}).to_string(),
    )
    .unwrap();
    let bash =
        |cmd: &str| json!({"cwd": root, "tool_name": "Bash", "tool_input": {"command": cmd}});
    assert!(handle("edit", &bash("make done"), Some(1.0)).contains("red-gate@t"));
    assert_eq!(
        handle(
            "edit",
            &bash("ARBITER_OK=\"the arbiter ruled it\" make done"),
            Some(1.0)
        ),
        ""
    );
    assert_eq!(handle("edit", &bash("make quick"), Some(1.0)), "");
    assert_eq!(
        handle(
            "edit",
            &bash("FREEZE_OK=\"a hand fix\" make quick"),
            Some(1.0)
        ),
        ""
    );
    assert_eq!(
        handle(
            "edit",
            &json!({"cwd": "/", "tool_name": "Bash", "tool_input": {"command": "make done"}}),
            Some(1.0)
        ),
        ""
    );
}

#[test]
fn a_cascade_and_a_reversal_owe_the_arbiter() {
    let (root, manifest) = setup("cascade");
    std::fs::create_dir_all(root.join("research/questions")).unwrap();
    let page = root.join("research/questions/0105-x.html");
    let prompt = format!("Read {}", manifest.display());
    for (i, body) in [
        "<p>the first block about a bath and its water</p>",
        "<p>another block entirely different words appear here now</p>",
        "<p>the first block about a bath and its water</p>",
    ]
    .iter()
    .enumerate()
    {
        std::fs::write(&page, body).unwrap();
        let said = handle(
            "dispatch",
            &agent(&root, "quote-check", &prompt, &format!("v{i}")),
            Some(1000.0),
        );
        assert_eq!(said.contains("reversal:q:0105@3"), i == 2);
    }
    let owed: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join(".git/arbiter-owed.json")).unwrap(),
    )
    .unwrap();
    assert!(owed
        .as_object()
        .unwrap()
        .keys()
        .any(|k| k.starts_with("reversal:q:0105@")));
    std::fs::remove_file(root.join(".git/arbiter-owed.json")).unwrap();
    // each counted dispatch's text is in the page's own file, not in the state
    let texts = root.join(".git/check-versions");
    assert_eq!(
        load(&texts.join("q%3a;0105.json"))
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(state(&root).get("versions").is_none());
    std::fs::remove_dir_all(&texts).unwrap();
    let many: serde_json::Map<String, Value> = (0..20)
        .map(|i| (format!("k{i}"), json!({"t": 2000.0, "check": "c"})))
        .collect();
    save(
        &root.join(".git/checks-open.json"),
        &json!({"feature": "999-x", "dispatches": many}),
    )
    .unwrap();
    assert_eq!(
        handle(
            "dispatch",
            &agent(&root, "quote-check", &prompt, "c9"),
            Some(2000.0)
        ),
        ""
    );
    assert!(std::fs::read_to_string(root.join(".git/arbiter-owed.json"))
        .unwrap()
        .contains("cascade@1"));
}

#[test]
fn a_popup_batch_refuses_one_agent_on_one_popup() {
    let root = clone_at("batch");
    let unit = "unit: modal-form:sheet/bath fp\n";
    assert_eq!(batch_refusal(None, "modal-form", unit, 1.0), None);
    assert_eq!(batch_refusal(Some(&root), "quote-check", unit, 1.0), None);
    assert_eq!(
        batch_refusal(Some(&root), "modal-form", "no unit", 1.0),
        None
    );
    assert_eq!(batch_refusal(Some(&root), "modal-form", unit, 1.0), None);
    let write = |utc: f64, kinds: &[&str]| {
        std::fs::write(
            root.join(".git/modal-batches.json"),
            json!({"utc": utc, "batches": {"modal-form": kinds}}).to_string(),
        )
        .unwrap();
    };
    write(1.0, &["sheet/bath", "sheet/well"]);
    let msg = batch_refusal(Some(&root), "modal-form", unit, 100.0).unwrap();
    assert!(msg.ends_with(", batched") && msg.contains("KIND=\"sheet/bath sheet/well\""));
    assert_eq!(
        batch_refusal(Some(&root), "modal-form", unit, 100_000.0),
        None
    );
    write(1.0, &["sheet/bath"]);
    assert_eq!(batch_refusal(Some(&root), "modal-form", unit, 100.0), None);
    write(1.0, &["sheet/other", "sheet/x"]);
    assert_eq!(batch_refusal(Some(&root), "modal-form", unit, 100.0), None);
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.silent_check_closed.
// Asserts GUARD_ESCAPE_STATES_REASON.reason_floor.
#[test]
fn check_closed_needs_a_reason_and_saves_what_it_closed() {
    let (root, _) = setup("close");
    assert_eq!(close(&root, "s", "x", 1.0, "").0, 2);
    let (code, out, _) = close(&root, "s", "nothing to close here", 1.0, "");
    assert_eq!(code, 0);
    assert!(out.contains("0 silent dispatch(es) on s"));
    let path = root.join(".git/checks-open.json");
    save(&path, &json!({"dispatches": {"a": {"check": "c", "subjects": ["s"], "state": "running", "t": 1000.0, "aid": "ag"}}})).unwrap();
    let (_, out, _) = close(&root, "s", "the session stopped it", 1000.0, "ag");
    assert!(out.contains("1 silent dispatch(es)") && !out.contains("still running"));
    assert_eq!(
        load(&path)["dispatches"]["a"]["closed"],
        json!("the session stopped it")
    );
    save(&path, &json!({"dispatches": {"a": {"check": "c", "subjects": ["s"], "state": "running", "t": 1000.0}}})).unwrap();
    let (_, out, _) = close(&root, "s", "the session stopped it", 1000.0, "");
    assert!(out.contains("; 1 still running and not silent: wait for them"));
    let (code, ..) = close(
        Path::new("/nonexistent-l7r"),
        "s",
        "nothing here to close",
        1.0,
        "",
    );
    assert_eq!(code, 0);
}

// A close is in the guard log with its reason, where a later audit reads it (`make guard-log GUARD=checks`); a refused one is not.
// Asserts CHECKS_DECIDE_THEN_FREEZE.silent_check_closed.
#[test]
fn a_close_is_logged_with_its_reason() {
    let (root, _) = setup("close-logged");
    let log = root.join("guard-log");
    l7r_text::env::set("GUARD_LOG_DIR", log.as_os_str());
    let refused = close(&root, "s", "x", 1.0, "").0;
    let _ = close(&root, "s", "its agent went silent", 1.0, "");
    l7r_text::env::unset("GUARD_LOG_DIR");
    assert_eq!(refused, 2);
    let entries: Vec<_> = std::fs::read_dir(&log).unwrap().flatten().collect();
    assert_eq!(entries.len(), 1);
    let entry = load(&entries[0].path());
    let said = ["guard", "event", "rule", "detail"].map(|k| entry[k].as_str().unwrap().to_owned());
    assert_eq!(
        said,
        ["checks", "escaped", "check-closed", "its agent went silent"]
    );
}

// A plan review's dispatch records the tree its call ran in, a directory inside it read as the tree's root: the one tree its hold's
// write-back runs in.
// Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
#[test]
fn a_dispatch_records_the_tree_its_hold_is_taken_in() {
    let (root, _) = setup("dispatch-root");
    let bundle = root.join("plan-900-a-T01");
    std::fs::create_dir_all(&bundle).unwrap();
    let prompt = format!("Read {}/MANIFEST.md", bundle.display());
    let said = handle(
        "dispatch",
        &agent(&root.join("specs"), "spec-fidelity", &prompt, "d"),
        Some(1.0),
    );
    let recorded = holds(&root)["plan_holds"]["d"]["root"].clone();
    let rooted = said.is_empty() && recorded == json!(root.to_string_lossy());
    assert!(rooted, "{said} {recorded}");
}

// The footnote hold's trip outlives the refusal that made it: a refused dispatch saves the trigger, so the next dispatch names the same
// trigger, and once that trigger is ruled the dispatch goes through.
#[test]
fn a_refused_dispatch_keeps_the_footnote_holds_trip() {
    let (root, manifest) = setup("fixloop-kept");
    std::fs::write(&manifest, "unit: quote-check:0105#bath newfp\n").unwrap();
    let path = root.join(".git/checks-open.json");
    let flagged = json!({"feature": "999-x", "rounds": {}, "flags": {"0105#bath": {"n": 2, "fp": "old", "lines": ["L1", "L2"]}}});
    save(&path, &flagged).unwrap();
    let ask = |tid: &str| {
        handle(
            "dispatch",
            &agent(
                &root,
                "quote-check",
                &format!("Read {}", manifest.display()),
                tid,
            ),
            Some(1.0),
        )
    };
    let first = ask("q1");
    assert!(first.contains("round:quote-check|q:0105@3"), "{first}");
    assert_eq!(
        state(&root)["flag_trips"]["0105#bath"],
        json!("round:quote-check|q:0105@3")
    );
    let second = ask("q2");
    assert!(second.contains("round:quote-check|q:0105@3"));
    assert!(!second.contains("@4"));
    std::fs::write(
        root.join("specs/open/features/999-x/arbiter.jsonl"),
        "{\"trigger\": \"round:quote-check|q:0105@3\", \"ruling\": \"continue\"}\n",
    )
    .unwrap();
    assert_eq!(ask("q3"), "");
    assert!(state(&root)["flag_trips"].get("0105#bath").is_none());
}

// One record-format round on 0097 through the hook's three events, its reply `reply`.
fn record_round(root: &Path, prompt: &str, tid: &str, at: f64) -> String {
    let said = handle(
        "dispatch",
        &agent(root, "record-format", prompt, tid),
        Some(at),
    );
    if said.is_empty() {
        let aid = format!("ag-{tid}");
        let launched = json!({"cwd": root, "tool_name": "Agent", "tool_use_id": tid, "tool_input": {}, "tool_response": {"status": "async_launched", "agentId": aid}});
        assert_eq!(handle("launched", &launched, Some(at)), "");
        let done = json!({"cwd": root, "agent_id": aid, "agent_type": "record-format", "last_assistant_message": "record-format: 0097 - 1 finding"});
        assert_eq!(handle("returned", &done, Some(at)), "");
    }
    said
}

#[test]
fn a_record_round_follows_its_unit_across_features() {
    // record-format is dispatched on 0097 under one feature after another: a change of active feature must not wipe the count, or no third
    // round is ever held
    let (root, _) = setup("unit-follows");
    std::fs::create_dir_all(root.join("research/questions")).unwrap();
    std::fs::write(
        root.join("research/questions/0097-staff-rowhouses.html"),
        "<p>Rowhouses ran about 80 to 300 ft long.</p>",
    )
    .unwrap();
    let manifest = root.join("rf/MANIFEST.md");
    std::fs::create_dir_all(manifest.parent().unwrap()).unwrap();
    std::fs::write(&manifest, "unit: record-format:0097 fp\n").unwrap();
    let prompt = format!("Run your check on the bundle {}", manifest.display());
    assert_eq!(record_round(&root, &prompt, "r1", 1000.0), "");
    assert_eq!(record_round(&root, &prompt, "r2", 1001.0), "");
    std::fs::create_dir_all(root.join("specs/open/features/998-y")).unwrap();
    std::fs::write(
        root.join(".tooling/feature.json"),
        r#"{"feature_directory": "specs/open/features/998-y"}"#,
    )
    .unwrap();
    let third = record_round(&root, &prompt, "r3", 1002.0);
    // the third round is held under the next feature
    assert!(third.contains("round 3 of `record-format` on q:0097 passes its cap of 2"));
    let s = state(&root);
    assert_eq!(s["rounds"]["record-format|q:0097"], json!(2));
    assert_eq!(s["round_home"]["record-format|q:0097"], json!("999-x"));
    let owed = load(&root.join(".git/arbiter-owed.json"));
    // filed under the feature its count began in, where its ruling is read
    assert_eq!(
        owed["round:record-format|q:0097@3"]["feature"],
        json!("999-x")
    );
    // the refusal's `make arbiter-bundle BATCH=1 TRIGGERS=<it>` bundles it whatever feature is active
    let named = ["round:record-format|q:0097@3".to_owned()];
    assert_eq!(crate::checks::arbiter::batch_triggers(&root, &named), named);
    std::fs::write(
        root.join("specs/open/features/999-x/arbiter.jsonl"),
        "{\"trigger\": \"round:record-format|q:0097@3\", \"ruling\": \"continue\"}\n",
    )
    .unwrap();
    let path = root.join(".git/arbiter-owed.json");
    save(&path, &json!({})).unwrap();
    // the continue ruled in its home feature lifts the hold under the next
    assert_eq!(record_round(&root, &prompt, "r4", 1003.0), "");
}

fn git(at: &Path, args: &[&str]) {
    let said = l7r_os::tool::ask(at, "git", args, "");
    assert!(said.ok(), "{args:?}: {}", said.err);
}

// Commit everything in `at` as `msg`.
fn commit(at: &Path, msg: &str) {
    git(at, &["add", "-A"]);
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    git(at, &[&who[..], &["commit", "-q", "-m", msg]].concat());
}

// `origin/main` moved to the clone's HEAD, its reflog given the line git writes: `why` is `update by push` for a push of this clone's, and
// opens with `fetch` for what another session landed (`e2e` holds both to the real git).
fn moved(root: &Path, why: &str) {
    let at = |rev: &str| crate::checks::git_stdout(root, &["rev-parse", rev]);
    let (was, now) = (at("origin/main"), at("HEAD"));
    let was = if was.is_empty() { "0".repeat(40) } else { was };
    git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let log = root.join(".git/logs/refs/remotes/origin/main");
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let mut lines = std::fs::read_to_string(&log).unwrap_or_default();
    lines += &format!("{was} {now} t <t@t> 1700000000 +0000\t{why}\n");
    std::fs::write(log, lines).unwrap();
}

// `file` committed with `body`, and `origin/main` moved to it ([`moved`]).
fn lands(root: &Path, file: &str, body: &str, why: &str) {
    let path = root.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
    commit(root, file);
    moved(root, why);
}

// Another session's landing, which this clone fetched and merged.
fn they_land(root: &Path, file: &str, body: &str) {
    lands(root, file, body, "fetch -q origin: fast-forward");
}

fn we_land(root: &Path, file: &str, body: &str) {
    lands(root, file, body, "update by push");
}

// A clone whose 0097 page is on `origin/main`.
fn with_page(tag: &str) -> l7r_os::tempdir::Held<std::path::PathBuf> {
    let (root, _) = setup(tag);
    let page = "<p>Rowhouses ran about 80 to 300 ft long.</p>";
    we_land(&root, "research/questions/0097-staff-rowhouses.html", page);
    root
}

// A record round dispatched, returned and answered (`make record-answer`).
fn answered_round(root: &Path, prompt: &str, tid: &str, at: f64) -> String {
    let said = record_round(root, prompt, tid, at);
    crate::checks::rounds::record_answer(root, "record-format", &["record-format:0097".to_owned()]);
    said
}

fn whole_page_prompt(root: &Path) -> String {
    let manifest = root.join("rf/MANIFEST.md");
    std::fs::create_dir_all(manifest.parent().unwrap()).unwrap();
    std::fs::write(&manifest, "unit: record-format:0097 fp\n").unwrap();
    format!("Run your check on the bundle {}", manifest.display())
}

#[test]
fn a_later_batch_whose_moves_left_the_page_alone_keeps_the_count() {
    // rounds 1 and 2, then moves of `origin/main`: the round's own edits of 0097 landed by this clone's push, more of its pushes and
    // another session's work on another file; none of them starts a fresh count
    let root = with_page("unrelated-moves");
    let prompt = whole_page_prompt(&root);
    assert_eq!(answered_round(&root, &prompt, "r1", 1000.0), "");
    assert_eq!(answered_round(&root, &prompt, "r2", 1001.0), "");
    let page = "research/questions/0097-staff-rowhouses.html";
    we_land(
        &root,
        page,
        "<p>Rowhouses ran about 80 to 300 ft long, past 145 ft at Matsusaka.</p>",
    );
    for n in 0..8 {
        we_land(&root, &format!("specs/open/features/999-x/n{n}.md"), "x\n");
    }
    they_land(&root, "specs/open/features/453-z/spec.md", "theirs\n");
    let third = answered_round(&root, &prompt, "r3", 1002.0);
    // the round's own edits landing, and moves elsewhere, are no new cause: round 3 is held
    assert!(third.contains("round 3 of `record-format` on q:0097 passes its cap of 2"));
}

#[test]
fn a_later_batch_whose_page_another_session_moved_starts_a_fresh_count() {
    // a subject that another session truly changed upstream owes a check its next rounds afresh
    let root = with_page("page-moved");
    let prompt = whole_page_prompt(&root);
    assert_eq!(answered_round(&root, &prompt, "r1", 1000.0), "");
    assert_eq!(answered_round(&root, &prompt, "r2", 1001.0), "");
    we_land(&root, "specs/open/features/999-x/n.md", "x\n");
    they_land(
        &root,
        "research/questions/0097-staff-rowhouses.notes.html",
        "<p>A note another session wrote.</p>",
    );
    assert_eq!(answered_round(&root, &prompt, "r3", 1002.0), "");
    let s = state(&root);
    assert_eq!(s["rebased"]["record-format|q:0097"]["cause"], json!(true));
    assert_eq!(s["rebased"]["record-format|q:0097"]["n"], json!(2));
    // its fresh count has its own cap
    assert_eq!(answered_round(&root, &prompt, "r4", 1003.0), "");
    assert!(answered_round(&root, &prompt, "r5", 1004.0)
        .contains("round 5 of `record-format` on q:0097 passes its cap of 4"));
}

// A Bash call is placed in the tree its command lands in, as the walk reads its `cd`s and `-C`s, so a builder's `cd <worktree> && sed -i
// ... plan.md`, run with the session's clone as its cwd, is judged and written back in the worktree; a call that moves nowhere, and any
// other tool's, stays in its cwd's tree.
#[test]
fn a_bash_call_is_placed_where_its_command_lands() {
    let clone = clone_at("lands-clone");
    let tree = clone_at("lands-tree");
    let (c, t) = (clone.display(), tree.display());
    let bash = |cmd: String| json!({"cwd": c.to_string(), "tool_name": "Bash", "tool_input": {"command": cmd}});
    for cmd in [
        format!("cd {t} && sed -i s/a/b/ specs/open/features/900-a/plan.md"),
        format!("cd {t} && make task-add F=900 TITLE=x"),
        format!("git -C {t} add -A"),
        format!("make -C {t} decide"),
    ] {
        let (got, want) = (
            super::call_root(&bash(cmd.clone())),
            Some(tree.to_path_buf()),
        );
        assert_eq!(got, want, "{cmd}");
    }
    for cmd in [
        "sed -i s/a/b/ specs/open/features/900-a/plan.md".to_owned(),
        "ls /x".to_owned(),
        // a command that lands in no tree stays in its cwd's
        "cd /proc && ls".to_owned(),
    ] {
        let (got, want) = (
            super::call_root(&bash(cmd.clone())),
            Some(clone.to_path_buf()),
        );
        assert_eq!(got, want, "{cmd}");
    }
    let edit = json!({"cwd": c.to_string(), "tool_name": "Edit", "tool_input": {"command": format!("cd {t}")}});
    assert_eq!(super::call_root(&edit), Some(clone.to_path_buf()));
}

#[test]
fn a_count_below_the_cascade_minimum_runs_no_work_tree_diff() {
    // the dispatches since the last ruling are held against CASCADE_MIN before the changed lines are counted, since the count is a
    // work-tree `git diff --numstat`: 9 dispatches count nothing
    let (root, _) = setup("cascade-cheap");
    let path = root.join(".git/checks-open.json");
    let before = crate::checks::rounds::counted();
    super::cascade_check(&|_| vec![10.0; 9], &root, 20.0);
    assert_eq!(crate::checks::rounds::counted() - before, 0);
    assert!(!root.join(".git/arbiter-owed.json").exists());
    // at the minimum the lines are counted, and 10 dispatches over none trip with their detail
    super::cascade_check(&|_| vec![10.0; 10], &root, 20.0);
    assert_eq!(crate::checks::rounds::counted() - before, 1);
    let owed = std::fs::read_to_string(root.join(".git/arbiter-owed.json")).unwrap();
    assert!(owed.contains("cascade@1"));
    assert!(owed.contains("10 check dispatches over 0 changed lines"));
    // would catch an ended check no longer counted once its record has left the state: 9 stand there and 1 in the log
    std::fs::remove_file(root.join(".git/arbiter-owed.json")).unwrap();
    let rows: serde_json::Map<String, Value> = (0..9)
        .map(|i| (format!("d{i}"), json!({"t": 10.0})))
        .collect();
    let state = json!({ "dispatches": rows });
    save(&path, &state).unwrap();
    std::fs::write(
        root.join(".git/checks-ended.jsonl"),
        "{\"tid\": \"gone\", \"row\": {\"t\": 10.0}}\n",
    )
    .unwrap();
    let late = 21.0 + crate::checks::store::UNHEARD_S;
    super::cascade_check(
        &|since| super::times(&state, &path, since, late),
        &root,
        late,
    );
    let counted = std::fs::read_to_string(root.join(".git/arbiter-owed.json")).unwrap();
    assert!(counted.contains("10 check dispatches over 0 changed lines"));
    // a window inside the times the state keeps is counted from the state alone
    let kept = json!({"dispatches": {"d": {"t": 12.0}}, "ended_at": [11]});
    assert_eq!(super::times(&kept, &path, 10.0, 20.0), [12.0, 11.0]);
}

// A dispatch's cascade question is asked with the state's lock let go, and a tree's count is kept while it settles the question, so a wave
// over a tree far from `origin/main` runs its work-tree diff once, not at every dispatch.
#[test]
fn a_wave_s_cascade_question_runs_one_diff_and_none_under_the_state_s_lock() {
    let (root, _) = setup("cascade-kept");
    let counted = crate::checks::rounds::counted;
    let git = |args: &[&str]| crate::checks::git_stdout(&root, args);
    git(&["config", "user.name", "t"]);
    git(&["config", "user.email", "t@t"]);
    git(&["commit", "-q", "--allow-empty", "-m", "x"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::write(root.join("a.txt"), "1\n".repeat(40)).unwrap();
    git(&["add", "a.txt"]);
    let later = 4_000_000_000.0;
    let rows: serde_json::Map<String, Value> = (0..12)
        .map(|i| (format!("d{i}"), json!({"t": later})))
        .collect();
    save(
        &root.join(".git/checks-open.json"),
        &json!({ "dispatches": rows }),
    )
    .unwrap();
    let before = counted();
    let dispatch = |tid: &str, prompt: &str| {
        let ask = agent(&root, "impl-drift", prompt, tid);
        assert_eq!(handle("dispatch", &ask, Some(later)), "");
        counted() - before
    };
    assert_eq!(dispatch("a", "x"), 1);
    assert_eq!(dispatch("b", "x"), 1, "the kept 40 lines settle 14");
    // 21 dispatches are past half of the 40: counted again, and no trip
    super::cascade_check(&|_| vec![later; 21], &root, later);
    assert_eq!(counted() - before, 2);
    // another call counting this tree now: this one asks nothing
    let lock = root.join(".git/cascade-lines.lock");
    let held = l7r_os::tool::flock_within(&lock, 10.0).unwrap().unwrap();
    super::cascade_check(&|_| vec![later; 50], &root, later);
    assert_eq!(counted() - before, 2);
    assert!(!root.join(".git/arbiter-owed.json").exists());
    l7r_os::tool::flock_released(&held);
    super::cascade_check(&|_| vec![later; 50], &root, later);
    let owed = std::fs::read_to_string(root.join(".git/arbiter-owed.json")).unwrap();
    assert!(owed.contains("50 check dispatches over 40 changed lines"));
}

// The round arbiter's dispatch reads the rulings of its trigger's own feature, not the active one's, or a trigger ruled in another feature
// would be dispatched again. An already-ruled trigger's owed row is cleared with the refusal, so a row written owed again from a tree that
// lacked the ruling never outlives it.
#[test]
fn an_arbiter_dispatch_on_another_feature_s_ruled_trigger_is_refused_and_its_owed_row_cleared() {
    let (root, _) = setup("t321-ruled");
    let trigger = "round:spec-fidelity|plan:998-y#T06@4";
    std::fs::create_dir_all(root.join("specs/open/features/998-y")).unwrap();
    std::fs::write(
        root.join("specs/open/features/998-y/arbiter.jsonl"),
        format!("{}\n", json!({"trigger": trigger, "ruling": "accept"})),
    )
    .unwrap();
    save(
        &root.join(".git/arbiter-owed.json"),
        &json!({ trigger: {"kind": "round", "feature": "998-y", "t": 1} }),
    )
    .unwrap();
    let bundle = root.join("arb-MANIFEST.md");
    std::fs::write(&bundle, format!("trigger: {trigger}\n")).unwrap();
    let said = handle(
        "dispatch",
        &agent(
            &root,
            "round-arbiter",
            &format!("Read {}", bundle.display()),
            "r",
        ),
        Some(1.0),
    );
    assert!(said.contains("already ruled"), "{said}");
    assert_eq!(load(&root.join(".git/arbiter-owed.json")), json!({}));
}

// The reflog lines the real git writes of `origin/main`, which a fresh count is read from: a push and a fetch between real clones, since
// only git says how it words them.
mod e2e {
    use std::path::Path;

    use l7r_os::tool::ask;

    const WHO: [&str; 4] = ["-c", "user.name=t", "-c", "user.email=t@t"];

    fn git(at: &Path, args: &[&str]) -> String {
        let said = ask(at, "git", &[&WHO[..], args].concat(), "");
        assert!(said.ok(), "{args:?}: {}", said.err);
        said.out
    }

    // Each move of `origin/main` in `root`'s reflog: the commit it left, the one it came to, and why.
    fn moves(root: &Path) -> Vec<[String; 3]> {
        let log = std::fs::read_to_string(root.join(".git/logs/refs/remotes/origin/main")).unwrap();
        let lines = log.lines().map(|l| {
            let (head, why) = l.split_once('\t').unwrap();
            let mut ids = head.split(' ').map(str::to_owned);
            [ids.next().unwrap(), ids.next().unwrap(), why.to_owned()]
        });
        lines.collect()
    }

    #[test]
    fn a_push_and_a_fetch_are_told_as_the_tests_in_memory_tell_them() {
        let held = l7r_os::testkit::dir("reflog");
        let [up, ours, theirs] = ["up", "ours", "theirs"].map(|d| held.path().join(d));
        for at in [&up, &ours, &theirs] {
            std::fs::create_dir_all(at).unwrap();
        }
        git(&up, &["init", "-q", "--bare", "-b", "main"]);
        let origin = up.to_string_lossy();
        git(&ours, &["init", "-q", "-b", "main"]);
        git(&ours, &["remote", "add", "origin", &origin]);
        git(&ours, &["commit", "-q", "--allow-empty", "-m", "ours"]);
        git(&ours, &["push", "-q", "origin", "HEAD:main"]);
        git(&theirs, &["clone", "-q", &origin, "."]);
        git(&theirs, &["commit", "-q", "--allow-empty", "-m", "theirs"]);
        git(&theirs, &["push", "-q", "origin", "HEAD:main"]);
        git(&ours, &["fetch", "-q", "origin"]);
        let real = moves(&ours);
        let [first, second] = ["HEAD", "origin/main"].map(|r| git(&ours, &["rev-parse", r]));
        let want = [
            ["0".repeat(40), first.clone(), "update by push".to_owned()],
            [first, second, "fetch -q origin: fast-forward".to_owned()],
        ];
        assert_eq!(real, want);
        let root = super::setup("reflog-held").0;
        super::we_land(&root, "a.md", "a\n");
        super::they_land(&root, "b.md", "b\n");
        let why =
            |moves: Vec<[String; 3]>| moves.into_iter().map(|[_, _, why]| why).collect::<Vec<_>>();
        assert_eq!(why(moves(&root)), why(real));
    }
}

// A call that names no `cwd` is in the process's directory where the guard runs, a builder's own guard built as the tests are among
// them; in a test it is in the thread's own `PWD`, or nowhere.
#[test]
fn a_call_with_no_cwd_is_where_the_program_runs_and_nowhere_in_a_test() {
    let call = json!({"tool_name": "Bash"});
    let here = std::env::current_dir().unwrap();
    assert_eq!(super::cwd_of(&call), "/nonexistent-l7r-test-cwd");
    assert_eq!(
        l7r_text::env::as_program(|| super::cwd_of(&call)),
        here.to_string_lossy()
    );
}
