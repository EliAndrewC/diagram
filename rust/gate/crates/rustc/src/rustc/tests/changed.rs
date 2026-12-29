// The correctness tier's crates (`changed.rs`): a `--own` run tests the crates whose own files changed since the
// revision's merge base, not the crates built on them.

use super::fakes::git;
use super::side::{built, built_in};
use super::*;

mod callers;
mod e2e;
mod shift;

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

// The side tests' two crates, `b` building on `a` and declaring it reads `scripts/`, committed and marked `base`; the world runs
// `--own base`.
pub(super) fn based(tag: &str) -> (TempDir, Held<World>) {
    let (root, world) = built(tag);
    let world = marked(&root, world);
    (root, world)
}

// `world` running `--own base`, the two crates of `root` committed and marked so.
fn marked(root: &Path, world: Held<World>) -> Held<World> {
    std::fs::write(
        root.join("rust/b/Cargo.toml"),
        "[package]\nname = \"b\"\n\n[package.metadata.karo]\nreads = [\"scripts/\"]\n\n[dependencies]\na = { path = \"../a\" }\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("scripts")).unwrap();
    std::fs::write(root.join("scripts/x.sh"), "one\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "base"]);
    git(root, &["branch", "base"]);
    world.map(|w| World {
        own: Some("base".to_owned()),
        ..w
    })
}

// The crates whose test binaries ran since `from` calls, by the binary's crate letter.
pub(super) fn ran(world: &World, from: usize) -> Vec<String> {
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
fn the_revision_is_a_test_or_lint_run_s_alone_and_names_one() {
    let parsed = args(&["test", "--own", "develop"]);
    assert_eq!(parse(&parsed), Some(("test", Vec::new(), false)));
    assert_eq!(
        super::super::changed::of(&parsed).as_deref(),
        Some("develop")
    );
    assert_eq!(super::super::changed::of(&args(&["test"])), None);
    // the landing tier's lint takes it too
    assert_eq!(
        parse(&args(&["lint", "--own", "main"])),
        Some(("lint", Vec::new(), false))
    );
    for refused in [
        &["test", "--own"][..],
        &["test", "--own", " "],
        &["lint", "--own", ""],
        &["cover", "--own", "develop"],
        &["format", "--own", "develop"],
    ] {
        assert_eq!(parse(&args(refused)), None, "{refused:?}");
    }
}

// Asserts CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion, CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation.
#[test]
fn a_crate_s_own_edit_tests_it_and_not_the_crate_built_on_it() {
    let (root, world) = based("own");
    std::fs::write(root.join("rust/a/src/lib.rs"), "pub fn moved() {}\n").unwrap();
    git(&root, &["commit", "-qam", "a moved"]);
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(ran(&world, 0), ["a"], "{}", done.stdout);
    assert!(
        done.stdout.contains("rust-checks: test RUST_OWN=base: 1 of 2 crate(s) whose own files changed since its merge base - rust/a; the crates built on them run at the develop-to-main promotion (461 T188), but those that name what it altered\n"),
        "{}",
        done.stdout
    );
    // the crate built on it, run whole, still owes its tests: the own run kept no green for it
    let before = calls(&world).len();
    let whole = world.map(|w| World { own: None, ..w });
    assert_eq!(answer(&whole, "test", &[], false).code, 0);
    assert_eq!(ran(&whole, before), ["b"]);
}

// Asserts CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion.
#[test]
fn a_declared_read_a_workspace_manifest_and_an_uncommitted_file_each_pick_their_crates() {
    let (root, world) = based("reads");
    // a file under b's declared reads, not yet committed: b alone
    std::fs::write(root.join("scripts/x.sh"), "two\n").unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    assert_eq!(ran(&world, 0), ["b"]);
    // an untracked file of a's own: a too, and b, whose read is still moved, on the program that stands (`standing.rs`)
    // a program of its own, which no `mod` line has to name
    std::fs::create_dir_all(root.join("rust/a/src/bin")).unwrap();
    std::fs::write(root.join("rust/a/src/bin/new.rs"), "fn main() {}\n").unwrap();
    let before = calls(&world).len();
    let done = answer(&world, "test", &[], false);
    assert!(done.stdout.contains(": 2 of 2 crate(s)"), "{}", done.stdout);
    assert_eq!(ran(&world, before), ["a", "b"]);
    // the workspace's lockfile is every crate's own input
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "more"]);
    git(&root, &["branch", "-f", "base"]);
    std::fs::write(root.join("rust/Cargo.lock"), "# moved\n").unwrap();
    let done = answer(&world, "test", &[], false);
    assert!(done.stdout.contains(": 2 of 2 crate(s)"), "{}", done.stdout);
}

// Asserts CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion.
#[test]
fn a_change_of_comments_alone_tests_no_crate_but_one_that_reads_the_file() {
    let (root, world) = based("quiet");
    let lib = root.join("rust/a/src/lib.rs");
    let was = std::fs::read_to_string(&lib).unwrap();
    std::fs::write(&lib, format!("// why it is so\n{was}")).unwrap();
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(done.stdout.contains(": 0 of 2 crate(s)"), "{}", done.stdout);
    assert!(ran(&world, 0).is_empty());
    // b declares it reads a's sources: its tests are asked
    let toml = root.join("rust/b/Cargo.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(&toml, text.replace("\"scripts/\"", "\"rust/a/src/\"")).unwrap();
    git(&root, &["checkout", "-q", "--", "rust/a/src/lib.rs"]);
    git(&root, &["commit", "-qam", "b reads a"]);
    git(&root, &["branch", "-f", "base"]);
    std::fs::write(&lib, format!("// why it is so\n{was}")).unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    assert_eq!(ran(&world, 0), ["b"]);
    // one word of code beside the comment, and the crate is tested
    std::fs::write(&lib, format!("// why it is so\n{was}pub fn more() {{}}\n")).unwrap();
    let done = answer(&world, "test", &[], false);
    assert!(done.stdout.contains(": 2 of 2 crate(s)"), "{}", done.stdout);
}

