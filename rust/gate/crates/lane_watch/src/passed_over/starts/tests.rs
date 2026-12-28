use std::collections::BTreeMap;

use super::{moves, named, Starts};

// Catches a batch's list read by its batch's number, or a repair or a detail that names no task taken for one.
#[test]
fn a_detail_names_its_tasks_by_their_own_feature() {
    assert_eq!(named("502 T08,T61a"), ["502 T8", "502 T61a"]);
    assert_eq!(
        named("4431 502:T61,standalone:S12"),
        ["502 T61", "standalone S12"]
    );
    assert_eq!(named("main r752"), ["main r752"]);
    assert!(named("check-develop").is_empty());
    assert!(named("463 D7").is_empty());
}

// Catches a second brief counted as a start, a tree freed that still holds its files, and a moved task's start lost with its old name.
#[test]
fn a_task_starts_once_and_holds_its_tree_until_it_is_freed() {
    let row = |utc: &str, event: &str, tree: &str, detail: &str| {
        format!("{{\"utc\":\"2026-12-28T{utc}:00Z\",\"event\":\"{event}\",\"tree\":\"{tree}\",\"detail\":\"{detail}\"}}\n")
    };
    let log = [
        row("01:00", "brief", "b1", "502 T1"),
        row("02:00", "take", "b2", "standalone S2"),
        row("02:00", "brief", "b2", "standalone S2"),
        row("03:00", "done", "b1", "502 T1"),
        row("04:00", "brief", "b1", "502 T1,T3"),
        row("05:00", "brief", "b2", "standalone S2"),
        "{\"event\":\"brief\" torn\n".to_owned(),
    ]
    .concat();
    let moved = BTreeMap::from([("502 T1".to_owned(), "standalone S9".to_owned())]);
    let read = Starts::read(&log, &moved);
    let said: Vec<(Vec<String>, usize)> = read
        .all
        .iter()
        .map(|s| (s.tasks.clone(), s.held.len()))
        .collect();
    let one = |t: &str| vec![t.to_owned()];
    assert_eq!(
        said,
        [
            (one("502 T1"), 0),
            (one("standalone S2"), 1),
            (one("502 T3"), 1)
        ]
    );
    assert_eq!(read.first["standalone S9"], read.first["502 T1"]);
}

// Catches a move of a move left at its middle name, and a map that loops never answered.
#[test]
fn a_moved_task_is_followed_to_its_name_today() {
    let read = moves(
        "477 T1\t489 T2\t2026-12-18\n489 T2\tS5\t2026-12-25\n1 T1\t1 T2\td\n1 T2\t1 T1\td\ntorn\n",
    );
    assert_eq!(read["477 T1"], "standalone S5");
    assert_eq!(read["489 T2"], "standalone S5");
    assert_eq!(read.len(), 4);
}
