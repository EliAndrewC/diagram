// The one comment form's readers and its rewrite.

use super::only::{comments_only, work_base, HAND_IN_REFS};
use super::{doc_marks, item_doc, module_header, opener, plain, text};
use karo_gate_core::ci::fixtures::{commit, git, repo};

// Asserts CODE_COMMENT_SAYS_WHY.one_comment_form.
#[test]
fn a_comment_line_says_its_words_past_its_two_slashes() {
    assert_eq!(text("    // a"), Some("a"));
    assert_eq!(text("//"), Some(""));
    assert_eq!(text("//x"), Some("x"));
    // the readers know `//` alone: a `///` or `//!` reads as a plain comment
    assert_eq!(text("/// a"), Some("/ a"));
    assert_eq!(text("//! a"), Some("! a"));
    assert_eq!(text("fn a() {} // b"), None);
    assert_eq!(text(""), None);
}

// Asserts CODE_COMMENT_SAYS_WHY.one_comment_form.
#[test]
fn the_module_header_is_the_top_comment_block_a_blank_line_or_an_inner_attribute_ends() {
    assert_eq!(
        module_header("// The module.\n//\n// Research: x - NONE\n\nfn a() {}\n"),
        "The module.\n\nResearch: x - NONE"
    );
    assert_eq!(
        module_header("// The module.\n#![expect(x, reason = \"y\")]\nfn a() {}\n"),
        "The module."
    );
    assert_eq!(module_header("// The whole file.\n"), "The whole file.");
    // a block running straight into an item is that item's doc
    assert_eq!(module_header("// a's doc\nfn a() {}\n"), "");
    assert_eq!(module_header("fn a() {}\n// later\n"), "");
    assert_eq!(module_header(""), "");
}

// Asserts CODE_COMMENT_SAYS_WHY.one_comment_form.
#[test]
fn an_item_s_doc_is_the_comment_run_directly_above_it_through_its_attributes() {
    let lines: Vec<&str> =
        "// the header\n\n// a note\n// a's doc\n#[test]\n// more\nfn a() {}\n\nfn b() {}\nlet x = 1;\nfn c() {}\n"
            .lines()
            .collect();
    assert_eq!(item_doc(&lines, 6), vec!["a note", "a's doc", "more"]);
    assert!(item_doc(&lines, 8).is_empty());
    assert!(item_doc(&lines, 10).is_empty());
    assert!(item_doc(&lines, 2).is_empty());
    assert!(item_doc(&lines, 99).len() <= lines.len());
}

// Asserts CODE_COMMENT_SAYS_WHY.one_comment_form.
#[test]
fn a_doc_mark_is_found_in_code_and_never_in_a_literal_or_block_comment() {
    let source = concat!(
        "//! header\n",
        "/// doc\n",
        "//// four\n",
        "// plain\n",
        "const A: &str = \"/// in a string \\\" still\n/// its next line\";\n",
        "const B: &str = r#\"\n//! raw \"# ;\n",
        "const C: &[u8] = b\"//!\";\n",
        "/* /// in a block /* nested */ //! */\n",
        "fn f<'a>(x: &'a str) -> char { let _ = '\\''; let _ = '/'; '\"' }\n",
        "    /// indented\n",
        "let br = 1; let r = 2; // r\"\n",
        "///\n",
    );
    let found: Vec<(usize, &str)> = doc_marks(source)
        .into_iter()
        .map(|(l, _, m)| (l, m))
        .collect();
    assert_eq!(
        found,
        vec![(1, "//!"), (2, "///"), (12, "///"), (14, "///")]
    );
}

#[test]
fn an_unclosed_literal_or_comment_runs_to_the_end() {
    assert!(doc_marks("const A: &str = \"open\n/// x").is_empty());
    assert!(doc_marks("const A: &str = r#\"open\n/// x").is_empty());
    assert!(doc_marks("/* open\n/// x").is_empty());
    assert!(doc_marks("let c = '\\").is_empty());
}

