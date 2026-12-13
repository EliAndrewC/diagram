//! The decider over a fixture clone, the status line read in process (feature 449 T118); `tests/hooks/test-set-down-hooks.sh` replays
//! the guard through the shim.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{decide, judge, open_boxes, performance, policy_pick, verdict, OpenTask};
use crate::protocol::{Answer, Event};
use crate::session::Session;
use crate::tool::ask;

const TASKS: &str = "- [x] T01 done\n- [ ] T02 the next thing\n- [ ] T03 later\n- [ ] GM review (make gm-reviewed F=385)\n";
// T03 started too (451 T88): with no task left never started, work running lets the turn end whatever the builder count
const START: &str = "{\"feature\": \"385-x\", \"task\": \"T03\", \"utc\": \"2026-10-18T22:00:00Z\"}\n{\"feature\": \"385-x\", \"task\": \"T02\", \"utc\": \"2026-10-18T23:00:00Z\"}\n";

/// The git common directory of the coordinator's tree `c` that [`world`] builds: its checkout's `.git`.
fn common(c: &Path) -> PathBuf {
    c.parent().unwrap().parent().unwrap().join(".git")
}

// GUARD_EDIT_OK: feature 476 T07 - step 11 unit R-G5: the fixture built in the develop branch layout
/// The develop branch layout with a started feature and an empty transcript (476 T07): the checkout `m` (a real repository, one
/// empty commit), the coordinator's tree `m/.worktrees/coordinator` linked to it and named in the registry, answered as `c`, its
/// feature's specs there and its task starts in the checkout's `.git` ([`common`]); `closed` gives its spec a status line that closes it.
fn world(tag: &str, closed: &str) -> (crate::tempdir::TempDir, PathBuf, PathBuf) {
    crate::log::quiet();
    // the idle check looks again for up to `WAIT_SECS` while a builder may yet stall (451 T193): a test that means it to says so
    crate::env::set("L7R_IDLE_WAIT_SECS", "0");
    let d = crate::tempdir::TempDir::new(&format!("guard-setdown-{tag}"));
    let (keep, d) = {
        let canon = d.canonicalize().unwrap();
        (d, canon)
    };
    let m = d.join("m");
    let c = m.join(".worktrees/coordinator");
    let git = |args: &[&str]| assert!(ask(Path::new("/"), "git", args, "").ok(), "{args:?}");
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
    let entry = crate::builder_pool::Tree {
        tree: c.clone(),
        feature: String::new(),
        tasks: vec![crate::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    crate::builder_pool::write(&common(&c), &[entry]).unwrap();
    std::fs::create_dir_all(c.join("specs/385-x")).unwrap();
    std::fs::write(c.join("specs/385-x/tasks.md"), TASKS).unwrap();
    std::fs::write(common(&c).join("task-starts.jsonl"), START).unwrap();
    let status = if closed == "yes" {
        "Done (2026-10-19)"
    } else {
        "Implemented"
    };
    std::fs::write(
        c.join("specs/385-x/spec.md"),
        format!("# F\n\n**Status**: {status}\n"),
    )
    .unwrap();
    std::fs::write(d.join("tr.jsonl"), "").unwrap();
    (keep, c, d.join("tr.jsonl"))
}

/// What the session is told: the idle check's block (451 T183; a free slot is named by nothing while a builder runs, T183's MODE 4).
fn said(c: &Path, tr: &Path) -> Option<String> {
    verdict(c, &tr.to_string_lossy(), false).unwrap()
}

fn append(tr: &Path, line: &str) {
    let old = std::fs::read_to_string(tr).unwrap();
    std::fs::write(tr, format!("{old}{line}\n")).unwrap();
}

#[test]
fn an_open_task_with_nothing_running_is_refused_naming_the_next_step() {
    let (_dir, c, tr) = world("refuse", "no");
    let text = said(&c, &tr).unwrap();
    assert!(text.contains("feature 385-x has 2 open task(s)"));
    assert!(text.contains("(T02 the next thing: make task-start F=385 T=T02)"));
    assert!(text.contains("make set-down F=385 WHY="));
}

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

// 451 T65: the shapes as Claude Code writes them, read 2026-11-21 from a session's transcript (`c6fd72d1-...jsonl`, grep -o): a notice
// JSON-escaped in a user line, an interim one saying the agent "is waiting on its own background work"; a SendMessage resume's
// `resumedAgentId` in its `toolUseResult`, unescaped there and escaped in the text the model reads.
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

/// A line of agent `id`'s own transcript, `<transcript stem>/subagents/agent-<id>.jsonl` as Claude Code keeps it.
fn own(tr: &Path, id: &str, line: &str) {
    let dir = tr.with_extension("").join("subagents");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("agent-{id}.jsonl"));
    if !file.is_file() {
        std::fs::write(&file, "").unwrap();
    }
    append(&file, line);
}

#[test]
fn a_resumed_agent_runs_until_its_next_final_notice_and_a_replay_ends_nothing() {
    let (_dir, c, tr) = world("resume", "no");
    append(&tr, r#"{"toolUseResult": {"agentId": "a1"}}"#);
    append(&tr, &notice("a1", FINISHED));
    assert!(said(&c, &tr).is_some());
    append(&tr, &resume("a1"));
    assert_eq!(said(&c, &tr), None, "a SendMessage resume is a launch");
    // a request blob re-emits the history: its copy of the old notice is no notice (no task-id of 6,636 in 12 transcripts is
    // named in a blob alone, measured 2026-11-21)
    append(
        &tr,
        &notice("a1", FINISHED).replacen(r#"{"type":"user""#, r#"{"type":"api-request-blob""#, 1),
    );
    assert_eq!(said(&c, &tr), None, "a blob's replay ends nothing");
    append(&tr, &notice("a1", FINISHED));
    assert!(said(&c, &tr).is_some());
}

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
    // its work ended and its turn ended with nothing since: it will not notify again (8 of 58 such agents never did, 2026-11-21)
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

#[test]
fn an_interim_agent_with_no_transcript_of_its_own_is_not_running() {
    let (_dir, c, tr) = world("nofile", "no");
    append(&tr, r#"{"toolUseResult": {"agentId": "a3"}}"#);
    append(&tr, &notice("a3", WAITING));
    assert!(said(&c, &tr).is_some());
}

/// One agent asked by the same reading (451 T85, `finished_run_hooks`' reader): launched, interim with its own work running, ended.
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

#[test]
fn a_line_s_notices_are_read_in_their_order_each_by_its_own_summary() {
    let (_dir, c, tr) = world("order", "no");
    append(&tr, r#"{"toolUseResult": {"agentId": "a4"}}"#);
    own(&tr, "a4", r#"{"toolUseResult":{"backgroundTaskId":"b9"}}"#);
    let interim = notice("a4", WAITING);
    let last = notice("a4", FINISHED);
    // one record holding an interim notice and the final one after it, as a delivered batch does (line 42866 of the session above)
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

#[test]
fn no_feature_begun_or_only_the_gms_box_passes() {
    let (_dir, c, tr) = world("none", "no");
    std::fs::write(
        c.join("specs/385-x/tasks.md"),
        "- [x] T02 done\n- [ ] GM review (make gm-reviewed F=385)\n",
    )
    .unwrap();
    assert_eq!(said(&c, &tr), None);
    std::fs::write(common(&c).join("task-starts.jsonl"), "{\"utc\": \"x\"}\n").unwrap();
    assert_eq!(said(&c, &tr), None);
    std::fs::remove_file(common(&c).join("task-starts.jsonl")).unwrap();
    assert_eq!(said(&c, &tr), None);
    assert_eq!(verdict(&c, "/no/such/transcript", false).unwrap(), None);
    assert_eq!(open_boxes(TASKS).len(), 2);
}

/// 451 T359: a start undone by `make task-unstart` is no start - with one left the feature is still begun, with none it is not, and
/// the turn ends unasked.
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

#[test]
fn a_read_error_lets_the_turn_end_recorded() {
    let (_dir, c, tr) = world("error", "no");
    std::fs::write(c.join("specs/385-x/tasks.md"), [0xff_u8, 0xfe]).unwrap();
    let e = Event {
        name: "Stop".to_owned(),
        input: json!({"cwd": c, "transcript_path": tr}),
    };
    let session = Session::from_input(&e.input);
    assert!(verdict(&c, "", false).is_err());
    assert!(judge(&e, &session, Some(c.to_string_lossy().into_owned())).is_empty());
    std::fs::write(c.join("specs/385-x/tasks.md"), TASKS).unwrap();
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

/// T28's own line, which quotes `[perf]` in its prose: a performance task by its tag alone (feature 451 FR-013).
const T28: &str = "[perf] Performance work goes first (FR-013, the GM 2026-11-20): a [perf] tag or PERF=1 marks a task";

#[test]
fn performance_work_is_its_tag_after_the_id_or_the_checklist_perf_1_writes() {
    assert!(performance("T28", T28, ""));
    assert!(performance("T03", "[P] [US1] [perf] x", ""));
    assert!(performance("T03", "[perf]", ""));
    // a tag quoted in prose, a word that only starts with it, or a tag after the title's first words is no mark
    assert!(!performance("T05", "a [perf] tag quoted in the title", ""));
    assert!(!performance("T05", "[perf-ish] x", ""));
    assert!(!performance("T05", "[P] x [perf]", ""));
    // 461 T222: a moved task's leading `(<feature> T<n>)` stands before its tags (462's `- [ ] T509 (451 T509) [perf] ...`, T22)
    assert!(performance(
        "T509",
        "(451 T509) [perf] [benefit: 0.1 min/day, GUESS] x",
        ""
    ));
    assert!(performance(
        "T22",
        "(451 T22) [perf] (waits: a day) The close",
        ""
    ));
    assert!(performance("T09", "(451 T9) [bugfix] [perf] x", ""));
    // only that one form: other prose in parentheses, or the tag after the title's first words, is still no mark
    assert!(!performance("T05", "(waits: T02) [perf] x", ""));
    assert!(!performance("T05", "(451 T509) x [perf]", ""));
    assert!(!performance("T05", "(451 T509)[perf] x", ""));
    // `make task-add ... PERF=1`'s mark: the section's checklist heading, its own id's alone
    let plan = "### T07 (why)\n\n### T07 Performance checklist (docs/process/performance-checklist.md - prompts)\n";
    assert!(performance("T07", "the title", plan));
    assert!(!performance("T70", "the title", plan));
    assert!(!performance("T0", "the title", plan));
}

/// A second feature started in the clone: its tasks, its start, its status.
fn second(c: &Path, tasks: &str, utc: &str, status: &str) {
    std::fs::create_dir_all(c.join("specs/386-y")).unwrap();
    std::fs::write(c.join("specs/386-y/tasks.md"), tasks).unwrap();
    std::fs::write(
        c.join("specs/386-y/spec.md"),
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

/// The scheduling policy's class pick ([`policy_pick`], 461 T104) for the clone `c`, `prefer` the feature the turn worked, as an open task.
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
    std::fs::write(
        c.join("specs/385-x/tasks.md"),
        "- [ ] T02 the next thing\n- [ ] T03 [perf] the faster gate\n",
    )
    .unwrap();
    let text = said(&c, &tr).unwrap();
    let named = text.contains("[perf] the faster gate: make task-start F=385 T=T03)");
    assert!(named, "{text}");
    assert!(!text.contains("T02 the next thing"), "{text}");
    // PERF=1's checklist marks T02, the first in the list
    std::fs::write(
        c.join("specs/385-x/plan.md"),
        "### T02 Performance checklist (prompts)\n",
    )
    .unwrap();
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
        Some(open("386-y", "T04", "[perf] split the suite"))
    );
    // a feature a ruling holds offers none (451 T183), preferred or not: the policy ranks the work a free builder could take, and a hold
    // holds new work (461 T94's reading; its own start is held by its plan hold first)
    let hold = r#"{"trigger": "ask:set-down-386-talk", "ruling": "continue", "what": "386 starts no new task.", "utc": "2026-11-23T14:42:15Z"}"#;
    std::fs::write(c.join("specs/386-y/arbiter.jsonl"), format!("{hold}\n")).unwrap();
    assert_eq!(next(&c, "385-x"), None);
    assert_eq!(next(&c, "386-y"), None);
    std::fs::remove_file(c.join("specs/386-y/arbiter.jsonl")).unwrap();
    // the feature preferred first, then the most recent start
    std::fs::write(
        c.join("specs/385-x/tasks.md"),
        "- [ ] T02 [perf] mine first\n",
    )
    .unwrap();
    assert_eq!(
        next(&c, "385-x"),
        Some(open("385-x", "T02", "[perf] mine first"))
    );
    std::fs::write(c.join("specs/385-x/tasks.md"), TASKS).unwrap();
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
        Some(open("386-y", "T04", "[perf] split the suite"))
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

/// 451 T313's round-3 ruling (T421): every open performance task of every active feature, the waiting ones too, a held feature and
/// a parked stage's task left out, the preferred feature first; PERF=1's heading read from the plan's headings alone.
#[test]
fn every_open_performance_task_of_every_active_feature_is_listed() {
    let (_dir, c, _tr) = world("perf-all", "no");
    let git = common(&c);
    std::fs::write(
        c.join("specs/385-x/tasks.md"),
        "- [ ] T02 [perf] (waits: a full day after T03 lands) the close\n- [ ] T03 later\n- [ ] T05 [perf] phase: homesteads, parked\n- [ ] T06 the checklist one\n",
    )
    .unwrap();
    std::fs::write(
        c.join("specs/385-x/plan.md"),
        "## a\n### T06 Performance checklist (prompts)\ntext ### T03 Performance checklist\n",
    )
    .unwrap();
    std::fs::create_dir_all(c.join("rust/parked/src")).unwrap();
    std::fs::write(c.join("rust/parked/src/homesteads.rs"), "").unwrap();
    second(
        &c,
        "- [ ] T04 [perf] split the suite\n",
        "2026-10-18T22:00:00Z",
        "Draft",
    );
    let ids = |prefer: &str| -> Vec<String> {
        super::open_performance(&c, &git, prefer)
            .unwrap()
            .iter()
            .map(|t| format!("{} {}", t.feature, t.id))
            .collect()
    };
    // the latest start first (385-x at 23:00), its waiting T02 listed; 386-y's after
    assert_eq!(ids(""), vec!["385-x T02", "385-x T06", "386-y T04"]);
    assert_eq!(ids("386-y"), vec!["386-y T04", "385-x T02", "385-x T06"]);
    // a held feature offers none unless preferred
    let hold = r#"{"trigger": "ask:set-down-386-talk", "ruling": "continue", "what": "386 starts no new task.", "utc": "2026-11-23T14:42:15Z"}"#;
    std::fs::write(c.join("specs/386-y/arbiter.jsonl"), format!("{hold}\n")).unwrap();
    assert_eq!(ids(""), vec!["385-x T02", "385-x T06"]);
    assert_eq!(ids("386-y"), vec!["386-y T04", "385-x T02", "385-x T06"]);
    // no plan, and a feature with no open box
    std::fs::remove_file(c.join("specs/385-x/plan.md")).unwrap();
    std::fs::write(c.join("specs/385-x/tasks.md"), "- [x] T01 done\n").unwrap();
    assert!(ids("").is_empty());
    assert!(ids("999-gone").is_empty());
    std::fs::write(git.join("task-starts.jsonl"), [0xff_u8]).unwrap();
    assert!(super::open_performance(&c, &git, "").is_err());
}

/// 461 T104 (its plan review, round 1): a log, a tasks.md or a plan.md the walk of the active features cannot read is an error the
/// pick says - never a pick passed over in silence - and the Stop names it beside the feature's own next box.
#[test]
fn the_policy_pick_s_read_errors_are_errors_the_stop_says() {
    let (_dir, c, tr) = world("perf-error", "no");
    let git = common(&c);
    let pick = || policy_pick(&git, "385-x");
    std::fs::write(c.join("specs/385-x/tasks.md"), "- [ ] T02 [perf] x\n").unwrap();
    assert!(next(&c, "385-x").is_some());
    std::fs::write(c.join("specs/385-x/plan.md"), [0xff_u8]).unwrap();
    assert!(pick().is_err());
    let text = said(&c, &tr).unwrap();
    let ok = text.contains("start the next (the scheduling policy's pick could not be read: ");
    assert!(ok, "{text}");
    assert!(text.contains("plan.md: "), "{text}");
    let named = text.contains("; T02 [perf] x: make task-start F=385 T=T02)");
    assert!(named, "{text}");
    std::fs::remove_file(c.join("specs/385-x/plan.md")).unwrap();
    std::fs::write(c.join("specs/385-x/tasks.md"), [0xff_u8]).unwrap();
    assert!(pick().is_err());
    std::fs::write(c.join("specs/385-x/tasks.md"), "- [ ] T02 [perf] x\n").unwrap();
    std::fs::write(git.join("set-downs.jsonl"), [0xff_u8]).unwrap();
    assert!(pick().is_err());
    assert!(super::policy_departure(&git, "385-x", &[]).is_err());
    std::fs::remove_file(git.join("set-downs.jsonl")).unwrap();
    std::fs::write(git.join("task-starts.jsonl"), [0xff_u8]).unwrap();
    assert!(pick().is_err());
}

/// A running agent of the session with its meta file, as Claude Code keeps one beside the transcript.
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

/// 451 T102: A WAIT THE HOOK READS. A task line's `(waits: <when>)` right after its tags holds it from being named next until its wait
/// is met - a full day after the latest landing of the tasks it names (T11 landed twice, T12's line names it by `task` alone, T13
/// landed before the log carried end lines, a refused landing counts for nothing), or a landing - and so does an open task's line saying
/// it `lands before` it; a clause the line only quotes in its prose is no wait. (The free slot read it too until T183's MODE 4, D10.)
#[test]
fn the_next_named_skips_a_task_whose_wait_is_not_met() {
    let (_dir, c, tr) = world("roll-waits", "no");
    let events = c.join("events");
    std::fs::create_dir_all(&events).unwrap();
    crate::env::set("L7R_EVENTS_DIR", &events);
    crate::env::set("L7R_WAITS_NOW", "2026-11-21T20:00:00Z");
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
        format!("- [ ] T04 [perf] (waits: a full day after T11-T13 land) the measured day\n- [{sixth}] T06 [perf] (waits: T07 lands) the seventh's follow-up\n- [ ] T09 a line that quotes a (waits: 2999-01-01) clause in its prose\n- [{seventh}] T07 the landing T06 waits on, which lands before T08\n- [{sixth}] T08 [perf] held by the seventh's line\n- [x] T11 eleven\n- [x] T12 twelve\n- [x] T13 thirteen\n")
    };
    let named = |seventh: &str, sixth: &str, id: &str| {
        std::fs::write(c.join("specs/385-x/tasks.md"), tasks(seventh, sixth)).unwrap();
        let text = said(&c, &tr).unwrap();
        let ok = text.contains(&format!("start the next ({id} "));
        assert!(ok, "{id}: {text}");
    };
    // every performance task waits, and a clause quoted in the prose is no wait
    named(" ", " ", "T09");
    // the seventh landed: its follow-up and the task its line held are free, performance work first
    named("x", " ", "T06");
    // a full day after the latest landing of T11-T13 (T12's, 08:00:27.560Z): not met 0.56 s short of it, met at it
    crate::env::set("L7R_WAITS_NOW", "2026-11-22T08:00:27Z");
    named("x", "x", "T09");
    crate::env::set("L7R_WAITS_NOW", "2026-11-22T08:00:27.560Z");
    named("x", "x", "T04");
    crate::env::unset("L7R_WAITS_NOW");
    crate::env::unset("L7R_EVENTS_DIR");
}

/// 451 T102: ONE RULE, task-start's too. `make task-start`'s performance-first picker ([`policy_pick`], 461 T104) skips a performance task
/// that waits - on a landing (one task, or a range with one open) or on an open task (`after T<n>`) - so the start of other work needs
/// no `PERF_LATER_OK` for it. A bare date is no wait (T102's plan review, D7e: the clock against a typed date would be an escape with
/// no reason recorded), and nor is a clause that does not parse, failing toward a start the session sees named.
#[test]
fn task_start_s_performance_picker_skips_a_waiting_task() {
    let (_dir, c, _tr) = world("perf-waits", "no");
    crate::env::set("L7R_EVENTS_DIR", c.join("events"));
    crate::env::unset("L7R_WAITS_NOW");
    let write = |tasks: &str| std::fs::write(c.join("specs/385-x/tasks.md"), tasks).unwrap();
    let picked = || next(&c, "385-x").map(|t| t.id);
    let tasks = |second: &str| {
        format!("- [{second}] T02 the next thing\n- [ ] T04 [perf] (waits: T02 lands) the second's follow-up\n- [ ] T05 [P] [perf] (waits: T01-T03 land) a range with one open\n- [ ] T06 [perf] a faster gate after T02\n- [ ] T08 [perf] a faster check\n")
    };
    write(&tasks(" "));
    assert_eq!(picked().as_deref(), Some("T08"));
    // the second landed: the first task that waited on it is named
    write(&tasks("x"));
    assert_eq!(picked().as_deref(), Some("T04"));
    write("- [ ] T02 the next thing\n- [ ] T05 [perf] (waits: 2999-01-01) a bare date\n");
    assert_eq!(picked().as_deref(), Some("T05"));
    write("- [ ] T02 the next thing\n- [ ] T05 [perf] (waits: when the GM says) an unread wait\n");
    assert_eq!(picked().as_deref(), Some("T05"));
    // a task ticked with no land line (before the log carried them, 451 T02-T05) landed long ago; no log at all reads as none
    write(
        "- [x] T01 done\n- [ ] T04 [perf] (waits: a full day after T01 lands) the measured day\n",
    );
    assert_eq!(picked().as_deref(), Some("T04"));
    // a full-day wait reads the log, and a log that is not text counts as no wait, the task named (the policy's reading, 461 T104)
    std::fs::create_dir_all(c.join("events")).unwrap();
    std::fs::write(c.join("events/385-x.jsonl"), b"\xff\xfe\n").unwrap();
    assert_eq!(picked().as_deref(), Some("T04"));
    crate::env::unset("L7R_EVENTS_DIR");
}

/// 451 T102: with nothing running, the set-down refusal names the first task that can start - and says none can where every one waits.
#[test]
fn nothing_running_names_the_first_task_that_can_start() {
    let (_dir, c, tr) = world("waits-none", "no");
    crate::env::unset("L7R_WAITS_NOW");
    std::fs::write(
        c.join("specs/385-x/tasks.md"),
        "- [ ] T02 (waits: T03 lands) the third's follow-up\n- [ ] T03 later\n",
    )
    .unwrap();
    let text = said(&c, &tr).unwrap();
    let named = text.contains("(T03 later: make task-start F=385 T=T03)");
    assert!(named, "{text}");
    std::fs::write(
        c.join("specs/385-x/tasks.md"),
        "- [ ] T02 (waits: T03 lands) the third's follow-up\n- [ ] T03 (waits: T02 lands) the second's follow-up\n",
    )
    .unwrap();
    let text = said(&c, &tr).unwrap();
    let none = text.contains("2 open task(s) and nothing is running - none can start yet, each waiting on a day or a landing - set it down: make set-down F=385 WHY=");
    assert!(none, "{text}");
}

/// 449 T244: a parked stage's task is never named as the next; with only those open, the refusal names the GM's
/// ruling and the set-down that takes it - until a row resumes the stage.
#[test]
fn a_parked_stage_s_task_is_never_the_next_and_only_those_left_name_the_ruling() {
    let (_dir, c, tr) = world("parked", "no");
    std::fs::create_dir_all(c.join("rust/parked/src")).unwrap();
    std::fs::write(c.join("rust/parked/src/homesteads.rs"), "").unwrap();
    let tasks = |rest: &str| {
        format!("- [ ] T02 phase: homesteads - every household\n- [ ] T03 [perf] phase: homesteads - faster{rest}\n- [ ] GM review (make gm-reviewed F=385)\n")
    };
    std::fs::write(
        c.join("specs/385-x/tasks.md"),
        tasks("\n- [ ] T04 the port switch"),
    )
    .unwrap();
    let text = said(&c, &tr).unwrap();
    let ok1 = text.contains("start the next (T04 the port switch: make task-start F=385 T=T04)");
    assert!(ok1, "{text}");
    std::fs::write(c.join("specs/385-x/tasks.md"), tasks("")).unwrap();
    let text = said(&c, &tr).unwrap();
    let ok2 = text.contains("every one a parked hamlet stage the GM stops before");
    assert!(ok2, "{text}");
    let ok3 = text.contains("Stop before homesteads, and talk first");
    assert!(ok3, "{text}");
    assert!(text.contains("make set-down F=385 WHY="), "{text}");
    // resumed: the stage's task is work again
    std::fs::write(
        common(&c).join("parked-resumed.jsonl"),
        "{\"stage\": \"homesteads\"}\n",
    )
    .unwrap();
    let text = said(&c, &tr).unwrap();
    assert!(text.contains("start the next (T03 "), "{text}");
}

/// 449 T268: a foreground Agent call's result, as Claude Code writes it (read 2026-11-22 from T197 G2's check session's transcript,
/// `e4a31b0e-...jsonl`, grep -o): its `toolUseResult` opening `"status":"completed"`, the agent's `agentId` after its prompt.
fn foreground(id: &str) -> String {
    format!(
        r#"{{"type":"user","message":{{"role":"user","content":[{{"tool_use_id":"toolu_1","type":"tool_result","content":[{{"type":"text","text":"done"}},{{"type":"text","text":"agentId: {id} (use SendMessage with to: '{id}' to continue this agent)"}}]}}]}},"toolUseResult":{{"status":"completed","prompt":"Check question 0221 from the bundle at /tmp/l7r-check/q/MANIFEST.md.","agentId":"{id}","content":[{{"type":"text","text":"done"}}],"totalDurationMs":1}}}}"#
    )
}

/// 449 T268: A FOREGROUND RESULT IS AN END. The page session's foreground checks were read as launches no notice ever ended, so the turn
/// was refused while nothing ran; a background launch still runs until its notice.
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

/// 449 T268 (the session's note, 2026-11-22): A BUNDLE'S BUILDER IS ONE, FOR ALL ITS TASKS. Its description names its tasks before its
/// colon, or none (`<n> record bundle: ...`) and its prompt's first line names them; an agent whose brief names no task there is no
/// builder.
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

/// 449 T268 (the session's note, 2026-11-22): A TASK THE GM IS ASKED ABOUT WAITS. An open question of the GM-review queue naming the task
/// in its text holds it from being named next, until his answer moves the row on; a cut question, or one whose source alone names a
/// task, holds nothing.
#[test]
fn a_task_an_open_gm_question_names_is_never_the_next() {
    let (_dir, c, tr) = world("gm-wait", "no");
    std::fs::write(
        c.join("specs/385-x/tasks.md"),
        "- [ ] T04 on the GM's answer\n- [ ] T05 five\n- [ ] T06 six\n",
    )
    .unwrap();
    let queue = |status: &str| {
        [
            json!({"kind": "question", "status": status, "question": "One command or two? A MINOR amendment either way (T04).", "source": "385 T05, escalation-check KEEP"}),
            json!({"kind": "question", "status": "cut", "question": "Was T05 right?", "source": "x"}),
            json!({"kind": "decision", "status": "kept", "question": "T05 again", "source": "x"}),
        ]
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n")
    };
    std::fs::write(c.join("specs/385-x/gm-review.jsonl"), queue("kept")).unwrap();
    let text = said(&c, &tr).unwrap();
    let fifth = text.contains("start the next (T05 five: make task-start F=385 T=T05)");
    assert!(fifth, "{text}");
    std::fs::write(c.join("specs/385-x/gm-review.jsonl"), queue("owed")).unwrap();
    let still = said(&c, &tr)
        .unwrap()
        .contains("(T05 five: make task-start F=385 T=T05)");
    assert!(still);
    std::fs::write(c.join("specs/385-x/gm-review.jsonl"), queue("answered")).unwrap();
    let text = said(&c, &tr).unwrap();
    let fourth = text.contains("(T04 on the GM's answer: make task-start F=385 T=T04)");
    assert!(fourth, "{text}");
}

mod briefs;
mod idle;
mod kept;
mod late_notice;
mod live;
mod repeats;
mod stalls;

/// 461 T104 (US6, FR-011): the Stop's start-the-next asks the scheduling policy's one reader - a process bugfix (`[bugfix]`) is named
/// first as performance work is, with its start command.
#[test]
fn the_stop_names_the_scheduling_policy_s_class_pick_a_bugfix_too() {
    let (_dir, c, tr) = world("sched-bugfix", "no");
    std::fs::write(
        c.join("specs/385-x/tasks.md"),
        "- [ ] T02 the next thing\n- [ ] T03 [bugfix] the wrong count\n",
    )
    .unwrap();
    let text = said(&c, &tr).unwrap();
    let named = text.contains("start the next (T03 [bugfix] the wrong count: ");
    assert!(named, "{text}");
    assert!(text.contains("make task-start F=385 T=T03)"), "{text}");
}

/// 461 T104: ONE PICK, task-start's too. What the Stop names, `make task-start` takes ([`super::policy_departure`] names no departure
/// for the pick itself, nor for work of its class and form); a start of no class is a departure naming that pick; and with no class
/// work that can start there is none to depart from.
#[test]
fn the_stop_s_pick_is_a_start_the_policy_takes_and_a_classless_start_departs_from_it() {
    let (_dir, c, _tr) = world("sched-one", "no");
    let git = common(&c);
    let boxes = "- [ ] T02 the next thing\n- [ ] T03 [bugfix] the wrong count\n- [ ] T04 [bugfix] another\n";
    std::fs::write(c.join("specs/385-x/tasks.md"), boxes).unwrap();
    let ask = |ids: &[&str]| -> Vec<String> { ids.iter().map(|t| (*t).to_owned()).collect() };
    let p = policy_pick(&git, "385-x").unwrap().unwrap();
    assert_eq!(
        (p.key.as_str(), p.tasks.join(",")),
        ("385", "T03".to_owned())
    );
    // GUARD_EDIT_OK: feature 461 T111 - the start asks task ids, each member's class read from its box by the policy
    let departs = |a: &[String]| super::policy_departure(&git, "385-x", a).unwrap();
    assert_eq!(departs(&ask(&["T03"])), None);
    assert_eq!(departs(&ask(&["T04"])), None);
    // a bundle is asked by each member: one of no class beside a class task departs (the plan review, round 1)
    assert_eq!(departs(&ask(&["T02", "T04"])), Some(p.clone()));
    assert_eq!(departs(&ask(&["T02"])), Some(p));
    std::fs::write(c.join("specs/385-x/tasks.md"), "- [ ] T02 the next thing\n").unwrap();
    assert_eq!(departs(&ask(&["T02"])), None);
}

/// 461 T104: the landings are read once a ranking - two class tasks waiting a day on one landing are both skipped by one read.
#[test]
fn the_policy_pick_reads_a_feature_s_landings_once_for_every_wait() {
    let (_dir, c, _tr) = world("sched-lands", "no");
    let events = c.join("events");
    std::fs::create_dir_all(&events).unwrap();
    crate::env::set("L7R_EVENTS_DIR", &events);
    crate::env::set("L7R_WAITS_NOW", "2026-11-21T20:00:00Z");
    let land = landed(r#""tasks":["T01"]"#, "2026-11-21T10:00:00Z", true);
    std::fs::write(events.join("385-x.jsonl"), format!("{land}\n")).unwrap();
    let day = "(waits: a full day after T01 lands)";
    let boxes = format!(
        "- [x] T01 done\n- [ ] T04 [perf] {day} a\n- [ ] T05 [perf] {day} b\n- [ ] T06 [perf] c\n"
    );
    std::fs::write(c.join("specs/385-x/tasks.md"), boxes).unwrap();
    assert_eq!(next(&c, "385-x").map(|t| t.id).as_deref(), Some("T06"));
    crate::env::unset("L7R_WAITS_NOW");
    crate::env::unset("L7R_EVENTS_DIR");
}

// GUARD_EDIT_OK: feature 476 T07 - step 11 unit R-G5: the layout case in the develop branch layout alone
/// 463 T007 (unit G5, FR-008), 476 T07: the policy's pick reads the coordinator's tree, never the common directory's parent: the
/// checkout's `.git` registry names the coordinator's tree under its `.worktrees/`, and the tasks there are ranked, not the checkout's.
#[test]
fn the_policy_pick_reads_the_coordinator_s_tree() {
    let (_dir, c, _tr) = world("layout", "no");
    let boxes = "- [ ] T02 the next thing\n- [ ] T03 [bugfix] the wrong count\n";
    std::fs::write(c.join("specs/385-x/tasks.md"), boxes).unwrap();
    // the main checkout's own specs/ is main's, with nothing open
    let m = c.parent().unwrap().parent().unwrap();
    std::fs::create_dir_all(m.join("specs/385-x")).unwrap();
    std::fs::write(m.join("specs/385-x/tasks.md"), "- [x] T02 the next thing\n").unwrap();
    let common = common(&c);
    let pick = policy_pick(&common, "385-x").unwrap().unwrap();
    assert_eq!(
        (pick.tasks.join(","), pick.title),
        ("T03".to_owned(), "[bugfix] the wrong count".to_owned())
    );
    let departs = super::policy_departure(&common, "385-x", &["T02".to_owned()]).unwrap();
    assert_eq!(departs.map(|p| p.tasks.join(",")).as_deref(), Some("T03"));
}
