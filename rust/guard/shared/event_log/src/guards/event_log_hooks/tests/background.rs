// A background run's start and end, both in the log: `bg` on its launch's `PostToolUse`, a `BgEnd` line from the completion notice,
// and `inflight` on every `Stop` and `SubagentStop`.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::{append, append_row_in};
use super::{last_line, none, Builders};

// A shell's completion notice in the form the harness writes it, its launching call and its summary given.
fn shell_notice(tool_use: &str, summary: &str) -> String {
    format!(
        "<task-notification>\n<task-id>bx2d0japp</task-id>\n<tool-use-id>{tool_use}</tool-use-id>\n\
         <output-file>/tmp/claude-1000/-diagram/c6fd72d1/tasks/bx2d0japp.output</output-file>\n<status>completed</status>\n\
         <summary>{summary}</summary>\n</task-notification>"
    )
}

// An agent's notice, which names its launching call's `<tool-use-id>` too, as most agents' notices do.
fn agent_notice(tool_use: &str) -> String {
    format!(
        "<task-notification>\n<task-id>a7edba00fee798166</task-id>\n<tool-use-id>{tool_use}</tool-use-id>\n\
         <output-file>/tmp/x/tasks/a7edba00fee798166.output</output-file>\n<status>completed</status>\n\
         <summary>Agent \"modal-triage 0006\" finished</summary>\n<result>TOUCHES x (exit code 3)\n\
         <tool-use-id>toolu_quoted</tool-use-id>\nBackground command \"y\" completed (exit code 4)</result>\n\
         <usage><subagent_tokens>2</subagent_tokens><tool_uses>1</tool_uses><duration_ms>9</duration_ms></usage>\n</task-notification>"
    )
}

impl Builders {
    fn prompt(&self, text: &str) -> Value {
        json!({"hook_event_name": "UserPromptSubmit", "cwd": self.cwd, "transcript_path": self.transcript, "prompt": text})
    }

    fn log(&self, feature: &str) -> PathBuf {
        std::fs::canonicalize(&*self.d)
            .unwrap()
            .join(".git/l7r-events")
            .join(format!("{feature}.jsonl"))
    }
}

