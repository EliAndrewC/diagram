//! 477 T26: where a folded finding goes under an open box, and the findings read back.

use super::{at, notes, FOLDED};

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
