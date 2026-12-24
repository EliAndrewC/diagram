// What only the real git does: it runs a hook.

use super::git;

// Catches a fixture's hook that acts more than once.
#[test]
fn a_fixture_s_hook_acts_once() {
    let (_dir, root) = crate::testkit::repo("base-hook");
    crate::testkit::hook(
        &root,
        "post-commit",
        "once",
        "echo acted >> \"$(git rev-parse --git-common-dir)/acted\"",
    );
    std::fs::write(root.join(".git/once"), "").unwrap();
    git(&root, &["commit", "-q", "--allow-empty", "-m", "one"]);
    git(&root, &["commit", "-q", "--allow-empty", "-m", "two"]);
    let acted = std::fs::read_to_string(root.join(".git/acted")).unwrap();
    assert_eq!(acted, "acted\n");
}
