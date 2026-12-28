// The one comment form asked of what a change wrote, its fix and the sweep of the whole workspace.

use super::super::tests::{based, commit, git, put, repo};
use super::{cli, rewritten, swept};

fn run(dir: &std::path::Path, flag: &str) -> super::Outcome {
    cli(&[flag.to_owned(), dir.to_string_lossy().into_owned()])
}

fn read(dir: &std::path::Path, rel: &str) -> String {
    std::fs::read_to_string(dir.join(rel)).unwrap()
}

// Asserts CODE_COMMENT_SAYS_WHY.one_comment_form.
#[test]
fn a_doc_marker_the_change_wrote_is_refused_and_one_it_found_or_quoted_is_not() {
    let dir = repo("comment-form");
    put(
        &dir,
        "rust/a.rs",
        "//! the old header\n\n/// an old doc\nfn a() {}\n",
    );
    put(&dir, "notes.md", "/// not rust\n");
    commit(&dir);
    based(&dir);
    assert_eq!(run(&dir, "--delta").code, 0);
    put(
        &dir,
        "rust/a.rs",
        "//! the old header\n\n/// an old doc\nfn a() {}\n/// a new doc\nfn b() {}\n// a plain one\nconst C: &str = \"/// quoted\";\n",
    );
    put(&dir, "rust/new.rs", "//! a new file\nfn n() {}\n");
    put(&dir, "notes.md", "/// not rust\n/// still not\n");
    let got = run(&dir, "--delta");
    assert_eq!(got.code, 1);
    assert!(
        got.stderr.starts_with(
            "rust/a.rs:5: `///`\nrust/new.rs:1: `//!`\n\ncheck-comment-form: 2 line(s)"
        ),
        "{}",
        got.stderr
    );
    assert!(got.stderr.contains("make comment-form-fix"));
    // the reading a builder's checks hand on, as `builder-green.sh tree` makes it
    git(&dir, &["add", "-A"]);
    let told = format!("{} {}", git(&dir, &["write-tree"]).trim(), dir.display());
    git(&dir, &["reset", "-q"]);
    let by_read = l7r_base::untracked::given(&told, || run(&dir, "--delta"));
    assert_eq!(by_read.stderr, got.stderr);
    // the fix rewrites exactly those lines, and the check then passes
    let fixed = run(&dir, "--fix");
    assert_eq!(
        fixed.stdout,
        "check-comment-form: 2 line(s) in 2 file(s) rewritten to `//`\n"
    );
    assert_eq!(
        read(&dir, "rust/a.rs"),
        "//! the old header\n\n/// an old doc\nfn a() {}\n// a new doc\nfn b() {}\n// a plain one\nconst C: &str = \"/// quoted\";\n"
    );
    assert_eq!(read(&dir, "rust/new.rs"), "// a new file\nfn n() {}\n");
    assert_eq!(
        run(&dir, "--delta").stdout,
        "check-comment-form: no `///` or `//!` on a line this change wrote\n"
    );
}

// Asserts CODE_COMMENT_SAYS_WHY.one_comment_form.
#[test]
fn the_hand_in_s_named_base_is_the_delta_s_and_a_flag_is_asked() {
    let dir = repo("comment-form-base");
    put(&dir, "rust/a.rs", "/// before the base\nfn a() {}\n");
    commit(&dir);
    let at = l7r_gate_core::checks::git_text(&dir, &["rev-parse", "HEAD"]);
    put(
        &dir,
        "rust/a.rs",
        "/// before the base\nfn a() {}\n/// after it\nfn b() {}\n",
    );
    commit(&dir);
    // no origin/main: the delta is read from HEAD, so a committed line is no change's
    assert_eq!(run(&dir, "--delta").code, 0);
    let named = l7r_gate_core::delta_base::with(at.trim(), || run(&dir, "--delta"));
    assert!(
        named.stderr.starts_with("rust/a.rs:3: `///`\n"),
        "{}",
        named.stderr
    );
    assert_eq!(cli(&[]).code, 2);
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

// Would catch an added line that opens as a diff's header does taken for the next file's name, a doc marker after it passed.
// Asserts CODE_COMMENT_SAYS_WHY.one_comment_form.
#[test]
fn a_doc_marker_after_a_line_that_opens_with_plus_signs_is_refused() {
    let dir = repo("comment-form-plus");
    put(&dir, "rust/a.rs", "const A: &str = \"\n\";\nfn a() {}\n");
    commit(&dir);
    based(&dir);
    let text = "const A: &str = \"\n++ b/none\n\";\nfn a() {}\n/// a new doc\nfn b() {}\n";
    put(&dir, "rust/a.rs", text);
    let got = run(&dir, "--delta").stderr;
    assert!(got.starts_with("rust/a.rs:5: `///`\n\n"), "{got}");
}
