// Which session a process runs under, read from a `/proc` of the test's own.

use std::path::Path;

use super::{chain, session, Procs};

fn fake(proc: &Path, pid: u32, stat: &str) {
    std::fs::create_dir_all(proc.join(pid.to_string())).unwrap();
    std::fs::write(proc.join(pid.to_string()).join("stat"), stat).unwrap();
}

// A tmux server (1) running a parent session (10), which started this session (20); this session's hook (21); another program (40).
#[test]
fn a_process_s_session_is_the_nearest_claude_above_it() {
    let procs: Procs = [
        (1, 0, "tmux: server"),
        (10, 1, "claude"),
        (20, 10, "claude"),
        (21, 20, "bash"),
        (40, 1, "python3"),
    ]
    .into_iter()
    .map(|(pid, parent, name)| (pid, (parent, name.to_owned())))
    .collect();
    assert_eq!(session(&procs, 21), Some(20));
    assert_eq!(session(&procs, 20), Some(20));
    assert_eq!(session(&procs, 40), None);
}

#[test]
fn it_reads_proc_and_a_name_may_hold_parentheses() {
    let proc = l7r_base::tempdir::TempDir::new("guard-solo-proc");
    fake(&proc, 5, "5 (claude) S 1 x");
    fake(&proc, 6, "6 (sh (odd) name) S 5 x");
    fake(&proc, 7, "7 (claude) S");
    fake(&proc, 8, "no parens here");
    let procs = chain(6, &proc);
    assert_eq!(procs[&6], (5, "sh (odd) name".to_owned()));
    assert_eq!(procs.len(), 2);
    assert_eq!(chain(7, &proc)[&7], (0, "claude".to_owned()));
    assert!(chain(8, &proc).is_empty());
    assert!(chain(1, &proc).is_empty());
    // two that name each other as parent end the walk
    fake(&proc, 11, "11 (a) S 12 x");
    fake(&proc, 12, "12 (b) S 11 x");
    assert_eq!(chain(11, &proc).len(), 2);
}
