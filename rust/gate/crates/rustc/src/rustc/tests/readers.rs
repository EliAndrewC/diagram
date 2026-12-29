// The tests that read the tree, keyed apart: a crate that names its tree-reading tests (`[package.metadata.karo] readers`) runs only them
// where its test binaries already passed whole and only what it declares it reads moved.

use super::*;

// A cargo whose test build names one executable, `exe` beside it; every other call passes.
fn one_binary(c: &fakes::Call) -> Ran {
    if c.opens("test --no-run") {
        return fakes::says(0, &fakes::names(c, "exe", "lib"));
    }
    fakes::says(0, "")
}

// Crate `a` reads `scripts/` and names `tree::reads` its one reader; `b` reads nothing. `exe` is the fake build's binary.
fn readers_world() -> (TempDir, Held<World>) {
    let (root, a, _) = kept_crates();
    std::fs::write(
        &a,
        "[package]\n[package.metadata.karo]\nreads = [\"scripts/\"]\n# the one test that reads scripts/\nreaders = [\"tree::reads\"]\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("scripts")).unwrap();
    std::fs::write(root.join("scripts/x.sh"), "one\n").unwrap();
    let world = fakes::world_of(&root, one_binary);
    test_binary(&world.target.join("exe"), "binary one");
    (root, world)
}

// The calls of `exe`, each with its words.
fn exe_calls(world: &World) -> Vec<String> {
    calls(world)
        .into_iter()
        .filter(|c| c.starts_with("exe exe"))
        .collect()
}

const WHOLE: &str = "exe exe -Z unstable-options --report-time";
const READERS: &str = "exe exe -Z unstable-options --report-time tree::reads";

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart.
#[test]
fn a_moved_read_over_a_binary_that_passed_whole_runs_the_named_readers_alone() {
    let (root, world) = readers_world();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    assert_eq!(exe_calls(&world), [WHOLE, WHOLE]);
    // a declared read moved, the binary did not: the readers alone run, and their green is the crate's
    std::fs::write(root.join("scripts/x.sh"), "two\n").unwrap();
    let read = answer(&world, "test", &[], false);
    assert_eq!(read.code, 0, "{}", read.stderr);
    assert_eq!(exe_calls(&world)[2..], [READERS]);
    assert!(
        read.stdout.contains("rust-checks: test on rust/a: its binary passed whole and only what its tests declare they read moved - its readers alone run: tree::reads\n"),
        "{}",
        read.stdout
    );
    assert!(answer(&world, "test", &[], false)
        .stdout
        .contains("test unchanged on rust/a"));
    assert_eq!(exe_calls(&world).len(), 3);
    // a red readers' run is kept as no green: the next asks them again
    fakes::binary(&world.target.join("exe"), "binary one, red", |c| {
        if c.told("red") {
            return fakes::says(101, "");
        }
        fakes::says(0, "test result: ok. 1 passed\n")
    });
    std::fs::write(world.target.join("red"), "").unwrap();
    // the binary's bytes moved with its script: a whole run, red, keeps nothing
    std::fs::write(root.join("scripts/x.sh"), "three\n").unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 1);
    std::fs::remove_file(world.target.join("red")).unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    assert_eq!(exe_calls(&world)[3..], [WHOLE, WHOLE]);
    std::fs::write(world.target.join("red"), "").unwrap();
    std::fs::write(root.join("scripts/x.sh"), "four\n").unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 1);
    std::fs::remove_file(world.target.join("red")).unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    assert_eq!(exe_calls(&world)[5..], [READERS, READERS]);
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart.
#[test]
fn a_crate_naming_no_readers_or_a_builder_s_filter_runs_as_before() {
    let (root, world) = readers_world();
    let a = root.join("rust/a/Cargo.toml");
    std::fs::write(
        &a,
        "[package]\n[package.metadata.karo]\nreads = [\"scripts/\"]\n",
    )
    .unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    std::fs::write(root.join("scripts/x.sh"), "two\n").unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    assert_eq!(exe_calls(&world), [WHOLE, WHOLE, WHOLE]);
    // a builder's filter is its own words, never widened by the readers'
    std::fs::write(
        &a,
        "[package]\n[package.metadata.karo]\nreads = [\"scripts/\"]\nreaders = [\"tree::reads\"]\n",
    )
    .unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    std::fs::write(root.join("scripts/x.sh"), "three\n").unwrap();
    let only = world.map(|w| World {
        only: vec!["a::other".to_owned()],
        ..w
    });
    assert_eq!(answer(&only, "test", &["rust/a".to_owned()], false).code, 0);
    assert_eq!(
        exe_calls(&only).last().unwrap(),
        "exe exe -Z unstable-options --report-time a::other"
    );
}

// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart.
#[test]
fn every_test_that_names_the_tree_is_a_named_reader_or_the_run_is_refused() {
    let (root, world) = readers_world();
    let src = root.join("rust/a/src");
    std::fs::create_dir_all(src.join("tree")).unwrap();
    std::fs::write(
        src.join("lib.rs"),
        "mod tree;\nconst R: &str = env!(\"CARGO_MANIFEST_DIR\");\nfn g() { top() }\n",
    )
    .unwrap();
    // a test that names the tree, a helper whose callers do, and a module-wide reader
    std::fs::write(
        src.join("tree.rs"),
        "mod deep;\n#[test]\nfn reads() { let _ = env!(\"CARGO_MANIFEST_DIR\"); }\nfn real() -> String { top() }\n#[test]\n#[ignore]\nfn helped() { real(); }\n#[test]\nfn plain() {}\n",
    )
    .unwrap();
    std::fs::write(src.join("tree/deep.rs"), "fn f() { toplevel() }\n").unwrap();
    let a = root.join("rust/a/Cargo.toml");
    let found = [a.clone()];
    assert_eq!(
        unnamed_readers(&root, &found),
        [
            "rust/a/src/lib.rs:2 (the crate's root)".to_owned(),
            "rust/a/src/lib.rs:3 g".to_owned(),
            "rust/a/src/tree/deep.rs:1 tree::deep::f".to_owned(),
            "rust/a/src/tree.rs:4 tree::real".to_owned()
        ]
    );
    let refused = answer(&world, "test", &[], false);
    assert_eq!(refused.code, 1);
    assert_eq!(refused.stderr, "rust-checks: these tests name the tree outside their crate (CARGO_MANIFEST_DIR, top(), toplevel()), but their crate's Cargo.toml names other readers (`readers`), so a run of the readers alone would skip them:\n  rust/a/src/lib.rs:2 (the crate's root)\n  rust/a/src/lib.rs:3 g\n  rust/a/src/tree/deep.rs:1 tree::deep::f\n  rust/a/src/tree.rs:4 tree::real\nadd each test that reaches it - its path, or its module's ending in `::` - to `readers = [...]` beside `reads`\n");
    assert!(calls(&world).is_empty(), "refused before any cargo");
    std::fs::write(
        &a,
        "[package]\n[package.metadata.karo]\nreads = [\"scripts/\"]\nreaders = [\"tree::reads\", \"tree::helped\", \"tree::deep::\"]\n",
    )
    .unwrap();
    assert_eq!(
        unnamed_readers(&root, &found).len(),
        2,
        "the root's two lines alone"
    );
    // a line in no function of a module below the root: that module named whole, `tree::flat::`
    std::fs::write(
        src.join("tree/flat.rs"),
        "const R: &str = env!(\"CARGO_MANIFEST_DIR\");\n",
    )
    .unwrap();
    assert!(unnamed_readers(&root, &found)
        .contains(&"rust/a/src/tree/flat.rs:1 tree::flat::".to_owned()));
    std::fs::write(
        &a,
        "[package]\n[package.metadata.karo]\nreads = [\"scripts/\"]\nreaders = [\"tree::reads\", \"tree::helped\", \"tree::deep::\", \"tree::flat::\"]\n",
    )
    .unwrap();
    assert_eq!(unnamed_readers(&root, &found).len(), 2);
    std::fs::write(src.join("lib.rs"), "mod tree;\n").unwrap();
    assert!(unnamed_readers(&root, &found).is_empty());
    // a crate naming no readers is never asked
    std::fs::write(
        &a,
        "[package]\n[package.metadata.karo]\nreads = [\"scripts/\"]\n",
    )
    .unwrap();
    assert!(unnamed_readers(&root, &found).is_empty());
    assert_eq!(declared_readers(&a), Vec::<String>::new());
}

