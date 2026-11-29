//! THE FILES ONLY A CRATE'S OWN TESTS COMPILE (feature 464 T65): a dependency's `#[cfg(test)]` module files, and the modules they
//! declare, move no key of a crate built on it - lane-20's fix-up edited two of `rust/guard/shared`'s test files and its second gate
//! attempt built every dependent's instrumented and counting test binaries again (2026-11-29).

use super::*;

/// The nested crates, mid holding a test module with a module of its own, a `#[path]` test module and a plain module.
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

/// Each file of the fixture's ids at its first version.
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

/// The key of `cmd` over `manifest` once `file` (from mid's `src/`) is given `text`, its id moved.
fn key_after(
    (root, all): (&Path, &[PathBuf]),
    (manifest, cmd, reads): (&Path, &str, Reads),
    file: Option<(&str, &str)>,
) -> String {
    let mut ids = base();
    if let Some((f, text)) = file {
        std::fs::write(root.join(MID).join(f), text).unwrap();
        ids.insert(format!("{MID}/{f}"), "2".to_owned());
    }
    let (code, interface, includes, tests) = super::super::kept::code_ids(root, &ids);
    let key = super::super::kept::verdict_key_with(
        root,
        manifest,
        cmd,
        reads,
        all,
        &ids,
        "c",
        Some((&code, &interface, &includes, &tests)),
    );
    if let Some((f, _)) = file {
        // the file put back, so the next key starts from the base again
        let first = match f {
            "inner.rs" => "pub fn i() {}\n",
            "tests.rs" => "mod deep;\n#[test]\nfn t() {}\n",
            "tests/deep.rs" => "#[test]\nfn d() {}\n",
            _ => "#[test]\nfn m() {}\n",
        };
        std::fs::write(root.join(MID).join(f), first).unwrap();
    }
    key
}

#[test]
fn a_dependency_s_test_files_move_no_key_of_a_crate_built_on_it() {
    let (root, g, mid, low) = with_tests();
    let all = [g.clone(), mid.clone(), low];
    let at = (root.path(), all.as_slice());
    let edits = [
        (
            "tests.rs",
            "mod deep;\n#[test]\nfn t() { assert!(true); }\n",
        ),
        ("tests/deep.rs", "#[test]\nfn d() { assert!(true); }\n"),
        ("lib_more_tests.rs", "#[test]\nfn m() { assert!(true); }\n"),
    ];
    for (cmd, reads) in [
        ("lint", Reads::Source),
        ("test", Reads::Tests),
        ("test-counters", Reads::Tests),
        ("cover", Reads::Tests),
    ] {
        let before = key_after(at, (&g, cmd, reads), None);
        for edit in edits {
            assert_eq!(
                before,
                key_after(at, (&g, cmd, reads), Some(edit)),
                "{cmd}: the dependency's test file {} moved the dependent's key",
                edit.0
            );
        }
        // the dependency's own key still moves with its test files: they are its tests
        if cmd != "lint" {
            for edit in edits {
                assert_ne!(
                    key_after(at, (&mid, cmd, reads), None),
                    key_after(at, (&mid, cmd, reads), Some(edit)),
                    "{cmd}: mid's own test file {}",
                    edit.0
                );
            }
        }
    }
    // a plain module of the dependency is its code: it moves the dependent's test key
    assert_ne!(
        key_after(at, (&g, "test", Reads::Tests), None),
        key_after(
            at,
            (&g, "test", Reads::Tests),
            Some(("inner.rs", "pub fn i() { let _ = 1; }\n"))
        )
    );
}

#[test]
fn a_declared_read_of_a_dependency_s_test_file_still_moves_the_key() {
    let (root, g, mid, low) = with_tests();
    std::fs::write(
        &g,
        "[package]\nname = \"g\"\n[dependencies]\nmid = { path = \"crates/mid\" }\n[package.metadata.l7r]\nreads = [\"rust/g/crates/mid/\"]\n",
    )
    .unwrap();
    let all = [g.clone(), mid, low];
    let at = (root.path(), all.as_slice());
    let edit = (
        "tests.rs",
        "mod deep;\n#[test]\nfn t() { assert!(true); }\n",
    );
    assert_ne!(
        key_after(at, (&g, "test", Reads::Tests), None),
        key_after(at, (&g, "test", Reads::Tests), Some(edit))
    );
}

/// The closure's rules (feature 464 T65): a test module's own modules are test files, a file another declares plainly is not, a
/// `#[path]` file's modules are not followed, and a file the tree does not hold is none.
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
