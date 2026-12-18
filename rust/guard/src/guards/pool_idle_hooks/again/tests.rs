// 468 T216: a second `make lane-wait` of the clone is refused at `PreToolUse` while one runs, its pid or background task named;
// 477 T548: and while the clone's watchdog runs.

use std::path::Path;

use serde_json::{json, Value};

use super::super::GUARD;
use crate::protocol::{run, Event, Reply};
use crate::shared::tempdir::TempDir;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn ask(tool: &str, command: &str, transcript: &Path) -> Reply {
    let input: Value = json!({"hook_event_name": "PreToolUse", "tool_name": tool, "cwd": "/elsewhere",
        "transcript_path": transcript, "tool_input": {"command": command}});
    let mut event = Event {
        name: "PreToolUse".to_owned(),
        input,
    };
    run(&mut event, &[GUARD])
}

// RED FIRST (468 T216): two starts of the clone's wait - the first passes, the second, the first running in `/proc`, is refused
// naming its pid; the escape with its reason passes it, a bare one is refused; another tool, another command and a wait of another
// tree pass; a background wait the transcript says still runs is named by its task.
// Asserts COORDINATOR_KEPT_AWAKE.one_wake_up.
#[test]
fn a_second_lane_wait_of_the_clone_is_refused_while_one_runs() {
    crate::shared::log::quiet();
    let dir = TempDir::new("guard-pool-idle-again");
    let clone = dir.join("c");
    std::fs::create_dir_all(clone.join(".git")).unwrap();
    let proc = dir.join("proc");
    std::fs::create_dir_all(proc.join("self")).unwrap();
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    crate::shared::env::set("POOL_IDLE_PROC", &proc);
    let t = dir.join("t.jsonl");
    let wait = format!("make -C {} -s lane-wait", clone.display());
    let first = ask("Bash", &wait, &t);
    assert_eq!((first.code, first.stderr.as_str()), (0, ""));
    // the first now runs, its make and the l7r-gate it starts
    for (pid, argv) in [
        ("40", "l7r-gate\0lane\0wait\0"),
        ("31", "make\0lane-wait\0"),
    ] {
        put(&proc.join(pid).join("cmdline"), argv);
        std::os::unix::fs::symlink(&clone, proc.join(pid).join("cwd")).unwrap();
    }
    let second = ask("Bash", &wait, &t);
    assert_eq!(second.code, 2);
    assert!(
        second
            .stderr
            .contains("a make lane-wait of this clone already runs (pid 31)"),
        "{}",
        second.stderr
    );
    let escaped = ask(
        "Bash",
        &format!("LANE_WAIT_OK=\"the first one is stuck\" {wait}"),
        &t,
    );
    assert_eq!((escaped.code, escaped.stderr.as_str()), (0, ""));
    let bare = ask("Bash", &format!("LANE_WAIT_OK=x {wait}"), &t);
    assert!(bare.code == 2 && bare.stderr.contains("LANE_WAIT_OK with no reason given"));
    assert_eq!(ask("Read", &wait, &t).code, 0);
    assert_eq!(
        ask("Bash", &format!("make -C {} static", clone.display()), &t).code,
        0
    );
    assert_eq!(ask("Bash", "make -C /other lane-wait", &t).code, 0);
    // none in `/proc`: a background call of the transcript with no notice yet is the running one
    std::fs::remove_dir_all(proc.join("31")).unwrap();
    std::fs::remove_dir_all(proc.join("40")).unwrap();
    let call = json!({"type": "assistant", "cwd": "/elsewhere", "message": {"role": "assistant", "content": [
        {"type": "tool_use", "id": "toolu_1", "name": "Bash", "input": {"command": wait, "run_in_background": true}}]}});
    let started = json!({"type": "user", "message": {"role": "user", "content": [
        {"tool_use_id": "toolu_1", "type": "tool_result", "content": "Command running in background with ID: bq1."}]},
        "toolUseResult": {"backgroundTaskId": "bq1"}});
    put(&t, &format!("{call}\n{started}\n"));
    // the machine's own `/proc` read where POOL_IDLE_PROC is unset: no wait of this scratch clone runs there
    crate::shared::env::unset("POOL_IDLE_PROC");
    let pending = ask("Bash", &wait, &t);
    assert!(
        pending.code == 2 && pending.stderr.contains("(background task bq1)"),
        "{}",
        pending.stderr
    );
    // a transcript with no running wait of its own
    let t = dir.join("t2.jsonl");
    // RED FIRST (477 T548): the clone's watchdog running (its lock held), a lane-wait beside it is refused - it would wake the
    // session a second time for the lane's lines the watchdog already takes
    let lock = crate::shared::names::lane_dir(&clone.join(".git"))
        .join(crate::shared::lane_wake::WATCHDOG_LOCK);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let watch = crate::shared::tool::flock_within(&lock, 5.0)
        .unwrap()
        .unwrap();
    let beside = ask("Bash", &wait, &t);
    assert!(
        beside.code == 2 && beside.stderr.contains("the watchdog of this clone runs"),
        "{}",
        beside.stderr
    );
    assert!(crate::shared::tool::flock(&watch, "-u"));
    crate::shared::env::unset("POOL_IDLE_ROOT");
}
