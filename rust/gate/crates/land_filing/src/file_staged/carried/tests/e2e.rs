// A laid write that fails after the move, on the real git: a hook of the clone's makes the file unwritable, and the repository in memory
// runs none.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_land_base::testkit::repo;

use super::{carried, text, world_in, F};

#[test]
fn a_laid_write_that_fails_after_the_move_keeps_the_laid_text_and_says_the_clone_moved() {
    // once the checkout has moved the clone to the tip, a failed laid write must not write the files' pre-move text back, which would
    // undo the tip's change to them, and the error says that the clone moved
    use std::os::unix::fs::PermissionsExt;
    let (_d, root, _, _) = world_in(repo("carried-after-move"));
    put(&root, "z.md", "a\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "z"]);
    let zed = git(&root, &["rev-parse", "HEAD"]);
    put(&root, F, "a\nt\n");
    put(&root, "z.md", "a\nt\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "to"]);
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-q", "--detach", &zed]);
    put(&root, F, "s\na\n");
    put(&root, "z.md", "s\na\n");
    // the checkout's own hook makes the second file unwritable, so only its laid write fails
    put(&root, "hooks/post-checkout", "#!/bin/sh\nchmod 444 z.md\n");
    let hook = root.join("hooks/post-checkout");
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    git(
        &root,
        &[
            "config",
            "core.hooksPath",
            &root.join("hooks").to_string_lossy(),
        ],
    );
    let out = carried(&root, &zed, &tip);
    std::fs::set_permissions(root.join("z.md"), std::fs::Permissions::from_mode(0o644)).unwrap();
    let said = out
        .as_ref()
        .is_err_and(|e| e.starts_with("z.md: ") && e.contains(&tip));
    assert!(said, "{out:?}");
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), tip);
    assert_eq!(text(&root, F), "s\na\nt\n");
}
