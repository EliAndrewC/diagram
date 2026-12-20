// 494 T96: a box one side rolled over into a part, the other side's edit of it carried there; a box truly ticked or withdrawn
// still stops the merge that would lose a finding folded under it.

use super::super::tasks_union;
use super::{laid, unrolled, Moved};

const BASE: &str = "# Tasks\n\n- [ ] T82 eighty-two\n      research: rendering\n- [ ] T83 eighty-three\n      research: rendering\n- [ ] T84 eighty-four\n      research: rendering\n";
const NOTE: &str = "      folded in: a finding [t83]\n";
const T83: &str = "- [ ] T83 eighty-three\n      research: rendering\n";

// The base with T83's finding folded under it: the snapshot's side.
fn folded() -> String {
    BASE.replace(T83, &format!("{T83}{NOTE}"))
}

// The base with T83 gone from tasks.md: rolled, ticked away or withdrawn alike there.
fn without() -> String {
    BASE.replace(T83, "")
}

#[test]
fn a_box_the_other_side_rolled_into_a_part_is_merged_and_its_edit_carried_there() {
    let dir = l7r_base::tempdir::TempDir::new("carry-rolled");
    let part = format!("<!-- Part 9 -->\n\n{T83}");
    let (ours, theirs) = (folded(), without());
    let (sides, moved) = unrolled([BASE, &ours, &theirs], ["", &part]);
    let edit = format!("{T83}{NOTE}");
    let want = Moved {
        task: "T83".to_owned(),
        base: T83.to_owned(),
        edit: edit.clone(),
    };
    assert_eq!(moved, vec![want]);
    assert_eq!(sides[1], BASE, "ours put back to the base's words");
    let merged = tasks_union(dir.path(), &sides[0], &sides[1], &sides[2]).unwrap();
    assert_eq!(merged, without(), "T83 off tasks.md, as the roll left it");
    // the part takes the edit; one holding it already (the roll took it) or holding no such box is left; a third form stops
    assert_eq!(
        laid(&part, &moved[0]),
        Ok(Some(format!("<!-- Part 9 -->\n\n{edit}")))
    );
    assert_eq!(
        laid(&format!("<!-- Part 9 -->\n\n{edit}"), &moved[0]),
        Ok(None)
    );
    assert_eq!(laid("<!-- Part 9 -->\n", &moved[0]), Ok(None));
    let third = laid("- [ ] T83 eighty-three, retitled\n", &moved[0]).unwrap_err();
    let why = "both sides changed one task's block differently";
    assert!(third.starts_with(why), "{third}");
    // the sides the other way round: theirs edited, ours rolled
    let (sides, moved) = unrolled([BASE, &theirs, &ours], [&part, ""]);
    assert_eq!((sides[2].as_str(), moved.len()), (BASE, 1));
}

#[test]
fn a_box_ticked_on_the_other_side_still_stops_the_merge_that_would_lose_its_finding() {
    let dir = l7r_base::tempdir::TempDir::new("carry-rolled-ticked");
    // moved to tasks-done.md by the tick, or ticked in the part it was rolled into: no open box in a part
    let ours = folded();
    for part in ["", "- [x] T83 eighty-three\n      research: rendering\n"] {
        let (sides, moved) = unrolled([BASE, &ours, &without()], ["", part]);
        assert!(moved.is_empty());
        let why = tasks_union(dir.path(), &sides[0], &sides[1], &sides[2]).unwrap_err();
        assert!(why.starts_with("a finding folded under the box"), "{why}");
    }
}

#[test]
fn a_box_withdrawn_on_the_other_side_still_stops_the_merge_that_would_lose_its_finding() {
    let dir = l7r_base::tempdir::TempDir::new("carry-rolled-withdrawn");
    // withdrawn: in no part of its side, though that side rolled other boxes
    let part = "- [ ] T84 eighty-four\n      research: rendering\n";
    let (ours, theirs) = (folded(), without());
    let (sides, moved) = unrolled([BASE, &ours, &theirs], ["", part]);
    assert!(moved.is_empty());
    let why = tasks_union(dir.path(), &sides[0], &sides[1], &sides[2]).unwrap_err();
    assert!(why.starts_with("a finding folded under the box"), "{why}");
}
