// At `staged` a hand-in that turns another feature's status line to a closing word is asked what closing owes of that feature, as
// the push asks it, and is refused with nothing committed while its report is unwritten. No first pass is asked there, so only the
// promotion of develop to main would meet it.

use std::path::Path;

use l7r_base::builder_pool::Base;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;

use super::super::super::tests::has;
use super::super::run;

const OTHER: &str = "specs/448-y";

// `make builder-done T=T1 F=449` at `staged`, the real first pass over the fixture's landing.
fn at(fx: &super::Fx, tree: &Path) -> Reply {
    let args = ["T1".to_owned(), "449".to_owned()];
    let msg = "449 T1: 448 withdrawn\n\nDecisions: none";
    run(&args, tree, (msg, "", ""), &Ok(Base::Staged), &|a| {
        super::pass(&fx.land, a)
    })
}

// The fixture's tree held for 449 T1 at `staged`, its work giving feature 448 the status `status`.
fn turned(tag: &str, status: &str) -> (super::Fx, std::path::PathBuf) {
    let (fx, tree) = super::at_hand_in(tag);
    git(&fx.root, &["update-ref", "refs/heads/staging", "HEAD"]);
    let spec = format!("# Y\n\n**Status**: {status}\n");
    put(&tree, &format!("{OTHER}/spec.md"), &spec);
    (fx, tree)
}

// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn at_staged_a_status_line_closing_a_feature_with_no_report_is_refused_and_lands_with_it() {
    let (fx, tree) = turned("staged-closes", "Withdrawn 2026-12-22 (449 T1)");
    let said = at(&fx, &tree);
    super::refused_by_the_first_pass(
        &fx,
        &said,
        "448-y reads closed and owes what closing owes: 448-y has no report.md - `make feature-report F=448 WRITE=1` writes it",
    );
    has(&said.stderr, "then run make builder-done again");
    put(&tree, &format!("{OTHER}/report.md"), "# Report\n");
    super::landed(&at(&fx, &tree));
}

// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn at_staged_a_feature_left_open_owes_nothing() {
    let (fx, tree) = turned("staged-closes-open", "Open");
    super::landed(&at(&fx, &tree));
}

// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn a_closing_check_that_cannot_be_asked_refuses() {
    let (_fx, tree) = turned("staged-closes-unread", "Done");
    git(&tree, &["add", "-A"]);
    // the vocabulary the state rule reads first is broken
    put(&tree, ".tooling/affects.json", "{broken");
    let tasks = ["T1".to_owned()];
    let asked = super::Asked {
        tree: &tree,
        base: "HEAD",
        feature: "449",
        tasks: &tasks,
        note: "",
        message: "",
        kind: "",
        staged: true,
    };
    let said = super::super::closes::refusals(&asked);
    assert_eq!(said.len(), 1, "{said:?}");
    has(&said[0], "what closing owes could not be asked: ");
}
