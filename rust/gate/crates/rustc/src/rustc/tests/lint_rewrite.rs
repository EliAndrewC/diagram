// The lint fix's own rewrites: clippy has no machine fix for `format_push_string` and `format_collect`, so the call itself rewrites the
// sites the strict lint names to a `write!` into the String, then formats and lints again.

use super::fakes::{errs, says, world_of, Call};
use super::{calls, dispatch, two_crates, Ran};
use crate::rustc::lint::rewrite::{file, rewrite, rewritten, sites, Site};

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_owned()).collect()
}

// A diagnostic of `lint` at `at` (`<path>:<line>:<col>`) as clippy renders it.
fn said(lint: &str, at: &str) -> String {
    format!(
        "error: a lint\n --> {at}\n  |\n  = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#{lint}\n"
    )
}

// A fake cargo whose strict lint of `rust/a` names `diagnostics` while its lib still holds `held`, and passes once it does not.
fn linting(
    root: &std::path::Path,
    held: &'static str,
    diagnostics: &str,
) -> impl Fn(&Call) -> Ran + Send + Sync {
    let (root, said) = (root.to_path_buf(), diagnostics.to_owned());
    move |c| {
        if c.is("clippy", &["json", "/rust/a/"]) && lib(&root).contains(held) {
            errs(101, &said)
        } else {
            says(0, "")
        }
    }
}

fn lib(root: &std::path::Path) -> String {
    std::fs::read_to_string(root.join("rust/a/src/lib.rs")).unwrap()
}

const PUSHED: &str = "use std::path::Path;\n\npub fn f(s: &mut String, n: u8) {\n    s.push_str(&format!(\"n {n}\\n\"));\n    s.push_str(&format!(\"({}) end\", n + 1));\n}\n";

#[test]
fn a_format_push_string_the_strict_lint_names_is_rewritten_to_write_and_the_crate_linted_again() {
    let (root, ..) = two_crates();
    std::fs::write(root.join("rust/a/src/lib.rs"), PUSHED).unwrap();
    let diagnostics = said("format_push_string", "a/src/lib.rs:4:5")
        + &said("format_push_string", "a/src/lib.rs:5:5");
    let world = world_of(&root, linting(&root, "push_str(&format!", &diagnostics));
    let done = dispatch(&world, &words(&["lint", "--fix", "--crate", "rust/a"]));
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(
        lib(&root),
        "use std::fmt::Write as _;\nuse std::path::Path;\n\npub fn f(s: &mut String, n: u8) {\n    let _ = writeln!(s, \"n {n}\");\n    let _ = write!(s, \"({}) end\", n + 1);\n}\n"
    );
    assert!(
        done.stdout.contains("rust-checks: lint --fix on rust/a: clippy's machine fixes applied, 2 site(s) of format_push_string or format_collect rewritten to write!, then formatted, and the crate lints clean"),
        "{}",
        done.stdout
    );
    // the strict lint ran twice, each time its two passes but for the red one's second: red before the rewrite, clean after it
    let strict = calls(&world).iter().filter(|c| c.contains("json")).count();
    assert_eq!(strict, 1 + 2);
}

const COLLECTED: &str = "// x\n\npub fn f(v: &[u8]) -> String {\n    let s: String = v\n        .iter()\n        .map(|n| format!(\"- {n}\\n\"))\n        .collect();\n    s + &v.iter().map(|(n)| format!(\"{n},\")).collect::<String>()\n}\n";

#[test]
fn a_format_collect_the_strict_lint_names_is_rewritten_to_a_fold_with_write() {
    let (root, ..) = two_crates();
    std::fs::write(root.join("rust/a/src/lib.rs"), COLLECTED).unwrap();
    let diagnostics =
        said("format_collect", "a/src/lib.rs:4:21") + &said("format_collect", "a/src/lib.rs:8:10");
    let world = world_of(&root, linting(&root, "format!", &diagnostics));
    let done = dispatch(&world, &words(&["lint", "--fix", "--crate", "rust/a"]));
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(
        lib(&root),
        "// x\n\nuse std::fmt::Write as _;\n\npub fn f(v: &[u8]) -> String {\n    let s: String = v\n        .iter()\n        .fold(String::new(), |mut folded, n| { let _ = writeln!(folded, \"- {n}\"); folded });\n    s + &v.iter().fold(String::new(), |mut folded, (n)| { let _ = write!(folded, \"{n},\"); folded })\n}\n"
    );
}

#[test]
fn a_rewrite_whose_format_or_lint_breaks_is_put_back_and_the_first_red_stands() {
    let diagnostics = said("format_push_string", "a/src/lib.rs:4:5");
    // the format after the rewrite fails, then the lint after it names a compiler error: each time the rewrite is undone
    let broke = [
        ("fmt", "", 1, ""),
        ("clippy", "json", 101, "error[E0599]: no method\n"),
    ];
    for (with, part, code, err) in broke {
        let (root, ..) = two_crates();
        std::fs::write(root.join("rust/a/src/lib.rs"), PUSHED).unwrap();
        let (at, lint) = (
            root.to_path_buf(),
            linting(&root, "push_str(&format!", &diagnostics),
        );
        let world = world_of(&root, move |c| {
            if c.is(with, &[part, "/rust/a/"]) && lib(&at).contains("let _ =") {
                return errs(code, err);
            }
            lint(c)
        });
        let done = dispatch(&world, &words(&["lint", "--fix", "--crate", "rust/a"]));
        assert_eq!(done.code, 1);
        assert!(
            done.stderr.contains(
                "(still red under -D warnings after the fixes: clippy exit 101)\nerror: a lint"
            ),
            "{}",
            done.stderr
        );
        assert_eq!(lib(&root), PUSHED);
    }
}

