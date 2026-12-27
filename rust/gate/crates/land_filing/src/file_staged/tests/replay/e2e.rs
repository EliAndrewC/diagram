// A pick the real git refuses to start, over a file a hook of the clone's made: the repository in memory runs no hook.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::super::branches::STAGING;
use super::super::super::file;
use super::super::{World, STAGED};

// A pick that refuses to start - an untracked file in its way in the scratch tree, here a post-checkout hook's - stops the filing,
// `staging` unmoved, the commit and git's words named.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
// Asserts FILING_REPLAYED_NEVER_MERGED.own_commits_replayed.
#[test]
fn a_pick_that_refuses_to_start_stops_the_filing_with_staging_unmoved() {
    let w = World::on_git("file-staged-replay-refused", STAGED);
    let handed = w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    put(&w.root, "docs/records/x.md", "x\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the clone's x"]);
    let hooks = w.dir.join("hooks");
    put(
        &hooks,
        "post-checkout",
        "#!/bin/sh\ngit ls-files --error-unmatch docs/records/x.md >/dev/null 2>&1 || mkdir -p docs/records && echo x > docs/records/x.md\n",
    );
    {
        use std::os::unix::fs::PermissionsExt as _;
        let hook = hooks.join("post-checkout");
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    git(
        &w.root,
        &["config", "core.hooksPath", &hooks.to_string_lossy()],
    );
    let said = file(&w.root, "", &[], None);
    git(&w.root, &["config", "--unset", "core.hooksPath"]);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr
            .contains("the replay onto refs/heads/staging stops on")
            && said.stderr.contains("docs/records/x.md"),
        "{}",
        said.stderr
    );
    assert_eq!(w.rev(STAGING), handed);
}
