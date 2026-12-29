// What carries a session's deferred work, over a test's own process table.

use std::os::unix::fs::symlink;
use std::path::Path;

use serde_json::{json, Value};

use super::{by, makes, scripted};
use karo_hooks::protocol::Event;
use karo_os::session::PROC_ENV;

fn process(proc: &Path, pid: u32, argv: &str, env: &str, cwd: &Path) {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("cmdline"), argv.replace(' ', "\0")).unwrap();
    std::fs::write(at.join("environ"), env.replace(' ', "\0")).unwrap();
    symlink(cwd, at.join("cwd")).unwrap();
}

fn event(sid: &str, tasks: &Value) -> Event {
    Event {
        name: "Stop".to_owned(),
        input: json!({"session_id": sid, "background_tasks": tasks}),
    }
}

// A job or an agent whose end starts a turn carries it, a shell that only watches does not; nor does another session's hand session, an
// interactive one or a process that is no `claude`.
// Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
#[test]
fn a_job_an_agent_or_a_hand_session_carries_the_work() {
    let d = karo_os::tempdir::TempDir::new("guard-carried");
    let proc = d.join("proc");
    let mine = "A=1 CLAUDE_CODE_SESSION_ID=s1";
    process(&proc, 11, "/usr/bin/claude", mine, &d);
    process(&proc, 12, "claude -p go", "CLAUDE_CODE_SESSION_ID=s10", &d);
    process(&proc, 13, "vim -p x", mine, &d);
    std::fs::create_dir_all(proc.join("self-less")).unwrap();
    karo_text::env::set(PROC_ENV, proc.display().to_string());
    let shell = |c: &str| json!([{"id": "b1", "type": "shell", "command": c}]);
    let said = |sid: &str, tasks: &Value| by(&event(sid, tasks));
    assert_eq!(said("s1", &json!([])), None);
    assert_eq!(said("s1", &shell("make watchdog")), None);
    let job = said("s1", &shell("make rust-test CRATE=x"));
    assert_eq!(job.unwrap(), "background task b1");
    let agent = json!([{"id": "a1", "type": "subagent", "description": "a count"}]);
    assert_eq!(said("s1", &agent).unwrap(), "background task a1");
    process(&proc, 14, "/usr/bin/claude -p go", mine, &d);
    assert_eq!(said("s1", &json!([])).unwrap(), "hand session, pid 14");
    assert_eq!(said("s2", &json!([])), None);
    assert_eq!(said("", &json!([])), None);
}

// A filing is found as a detached make standing in the tree, and as a script that makes one.
// Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
#[test]
fn a_filing_is_found_detached_or_in_a_script() {
    let d = karo_os::tempdir::TempDir::new("guard-carried-filing");
    let (proc, tree, other) = (d.join("proc"), d.join("tree"), d.join("other"));
    for at in [tree.join("rust"), other.clone()] {
        std::fs::create_dir_all(at).unwrap();
    }
    let targets = ["file-staged", "tick"];
    process(&proc, 21, "make -s file-staged MSG=x", "", &other);
    process(&proc, 22, "make fast", "", &tree);
    process(&proc, 23, "less file-staged", "", &tree);
    assert!(!makes(&proc, &tree, &targets));
    process(&proc, 24, "make -s file-staged", "", &tree.join("rust"));
    assert!(makes(&proc, &tree, &targets));
    // the lane's runner files by the gate's own program, and its launcher
    for (pid, gate) in [
        (25, "/t/debug/karo-gate-task file-staged --form file"),
        (26, "/bin/bash /x/scripts/gates/karo-gate.sh file-staged"),
    ] {
        let alone = d.join(format!("proc{pid}"));
        process(&alone, 30, "/t/debug/karo-gate-lane watchdog", "", &tree);
        assert!(!makes(&alone, &tree, &targets));
        process(&alone, pid, gate, "", &tree);
        assert!(makes(&alone, &tree, &targets), "{gate}");
    }
    let script = d.join("file it.sh").with_file_name("file.sh");
    std::fs::write(&script, "#!/bin/sh\ncd /d && make -s file-staged MSG=x\n").unwrap();
    let quiet = d.join("count.sh");
    std::fs::write(&quiet, "#!/bin/sh\nmake fast\n").unwrap();
    let run = |at: &Path| format!("bash '{}' > /tmp/x.log", at.display());
    assert!(scripted(&run(&script), &targets));
    assert!(!scripted(&run(&quiet), &targets));
    assert!(!scripted(&run(&d.join("gone.sh")), &targets));
    assert!(!scripted("bash file.sh", &targets));
}
