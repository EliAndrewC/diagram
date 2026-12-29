use serde_json::json;

use super::GUARD;
use karo_hooks::protocol::{Answer, Event, Guard};
use karo_os::session::Session;
use karo_os::testkit::memory_clone_at;

fn run(name: &str, input: &serde_json::Value) -> Vec<Answer> {
    (GUARD.decide)(
        &Event {
            name: name.to_owned(),
            input: input.clone(),
        },
        &Session::from_input(input),
    )
}

#[test]
fn each_event_keeps_its_book() {
    let root = memory_clone_at("hook");
    let path = root.join(".git/checks-open.json");
    std::fs::write(root.join("MANIFEST.md"), "unit: quote-check:0105 f\n").unwrap();
    assert!(run("PostToolUse", &json!({"cwd": root, "tool_name": "Agent", "tool_use_id": "t", "tool_response": {"status": "async_launched", "agentId": "a"}})).is_empty());
    std::fs::write(&path, json!({"feature": "999-x", "dispatches": {"t": {"check": "quote-check", "subjects": [], "state": "pending", "t": 1.0}}}).to_string()).unwrap();
    assert!(run("PostToolUse", &json!({"cwd": root, "tool_name": "Agent", "tool_use_id": "t", "tool_response": {"status": "async_launched", "agentId": "a"}})).is_empty());
    assert!(std::fs::read_to_string(&path)
        .unwrap()
        .contains("\"aid\":\"a\""));
    assert!(run(
        "SubagentStop",
        &json!({"cwd": root, "agent_id": "a", "last_assistant_message": "x"})
    )
    .is_empty());
    assert!(run(
        "PostToolUse",
        &json!({"cwd": root, "tool_name": "Bash", "tool_use_id": "b", "tool_input": {}})
    )
    .is_empty());
    // no cwd: a test build reads the tree its test names, none here
    assert!(run("PostToolUse", &json!({"tool_name": "Bash"})).is_empty());
}

// A call with no cwd reads the tree its test names and no other. The `.git` file of the tree the tests run in leads to the live check
// state: a no-cwd call that read it could find a real review's hold there and write its text back, failing whatever run the tests are part
// of. The tree named, the call is written back there; none named, the call reads no state, and the scratch state stands as it was.
#[test]
fn a_call_with_no_cwd_reads_only_the_tree_its_test_names() {
    let root = memory_clone_at("no-cwd");
    let state_file = root.join(".git/plan-holds.json");
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    let planted = json!({"plan_holds": {"h": {"feature": "900-a", "task": "T01", "t": 1.0, "state": "running", "aid": "ag"}}, "plan_snaps": {"": {"h": ["## T01 x\n\nbefore\n"]}}}).to_string();
    let bare = json!({"tool_name": "Bash"});
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        "# p\n\n## T01 x\n\nnow\n",
    )
    .unwrap();
    std::fs::write(&state_file, &planted).unwrap();
    let unnamed = run("PostToolUse", &bare);
    let untouched = std::fs::read_to_string(&state_file).unwrap();
    karo_text::env::set("PWD", root.as_os_str());
    let log = root.join("guard-log");
    karo_text::env::set("GUARD_LOG_DIR", log.as_os_str());
    let named = run("PostToolUse", &bare);
    karo_text::env::unset("GUARD_LOG_DIR");
    karo_text::env::unset("PWD");
    let plan = std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md")).unwrap();
    assert!(unnamed.is_empty() && untouched == planted, "{untouched}");
    let refused = matches!(&named[..], [Answer::Refuse(t)] if t.contains("written back"));
    assert!(refused, "{named:?}");
    assert!(plan.contains("before"), "{plan}");
    // the refusal is in the guard log, so that the census counts it beside the escapes
    let entries: Vec<_> = std::fs::read_dir(&log).unwrap().flatten().collect();
    assert_eq!(entries.len(), 1);
    let entry = std::fs::read_to_string(entries[0].path()).unwrap();
    let entry: serde_json::Value = serde_json::from_str(&entry).unwrap();
    let said = ["guard", "event", "rule"].map(|k| entry[k].as_str().unwrap().to_owned());
    assert_eq!(said, ["checks", "blocked", "held-text-restored"]);
}

