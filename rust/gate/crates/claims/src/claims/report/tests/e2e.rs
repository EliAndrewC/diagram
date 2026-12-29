// The base tree's one test on the real `git` and `tar` (491 plan D4).

use super::super::base_tree;
use karo_gate_core::ci::fixtures::{commit_all, git, put};

#[test]
fn the_base_tree_is_packed_by_git_and_unpacked_by_tar() {
    // Asserts RESEARCH_CLAIMS_CHECKED.introduced_refused.
    // The base as committed, by which a finding is the change's own or older.
    // On the real programs: every other test's archive is a stand-in's (`claims::tests::unpacked_in_process`), so that `git archive` takes
    // these paths and `tar` unpacks what it wrote is seen here alone.
    let given = karo_os::spawn::answering(None);
    let root = crate::checks::scratch("claims-report-packed");
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@example.org"]);
    git(&root, &["config", "user.name", "t"]);
    put(&root, "rust/a/src/lib.rs", "// as committed\n");
    put(&root, "other/left.md", "no part of it\n");
    commit_all(&root, "base");
    put(&root, "rust/a/src/lib.rs", "// edited since\n");
    let into = crate::checks::scratch("claims-report-unpacked");
    base_tree(&root, "HEAD", &into).unwrap();
    let text = std::fs::read_to_string(into.join("rust/a/src/lib.rs")).unwrap();
    assert_eq!(text, "// as committed\n");
    assert!(!into.join("other").exists() && into.join("map-data/hamletgen").is_dir());
    karo_os::spawn::answering(given);
}
