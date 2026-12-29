// The one comment form asked of what a change wrote, its fix and the sweep of the whole workspace.

use super::super::tests::{based, commit, put, reading, repo};
use super::{cli, rewritten, swept};

fn run(dir: &std::path::Path, flag: &str) -> super::Outcome {
    cli(&[flag.to_owned(), dir.to_string_lossy().into_owned()])
}

fn read(dir: &std::path::Path, rel: &str) -> String {
    std::fs::read_to_string(dir.join(rel)).unwrap()
}

// Asserts CODE_COMMENT_SAYS_WHY.one_comment_form.
#[test]
fn the_fix_rewrites_a_doc_marker_the_change_wrote_and_none_it_found_or_quoted() {
    let dir = repo("comment-form");
    put(
        &dir,
        "rust/a.rs",
        "//! the old header\n\n/// an old doc\nfn a() {}\n",
    );
    put(&dir, "notes.md", "/// not rust\n");
    commit(&dir);
    based(&dir);
    put(
        &dir,
        "rust/a.rs",
        "//! the old header\n\n/// an old doc\nfn a() {}\n/// a new doc\nfn b() {}\n// a plain one\nconst C: &str = \"/// quoted\";\n",
    );
    put(&dir, "rust/new.rs", "//! a new file\nfn n() {}\n");
    put(&dir, "notes.md", "/// not rust\n/// still not\n");
    let told = reading(&dir);
    let fixed = karo_base::untracked::given(&told, || run(&dir, "--fix"));
    assert_eq!(
        fixed.stdout,
        "check-comment-form: 2 line(s) in 2 file(s) rewritten to `//`\n"
    );
    assert_eq!(
        read(&dir, "rust/a.rs"),
        "//! the old header\n\n/// an old doc\nfn a() {}\n// a new doc\nfn b() {}\n// a plain one\nconst C: &str = \"/// quoted\";\n"
    );
    assert_eq!(read(&dir, "rust/new.rs"), "// a new file\nfn n() {}\n");
    // nothing is left of the change's own
    let left = run(&dir, "--fix").stdout;
    assert!(left.contains(" 0 line(s) in 0 file(s)"), "{left}");
}

// Asserts CODE_COMMENT_SAYS_WHY.one_comment_form.
#[test]
fn the_hand_in_s_named_base_is_the_delta_s_and_a_flag_is_asked() {
    let dir = repo("comment-form-base");
    put(&dir, "rust/a.rs", "/// before the base\nfn a() {}\n");
    commit(&dir);
    let at = karo_gate_core::checks::git_text(&dir, &["rev-parse", "HEAD"]);
    put(
        &dir,
        "rust/a.rs",
        "/// before the base\nfn a() {}\n/// after it\nfn b() {}\n",
    );
    commit(&dir);
    // no origin/main: the delta is read from HEAD, so a committed line is no change's
    let none = run(&dir, "--fix").stdout;
    assert!(none.contains(" 0 line(s) in 0 file(s)"), "{none}");
    let named = karo_gate_core::delta_base::with(at.trim(), || run(&dir, "--fix"));
    assert!(named.stdout.contains(" 1 line(s) in 1 file(s)"));
    assert_eq!(
        read(&dir, "rust/a.rs"),
        "/// before the base\nfn a() {}\n// after it\nfn b() {}\n"
    );
    assert_eq!(cli(&[]).code, 2);
}

// Would catch a marker that validation passes because no change of its batch is told of, and a quoted one refused.
// Asserts CODE_COMMENT_SAYS_WHY.one_comment_form.
#[test]
fn every_tracked_rust_file_is_asked_and_the_sweep_answers_the_refusal() {
    let dir = repo("comment-form-tree");
    put(&dir, "rust/a.rs", "//! a header\n\n// plain\nfn a() {}\n");
    put(
        &dir,
        "rust/b.rs",
        "const B: &str = \"/// quoted\";\n/// a doc\nfn b() {}\n",
    );
    put(&dir, "docs/d.rs", "/// outside rust/\n");
    commit(&dir);
    let got = run(&dir, "--tree");
    assert_eq!(got.code, 1);
    let names = "rust/a.rs:1: `//!`\nrust/b.rs:2: `///`\n\ncheck-comment-form: 2 line(s)";
    assert!(got.stderr.starts_with(names), "{}", got.stderr);
    assert!(got.stderr.contains("make comment-form-fix ALL=1"));
    run(&dir, "--all");
    let clean = run(&dir, "--tree");
    assert_eq!(clean.code, 0);
    assert_eq!(
        clean.stdout,
        "check-comment-form: no `///` or `//!` in the 2 Rust file(s) under rust/\n"
    );
}

// Asserts CODE_COMMENT_SAYS_WHY.one_comment_form.
#[test]
fn the_sweep_rewrites_every_rust_file_and_keeps_a_header_the_module_s() {
    let dir = repo("comment-form-all");
    put(
        &dir,
        "rust/a.rs",
        "//! a header\nuse x;\n/// a doc\nfn a() {}\n",
    );
    put(
        &dir,
        "rust/b.rs",
        "//! b header\n#![expect(x, reason = \"y\")]\nfn b() {}\n",
    );
    put(&dir, "rust/c.rs", "// already plain\n\nfn c() {}\n");
    put(&dir, "docs/d.rs", "/// outside rust/\n");
    commit(&dir);
    assert_eq!(
        run(&dir, "--all").stdout,
        "check-comment-form: 2 of 3 Rust file(s) under rust/ swept to the one comment form, `//`\n"
    );
    assert_eq!(
        read(&dir, "rust/a.rs"),
        "// a header\n\nuse x;\n// a doc\nfn a() {}\n"
    );
    assert_eq!(
        read(&dir, "rust/b.rs"),
        "// b header\n#![expect(x, reason = \"y\")]\nfn b() {}\n"
    );
    assert_eq!(read(&dir, "docs/d.rs"), "/// outside rust/\n");
    // a header ending the file, or none at all, gains no line
    assert_eq!(swept("//! only\n"), "// only\n");
    assert_eq!(swept("fn a() {}\n"), "fn a() {}\n");
}

#[test]
fn a_file_that_cannot_be_read_is_left_and_counted_unchanged() {
    let dir = repo("comment-form-unread");
    assert!(!rewritten(&dir, "rust/missing.rs", &swept));
    assert!(!dir.join("rust/missing.rs").exists());
}

// Would catch an added line that opens as a diff's header does taken for the next file's name, a doc marker after it left.
// Asserts CODE_COMMENT_SAYS_WHY.one_comment_form.
#[test]
fn a_doc_marker_after_a_line_that_opens_with_plus_signs_is_rewritten() {
    let dir = repo("comment-form-plus");
    put(&dir, "rust/a.rs", "const A: &str = \"\n\";\nfn a() {}\n");
    commit(&dir);
    based(&dir);
    let text = "const A: &str = \"\n++ b/none\n\";\nfn a() {}\n/// a new doc\nfn b() {}\n";
    put(&dir, "rust/a.rs", text);
    let got = run(&dir, "--fix").stdout;
    assert!(got.contains(" 1 line(s) in 1 file(s)"), "{got}");
}
