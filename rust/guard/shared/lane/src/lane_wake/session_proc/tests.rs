// Which session a process runs under and whether another started it, read from a `/proc` of the test's own.

use std::path::Path;

use super::{child, runs_claude, session};
use l7r_base::tempdir::TempDir;

const VAR: &str = "CLAUDE_CODE_CHILD_SESSION";

fn fake(proc: &Path, pid: u32, stat: &str, args: &str, env: &str) {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("stat"), stat).unwrap();
    std::fs::write(at.join("cmdline"), args).unwrap();
    std::fs::write(at.join("environ"), env).unwrap();
}

// A terminal (9) running a parent session (10), which started this session (20); its hook (21) and the hook's guard (22); another
// program (40).
#[test]
fn a_process_s_session_is_the_nearest_claude_above_it() {
    let t = TempDir::new("session-proc-nearest");
    let p = t.path();
    fake(p, 9, "9 (tmux: server) S 1 x", "tmux\0", "");
    fake(p, 10, "10 (claude) S 9 x", "claude\0", "");
    fake(p, 20, "20 (claude) S 10 x", "claude\0-p\0", "");
    fake(p, 21, "21 (sh (odd) name) S 20 x", "sh\0", "");
    fake(p, 22, "22 (l7r-guard) S 21 x", "l7r-guard\0", "");
    fake(p, 40, "40 (python3) S 1 x", "python3\0", "");
    assert_eq!(session(p, 22), Some(20));
    assert_eq!(session(p, 20), Some(20));
    assert_eq!(session(p, 10), Some(10));
    assert_eq!(session(p, 40), None);
    // gone, or a `stat` that does not read
    assert_eq!(session(p, 77), None);
    fake(p, 8, "no parens here", "", "");
    assert_eq!(session(p, 8), None);
    fake(p, 7, "7 (sh) S", "sh\0", "");
    assert_eq!(session(p, 7), None);
    // two that name each other as parent end the walk
    fake(p, 11, "11 (a) S 12 x", "a\0", "");
    fake(p, 12, "12 (b) S 11 x", "b\0", "");
    assert_eq!(session(p, 11), None);
}

// 502 T36: the coordinator's own process on 2026-12-22, a background session's, was named `2.1.354`.
#[test]
fn a_session_named_for_its_version_is_told_by_its_arguments() {
    let t = TempDir::new("session-proc-version");
    let args = "/home/a/.local/share/claude/versions/2.1.354\0--resume\0";
    fake(t.path(), 10, "10 (2.1.354) S 1 x", args, "");
    fake(t.path(), 21, "21 (bash) S 10 x", "bash\0", "");
    assert_eq!(session(t.path(), 21), Some(10));
    assert!(runs_claude(b"/usr/bin/claude\0-p\0"));
    assert!(!runs_claude(b"bash\0/home/a/.claude/hooks/x.sh\0"));
    assert!(!runs_claude(b""));
}

#[test]
fn a_child_is_told_by_the_session_s_own_environment_never_the_hook_s() {
    let t = TempDir::new("session-proc-child");
    let p = t.path();
    let hook = format!("{VAR}=1\0");
    // the coordinator: its hook carries the variable, its process does not
    fake(p, 10, "10 (claude) S 1 x", "claude\0", "HOME=/h\0");
    fake(p, 11, "11 (bash) S 10 x", "bash\0", &hook);
    assert!(!child(p, 11, VAR));
    // a builder it started: the process carries it
    fake(p, 20, "20 (claude) S 11 x", "claude\0-p\0", &hook);
    fake(p, 21, "21 (bash) S 20 x", "bash\0", &hook);
    assert!(child(p, 21, VAR));
    // blank, unreadable, or no session above
    fake(
        p,
        20,
        "20 (claude) S 11 x",
        "claude\0",
        &format!("{VAR}= \0"),
    );
    assert!(!child(p, 21, VAR));
    std::fs::remove_file(p.join("20/environ")).unwrap();
    assert!(!child(p, 21, VAR));
    fake(p, 40, "40 (bash) S 1 x", "bash\0", &hook);
    assert!(!child(p, 40, VAR));
}
