use std::path::Path;

use l7r_gate_core::ci::fixtures::{plan_files, task_files};
use l7r_os::tempdir::TempDir;

use super::super::finished::{owed, said};
use super::super::DIR;
use super::{cite, layouts::new_ident};
use crate::checks::tests::{based, commit, git, held, put};

pub(super) const CODE: &str = "rust/gate/x.rs";
pub(super) const HOME: &str = "specs/open/features/901-x";

// A tree with the decision NEW_RULE, whose card names `bites`, and the task T01 of 901 whose field is `rule`; its work is still to be written.
pub(super) fn world(tag: &str, rule: &str) -> TempDir {
    let root = held(tag);
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        "sum\n\n- `bites`: it bites.\n",
    );
    std::fs::create_dir_all(root.join(HOME)).unwrap();
    task_files(
        &root.join(HOME),
        &format!("# Tasks\n\n- [ ] T01 [rule: {rule}] a\n- [ ] T02 [questions: Aim] b\n"),
    );
    commit(&root);
    based(&root);
    root
}

fn asked(root: &Path, kind: &str) -> String {
    owed(root, "901", &["T01".to_owned(), "T02".to_owned()], kind).concat()
}

fn entry(root: &Path) {
    put(
        root,
        &format!("{DIR}/NEW_RULE/history.md"),
        "## A bite (901 T01)\n",
    );
}

fn trigger(root: &Path) {
    let text = "{\"triggers\": [{\"kind\": \"looks\", \"task\": \"F901.T01\"}]}";
    put(root, &format!("{DIR}/NEW_RULE/ident.json"), text);
}

const CITED: &str = "a line `PROCESS: NEW_RULE.bites` above what carries the rule";
const ENTRY: &str = "an entry in docs/process/NEW_RULE/history.md naming 901 T01";
const LOOKS: &str = "\"task\": \"F901.T01\", \"rule\": \"bites\"";

// Would catch a process change handed in with its rule cited nowhere, no entry for the next attempt to find, or no look to come; a citation
// in a comment that only names the rule taken for one; or a build half held for what its closing half writes.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded.
#[test]
fn a_finished_process_change_cites_its_rule_and_leaves_its_entry_and_its_looks() {
    let root = world("finished-owes", "serves NEW_RULE.bites");
    put(&root, CODE, "// Asserts NEW_RULE.bites.\nfn f() {}\n");
    let why = asked(&root, "fix");
    assert!(
        [CITED, ENTRY, LOOKS].iter().all(|w| why.contains(w)),
        "{why}"
    );
    assert!(!why.contains("T02"), "{why}");
    assert_eq!(asked(&root, "build-half"), "");
    entry(&root);
    trigger(&root);
    let why = asked(&root, "fix");
    assert!(
        why.contains(CITED) && !why.contains(ENTRY) && !why.contains(LOOKS),
        "{why}"
    );
    put(
        &root,
        CODE,
        &format!("{}fn f() {{}}\n", cite("//", "NEW_RULE.bites")),
    );
    assert_eq!(asked(&root, "fix"), "");
}

// Would catch a closing half held for a citation its build half wrote, or one let by on a citation in a file that neither half changed, or
// that another task's half did.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded.
#[test]
fn a_closing_half_rests_on_what_its_build_half_cited_and_on_nothing_else() {
    let root = world("finished-halves", "serves NEW_RULE.bites");
    let cited = format!("{}fn g() {{}}\n", cite("//", "NEW_RULE.bites"));
    let half = |path: &str, text: &str, says: &str| {
        put(&root, path, text);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", says]);
        based(&root);
    };
    half(
        "rust/gate/other.rs",
        &cited,
        "901 T02: x\n\nLeaves open: T02",
    );
    half(
        CODE,
        "fn f() {}\n",
        "901 T01 (build half): x\n\nLeaves open: T01",
    );
    entry(&root);
    trigger(&root);
    // its own files are the decision's alone, and its build half's code cites nothing
    let why = asked(&root, "closing-half");
    assert!(why.contains(CITED), "{why}");
    assert_eq!(asked(&root, "fix"), "");
    half(
        "rust/gate/y.rs",
        &cited,
        "901 T01, T03: y\n\nLeaves open: T01",
    );
    assert_eq!(asked(&root, "closing-half"), "");
    put(&root, CODE, "fn f() -> u8 {}\n");
    assert_eq!(asked(&root, "closing-half"), "");
    assert!(asked(&root, "fix").contains(CITED));
}