// Asserts CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion.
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
    // a lint names its own knob, make static's LINT_OWN=, and the landing tier's revision
    let refused = answer(&lost, "lint", &[], false);
    assert_eq!(refused.code, 1);
    assert_eq!(refused.stderr, "rust-checks: lint LINT_OWN=no-such-rev has no merge base with HEAD - name a commit or branch of this clone (the landing tier's is main, the correctness tier's develop)\n");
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
        refused
            .stderr
            .contains("test RUST_OWN=develop needs a repository"),
        "{}",
        refused.stderr
    );
    let refused = answer(&world, "lint", &[], false);
    assert_eq!(refused.code, 1);
    assert!(
        refused
            .stderr
            .contains("lint LINT_OWN=develop needs a repository"),
        "{}",
        refused.stderr
    );
}

// The crates a clippy call linted since `from` calls, by the manifest's crate letter.
fn linted(world: &World, from: usize) -> Vec<String> {
    let mut got: Vec<String> = calls(world)[from..]
        .iter()
        .filter(|c| c.starts_with("clippy"))
        .filter_map(|c| c.split("/rust/").nth(1))
        .filter_map(|c| c.split('/').next())
        .map(str::to_owned)
        .collect();
    got.sort();
    got.dedup();
    got
}

// The lane's gates lint `--own origin/main`: a change to what clippy reads for every crate - the toolchain, `clippy.toml`,
// the workspace manifest's `[workspace.lints]`, the lockfile - is every crate's own input, so it lints the whole workspace.
#[test]
fn a_lint_setting_or_toolchain_change_lints_every_crate() {
    let (root, world) = based("lint-whole");
    for (file, text) in [
        ("clippy.toml", "too-many-arguments-threshold = 9\n"),
        ("rust-toolchain.toml", "[toolchain]\nchannel = \"1.90\"\n"),
        (
            "rust/Cargo.toml",
            "[workspace]\n\n[workspace.lints.clippy]\npedantic = \"warn\"\n",
        ),
        ("rust/Cargo.lock", "# moved\n"),
    ] {
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "before", "--allow-empty"]);
        git(&root, &["branch", "-f", "base"]);
        std::fs::write(root.join(file), text).unwrap();
        let before = calls(&world).len();
        let done = answer(&world, "lint", &[], false);
        assert_eq!(done.code, 0, "{file}: {}", done.stderr);
        assert_eq!(linted(&world, before), ["a", "b"], "{file}");
    }
}