// Under `"."` the crate's own files and the workspace's manifests stay in the binaries' key without the reads: any of its tests may
// read them, so a move there runs the whole crate.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart.
#[test]
fn under_the_whole_tree_the_crate_s_own_files_and_the_manifests_run_it_whole() {
    let (root, world) = readers_world();
    std::fs::write(
        root.join("rust/a/Cargo.toml"),
        "[package]\n[package.metadata.karo]\nreads = [\".\"]\nreaders = [\"tree::reads\"]\n",
    )
    .unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    std::fs::write(root.join("scripts/x.sh"), "two\n").unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    std::fs::write(root.join("rust/a/fixture.txt"), "one\n").unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    std::fs::write(root.join("rust/Cargo.toml"), "[workspace]\n# moved\n").unwrap();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    // a's runs: whole, its readers, whole on its own file, whole on the manifest's comment (b, which reads
    // no file of the tree, stands over it)
    assert_eq!(exe_calls(&world), [WHOLE, WHOLE, READERS, WHOLE, WHOLE]);
}

// A helper whose callers in its own file are named tests, but which an unnamed test of another file also calls, is no helper of the
// named ones alone. Its callers are looked for wherever its visibility reaches: a private one's module and the modules under it, any
// other's the crate's every file.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart.
#[test]
fn a_helper_called_from_another_file_by_an_unnamed_test_is_refused() {
    let (root, _world) = readers_world();
    let src = root.join("rust/a/src");
    std::fs::create_dir_all(src.join("tree")).unwrap();
    std::fs::write(src.join("lib.rs"), "mod tree;\nmod other;\n").unwrap();
    std::fs::write(
        src.join("tree.rs"),
        "mod deep;\npub(crate) fn real() -> String { top() }\nfn own() -> String { top() }\n#[test]\nfn reads() { real(); own(); }\n",
    )
    .unwrap();
    // `deep` sits under `tree`, so it reaches the private `own`; `other` reaches only the `pub(crate)` `real`
    std::fs::write(
        src.join("tree/deep.rs"),
        "#[test]\nfn sees() { super::own(); }\n",
    )
    .unwrap();
    std::fs::write(
        src.join("other.rs"),
        "/// not a call: real() in a comment\n#[test]\nfn uses() { crate::tree::real(); let _ = \"own()\"; }\n",
    )
    .unwrap();
    let found = [root.join("rust/a/Cargo.toml")];
    assert_eq!(
        unnamed_readers(&root, &found),
        [
            "rust/a/src/tree.rs:2 tree::real".to_owned(),
            "rust/a/src/tree.rs:3 tree::own".to_owned()
        ]
    );
    std::fs::write(
        root.join("rust/a/Cargo.toml"),
        "[package]\n[package.metadata.karo]\nreads = [\"scripts/\"]\nreaders = [\"tree::reads\", \"other::uses\", \"tree::deep::\"]\n",
    )
    .unwrap();
    assert!(unnamed_readers(&root, &found).is_empty());
    // a call outside any function - a static's initializer - is a caller no test is
    std::fs::write(
        src.join("other.rs"),
        "static S: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| crate::tree::real());\n",
    )
    .unwrap();
    assert_eq!(
        unnamed_readers(&root, &found),
        ["rust/a/src/tree.rs:2 tree::real".to_owned()]
    );
}

// A line naming the tree after a named test's body, outside every function, is its module's. A function ends at its closing brace, a `{`
// or `}` in a string, a character or a comment not counted, after an escaped quote `'\''` too.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart.
#[test]
fn a_module_item_after_a_named_test_s_body_is_its_module_s() {
    let (root, _world) = readers_world();
    let src = root.join("rust/a/src");
    std::fs::write(src.join("lib.rs"), "mod tree;\n").unwrap();
    std::fs::write(
        src.join("tree.rs"),
        "#[test]\nfn reads() {\n    let _ = (\"}\\\"}\", '}', '{', '\\'','{', r#\"{\"#, br\"}\"); /* { /* } */ } */ // }\n    let _: &'static str = env!(\"CARGO_MANIFEST_DIR\");\n}\nstatic S: &str = env!(\"CARGO_MANIFEST_DIR\");\ntrait T { fn t(&self) -> [u8; 2]; }\nconst C: &str = env!(\"CARGO_MANIFEST_DIR\");\nfn open() {\n    { top() }\n",
    )
    .unwrap();
    let found = [root.join("rust/a/Cargo.toml")];
    // a function never closed runs to the file's end
    assert_eq!(
        unnamed_readers(&root, &found),
        [
            "rust/a/src/tree.rs:6 tree::".to_owned(),
            "rust/a/src/tree.rs:8 tree::".to_owned(),
            "rust/a/src/tree.rs:10 tree::open".to_owned()
        ]
    );
    std::fs::write(
        root.join("rust/a/Cargo.toml"),
        "[package]\n[package.metadata.karo]\nreads = [\"scripts/\"]\nreaders = [\"tree::\"]\n",
    )
    .unwrap();
    assert!(unnamed_readers(&root, &found).is_empty());
}