// A state that is not UTF-8 holds no snapshot: a stream that skipped the check would let `handle` run on it, and its empty reading
// would be written over the file's bytes.
#[test]
fn a_state_that_is_not_utf8_is_left_as_it_is() {
    let root = memory_clone_at("not-utf8");
    let path = root.join(".git/plan-holds.json");
    let mut planted = b"{\"feature\": \"\xff\", ".to_vec();
    planted.extend_from_slice(br#""plan_holds": {"h": {"feature": "900-a", "task": "T01", "t": 1.0, "state": "running", "aid": "ag"}}, "plan_snaps": {"e": {"h": ["x"]}}}"#);
    std::fs::write(&path, &planted).unwrap();
    let got = run(
        "PostToolUse",
        &json!({"cwd": root, "tool_name": "Bash", "tool_use_id": "e", "tool_input": {}}),
    );
    assert!(got.is_empty() && std::fs::read(&path).unwrap() == planted);
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_write_back_is_refused_on_the_post_call() {
    let root = memory_clone_at("after");
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        "# p\n\n## T01 x\n\nnow\n",
    )
    .unwrap();
    std::fs::write(
        root.join(".git/plan-holds.json"),
        json!({"plan_holds": {"h": {"feature": "900-a", "task": "T01", "t": 1.0, "state": "running", "aid": "ag"}}, "plan_snaps": {"e": {"h": ["## T01 x\n\nbefore\n"]}}}).to_string(),
    )
    .unwrap();
    assert!(run(
        "PostToolUse",
        &json!({"cwd": root, "tool_name": "Write", "tool_use_id": "unrelated"})
    )
    .is_empty());
    let got = run(
        "PostToolUse",
        &json!({"cwd": root, "tool_name": "Edit", "tool_use_id": "e", "tool_input": {}}),
    );
    assert!(matches!(&got[..], [Answer::Refuse(t)] if t.contains("written back")));
    assert!(
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md"))
            .unwrap()
            .contains("before")
    );
}

// Two reviews' sections changed by one call are named in one refusal, a line each: the longest form of the message its reader meets.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn two_held_sections_are_named_in_one_refusal() {
    let root = memory_clone_at("after-two");
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    let plan = root.join("specs/open/features/900-a/plan.md");
    std::fs::write(&plan, "# p\n\n## T01 x\n\nnow\n\n## T02 y\n\nnow\n").unwrap();
    std::fs::write(
        root.join(".git/plan-holds.json"),
        json!({"plan_holds": {"h": {"feature": "900-a", "task": "T01", "t": 1.0, "state": "running", "aid": "ag"}, "i": {"feature": "900-a", "task": "T02", "t": 1.0, "state": "running", "aid": "ah"}}, "plan_snaps": {"e": {"h": ["## T01 x\n\nbefore\n\n"], "i": ["## T02 y\n\nbefore\n"]}}}).to_string(),
    )
    .unwrap();
    let got = run(
        "PostToolUse",
        &json!({"cwd": root, "tool_name": "Bash", "tool_use_id": "e", "tool_input": {"command": "x"}}),
    );
    assert!(
        matches!(&got[..], [Answer::Refuse(t)] if t.contains("T01's section") && t.contains("T02's section"))
    );
    let text = std::fs::read_to_string(&plan).unwrap();
    assert_eq!(text, "# p\n\n## T01 x\n\nbefore\n\n## T02 y\n\nbefore\n");
}

