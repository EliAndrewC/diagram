//! A background run listed only while it is live (471 T07): a builder's run whose end is read after the moment is still listed, and
//! one no stop line of its session names in flight any more - a shell that died with no notice - is not.

use super::*;

/// Builder `xxxxxxxx1` of T1 with a background `make builder-checks` launched at 20:28; `extra` lines after it.
fn shells(tag: &str, extra: &[Value], queued: Option<&str>) -> l7r_shared::tempdir::TempDir {
    let d = crate::checks::scratch(tag);
    let mut lines = vec![
        agent(
            "SubagentStart",
            "10:00",
            "xxxxxxxx1",
            "general-purpose",
            "T1",
        ),
        with(
            call("PreToolUse", "28:00", "Bash", "toolu_bg", "xxxxxxxx1", "T1"),
            &json!({"make": "builder-checks"}),
        ),
        with(
            call(
                "PostToolUse",
                "28:01",
                "Bash",
                "toolu_bg",
                "xxxxxxxx1",
                "T1",
            ),
            &json!({"make": "builder-checks", "bg": "bgx"}),
        ),
    ];
    lines.extend_from_slice(extra);
    put(&d, "root/.git/l7r-events/451-x.jsonl", &lines);
    crate::layout_world::coordinator_of(&d.join("root"));
    if let Some(t) = queued {
        let note = json!({"type": "attachment", "agentId": "xxxxxxxx1", "timestamp": at(t), "attachment": {"type": "queued_command",
            "timestamp": at(t), "prompt": "<task-notification>\n<task-id>bgx</task-id>\n<tool-use-id>toolu_bg</tool-use-id>\n</task-notification>"}});
        put(&d, "home/p/s/subagents/agent-xxxxxxxx1.jsonl", &[note]);
    }
    d
}

fn steps(d: &Path) -> Vec<String> {
    seen(d).blocks[0].steps.clone()
}

const IDLE: &str = "xxxxxxxx now: a model turn, 2.0 min since its last call ended";
const BOTH: &str = "xxxxxxxx now: a model turn, 2.0 min since its last call ended; and make builder-checks in the background, 2.0 min in; no phase of it has finished";

#[test]
fn a_background_run_whose_end_is_read_after_the_moment_is_listed() {
    // its notice queued at 20:30:05, after the view's 20:30:00: the run was live at the moment
    let d = shells("task-progress-late-end", &[], Some("30:05"));
    assert_eq!(steps(&d), [BOTH]);
    // its notice queued before the moment: ended, not listed
    let d = shells("task-progress-early-end", &[], Some("29:00"));
    assert_eq!(steps(&d), [IDLE]);
}

#[test]
fn a_background_run_no_stop_line_names_in_flight_is_not_listed() {
    let stop = |ev: &str, named: &[&str]| {
        let list: Vec<Value> = named
            .iter()
            .map(|id| json!({"id": id, "type": "shell"}))
            .collect();
        json!({"t": at("29:00"), "sid": "s", "ev": ev, "aid": "other0000", "inflight": list})
    };
    // the session's Stop after its launch does not name it: it died with no notice
    let d = shells(
        "task-progress-dead-shell",
        &[stop("Stop", &["xxxxxxxx1"])],
        None,
    );
    assert_eq!(steps(&d), [IDLE]);
    // another agent's SubagentStop lists the session's shells too, and so bounds it
    let d = shells(
        "task-progress-dead-shell-sub",
        &[stop("SubagentStop", &[])],
        None,
    );
    assert_eq!(steps(&d), [IDLE]);
    // named on it: live
    let d = shells(
        "task-progress-live-shell",
        &[stop("SubagentStop", &["bgx"])],
        None,
    );
    assert_eq!(steps(&d), [BOTH]);
    // a stop line with no list cannot say
    let bare = json!({"t": at("29:00"), "sid": "s", "ev": "SubagentStop", "aid": "other0000"});
    let d = shells("task-progress-bare-stop", &[bare], None);
    assert_eq!(steps(&d), [BOTH]);
}
