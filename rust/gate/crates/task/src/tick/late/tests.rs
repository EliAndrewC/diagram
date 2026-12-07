//! 477 T37, RED FIRST: a late note under the ticked task is taken out of its block and kept open as a box of its own, a letter of the
//! task's number no text of the feature names; a plain note stays; a note no letter is left for stays, said.

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_plan::plan::folded::{FOLDED, LATE};

use super::split;

#[test]
fn a_late_note_is_kept_open_as_a_lettered_box_and_a_plain_one_rides() {
    let dir = l7r_shared::tempdir::TempDir::new("task-late-split");
    let d = dir.join("specs/9001-x");
    put(&d, "plan-done.md", "## T02a an old task\n");
    let text = format!("- [ ] T02 two\n      research: rendering\n{FOLDED}a lint\n{FOLDED}a quote{LATE}b4 held T02]\n{FOLDED}a slip{LATE}T02's hand-in waited]\n- [ ] GM review (make gm-reviewed F=9001)\n");
    let (out, said) = split(&d, &text, "T02");
    let want = format!("- [ ] T02 two\n      research: rendering\n{FOLDED}a lint\n\
        - [ ] T02b a quote (folded into T02 late, b4 held T02: kept open at its tick, 477 T37)\n      research: rendering\n\
        - [ ] T02c a slip (folded into T02 late, T02's hand-in waited: kept open at its tick, 477 T37)\n      research: rendering\n\
        - [ ] GM review (make gm-reviewed F=9001)\n");
    assert_eq!(out, want);
    assert_eq!(said.len(), 2);
    let first = &said[0];
    let kept = first.starts_with("tick: kept open T02b - a note folded into T02");
    assert!(kept, "{first}");
    // nothing late: the text as it was
    assert_eq!(
        split(&d, "- [ ] T02 two\n", "T02"),
        ("- [ ] T02 two\n".to_owned(), Vec::new())
    );
    // a lettered task's split takes its number's next letter
    let (out, _) = split(&d, &format!("- [ ] T02a two\n{FOLDED}x{LATE}y]\n"), "T02a");
    assert!(out.contains("- [ ] T02b x"), "{out}");
}

#[test]
fn a_late_note_no_letter_is_left_for_stays_under_its_task_and_is_said() {
    let dir = l7r_shared::tempdir::TempDir::new("task-late-full");
    let d = dir.join("specs/9001-x");
    let every: String = ('a'..='z').map(|l| format!("T05{l} ")).collect();
    put(&d, "plan.md", &every);
    let text = format!("- [ ] T05 five\n{FOLDED}x{LATE}b2 held T05]\n");
    let (out, said) = split(&d, &text, "T05");
    assert_eq!(out, text);
    assert!(said[0].contains("no letter of T05 is free"), "{}", said[0]);
}