fn rows(log: &Path) -> Vec<Value> {
    std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn ends(log: &Path) -> Vec<Value> {
    rows(log)
        .into_iter()
        .filter(|r| r["ev"] == "BgEnd")
        .collect()
}

// A shell's notice writes a `BgEnd` beside its launch, in the log of the launch's feature and not of feature.json's, with the
// launching call's id, the run's id, its status and exit code, and the launch's `make`, `cat`, `task` and start (`t0`). The
// prompt's own line is written too.
// Asserts HOOK_EVENTS_LOGGED.other_lines_kept.
#[test]
fn a_shell_notice_writes_its_end_beside_its_launch() {
    let b = Builders::new("bg-shell");
    let mut launch = b.bash(None, "make static F=451", "PreToolUse");
    launch["tool_use_id"] = json!("toolu_01Rw");
    append(&launch, "2026-11-20T09:00:00.000Z", &b.d, &none).unwrap();
    let mut back = b.bash(None, "make static F=451", "PostToolUse");
    back["tool_use_id"] = json!("toolu_01Rw");
    back["tool_input"]["run_in_background"] = json!(true);
    back["tool_response"] = json!({"backgroundTaskId": "bx2d0japp"});
    append(&back, "2026-11-20T09:00:01.000Z", &b.d, &none).unwrap();
    assert_eq!(last_line(&b.log("451-a"))["bg"], json!("bx2d0japp"));
    let notice = shell_notice(
        "toolu_01Rw",
        "Background command \"Run the prepass sweep\" completed (exit code -1)",
    );
    append(&b.prompt(&notice), "2026-11-20T09:05:00.000Z", &b.d, &none).unwrap();
    // the prompt's own line goes where any main session's line does: here feature.json's feature, marked
    let prompt = last_line(&b.log("449-b"));
    assert_eq!(
        (&prompt["ev"], &prompt["gm"]),
        (&json!("UserPromptSubmit"), &json!(false))
    );
    let end = ends(&b.log("451-a"));
    assert_eq!(end.len(), 1, "{end:?}");
    let e = &end[0];
    for (k, want) in [
        ("t", json!("2026-11-20T09:05:00.000Z")),
        ("id", json!("toolu_01Rw")),
        ("bg", json!("bx2d0japp")),
        ("status", json!("completed")),
        ("exit", json!(-1)),
        ("make", json!("static")),
        ("cat", json!("tests")),
        ("task", json!("T26")),
        ("t0", json!("2026-11-20T09:00:00.000Z")),
    ] {
        assert_eq!(e[k], want, "{k}: {e}");
    }
    assert!(e.get("fallback").is_none(), "{e}");
    assert!(ends(&b.log("449-b")).is_empty());
    // a launch filed by feature.json's guess: its end beside it, the mark copied
    let mut guessed = b.bash(None, "make done", "PreToolUse");
    guessed["tool_use_id"] = json!("toolu_guess");
    append(&guessed, "T0", &b.d, &none).unwrap();
    let notice = shell_notice(
        "toolu_guess",
        "Background command \"gate\" completed (exit code 0)",
    );
    append(&b.prompt(&notice), "T1", &b.d, &none).unwrap();
    let e = ends(&b.log("449-b")).pop().unwrap();
    assert_eq!(
        (&e["make"], &e["t0"], &e["fallback"]),
        (&json!("done"), &json!("T0"), &json!(true))
    );
}

// Every form of a notice's summary. The exit code is the last `exit code N`, since the description quoted before it is free text;
// there is none where the run was stopped or the session ended.
// Asserts HOOK_EVENTS_LOGGED.other_lines_kept.
#[test]
fn each_exit_form_is_read_and_a_launch_not_logged_ends_beside_the_prompt() {
    let b = Builders::new("bg-forms");
    for (summary, status, want) in [
        (
            "Background command \"make done\" failed with exit code 2",
            "failed",
            Some(2),
        ),
        (
            "Background command \"grep x\" completed (exit code 1: No matches found)",
            "completed",
            Some(1),
        ),
        (
            "Background command \"echo exit code 9\" completed (exit code 0)",
            "completed",
            Some(0),
        ),
        (
            "Background command \"sleep 900\" was stopped after reaching its background time limit",
            "killed",
            None,
        ),
        (
            "Background shell command didn't finish before the previous session ended",
            "killed",
            None,
        ),
        // a workflow and a Monitor are background runs that a session waits on too, and their notices name their launch: each has
        // an end
        (
            "Dynamic workflow \"check-wave\" completed",
            "completed",
            None,
        ),
        ("Monitor \"the gate's log\" stream ended", "completed", None),
    ] {
        let notice = shell_notice("toolu_unlogged", summary)
            .replace("completed</status>", &format!("{status}</status>"));
        append(&b.prompt(&notice), "T", &b.d, &none).unwrap();
        // no launch line in any log: the end goes beside the prompt, under its feature and task, and copies nothing
        let e = ends(&b.log("449-b")).pop().unwrap();
        assert_eq!(e["status"], json!(status), "{summary}");
        assert_eq!(e.get("exit").and_then(Value::as_i64), want, "{summary}");
        assert_eq!((&e["task"], &e["fallback"]), (&json!("T236"), &json!(true)));
        assert!(e.get("make").is_none() && e.get("t0").is_none(), "{e}");
    }
    assert_eq!(ends(&b.log("449-b")).len(), 7);
}

// An agent's notice writes no end, though it names its launching call: its `SubagentStop` is its end. Nor is one written for a
// notice quoted inside an agent's `<result>`, a notice whose launch was an Agent call, a prompt the GM typed that quotes a notice,
// or a notice that names no launching call (a Monitor's event).
// Asserts HOOK_EVENTS_LOGGED.other_lines_kept.
#[test]
fn an_agent_notice_and_a_quoted_one_write_none() {
    let b = Builders::new("bg-agent");
    let mut launch = json!({"hook_event_name": "PreToolUse", "cwd": b.cwd, "tool_name": "Agent", "tool_use_id": "toolu_agent",
        "tool_input": {"description": "451 T26: x", "prompt": "x", "run_in_background": true}});
    append(&launch, "T", &b.d, &none).unwrap();
    launch["hook_event_name"] = json!("PostToolUse");
    append(&launch, "T", &b.d, &none).unwrap();
    let shell_summary = "Background command \"x\" completed (exit code 0)";
    for prompt in [
        agent_notice("toolu_agent"),
        agent_notice("toolu_other"),
        shell_notice("toolu_agent", shell_summary),
        format!("why did this fail?\n{}", shell_notice("toolu_x", shell_summary)),
        "<task-notification>\n<task-id>bwf1</task-id>\n<summary>Monitor event: \"x\"</summary>\n</task-notification>".to_owned(),
    ] {
        append(&b.prompt(&prompt), "T", &b.d, &none).unwrap();
    }
    for f in ["449-b", "451-a"] {
        assert!(ends(&b.log(f)).is_empty(), "{f}");
    }
    assert_eq!(
        rows(&b.log("449-b"))
            .iter()
            .filter(|r| r["ev"] == "UserPromptSubmit")
            .count(),
        5
    );
}

// Every `Stop` and `SubagentStop` names the background runs still going, each by its id and type, and a shell's by its make target
// too. An empty list is written; a payload with no list writes no field.
// Asserts HOOK_EVENTS_LOGGED.line_fields.
#[test]
fn a_stop_names_the_runs_in_flight() {
    let b = Builders::new("bg-inflight");
    let stop = json!({"hook_event_name": "Stop", "cwd": b.cwd, "background_tasks": [
        {"id": "bx1", "type": "shell", "status": "running", "description": "the gate", "command": "timeout 900 make done > /tmp/d.log 2>&1"},
        {"id": "a77", "type": "subagent", "status": "running", "description": "451 T05: phases"},
    ]});
    let log = append(&stop, "T", &b.d, &none).unwrap();
    assert_eq!(
        last_line(&log)["inflight"],
        json!([{"id": "bx1", "type": "shell", "make": "done"}, {"id": "a77", "type": "subagent"}])
    );
    let sub = json!({"hook_event_name": "SubagentStop", "cwd": b.cwd, "transcript_path": b.transcript, "agent_id": "a451",
        "agent_type": "general-purpose", "background_tasks": [{"id": "bx2", "type": "shell", "command": "ls"}]});
    let log = append(&sub, "T", &b.d, &none).unwrap();
    assert_eq!(
        last_line(&log)["inflight"],
        json!([{"id": "bx2", "type": "shell"}])
    );
    let idle = json!({"hook_event_name": "Stop", "cwd": b.cwd, "background_tasks": []});
    let log = append(&idle, "T", &b.d, &none).unwrap();
    assert_eq!(last_line(&log)["inflight"], json!([]));
    let old = json!({"hook_event_name": "Stop", "cwd": b.cwd});
    let log = append(&old, "T", &b.d, &none).unwrap();
    assert!(last_line(&log).get("inflight").is_none());
}

// `append_row`, by which a gate tool writes a line in its own process: filed by the task it carries as a hook's line is, stamped
// now and given the session's id from `CLAUDE_CODE_SESSION_ID` where it has neither, and under `L7R_EVENTS_DIR` where that is set.
// A row that names no event writes nothing.
// Asserts HOOK_EVENTS_LOGGED.other_lines_kept.
#[test]
fn a_gate_tools_row_is_filed_stamped_and_named_by_its_session() {
    let b = Builders::new("bg-append-row");
    let env = |k: &str| (k == "CLAUDE_CODE_SESSION_ID").then(|| "s9".to_owned());
    let phase = |task: Option<&str>| {
        let mut row = serde_json::Map::new();
        row.insert("ev".into(), json!("Phase"));
        row.insert("step".into(), json!("build"));
        if let Some(t) = task {
            row.insert("task".into(), json!(t));
        }
        row
    };
    let log = append_row_in(
        &b.d,
        None,
        phase(Some("T03")),
        "2026-11-20T09:00:00.000Z",
        &env,
    )
    .unwrap();
    assert!(log.ends_with("451-a.jsonl"), "{}", log.display());
    let row = last_line(&log);
    assert_eq!(
        (&row["t"], &row["sid"], &row["task"], row.get("fallback")),
        (
            &json!("2026-11-20T09:00:00.000Z"),
            &json!("s9"),
            &json!("T03"),
            None
        )
    );
    // its own `t` and `sid` are kept; a row that names no task goes to the session's feature and its last started task, marked
    let mut own = phase(None);
    own.insert("t".into(), json!("X"));
    own.insert("sid".into(), json!("s1"));
    let log = append_row_in(&b.d, None, own, "T", &none).unwrap();
    assert!(log.ends_with("449-b.jsonl"), "{}", log.display());
    let row = last_line(&log);
    assert_eq!(
        (&row["t"], &row["sid"], &row["task"], &row["fallback"]),
        (&json!("X"), &json!("s1"), &json!("T236"), &json!(true))
    );
    let row = last_line(&append_row_in(&b.d, None, phase(None), "T", &none).unwrap());
    assert_eq!(row["sid"], json!(""));
    let mut blank = phase(None);
    blank.insert("ev".into(), json!(""));
    assert!(append_row_in(&b.d, None, blank, "T", &env).is_none());
    assert!(append_row_in(&b.d, None, serde_json::Map::new(), "T", &env).is_none());
    let to = b.d.join("events");
    let elsewhere = |k: &str| (k == "L7R_EVENTS_DIR").then(|| to.to_string_lossy().into_owned());
    assert_eq!(
        append_row_in(&b.d, None, phase(Some("T03")), "T", &elsewhere).unwrap(),
        to.join("451-a.jsonl")
    );
    // the public door: the process's own clock and environment
    let row = last_line(&super::super::append_row(&b.d, phase(Some("T03"))).unwrap());
    assert!(row["t"].as_str().unwrap().ends_with('Z'), "{row}");
}

// A row whose feature the tool names, as a landing does by its `F=`, is filed in that feature's log whatever its task's starts say,
// since the task may never have been started in this clone; its task is kept and it is not marked. A word that names no one feature
// leaves the row to be filed as any other.
// Asserts HOOK_EVENTS_LOGGED.other_lines_kept.
#[test]
fn a_gate_tools_row_names_its_feature() {
    let b = Builders::new("bg-append-row-for");
    let row = |task: &str| {
        let mut row = serde_json::Map::new();
        row.insert("ev".into(), json!("Phase"));
        row.insert("task".into(), json!(task));
        row
    };
    // T99 was never started anywhere: by itself it would be filed under feature.json's 449-b, marked
    let log = append_row_in(&b.d, Some("450-c"), row("T99"), "T", &none).unwrap();
    assert!(log.ends_with("450-c.jsonl"), "{}", log.display());
    let line = last_line(&log);
    assert_eq!((&line["task"], line.get("fallback")), (&json!("T99"), None));
    // the number alone names its one directory; T03, started in 451-a, still goes where the tool says
    let log = append_row_in(&b.d, Some("449"), row("T03"), "T", &none).unwrap();
    assert!(log.ends_with("449-b.jsonl"), "{}", log.display());
    // a word that names no feature: filed as any other row, T03 by its start
    let log = append_row_in(&b.d, Some("7"), row("T03"), "T", &none).unwrap();
    assert!(log.ends_with("451-a.jsonl"), "{}", log.display());
    // a blank word names nothing, not `specs/` itself
    let log = append_row_in(&b.d, Some(" "), row("T03"), "T", &none).unwrap();
    assert!(log.ends_with("451-a.jsonl"), "{}", log.display());
    // the public door
    assert!(super::super::append_row_for(&b.d, "450-c", row("T99"))
        .unwrap()
        .ends_with("450-c.jsonl"));
}
