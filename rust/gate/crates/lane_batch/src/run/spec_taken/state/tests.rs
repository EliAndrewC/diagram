// What a taking takes, on descriptions held in memory: no git, no `make`.

use super::*;
use crate::run::fixup::tests::strings;

const PART: &str = "specs/open/features/461-x/archive/refuse.md";
const TASKS: &str = "specs/open/features/461-x/tasks.md";

// A part `name` that the candidate holds. `there` says whether `staging` holds it too, and if so it is rewritten there.
fn part(name: &str, there: bool) -> Part {
    Part {
        name: name.to_owned(),
        here: true,
        there,
        alike: false,
    }
}

fn desc(parts: Vec<Part>) -> Desc {
    Desc {
        at: "c1".to_owned(),
        head: "c1".to_owned(),
        staging: "s1".to_owned(),
        holds: true,
        parts,
    }
}

#[test]
fn a_part_staging_dropped_is_removed_and_one_it_rewrote_checked_out() {
    let t = taking(&desc(vec![part(PART, false), part(TASKS, true)])).unwrap();
    assert_eq!(t.staging, "s1");
    assert_eq!(t.paths, [PART, TASKS]);
    assert_eq!(t.out, [TASKS]);
    assert_eq!(t.gone, [PART]);
}

// A part that `staging` added, which the candidate does not hold, and one that it has not fixed are never taken.
#[test]
fn a_part_staging_added_or_has_not_fixed_is_never_taken() {
    let added = Part {
        here: false,
        ..part(TASKS, true)
    };
    let unfixed = Part {
        alike: true,
        ..part(TASKS, true)
    };
    let t = taking(&desc(vec![
        added.clone(),
        part(PART, false),
        unfixed.clone(),
    ]));
    assert_eq!(t.unwrap().paths, [PART]);
    for alone in [added, unfixed] {
        assert!(taking(&desc(vec![alone])).unwrap().paths.is_empty());
    }
}

#[test]
fn a_tree_off_the_batch_s_ref_no_ref_or_a_staging_without_the_frozen_tip_takes_nothing() {
    let d = desc(vec![part(PART, false)]);
    assert!(taking(&d).is_some());
    for off in [
        Desc {
            head: "c0".to_owned(),
            ..d.clone()
        },
        Desc {
            at: String::new(),
            head: String::new(),
            ..d.clone()
        },
        Desc {
            holds: false,
            ..d.clone()
        },
    ] {
        assert_eq!(taking(&off), None, "{off:?}");
    }
}

#[test]
fn the_rows_parts_are_each_named_once_and_a_row_naming_no_spec_file_leaves_none() {
    let dup = format!("first-pass push-checks: /{PART}:3: task id T01 is taken");
    let both = format!("{dup}; spec-lint: {TASKS}:2: a box twice");
    assert_eq!(parts(&[dup.clone(), both]), Some(strings(&[PART, TASKS])));
    assert_eq!(parts(&[dup, "first-pass a lock".to_owned()]), None);
}
