// The test on real git: the repository in memory runs no hook.

use super::super::on_git;
use super::*;

// A commit git refuses (a failing pre-commit hook): an error, the tree put back at its HEAD and still held.
#[test]
fn a_refused_commit_puts_the_tree_back_and_holds_it() {
    on_git();
    let (_dir, root, tree) = world("built-hook");
    let (was, head) = (tip(&root), git(&tree, &["rev-parse", "HEAD"]));
    l7r_gate_core::write_executable(&root.join(".git/hooks/pre-commit"), "#!/bin/sh\nexit 1\n");
    let said = ran(&tree, "c", Base::Staged);
    assert_eq!((said.code, said.stdout.as_str()), (1, ""));
    has(
        &said.stderr,
        "nothing committed, the tree back at its HEAD and still held",
    );
    assert_eq!(tip(&root), was);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert!(held(&root));
}
