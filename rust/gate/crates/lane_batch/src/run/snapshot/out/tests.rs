// A hold-out's reading of a commit as another's pick ([`super::same`]) on its own: a hold-out reads the batch's fix-up and its
// reverts by it.

use super::same_by;

// 491 T16: one commit, a pick of it (its author, author time and subject kept on another parent) and another commit, as git's
// `show -s --format=%an%x00%ae%x00%at%x00%s` reads them; a sha's own reading is never asked of itself.
#[test]
fn a_pick_is_its_commit_and_another_commit_is_not() {
    // `one` and its pick `copy` read alike, `two` apart
    let of = |c: &str| {
        let (at, subject) = if c == "two" { (1, "two") } else { (0, "one") };
        format!("t\0t@t\0{}\0{subject}", 1_765_000_000 + at)
    };
    assert!(same_by("one", "one", &|_| unreachable!()));
    assert!(same_by("copy", "one", &of));
    assert!(!same_by("two", "one", &of));
}

// 497 T62: lane-621 landed nothing, yet its line said it landed past its held changes.
#[test]
fn the_held_changes_line_says_whether_the_batch_landed() {
    let of = |landed| super::said(("lane-1", landed), &[], &["a row".to_owned()], "", "at");
    assert!(of(true).contains("batch lane-1 landed with "));
    assert!(of(false).contains("batch lane-1 ended, nothing landed, with "));
}

// Repair r674 (lane-628): a held change's new paths, read from its own diff - a file added into the directory it made, or an edit to a
// path it added, rests on it; a file of a directory that stood before does not, and nothing rests on a hold that added nothing.
#[test]
fn a_commit_touching_what_a_held_change_made_rests_on_it() {
    use super::rests::{made_by, rests_on};
    let dir = repo("lane-out-rests");
    made(&dir, "old/a.txt", "base");
    let split = made(&dir, "new/deep/Cargo.toml", "the split");
    let added_in = made(&dir, "new/deep/src/tests.rs", "a file in the split's crate");
    let edit = made(
        &dir,
        "new/deep/Cargo.toml",
        "an edit to the split's manifest",
    );
    let beside = made(&dir, "old/b.txt", "a file beside");
    let footprint = made_by(&dir, &[split]);
    assert!(rests_on(&dir, &added_in, &footprint));
    assert!(rests_on(&dir, &edit, &footprint));
    assert!(!rests_on(&dir, &beside, &footprint));
    let none = made_by(&dir, &[]);
    assert!(!rests_on(&dir, &added_in, &none));
}
