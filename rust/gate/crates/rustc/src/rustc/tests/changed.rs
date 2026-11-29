//! The correctness tier's crates (feature 461 T188, `changed.rs`): a `--own` run tests the crates whose own files changed since the
//! revision's merge base, not the crates built on them.

use super::side::built;
use super::*;

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

fn git(root: &Path, words: &[&str]) {
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(words)
        .output()
        .unwrap();
    assert!(done.status.success(), "git {words:?}");
}

/// The side tests' two crates, `b` building on `a` and declaring it reads `scripts/`, committed and marked `base`; the world runs
/// `--own base`.
fn based(tag: &str) -> (TempDir, Held<World>) {
    let (root, world) = built(tag);
    std::fs::write(
        root.join("rust/b/Cargo.toml"),
        "[package]\nname = \"b\"\n\n[package.metadata.l7r]\nreads = [\"scripts/\"]\n\n[dependencies]\na = { path = \"../a\" }\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("scripts")).unwrap();
    std::fs::write(root.join("scripts/x.sh"), "one\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["branch", "base"]);
    let world = world.map(|w| World {
        own: Some("base".to_owned()),
        ..w
    });
    (root, world)
}

/// The crates whose test binaries ran since `from` calls, by the binary's crate letter.
fn ran(world: &World, from: usize) -> Vec<String> {
    let mut got: Vec<String> = calls(world)[from..]
        .iter()
        .filter_map(|c| c.strip_prefix("exe "))
        .filter_map(|c| c.split('-').next())
        .map(str::to_owned)
        .collect();
    got.sort();
    got.dedup();
    got
}

#[test]
fn the_revision_is_a_test_run_s_alone_and_names_one() {
    let parsed = args(&["test", "--own", "develop"]);
    assert_eq!(parse(&parsed), Some(("test", Vec::new(), false)));
    assert_eq!(
        super::super::changed::of(&parsed).as_deref(),
        Some("develop")
    );
    assert_eq!(super::super::changed::of(&args(&["test"])), None);
    for refused in [
        &["test", "--own"][..],
        &["test", "--own", " "],
        &["lint", "--own", "develop"],
        &["cover", "--own", "develop"],
    ] {
        assert_eq!(parse(&args(refused)), None, "{refused:?}");
    }
}

#[test]
fn a_crate_s_own_edit_tests_it_and_not_the_crate_built_on_it() {
    let (root, world) = based("own");
    std::fs::write(root.join("rust/a/src/lib.rs"), "//! moved\n").unwrap();
    git(&root, &["commit", "-qam", "a moved"]);
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(ran(&world, 0), ["a"], "{}", done.stdout);
    assert!(
        done.stdout.contains("rust-checks: test RUST_OWN=base: 1 of 2 crate(s) whose own files changed since its merge base - rust/a; the crates built on them run at the develop-to-main promotion (461 T188)\n"),
        "{}",
        done.stdout
    );
    // the crate built on it, run whole, still owes its tests: the own run kept no green for it
    let before = calls(&world).len();
    let whole = world.map(|w| World { own: None, ..w });
    assert_eq!(answer(&whole, "test", &[], false).code, 0);
    assert_eq!(ran(&whole, before), ["b"]);
}

#[test]
fn a_declared_read_a_workspace_manifest_and_an_uncommitted_file_each_pick_their_crates() {
    let (root, world) = based("reads");
    // a file under b's declared reads, not yet committed: b alone
    std::fs::write(root.join("scripts/x.sh"), "two\n").unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    assert_eq!(ran(&world, 0), ["b"]);
    // an untracked file of a's own: a too (b's green on this tree stands)
    std::fs::write(root.join("rust/a/src/new.rs"), "//! new\n").unwrap();
    let before = calls(&world).len();
    let done = answer(&world, "test", &[], false);
    assert!(done.stdout.contains(": 2 of 2 crate(s)"), "{}", done.stdout);
    assert_eq!(ran(&world, before), ["a"]);
    // the workspace's lockfile is every crate's own input
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "more"]);
    git(&root, &["branch", "-f", "base"]);
    std::fs::write(root.join("rust/Cargo.lock"), "# moved\n").unwrap();
    let done = answer(&world, "test", &[], false);
    assert!(done.stdout.contains(": 2 of 2 crate(s)"), "{}", done.stdout);
}

#[test]
fn nothing_changed_tests_nothing_and_an_unknown_revision_is_refused() {
    let (root, world) = based("none");
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(ran(&world, 0).is_empty());
    assert!(done.stdout.contains("RUST_OWN=base: 0 of 2 crate(s) whose own files changed since its merge base; the crates"), "{}", done.stdout);
    // a file no crate owns or reads picks none
    std::fs::write(root.join("Makefile"), "x:\n").unwrap();
    assert!(answer(&world, "test", &[], false)
        .stdout
        .contains(": 0 of 2"));
    let lost = world.map(|w| World {
        own: Some("no-such-rev".to_owned()),
        ..w
    });
    let refused = answer(&lost, "test", &[], false);
    assert_eq!(refused.code, 1);
    assert_eq!(refused.stderr, "rust-checks: test RUST_OWN=no-such-rev has no merge base with HEAD - name a commit or branch of this clone (the correctness tier's is develop)\n");
}

#[test]
fn outside_a_repository_no_delta_can_be_taken() {
    let (root, ..) = two_crates();
    let world = world_with(&root, "exit 0").map(|w| World {
        own: Some("develop".to_owned()),
        ..w
    });
    let refused = answer(&world, "test", &[], false);
    assert_eq!(refused.code, 1);
    assert!(
        refused.stderr.contains("needs a repository"),
        "{}",
        refused.stderr
    );
}
