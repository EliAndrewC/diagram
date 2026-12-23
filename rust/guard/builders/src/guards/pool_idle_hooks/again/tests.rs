// 468 T216: a second `make lane-wait` of the clone is refused at `PreToolUse` while one runs, its pid or background task named;
// 477 T548: and while the clone's watchdog runs; 494 T44: a second `make watchdog` of the clone while its lock is held.

use std::path::Path;

use serde_json::{json, Value};

use super::super::GUARD;
use l7r_base::tempdir::TempDir;
use l7r_hooks::protocol::{run, Event, Reply};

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
    l7r_base::log::quiet();
    let dir = TempDir::new("guard-pool-idle-again");
    let clone = dir.join("c");
    std::fs::create_dir_all(clone.join(".git")).unwrap();
    let proc = dir.join("proc");
    std::fs::create_dir_all(proc.join("self")).unwrap();
    l7r_base::env::set("POOL_IDLE_ROOT", &clone);
    l7r_base::env::set("POOL_IDLE_PROC", &proc);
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
    l7r_base::env::unset("POOL_IDLE_PROC");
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
    let lock =
        l7r_base::names::lane_dir(&clone.join(".git")).join(l7r_lane::lane_wake::WATCHDOG_LOCK);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let watch = l7r_base::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    let beside = ask("Bash", &wait, &t);
    assert!(
        beside.code == 2 && beside.stderr.contains("the watchdog of this clone runs"),
        "{}",
        beside.stderr
    );
    assert!(l7r_base::tool::flock(&watch, "-u"));
    l7r_base::env::unset("POOL_IDLE_ROOT");
}

// 494 T44: a hand start of the clone's `make watchdog` while its lock is held is refused before it launches, saying one runs and
// that the turn's end starts it again; its stop and report, a watchdog of another tree and a start with the lock free pass.
// Asserts COORDINATOR_KEPT_AWAKE.one_wake_up.
#[test]
fn a_second_watchdog_of_the_clone_is_refused_while_one_runs() {
    l7r_base::log::quiet();
    let dir = TempDir::new("guard-pool-idle-watchdog-again");
    let clone = dir.join("c");
    std::fs::create_dir_all(clone.join(".git")).unwrap();
    let proc = dir.join("proc");
    std::fs::create_dir_all(proc.join("self")).unwrap();
    l7r_base::env::set("POOL_IDLE_ROOT", &clone);
    l7r_base::env::set("POOL_IDLE_PROC", &proc);
    let t = dir.join("t.jsonl");
    let start = format!("make -C {} watchdog", clone.display());
    let free = ask("Bash", &start, &t);
    assert_eq!((free.code, free.stderr.as_str()), (0, ""));
    let lock =
        l7r_base::names::lane_dir(&clone.join(".git")).join(l7r_lane::lane_wake::WATCHDOG_LOCK);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let watch = l7r_base::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    let second = ask("Bash", &start, &t);
    assert!(
        second.code == 2
            && second
                .stderr
                .contains("the watchdog of this clone already runs"),
        "{}",
        second.stderr
    );
    assert!(
        second.stderr.contains("the turn's end starts it again"),
        "{}",
        second.stderr
    );
    let cd = ask(
        "Bash",
        &format!("cd {} && make watchdog 2>&1", clone.display()),
        &t,
    );
    assert_eq!(cd.code, 2);
    for passes in [
        format!(
            "make -C {} watchdog-stop REASON=\"rightly idle now\"",
            clone.display()
        ),
        format!("make -C {} watchdog-report", clone.display()),
        "make -C /other watchdog".to_owned(),
    ] {
        assert_eq!(ask("Bash", &passes, &t).code, 0, "{passes}");
    }
    assert_eq!(ask("Read", &start, &t).code, 0);
    assert!(l7r_base::tool::flock(&watch, "-u"));
    l7r_base::env::unset("POOL_IDLE_ROOT");
    l7r_base::env::unset("POOL_IDLE_PROC");
}
