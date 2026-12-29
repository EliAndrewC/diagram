// The tests kept on a repository on disk, by the real `git` (491 plan D4): a config git cannot read, whose refusal is the thing tested, and
// which the git in memory never reads.

use karo_gate_core::ci::fixtures::{git, scratch};

// Catches a git that failed - here a repository whose config git cannot read (exit 128, "bad config line") - given as the "" or "." that
// a relative path is built from. Only git's own "not a git repository", or a directory gone, is no repository.
#[test]
fn a_git_that_fails_is_an_error_never_an_empty_or_dot_path() {
    let dir = scratch("task-git-fails");
    git(&dir, &["init", "-q"]);
    std::fs::write(dir.join(".git/config"), "[[[bad\n").unwrap();
    let common = format!("{:?}", crate::common_text(&dir));
    let top = format!("{:?}", crate::toplevel_or_dot(&dir));
    let at = dir.display().to_string();
    for said in [&common, &top] {
        let words = said.starts_with("Err(")
            && said.contains(&at)
            && said.contains("exit 128")
            && said.contains("bad config");
        assert!(words, "{said}");
    }
}
