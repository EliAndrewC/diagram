// The tick's rule over a tasks.md hunk both sides changed, through the carry's own `keep_both`.

use super::super::{keep_both, Kind};
use super::id;

// A merged tasks.md holding one diff3 conflict.
fn hunk(ours: &str, base: &str, theirs: &str) -> String {
    format!("top\n<<<<<<< a\n{ours}||||||| o\n{base}=======\n{theirs}>>>>>>> b\nend\n")
}

fn tasks(ours: &str, base: &str, theirs: &str) -> Result<String, String> {
    keep_both(&hunk(ours, base, theirs), Kind::Tasks)
}

const OPEN: &str = "- [ ] T113 the fix\n      research: rendering\n";
const TAGGED: &str = "- [ ] T113 [blocking] the fix\n      research: rendering\n";
const TICKED: &str = "- [x] T113 the fix\n      research: rendering\n";

#[test]
fn a_removed_or_ticked_task_wins_over_an_edit_of_its_open_box_on_either_side() {
    // one side's tick removed T113's line while the other tagged it [blocking]
    assert_eq!(tasks(TAGGED, OPEN, ""), Ok("top\nend\n".to_owned()));
    assert_eq!(tasks("", OPEN, TAGGED), Ok("top\nend\n".to_owned()));
    assert_eq!(
        tasks(TICKED, OPEN, TAGGED),
        Ok(format!("top\n{TICKED}end\n"))
    );
    assert_eq!(
        tasks(TAGGED, OPEN, TICKED),
        Ok(format!("top\n{TICKED}end\n"))
    );
    // a removal over a tick: the archive holds it; both removed, nothing
    assert_eq!(tasks(TICKED, OPEN, ""), Ok("top\nend\n".to_owned()));
    assert_eq!(tasks("", OPEN, ""), Ok("top\nend\n".to_owned()));
    // an edit over the side that kept the box: the edit
    assert_eq!(tasks(OPEN, OPEN, TAGGED), Ok(format!("top\n{TAGGED}end\n")));
    assert_eq!(tasks(TAGGED, OPEN, OPEN), Ok(format!("top\n{TAGGED}end\n")));
    // the same edit, or the same tick, on both sides is that one
    assert_eq!(
        tasks(TAGGED, OPEN, TAGGED),
        Ok(format!("top\n{TAGGED}end\n"))
    );
    assert_eq!(
        tasks(TICKED, OPEN, TICKED),
        Ok(format!("top\n{TICKED}end\n"))
    );
}

#[test]
fn a_block_one_side_kept_takes_the_other_s_fate_and_added_blocks_stay_where_they_stand() {
    let two = format!("{OPEN}- [ ] T114 next\n");
    // ours removed T113 and kept T114; theirs edited T114 and kept T113, filing T120 after it
    assert_eq!(
        tasks(
            "- [ ] T114 next\n",
            &two,
            &format!(
                "{OPEN}- [ ] T114 next, edited\n- [ ] T120 filed\n      research: rendering\n"
            )
        ),
        Ok(
            "top\n- [ ] T114 next, edited\n- [ ] T120 filed\n      research: rendering\nend\n"
                .to_owned()
        )
    );
    // ours ticked T113 in place, theirs edited it; each filed its own task before T114, ours first, one both filed kept once
    assert_eq!(
        tasks(
            &format!("{TICKED}- [ ] T121 a\n- [ ] T123 both\n- [ ] T114 next\n"),
            &two,
            &format!("{TAGGED}- [ ] T122 b\n- [ ] T123 both\n- [ ] T114 next\n")
        ),
        Ok(format!(
            "top\n{TICKED}- [ ] T121 a\n- [ ] T123 both\n- [ ] T122 b\n- [ ] T114 next\nend\n"
        ))
    );
    // a blank both sides kept, and an added block at the hunk's head
    assert_eq!(
        tasks(
            &format!("- [ ] T1 first\n\n{TAGGED}"),
            &format!("\n{OPEN}"),
            "\n"
        ),
        Ok("top\n- [ ] T1 first\n\nend\n".to_owned())
    );
}

#[test]
fn anything_the_tick_s_rule_does_not_decide_still_stops() {
    let differently =
        Err("both sides changed one task's block differently: - [ ] T113 the fix".to_owned());
    assert_eq!(
        tasks(
            TAGGED,
            OPEN,
            "- [ ] T113 the fix, reworded\n      research: rendering\n"
        ),
        differently
    );
    assert_eq!(
        tasks(
            TICKED,
            OPEN,
            "- [x] T113 the fix\n      research: physical\n"
        ),
        differently
    );
    let changed = Err("a hunk both sides changed, not only added to".to_owned());
    // a block with no task id changed or dropped by a side
    assert_eq!(tasks("- a\n", "- old\n", "- b\n"), changed);
    assert_eq!(
        tasks(
            TAGGED,
            &format!("- note\n{OPEN}"),
            &format!("- note\n{OPEN}")
        ),
        changed
    );
    // a line that is no list line, on any side
    assert_eq!(tasks("## Heading\n", OPEN, ""), changed);
    // a task moved past another, or held twice
    let two = format!("{OPEN}- [ ] T114 next\n");
    assert_eq!(
        tasks(&format!("- [ ] T114 next\n{OPEN}"), &two, &two),
        Err("a side moved or doubled a task's block: - [ ] T113 the fix".to_owned())
    );
    assert_eq!(
        tasks(&format!("{OPEN}{TAGGED}"), OPEN, ""),
        Err("a side moved or doubled a task's block: - [ ] T113 [blocking] the fix".to_owned())
    );
    // a box whose word after it is no task id is a block with no id
    assert_eq!(tasks("- [ ] Tx a\n", "- [ ] Tx b\n", ""), changed);
    assert_eq!(tasks("- [ ] T a\n", "- [ ] T b\n", ""), changed);
    assert_eq!(tasks("- [ ]\n", "- [ ] \n", ""), changed);
}

// A finding `make task-add FOLD_INTO=` wrote under an open box is never dropped with that box: where the other side removed or ticked the
// box, the hunk stops naming the note, on either side.
#[test]
fn a_note_folded_under_a_box_the_other_side_removed_or_ticked_stops() {
    let folded = format!("{OPEN}      folded in: a quote drops its mark\n");
    for (ours, theirs) in [
        ("", folded.as_str()),
        (folded.as_str(), ""),
        (TICKED, folded.as_str()),
        (folded.as_str(), TICKED),
    ] {
        let said = tasks(ours, OPEN, theirs).unwrap_err();
        assert!(said.contains("folded in: a quote drops its mark"), "{said}");
    }
    // a fold over the side that kept the box: the fold
    assert_eq!(
        tasks(OPEN, OPEN, &folded),
        Ok(format!("top\n{folded}end\n"))
    );
}

// Would catch a lettered task's box read as no box, so that a hunk of it stops the carry.
#[test]
fn a_lettered_task_s_block_has_its_id() {
    assert_eq!(id("- [ ] S12a late\n      x\n"), Some("S12a"));
    assert_eq!(id("- [ ] Sx late\n"), None);
}
