// The backup push against the real git, where the repositories in memory cannot answer: an origin whose hook refuses, and a commit whose
// parent no object holds.

use super::{
    advance, ahead, due, git, log_lines, now_s, push, staged, tried, Path, PathBuf, Pushed, Swap,
    TempDir, STAGE_BACKUP_S, STAGING,
};
use crate::testkit::real_origin;

// The tests' `with_origin` on the real git.
fn with_real_origin(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let made = real_origin(tag);
    staged(&made.1);
    made
}

// The `staging` the origin holds, empty where it holds none.
fn origin_has(origin: &Path) -> String {
    git(origin, &["for-each-ref", "refs/heads/staging"])
}

#[test]
fn a_failing_origin_writes_one_line_holds_nothing_and_is_that_bound_s_push() {
    // Asserts UNLANDED_WORK_BACKED_UP.staged_push_holds_nothing.
    let (_dir, root, origin) = with_real_origin("backup-fail");
    let hook = origin.join("hooks/pre-receive");
    karo_gate_core::write_executable(
        &hook,
        "#!/bin/sh\necho 'backups refused here' >&2\nexit 1\n",
    );
    let t = now_s();
    let tip = ahead(&root, 1);
    let late = t + STAGE_BACKUP_S + 5;
    assert_eq!(
        tried(push(&root, "staging", late, "u")),
        (tip.clone(), false)
    );
    assert_eq!(origin_has(&origin), "");
    let lines = log_lines(&root);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["ok"], false);
    let last = lines[0]["last"].as_str().unwrap_or_default().to_owned();
    // the line that names the cause, not git's last "failed to push"
    assert!(last.starts_with("! [remote rejected]"), "{last}");
    assert!(last.contains("pre-receive hook declined"), "{last}");
    // that bound's push: no retry until another bound's worth
    assert_eq!(push(&root, "staging", late + 60, "u"), Ok(Pushed::NotDue));
    assert_eq!(log_lines(&root).len(), 1);
    // and it holds no swap: staging still moves
    let words = ["commit-tree", "HEAD^{tree}", "-p", &tip, "-m", "next"];
    let next = git(&root, &words);
    assert_eq!(advance(&root, STAGING, &next, &tip), Ok(Swap::Moved));
}

#[test]
fn a_branch_whose_history_git_cannot_read_is_never_due() {
    // staging names a commit whose parent no object holds: the log of what main lacks fails, and no push is due
    let (_dir, root, _origin) = with_real_origin("backup-unreadable");
    let tree = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let body = format!(
        "tree {tree}\nparent {}\nauthor A <a@b> 0 +0000\ncommitter A <a@b> 0 +0000\n\nno parent\n",
        "1".repeat(40)
    );
    let mut child = std::process::Command::new("git")
        .arg("-C")
        .arg(&root)
        .args([
            "hash-object",
            "-t",
            "commit",
            "-w",
            "--literally",
            "--stdin",
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), body.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let odd = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    git(&root, &["update-ref", STAGING, &odd]);
    assert_eq!(
        due(&root, "staging", now_s() + 2 * STAGE_BACKUP_S),
        Ok(None)
    );
}
