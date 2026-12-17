// Clippy's function-length bar asked with no compile (477 T677, `fn_length.rs`): its count, the functions it finds and allows, and
// the verb over a scratch repository's delta.

use std::path::Path;
use std::process::Command;

use super::super::fn_length::{counted, found, long_fns, run, Long, BAR};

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

// A function named `name` whose body holds `n` lines of code, each followed by a blank line and a comment line clippy does not count.
fn sized(name: &str, n: usize) -> String {
    format!(
        "fn {name}() {{\n{}}}\n",
        "    let _ = 1;\n\n    // why\n".repeat(n)
    )
}

fn every(_: usize, _: usize) -> bool {
    true
}

#[test]
fn the_count_is_clippy_s_code_lines_alone() {
    assert_eq!(counted(""), 0);
    assert_eq!(counted("\n  \n// a\n  /// b\n"), 0);
    assert_eq!(counted("a();\nb(); // c\n"), 2);
    // a block comment over lines counts none of them, code after its close counts
    assert_eq!(counted("/* one\n two\n three */\n"), 0);
    assert_eq!(counted("/* x */ a();\n/* y\n */ b();\n"), 2);
    // code before a comment counts, a line holding two comments does not
    assert_eq!(counted("a(); /* x\n y */\n/* p */ // q\n"), 1);
    // a `//` inside a string is read as clippy reads it: the code before it counts the line
    assert_eq!(counted("let s = \"// x\";\n"), 1);
}

#[test]
fn each_named_function_with_a_body_is_found_and_judged_past_the_bar() {
    let text = format!(
        "{}{}{}",
        sized("at_the_bar", BAR),
        sized("past", BAR + 1),
        "trait T {\n    fn declared(&self);\n}\nstruct S { f: fn(u8) -> u8 }\nfn refn() {}\n"
    );
    let long = long_fns("a.rs", &text, &every);
    assert_eq!(
        long,
        [Long {
            path: "a.rs".to_owned(),
            line: 3 * BAR + 3,
            name: "past".to_owned(),
            lines: BAR + 1,
        }]
    );
    // a function holding no judged line is left alone
    assert!(long_fns("a.rs", &text, &|_, _| false).is_empty());
    let judged = |first: usize, last: usize| (first..=last).contains(&(3 * BAR + 10));
    assert_eq!(long_fns("a.rs", &text, &judged).len(), 1);
}

#[test]
fn a_nested_function_counts_in_both_and_a_closure_is_its_outer_one_s() {
    let inner = sized("inner", BAR + 1);
    let text = format!(
        "pub(crate) async fn outer() {{\n{inner}    let c = || {{\n{}    }};\n}}\n",
        "        x();\n".repeat(5)
    );
    let long = long_fns("b.rs", &text, &every);
    let named: Vec<(&str, usize)> = long.iter().map(|l| (l.name.as_str(), l.lines)).collect();
    // the outer: the inner's signature, its lines and its brace, then the closure's opening, five lines and its close
    assert_eq!(named, [("outer", BAR + 1 + 2 + 7), ("inner", BAR + 1)]);
}

#[test]
fn strings_chars_and_comments_hold_no_function() {
    let body = "    let _ = 1;\n".repeat(BAR + 1);
    let text = format!(
        "fn f() {{\n    let s = \"fn g() {{\";\n    let c = '{{';\n    // fn h() {{\n{body}}}\n"
    );
    let long = long_fns("c.rs", &text, &every);
    assert_eq!(long.len(), 1);
    assert_eq!((long[0].name.as_str(), long[0].lines), ("f", BAR + 3));
    // a body never closed and a lone `fn` at the end are no function
    assert!(long_fns("d.rs", &format!("fn open() {{\n{body}"), &every).is_empty());
    assert!(long_fns("d.rs", "x fn", &every).is_empty());
}

#[test]
fn an_allowance_on_the_function_or_the_file_leaves_it() {
    let long = sized("big", BAR + 1);
    let one = format!("#[expect(clippy::too_many_lines, reason = \"one list\")]\n{long}");
    let spread = format!(
        "}}\n#[cfg(test)]\n#[allow(\n    clippy::too_many_lines,\n    reason = \"why\"\n)]\n{long}"
    );
    let file =
        format!("#![expect(\n    clippy::too_many_lines,\n    reason = \"cases\"\n)]\n\n{long}");
    // in a list, and a comment line between the attribute and the function
    let listed =
        format!("#[expect(clippy::similar_names, clippy::too_many_lines)]\n// why\n{long}");
    for text in [one, spread, file, listed] {
        assert!(long_fns("e.rs", &text, &every).is_empty(), "{text:.120}");
    }
    // another lint's allowance, or one past a blank line, is not this one's
    let other = format!("#[expect(clippy::similar_names)]\n{long}");
    let apart = format!("#[expect(clippy::too_many_lines)]\n\n{long}");
    // an attribute in a string is a fixture's text, no allowance
    let quoted = format!("const S: &str = \"#![expect(clippy::too_many_lines)]\";\n{long}");
    for text in [other, apart, quoted] {
        assert_eq!(long_fns("e.rs", &text, &every).len(), 1);
    }
}

