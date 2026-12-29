use std::path::Path;

use karo_gate_core::ci::fixtures::{plan_files, task_files};
use karo_gate_plan::plan::questions::past_cases::LOG;
use karo_os::tempdir::TempDir;

use super::super::finished::{made_for, owed, said};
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
    // the same half, taking up a lane's repair of its build half, is briefed as a fix; the builder's own checks name no kind
    assert_eq!(asked(&root, "fix"), "");
    assert_eq!(asked(&root, ""), "");
}

// Would catch a repair of a landed task told that its rule is cited nowhere, though the task's first commit cites it (S2298, r754), or one let by
// on a commit that only speaks of the task, is another feature's of the same number, or cited the rule in words since taken out.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded.
#[test]
fn a_repair_rests_on_what_the_task_s_own_commits_cited_and_on_nothing_else() {
    let root = world("finished-repair", "serves NEW_RULE.bites");
    let cited = format!("{}fn g() {{}}\n", cite("//", "NEW_RULE.bites"));
    let lands = |path: &str, text: &str, says: &str| {
        put(&root, path, text);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", says]);
        based(&root);
    };
    entry(&root);
    trigger(&root);
    for (at, says) in [
        "901 T02: as 901 T01 had it",
        "a note on 901 T01",
        "902 T01: x",
        "901 T02, 902 T01: x",
        "901 T011: x",
        "901 T02: x\n\n901 T01: its words",
    ]
    .iter()
    .enumerate()
    {
        lands(&format!("rust/gate/o{at}.rs"), &cited, says);
    }
    lands(CODE, &cited, "901 T01: x");
    lands(CODE, "fn f() {}\n", "901 T03: its citation gone");
    put(&root, "rust/gate/mend.rs", "fn m() {}\n");
    for kind in ["fix", ""] {
        assert!(asked(&root, kind).contains(CITED));
    }
    lands(CODE, &cited, "901 T03, T01 repair r7: x");
    put(&root, "rust/gate/mend.rs", "fn m() -> u8 {}\n");
    for kind in ["fix", ""] {
        assert_eq!(asked(&root, kind), "");
    }
}

