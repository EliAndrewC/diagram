// The rewrites followed on real `git` (491 D4). No description stands in for it: the first test's subject is what the real
// `last-run.sh --state` reads of a repository, and the second's is git's own list of what changed, which the format takes its files from.

use super::super::super::own_writes::state_but;
use super::super::{init, two_crates, world_with};
use super::followed;
use l7r_gate_core::ci::fixtures::git;

// The real `last-run.sh --state`, over a real repository, leaves out the paths it is told to and no other.
// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn the_real_script_leaves_out_a_crate_s_sources_and_no_other_file() {
    let (root, ..) = two_crates();
    let script = include_str!("../../../../../../../../scripts/gates/last-run.sh");
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    std::fs::write(root.join("scripts/gates/last-run.sh"), script).unwrap();
    for words in [
        &["init", "-q"][..],
        &["add", "-A"],
        &["commit", "-q", "-m", "base"],
    ] {
        git(&root, words);
    }
    let world = world_with(&root, "exit 0");
    let beside = || state_but(&world, "rust/a/src\nrust/a/build.rs");
    let began = beside();
    assert!(!began.is_empty());
    std::fs::write(root.join("rust/a/src/new.rs"), "// new\n").unwrap();
    assert_eq!(beside(), began);
    std::fs::write(root.join("rust/b/src/lib.rs"), "// edited\n").unwrap();
    assert_ne!(beside(), began);
}

// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn the_builder_s_format_is_followed() {
    let (root, ..) = two_crates();
    init(&root);
    followed(
        &root,
        &["format", "--changed", "--crate", "rust/a"],
        "exit 0",
    );
}
