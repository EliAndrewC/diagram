// Where a folded finding goes under an open box, and the findings read back.

use super::{at, findings, in_file, late, marked, notes, unmarked, Late, FOLDED, LATE};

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

// A late note - its mark closing the line - is read with its offset, its line and its finding; a plain note, a mark in mid-line and
// another box's note are not.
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

// A note is known by its finding, its mark cut; a late note a builder's tree held loses its mark, one it did not keeps it, a plain
// note is left; a plain note a hand-in's commit did not hold is marked late, a held one and a late one are left - each line's end
// kept, and another box's notes untouched.
#[test]
fn a_note_s_mark_is_cut_where_held_and_written_where_not() {
    let text = format!("- [ ] T02 two\n{FOLDED}a lint\n{FOLDED}a quote{LATE}b4 held T02]\n{FOLDED}a slip{LATE}b4 held T02]\r\n- [ ] T03 three\n{FOLDED}a quote{LATE}y]\n");
    assert_eq!(findings(&text, "T02"), ["a lint", "a quote", "a slip"]);
    let cut = unmarked(&text, "T02", &["a slip", "a lint"]);
    let want = text.replacen(&format!("a slip{LATE}b4 held T02]"), "a slip", 1);
    assert_eq!(cut, want);
    let after = format!("- [ ] T02 two\n{FOLDED}a lint\n{FOLDED}new\n{FOLDED}a slip{LATE}z]\n- [ ] T03 three\n{FOLDED}its own\n");
    let got = marked(&after, "T02", &["a lint"], "after T02's hand-in");
    let want = after.replace("new\n", &format!("new{LATE}after T02's hand-in]\n"));
    assert_eq!(got, want);
}

// The notes of a task that is a file of its own are read and rewritten as they stand under a box.
#[test]
fn a_file_s_notes_are_edited_as_a_box_s() {
    let whole = format!(
        "---\nid: F1.T2\ntitle: t\ntype: Lane\n---\n\n{FOLDED}a{LATE}b2 held T2]\n\nWhy.\n"
    );
    let got = in_file(&whole, "T2", |notes| {
        assert_eq!(findings(notes, "T2"), ["a"]);
        unmarked(notes, "T2", &["a"]) + FOLDED + "b\n"
    });
    let want =
        format!("---\nid: F1.T2\ntitle: t\ntype: Lane\n---\n\n{FOLDED}a\n{FOLDED}b\n\nWhy.\n");
    assert_eq!(got.unwrap(), want);
    assert!(in_file("no header\n", "T2", str::to_owned).is_err());
}
