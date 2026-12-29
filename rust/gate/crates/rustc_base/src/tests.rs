// The crates as the checks read them, over a scratch tree.

use std::path::PathBuf;

use karo_gate_core::checks::scratch;
use karo_os::tempdir::TempDir;

use super::*;

mod reads;

fn two_crates() -> (TempDir, PathBuf, PathBuf) {
    let root = scratch("rustc-base");
    for name in ["a", "b"] {
        std::fs::create_dir_all(root.join(format!("rust/{name}/src"))).unwrap();
        std::fs::write(root.join(format!("rust/{name}/Cargo.toml")), "[package]\n").unwrap();
        std::fs::write(root.join(format!("rust/{name}/src/lib.rs")), "//! x\n").unwrap();
    }
    std::fs::write(root.join("rust/Cargo.toml"), "[workspace]\n").unwrap();
    let (a, b) = (
        root.join("rust/a/Cargo.toml"),
        root.join("rust/b/Cargo.toml"),
    );
    (root, a, b)
}

// The packages under `rust/`, sorted, the workspace's own manifest none of them; or the named ones, by directory or by manifest.
// Asserts COVERAGE_FLOOR_FULL.every_crate_owes.
#[test]
fn the_crates_are_the_named_ones_or_every_package() {
    let (root, a, b) = two_crates();
    assert_eq!(crates(&root, &[]), [a.clone(), b]);
    for named in ["rust/a", "rust/a/Cargo.toml"] {
        assert_eq!(crates(&root, &[named.to_owned()]), std::slice::from_ref(&a));
    }
}

// Every `.rs` file of a directory and those under it, in path order, and no other file.
#[test]
fn a_directory_s_rust_text_is_its_rs_files_in_path_order() {
    let (root, ..) = two_crates();
    let src = root.join("rust/a/src");
    std::fs::create_dir_all(src.join("deep")).unwrap();
    std::fs::write(src.join("deep/b.rs"), "two").unwrap();
    std::fs::write(src.join("a.rs"), "one").unwrap();
    std::fs::write(src.join("z.txt"), "none").unwrap();
    assert_eq!(rust_text(&src), "one\ntwo\n//! x\n");
    assert_eq!(rust_text(&root.join("nowhere")), "");
}

// A path is declared where a crate's manifest names it under `reads`, never by the whole tree's `"."`.
#[test]
fn a_path_is_declared_by_the_crate_that_names_it_and_by_no_whole_tree() {
    let (root, a, b) = two_crates();
    assert!(declared_reads(&b).is_empty());
    std::fs::write(
        &b,
        "[package]\nname = \"b\"\n\n[package.metadata.karo]\n# why\nreads = [\n  \"scripts/\",\n  \"Makefile\",\n]\nreaders = [\"t::\"]\n\n[dependencies]\nx = \"1\"\n",
    )
    .unwrap();
    assert_eq!(declared_reads(&b), ["scripts/", "Makefile"]);
    assert_eq!(metadata_list(&b, "readers"), ["t::"]);
    assert!(declared(&root, &["docs/a.md", "scripts/x.sh"]));
    assert!(!declared(&root, &["docs/a.md"]));
    std::fs::write(
        &a,
        "[package]\nname = \"a\"\n\n[package.metadata.karo]\nreads = [\".\"]\n",
    )
    .unwrap();
    assert!(!declared(&root, &["docs/a.md"]));
    assert!(under("docs/a.md", "."));
}

