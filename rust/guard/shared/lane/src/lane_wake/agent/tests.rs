// A runner-started lane agent (468 T78): its marker, its process read from a scratch `/proc`, its moved line read dispatched, and
// the stranded line - an ended agent with no reply recorded - found for the runner to write again.

use std::path::Path;

use serde_json::json;

use super::{
    headless_by, headless_here, lives, started, started_by, stranded, testkit, CHILD_ENV, ENV,
};
use crate::lane_wake::owed::{dispatch_owed, replied, FINDINGS};
use l7r_base::names::lane_dir;
use l7r_base::names::LANE_LOG;
use l7r_base::tempdir::TempDir;

fn put(path: &Path, lines: &[serde_json::Value]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let text: Vec<String> = lines.iter().map(ToString::to_string).collect();
    std::fs::write(path, format!("{}\n", text.join("\n"))).unwrap();
}

fn process(proc: &Path, pid: u64, state: &str, env: &str) {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("stat"), format!("{pid} (claude) {state} 1 2 3")).unwrap();
    std::fs::write(at.join("environ"), format!("HOME=/h\0{env}\0PATH=/b\0")).unwrap();
}

fn lane(common: &Path, moved: bool, fixup: Option<&str>) {
    let mut owed = json!({"utc": "2026-12-02T03:00:00Z", "event": "owed", "batch": "468-1", "review": "/r/468-1.md", "line": "lane: owed"});
    if moved {
        owed["moved"] = json!(true);
        owed["pid"] = json!(4242);
    }
    if let Some(c) = fixup {
        owed["fixup"] = json!(c);
    }
    put(
        &lane_dir(common).join(LANE_LOG),
        &[
            json!({"utc": "2026-12-02T02:00:00Z", "event": "batch", "batch": "468-1", "changes": ["a"]}),
            owed,
        ],
    );
}

#[test]
fn the_marker_names_a_runner_started_session_only_when_set_and_not_blank() {
    assert!(started_by(Some("468-1")));
    assert!(!started_by(Some(" ")));
    assert!(!started_by(None));
    // this process's own marker, read from the test thread's environment
    assert!(!started());
    l7r_base::env::set(ENV, "468-1");
    assert!(started());
    l7r_base::env::unset(ENV);
}

// 500 T25, 502 T36: a child session (`claude -p --agent builder`, started by another session) may be a headless builder as the
// runner's may, told by its own process; the main session's hook carries the same variable and is none.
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
    let own = super::super::session_proc::child(Path::new("/proc"), std::process::id(), CHILD_ENV);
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

#[test]
fn a_moved_line_is_read_dispatched_and_an_unmoved_one_owed() {
    let t = TempDir::new("t78-dispatched");
    lane(t.path(), false, None);
    assert_eq!(
        dispatch_owed(t.path()).map(|o| o.batch),
        Some("468-1".to_owned())
    );
    lane(t.path(), true, None);
    assert_eq!(dispatch_owed(t.path()), None);
}

#[test]
fn a_moved_line_is_stranded_once_its_agent_ended_with_no_reply_recorded() {
    let t = TempDir::new("t78-stranded");
    let proc = t.path().join("proc");
    // unmoved: the coordinator's own, never the runner's to wake
    lane(t.path(), false, None);
    assert!(stranded(t.path(), &proc).is_empty());
    // moved, its agent alive: nothing
    lane(t.path(), true, None);
    process(&proc, 4242, "S", &format!("{ENV}=468-1"));
    assert!(stranded(t.path(), &proc).is_empty());
    // its agent ended, no reply: the line, to be written again
    std::fs::remove_dir_all(&proc).unwrap();
    let s = stranded(t.path(), &proc);
    assert_eq!(s.len(), 1);
    assert_eq!(s[0]["line"], "lane: owed");
    // the reply recorded: nothing
    put(
        &lane_dir(t.path()).join(FINDINGS),
        &[json!({"event": "reviewed", "batch": "468-1"})],
    );
    assert!(replied(t.path(), "468-1", None));
    assert!(stranded(t.path(), &proc).is_empty());
    // a fix-up check: answered by its commit's `fixed` line, not the review's
    lane(t.path(), true, Some("abc"));
    assert_eq!(stranded(t.path(), &proc).len(), 1);
    put(
        &lane_dir(t.path()).join(FINDINGS),
        &[json!({"event": "voided", "batch": "468-1", "commit": "abc"})],
    );
    assert!(stranded(t.path(), &proc).is_empty());
}