// A call that changes held text and then fails is written back too: a Bash command that exits non-zero fires `PostToolUseFailure`, not
// `PostToolUse`, so the hook's own event filter is what this drives. A failed Agent or `TaskStop` call launched and stopped nothing: its
// hold keeps its state.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_failed_call_is_written_back_and_a_failed_launch_keeps_its_hold() {
    let root = memory_clone_at("failure");
    let state_file = root.join(".git/plan-holds.json");
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    std::fs::write(
        root.join("specs/open/features/900-a/plan.md"),
        "# p\n\n## T01 x\n\nnow\n",
    )
    .unwrap();
    std::fs::write(
        &state_file,
        json!({"plan_holds": {"h": {"feature": "900-a", "task": "T01", "t": 1.0, "state": "pending"}, "r": {"feature": "900-a", "task": "T01", "t": 1.0, "state": "running", "aid": "ag"}}, "plan_snaps": {"e": {"r": ["## T01 x\n\nbefore\n"]}}}).to_string(),
    )
    .unwrap();
    let fail = |tool: &str, extra: serde_json::Value| {
        let mut input = json!({"cwd": root, "tool_name": tool});
        for (k, v) in extra.as_object().unwrap() {
            input[k] = v.clone();
        }
        karo_hooks::protocol::run(
            &mut Event {
                name: "PostToolUseFailure".to_owned(),
                input,
            },
            &[GUARD],
        )
    };
    let reply = fail(
        "Bash",
        json!({"tool_use_id": "e", "tool_input": {"command": "x"}}),
    );
    assert!(reply.code == 2 && reply.stderr.contains("written back"));
    assert!(
        std::fs::read_to_string(root.join("specs/open/features/900-a/plan.md"))
            .unwrap()
            .contains("before")
    );
    assert_eq!(
        fail("Agent", json!({"tool_use_id": "h", "tool_input": {}})).code,
        0
    );
    assert_eq!(
        fail(
            "TaskStop",
            json!({"tool_use_id": "s", "tool_input": {"task_id": "ag"}})
        )
        .code,
        0
    );
    let holds: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&state_file).unwrap()).unwrap();
    assert_eq!(holds["plan_holds"]["h"]["state"], "pending");
    assert_eq!(holds["plan_holds"]["r"]["aid"], "ag");
}

// The hold through both guards: record-edit's `PreToolUse` keeps the held text once, a Bash call's later start and end save nothing,
// and checks-hooks' `PostToolUse` still finds the kept text through its prefilter and writes a change back.
// Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
#[test]
fn a_hold_kept_by_record_edit_is_written_back_by_checks_hooks() {
    use std::os::unix::fs::MetadataExt;
    let root = memory_clone_at("two-guards");
    let state_file = root.join(".git/plan-holds.json");
    let plan = root.join("specs/open/features/900-a/plan.md");
    std::fs::create_dir_all(root.join("specs/open/features/900-a")).unwrap();
    std::fs::write(&plan, "# p\n\n## T01 x\n\nbefore\n").unwrap();
    let now = karo_os::iso::now();
    std::fs::write(
        &state_file,
        json!({"plan_holds": {"h": {"feature": "900-a", "task": "T01", "t": now,
        "state": "running", "aid": "ag", "root": root.to_string_lossy()}}})
        .to_string(),
    )
    .unwrap();
    let call = |tid: &str| json!({"cwd": root, "tool_name": "Bash", "tool_use_id": tid, "tool_input": {"command": "true"}});
    // what record-edit-hooks, a guard of the project's own program, does at a call's start
    let pre = |tid: &str| karo_check_rounds::checks::handle::handle("edit", &call(tid), None);
    assert!(pre("a").is_empty() && run("PostToolUse", &call("a")).is_empty());
    let kept = std::fs::metadata(&state_file).unwrap().ino();
    assert!(pre("b").is_empty());
    std::fs::write(&plan, "# p\n\n## T01 x\n\nCHANGED\n").unwrap();
    let got = run("PostToolUse", &call("b"));
    assert!(matches!(&got[..], [Answer::Refuse(t)] if t.contains("written back")));
    assert!(std::fs::read_to_string(&plan).unwrap().contains("before"));
    assert_eq!(std::fs::metadata(&state_file).unwrap().ino(), kept);
}

