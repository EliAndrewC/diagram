// The test kept on a repository on disk, by the real `git` (491 plan D4): a config git cannot read, which the git in memory never reads.

use karo_gate_core::ci::fixtures::{git, scratch};

// A config git cannot read: the state's path is no answer, and never one relative to the working directory.
#[test]
fn a_git_that_fails_is_said_by_the_phase_state() {
    let dir = scratch("start-git-fails");
    git(&dir, &["init", "-q"]);
    std::fs::write(dir.join(".git/config"), "[[[bad\n").unwrap();
    let state = crate::phase_sources::state_path(&dir).unwrap_err();
    assert!(state.contains("bad config"), "{state}");
}
