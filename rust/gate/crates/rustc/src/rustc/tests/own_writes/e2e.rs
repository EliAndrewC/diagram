// The rewrites followed on real `git` (491 D4). No description stands in for it: the first test's subject is what the real
// `last-run.sh --state` reads of a repository, and the second's is git's own list of what changed, which the format takes its files from.

use super::super::super::own_writes::{state, state_but, STATE};
use super::super::{dispatch, fmtfile::e2e::scripted_rustfmt, two_crates, world_with};
use karo_gate_core::ci::fixtures::git;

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

// The format writes on threads of its own, which hold none of a test's answers, so the real script is asked. A run that rewrites nothing
// leaves the file as it was, one that does says what it left.
// Asserts CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone.
#[test]
fn the_builder_s_format_is_followed() {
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
    let mut world = world_with(&root, "exit 0");
    scripted_rustfmt(&world);
    let file = world.path_dir.join("state");
    world.root = karo_text::env::Rooted::with(&*root, &[(STATE, file.to_str().unwrap())]);
    let run = |said: &str| {
        std::fs::write(&file, said).unwrap();
        let words = ["format", "--changed", "--crate", "rust/a"].map(str::to_owned);
        let done = dispatch(&world, &words);
        assert_eq!(done.code, 0, "{}", done.stderr);
        std::fs::read_to_string(&file).unwrap()
    };
    std::fs::write(root.join("rust/a/src/lib.rs"), "fn  f( ) {}\n").unwrap();
    let began = state(&world);
    let left = run(&began);
    assert_eq!(left, state(&world));
    assert_ne!(left, began);
    assert_eq!(run("not read"), "not read");
}
