// The arms of the decisions that the first cases left unreached, each by what it would let through (491 T79).

use std::path::Path;

use super::super::{at_rev, is_new, judge_staging, standing, why};
use super::{based, commit, git, line, refused, repo, run_push, spec, OPEN, OVERFLOW, QUOTE};
use l7r_os::tool::ask;

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.new_features_only.
// Catches a spec that the other side of a merge holds asked for an approval again, and a first spec beside a feature's other files read
// as a renumbering of itself.
#[test]
fn a_merges_other_side_is_not_new_and_a_first_spec_is() {
    let (_dir, at, _) = repo("merge-side");
    git(&at, &["checkout", "-q", "-b", "other"]);
    spec(&at, "396-theirs", "# 396\n");
    commit(&at, "theirs");
    git(&at, &["checkout", "-q", "main"]);
    assert!(is_new(
        &at,
        "specs/open/features/396-theirs/spec.md",
        "theirs"
    ));
    let theirs = ask(
        Path::new(&at),
        "git",
        &["-C", &at, "rev-parse", "other"],
        "",
    )
    .out;
    std::fs::write(format!("{at}/.git/MERGE_HEAD"), theirs).unwrap();
    assert!(!is_new(
        &at,
        "specs/open/features/396-theirs/spec.md",
        "theirs"
    ));

    std::fs::create_dir_all(format!("{at}/specs/open/features/395-bare")).unwrap();
    std::fs::write(
        format!("{at}/specs/open/features/395-bare/request.md"),
        "x\n",
    )
    .unwrap();
    commit(&at, "a request alone");
    spec(&at, "395-bare", "# 395\n");
    assert!(is_new(&at, "specs/open/features/395-bare/spec.md", "bare"));
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.asked_is_approved.
// Asserts FEATURE_FILED_WITH_GM_APPROVAL.approval_quoted.
// Catches an issue that gm-assistant did not write passed on the standing words, and a bad quote beside an overflow line refused for the
// overflow alone.
#[test]
fn an_issue_of_another_author_and_a_bad_quote_beside_an_overflow_line() {
    let std = "you should treat features that I have asked to be filed as automatic approval";
    let req = "# Request: EliAndrewC/diagram#7\n\nthe body, by someone else\n";
    assert!(!standing(&line(std), req));
    let (_dir, at, _) = repo("overflow-quoted");
    spec(&at, "390-new", &format!("{OVERFLOW}{}", line("ok go")));
    let none: [String; 0] = [];
    let got = judge_staging("git add -A", &at, || &none[..]);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].0, "short");
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
// Catches a blank line of the review rows counted as a row that waits, and an approval the base already quoted taken for a new one.
#[test]
fn a_blank_review_row_waits_for_nothing_and_an_old_quote_approves_no_reopening() {
    let quoted = |status: &str| format!("**Status**: {status}\n{}", line(QUOTE));
    let (_dir, at, tr) = based(
        "old-quote",
        &[("300-closed", &quoted("Done 2026-10-01")), OPEN],
    );
    spec(&at, "300-closed", &quoted("Filed"));
    spec(&at, "307-tasks", "**Status**: In progress\n");
    let feature = std::path::Path::new(&at).join("specs/open/features/307-tasks");
    l7r_os::testkit::tasks::put(&feature, "- [x] T01 a\n");
    std::fs::write(feature.join("gm-review.jsonl"), "\n  \n").unwrap();
    commit(&at, "reopened on the old words");
    assert!(refused(
        &run_push(&at, &tr),
        "open/features/300-closed/spec.md: closed before"
    ));
    let state = |dir| at_rev(&at, "HEAD", dir).unwrap().state;
    let blank = state("307-tasks").to_owned();
    std::fs::write(feature.join("gm-review.jsonl"), "").unwrap();
    commit(&at, "no rows");
    assert_eq!(blank, state("307-tasks"));
}

// Asserts FEATURE_FILED_WITH_GM_APPROVAL.landed_open.
// Catches the GM-box advice given to a push whose approval quotes words the GM did not write.
#[test]
fn a_foreign_quote_beside_the_gms_box_is_told_of_the_quote() {
    let said = why("reopened-not-found-gm-box", "p");
    assert!(said.contains("reopened and left open") && !said.contains("the GM's to tick"));
}