// Strings, characters and comments go to spaces, each line break kept in its place; the code between them stands.
#[test]
fn blanked_text_is_the_code_alone_on_its_own_lines() {
    for (text, want) in [
        ("a // b\nc", "a     \nc"),
        ("a // b", "a     "),
        ("a /* b /* c */\n d */ e", "a             \n      e"),
        ("a /* b", "a     "),
        (r#"f("x\"y") + 1"#, "f(      ) + 1"),
        ("f(\"x", "f(  "),
        (r##"f(r#"x"y"#) + 1"##, "f(        ) + 1"),
        (r##"f(br"x") + 1"##, "f(b    ) + 1"),
        (r##"r#"x"##, "    "),
        // a raw identifier, and an `r` ending a name, open no string
        ("r#type + 1", "r#type + 1"),
        (r#"var"x""#, "var   "),
        // an escaped quote's own quote closes nothing; a lifetime is no character
        (r"['\'', 'b', '\n']", "[    ,    ,     ]"),
        (r"'\", "  "),
        ("fn f<'a>(x: &'a u8)", "fn f<'a>(x: &'a u8)"),
    ] {
        assert_eq!(blanked(text), want, "{text}");
    }
}

// Would catch a `//` inside a string taken for a comment, or a string blanked where only the comments are to go.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.builder_runs_reached_tests.
#[test]
fn uncommented_text_keeps_its_strings_and_loses_its_comments() {
    for (text, want) in [
        ("a // \"b\"\nc", "a       \nc"),
        ("\"a\n// b\" /* c */ 'd'", "\"a\n// b\"         'd'"),
        (r##"r#"/* x"# // y"##, r##"r#"/* x"#     "##),
    ] {
        assert_eq!(uncommented(text), want, "{text}");
    }
}

// A crate's `cargo test` is its unit tests alone when it has no binary holding a test, integration test, example or bench; a binary with
// no test, or a code fence in a comment, does not count against it.
#[test]
fn a_crate_whose_unit_tests_are_its_whole_cargo_test() {
    let (root, a, _) = two_crates();
    let dir = root.join("rust/a");
    assert!(unit_tests_only(&a));
    // a binary that holds no test adds none to `cargo test`: a test, a `cfg(test)` or a module file it declares does
    let in_main = "fn main() {}\n#[cfg(test)]\nmod t {\n    #[test]\n    fn x() {}\n}\n";
    for (path, text, alone) in [
        ("src/main.rs", "use std::io;\nfn main() {}\n", true),
        ("src/bin/x.rs", "fn main() {}\n", true),
        ("src/main.rs", in_main, false),
        ("src/main.rs", "mod helper;\nfn main() {}\n", false),
        (
            "src/main.rs",
            "pub(crate) mod helper;\nfn main() {}\n",
            false,
        ),
        ("src/bin/x.rs", "#[test]\nfn x() {}\nfn main() {}\n", false),
        ("tests/t.rs", "\n", false),
        ("examples/e.rs", "\n", false),
        ("benches/b.rs", "\n", false),
    ] {
        let at = dir.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(&at, text).unwrap();
        assert_eq!(unit_tests_only(&a), alone, "{path}: {text}");
        std::fs::remove_file(&at).unwrap();
        let _ = std::fs::remove_dir(at.parent().unwrap());
    }
    assert!(unit_tests_only(&a));
    // a declared binary's own path is read; a declared test, example or bench is a target of its own
    let tool = dir.join("tool/x.rs");
    std::fs::create_dir_all(tool.parent().unwrap()).unwrap();
    std::fs::write(&tool, "fn main() {}\n").unwrap();
    std::fs::write(
        &a,
        "[package]\n[[bin]]\nname = \"x\"\npath = \"tool/x.rs\"\n",
    )
    .unwrap();
    assert!(unit_tests_only(&a));
    std::fs::write(&tool, in_main).unwrap();
    assert!(!unit_tests_only(&a));
    for declared in ["[[test]]", "[[example]]", "[[bench]]"] {
        std::fs::write(&a, format!("[package]\n{declared}\nname = \"x\"\n")).unwrap();
        assert!(!unit_tests_only(&a), "{declared}");
    }
    std::fs::write(&a, "[package]\n").unwrap();
    // comments in this repository are `//` alone, so no doctest stands, and no test run asks for one: a fence or an indented block in a
    // comment leaves the crate its unit tests alone; code reading the coverage build's own cfg does not
    for (text, alone) in [
        (
            "/// ```rust\n/// assert!(true);\n/// ```\npub fn f() {}\n",
            true,
        ),
        ("// a\n//\n//     let x = 1;\npub fn f() {}\n", true),
        ("#[cfg(not(coverage))]\nfn f() {}\n", false),
        // the attribute named in a comment or a string is no code that reads it
        (
            "// never under `#[cfg(not(coverage))]`\npub const A: &str = \"cfg(coverage)\";\n",
            true,
        ),
    ] {
        std::fs::write(dir.join("src/lib.rs"), text).unwrap();
        assert_eq!(unit_tests_only(&a), alone, "{text}");
    }
}

#[test]
fn a_run_s_refusal_names_the_run_it_waits_for_and_no_other_line_does() {
    let line = "rust-checks: REFUSED - `make x` (pid 5) is already running, or stop it (`kill 41`) and run again.";
    assert_eq!(refused_by(&format!("== make x ==\n{line}\n")), Some(41));
    for other in [
        "",
        "rust-checks: REFUSED - no pid",
        "rust-checks: REFUSED - (`kill 41",
        "said: rust-checks: REFUSED - (`kill 41`)",
    ] {
        assert_eq!(refused_by(other), None, "{other}");
    }
}
