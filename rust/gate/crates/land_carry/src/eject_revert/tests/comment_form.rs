// A revert stopping on a comment-form-only difference (477 T587): after 477 T580's sweep (every `///` and `//!` to `//`) a revert
// of a change written before it stopped on each file whose doc lines the sweep rewrote beside the change's own lines; the sweep's
// own commit reached 2,905 files, so stacking its revert was always foreign (r554, check-2824/2825). Such a stop is merged with
// every side in the one form, as `make comment-form-fix` writes it, and the revert goes on.

use l7r_gate_core::ci::fixtures::git;

use super::super::{eject, one, Ejected};
use super::{events, World, NOW};

const BEFORE: &str = "/// a\nfn a() {}\n/// b\nfn b() {}\n";

#[test]
fn a_revert_stopping_on_the_comment_form_alone_takes_the_one_form_and_reverts_its_change_alone() {
    let w = World::new(
        "eject-comment-form",
        &[("rust/c.rs", BEFORE), ("rust/o.rs", "/// o\nfn o() {}\n")],
    );
    let c = w.on_staging(
        "451 T2: c",
        &[("rust/c.rs", "/// a\nfn a() {}\n/// b\nfn b() { 1 }\n")],
    );
    // the sweep: every doc line to `//`, beside the change's line and in a file it never changed
    w.on_staging(
        "477 T580: sweep",
        &[
            ("rust/c.rs", "// a\nfn a() {}\n// b\nfn b() { 1 }\n"),
            ("rust/o.rs", "// o\nfn o() {}\n"),
        ],
    );
    let tip = w.staging();
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let Ok(Ejected::Reverted { revert, with, .. }) = got else {
        panic!("reverted alone: {got:?}");
    };
    assert!(with.is_empty());
    assert_eq!(git(&w.root, &["rev-parse", &format!("{revert}^1")]), tip);
    // the change's line taken out, the sweep's form kept, its other file untouched
    assert_eq!(
        w.at(&revert, "rust/c.rs").unwrap(),
        "// a\nfn a() {}\n// b\nfn b() {}\n"
    );
    assert_eq!(w.at(&revert, "rust/o.rs").unwrap(), "// o\nfn o() {}\n");
    assert_eq!(events(&w), ["revert", "eject"]);
}

#[test]
fn a_stop_that_is_more_than_the_comment_form_still_stops() {
    // a later edit of the change's own line is a real conflict, whatever the form: the path still stops
    let w = World::new("eject-comment-form-real", &[("rust/c.rs", BEFORE)]);
    let c = w.on_staging(
        "451 T2: c",
        &[("rust/c.rs", "/// a\nfn a() {}\n/// b\nfn b() { 1 }\n")],
    );
    w.on_staging(
        "451 T3: d",
        &[("rust/c.rs", "// a\nfn a() {}\n// b\nfn b() { 2 }\n")],
    );
    let tip = w.staging();
    git(&w.tree, &["checkout", "-q", "--detach", &tip]);
    let got = one(&w.tree, &tip, &c, &[]).unwrap();
    assert_eq!(got, Err(vec!["rust/c.rs".to_owned()]));
    git(&w.tree, &["revert", "--quit"]);
    git(&w.tree, &["reset", "-q", "--hard"]);
}

#[test]
fn a_stop_on_a_file_that_is_not_rust_or_lacks_a_side_still_stops() {
    // only a Rust file is read in the one form; a file one side removed has no three sides to merge
    let w = World::new(
        "eject-comment-form-other",
        &[("docs/c.md", "/// a\nx\n/// b\ny\n"), ("rust/r.rs", BEFORE)],
    );
    let c = w.on_staging(
        "451 T2: c",
        &[
            ("docs/c.md", "/// a\nx\n/// b\ny 1\n"),
            ("rust/r.rs", "/// a\nfn a() {}\n/// b\nfn b() { 1 }\n"),
        ],
    );
    w.on_staging(
        "451 T3: d",
        &[("docs/c.md", "// a\nx\n// b\ny 1\n"), ("rust/r.rs", "")],
    );
    let tip = w.staging();
    git(&w.tree, &["checkout", "-q", "--detach", &tip]);
    let got = one(&w.tree, &tip, &c, &[]).unwrap();
    assert_eq!(
        got,
        Err(vec!["docs/c.md".to_owned(), "rust/r.rs".to_owned()])
    );
    git(&w.tree, &["revert", "--quit"]);
    git(&w.tree, &["reset", "-q", "--hard"]);
}
