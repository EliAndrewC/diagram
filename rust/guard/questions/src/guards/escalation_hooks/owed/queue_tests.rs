use std::path::Path;

use serde_json::{json, Map, Value};

use crate::guards::escalation_hooks::owed::{arbiter, reads::Reads};
use karo_os::session::PROC_ENV;

fn put(at: &Path, text: &str) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

fn round(n: u32, feature: &str, queue: &str) -> (String, Value) {
    let unit = format!("modal-form|modal:{n}");
    (
        format!("round:{unit}@3"),
        json!({"kind": "round", "unit": unit, "feature": feature, "queue": queue}),
    )
}

// The session is told of a pop-up's round only while no running page queue rules it: the queue the row names, or for a row naming
// none any queue of its feature. An ask, another feature's round and an ended queue's are named.
#[test]
fn a_running_page_queue_s_rounds_are_left_to_it() {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new("guard-owed-queues");
    let (git, proc) = (d.join(".git"), d.join("proc"));
    let log = git.join("page-sessions/run-1.log").display().to_string();
    let mark = |tree: &str, pid: u32| {
        let at = git.join("worktrees").join(tree);
        put(&at.join("page-queue.running"), &format!("{pid} {log}\n"));
    };
    mark("pages5", 41);
    // a tree with no mark, a mark of a process gone, and one whose pid another process has now
    put(&git.join("worktrees/b1/HEAD"), "");
    mark("pages2", 42);
    mark("pages3", 43);
    put(&proc.join("43/cmdline"), "vim\0");
    let runner = proc.join("41/cmdline");
    put(
        &runner,
        &format!("karo-gate\0page-session\0--work\0{log}\0"),
    );
    put(
        Path::new(&log),
        "started s1 s1-write.md\nended s1 rc=0\nstarted s2 continue.md\nstarted s3 gone.md\n",
    );
    put(
        &git.join("page-sessions/index.txt"),
        "s1 /d/.worktrees/pages5/specs/open/features/521-money/briefs/s1-write.md\ns2 /d/.git/page-sessions/s1/continue.md\n",
    );
    karo_text::env::set(PROC_ENV, proc.display().to_string());
    let mut rows: Map<String, Value> = [
        round(1, "521-money", "pages5"),
        round(2, "521-money", ""),
        round(3, "521-money", "pages7"),
        round(4, "515-money", ""),
    ]
    .into_iter()
    .collect();
    let owe = |rows: &Map<String, Value>| {
        let text = Value::from(rows.clone()).to_string();
        put(&git.join("arbiter-owed.json"), &text);
    };
    owe(&rows);
    let said = arbiter(&d, &Reads::made(&d, ""), None).unwrap();
    let named = said.lines().last().unwrap();
    assert_eq!(
        named,
        "  round:modal-form|modal:3@3; round:modal-form|modal:4@3"
    );
    rows.retain(|t, _| t.contains("modal:1@") || t.contains("modal:2@"));
    owe(&rows);
    assert_eq!(arbiter(&d, &Reads::made(&d, ""), None), None);
    rows.insert(
        "ask:521-route".to_owned(),
        json!({"kind": "ask", "feature": "521-money"}),
    );
    owe(&rows);
    assert!(arbiter(&d, &Reads::made(&d, ""), None)
        .unwrap()
        .ends_with("\n  ask:521-route"));
    // the queue ended: its rounds are the session's
    std::fs::remove_file(runner).unwrap();
    assert_eq!(
        arbiter(&d, &Reads::made(&d, ""), None)
            .unwrap()
            .matches("round:")
            .count(),
        2
    );
    // a round on a research page is its page's session's, queue or none
    let unit = "quote-check|q:9";
    rows.clear();
    rows.insert(
        format!("round:{unit}@3"),
        json!({"kind": "round", "unit": unit}),
    );
    owe(&rows);
    assert_eq!(arbiter(&d, &Reads::made(&d, ""), None), None);
}
