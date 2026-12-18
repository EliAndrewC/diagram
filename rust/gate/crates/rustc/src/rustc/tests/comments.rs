// A comment-only change compiles nothing in a builder's tree (485 T58, `comments.rs`): the lexer, each file's change and the
// verdict over a scratch repository.

use std::path::Path;
use std::process::Command;

use super::super::comments::{comments_only, run, strip, verdict};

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

#[test]
fn the_lexer_takes_out_every_comment_and_keeps_literals() {
    let code = "fn f() { let s = \"// no\"; } // yes\n/* block /* nested */ */ g();";
    assert_eq!(strip(code).unwrap(), "fn f() { let s = \"// no\"; } g();");
    // doc comments are comments too (the plan review of 2026-12-15)
    assert_eq!(strip("/// doc\n//! inner\n//// plain\nx").unwrap(), "x");
    assert_eq!(strip("/** d */ /*! i */ /*** p */ /**/ x").unwrap(), "x");
    // raw and byte strings, a raw identifier, escapes, chars and lifetimes
    assert_eq!(strip("r#\"a // \"# b").unwrap(), "r#\"a // \"# b");
    assert_eq!(strip("br\"// x\" y").unwrap(), "br\"// x\" y");
    assert_eq!(strip("r#type // c").unwrap(), "r#type");
    assert_eq!(strip("bar\"s\"").unwrap(), "bar\"s\"");
    assert_eq!(strip("\"a\\\"// b\" c").unwrap(), "\"a\\\"// b\" c");
    assert_eq!(strip("b\"// q\" z").unwrap(), "b\"// q\" z");
    assert_eq!(
        strip("'/' '\\'' b'/' fn f<'a>(x: &'a u8) // c").unwrap(),
        "'/' '\\'' b'/' fn f<'a>(x: &'a u8)"
    );
    // what never closes is no answer
    for open in ["/* x", "\"x", "r\"x", "'\\x"] {
        assert_eq!(strip(open), None, "{open}");
    }
}

#[test]
fn each_file_s_change_is_read_by_its_kind() {
    assert!(comments_only("a/b.md", "x", "y"));
    assert!(comments_only(
        "a.rs",
        "fn f() {}\n",
        "// why\nfn f() {} // more\n"
    ));
    assert!(comments_only(
        "a.rs",
        "fn f() {}\n",
        "/// doc\n//! inner\nfn f() {}\n"
    ));
    assert!(!comments_only("a.rs", "fn f() {}\n", "fn g() {}\n"));
    // a line opening `//` inside a string is the string's
    assert!(!comments_only(
        "a.rs",
        "let s = \"\n\";\n",
        "let s = \"\n// x\n\";\n"
    ));
    assert!(!comments_only("a.rs", "\"open\n", "\"open\n// x\n"));
    // a shell file, a Makefile and a script by its first line
    assert!(comments_only(
        "s/x.sh",
        "a\n# one\nb\n",
        "a\n# two\n  # three\nb\n"
    ));
    assert!(comments_only("Makefile", "t:\n\tdo\n", "# why\nt:\n\tdo\n"));
    assert!(!comments_only("x.mk", "a\n", "a\nb\n"));
    assert!(comments_only(
        "bin/run",
        "#!/bin/bash\na\n",
        "#!/bin/bash\n# c\na\n"
    ));
    assert!(!comments_only(
        "s/x.sh",
        "#!/bin/sh\na\n",
        "#!/bin/bash\na\n"
    ));
    // a `#` line continuing a command is code
    assert!(!comments_only(
        "s/x.sh",
        "a \\\n  b\n",
        "a \\\n  # b\n  b\n"
    ));
    assert!(!comments_only(
        "bin/x",
        "#!/usr/bin/env perl\n",
        "#!/usr/bin/env perl\n# c\n"
    ));
    assert!(!comments_only("x.json", "{}", "{ }"));
}

#[test]
fn a_process_decision_s_own_files_are_read_as_its_md_is() {
    // 490 T67: 490 T02's builder (e9890fab70) changed comment lines, .md and these two, and ran every test of two crates
    for name in ["ident.json", "refs.json"] {
        let path = format!("docs/process/BUILDER_SCHEDULING_POLICY/{name}");
        assert!(comments_only(&path, "{}", "{\"a\": 1}"), "{path}");
        // new, then gone
        assert!(comments_only(&path, "", "{}") && comments_only(&path, "{}", ""));
    }
    for path in [
        "docs/process/claims-index.json",
        "docs/process/ident.json",
        "docs/process/NO_POLLING/calibration.json",
        "docs/process/NO_POLLING/assessments/2026-12-15/run.json",
        "docs/process/NO_POLLING/assessments/ident.json",
        "docs/process//ident.json",
        "docs/settings/X/ident.json",
        "a/docs/process/X/refs.json",
        "ident.json",
    ] {
        assert!(!comments_only(path, "{}", "{\"a\": 1}"), "{path}");
    }
}