#[test]
fn a_crate_s_own_edit_lints_it_and_not_the_crate_built_on_it_nor_a_declared_read() {
    let (root, world) = based("lint-own");
    // b's declared read moved: a lint key reads no declared file, so no crate is owed a lint
    std::fs::write(root.join("scripts/x.sh"), "two\n").unwrap();
    let done = answer(&world, "lint", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert!(linted(&world, 0).is_empty(), "{:?}", calls(&world));
    assert!(
        done.stdout
            .contains("rust-checks: lint LINT_OWN=base: 0 of 2 crate(s)"),
        "{}",
        done.stdout
    );
    std::fs::write(
        root.join("rust/a/src/lib.rs"),
        "//! moved\npub fn moved() {}\n",
    )
    .unwrap();
    git(&root, &["commit", "-qam", "a moved"]);
    let before = calls(&world).len();
    let done = answer(&world, "lint", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(linted(&world, before), ["a"], "{:?}", calls(&world));
    assert!(
        done.stdout.contains("rust-checks: lint LINT_OWN=base: 1 of 2 crate(s) whose own files changed since its merge base - rust/a; the crates built on them are not linted here (462 T581)\n"),
        "{}",
        done.stdout
    );
    // run whole, the crate built on it still owes its lint
    let before = calls(&world).len();
    let whole = world.map(|w| World { own: None, ..w });
    assert_eq!(answer(&whole, "lint", &[], false).code, 0);
    assert_eq!(linted(&whole, before), ["b"]);
}

// Asserts CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion.
#[test]
fn a_file_a_crate_compiles_in_is_its_own() {
    let (root, world) = based("compiled");
    std::fs::create_dir_all(root.join("data")).unwrap();
    std::fs::write(root.join("data/table.tsv"), "one\n").unwrap();
    std::fs::write(
        root.join("rust/a/src/lib.rs"),
        "const T: &str = include_str!(\"../../../data/table.tsv\");\n",
    )
    .unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "a compiles in a table"]);
    git(&root, &["branch", "-f", "base"]);
    // the table outside every crate's directory and declared reads moves: the crate that compiles it in alone
    std::fs::write(root.join("data/table.tsv"), "two\n").unwrap();
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let picked = ": 1 of 2 crate(s) whose own files changed since its merge base - rust/a;";
    assert!(done.stdout.contains(picked), "{}", done.stdout);
}

// Asserts CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion.
#[test]
fn a_crate_s_claude_md_is_no_input_of_its_own_unless_compiled_in_or_declared_read() {
    let (root, world) = based("notes");
    let whole = world.map(|w| World { own: None, ..w });
    assert_eq!(answer(&whole, "test", &[], false).code, 0);
    // a crate's notes on its code, its CLAUDE.md, move: its kept green stands
    std::fs::write(root.join("rust/a/CLAUDE.md"), "# a\n").unwrap();
    let before = calls(&whole).len();
    assert_eq!(answer(&whole, "test", &[], false).code, 0);
    assert!(!asked(&whole, before), "{:?}", &calls(&whole)[before..]);
    // and a `--own` run picks no crate for them
    let world = whole.map(|w| World {
        own: Some("base".to_owned()),
        ..w
    });
    let done = answer(&world, "test", &[], false);
    assert!(done.stdout.contains(": 0 of 2 crate(s)"), "{}", done.stdout);
    // compiled in, they are the crate's own again: picked, and its kept green moves
    std::fs::write(
        root.join("rust/a/src/lib.rs"),
        "const N: &str = include_str!(\"../CLAUDE.md\");\n",
    )
    .unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "a compiles in its notes"]);
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    git(&root, &["branch", "-f", "base"]);
    std::fs::write(root.join("rust/a/CLAUDE.md"), "# a moved\n").unwrap();
    let before = calls(&world).len();
    let done = answer(&world, "test", &[], false);
    assert!(
        done.stdout
            .contains(": 1 of 2 crate(s) whose own files changed since its merge base - rust/a;"),
        "{}",
        done.stdout
    );
    assert!(asked(&world, before), "{:?}", &calls(&world)[before..]);
    // under a declared read, they pick the crate that reads them
    std::fs::create_dir_all(root.join("scripts/n")).unwrap();
    std::fs::write(root.join("scripts/n/CLAUDE.md"), "# n\n").unwrap();
    let done = answer(&world, "test", &[], false);
    assert!(done.stdout.contains(": 2 of 2 crate(s)"), "{}", done.stdout);
}

// Asserts CHECK_RUN_AT_LATEST_STAGE.correctness_at_promotion.
#[test]
fn a_crate_s_guide_parts_are_notes_as_its_claude_md_is() {
    let (root, world) = based("guide");
    let whole = world.map(|w| World { own: None, ..w });
    assert_eq!(answer(&whole, "test", &[], false).code, 0);
    // a row edit in a part its CLAUDE.md was split into (as `rust/guard/guide/NN-*.md`): its kept green stands
    std::fs::create_dir_all(root.join("rust/a/guide")).unwrap();
    std::fs::write(
        root.join("rust/a/guide/01-crate.md"),
        "| row |
",
    )
    .unwrap();
    let before = calls(&whole).len();
    assert_eq!(answer(&whole, "test", &[], false).code, 0);
    assert!(!asked(&whole, before), "{:?}", &calls(&whole)[before..]);
    // and a `--own` run picks no crate for it
    let world = whole.map(|w| World {
        own: Some("base".to_owned()),
        ..w
    });
    let done = answer(&world, "test", &[], false);
    assert!(done.stdout.contains(": 0 of 2 crate(s)"), "{}", done.stdout);
}

// Was crate `a`'s test build asked since `from` calls: did its kept key move?
fn asked(world: &World, from: usize) -> bool {
    calls(world)[from..]
        .iter()
        .any(|c| c.starts_with("test --no-run") && c.ends_with("/rust/a/Cargo.toml"))
}
