// Shipped code left out of the coverage build is refused by its file and line, whatever the spelling; a test left out of it passes.

use super::super::tests::{commit, put, repo};
use super::{cli, scan};

// Asserts COVERAGE_FLOOR_FULL.nothing_marked_out.
#[test]
fn a_cfg_that_keeps_shipped_code_out_of_the_coverage_build_is_found_whatever_its_spelling() {
    for attributes in [
        "#[cfg(not(coverage))]",
        "# [ cfg ( not ( coverage ) ) ]",
        "#[cfg(all(unix, not(coverage)))]",
        "#[cfg(any(windows, not(coverage)))]",
        "#[cfg(not(any(coverage, test)))]",
        "#[cfg(all(not(test), not(coverage)))]",
        "#[cfg(all(feature = \"a\", target(os = \"b\"), not(coverage)))]",
        "#[must_use]\n#[cfg(not(coverage))]",
        "#[cfg(not(coverage))]\n// why\n#[allow(clippy::x, reason = \"[test]\")]",
        // a word that only opens like a test's mark
        "#[cfg(not(coverage))]\n#[test_helper]",
        "#[cfg(unix)]\n#[cfg(not(coverage))]",
        "#![cfg(not(coverage))]",
        // a file's own attribute is not the first test's
        "#![cfg(not(coverage))]\n#[test]",
    ] {
        let found = scan(&format!("{attributes}\nfn f() {{}}\n"));
        assert_eq!(found.len(), 1, "{attributes}");
    }
}

// Asserts COVERAGE_FLOOR_FULL.nothing_marked_out.
#[test]
fn a_test_and_code_the_coverage_build_keeps_are_left_alone() {
    for text in [
        "#[cfg(not(coverage))]\n#[test]\nfn f() {}\n",
        "#[test]\n// why\n#[cfg(not(coverage))]\nfn f() {}\n",
        "#[cfg(not(coverage))]\n#[tokio::test(flavor = \"x\")]\nasync fn f() {}\n",
        "#[cfg(all(test, not(coverage)))]\nmod a;\n",
        "#[cfg(test)]\n#[cfg(not(coverage))]\nmod a;\n",
        // built with the crate's tests, so counted
        "#[cfg(any(test, not(coverage)))]\nfn f() {}\n",
        "#[cfg(coverage)]\nfn f() {}\n",
        "#[cfg(not(test))]\nfn f() {}\n",
        "#[cfg(feature = \"coverage\")]\nfn f() {}\n",
        // compiled either way
        "fn f() -> bool {\n    cfg!(not(coverage))\n}\n",
        // a mention
        "// `#[cfg(not(coverage))]`\nconst A: &str = \"#[cfg(not(coverage))]\";\n",
    ] {
        assert_eq!(scan(text), [], "{text}");
    }
}

// The line is the one the attribute names `coverage` on, in the file as written.
// Asserts COVERAGE_FLOOR_FULL.nothing_marked_out.
#[test]
fn the_check_names_the_file_and_line_and_reads_a_tree_with_none_as_green() {
    let dir = repo("coverage-marks");
    let at = dir.display().to_string();
    let run = || {
        cli(
            &["--root".to_owned(), at.clone()],
            std::path::Path::new("/nowhere"),
        )
    };
    put(&dir, "rust/a/src/lib.rs", "// coverage\npub fn f() {}\n");
    put(
        &dir,
        "rust/a/src/gone.rs",
        "#[cfg(not(coverage))]\nfn f() {}\n",
    );
    put(&dir, "notes.md", "#[cfg(not(coverage))]\n");
    commit(&dir);
    std::fs::remove_file(dir.join("rust/a/src/gone.rs")).unwrap();
    assert_eq!((run().code, run().stderr.as_str()), (0, ""));
    put(
        &dir,
        "rust/a/src/lib.rs",
        "// \u{e9}\u{e9}\n#[must_use]\n#[cfg(\n    not(coverage)\n)]\nfn f() {}\n\n#[cfg(not(coverage))]\nmod b;\n",
    );
    let refused = run();
    assert_eq!(refused.code, 1);
    let lines: Vec<&str> = refused.stderr.lines().collect();
    assert_eq!(
        lines[0],
        "coverage-marks: rust/a/src/lib.rs:4: not(coverage)"
    );
    assert_eq!(
        lines[1],
        "coverage-marks: rust/a/src/lib.rs:8: #[cfg(not(coverage))]"
    );
    assert!(lines[2].starts_with("coverage-marks: 2 place(s) keep shipped code out"));
    assert!(lines[2].contains("#[cfg(all(test, not(coverage)))]"));
}

// The tree's own two uses are on tests.
// Asserts COVERAGE_FLOOR_FULL.nothing_marked_out.
#[test]
fn no_shipped_code_of_the_repository_is_left_out() {
    let real = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let done = cli(&[], &real);
    assert_eq!((done.code, done.stderr.as_str()), (0, ""));
}
