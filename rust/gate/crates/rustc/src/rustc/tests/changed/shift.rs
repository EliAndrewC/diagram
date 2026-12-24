// What a `--own` run picks where the workspace's manifest or lock moved (`changed/shift.rs`): the crates what changed in them
// reaches, not every crate - a crate split off adds a line to each. A crate whose run reads the same at both ends is not run again.

use super::*;

const MANIFEST: &str = r#"# the tools
[workspace]
members = ["a", "b"] # each
resolver = "2"

[workspace.dependencies]
memchr = "=2.8.3"
serde = { version = "1", features = [
  "derive",
] }
old = { version = "1", package = "serde_core" }

[workspace.lints.clippy]
all = "deny"

[profile.dev]
debug = 0

[profile.dev.package."*"]
opt-level = 2

[profile.dev.package.b]
opt-level = 2
"#;

const LOCK: &str = r#"# generated
version = 4

[[package]]
name = "b"
version = "0.1.0"
dependencies = [
 "pkg-a",
 "serde",
]

[[package]]
name = "memchr"
version = "2.8.3"
source = "registry+x"
checksum = "m1"

[[package]]
name = "pkg-a"
version = "0.1.0"
dependencies = [
 "memchr",
]

[[package]]
name = "serde"
version = "1.0.1"
source = "registry+x"
checksum = "s1"
dependencies = [
 "serde_core",
]

[[package]]
name = "serde_core"
version = "1.0.1"
source = "registry+x"
checksum = "c1"
"#;

// A third crate's entry, as `cargo` writes a split's.
const SPLIT: &str =
    "\n[[package]]\nname = \"wait\"\nversion = \"0.1.0\"\ndependencies = [\n \"memchr\",\n]\n";

fn at_base(tag: &str, manifest: &str, lock: &str) -> (TempDir, Held<World>) {
    let (root, world) = based(tag);
    std::fs::write(root.join("rust/Cargo.toml"), manifest).unwrap();
    std::fs::write(root.join("rust/Cargo.lock"), lock).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the workspace"]);
    git(&root, &["branch", "-f", "base"]);
    (root, world)
}

// The crates a run picks once the workspace's two files read `manifest` and `lock`, by their letters, and its output.
fn picks((root, world): &(TempDir, Held<World>), manifest: &str, lock: &str) -> (String, String) {
    std::fs::write(root.join("rust/Cargo.toml"), manifest).unwrap();
    std::fs::write(root.join("rust/Cargo.lock"), lock).unwrap();
    let done = answer(world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    let line = done.stdout.lines().find(|l| l.contains(" crate(s) whose "));
    let names = line
        .and_then(|l| l.split_once(" - "))
        .and_then(|(_, l)| l.split_once(';'))
        .map_or("", |(n, _)| n);
    (names.replace("rust/", "").replace(", ", ""), done.stdout)
}

fn swapped(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "{from}");
    text.replacen(from, to, 1)
}

// Catches: one crate split off testing every crate.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn a_crate_split_off_picks_the_crates_it_touched_and_says_why_the_rest_were_left() {
    let tree = at_base("shift-split", MANIFEST, LOCK);
    let lock = swapped(LOCK, " \"serde\",\n]", " \"serde\",\n \"wait\",\n]") + SPLIT;
    let manifest = swapped(MANIFEST, "\"a\", \"b\"", "\"a\", \"b\", \"wait\"")
        + "\n[profile.dev.package.wait]\nopt-level = 2\n";
    let (names, said) = picks(&tree, &manifest, &lock);
    assert_eq!(names, "b", "{said}");
    assert!(said.contains("rust-checks: test RUST_OWN=base: the workspace's manifest or lock moved, yet not for the 1 crate(s) left out, each with no own file changed and its lock entry, the outside packages it reaches and their shared settings the same at both ends (502 T34) - rust/a\n"), "{said}");
}

// Catches: a dependency's move that leaves a crate it reaches untested, or tests one it does not reach.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn a_lock_change_picks_the_crates_that_reach_what_moved() {
    let tree = at_base("shift-lock", MANIFEST, LOCK);
    let memchr_two =
        "\n[[package]]\nname = \"memchr\"\nversion = \"3.0.0\"\nsource = \"registry+x\"\n";
    for (from, to, names) in [
        // outside packages: b's own, one its own names, and one it reaches through crate a
        ("checksum = \"s1\"", "checksum = \"s2\"", "b"),
        ("checksum = \"c1\"", "checksum = \"c2\"", "b"),
        ("version = \"2.8.3\"", "version = \"2.9.0\"", "ab"),
        // a member's own entry
        (
            "[\n \"memchr\",\n]",
            "[\n \"memchr\",\n \"serde_core\",\n]",
            "a",
        ),
        // the lock's own words
        ("version = 4", "version = 5", ""),
        ("# generated", "# written", ""),
        // a form it does not read
        ("version = 4", "[metadata]", "ab"),
        ("checksum = \"s1\"", "extra = \"s1\"", "ab"),
        ("checksum = \"s1\"", "checksum = s1", "ab"),
        (" \"serde_core\",\n", " \"gone\",\n", "ab"),
        // a crate with no entry of its own
        (
            "name = \"pkg-a\"\nversion",
            "name = \"pkg-c\"\nversion",
            "ab",
        ),
    ] {
        let (got, said) = picks(&tree, MANIFEST, &swapped(LOCK, from, to));
        assert_eq!(got, names, "{from} -> {to}: {said}");
    }
    // a second version beside the first: the words that named it now name two, or say which
    let two = LOCK.to_owned() + memchr_two;
    assert_eq!(picks(&tree, MANIFEST, &two).0, "ab");
    let said = swapped(&two, " \"memchr\",\n", " \"memchr 2.8.3\",\n");
    assert_eq!(picks(&tree, MANIFEST, &said).0, "");
}