// Would catch a standalone task's own commits, which name no feature, passed over, or a filing's subject taken for one.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded.
#[test]
fn a_commit_is_the_task_s_whose_subject_opens_with_it() {
    let mine = [
        ("S9: x", "", "S9"),
        ("S1610, S9 repair r740: x", "", "S9"),
        ("529 T15 (build half): x", "529", "T15"),
        ("F529 T14 and T15: x", "529", "T15"),
    ];
    assert!(mine.iter().all(|(s, f, id)| made_for(s, f, id)));
    let others = [
        ("S9 filed from the coordinator's tree", "", "S9"),
        ("process-looks: S9 look 1 taken", "", "S9"),
        ("S99: after S9", "", "S9"),
        ("530 T15: x", "529", "T15"),
    ];
    assert!(!others.iter().any(|(s, f, id)| made_for(s, f, id)));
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

// Would catch a rule changed with no word of past cases, or with a share of them that its trigger does not hold to be read against; a rule only
// served asked for either; or the builder's own checks counted as refusals.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted.
#[test]
fn a_changed_rule_s_share_of_past_cases_stands_in_its_trigger() {
    let answers = |past: &str| {
        let past = if past.is_empty() {
            String::new()
        } else {
            format!("7. **Past?**\n   - **Answer**: {past}\n")
        };
        format!("### T01 Questions: Process change, any work (docs/process/tooling-checklist.md)\n\n1. **Which?**\n   - **Answer**: `A.one`\n{past}")
    };
    let of = |root: &Path, past: &str, kind: &str| {
        plan_files(&root.join(HOME), format!("# Plan\n\n{}", answers(past)));
        asked(root, kind)
    };
    let root = world("finished-past", "changes NEW_RULE.bites");
    entry(&root);
    let counts = "caught 4 of 5, stopped 0 of 2, by `make x`";
    let share = "`\"past_cases\": \"caught 4 of 5, stopped 0 of 2\"` in its trigger in docs/process/NEW_RULE/ident.json";
    let why = of(&root, counts, "fix");
    assert!(why.contains(LOOKS) && why.contains(share), "{why}");
    trigger(&root);
    assert!(of(&root, counts, "fix").contains(share));
    let held = "{\"triggers\": [{\"kind\": \"looks\", \"task\": \"F901.T01\", \"past_cases\": \"caught 4 of 5, stopped 0 of 2\"}]}";
    put(&root, &format!("{DIR}/NEW_RULE/ident.json"), held);
    assert_eq!(of(&root, counts, "fix"), "");
    assert_eq!(of(&root, "none on record: `git log`", "fix"), "");
    let log = root.join(".git").join(LOG);
    let owes = "its work lacks: an answer to its questions on a process change: 7 not in the list";
    assert!(of(&root, "", "").contains(owes));
    assert!(!log.exists());
    assert!(of(&root, "", "fix").contains(owes));
    let kept = std::fs::read_to_string(&log).unwrap();
    assert!(kept.contains("\"task\":\"901 T01\"") && kept.lines().count() == 1);
    let serves = world("finished-past-serves", "serves NEW_RULE.bites");
    entry(&serves);
    trigger(&serves);
    assert_eq!(of(&serves, "", "fix"), "");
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
    let wants = "lacks: `\"ongoing\": true` in its trigger in docs/process/NEW_RULE/ident.json, or in another `looks` trigger of the task, on the figure whose miss question 6 answers is damage that goes on (\"The second: a refused hand-in stops work.\"); if none is, open that answer with `None`";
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
    // a time that is not said to be one is asked, whatever question 6 answers
    let timed = marks("true, \"target\": \"t\", \"figure\": \"([0-9]+) seconds\"");
    assert!(timed.contains("lacks: in its trigger in docs/process/NEW_RULE/ident.json, on its figure `unbroken`, which reads as a clock time, `\"clock\": true`"), "{timed}");
}

// Would catch a mark asked for again in the first rule's trigger where the task's other trigger holds it, in a decision its field does not
// name (S2312 was refused so on 2026-12-28); or another task's mark taken for this one's.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded.
#[test]
fn a_mark_in_another_trigger_of_the_task_is_enough() {
    let root = world("finished-ongoing-elsewhere", "changes NEW_RULE.bites");
    entry(&root);
    put(&root, CODE, &cite("// ", "NEW_RULE.bites"));
    trigger(&root);
    let plan = sixth("T01", "", "The second: a refused hand-in stops work.");
    plan_files(&root.join(HOME), format!("# Plan\n\n{plan}"));
    let other = |ident: &str, kind: &str, task: &str| {
        let text = format!("{{\"triggers\": [{{\"kind\": \"looks\", \"task\": \"F901.T01\"}}, {{\"kind\": \"{kind}\", \"task\": \"{task}\", \"figures\": {{\"unbroken\": {{\"ongoing\": true}}}}}}]}}");
        put(&root, &format!("{DIR}/{ident}/ident.json"), &text);
        asked(&root, "fix")
    };
    let wants = "or in another `looks` trigger of the task";
    assert!(asked(&root, "fix").contains(wants));
    assert!(other("OTHER_RULE", "looks", "F901.T02").contains(wants));
    assert!(other("OTHER_RULE", "date", "F901.T01").contains(wants));
    assert_eq!(other("OTHER_RULE", "looks", "F901.T01"), "");
    trigger(&root);
    std::fs::remove_dir_all(root.join(DIR).join("OTHER_RULE")).unwrap();
    assert!(asked(&root, "fix").contains(wants));
    assert_eq!(other("NEW_RULE", "looks", "F901.T01"), "");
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
