use l7r_records::features::tasks::POINTER;

use super::{pointed, tasks_union};

const BASE: &str = "# Tasks\n\n- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 three\n";

// Two hand-ins of a feature whose tasks.md holds no pointer yet each tick their own box and each lay the pointer. The union takes
// both ticks and the pointer once, with T03 open. This test catches a stop on the pointer, which is a line that is no list line.
#[test]
fn two_first_ticks_each_laying_the_pointer_merge_into_one() {
    let dir = l7r_base::tempdir::TempDir::new("carry-union-pointer");
    let ours = format!("# Tasks\n\n{POINTER}\n\n- [ ] T01 one\n- [ ] T03 three\n");
    let theirs = format!("# Tasks\n\n{POINTER}\n\n- [ ] T02 two\n- [ ] T03 three\n");
    let merged = tasks_union(dir.path(), BASE, &ours, &theirs).unwrap();
    assert_eq!(merged, format!("# Tasks\n\n{POINTER}\n\n- [ ] T03 three\n"));
}

#[test]
fn the_pointer_is_laid_under_the_title_once_and_at_the_top_where_there_is_none() {
    assert_eq!(
        pointed(BASE),
        format!("# Tasks\n\n{POINTER}\n\n- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 three\n")
    );
    assert_eq!(pointed(&pointed(BASE)), pointed(BASE));
    assert_eq!(
        pointed("# Tasks\n- [ ] T01 one\n"),
        format!("# Tasks\n\n{POINTER}\n\n- [ ] T01 one\n")
    );
    assert_eq!(
        pointed("- [ ] T01 one\n"),
        format!("{POINTER}\n\n- [ ] T01 one\n")
    );
}

// Where neither side holds the pointer, none is laid.
#[test]
fn no_side_with_the_pointer_lays_none() {
    let dir = l7r_base::tempdir::TempDir::new("carry-union-no-pointer");
    let ours = "# Tasks\n\n- [ ] T01 one\n- [ ] T02 two\n- [ ] T03 three\n- [ ] T04 four\n";
    let merged = tasks_union(dir.path(), BASE, ours, BASE).unwrap();
    assert_eq!(merged, ours);
}

// One side splits a late note off into T01a and the other ticks a box, the base holding no pointer: T01a stays open, both ticks taken.
#[test]
fn a_late_note_s_split_beside_the_other_side_s_tick_merges() {
    let dir = l7r_base::tempdir::TempDir::new("carry-union-late");
    let base = "- [ ] T01 one\n      folded in: a slip [late: t01 held T01]\n- [ ] T02 two\n";
    let ours =
        format!("{POINTER}\n\n- [ ] T01 one\n      folded in: a slip [late: t01 held T01]\n");
    let slip = "- [ ] T01a a slip (folded into T01 late, t01 held T01: kept open at its tick, 477 T37)\n      research: rendering\n";
    let theirs = format!("{POINTER}\n\n- [ ] T02 two\n{slip}");
    let merged = tasks_union(dir.path(), base, &ours, &theirs).unwrap();
    assert_eq!(merged, format!("{POINTER}\n\n{slip}"));
    let plain = vec![base.to_owned(); 3];
    assert_eq!(super::pointed_sides(plain.clone()), plain);
}
