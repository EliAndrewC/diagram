// The files only a crate's own tests compile: a dependency's `#[cfg(test)]` module files, and the modules they declare, move no key of a
// crate built on it. Otherwise an edit of one test file would have every dependent's instrumented and counting test binaries built
// again.

use super::super::kept::{code_ids, verdict_key_with, AllViews};
use super::*;

// The nested crates, mid holding a test module with a module of its own, a `#[path]` test module and a plain module.
fn with_tests() -> (TempDir, PathBuf, PathBuf, PathBuf) {
    let (root, g, mid, low) = nested_crates();
    let src = root.join("rust/g/crates/mid/src");
    std::fs::create_dir_all(src.join("tests")).unwrap();
    std::fs::write(
        src.join("lib.rs"),
        "pub fn mid_only() { low_used(); }\nmod inner;\n#[cfg(test)]\nmod tests;\n#[cfg(test)]\n#[path = \"lib_more_tests.rs\"]\nmod more;\n",
    )
    .unwrap();
    std::fs::write(src.join("inner.rs"), "pub fn i() {}\n").unwrap();
    std::fs::write(src.join("tests.rs"), "mod deep;\n#[test]\nfn t() {}\n").unwrap();
    std::fs::write(src.join("tests/deep.rs"), "#[test]\nfn d() {}\n").unwrap();
    std::fs::write(src.join("lib_more_tests.rs"), "#[test]\nfn m() {}\n").unwrap();
    (root, g, mid, low)
}

const MID: &str = "rust/g/crates/mid/src";

// Each file of the fixture's ids at its first version.
fn base() -> BTreeMap<String, String> {
    [
        "lib.rs",
        "inner.rs",
        "tests.rs",
        "tests/deep.rs",
        "lib_more_tests.rs",
    ]
    .iter()
    .map(|f| (format!("{MID}/{f}"), "1".to_owned()))
    .chain([
        ("rust/g/src/lib.rs".to_owned(), "1".to_owned()),
        ("rust/g/crates/low/src/lib.rs".to_owned(), "1".to_owned()),
    ])
    .collect()
}

// The tree as a key reads it: its files' ids and their code views, which no command changes.
struct Seen {
    ids: BTreeMap<String, String>,
    views: AllViews,
}

// The tree once `file` (from mid's `src/`) is given `text`, its id moved; the file is put back, so the next starts from the base again.
fn seen(root: &Path, file: Option<(&str, &str)>) -> Seen {
    let mut ids = base();
    let Some((f, text)) = file else {
        let views = code_ids(root, &ids);
        return Seen { ids, views };
    };
    let at = root.join(MID).join(f);
    let first = std::fs::read(&at).unwrap();
    std::fs::write(&at, text).unwrap();
    ids.insert(format!("{MID}/{f}"), "2".to_owned());
    let views = code_ids(root, &ids);
    std::fs::write(&at, first).unwrap();
    Seen { ids, views }
}

// The key of `cmd` over `manifest` in the tree `seen`.
fn key(
    (root, all): (&Path, &[PathBuf]),
    (manifest, cmd, reads): (&Path, &str, Reads),
    seen: &Seen,
) -> String {
    let (code, interface, includes, tests, _) = &seen.views;
    let views = Some((code, interface, includes, tests));
    verdict_key_with(root, manifest, cmd, reads, all, &seen.ids, "c", views)
}

#[test]
fn a_dependency_s_test_files_move_no_key_of_a_crate_built_on_it() {
    let (root, g, mid, low) = with_tests();
    let all = [g.clone(), mid.clone(), low];
    let at = (root.path(), all.as_slice());
    let first = seen(&root, None);
    let edits = [
        (
            "tests.rs",
            "mod deep;\n#[test]\nfn t() { assert!(true); }\n",
        ),
        ("tests/deep.rs", "#[test]\nfn d() { assert!(true); }\n"),
        ("lib_more_tests.rs", "#[test]\nfn m() { assert!(true); }\n"),
    ]
    .map(|edit| (edit.0, seen(&root, Some(edit))));
    for (cmd, reads) in [
        ("lint", Reads::Source),
        ("test", Reads::Tests),
        ("test-counters", Reads::Tests),
        ("cover", Reads::Tests),
    ] {
        for (file, edited) in &edits {
            let keys = |of: &Path| {
                (
                    key(at, (of, cmd, reads), &first),
                    key(at, (of, cmd, reads), edited),
                )
            };
            let (before, after) = keys(&g);
            assert_eq!(before, after, "{cmd}: the dependent's key, by {file}");
            // the dependency's own key still moves with its test files: they are its tests
            let (before, after) = keys(&mid);
            let moved = before != after || cmd == "lint";
            assert!(moved, "{cmd}: mid's own key, by {file}");
        }
    }
    // a plain module of the dependency is its code: it moves the dependent's test key
    let plain = seen(&root, Some(("inner.rs", "pub fn i() { let _ = 1; }\n")));
    let test = (g.as_path(), "test", Reads::Tests);
    assert_ne!(key(at, test, &first), key(at, test, &plain));
}

