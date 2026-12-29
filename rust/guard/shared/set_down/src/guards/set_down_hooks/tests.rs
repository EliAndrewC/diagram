// The decider over a fixture clone, the spec's status line read in this process. `tests/hooks/test-set-down-hooks.sh` tests the
// hook as a session runs it.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{decide, judge, open_boxes, policy_pick, verdict};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::tool::ask;
use karo_queue::builder_queue::readings::{policy_departure, OpenTask};

const TASKS: &str = "- [x] T01 done\n- [ ] T02 the next thing\n- [ ] T03 later\n- [ ] GM review (make gm-reviewed F=385)\n";
const START: &str = "{\"feature\": \"385-x\", \"task\": \"T03\", \"utc\": \"2026-10-18T22:00:00Z\"}\n{\"feature\": \"385-x\", \"task\": \"T02\", \"utc\": \"2026-10-18T23:00:00Z\"}\n";

// The git common directory of the coordinator's tree `c` that [`world`] builds: its checkout's `.git`.
fn common(c: &Path) -> PathBuf {
    c.parent().unwrap().parent().unwrap().join(".git")
}

// A started feature and an empty transcript, in the layout with a coordinator's tree: the checkout `m` (a repository in memory, one
// empty commit) and the coordinator's tree `m/.worktrees/coordinator`, linked to it, named in the registry and answered as `c`.
// The feature's specs are in that tree and its task starts in the checkout's `.git` ([`common`]). `closed` gives its spec a
// status line that closes it.
fn world(tag: &str, closed: &str) -> (karo_os::tempdir::TempDir, PathBuf, PathBuf) {
    karo_os::log::quiet();
    // the idle check looks again for up to `WAIT_SECS` while a builder may yet stall; a test that means it to says so
    karo_text::env::set("KARO_IDLE_WAIT_SECS", "0");
    let d = karo_os::tempdir::TempDir::new(&format!("guard-setdown-{tag}"));
    let (keep, d) = {
        let canon = d.canonicalize().unwrap();
        (d, canon)
    };
    let m = d.join("m");
    let c = m.join(".worktrees/coordinator");
    let git = |args: &[&str]| assert!(karo_os::testkit::git::run("/", args).ok(), "{args:?}");
    let at = m.to_string_lossy().into_owned();
    git(&["init", "-q", &at]);
    git(&[
        "-C",
        &at,
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "x",
    ]);
    git(&[
        "-C",
        &at,
        "worktree",
        "add",
        "-q",
        "--detach",
        &c.to_string_lossy(),
    ]);
    let entry = karo_text::builder_pool::Tree {
        tree: c.clone(),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&common(&c), &[entry]).unwrap();
    std::fs::create_dir_all(c.join("specs/open/features/385-x")).unwrap();
    karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), TASKS);
    std::fs::write(common(&c).join("task-starts.jsonl"), START).unwrap();
    let status = if closed == "yes" {
        "Done (2026-10-19)"
    } else {
        "Implemented"
    };
    std::fs::write(
        c.join("specs/open/features/385-x/spec.md"),
        format!("# F\n\n**Status**: {status}\n"),
    )
    .unwrap();
    std::fs::write(d.join("tr.jsonl"), "").unwrap();
    (keep, c, d.join("tr.jsonl"))
}

// What the session is told: the idle check's block.
fn said(c: &Path, tr: &Path) -> Option<String> {
    verdict(c, &tr.to_string_lossy(), false).unwrap()
}

fn append(tr: &Path, line: &str) {
    let old = std::fs::read_to_string(tr).unwrap();
    std::fs::write(tr, format!("{old}{line}\n")).unwrap();
}

// Asserts SESSION_SET_DOWN_CHECKED.open_work_told.
#[test]
fn an_open_task_with_nothing_running_is_refused_naming_the_next_step() {
    let (_dir, c, tr) = world("refuse", "no");
    let text = said(&c, &tr).unwrap();
    assert!(text.contains("feature 385-x has 2 open task(s)"));
    assert!(text.contains("(T02 [touches: none] the next thing: make task-start F=385 T=T02)"));
    assert!(text.contains("make set-down F=385 WHY="));
}