// Each change of the workspace's manifest, by the crates it picks.
fn each_picks(tag: &str, moves: &[(&str, &str, &str)]) {
    let tree = at_base(tag, MANIFEST, LOCK);
    for (from, to, names) in moves {
        let (got, said) = picks(&tree, &swapped(MANIFEST, from, to), LOCK);
        assert_eq!(got, *names, "{from} -> {to}: {said}");
    }
}

// Catches: a comment in the manifest testing every crate, or a dependency's move left untested in a crate that names it.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn a_manifest_change_picks_the_crates_what_moved_reaches() {
    let moves = [
        ("# the tools", "# the Rust tools", ""),
        ("] # each", "]", ""),
        (
            "memchr = \"=2.8.3\"",
            "memchr = \"=2.8.3\"\nnew = \"1\"",
            "",
        ),
        ("\"derive\"", "\"rc\"", "b"),
        ("\"=2.8.3\"", "\"2\"", "ab"),
        // named by its `package`
        ("\"1\", package", "\"1.0\", package", "b"),
        ("\"1\", package = ", "\"1\", package=", "ab"),
        (
            "package.b]\nopt-level = 2",
            "package.b]\nopt-level = 0",
            "b",
        ),
        // an override of a package that stands at both ends, gone or added
        ("[profile.dev.package.b]\nopt-level = 2\n", "", "b"),
        (
            "[profile.dev.package.b]",
            "[profile.dev.package.memchr]\ndebug = 1\n\n[profile.dev.package.b]",
            "ab",
        ),
    ];
    each_picks("shift-manifest", &moves);
}

// Catches: a shared setting's move left untested. A lint, a profile, the profile of every dependency, the resolver, and an override this
// reads no name of are every crate's.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn a_shared_setting_s_move_picks_every_crate() {
    let moves = [
        ("all = \"deny\"", "all = \"warn\"", "ab"),
        ("debug = 0", "debug = 1", "ab"),
        ("\"*\"]\nopt-level = 2", "\"*\"]\nopt-level = 1", "ab"),
        ("resolver = \"2\"", "resolver = \"3\"", "ab"),
        (
            "[profile.dev.package.b]",
            "[profile.dev.package.\"b@1\"]",
            "ab",
        ),
    ];
    each_picks("shift-shared", &moves);
}

// Catches: a manifest written in a form this does not read taken for one that did not move.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn a_manifest_in_a_form_not_read_picks_every_crate() {
    let moves = [
        ("debug = 0", "debug", "ab"),
        ("debug = 0", "debug = \"0", "ab"),
        ("debug = 0", "debug = \"\"\"0\"\"\"", "ab"),
        ("debug = 0", "debug = \"\\t\"", "ab"),
        ("debug = 0", "debug = '0'", "ab"),
        (
            "opt-level = 2\n\n[profile.dev.package.b]\nopt-level = 2",
            "x = [",
            "ab",
        ),
    ];
    each_picks("shift-unread", &moves);
}

// A key of a shared dependency written dotted, moved at both ends: no name is read from it, so every crate's.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn a_shared_dependency_written_another_way_picks_every_crate() {
    let dotted = swapped(MANIFEST, "memchr = \"", "memchr.version = \"");
    let tree = at_base("shift-dotted", &dotted, LOCK);
    let moved = swapped(&dotted, "\"=2.8.3\"", "\"2\"");
    assert_eq!(picks(&tree, &moved, LOCK).0, "ab");
}

// Another workspace file moved beside the lock, or the lock gone: every crate's.
// Asserts COVERAGE_FLOOR_FULL.clean_result_stands.
#[test]
fn another_workspace_file_or_a_missing_lock_picks_every_crate() {
    let tree = at_base("shift-other", MANIFEST, LOCK);
    std::fs::write(tree.0.join("rust-toolchain.toml"), "[toolchain]\n").unwrap();
    assert_eq!(picks(&tree, MANIFEST, &swapped(LOCK, "= 4", "= 5")).0, "ab");
    std::fs::remove_file(tree.0.join("rust-toolchain.toml")).unwrap();
    std::fs::remove_file(tree.0.join("rust/Cargo.lock")).unwrap();
    let done = answer(&tree.1, "test", &[], false);
    assert!(done.stdout.contains(": 2 of 2 crate(s)"), "{}", done.stdout);
}