#[test]
fn a_declared_read_of_a_dependency_s_test_file_still_moves_the_key() {
    let (root, g, mid, low) = with_tests();
    std::fs::write(
        &g,
        "[package]\nname = \"g\"\n[dependencies]\nmid = { path = \"crates/mid\" }\n[package.metadata.karo]\nreads = [\"rust/g/crates/mid/\"]\n",
    )
    .unwrap();
    let all = [g.clone(), mid, low];
    let at = (root.path(), all.as_slice());
    let edit = (
        "tests.rs",
        "mod deep;\n#[test]\nfn t() { assert!(true); }\n",
    );
    let test = (g.as_path(), "test", Reads::Tests);
    assert_ne!(
        key(at, test, &seen(&root, None)),
        key(at, test, &seen(&root, Some(edit)))
    );
}

// The closure's rules: a test module's own modules are test files, a file another declares plainly is not, a `#[path]` file's modules
// are not followed, and a file the tree does not hold is none.
#[test]
fn a_test_file_s_modules_are_test_files_but_a_plainly_declared_one_is_not() {
    let m = |pairs: &[(&str, &[&str])]| -> BTreeMap<String, Vec<String>> {
        pairs
            .iter()
            .map(|(f, e)| ((*f).to_owned(), e.iter().map(|x| (*x).to_owned()).collect()))
            .collect()
    };
    let modules = m(&[
        (
            "lib.rs",
            &[
                "t:tests.rs",
                "t:both.rs",
                "T:p_tests.rs",
                "m:inner.rs",
                "t:gone.rs",
            ],
        ),
        ("tests.rs", &["m:tests/deep.rs", "T:tests/far.rs"]),
        ("inner.rs", &["m:both.rs"]),
        ("p_tests.rs", &["m:p_tests/kid.rs"]),
    ]);
    let ids: BTreeMap<String, String> = [
        "lib.rs",
        "tests.rs",
        "tests/deep.rs",
        "tests/far.rs",
        "both.rs",
        "inner.rs",
        "p_tests.rs",
        "p_tests/kid.rs",
    ]
    .iter()
    .map(|f| ((*f).to_owned(), "1".to_owned()))
    .chain([("gone.rs".to_owned(), String::new())])
    .collect();
    let got = super::super::kept::test_only(&modules, &ids);
    assert_eq!(
        got.iter().map(String::as_str).collect::<Vec<_>>(),
        ["p_tests.rs", "tests.rs", "tests/deep.rs", "tests/far.rs"]
    );
}

// S2443's fault: `g`'s tests compile mid's test files by a `#[path]` on an inline module, and an edit of one left g's last green
// standing. Would catch such a file left out of g's test or lint key, or read by its interface alone, and one no source of g loads put in.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn a_test_file_another_crate_compiles_by_path_moves_that_crate_s_keys() {
    let (root, g, mid, low) = with_tests();
    let own = root.join("rust/g/src");
    std::fs::write(own.join("lib.rs"), "#[cfg(test)]\nmod tests;\n").unwrap();
    std::fs::write(
        own.join("tests.rs"),
        "#[path = \"../crates/mid/src\"]\nmod whole {\n    mod tests;\n}\n",
    )
    .unwrap();
    let all = [g.clone(), mid, low.clone()];
    let at = (root.path(), all.as_slice());
    // the views are read with g's tests file among the tree's
    let read = |edit: Option<(&str, &str)>| {
        let mut now = seen(&root, None);
        let own = "rust/g/src/tests.rs".to_owned();
        now.ids.insert(own, "1".to_owned());
        let Some((f, text)) = edit else {
            now.views = code_ids(&root, &now.ids);
            return now;
        };
        let path = root.join(MID).join(f);
        let first = std::fs::read(&path).unwrap();
        std::fs::write(&path, text).unwrap();
        now.ids.insert(format!("{MID}/{f}"), "2".to_owned());
        now.views = code_ids(&root, &now.ids);
        std::fs::write(&path, first).unwrap();
        now
    };
    let first = read(None);
    let deep = read(Some((
        "tests/deep.rs",
        "#[test]\nfn d() { assert!(true); }\n",
    )));
    let more = read(Some((
        "lib_more_tests.rs",
        "#[test]\nfn m() { assert!(true); }\n",
    )));
    for (cmd, reads) in [("lint", Reads::Source), ("test", Reads::Tests)] {
        let was = key(at, (&g, cmd, reads), &first);
        assert_ne!(was, key(at, (&g, cmd, reads), &deep), "{cmd}");
        assert_eq!(was, key(at, (&g, cmd, reads), &more), "{cmd}");
        let below = (low.as_path(), cmd, reads);
        assert_eq!(key(at, below, &first), key(at, below, &deep), "{cmd}");
    }
}
