// The marker of a session the lane's runner started, a headless builder told by it or by its own process, and an agent's life.

use std::path::Path;

use super::{headless_by, headless_here, lives, started, started_by, testkit, CHILD_ENV, ENV};
use karo_os::tempdir::TempDir;

fn process(proc: &Path, pid: u64, state: &str, env: &str) {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("stat"), format!("{pid} (claude) {state} 1 2 3")).unwrap();
    std::fs::write(at.join("environ"), format!("HOME=/h\0{env}\0PATH=/b\0")).unwrap();
}

#[test]
fn the_marker_names_a_runner_started_session_only_when_set_and_not_blank() {
    assert!(started_by(Some("468-1")));
    assert!(!started_by(Some(" ")));
    assert!(!started_by(None));
    // this process's own marker, read from the test thread's environment
    assert!(!started());
    karo_text::env::set(ENV, "468-1");
    assert!(started());
    karo_text::env::unset(ENV);
}

// A child session (`claude -p --agent builder`, started by another session) may be a headless builder as the runner's may, told by
// its own process; the main session's hook carries the same variable and is none.
#[test]
fn a_runner_started_or_child_session_may_be_a_headless_builder_and_no_other() {
    let lane = |k: &str| (k == ENV).then(|| "468-1".to_owned());
    assert!(headless_by(&lane));
    assert!(!headless_by(&|_: &str| None));
    let builder = testkit::hook(true);
    assert!(headless_by(&|k: &str| builder.var(k)));
    assert!(headless_here());
    drop(builder);
    let main = testkit::hook(false);
    assert_eq!(main.var(CHILD_ENV).as_deref(), Some("1"));
    assert!(!headless_by(&|k: &str| main.var(k)));
    assert!(!headless_here());
    drop(main);
    // the variable blank, or none: no process read
    let blank = |k: &str| (k == CHILD_ENV).then(|| " ".to_owned());
    assert!(!headless_by(&blank));
    assert!(!headless_here());
    // no test's `/proc` named: the machine's, this process's session read or none
    let real = |k: &str| (k == CHILD_ENV).then(|| "1".to_owned());
    let own = crate::session_proc::child(Path::new("/proc"), std::process::id(), CHILD_ENV);
    assert_eq!(headless_by(&real), own);
}

#[test]
fn an_agent_lives_while_its_process_runs_with_the_batch_s_marker() {
    let t = TempDir::new("t78-lives");
    process(t.path(), 7, "S", &format!("{ENV}=468-1"));
    assert!(lives(t.path(), 7, "468-1"));
    // another batch's marker: the id given again to another process
    assert!(!lives(t.path(), 7, "468-2"));
    process(t.path(), 8, "Z", &format!("{ENV}=468-1"));
    assert!(!lives(t.path(), 8, "468-1"));
    process(t.path(), 9, "R", "OTHER=1");
    assert!(!lives(t.path(), 9, "468-1"));
    assert!(!lives(t.path(), 10, "468-1"));
}