// Asserts SESSION_SET_DOWN_CHECKED.running_read_in_order.
#[test]
fn work_still_running_lets_the_turn_end_until_it_reports_back() {
    let (_dir, c, tr) = world("running", "no");
    append(&tr, r#"{"toolUseResult": {"backgroundTaskId": "b1abc"}}"#);
    assert_eq!(said(&c, &tr), None);
    append(
        &tr,
        "<task-notification><task-id>b1abc</task-id></task-notification>",
    );
    assert!(said(&c, &tr).is_some());
    append(&tr, r#"{"toolUseResult": {"agentId": "a9f00"}}"#);
    assert_eq!(said(&c, &tr), None);
    append(
        &tr,
        r#"{"name": "TaskStop", "input": {"task_id": "a9f00"}}"#,
    );
    assert!(said(&c, &tr).is_some());
    append(&tr, r#"{"status": "async_launched", "taskId": "w9wave"}"#);
    assert_eq!(said(&c, &tr), None);
    append(&tr, "<task-id>w9wave</task-id>");
    append(&tr, "Command running in background with ID: b4note.");
    assert!(said(&c, &tr).is_some());
}

// The shapes as Claude Code writes them in a session's transcript: a notice JSON-escaped in a user line, an interim one saying
// that the agent "is waiting on its own background work", and the `resumedAgentId` of a SendMessage resume, unescaped in its
// `toolUseResult` and escaped in the text the model reads.
const WAITING: &str = r#"Agent \"build it\" is waiting on its own background work"#;
const FINISHED: &str = r#"Agent \"build it\" finished"#;

fn notice(id: &str, summary: &str) -> String {
    let note = if summary == WAITING {
        r"\n<note>This agent stopped with background work of its own still running. It may resume on its own when that work completes or reports, and the same task-id notifies again if it does; the result below may be interim.</note>"
    } else {
        ""
    };
    format!(
        r#"{{"type":"user","message":{{"role":"user","content":"<task-notification>\n<task-id>{id}</task-id>\n<output-file>/tmp/x/{id}.output</output-file>\n<status>completed</status>\n<summary>{summary}</summary>{note}\n<result>done</result>\n</task-notification>"}}}}"#
    )
}

fn resume(id: &str) -> String {
    format!(
        r#"{{"type":"user","message":{{"role":"user","content":[{{"type":"tool_result","content":[{{"type":"text","text":"{{\"success\":true,\"message\":\"Resuming agent {id}\",\"resumedAgentId\":\"{id}\"}}"}}]}}]}},"toolUseResult":{{"success":true,"message":"Resuming agent {id}","resumedAgentId":"{id}","revivedAgentId":"{id}"}}}}"#
    )
}

fn end_turn(id: &str) -> String {
    format!(
        r#"{{"isSidechain":true,"agentId":"{id}","message":{{"role":"assistant","content":[{{"type":"text","text":"done"}}],"stop_reason":"end_turn"}}}}"#
    )
}

// A line of agent `id`'s own transcript, `<transcript stem>/subagents/agent-<id>.jsonl` as Claude Code keeps it.
fn own(tr: &Path, id: &str, line: &str) {
    let dir = tr.with_extension("").join("subagents");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("agent-{id}.jsonl"));
    if !file.is_file() {
        std::fs::write(&file, "").unwrap();
    }
    append(&file, line);
}

// Asserts SESSION_SET_DOWN_CHECKED.running_read_in_order.
#[test]
fn a_resumed_agent_runs_until_its_next_final_notice_and_a_replay_ends_nothing() {
    let (_dir, c, tr) = world("resume", "no");
    append(&tr, r#"{"toolUseResult": {"agentId": "a1"}}"#);
    append(&tr, &notice("a1", FINISHED));
    assert!(said(&c, &tr).is_some());
    append(&tr, &resume("a1"));
    assert_eq!(said(&c, &tr), None, "a SendMessage resume is a launch");
    // a request blob repeats the history: its copy of the old notice is no notice
    append(
        &tr,
        &notice("a1", FINISHED).replacen(r#"{"type":"user""#, r#"{"type":"api-request-blob""#, 1),
    );
    assert_eq!(said(&c, &tr), None, "a blob's replay ends nothing");
    append(&tr, &notice("a1", FINISHED));
    assert!(said(&c, &tr).is_some());
}

// Asserts SESSION_SET_DOWN_CHECKED.running_read_in_order.
#[test]
fn an_interim_notice_ends_nothing_while_the_agent_s_own_work_runs_or_has_woken_it() {
    let (_dir, c, tr) = world("interim", "no");
    append(&tr, r#"{"toolUseResult": {"agentId": "a2"}}"#);
    own(
        &tr,
        "a2",
        r#"{"isSidechain":true,"agentId":"a2","toolUseResult":{"backgroundTaskId":"b7"}}"#,
    );
    own(&tr, "a2", &end_turn("a2"));
    append(&tr, &notice("a2", WAITING));
    assert_eq!(said(&c, &tr), None, "its own background work runs");
    own(
        &tr,
        "a2",
        &notice(
            "b7",
            r#"Background command \"make done\" completed (exit code 0)"#,
        ),
    );
    // woken by its work's notice, it is mid-turn
    assert_eq!(said(&c, &tr), None);
    // its final message's thinking, a record of its own written before the text, carries `end_turn` too
    own(
        &tr,
        "a2",
        r#"{"isSidechain":true,"agentId":"a2","message":{"role":"assistant","content":[{"type":"thinking","thinking":""}],"stop_reason":"end_turn"}}"#,
    );
    assert_eq!(said(&c, &tr), None, "still writing its answer");
    own(&tr, "a2", &end_turn("a2"));
    // its work ended and its turn ended with nothing since: it may never notify again
    assert!(said(&c, &tr).is_some(), "stale");
    own(
        &tr,
        "a2",
        r#"{"isSidechain":true,"agentId":"a2","toolUseResult":{"backgroundTaskId":"b8"}}"#,
    );
    assert_eq!(said(&c, &tr), None);
    append(&tr, &notice("a2", FINISHED));
    // a final notice after an interim one ends it
    assert!(said(&c, &tr).is_some());
}

// Asserts SESSION_SET_DOWN_CHECKED.running_read_in_order.
#[test]
fn an_interim_agent_with_no_transcript_of_its_own_is_not_running() {
    let (_dir, c, tr) = world("nofile", "no");
    append(&tr, r#"{"toolUseResult": {"agentId": "a3"}}"#);
    append(&tr, &notice("a3", WAITING));
    assert!(said(&c, &tr).is_some());
}

// One agent asked by the same reading, as `finished_run_hooks` asks it: launched, interim with its own work running, ended.
// Asserts LIVE_RUN_NOT_ABANDONED.starter_waits.
// Asserts SESSION_SET_DOWN_CHECKED.running_read_in_order.
#[test]
fn one_agent_is_asked_by_the_same_reading() {
    use super::still_running;
    let (_dir, _c, tr) = world("one", "no");
    assert!(!still_running(&tr, "a5").unwrap(), "never named");
    append(&tr, r#"{"toolUseResult": {"agentId": "a5"}}"#);
    assert!(still_running(&tr, "a5").unwrap());
    append(&tr, &notice("a5", WAITING));
    // interim, and no transcript of its own
    assert!(!still_running(&tr, "a5").unwrap());
    own(
        &tr,
        "a5",
        r#"{"isSidechain":true,"agentId":"a5","toolUseResult":{"backgroundTaskId":"b9"}}"#,
    );
    // interim, its own work running
    assert!(still_running(&tr, "a5").unwrap());
    append(&tr, &notice("a5", FINISHED));
    assert!(!still_running(&tr, "a5").unwrap());
    assert!(still_running(&tr.with_extension("gone"), "a5").is_err());
}

// Asserts SESSION_SET_DOWN_CHECKED.running_read_in_order.
#[test]
fn a_line_s_notices_are_read_in_their_order_each_by_its_own_summary() {
    let (_dir, c, tr) = world("order", "no");
    append(&tr, r#"{"toolUseResult": {"agentId": "a4"}}"#);
    own(&tr, "a4", r#"{"toolUseResult":{"backgroundTaskId":"b9"}}"#);
    let interim = notice("a4", WAITING);
    let last = notice("a4", FINISHED);
    // one record that holds an interim notice and the final one after it, as a delivered batch does
    append(&tr, &format!("{interim} {last}"));
    assert!(said(&c, &tr).is_some());
    append(&tr, &format!("{last} {interim}"));
    assert_eq!(said(&c, &tr), None);
    // a summary past the notice's close is not its summary
    append(
        &tr,
        &format!("<task-notification><task-id>a4</task-id></task-notification> <summary>{WAITING}</summary>"),
    );
    assert!(said(&c, &tr).is_some());
}

// Asserts SESSION_SET_DOWN_CHECKED.running_read_in_order.
#[test]
fn an_interim_sub_agent_is_read_through_its_own_transcript_and_a_cycle_ends() {
    let (_dir, c, tr) = world("nested", "no");
    append(&tr, r#"{"toolUseResult": {"agentId": "a5"}}"#);
    append(&tr, &notice("a5", WAITING));
    own(&tr, "a5", r#"{"toolUseResult":{"agentId":"a6"}}"#);
    own(&tr, "a5", &notice("a6", WAITING));
    own(&tr, "a5", &end_turn("a5"));
    own(&tr, "a6", &notice("a5", WAITING));
    own(&tr, "a6", &end_turn("a6"));
    // nothing of either runs, and the cycle ends
    assert!(said(&c, &tr).is_some());
    own(&tr, "a6", r#"{"toolUseResult":{"backgroundTaskId":"b10"}}"#);
    assert_eq!(said(&c, &tr), None, "the sub-agent's own work runs");
}

// Asserts SESSION_SET_DOWN_CHECKED.open_work_told.
#[test]
fn a_set_down_since_the_start_or_a_closing_status_lets_it_end() {
    let (_dir, c, tr) = world("down", "no");
    let log = common(&c).join("set-downs.jsonl");
    std::fs::write(
        &log,
        "{\"feature\": \"385-x\", \"utc\": \"2026-10-18T22:00:00Z\"}\nnot json\n",
    )
    .unwrap();
    assert!(said(&c, &tr).is_some());
    std::fs::write(
        &log,
        "{\"feature\": \"999-y\", \"utc\": \"2026-10-19T00:00:00Z\"}\n",
    )
    .unwrap();
    assert!(said(&c, &tr).is_some());
    std::fs::write(
        &log,
        "{\"feature\": \"385-x\", \"utc\": \"2026-10-18T23:00:00Z\"}\n",
    )
    .unwrap();
    assert_eq!(said(&c, &tr), None);
    let (_dir, c2, tr2) = world("closed", "yes");
    assert_eq!(said(&c2, &tr2), None);
}

// Asserts SESSION_SET_DOWN_CHECKED.open_work_told.
#[test]
fn no_feature_begun_or_only_the_gms_box_passes() {
    let (_dir, c, tr) = world("none", "no");
    karo_os::testkit::tasks::put(
        &c.join("specs/open/features/385-x"),
        "- [x] T02 done\n- [ ] GM review (make gm-reviewed F=385)\n",
    );
    assert_eq!(said(&c, &tr), None);
    std::fs::write(common(&c).join("task-starts.jsonl"), "{\"utc\": \"x\"}\n").unwrap();
    assert_eq!(said(&c, &tr), None);
    std::fs::remove_file(common(&c).join("task-starts.jsonl")).unwrap();
    assert_eq!(said(&c, &tr), None);
    assert_eq!(verdict(&c, "/no/such/transcript", false).unwrap(), None);
    assert_eq!(open_boxes(TASKS).len(), 2);
}

// A start undone by `make task-unstart` is no start. With one left the feature is still begun; with none it is not, and the turn
// ends unasked.
// Asserts SESSION_SET_DOWN_CHECKED.open_work_told.
#[test]
fn a_feature_whose_every_start_was_undone_is_not_begun() {
    let (_dir, c, tr) = world("unstarted", "no");
    let undo = |t: &str| {
        format!("{{\"unstart\": {{\"feature\": \"385-x\", \"task\": \"{t}\"}}, \"tree\": \"/t\", \"utc\": \"u\"}}\n")
    };
    let log = common(&c).join("task-starts.jsonl");
    std::fs::write(&log, format!("{START}{}", undo("T02"))).unwrap();
    assert!(said(&c, &tr)
        .unwrap()
        .contains("feature 385-x has 2 open task(s)"));
    std::fs::write(&log, format!("{START}{}{}", undo("T02"), undo("T03"))).unwrap();
    assert_eq!(said(&c, &tr), None);
}

// Asserts SESSION_SET_DOWN_CHECKED.read_error_passes.
#[test]
fn a_read_error_lets_the_turn_end_recorded() {
    let (_dir, c, tr) = world("error", "no");
    std::fs::write(
        c.join("specs/open/features/385-x/tasks.md"),
        [0xff_u8, 0xfe],
    )
    .unwrap();
    let e = Event {
        name: "Stop".to_owned(),
        input: json!({"cwd": c, "transcript_path": tr}),
    };
    let session = Session::from_input(&e.input);
    assert!(verdict(&c, "", false).is_err());
    assert!(judge(&e, &session, Some(c.to_string_lossy().into_owned())).is_empty());
    karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), TASKS);
    std::fs::write(common(&c).join("task-starts.jsonl"), [0xff_u8]).unwrap();
    assert!(verdict(&c, "", false).is_err());
    assert!(verdict(Path::new("/no/such/place"), "", false).is_err());
    std::fs::write(common(&c).join("task-starts.jsonl"), START).unwrap();
    assert!(verdict(&c, "/proc/self/mem", false).is_err());
}

#[test]
fn the_root_is_the_seam_else_the_work_tree() {
    let (_dir, c, tr) = world("root", "no");
    let at = c.to_string_lossy().into_owned();
    let run = |cwd: &str, seam: Option<String>| {
        let e = Event {
            name: "Stop".to_owned(),
            input: json!({"cwd": cwd, "transcript_path": tr}),
        };
        judge(&e, &Session::from_input(&e.input), seam)
    };
    assert!(matches!(&run("", Some(at.clone()))[..], [Answer::Refuse(t)] if t.contains("T02")));
    assert!(matches!(
        &run(&at, Some("/no/such".to_owned()))[..],
        [Answer::Refuse(_)]
    ));
    assert!(matches!(&run(&at, None)[..], [Answer::Refuse(_)]));
    assert!(run("/no/such/place", None).is_empty());
    std::fs::remove_file(common(&c).join("task-starts.jsonl")).unwrap();
    assert!(run(&at, None).is_empty());
    let e = Event {
        name: "Stop".to_owned(),
        input: json!({"cwd": "/no/such/place"}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

// A second feature started in the clone: its tasks, its start, its status.
fn second(c: &Path, tasks: &str, utc: &str, status: &str) {
    std::fs::create_dir_all(c.join("specs/open/features/386-y")).unwrap();
    karo_os::testkit::tasks::put(&c.join("specs/open/features/386-y"), tasks);
    std::fs::write(
        c.join("specs/open/features/386-y/spec.md"),
        format!("# F\n\n**Status**: {status}\n"),
    )
    .unwrap();
    let starts =
        format!("{{\"feature\": \"386-y\", \"task\": \"T01\", \"utc\": \"{utc}\"}}\n{START}");
    std::fs::write(common(c).join("task-starts.jsonl"), starts).unwrap();
}

fn open(feature: &str, id: &str, title: &str) -> OpenTask {
    OpenTask {
        feature: feature.to_owned(),
        id: id.to_owned(),
        title: title.to_owned(),
    }
}

// The scheduling policy's class pick ([`policy_pick`]) for the clone `c`, as an open task. `prefer` is the feature the turn
// worked.
fn next(c: &Path, prefer: &str) -> Option<OpenTask> {
    policy_pick(&common(c), prefer).unwrap().map(|p| OpenTask {
        feature: p.feature,
        id: p.tasks.join(","),
        title: p.title,
    })
}

#[test]
fn the_stop_names_an_open_performance_task_before_any_other() {
    let (_dir, c, tr) = world("perf", "no");
    karo_os::testkit::tasks::put(
        &c.join("specs/open/features/385-x"),
        "- [ ] T02 the next thing\n- [ ] T03 [perf] the faster gate\n",
    );
    let text = said(&c, &tr).unwrap();
    let named =
        text.contains("[perf] [touches: none] the faster gate: make task-start F=385 T=T03)");
    assert!(named, "{text}");
    assert!(!text.contains("(T02 "), "{text}");
    // the performance checklist that `PERF=1` writes, in T02's own file, marks T02, the first in the list
    let t02 = karo_os::testkit::tasks::path(&c.join("specs/open/features/385-x"), "T02", true);
    let own = std::fs::read_to_string(&t02).unwrap();
    std::fs::write(&t02, own + "\n### T02 Performance checklist (prompts)\n").unwrap();
    assert!(said(&c, &tr)
        .unwrap()
        .contains("make task-start F=385 T=T02"));
}

#[test]
fn another_active_feature_s_performance_task_is_named_until_it_is_set_down_or_closed() {
    let (_dir, c, tr) = world("perf-other", "no");
    second(
        &c,
        "- [ ] T04 [perf] split the suite\n- [ ] GM review (make gm-reviewed F=386)\n",
        "2026-10-18T22:00:00Z",
        "Draft",
    );
    let git = common(&c);
    let text = said(&c, &tr).unwrap();
    assert!(text.contains("feature 385-x has 2 open task(s)"), "{text}");
    let named = text.contains("split the suite of 386-y: make task-start F=386 T=T04)");
    assert!(named, "{text}");
    assert_eq!(
        next(&c, "385-x"),
        Some(open(
            "386-y",
            "T04",
            "[perf] [touches: none] split the suite"
        ))
    );
    // a feature that a ruling holds offers none, preferred or not: the policy ranks the work a free builder could take, and a
    // hold holds new work
    let hold = r#"{"trigger": "ask:set-down-386-talk", "ruling": "continue", "what": "386 starts no new task.", "utc": "2026-11-23T14:42:15Z"}"#;
    std::fs::write(
        c.join("specs/open/features/386-y/arbiter.jsonl"),
        format!("{hold}\n"),
    )
    .unwrap();
    assert_eq!(next(&c, "385-x"), None);
    assert_eq!(next(&c, "386-y"), None);
    std::fs::remove_file(c.join("specs/open/features/386-y/arbiter.jsonl")).unwrap();
    // the feature preferred first, then the most recent start
    karo_os::testkit::tasks::put(
        &c.join("specs/open/features/385-x"),
        "- [ ] T02 [perf] mine first\n",
    );
    assert_eq!(
        next(&c, "385-x"),
        Some(open("385-x", "T02", "[perf] [touches: none] mine first"))
    );
    karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), TASKS);
    // set down since its own last start: not active
    std::fs::write(
        git.join("set-downs.jsonl"),
        "{\"feature\": \"386-y\", \"utc\": \"2026-10-18T22:30:00Z\"}\n",
    )
    .unwrap();
    assert_eq!(next(&c, "385-x"), None);
    assert!(said(&c, &tr)
        .unwrap()
        .contains("the next thing: make task-start F=385 T=T02)"));
    // ...but the feature being started counts whatever was set down (its start resets it)
    assert_eq!(
        next(&c, "386-y"),
        Some(open(
            "386-y",
            "T04",
            "[perf] [touches: none] split the suite"
        ))
    );
    // closed by its status line: not active, even preferred
    std::fs::remove_file(git.join("set-downs.jsonl")).unwrap();
    second(
        &c,
        "- [ ] T04 [perf] split the suite\n",
        "2026-10-18T22:00:00Z",
        "Done (2026-10-19)",
    );
    assert_eq!(next(&c, "386-y"), None);
    // never started in this clone and not preferred: not active
    std::fs::write(common(&c).join("task-starts.jsonl"), START).unwrap();
    second(
        &c,
        "- [ ] T04 [perf] split the suite\n",
        "2026-10-18T22:00:00Z",
        "Draft",
    );
    std::fs::write(common(&c).join("task-starts.jsonl"), START).unwrap();
    assert_eq!(next(&c, "385-x"), None);
    // no feature preferred, none started
    std::fs::remove_file(common(&c).join("task-starts.jsonl")).unwrap();
    assert_eq!(next(&c, ""), None);
    assert_eq!(next(&c, "999-gone"), None);
}

// A log, a tasks.md or a plan.md that the walk of the active features cannot read is an error that the pick says and never passes
// over in silence, and the Stop names it beside the feature's own next box.
#[test]
fn the_policy_pick_s_read_errors_are_errors_the_stop_says() {
    let (_dir, c, tr) = world("perf-error", "no");
    let git = common(&c);
    let pick = || policy_pick(&git, "385-x");
    karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), "- [ ] T02 [perf] x\n");
    assert!(next(&c, "385-x").is_some());
    std::fs::write(c.join("specs/open/features/385-x/plan.md"), [0xff_u8]).unwrap();
    assert!(pick().is_err());
    let text = said(&c, &tr).unwrap();
    let ok = text.contains("start the next (the scheduling policy's pick could not be read: ");
    assert!(ok, "{text}");
    assert!(text.contains("plan.md: "), "{text}");
    let named = text.contains("; T02 [perf] [touches: none] x: make task-start F=385 T=T02)");
    assert!(named, "{text}");
    std::fs::remove_file(c.join("specs/open/features/385-x/plan.md")).unwrap();
    std::fs::write(c.join("specs/open/features/385-x/tasks.md"), [0xff_u8]).unwrap();
    assert!(pick().is_err());
    karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), "- [ ] T02 [perf] x\n");
    std::fs::write(git.join("set-downs.jsonl"), [0xff_u8]).unwrap();
    assert!(pick().is_err());
    assert!(policy_departure(&git, "385-x", &[]).is_err());
    std::fs::remove_file(git.join("set-downs.jsonl")).unwrap();
    std::fs::write(git.join("task-starts.jsonl"), [0xff_u8]).unwrap();
    assert!(pick().is_err());
}

// A running agent of the session with its meta file, as Claude Code keeps one beside the transcript.
fn agent(tr: &Path, id: &str, depth: u64, description: &str) {
    append(
        tr,
        &format!(r#"{{"toolUseResult": {{"agentId": "{id}"}}}}"#),
    );
    let dir = tr.with_extension("").join("subagents");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join(format!("agent-{id}.meta.json")),
        json!({"spawnDepth": depth, "description": description}).to_string(),
    )
    .unwrap();
}

fn landed(tasks: &str, t1: &str, ok: bool) -> String {
    format!(
        r#"{{"ev":"Phase","src":"land","step":"end","t1":"{t1}","code":0,"make":"land",{tasks},"landed":{ok}}}"#
    )
}

// A task line's `(waits: <when>)` right after its tags holds the task from being named next until the wait is met: a landing, or
// a full day after the latest landing of the tasks it names. Here T11 and T12 each landed once, T12's line naming it by `task`
// alone, the time of T13's landing cannot be read, and a refused landing counts for nothing. An open task's line saying that it
// `lands before` another holds that one too. A clause that a line only quotes in its prose is no wait.
// Asserts SESSION_SET_DOWN_CHECKED.waiting_unnamed.
#[test]
fn the_next_named_skips_a_task_whose_wait_is_not_met() {
    let (_dir, c, tr) = world("roll-waits", "no");
    let events = c.join("events");
    std::fs::create_dir_all(&events).unwrap();
    karo_text::env::set("KARO_EVENTS_DIR", &events);
    karo_text::env::set("KARO_WAITS_NOW", "2026-11-21T20:00:00Z");
    std::fs::write(
        events.join("385-x.jsonl"),
        [
            landed(r#""tasks":["T11"]"#, "2026-11-20T10:00:00Z", true),
            landed(r#""task":"T12""#, "2026-11-21T08:00:27.560Z", true),
            landed(r#""tasks":["T11","T12"]"#, "2026-11-21T19:00:00Z", false),
            landed(r#""tasks":["T13"]"#, "not a time", true),
            r#"{"src":"land","step":"end" not json"#.to_owned(),
        ]
        .join("\n"),
    )
    .unwrap();
    let tasks = |seventh: &str, sixth: &str| {
        format!("- [ ] T04 [perf] (waits: a full day after T11-T13 land) the measured day\n- [{sixth}] T06 [perf] (waits: T07 lands) the seventh's follow-up\n- [ ] T05 a line that quotes a (waits: 2999-01-01) clause in its prose\n- [{seventh}] T07 the landing T06 waits on, which lands before T08\n- [{sixth}] T08 [perf] held by the seventh's line\n- [x] T11 eleven\n- [x] T12 twelve\n- [x] T13 thirteen\n")
    };
    let named = |seventh: &str, sixth: &str, id: &str| {
        karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), tasks(seventh, sixth));
        let text = said(&c, &tr).unwrap();
        let ok = text.contains(&format!("start the next ({id} "));
        assert!(ok, "{id}: {text}");
    };
    // every performance task waits, and a clause quoted in the prose is no wait
    named(" ", " ", "T05");
    // the seventh landed: its follow-up and the task its line held are free, performance work first
    named("x", " ", "T06");
    // a full day after the latest landing of T11-T13 (T12's, 08:00:27.560Z): not met 0.56 s short of it, met at it
    karo_text::env::set("KARO_WAITS_NOW", "2026-11-22T08:00:27Z");
    named("x", "x", "T05");
    karo_text::env::set("KARO_WAITS_NOW", "2026-11-22T08:00:27.560Z");
    named("x", "x", "T04");
    karo_text::env::unset("KARO_WAITS_NOW");
    karo_text::env::unset("KARO_EVENTS_DIR");
}

// With nothing running, the refusal names the first task that can start, and says that none can where every one waits.
// Asserts SESSION_SET_DOWN_CHECKED.waiting_unnamed.
#[test]
fn nothing_running_names_the_first_task_that_can_start() {
    let (_dir, c, tr) = world("waits-none", "no");
    karo_text::env::unset("KARO_WAITS_NOW");
    karo_os::testkit::tasks::put(
        &c.join("specs/open/features/385-x"),
        "- [ ] T02 (waits: T03 lands) the third's follow-up\n- [ ] T03 later\n",
    );
    let text = said(&c, &tr).unwrap();
    let named = text.contains("(T03 [touches: none] later: make task-start F=385 T=T03)");
    assert!(named, "{text}");
    karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), "- [ ] T02 (waits: T03 lands) the third's follow-up\n- [ ] T03 (waits: T02 lands) the second's follow-up\n");
    let text = said(&c, &tr).unwrap();
    let none = text.contains("2 open task(s) and nothing is running - none can start yet, each waiting on a day or a landing - set it down: make set-down F=385 WHY=");
    assert!(none, "{text}");
}

// A task that the project has wait is never named as the next. With only those open, the refusal prints the project's ruling and the
// set-down that takes it, until the project has them wait no longer.
// Asserts SESSION_SET_DOWN_CHECKED.parked_unnamed.
#[test]
fn a_task_the_project_has_wait_is_never_the_next_and_only_those_left_print_its_ruling() {
    let (_dir, c, tr) = world("parked", "no");
    let lists = |lines: &[(&str, &str)]| {
        let list = c.join(karo_project::listed::file(karo_project::listed::TASKS));
        std::fs::create_dir_all(list.parent().unwrap()).unwrap();
        let mut text = String::new();
        for (name, script) in lines {
            let program = common(&c).join(format!("{name}.sh"));
            std::fs::write(&program, format!("{script}\n")).unwrap();
            text += &format!("{name} = \"sh {}\"\n", program.display());
        }
        std::fs::write(list, text).unwrap();
    };
    let parks = (
        "parked",
        "printf 'phase: homesteads\\tthe stage is parked\\n'",
    );
    lists(&[
        parks,
        (
            "all-wait",
            "grep -q '\"id\":\"T03\"' && echo 'the GM: \"stop\"'",
        ),
    ]);
    let tasks = |rest: &str| {
        format!("- [ ] T02 phase: homesteads - every household\n- [ ] T03 [perf] phase: homesteads - faster{rest}\n- [ ] GM review (make gm-reviewed F=385)\n")
    };
    karo_os::testkit::tasks::put(
        &c.join("specs/open/features/385-x"),
        tasks("\n- [ ] T04 the port switch"),
    );
    let text = said(&c, &tr).unwrap();
    let ok1 = text.contains(
        "start the next (T04 [touches: none] the port switch: make task-start F=385 T=T04)",
    );
    assert!(ok1, "{text}");
    karo_os::testkit::tasks::put(&c.join("specs/open/features/385-x"), tasks(""));
    let text = said(&c, &tr).unwrap();
    let ok2 = text.contains("the project has every one wait - do not start one");
    assert!(ok2, "{text}");
    assert!(text.contains("make set-down F=385 WHY="), "{text}");
    assert!(text.ends_with("\n\nthe GM: \"stop\""), "{text}");
    // no ruling to be had: each task's own reason
    lists(&[parks]);
    let text = said(&c, &tr).unwrap();
    let each = "\n\nT02: the stage is parked\nT03: the stage is parked";
    assert!(text.ends_with(each), "{text}");
    // the project has them wait no longer: the tasks are work again
    lists(&[("parked", "true")]);
    let text = said(&c, &tr).unwrap();
    assert!(text.contains("start the next (T03 "), "{text}");
}

// The result of a foreground Agent call, as Claude Code writes it: its `toolUseResult` opens `"status":"completed"`, with the
// agent's `agentId` after its prompt.
fn foreground(id: &str) -> String {
    format!(
        r#"{{"type":"user","message":{{"role":"user","content":[{{"tool_use_id":"toolu_1","type":"tool_result","content":[{{"type":"text","text":"done"}},{{"type":"text","text":"agentId: {id} (use SendMessage with to: '{id}' to continue this agent)"}}]}}]}},"toolUseResult":{{"status":"completed","prompt":"Check question 0221 from the bundle at /tmp/karo-check/q/MANIFEST.md.","agentId":"{id}","content":[{{"type":"text","text":"done"}}],"totalDurationMs":1}}}}"#
    )
}

// A foreground agent's result is its end: read as a launch, it would run for good, since no notice follows it. A background
// launch runs until its notice.
// Asserts SESSION_SET_DOWN_CHECKED.running_read_in_order.
#[test]
fn a_foreground_agent_s_result_is_its_end_and_a_background_launch_still_runs() {
    let (_dir, c, tr) = world("foreground", "no");
    append(&tr, &foreground("af1"));
    append(&tr, &foreground("af2"));
    let ended = said(&c, &tr);
    assert!(ended.is_some(), "{ended:?}");
    append(
        &tr,
        r#"{"type":"user","toolUseResult":{"isAsync":true,"status":"async_launched","agentId":"ab3","description":"a check","prompt":"p"}}"#,
    );
    assert_eq!(said(&c, &tr), None);
    append(&tr, &notice("ab3", FINISHED));
    let again = said(&c, &tr);
    assert!(again.is_some(), "{again:?}");
}

// The builder of a bundle is one, for all its tasks. Its description names them before its colon, or names none (`<n> record
// bundle: ...`) and the first line of its prompt does. An agent whose brief names no task in either place is no builder.
#[test]
fn a_bundle_s_builder_is_read_once_for_all_its_tasks() {
    let (_dir, _c, tr) = world("roll-bundle", "no");
    agent(&tr, "b1", 1, "385 bundle T02, T03: two tooling follow-ups");
    agent(&tr, "b2", 1, "385 record bundle: two pop-up follow-ups");
    own(
        &tr,
        "b2",
        r#"{"type":"user","message":{"role":"user","content":[{"type":"text","text":"Feature 385, a bundle of two follow-ups, in the clone /x: T04 and T05. Work only from that clone.\nT09 is another builder's."}]}}"#,
    );
    agent(&tr, "b3", 1, "385 notes: nothing to build");
    own(
        &tr,
        "b3",
        r#"{"type":"user","message":{"role":"user","content":"Read the notes and report.\nT07 is named on a later line."}}"#,
    );
    agent(&tr, "b4", 1, "385 record bundle: no transcript of its own");
    let dir = tr.with_extension("").join("subagents");
    let brief = |id: &str| super::builder_brief(&dir, id);
    let tasks = |ts: &[&str]| {
        Some((
            "385".to_owned(),
            ts.iter().map(|t| (*t).to_owned()).collect(),
        ))
    };
    assert_eq!(brief("b1"), tasks(&["T02", "T03"]));
    assert_eq!(brief("b2"), tasks(&["T04", "T05"]));
    assert_eq!(brief("b3"), None);
    assert_eq!(brief("b4"), None);
}

mod gm_wait;
mod idle;
mod kept;
mod late_notice;
mod live;
mod repeats;
mod stalls;

// The refusal's next task comes from the one reader of the scheduling policy: a process bugfix (`[bugfix]`) is named first, as
// performance work is, with its start command.
#[test]
fn the_stop_names_the_scheduling_policy_s_class_pick_a_bugfix_too() {
    let (_dir, c, tr) = world("sched-bugfix", "no");
    karo_os::testkit::tasks::put(
        &c.join("specs/open/features/385-x"),
        "- [ ] T02 the next thing\n- [ ] T03 [bugfix] the wrong count\n",
    );
    let text = said(&c, &tr).unwrap();
    let named = text.contains("start the next (T03 [bugfix] [touches: none] the wrong count: ");
    assert!(named, "{text}");
    assert!(text.contains("make task-start F=385 T=T03)"), "{text}");
}
