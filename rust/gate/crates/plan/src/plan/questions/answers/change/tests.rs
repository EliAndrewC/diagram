use std::path::Path;

use l7r_gate_core::ci::fixtures::{plan_files, task_files};
use l7r_os::tempdir::TempDir;

use super::super::super::tests::root;
use super::{altered, change_refusal, six_answered, ANSWER, CHANGE, CHANGED};

const LINE: &str = "- [ ] T07 [kind: local/tooling] a";

// The feature at `dir` with T07 of `line`, or T07 filed with the rule `field`, over the plan `plan`.
fn asked(dir: &Path, line: &str, plan: &str, host: Option<&str>) -> Option<String> {
    // a tree of its own with the page, so that the tasks which have said what changed are not the real tree's
    let page = dir.join(CHANGE.page());
    std::fs::create_dir_all(page.parent().unwrap()).unwrap();
    std::fs::copy(root().join(CHANGE.page()), page).unwrap();
    let at = dir;
    let dir = &dir.join("specs/open/features/999-x");
    std::fs::create_dir_all(dir).unwrap();
    task_files(dir, &format!("# Tasks\n\n{line}\n"));
    plan_files(&dir, format!("# Plan\n{plan}"));
    change_refusal(at, dir, "T07", host)
}

// The block filed for T07, its answers `said` in turn.
pub(super) fn block(said: [&str; 6]) -> String {
    let filed = CHANGE.attached(&root(), ("", &[]), true).unwrap();
    let mut said = said.iter();
    let lines = filed.lines().map(|l| {
        let answer = l.starts_with(ANSWER).then(|| said.next().unwrap());
        if l.starts_with(CHANGED) {
            return format!("{CHANGED}2, 4");
        }
        answer.map_or_else(|| l.to_owned(), |a| format!("{ANSWER}{a}"))
    });
    lines.collect::<Vec<_>>().join("\n").replace("{T}", "T07")
}

pub(super) const WHOLE: [&str; 6] = [
    "serves `A.one`",
    "none, by `make rule-history`",
    "a first attempt",
    "`make x`, 3 today",
    "no, it counts them all",
    "all three are minor misses",
];

// Would catch a tooling task that names no rule put to a review, or map work and a reason for none held up.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.unnamed_refused.
#[test]
fn a_tooling_task_names_a_rule_or_says_why_none() {
    let dir = TempDir::new("change-unnamed");
    let ask = |line: &str| asked(dir.path(), line, "", None).unwrap_or_default();
    let of = |rule: &str| ask(&LINE.replace("] a", &format!("] [rule: {rule}] a")));
    assert!(ask(LINE).starts_with("T07 names no process rule. "));
    assert!(of("unsettled").starts_with("T07 names no process rule. "));
    assert!(of("the lane").contains("`the lane` is not of the form"));
    assert_eq!(of("none: a file split alone"), "");
    assert_eq!(ask(&LINE.replace("tooling", "map")), "");
}

// Would catch a process change put to a review with its questions gone, open, or at odds with its field; one answered in full held up; or a
// task built inside another's section asked in the wrong place.
// Asserts PROCESS_CHANGE_NAMES_ITS_RULE.block_asked.
#[test]
fn a_task_that_names_a_rule_answers_the_six_before_its_review() {
    let dir = TempDir::new("change-block");
    let line = LINE.replace("] a", "] [rule: serves A.one] a");
    let ask = |plan: &str| asked(dir.path(), &line, plan, None).unwrap_or_default();
    let gone = ask("");
    let head = "answer it:\n\n### T07 Questions: Process change, any work";
    assert!(gone.contains(head), "{gone}");
    assert_eq!(ask(&block(WHOLE)), "");
    let open = ask(&block([
        "no rule: a split",
        "none",
        "",
        "`make x`",
        "<x>",
        "minor",
    ]));
    let faults = "answered - 1 says no rule, and the field `rule` names one: make them agree; 2 names nothing that can be looked up; 3 not answered; 5 not answered. An answer";
    assert!(open.contains(faults), "{open}");
    // which of them altered the work, asked of the first tasks
    let said = |what: &str| ask(&block(WHOLE).replace("2, 4", what));
    assert_eq!(said("none"), "");
    for bad in ["", "7", "the second"] {
        assert!(
            said(bad).contains("answered - under the six, the line `**Changed what was done**: <")
        );
    }
    let told = format!("{CHANGED}2, 4");
    assert!(ask(&block(WHOLE).replace(&told, "")).contains("under the six"));
    assert_eq!(altered("1, 6."), Some(vec![1, 6]));
    // and read from a finished task's file
    let whole = block(WHOLE);
    assert_eq!(six_answered(&whole), Some(Some(vec![2, 4])));
    assert_eq!(six_answered(&whole.replace(&told, "")), Some(None));
    assert_eq!(six_answered(&whole.replace("serves `A.one`", "<x>")), None);
    assert_eq!(six_answered("words"), None);
    let five = block(WHOLE);
    let five = &five[..five.find("6. **").unwrap()];
    assert!(ask(five).contains("answered - 6 taken out of the list; under the six, the line "));
    // inside another's section
    let page = "(docs/process/tooling-checklist.md)";
    let hosted = block(WHOLE).replace("### T07", "### T03");
    let within = |plan: &str| asked(dir.path(), &line, plan, Some("T03")).unwrap_or_default();
    assert!(within(&hosted).contains(&format!(
        "### T03 Questions: Process change, any work {page}, for T07"
    )));
    assert_eq!(
        within(&hosted.replace(page, &format!("{page}, for T07"))),
        ""
    );
}