// A test in an inline module (`mod tests { }`) is named by its true path, the module's name in it: `tree::tests::reads`. Its helpers'
// callers and its module's own lines read the same way, a nested module's too.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart.
#[test]
fn a_test_in_an_inline_module_is_named_by_its_true_path() {
    let (root, _world) = readers_world();
    let src = root.join("rust/a/src");
    std::fs::write(src.join("lib.rs"), "mod tree;\n").unwrap();
    std::fs::write(
        src.join("tree.rs"),
        "fn plain() {}\n#[cfg(test)]\nmod tests {\n    const C: &str = env!(\"CARGO_MANIFEST_DIR\");\n    fn helper() -> String { top() }\n    #[test]\n    fn reads() { helper(); }\n    pub(crate) mod deep {\n        #[test]\n        fn far() { toplevel(); }\n    }\n}\nconst D: &str = env!(\"CARGO_MANIFEST_DIR\");\n",
    )
    .unwrap();
    let found = [root.join("rust/a/Cargo.toml")];
    assert_eq!(
        unnamed_readers(&root, &found),
        [
            "rust/a/src/tree.rs:4 tree::tests::".to_owned(),
            "rust/a/src/tree.rs:5 tree::tests::helper".to_owned(),
            "rust/a/src/tree.rs:10 tree::tests::deep::far".to_owned(),
            "rust/a/src/tree.rs:13 tree::".to_owned()
        ]
    );
    std::fs::write(
        root.join("rust/a/Cargo.toml"),
        "[package]\n[package.metadata.karo]\nreads = [\"scripts/\"]\nreaders = [\"tree::tests::reads\", \"tree::tests::deep::far\"]\n",
    )
    .unwrap();
    assert_eq!(
        unnamed_readers(&root, &found),
        [
            "rust/a/src/tree.rs:4 tree::tests::".to_owned(),
            "rust/a/src/tree.rs:13 tree::".to_owned()
        ]
    );
    std::fs::write(
        root.join("rust/a/Cargo.toml"),
        "[package]\n[package.metadata.karo]\nreads = [\"scripts/\"]\nreaders = [\"tree::tests::\", \"tree::\"]\n",
    )
    .unwrap();
    assert!(unnamed_readers(&root, &found).is_empty());
}

// A method of the same name (`self.top()`, `stack.toplevel()`) names no tree: a parser may keep a stack whose `top()` its own code
// calls. The free `top()` still names it.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart.
#[test]
fn a_method_called_top_names_no_tree() {
    let (root, _world) = readers_world();
    let src = root.join("rust/a/src");
    std::fs::write(src.join("lib.rs"), "mod tree;\n").unwrap();
    std::fs::write(
        src.join("tree.rs"),
        "fn peek(s: &S) -> bool { s.top() == s.toplevel() }\nfn real() -> String { top() }\n",
    )
    .unwrap();
    let found = [root.join("rust/a/Cargo.toml")];
    assert_eq!(
        unnamed_readers(&root, &found),
        ["rust/a/src/tree.rs:2 tree::real".to_owned()]
    );
}

// The word test asked before a pattern steps over a line's visibility and passes each form the patterns meet: a function, an item or an
// `impl` it wrongly turned away would be missing from the pick, and its tests with it.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn a_line_s_opening_word_is_read_past_its_visibility() {
    let words = ["fn", "const", "unsafe", "macro_rules"];
    for line in [
        "fn a() {",
        "    pub fn a() {",
        "\tpub(crate) const fn a() {",
        "pub(in crate::x)  unsafe fn a() {",
        "macro_rules! m {",
        "pub\tfn a()",
        "fn",
    ] {
        assert!(super::super::kept::opens(line, &words), "{line}");
    }
    for line in [
        "",
        "    let a = fn_of();",
        "fn_of(a);",
        "pub(crate struct",
        "publish fn a()",
        "pub struct S;",
        "} fn a()",
    ] {
        assert!(!super::super::kept::opens(line, &words), "{line}");
    }
}
