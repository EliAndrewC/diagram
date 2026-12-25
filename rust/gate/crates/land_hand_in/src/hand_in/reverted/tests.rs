// What a revert accounts for: the code the work changes, never other lines of its file, and never a commit that only takes lines
// out. The whole way through is the lane crate's flow test, `flow/tests/onto_staging.rs`.

use l7r_gate_core::ci::fixtures::git;

use super::super::super::tests::has;
use super::super::tests::{commit, pool};
use super::{into_msg, named, reverts, told};

const FILE: &str = "rust/a.rs";

// `rust/a.rs` of twenty functions, `f2` and `f18` as given, "" leaving one out.
fn text(two: &str, eighteen: &str) -> String {
    (0..20)
        .map(|i| match i {
            2 => two.to_owned(),
            18 => eighteen.to_owned(),
            _ => format!("fn f{i}() {{}}\n"),
        })
        .collect()
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.dropped_change_named.
#[test]
fn only_a_revert_of_the_code_the_work_changes_accounts_for_it() {
    let (_dir, root, _tree) = pool("reverted-lines");
    let sha = |rev: &str| git(&root, &["rev-parse", rev]);
    let (two, far) = ("fn f2() { one() }\n", "fn f18() { one() }\n");
    commit(&root, "both", &[(FILE, &text(two, far))]);
    let base = sha("HEAD");
    let work = text("fn f2() { two() }\n", far);
    commit(&root, "the work", &[(FILE, &work)]);
    let work = sha("HEAD");
    git(&root, &["checkout", "-q", "--detach", &base]);
    let eject = "eject: revert 9001-x T09 (0123456789) of snapshot abc - red";
    commit(&root, eject, &[(FILE, &text(two, ""))]);
    let elsewhere = sha("HEAD");
    assert!(reverts(&root, &work, FILE).unwrap().is_empty());
    let fails = [format!(
        "the working tree does not hold the applied commit's {FILE}"
    )];
    assert_eq!(told(&root, &work, &fails).unwrap(), "");
    for wrong in [elsewhere.as_str(), "nothing"] {
        let why = named(&root, &work, wrong).unwrap_err();
        has(&why, "no revert since this tree's old base");
    }
    // a commit that takes the code out and says nothing of a revert is none
    commit(&root, "tidied", &[(FILE, &text("", ""))]);
    assert!(reverts(&root, &work, FILE).unwrap().is_empty());
    commit(&root, "back", &[(FILE, &text(two, ""))]);
    let subject = "Revert\n\nThis reverts commit 0123.";
    commit(&root, subject, &[(FILE, &text("", ""))]);
    let revert = sha("HEAD");
    assert_eq!(reverts(&root, &work, FILE).unwrap(), [revert.clone()]);
    let kept = named(&root, &work, &revert).unwrap();
    let line = format!("{FILE} (its code reverted by {})", &revert[..10]);
    assert_eq!(kept, [line]);
    has(&told(&root, &work, &fails).unwrap(), "\"Revert\"");
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.dropped_change_named.
#[test]
fn the_message_names_the_reverts_before_its_decisions() {
    assert_eq!(into_msg("s", " "), "s");
    let said = into_msg("s\n\nDecisions: none", "abc");
    let line = "Its change to code the base had reverted left out (REVERTED=abc)";
    assert_eq!(said, format!("s\n\n{line}\n\nDecisions: none"));
}
