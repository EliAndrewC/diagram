// The finish of a stopped merge where a hook of the clone's acts, on the real git: the repository in memory runs no hook.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_land_base::testkit::repo;

use super::super::cli;
use super::stopped_in;

// The merge's own commit refused (a pre-commit hook fails): not finished, the hook's words named; and `land --merge-archive`
// reaches the same finish from the binary's door.
#[test]
fn a_merge_whose_commit_fails_is_refused_with_the_commit_named() {
    let (_dir, root) = stopped_in(repo("merge-archive-hook"), &[]);
    let hooks = root.join("refusing-hooks");
    put(
        &hooks,
        "pre-commit",
        "#!/bin/sh\necho no commit here >&2\nexit 1\n",
    );
    let mut perms = std::fs::metadata(hooks.join("pre-commit"))
        .unwrap()
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o755);
    std::fs::set_permissions(hooks.join("pre-commit"), perms).unwrap();
    git(
        &root,
        &["config", "core.hooksPath", hooks.to_str().unwrap()],
    );
    let said = cli(&root);
    assert_eq!(said.code, 1);
    assert!(said
        .stderr
        .contains("the merge's commit failed: no commit here"));
}