// Asserts CODE_COMMENT_SAYS_WHY.one_comment_form.
#[test]
fn plain_rewrites_the_marks_it_is_let_through_and_nothing_else() {
    let source = "//! head\n/// doc é\nconst A: &str = \"/// kept\";\n    //! inner\n";
    assert_eq!(
        plain(source, &|_| true),
        "// head\n// doc é\nconst A: &str = \"/// kept\";\n    // inner\n"
    );
    assert_eq!(
        plain(source, &|line| line == 2),
        "//! head\n// doc é\nconst A: &str = \"/// kept\";\n    //! inner\n"
    );
}

// Would catch a held tree whose hand-in stopped read from its recorded start, `staging`'s later commits then taken as its own
// work, and another task's or another tree's stop read as this one's.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_held_tree_s_work_is_read_from_its_start_or_from_head_while_its_hand_in_stands_stopped() {
    let dir = repo("497-t85-work-base");
    let root = std::fs::canonicalize(dir.path()).unwrap();
    commit(&root, "a.rs", "fn a() {}\n");
    let start = git(&root, &["rev-parse", "HEAD"]);
    commit(&root, "b.rs", "fn b() {}\n");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let common = root.join(".git");
    let stop = |name: &str| {
        git(
            &root,
            &["update-ref", &format!("{HAND_IN_REFS}{name}"), "HEAD"],
        )
    };
    stop("9001-T3");
    // no entry: neither is known
    assert_eq!(work_base(&common, &root), None);
    let held = |tree: &std::path::Path| {
        let entry = serde_json::json!({"tree": tree, "feature": "9001", "tasks": ["T1", "489:T2"], "start": "develop", "base": start});
        let pool = serde_json::json!({ "trees": [entry] });
        std::fs::write(common.join(karo_text::builder_pool::FILE), pool.to_string()).unwrap();
    };
    held(&root);
    assert_eq!(work_base(&common, &root), Some(start.clone()));
    // a task of another feature is named by its own
    stop("489-T2");
    assert_eq!(work_base(&common, &root), Some(head));
    // the stop is the holder's, no other tree's
    held(&root.join("other"));
    assert_eq!(work_base(&common, &root), None);
}

#[test]
fn each_kind_of_file_has_its_comment_opener() {
    // one closure for every case, so its line is reached by the case that reads the text (a README)
    let none = || None;
    assert_eq!(opener("a/b.rs", &none), Some("//"));
    assert_eq!(opener("Makefile", &none), Some("#"));
    assert_eq!(opener("a/README", &none), None);
    // a site in a TOML or YAML file takes its citation in a `#` comment; JSON has no comment form
    for p in ["rust/Cargo.toml", ".github/x.yml", "a/b.yaml"] {
        assert_eq!(opener(p, &none), Some("#"), "{p}");
    }
    assert_eq!(opener("a/b.json", &none), None);
    // a name with no extension, by its `#!` line
    let by_line = |line: &str| opener("hooks/x", &|| Some(line.to_owned()));
    for line in ["#!/bin/sh -e\n", "#! /usr/bin/env -S python3 -u\n"] {
        assert_eq!(by_line(line), Some("#"), "{line}");
    }
    for line in ["#!/usr/bin/env node\n", "#!\n", "# a text\n", ""] {
        assert_eq!(by_line(line), None, "{line}");
    }
}

// Would catch a kind of file, such as `.toml`, that the scope takes a `#` comment in and a light tree's hand-in reads as code.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_hash_comment_is_a_comment_in_every_file_the_table_opens_with_one() {
    let (old, new) = ("a = 1\n", "# PROCESS: `X_Y`\na = 1\n");
    for p in [
        "rust/guard/Cargo.toml",
        ".github/x.yml",
        "a/b.yaml",
        "a/b.py",
        "a/b.sh",
        "a/b.mk",
        "Makefile",
    ] {
        assert!(comments_only(p, old, new), "{p}");
        assert!(comments_only(p, new, old), "{p}");
        // a value changed, and a comment set at a value's end, are code
        assert!(!comments_only(p, old, "# c\na = 2\n"), "{p}");
        assert!(!comments_only(p, old, "a = 1 # c\n"), "{p}");
    }
    assert!(comments_only(
        "x/run",
        "#!/bin/sh\na\n",
        "#!/bin/sh\n# c\na\n"
    ));
    assert!(!comments_only("a/b.json", old, new));
}
