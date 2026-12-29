// A crate added to the workspace, split off or taken away: its entry in `rust/Cargo.lock` and its line in `rust/Cargo.toml` run no test
// of a crate whose binary stands (`kept/outside.rs`; the telling of a build is `alone_units.rs`'s).

use super::kept::{binary_world, test_runs};
use super::*;

pub(super) const SERDE: &str =
    "[[package]]\nname = \"serde\"\nversion = \"1.0.1\"\nsource = \"registry\"\n";
pub(super) const ONE: &str =
    "[[package]]\nname = \"one\"\nversion = \"0.1.0\"\ndependencies = [\n \"serde\",\n]\n";
pub(super) const TWO: &str = "[[package]]\nname = \"two\"\nversion = \"0.1.0\"\n";

// The workspace's two files over `members`, the lock's packages in `lock`, a blank line between two as cargo writes them.
pub(super) fn files(root: &Path, members: &str, lock: &[&str]) {
    let manifest = format!("[workspace]\nmembers = [{members}]\nresolver = \"2\"\n");
    std::fs::write(root.join("rust/Cargo.toml"), manifest).unwrap();
    let lock = format!("version = 4\n\n{}", lock.join("\n"));
    std::fs::write(root.join("rust/Cargo.lock"), lock).unwrap();
}

// Catches a kept result dropped for another crate's entry, and one kept over an outside package's move or a file the tests read. Each
// crate is still built: cargo says whether its program moved.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn a_crate_added_builds_each_crate_and_runs_no_test_of_one_whose_binary_stands() {
    let (root, world) = binary_world();
    let runs = || {
        assert_eq!(answer(&world, "test", &[], false).code, 0);
        test_runs(&world)
    };
    let builds = || {
        let asked = calls(&world);
        asked.iter().filter(|c| c.contains("--no-run")).count()
    };
    files(&root, "\"a\"", &[ONE, SERDE]);
    assert_eq!((runs(), builds()), (2, 2));
    files(&root, "\"a\", \"two\"", &[ONE, SERDE, TWO]);
    assert_eq!((runs(), builds()), (2, 4));
    // an outside package moved: both run
    let newer = SERDE.replace("1.0.1", "1.0.2");
    files(&root, "\"a\"", &[ONE, &newer]);
    assert_eq!(runs(), 4);
    // a crate whose tests read the lock reads every entry
    let reads = "[package]\n[package.metadata.karo]\nreads = [\"rust/Cargo.lock\"]\n";
    std::fs::write(root.join("rust/a/Cargo.toml"), reads).unwrap();
    assert_eq!(runs(), 5);
    files(&root, "\"a\"", &[ONE, &newer, TWO]);
    assert_eq!(runs(), 6);
}

// Catches a manifest's setting for every crate left out with the members, and one of a form not read taken as understood: its whole
// text is its id then.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn a_manifest_says_all_but_its_members() {
    let id = |text: &str| super::super::kept::outside::id("rust/Cargo.toml", text);
    let one = id("[workspace]\nmembers = [\"a\"]\nresolver = \"2\"\n");
    assert!(one.is_some());
    let more =
        "[workspace]\nexclude = [\"x\"]\nmembers = [\n \"a\",\n \"b\",\n]\nresolver = \"2\"\n";
    assert_eq!(one, id(more));
    assert_ne!(
        one,
        id("[workspace]\nmembers = [\"a\"]\nresolver = \"1\"\n")
    );
    let profile = "[workspace]\nresolver = \"2\"\n[profile.dev]\nopt-level = 0\n";
    assert_ne!(one, id(profile));
    assert_eq!(id("x = \"\"\"\n"), None);
}