#[test]
fn a_file_edited_after_a_rewrite_that_is_undone_is_left_and_named() {
    let (root, ..) = two_crates();
    std::fs::write(root.join("rust/a/src/lib.rs"), PUSHED).unwrap();
    let diagnostics = said("format_push_string", "a/src/lib.rs:4:5");
    let (at, lint) = (
        root.to_path_buf(),
        linting(&root, "push_str(&format!", &diagnostics),
    );
    let world = world_of(&root, move |c| {
        if c.is("clippy", &["json", "/rust/a/"]) && lib(&at).contains("let _ =") {
            std::fs::write(at.join("rust/a/src/lib.rs"), "// edited\n").unwrap();
            return errs(101, "error[E0599]: no method\n");
        }
        lint(c)
    });
    let done = dispatch(&world, &words(&["lint", "--fix", "--crate", "rust/a"]));
    assert_eq!(done.code, 1);
    assert_eq!(lib(&root), "// edited\n");
    let named = "the call's rewrites put back; left as edited meanwhile: rust/a/src/lib.rs\n";
    assert!(done.stderr.contains(named), "{}", done.stderr);
}

#[test]
fn a_red_with_no_site_to_rewrite_or_a_broken_build_is_left_to_the_builder() {
    // a site in no file of the crate, and a compiler error beside a site: nothing rewritten, the red as the lint named it
    for (diagnostics, held) in [
        (said("format_push_string", "a/src/gone.rs:4:5"), "push_str"),
        (
            said("format_push_string", "a/src/lib.rs:4:5") + "error[E0432]: unresolved import\n",
            "push_str",
        ),
        (said("format_collect", "a/src/lib.rs:1:1"), "push_str"),
    ] {
        let (root, ..) = two_crates();
        std::fs::write(root.join("rust/a/src/lib.rs"), PUSHED).unwrap();
        let world = world_of(&root, linting(&root, held, &diagnostics));
        let done = dispatch(&world, &words(&["lint", "--fix", "--crate", "rust/a"]));
        assert_eq!(done.code, 1);
        assert_eq!(lib(&root), PUSHED);
    }
}

fn site(lint: &str, line: usize, col: usize) -> Site {
    Site {
        lint: lint.to_owned(),
        path: String::new(),
        line,
        col,
    }
}

// `text` with one site of `lint` at `line`, `col` rewritten: the text and the count.
fn one(text: &str, lint: &str, line: usize, col: usize) -> (String, usize) {
    rewritten(text, &[&site(lint, line, col)])
}

#[test]
fn the_sites_are_each_diagnostics_first_location_where_its_link_names_a_rewritten_lint() {
    let text = "warning: x\n --> w.rs:1:1\n   ::: other.rs:9:9\n  = help: for further information visit https://h/index.html#format_collect\n\
        error: y\n --> e.rs:2:3\n --> later.rs:5:5\n  = help: for further information visit https://h/index.html#format_push_string\n\
        error: z\n --> z.rs:1:1\n  = help: for further information visit https://h/index.html#similar_names\n\
        error: bad\n --> nowhere\n  = help: for further information visit https://h/index.html#format_collect\n\
        error: col\n --> c.rs:1:x\n  = help: for further information visit https://h/index.html#format_collect\n";
    assert_eq!(
        sites(text),
        [
            Site {
                lint: "format_collect".into(),
                path: "w.rs".into(),
                line: 1,
                col: 1
            },
            Site {
                lint: "format_push_string".into(),
                path: "e.rs".into(),
                line: 2,
                col: 3
            },
        ]
    );
}

#[test]
fn a_sites_file_is_found_under_the_crate_or_not_at_all() {
    let (root, ..) = two_crates();
    let dir = root.join("rust/a");
    assert_eq!(file(&dir, "src/lib.rs"), Some(dir.join("src/lib.rs")));
    assert_eq!(file(&dir, "a/src/lib.rs"), Some(dir.join("src/lib.rs")));
    // the other crate's file is no file of this one
    assert_eq!(file(&dir, "b/src/lib.rs"), None);
}

