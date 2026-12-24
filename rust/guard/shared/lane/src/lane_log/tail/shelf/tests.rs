use serde_json::{json, Value};

use super::{Shelved, ROOM};

fn rows(from: usize, n: usize) -> Vec<Value> {
    (from..from + n).map(|i| json!({ "n": i })).collect()
}

// Whether `s` holds the rows 0 to `n`, in order.
fn counts(s: &Shelved, n: usize) -> bool {
    s.len() == n && s.iter().enumerate().all(|(i, v)| v["n"] == i)
}

// Catches an append that copies the rows a reader holds, one that shows in the reader's own reading, and one written over another's.
#[test]
fn an_append_shares_the_shelf_and_leaves_its_readers_as_they_were() {
    let first = Shelved::from(Vec::new()).with(rows(0, 3));
    let held = first.clone();
    let more = first.with(rows(3, 2));
    assert!(more.beside(&held));
    assert!(counts(&held, 3) && counts(&more, 5));
    // the older reading added to: the row past its own is taken already
    let other = held.clone().with(rows(3, 1));
    assert!(!other.beside(&held));
    assert!(counts(&held, 3) && counts(&other, 4) && counts(&more, 5));
}

// Past its room a shelf's rows go to a new one: copied while held, moved where not; every reading keeps its own.
#[test]
fn a_full_shelf_is_left_for_a_longer_one() {
    let first = Shelved::from(rows(0, 2));
    let held = first.clone();
    let copied = first.with(rows(2, 1));
    assert!(!copied.beside(&held));
    let moved = copied.with(rows(3, ROOM + 1));
    assert!(counts(&held, 2) && counts(&moved, ROOM + 4));
}

// Readers on other threads while rows are added, each reading whole.
#[test]
fn readers_on_other_threads_keep_their_rows() {
    let mut now = Shelved::from(Vec::new());
    std::thread::scope(|s| {
        for n in 0..300 {
            let held = now.clone();
            s.spawn(move || assert!(counts(&held, n)));
            now = now.clone().with(rows(n, 1));
        }
    });
    assert!(counts(&now, 300));
}
