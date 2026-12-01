//! A crate named by its bare name (461 T264): resolved to its directory when one crate under `rust/` bears it, else refused with
//! the exact `CRATE=` to pass.

use super::{dispatch, two_crates, world_with};

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

/// `rust/a`, `rust/b`, and under a family `rust/g/crates/a` (a second `a`) and `rust/g/crates/c`.
fn family() -> l7r_shared::tempdir::TempDir {
    let (root, ..) = two_crates();
    for name in ["a", "c"] {
        let dir = root.join(format!("rust/g/crates/{name}"));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\n").unwrap();
        std::fs::write(dir.join("src/lib.rs"), "//! x\n").unwrap();
    }
    root
}

#[test]
fn a_bare_name_one_crate_bears_is_that_crate() {
    let root = family();
    let world = world_with(&root, "exit 0");
    let done = dispatch(&world, &words(&["dead", "--crate", "c rust/b"]));
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(
        done.stdout.contains("--crate c is rust/g/crates/c"),
        "{}",
        done.stdout
    );
    assert!(
        done.stdout.contains("dead clean on 2 crate(s)"),
        "{}",
        done.stdout
    );
}

#[test]
fn a_bare_name_two_crates_bear_is_refused_with_each_path() {
    let root = family();
    let world = world_with(&root, "exit 0");
    let done = dispatch(&world, &words(&["test", "--crate", "a"]));
    assert_eq!(done.code, 2);
    assert!(done.stderr.contains("CRATE=\"rust/a\""), "{}", done.stderr);
    assert!(
        done.stderr.contains("CRATE=\"rust/g/crates/a\""),
        "{}",
        done.stderr
    );
}

#[test]
fn a_name_no_crate_bears_is_refused_with_the_form_to_pass() {
    let root = family();
    let world = world_with(&root, "exit 0");
    let done = dispatch(&world, &words(&["test", "--crate", "nope"]));
    assert_eq!(done.code, 2);
    assert!(done.stderr.contains("no crate"), "{}", done.stderr);
    assert!(done.stderr.contains("CRATE=\""), "{}", done.stderr);
    // a path that names no crate is refused too, with the crate its last word names
    let done = dispatch(&world, &words(&["test", "--crate", "rust/c"]));
    assert_eq!(done.code, 2);
    assert!(
        done.stderr.contains("CRATE=\"rust/g/crates/c\""),
        "{}",
        done.stderr
    );
    // the format of the changed files reads the same names
    let done = dispatch(&world, &words(&["format", "--changed", "--crate", "nope"]));
    assert_eq!(done.code, 2);
}

#[test]
fn a_crate_s_manifest_named_stands_as_given() {
    let root = family();
    let world = world_with(&root, "exit 0");
    let done = dispatch(&world, &words(&["dead", "--crate", "rust/b/Cargo.toml"]));
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(
        !done.stdout.contains("--crate rust/b/Cargo.toml is"),
        "{}",
        done.stdout
    );
}
