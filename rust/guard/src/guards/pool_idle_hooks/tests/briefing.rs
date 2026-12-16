// 477 T253: a `make builder-brief` of the session's clone still running - in `/proc`, or a background Bash call of this session's
// transcript with no completion notice yet - is the handout, so the pool rule holds no Stop over the pick it is briefing.
// GUARD_EDIT_OK: feature 477 T253 - a running make builder-brief passes the pool rule, its own module (the file-scale bar)

use std::path::Path;

use serde_json::{json, Value};

use super::{put, world};
use crate::guards::pool_idle_hooks::{judge, refusal, Said, GUARD};
use crate::protocol::{run, Event};

const BRIEF: &str = "make builder-brief T=T3 F=451 KIND=fix CRATE=\"rust/guard\" ENTRY=1";

// A process of the fake `/proc`: its argv (NUL-separated) and working directory.
fn process(proc: &Path, pid: &str, argv: &[&str], cwd: &Path) {
    let at = proc.join(pid);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("cmdline"), format!("{}\0", argv.join("\0"))).unwrap();
    let link = at.join("cwd");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(cwd, &link).unwrap();
}

// The Bash call's record and its background result (the task's id in `toolUseResult`), as the harness writes them.
fn launch(id: &str, command: &str, task: &str, cwd: &Path) -> String {
    let call = json!({"type": "assistant", "cwd": cwd, "message": {"role": "assistant", "content": [
        {"type": "tool_use", "id": id, "name": "Bash", "input": {"command": command, "description": "Brief T3"}}
    ]}});
    let result = json!({"type": "user", "message": {"role": "user", "content": [
        {"tool_use_id": id, "type": "tool_result", "content": format!("Command running in background with ID: {task}.")}
    ]}, "toolUseResult": {"stdout": "", "stderr": "", "backgroundTaskId": task}});
    format!("{call}\n{result}\n")
}

// The task's completion notice.
fn notice(task: &str) -> String {
    let content = format!("<task-notification>\n<task-id>{task}</task-id>\n<status>completed</status>\n</task-notification>");
    format!(
        "{}\n",
        json!({"type": "queue-operation", "operation": "enqueue", "content": content})
    )
}

fn stop(transcript: &Path) -> Value {
    json!({"hook_event_name": "Stop", "last_assistant_message": "T3 is being briefed.", "transcript_path": transcript})
}

// RED FIRST (477 T253): the clone's free tree and READY T3, and a `make builder-brief` running in the clone (its `make`, or the
// `l7r-gate builder-brief` it runs) - the Stop passes, the brief recorded; one in another clone, or another make target, holds it.
// Asserts POOL_TREES_KEPT_BUSY.brief_is_handout.
#[test]
fn a_running_brief_in_the_clone_passes_the_pool_rule() {
    let (dir, clone) = world("briefing", "T3 fix crates=rust/guard files=-\n");
    let proc = dir.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    crate::shared::env::set("POOL_IDLE_PROC", &proc);
    let none = dir.join("none.jsonl");
    let ask = || judge(&stop(&none), Some(&clone), 3);
    assert!(matches!(ask(), Said::Held(_)));
    // another clone's brief, and the clone's make of another target, are no handout of this pick
    process(&proc, "40", &["make", "builder-brief", "T=T3"], &dir);
    process(&proc, "41", &["make", "-s", "builder-next"], &clone);
    assert!(matches!(ask(), Said::Held(_)));
    for argv in [
        &["make", "-s", "builder-brief", "T=T3", "F=451", "KIND=fix"][..],
        &["/usr/bin/make", "-C", ".", "builder-brief", "T=T3"][..],
        &[
            "/c/rust/target/release/l7r-gate",
            "builder-brief",
            "T3",
            "451",
            "fix",
        ][..],
    ] {
        process(&proc, "42", argv, &clone.join("specs"));
        let said = ask();
        assert_eq!(refusal(&said), None, "{argv:?}");
        assert!(
            matches!(&said, Said::Briefing(w) if w == "pid 42"),
            "{said:?}"
        );
        std::fs::remove_dir_all(proc.join("42")).unwrap();
    }
    crate::shared::env::unset("POOL_IDLE_PROC");
}

// RED FIRST (477 T253): `/proc` shows no brief (it has just exited, or runs where this hook cannot see it), and the transcript holds
// the background `make builder-brief` with no notice yet - the Stop passes; with its notice it is held again, and another clone's
// brief never passes it. Through the guard, the pass is recorded and no block is said.
// Asserts POOL_TREES_KEPT_BUSY.brief_is_handout.
#[test]
fn a_background_brief_with_no_notice_yet_passes_the_pool_rule() {
    crate::shared::log::quiet();
    let (dir, clone) = world("briefing-bg", "T3 fix crates=rust/guard files=-\n");
    let proc = dir.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    crate::shared::env::set("POOL_IDLE_PROC", &proc);
    let t = dir.join("t.jsonl");
    let started = launch("toolu_1", BRIEF, "bq1", &clone);
    put(&t, &started);
    let said = judge(&stop(&t), Some(&clone), 3);
    assert_eq!(refusal(&said), None);
    assert_eq!(said, Said::Briefing("background task bq1".to_owned()));
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let ask = || {
        let mut event = Event {
            name: "Stop".to_owned(),
            input: stop(&t),
        };
        run(&mut event, &[GUARD]).stdout
    };
    assert_eq!(ask(), "");
    put(&t, &format!("{started}{}", notice("bq1")));
    assert!(ask().contains("Hand it out before this turn ends"));
    let elsewhere = format!("make -C {} builder-brief T=T3", dir.join("other").display());
    put(&t, &launch("toolu_2", &elsewhere, "bq2", &clone));
    assert!(matches!(judge(&stop(&t), Some(&clone), 3), Said::Held(_)));
    crate::shared::env::unset("POOL_IDLE_ROOT");
    crate::shared::env::unset("POOL_IDLE_PROC");
}
