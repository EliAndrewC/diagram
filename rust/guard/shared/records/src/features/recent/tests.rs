use super::{is_id, Recent, KEPT};

// Catches the value in use dropped before one no longer asked, a key kept twice, and a list that grows with every commit met.
#[test]
fn the_one_asked_longest_ago_is_dropped() {
    let mut kept = Recent::default();
    for n in 0..KEPT {
        kept.put(n, n * 10);
    }
    assert_eq!(kept.get(&0), Some(0));
    kept.put(KEPT, 1);
    assert_eq!((kept.get(&0), kept.get(&1)), (Some(0), None));
    kept.put(0, 7);
    assert_eq!((kept.get(&0), kept.iter().count()), (Some(7), KEPT));
}

// Catches a branch, which moves, taken for a commit.
#[test]
fn a_commit_is_told_by_its_whole_id() {
    assert!(is_id(&"a1".repeat(20)));
    assert!(!is_id("a1a1a1a1a1") && !is_id("staging") && !is_id(&"z".repeat(40)));
}
