// A changed file under `specs/` runs no crate's tests, and a manifest that declares one read is refused.

use super::fakes::git;
use super::*;

// A read that no change moves would let a kept green stand over a changed file.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.specs_pick_no_test.
#[test]
fn a_manifest_that_declares_a_read_of_specs_is_refused_before_any_cargo() {
    let (root, a, _b) = kept_crates();
    let world = world_with(&root, "exit 0");
    let reads = |list: &str| {
        let text = format!("[package]\n[package.metadata.karo]\nreads = [{list}]\n");
        std::fs::write(&a, text).unwrap();
    };
    reads("\"docs/\", \"F463/migration.md\", \"specs/open/\"");
    let refused = answer(&world, "test", &[], false);
    assert_eq!(refused.code, 1);
    assert_eq!(refused.stderr, "rust-checks: these Cargo.toml `reads` name files of specs/, whose changes run no test:\n  rust/a/: F463/migration.md\n  rust/a/: specs/open/\ngive the test a fixture, or make what it asks a check of the filing (`make file-staged`), and take the read out\n");
    assert!(calls(&world).is_empty(), "refused before any cargo");
    assert_eq!(answer(&world, "lint", &[], false).code, 0);
    reads("\".\"");
    assert_eq!(answer(&world, "test", &[], false).code, 0);
}

// The fault of check-3995: a batch of edited task files alone ran the tests of each crate that declares the whole tree.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.specs_pick_no_test.
#[test]
fn a_changed_file_of_specs_picks_no_crate_though_one_declares_the_whole_tree() {
    let (root, world) = super::changed::based("specs-alone");
    std::fs::write(
        root.join("rust/b/Cargo.toml"),
        "[package]\nname = \"b\"\n[package.metadata.karo]\nreads = [\".\"]\n",
    )
    .unwrap();
    let task = root.join("specs/open/standalone-tasks/S7.md");
    std::fs::create_dir_all(task.parent().unwrap()).unwrap();
    std::fs::write(&task, "one\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "b declares the tree"]);
    git(&root, &["branch", "-f", "base"]);
    std::fs::write(&task, "two\n").unwrap();
    std::fs::write(task.with_file_name("S8.md"), "new\n").unwrap();
    let before = calls(&world).len();
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let none = "RUST_OWN=base: 0 of 2 crate(s)";
    assert!(done.stdout.contains(none), "{}", done.stdout);
    assert!(super::changed::ran(&world, before).is_empty());
    // another file of the tree still runs it
    std::fs::write(root.join("notes.txt"), "x\n").unwrap();
    let done = answer(&world, "test", &[], false);
    assert!(done.stdout.contains(": 1 of 2 crate(s)"), "{}", done.stdout);
}
