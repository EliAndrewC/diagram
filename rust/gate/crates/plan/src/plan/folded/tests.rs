//! 477 T26: where a folded finding goes under an open box, and the findings read back.

use super::{at, late, notes, Late, FOLDED, LATE};

#[test]
fn a_note_goes_after_the_box_s_own_lines_and_before_a_verify_line() {
    let text = "- [x] T01 done\n- [ ] T02 two\n      research: rendering\n- [ ] T03 three\n      research: physical\n      verify: half\n- [ ] T04 four";
    let after = |s: &str| text.find(s).map(|i| i + s.len());
    assert_eq!(at(text, "T02"), after("rendering\n"));
    assert_eq!(at(text, "T002"), after("rendering\n"));
    assert_eq!(at(text, "T03"), text.find("      verify"));
    assert_eq!(at(text, "T04"), Some(text.len()));
    for none in ["T01", "T05"] {
        assert_eq!(at(text, none), None);
    }
}

#[test]
fn the_notes_of_a_box_are_read_in_order_and_no_other_s() {
    let text = format!("- [ ] T02 two\n      research: rendering\n{FOLDED}a quote\n{FOLDED}a lint\n- [ ] T03 three\n{FOLDED}its own\n");
    assert_eq!(notes(&text, "T02"), ["a quote", "a lint"]);
    assert_eq!(notes(&text, "T03"), ["its own"]);
    assert!(notes(&text, "T04").is_empty());
}

/// 477 T37: a late note - its mark closing the line - is read with its offset, its line and its finding; a plain note, a mark in
/// mid-line and another box's note are not.
#[test]
fn a_late_note_is_read_with_its_finding_and_no_plain_one() {
    let marked = format!("{FOLDED}a quote{LATE}b4 held T02]\n");
    let text = format!("- [ ] T02 two\n{FOLDED}a lint\n{marked}{FOLDED}a [late: in words] mid-line\n- [ ] T03 three\n{FOLDED}x{LATE}y]\n");
    let at = text.find(&marked).unwrap();
    let want = Late {
        at,
        line: marked.as_str(),
        finding: "a quote",
        who: "b4 held T02",
    };
    assert_eq!(late(&text, "T02"), [want]);
    assert_eq!(late(&text, "T03").len(), 1);
    assert!(late(&text, "T04").is_empty());
}
