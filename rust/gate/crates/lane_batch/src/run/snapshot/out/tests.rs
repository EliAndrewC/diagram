// A hold-out's reading of a commit as another's pick ([`super::same`]) on its own: a hold-out reads the batch's fix-up and its
// reverts by it. Its reading of a repository is `e2e`'s (491 T20).

use super::same_by;

mod e2e;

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