// Would catch a rule reworded on its card alone held for a citation, one taken off its card asked for more than its entry, or one said to be
// added that is on no card let by.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded.
#[test]
fn a_rule_changed_on_its_card_alone_or_taken_away_owes_less() {
    let root = world("finished-card", "changes NEW_RULE.bites");
    entry(&root);
    trigger(&root);
    assert_eq!(asked(&root, "fix"), "");
    let gone = world("finished-gone", "changes NEW_RULE.barks");
    put(&gone, CODE, "fn f() {}\n");
    let why = asked(&gone, "fix");
    assert!(
        why.contains(ENTRY) && !why.contains("PROCESS:") && !why.contains("trigger {"),
        "{why}"
    );
    let new = world("finished-new", "adds NEW_RULE.barks: it barks at all");
    assert!(asked(&new, "fix").contains("`NEW_RULE.barks` written on its card"));
    // a decision with no such files is asked nothing, nor is a reason for no rule or a standalone task that is not there
    let old = world("finished-old", "serves OLD_RULE.bites");
    assert_eq!(asked(&old, "fix"), "");
    let none = world("finished-none", "none: a file split alone");
    assert_eq!(asked(&none, "fix"), "");
    assert!(owed(&none, "901", &["S9".to_owned()], "fix").is_empty());
    assert_eq!(said("standalone", "S9"), "S9");
}

// The six questions as T01's section holds them, all but the sixth left out, its answer `said`; `whose` ends the heading.
fn sixth(task: &str, whose: &str, said: &str) -> String {
    format!("### {task} Questions: Process change, any work (docs/process/tooling-checklist.md){whose}\n\n6. **Which of the figures, if missed, would mean damage that goes on?**\n   - **Answer**: {said}\n\n")
}

// Would catch a figure whose miss its own task calls ongoing damage left unmarked in its trigger, so that the miss waits its turn (8 of the
// first twenty changes named one and 5 had no mark, 529 T08), or a change with no such figure held for a mark.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded.
#[test]
fn a_figure_called_ongoing_damage_is_marked_in_its_trigger() {
    let root = world("finished-ongoing", "changes NEW_RULE.bites");
    entry(&root);
    trigger(&root);
    let ask = |plan: &str| {
        plan_files(&root.join(HOME), format!("# Plan\n\n{plan}"));
        asked(&root, "fix")
    };
    let named = "The second: a refused hand-in stops work.";
    let why = ask(&sixth("T01", "", named));
    let wants = "lacks: `\"ongoing\": true` in its trigger in docs/process/NEW_RULE/ident.json, on the figure whose miss question 6 answers is damage that goes on (\"The second: a refused hand-in stops work.\"); if none is, open that answer with `None`";
    assert!(why.contains(wants), "{why}");
    assert_eq!(ask(&sixth("T01", "", "None: each is a minor miss.")), "");
    // built inside T02's section, whose own answers are not T01's
    let own = sixth("T02", "", named);
    assert_eq!(ask(&own), "");
    let within = ask(&format!("{own}{}", sixth("T02", ", for T01", named)));
    assert!(within.contains(wants), "{within}");
    let marks = |mark: &str| {
        let text = format!("{{\"triggers\": [{{\"kind\": \"looks\", \"task\": \"F901.T01\", \"figures\": {{\"works\": {{}}, \"unbroken\": {{\"ongoing\": {mark}}}}}}}]}}");
        put(&root, &format!("{DIR}/NEW_RULE/ident.json"), &text);
        ask(&sixth("T01", "", named))
    };
    assert!(marks("false").contains(wants));
    assert_eq!(marks("true"), "");
}

// Would catch a figure left to a person where a command could print it, which an agent must then read at each look, or one with its reason held.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded.
#[test]
fn a_figure_left_to_a_person_says_why_no_command_prints_it() {
    let root = world("finished-by-hand", "changes NEW_RULE.bites");
    entry(&root);
    let ask = |more: &str| {
        let text = format!("{{\"triggers\": [{{\"kind\": \"looks\", \"task\": \"F901.T01\", \"figures\": {{\"works\": {{\"target\": \"t\"}}, \"unbroken\": {{\"by_hand\": \"x\"{more}}}, \"used\": {{\"by_hand\": \"y\"{more}}}}}}}]}}");
        put(&root, &format!("{DIR}/NEW_RULE/ident.json"), &text);
        asked(&root, "fix")
    };
    let wants =
        "a command for `unbroken`, `used` in its trigger in docs/process/NEW_RULE/ident.json";
    assert!(ask("").contains(wants));
    assert!(ask(", \"no_command\": \" \"").contains(wants));
    assert_eq!(ask(", \"no_command\": \"it is in the transcripts\""), "");
}