#[test]
fn the_verb_judges_the_functions_the_delta_changed() {
    let dir = l7r_shared::tempdir::TempDir::new("477-t677-fn-length");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(root.join("rust/c/src")).unwrap();
    std::fs::write(root.join("rust/c/Cargo.toml"), "[package]\nname = \"c\"\n").unwrap();
    // a file of no crate - under a workspace's manifest alone, as `rust/parked/` is - is never judged
    std::fs::create_dir_all(root.join("rust/parked")).unwrap();
    std::fs::write(
        root.join("rust/Cargo.toml"),
        "[workspace]\nmembers = [\"c\"]\n",
    )
    .unwrap();
    std::fs::write(root.join("rust/parked/p.rs"), sized("parked", BAR + 1)).unwrap();
    // an old long function, standing before the change, and a short one
    let old = format!("{}{}", sized("old_long", BAR + 5), sized("short", 3));
    std::fs::write(root.join("rust/c/src/lib.rs"), &old).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["branch", "develop"]);
    let args = ["--base".to_owned(), "develop".to_owned()];

    // nothing changed: green
    let reply = run(&root, &args);
    assert_eq!(reply.code, 0, "{}", reply.stderr);
    assert!(
        reply.stdout.contains("no function the change judges"),
        "{}",
        reply.stdout
    );

    // the short one grown past the bar is red; the old one, untouched, is not this change's
    let grown = format!("{}{}", sized("old_long", BAR + 5), sized("short", BAR + 2));
    std::fs::write(root.join("rust/c/src/lib.rs"), grown).unwrap();
    // a file new to git is judged whole
    std::fs::write(root.join("rust/c/src/new.rs"), sized("fresh", BAR + 1)).unwrap();
    // and a new file in no crate is not
    std::fs::write(root.join("loose.rs"), sized("loose", BAR + 1)).unwrap();
    let reply = run(&root, &args);
    assert_eq!(reply.code, 1);
    assert!(
        reply.stderr.contains("rust/c/src/lib.rs:") && reply.stderr.contains("fn short: 102 lines"),
        "{}",
        reply.stderr
    );
    assert!(
        reply
            .stderr
            .contains("rust/c/src/new.rs:1 fn fresh: 101 lines"),
        "{}",
        reply.stderr
    );
    assert!(
        !reply.stderr.contains("old_long") && !reply.stderr.contains("loose"),
        "{}",
        reply.stderr
    );
    assert!(
        reply
            .stderr
            .contains("2 function(s) past clippy's too_many_lines bar of 100 lines"),
        "{}",
        reply.stderr
    );

    // `--all` judges every tracked file under rust/, the untracked one not
    let (long, files) = found(&root, "", true);
    let names: Vec<&str> = long.iter().map(|l| l.name.as_str()).collect();
    assert_eq!((names, files), (vec!["old_long", "short"], 2));
    assert_eq!(run(&root, &["--all".to_owned()]).code, 1);
    // a file the delta names but that is gone is read as nothing
    std::fs::remove_file(root.join("rust/c/src/lib.rs")).unwrap();
    std::fs::remove_file(root.join("rust/c/src/new.rs")).unwrap();
    assert_eq!(run(&root, &args).code, 0);
}

#[test]
fn the_verb_names_its_base() {
    for words in [
        &[][..],
        &["--base"],
        &["--base", " "],
        &["--rev", "x"],
        &["--all", "x"],
    ] {
        let args: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        let reply = run(Path::new("."), &args);
        assert_eq!(reply.code, 2, "{words:?}");
        assert!(
            reply.stderr.starts_with("usage: l7r-gate rust fn-length"),
            "{}",
            reply.stderr
        );
    }
    let dir = l7r_shared::tempdir::TempDir::new("477-t677-fn-length-base");
    git(dir.path(), &["init", "-q", "-b", "main"]);
    let reply = run(dir.path(), &["--base".to_owned(), "nowhere".to_owned()]);
    assert_eq!(reply.code, 2);
    assert!(
        reply
            .stderr
            .starts_with("rust-checks: fn-length: nowhere has no merge base with HEAD\nusage:"),
        "{}",
        reply.stderr
    );
    assert_eq!(crate::rustc::cli(&["fn-length".to_owned()]).code, 2);
}
