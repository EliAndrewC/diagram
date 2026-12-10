//! 477 T308: a filing splits a request.md past the md-size bar (`make request-split`'s step) and files its parts.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::file;
use super::{the_draft_stands, with_a_foreign_draft};

const REQUEST_MD: &str = "specs/451-x/request.md";

/// A request of `sections` dated `## ` sections of the GM's words, each about `bytes` long.
fn request_of(sections: usize, bytes: usize) -> String {
    let mut text = "# Feature 451 request\n\n".to_owned();
    for n in 1..=sections {
        let _ = write!(text, "## 2026-12-0{n}: the GM's words\n\n");
        text += &"He said a thing worth keeping. ".repeat(bytes / 31);
        text += "\n\n";
    }
    text
}

/// 477 T308, RED FIRST: `make request-split F=` (477 T294) was run by hand, so a request.md the session appended past the md-size
/// bar was filed onto `staging` whole and left for the next lane gate's md-size red. A filing that finds a request.md it commits
/// past the bar splits it first - its sections into request/ parts, the index within the bar, all of it in the filing's commit, said
/// - and a request.md within the bar is filed as it stands; another agent's draft is left alone either way.
#[test]
fn a_filing_splits_a_request_past_the_md_size_bar_into_its_parts_and_files_them() {
    let w = with_a_foreign_draft("file-staged-request-split");
    put(&w.root, REQUEST_MD, &request_of(1, 4_000));
    git(&w.root, &["add", "--", REQUEST_MD]);
    git(&w.root, &["commit", "-qm", "the request"]);
    // within the bar: filed as it stands, nothing split
    put(&w.root, REQUEST_MD, &request_of(2, 4_000));
    let said = file(&w.root, "451: the GM's words", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("request-split"), "{}", said.stdout);
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        REQUEST_MD
    );
    assert!(!w.root.join("specs/451-x/request").exists());
    // past the bar: split, the index and every part in the one commit, staging at it
    let whole = request_of(3, 9_000);
    assert!(whole.len() > l7r_shared::speckit::archive::MD_BOUND);
    put(&w.root, REQUEST_MD, &whole);
    let said = file(&w.root, "451: the GM's words again", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains(&format!("file-staged: {REQUEST_MD} was past the 20000-byte md-size bar, so it was split (make request-split, 477 T294) and filed with its parts: specs/451-x/request/01-")),
        "{}",
        said.stdout
    );
    let shown = git(&w.root, &["show", "--format=", "--name-only", "HEAD"]);
    assert!(
        shown.starts_with(&format!("{REQUEST_MD}\nspecs/451-x/request/01-")),
        "{shown}"
    );
    assert_eq!(shown.lines().count(), 3, "{shown}");
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    let index = git(&w.root, &["cat-file", "-s", &format!("HEAD:{REQUEST_MD}")]);
    assert!(index.parse::<usize>().unwrap() < 20_000, "{index}");
    // the GM's words read back whole from what was filed
    assert_eq!(
        l7r_shared::speckit::archive::request::full(&w.root.join("specs/451-x")),
        whole
    );
    assert_eq!(
        git(
            &w.root,
            &[
                "status",
                "--porcelain",
                "--",
                "specs/451-x/request",
                REQUEST_MD
            ]
        ),
        ""
    );
    the_draft_stands(&w);
}