#[test]
fn the_verdict_reads_the_tree_s_delta() {
    let dir = l7r_shared::tempdir::TempDir::new("485-t58-comments");
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(root.join("c/src")).unwrap();
    std::fs::write(root.join("c/src/lib.rs"), "fn f() {}\n").unwrap();
    std::fs::write(root.join("x.sh"), "a\n").unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "base"]);
    git(root, &["branch", "base"]);

    let (line, why) = verdict(root, "nowhere");
    assert_eq!(line, "code");
    assert!(why.contains("no merge base"), "{why}");

    // nothing changed, then a doc comment, an untracked .md and a shell comment
    assert_eq!(verdict(root, "base").0, "comments");
    std::fs::write(root.join("c/src/lib.rs"), "/// why\nfn f() {}\n").unwrap();
    std::fs::write(root.join("notes.md"), "words\n").unwrap();
    std::fs::write(root.join("x.sh"), "# c\na\n").unwrap();
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "comments");
    assert!(why.contains("the 3 changed file(s)"), "{why}");

    // a conversion's shape (490 T02's e9890fab70): the decision's ident.json and refs.json beside them (490 T67)
    let ident = root.join("docs/process/BUILDER_SCHEDULING_POLICY");
    std::fs::create_dir_all(&ident).unwrap();
    for name in ["ident.json", "refs.json", "why.md"] {
        std::fs::write(ident.join(name), "{}\n").unwrap();
    }
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "comments", "{why}");
    assert!(why.contains("the 6 changed file(s)"), "{why}");
    std::fs::write(root.join("docs/process/claims-index.json"), "{}\n").unwrap();
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "code");
    assert!(why.contains("1 of 7 changed file(s)"), "{why}");
    std::fs::remove_dir_all(root.join("docs")).unwrap();

    // code, past three files shortened; a file not text is code
    for (i, name) in ["a.rs", "b.rs", "d.rs"].iter().enumerate() {
        std::fs::write(root.join(name), format!("fn x{i}() {{}}\n")).unwrap();
    }
    std::fs::write(root.join("bin.dat"), [0xff_u8, 0xfe]).unwrap();
    let (line, why) = verdict(root, "base");
    assert_eq!(line, "code");
    assert!(why.contains("4 of 7") && why.contains(" ...)"), "{why}");

    let reply = run(root, &["--base".to_owned(), "base".to_owned()]);
    assert_eq!((reply.code, reply.stdout.as_str()), (0, "code\n"));
}

#[test]
fn the_verb_names_its_base() {
    for words in [&[][..], &["--base"], &["--base", " "], &["--rev", "x"]] {
        let args: Vec<String> = words.iter().map(|w| (*w).to_owned()).collect();
        let reply = run(Path::new("."), &args);
        assert_eq!(reply.code, 2, "{words:?}");
        assert!(reply.stderr.starts_with("usage: l7r-gate rust comments"));
    }
    let reply = crate::rustc::cli(&["comments".to_owned()]);
    assert_eq!(reply.code, 2);
}

#[test]
fn a_held_tree_s_delta_is_read_from_its_own_start() {
    // 485 T69: b1 on 2026-12-15 stood 15 commits past develop on staging's tip, and those commits' code was read as its own
    let dir = l7r_shared::tempdir::TempDir::new("485-t69-comments");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    std::fs::write(root.join("lib.rs"), "fn f() {}\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "develop"]);
    git(&root, &["branch", "develop"]);
    // another task's staged work, already on the tree's start
    std::fs::write(root.join("other.rs"), "fn g() {}\n").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "staged"]);
    let head = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap()
        .stdout;
    let head = String::from_utf8(head).unwrap();
    std::fs::write(root.join("lib.rs"), "// why\nfn f() {}\n").unwrap();
    let args = ["--base".to_owned(), "develop".to_owned()];
    // no start recorded: develop's merge base, the other task's file read as code
    assert_eq!(run(&root, &args).stdout, "code\n");
    let pool = serde_json::json!({"trees": [{"tree": root, "tasks": ["T69"], "start": "staging", "base": head.trim()}]});
    let file = root.join(".git").join(l7r_shared::builder_pool::FILE);
    std::fs::write(file, pool.to_string()).unwrap();
    let reply = run(&root, &args);
    assert_eq!(reply.stdout, "comments\n", "{}", reply.stderr);
    assert!(
        reply.stderr.contains("the 1 changed file(s)"),
        "{}",
        reply.stderr
    );
}
