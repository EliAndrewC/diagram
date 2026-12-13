//! 477 T463: a filing rolls a crate's row index (`rust/gate/crates/<crate>/CLAUDE.md`) past the md-size bar over by topic into its
//! `guide/` parts (`hand_in/plan/guides.rs`, 477 T423), as it rolls request.md, plan.md and tasks.md.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::file;
use super::{the_draft_stands, with_a_foreign_draft, World};

const INDEX: &str = "rust/gate/crates/demo/CLAUDE.md";

/// A crate index of `rows` further rows about 1,000 bytes each, under two topics.
fn index_of(rows: usize) -> String {
    let mut text = "# demo\n\n| crate | look here when | builds on |\n|---|---|---|\n| `demo` | the crate | core |\n"
        .to_owned();
    for n in 0..rows {
        let topic = if n % 2 == 0 { "carry" } else { "lay" };
        let _ = writeln!(
            text,
            "|  | `{topic}/m{n}.rs` (row {n:03}): {} |  |",
            "a row's account of its module ".repeat(32)
        );
    }
    text
}

/// The size of `path` as `rev` holds it.
fn size_at(w: &World, rev: &str, path: &str) -> usize {
    git(&w.root, &["cat-file", "-s", &format!("{rev}:{path}")])
        .parse()
        .unwrap()
}

/// 477 T463, RED FIRST: a crate index the session grew past the bar and filed by name was committed whole, md-size holding the filing
/// (MERGED) or the next hand-in touching the crate rolling it. The filing's own commit rolls it over by topic, its new part in it.
#[test]
fn a_filing_rolls_a_crate_index_it_commits_past_the_bar_over_by_topic() {
    let w = with_a_foreign_draft("file-staged-guides-own");
    put(&w.root, INDEX, &index_of(4));
    git(&w.root, &["add", "--", INDEX]);
    git(&w.root, &["commit", "-qm", "the index"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    put(&w.root, INDEX, &index_of(24));
    let said = file(&w.root, "451: the rows", &[INDEX.to_owned()], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(
        said.stdout.contains(&format!("file-staged: {INDEX}, a crate's row index past the 20000-byte md-size bar, rolled over by topic (477 T423) and was filed with its parts: rust/gate/crates/demo/guide/01-")),
        "{}",
        said.stdout
    );
    let shown = git(&w.root, &["show", "--format=", "--name-only", "HEAD"]);
    assert!(
        shown.starts_with(&format!("{INDEX}\nrust/gate/crates/demo/guide/01-")),
        "{shown}"
    );
    assert!(size_at(&w, STAGING, INDEX) <= 20_000);
    the_draft_stands(&w);
}

/// 477 T463, RED FIRST: a crate index a commit on the clone's HEAD carried past the bar was refused by the filing's md-size (477
/// T411); it is rolled over in a commit of its own before the filing, by both doors; one with an uncommitted edit is left as it
/// stands, md-size refusing the filing.
#[test]
fn a_crate_index_a_commit_carried_past_the_bar_rolls_over_in_a_commit_of_its_own() {
    for committed in [false, true] {
        let w = with_a_foreign_draft(if committed {
            "file-staged-guides-carried-c"
        } else {
            "file-staged-guides-carried"
        });
        put(&w.root, INDEX, &index_of(24));
        git(&w.root, &["add", "--", INDEX]);
        git(&w.root, &["commit", "-qm", "451: the grown index"]);
        let said = if committed {
            super::super::file_committed(&w.root, None)
        } else {
            file(&w.root, "", &[], None)
        };
        assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
        assert!(
            said.stdout.contains(&format!("file-staged: {INDEX}, a crate's row index past the 20000-byte md-size bar, rolled over by topic (477 T423) in a commit of its own on the clone's HEAD, its parts: rust/gate/crates/demo/guide/01-")),
            "{}",
            said.stdout
        );
        assert_eq!(
            git(&w.root, &["log", "-1", "--format=%s", STAGING]),
            "demo: CLAUDE.md rolled over by topic at the md-size bar (make file-staged, 477 T463)"
        );
        assert!(size_at(&w, STAGING, INDEX) <= 20_000);
        the_draft_stands(&w);
    }
    // an uncommitted edit: left as it stands, md-size refusing the filing
    let w = with_a_foreign_draft("file-staged-guides-carried-left");
    put(&w.root, INDEX, &index_of(24));
    git(&w.root, &["add", "--", INDEX]);
    git(&w.root, &["commit", "-qm", "451: the grown index"]);
    let edit = index_of(25);
    put(&w.root, INDEX, &edit);
    let tip = w.rev(STAGING);
    let said = super::super::file_committed(&w.root, None);
    assert_eq!(said.code, 1, "{}{}", said.stdout, said.stderr);
    assert!(said.stderr.contains(INDEX), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), tip);
    assert_eq!(std::fs::read_to_string(w.root.join(INDEX)).unwrap(), edit);
    assert!(!w.root.join("rust/gate/crates/demo/guide").exists());
}
