//! 470 T33: a background `make lane-wait` of the clone that the transcript says still runs passes the lane rule, `/proc` empty.

use std::path::Path;

use serde_json::{json, Value};

use super::super::{judge_lane, Lane};
use super::launched;
use crate::shared::tempdir::TempDir;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The Bash call's record, as the harness writes it: the assistant's `tool_use`, its working directory `cwd`.
fn call(id: &str, command: &str, background: bool, cwd: &Path) -> String {
    json!({"type": "assistant", "cwd": cwd, "message": {"role": "assistant", "content": [
        {"type": "tool_use", "id": id, "name": "Bash",
         "input": {"command": command, "description": "Wait on the lane", "run_in_background": background}}
    ]}})
    .to_string()
}

/// Its background result, the task's id in `toolUseResult`.
fn result(id: &str, task: &str) -> String {
    json!({"type": "user", "message": {"role": "user", "content": [
        {"tool_use_id": id, "type": "tool_result", "content": format!("Command running in background with ID: {task}.")}
    ]}, "toolUseResult": {"stdout": "", "stderr": "", "backgroundTaskId": task}})
    .to_string()
}

/// The task's completion notice.
fn notice(task: &str) -> String {
    json!({"type": "queue-operation", "operation": "enqueue", "content": format!(
        "<task-notification>\n<task-id>{task}</task-id>\n<status>completed</status>\n<summary>Background command completed (exit code 0)</summary>\n</task-notification>"
    )})
    .to_string()
}

fn stop_in(transcript: &Path) -> Value {
    json!({"hook_event_name": "Stop", "last_assistant_message": "done", "transcript_path": transcript})
}

/// RED FIRST (470 T33): the lane holds an open batch, `/proc` shows no wait (it has just exited), and the transcript holds the
/// background `make -C <clone> -s lane-wait 2>&1 | tail -3` with no notice yet - the Stop passes; with its notice, it is held.
#[test]
fn a_background_lane_wait_with_no_notice_yet_passes_the_lane_rule() {
    let dir = TempDir::new("guard-pool-idle-launched");
    let clone = dir.join("c");
    let batch = json!({"event": "batch", "batch": "470-1", "changes": ["abcdef1"]});
    put(
        &clone.join(".git/l7r-lane/lane.jsonl"),
        &format!("{batch}\n"),
    );
    let proc = dir.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    let transcript = dir.join("t.jsonl");
    let command = format!("make -C {} -s lane-wait 2>&1 | tail -3", clone.display());
    let launch = format!(
        "{}\n{}\n",
        call("toolu_1", &command, true, Path::new("/elsewhere")),
        result("toolu_1", "bdiqxf6em")
    );
    put(&transcript, &launch);
    assert_eq!(
        judge_lane(&stop_in(&transcript), Some(&clone), &proc),
        Lane::Quiet
    );
    put(&transcript, &format!("{launch}{}\n", notice("bdiqxf6em")));
    assert!(matches!(
        judge_lane(&stop_in(&transcript), Some(&clone), &proc),
        Lane::Held { .. }
    ));
}

/// Which calls count: the clone's wait by `-C` or by the record's working directory (or a `cd` before it), in the background, its
/// result's task with no notice; never another clone's, a foreground call, another target, or a call with no background result.
#[test]
fn only_a_running_background_wait_of_this_clone_counts() {
    let dir = TempDir::new("guard-pool-idle-launched-which");
    let clone = dir.join("c");
    let t = dir.join("t.jsonl");
    let c = clone.display();
    let here = clone.join("sub");
    let there = Path::new("/elsewhere");
    let one = |command: &str, background: bool, cwd: &Path| {
        format!(
            "{}\n{}\n",
            call("toolu_9", command, background, cwd),
            result("toolu_9", "b9")
        )
    };
    for (text, want) in [
        (
            one(
                &format!("make -C {c} -s lane-wait 2>&1 | tail -3"),
                true,
                there,
            ),
            true,
        ),
        (
            one(&format!("make -s --directory {c} lane-wait"), true, there),
            true,
        ),
        (one("make lane-wait", true, &here), true),
        (
            one("L7R_X=1 make -s lane-wait > /dev/null", true, &here),
            true,
        ),
        (one(&format!("cd {c} && make lane-wait"), true, there), true),
        (one("make -C sub lane-wait", true, &clone), true),
        (one("make -C /other lane-wait", true, &here), false),
        (one("make lane-wait", true, there), false),
        // a command its quotes leave unparsed runs no wait it can name
        (one("make lane-wait 'unclosed", true, &here), false),
        (one(&format!("make -C {c} lane-wait"), false, there), false),
        (one(&format!("make -C {c} static"), true, there), false),
        (
            one(&format!("make -C {c} lane-wait lane-status"), true, there),
            false,
        ),
        (
            format!(
                "{}\n",
                call("toolu_9", &format!("make -C {c} lane-wait"), true, there)
            ),
            false,
        ),
        (
            format!(
                "{}{}\n",
                one(&format!("make -C {c} lane-wait"), true, there),
                notice("b9")
            ),
            false,
        ),
    ] {
        put(&t, &text);
        assert_eq!(launched(&t, &clone), want, "{text}");
    }
    // a blob's re-emitted copy of a call is not read, and no transcript at all is no wait
    let blob = json!({"type": "api-request-blob", "message": {"role": "assistant", "content": [
        {"type": "tool_use", "id": "toolu_9", "name": "Bash", "input": {"command": "make lane-wait", "run_in_background": true}}
    ]}, "cwd": here});
    put(&t, &format!("{blob}\n{}\n", result("toolu_9", "b9")));
    assert!(!launched(&t, &clone));
    assert!(!launched(&dir.join("none.jsonl"), &clone));
}

#[test]
fn a_brief_make_is_make_with_builder_brief_its_one_target() {
    let argv = |s: &str| s.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
    assert!(super::brief_make(&argv("make -s builder-brief T=T1 F=477")));
    assert!(super::brief_make(&argv("/usr/bin/make builder-brief")));
    assert!(!super::brief_make(&argv("make builder-brief lane-wait")));
    assert!(!super::brief_make(&argv("cargo builder-brief")));
    // no words at all is no make
    assert!(!super::brief_make(&[]));
}