#[test]
fn a_push_str_of_format_reads_its_receiver_its_arguments_and_its_end() {
    let t =
        "fn f() {\n    self.out.push_str( & format!(\"{}\\\\n\", \")(\", ')', '\\'', x),);\n}\n";
    // an escaped backslash before the `n` is no newline: `write!`
    assert_eq!(
        one(t, "format_push_string", 2, 5).0,
        "use std::fmt::Write as _;\n\nfn f() {\n    let _ = write!(self.out, \"{}\\\\n\", \")(\", ')', '\\'', x);\n}\n"
    );
    // a lone `\n` is `writeln!` with nothing after it; a first argument no literal is `write!` as it stands
    let t = "use std::fmt::Write;\nfn f() { s.push_str(&format!(\"\\n\")); s.push_str(&format!(X, 1)); }\n";
    assert_eq!(
        rewritten(
            t,
            &[
                &site("format_push_string", 2, 10),
                &site("format_push_string", 2, 38)
            ]
        ),
        (
            "use std::fmt::Write;\nfn f() { let _ = writeln!(s); let _ = write!(s, X, 1); }\n"
                .to_owned(),
            2
        )
    );
}

#[test]
fn a_push_str_the_rule_cannot_read_is_left() {
    for t in [
        "fn f() { s.push(1); }\n",
        "fn f() { ; s.push_str(&format!(\"a\")); }\n",
        "fn f() { s.push_str(x); }\n",
        "fn f() { s.push_str(&x); }\n",
        "fn f() { s.push_str(&format!(\"a\"; }\n",
        "fn f() { s.push_str(&format!(\"a\" ; }\n",
        "fn f() { s.push_str(&format!(\"a\"), 1); }\n",
        "fn f() { s.push_str(&format!(\"a\")) }\n",
        "fn f() { s.push_str(&format!(\"a)); }\n",
        "fn f() { s.push_str(&format!(\"a\", '\\x)); }\n",
    ] {
        assert_eq!(
            one(t, "format_push_string", 1, 10),
            (t.to_owned(), 0),
            "{t}"
        );
    }
    // a site past the file's end, or at line or column 0
    let t = "fn f() {}\n";
    for (line, col) in [(9, 1), (0, 1), (1, 0)] {
        assert_eq!(one(t, "format_push_string", line, col).1, 0);
    }
    // a column past its line's end reads from that end
    let t = "v\n.map(|x| format!(\"{x}\")).collect::<String>();\n";
    assert_eq!(one(t, "format_collect", 1, 9).1, 1);
}

#[test]
fn a_map_of_format_the_rule_cannot_read_is_left() {
    for t in [
        "fn f() { v.iter().count(); }\n",
        "fn f() { let a = 1; v.map(|x| format!(\"{x}\")).collect() }\n",
        "fn f() { v.map(x).collect() }\n",
        "fn f() { v.map(|x x).collect() }\n",
        "fn f() { v.map(|x| { format!(\"{x}\") }).collect() }\n",
        "fn f() { v.map(|x| format!(\"{x}\"; }\n",
        "fn f() { v.map(|x| format!(\"{x}\"), 1).collect() }\n",
        "fn f() { v.map(|x| format!(\"{x}\")).count() }\n",
        "fn f() { v.map(|x| format!(\"{x}\")).collect::<Vec<_>>() }\n",
        "fn f() { v.map(|folded| format!(\"{folded}\")).collect() }\n",
        "fn f() { v.map(|x| format!(\"{x}{folded}\")).collect() }\n",
    ] {
        assert_eq!(one(t, "format_collect", 1, 10), (t.to_owned(), 0), "{t}");
    }
}

#[test]
fn the_import_goes_after_the_files_opening_comments_and_inner_attributes() {
    let t = "// a\n#![expect(\n    x,\n    use y\n)]\n#![a]\n\nfn f() { v.map(|x| format!(\"{x}\")).collect::<String>() }\nuse z;\n";
    assert_eq!(
        one(t, "format_collect", 8, 10).0,
        "// a\n#![expect(\n    x,\n    use y\n)]\n#![a]\n\nuse std::fmt::Write as _;\n\nfn f() { v.fold(String::new(), |mut folded, x| { let _ = write!(folded, \"{x}\"); folded }) }\nuse z;\n"
    );
    // the same site named twice is rewritten once
    let s = site("format_collect", 8, 10);
    assert_eq!(rewritten(t, &[&s, &s]).1, 1);
}

#[test]
fn a_nested_call_in_the_formats_arguments_is_read_past_to_its_own_close() {
    let t = "use std::fmt::Write;\nfn f() { s.push_str(&format!(\"{}\", g(h(1)))); }\n";
    assert_eq!(
        one(t, "format_push_string", 2, 10),
        (
            "use std::fmt::Write;\nfn f() { let _ = write!(s, \"{}\", g(h(1))); }\n".to_owned(),
            1
        )
    );
}

#[test]
fn a_sites_file_that_is_no_text_is_left_and_counted_none() {
    let (root, ..) = two_crates();
    let dir = root.join("rust/a");
    let bytes = b"fn f() { s.push_str(&format!(\"a\")); }\n\xff\n";
    std::fs::write(dir.join("src/lib.rs"), bytes).unwrap();
    let mut at = site("format_push_string", 1, 10);
    at.path = "src/lib.rs".into();
    assert_eq!(rewrite(&dir, &[at]), 0);
    assert_eq!(std::fs::read(dir.join("src/lib.rs")).unwrap(), bytes);
}
