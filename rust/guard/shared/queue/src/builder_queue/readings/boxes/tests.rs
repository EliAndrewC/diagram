use std::collections::BTreeSet;

use super::{Boxes, READ};

fn boxes(of: &[(&str, &str)]) -> Vec<(String, String)> {
    let own = |(id, line): &(&str, &str)| ((*id).to_owned(), (*line).to_owned());
    of.iter().map(own).collect()
}

// Would catch: a box that lands before a task lost or given twice by its order, a task that waits on itself, or an id that is part of another.
#[test]
fn a_task_waits_on_each_open_box_that_lands_before_it() {
    let own = boxes(&[
        ("T3", "lands before T1, and lands before T2"),
        ("T1", "lands before T1"),
        ("T2", "lands before noon"),
        ("T4", "lands before T1"),
        ("T5", "lands before T10"),
    ]);
    let b = Boxes::of(&own);
    let before = |me: &str| b.before(me).collect::<Vec<_>>();
    assert_eq!(before("T1"), ["T3", "T4"]);
    assert_eq!(before("T2"), ["T3"]);
    assert_eq!(before("T9"), Vec::<&str>::new());
    assert!(b.open("T3", "T1") && !b.open("T9", "T1"));
    assert_eq!(b.others("T1").count(), 5);
}

// Would catch: a rest that waits on the task left open to it, or another task that no longer does.
#[test]
fn a_rest_waits_on_no_task_left_open_to_it_and_every_other_task_still_does() {
    let own = boxes(&[
        ("T1", "lands before T2, lands before T3"),
        ("T2", ""),
        ("T3", ""),
    ]);
    let rests = |id: &str| -> BTreeSet<String> {
        let of: &[&str] = if id == "T1" {
            &["9 T2", "91 T3", "9"]
        } else {
            &[]
        };
        of.iter().map(ToString::to_string).collect()
    };
    let b = Boxes::of(&own).less(rests, "9");
    assert!(!b.open("T1", "T2") && b.open("T1", "T3") && b.open("T3", "T2"));
    assert_eq!(b.before("T2").count(), 0);
    assert_eq!(b.before("T3").collect::<Vec<_>>(), ["T1"], "91's own T3");
    assert_eq!(b.others("T2").collect::<Vec<_>>(), ["T2", "T3"]);
}

// Would catch: the boxes indexed again for each task, a read of every line for each.
#[test]
fn each_line_is_read_once_whatever_the_tasks_asking() {
    let own: Vec<_> = (0..400)
        .map(|i| (format!("T{i}"), "plain".to_owned()))
        .collect();
    READ.set(0);
    let b = Boxes::of(&own);
    let waits: usize = own.iter().map(|(id, _)| b.before(id).count()).sum();
    assert_eq!((waits, READ.get()), (0, 400));
}
