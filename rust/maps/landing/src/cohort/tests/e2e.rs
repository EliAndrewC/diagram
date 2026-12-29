// On the real git: a file's mode is git's own to record, and the git in memory holds none (491 T68).

use super::Repo;
use karo_gate_core::ci::fixtures::{commit, git, repo};

#[test]
fn a_mode_change_alone_is_counter_only() {
    let root = repo("mode");
    commit(&root, "pool/m.json", "x = 1\n");
    let before = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["config", "core.fileMode", "true"]);
    git(&root, &["update-index", "--chmod=+x", "pool/m.json"]);
    git(&root, &["commit", "-qm", "mode"]);
    assert!(Repo::new(&root).counter_only(&before, "HEAD"));
}