// A check that the check state counts, whatever the project.
const CHECK: &str = karo_check_rounds::checks::arbiter::REVIEW_CHECKS[0];

// An Agent call of `sub` in `root`, its bundle the tree's `MANIFEST.md`.
fn sent(root: &std::path::Path, sub: &str) -> Event {
    let prompt = format!("Read {}", root.join("MANIFEST.md").display());
    let input = json!({"cwd": root, "tool_name": "Agent", "tool_use_id": "t1", "tool_input": {"subagent_type": sub, "prompt": prompt}});
    Event {
        name: "PreToolUse".to_owned(),
        input,
    }
}

fn refuses(_: &Event, _: &Session) -> Vec<Answer> {
    vec![Answer::Refuse("not owed".to_owned())]
}

// Would catch a check that a guard before this one refused, as the project's own does over its bundle, counted as a dispatch all the same:
// its row would freeze the page's edits for two minutes and weigh in the cascade, for a check that never ran. One let through has its row,
// marked as passed only once every guard has let the call through.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
#[test]
fn a_dispatch_is_counted_here_and_one_refused_before_is_not() {
    let root = memory_clone_at("dispatch");
    std::fs::write(root.join("MANIFEST.md"), "what the check reads\n").unwrap();
    let path = root.join(".git/checks-open.json");
    let row = || karo_check_rounds::checks::load(&path)["dispatches"]["t1"].clone();
    let before = Guard {
        name: "before",
        events: &["PreToolUse"],
        matcher: "*",
        decide: refuses,
    };
    let go = |guards: &[Guard], sub: &str| karo_hooks::protocol::run(&mut sent(&root, sub), guards);
    let refused = go(&[before, GUARD], CHECK);
    assert_eq!((refused.code, refused.stderr.as_str()), (2, "not owed"));
    assert!(row().is_null(), "{}", row());
    // an agent that is no check, and another tool's call, leave no row
    assert_eq!(go(&[GUARD], "general-purpose").code, 0);
    let bash = json!({"cwd": root, "tool_name": "Bash", "tool_input": {"command": "ls"}});
    assert!(run("PreToolUse", &bash).is_empty());
    assert!(row().is_null(), "{}", row());
    let kept = run("PreToolUse", &sent(&root, CHECK).input);
    assert!(matches!(&kept[..], [Answer::OnPass(_)]), "{kept:?}");
    assert!(row().is_object() && row()["passed"].is_null());
    // the same call put again, as by a project's program of an older build that puts it too, is one row and no refusal
    assert_eq!(go(&[GUARD], CHECK).code, 0);
    assert_eq!(row()["passed"], json!(true));
}

// Would catch a project without guards of its own whose dispatches nothing holds: a cascade owed its ruling stops the next check.
// Asserts MAP_DECISIONS_MARKED_APART.marked_stay_behind.
#[test]
fn a_dispatch_the_check_state_holds_is_refused() {
    karo_os::log::quiet();
    let root = memory_clone_at("dispatch-held");
    std::fs::create_dir_all(root.join("specs/open/features/999-x")).unwrap();
    std::fs::write(
        root.join(".git/arbiter-owed.json"),
        json!({"cascade@1": {"kind": "cascade", "feature": "999-x"}}).to_string(),
    )
    .unwrap();
    std::fs::write(root.join("MANIFEST.md"), "what the check reads\n").unwrap();
    let got = run("PreToolUse", &sent(&root, CHECK).input);
    let held_2 = matches!(&got[..], [Answer::Refuse(t)] if t.starts_with("BLOCKED: ") && t.contains("cascade@1"));
    assert!(held_2, "{got:?}");
}
