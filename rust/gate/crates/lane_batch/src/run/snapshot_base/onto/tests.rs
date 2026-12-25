// A tip brought onto `origin/main`, decided on each call's outcome as given, with no git. The ways are run in a repository in
// `rust/gate/crates/lane_snapshot/src/run/snapshot/red/tests/e2e.rs`.

use super::*;

// Walks the decider, with `answer` giving each call's outcome: the calls made, and whether the tip was brought on.
fn walk(answer: impl Fn(Do, usize) -> bool) -> (Vec<Do>, bool) {
    let mut outs = Vec::new();
    let mut calls = Vec::new();
    loop {
        match next(&outs) {
            Action::Do(d) => {
                let n = calls.iter().filter(|c| **c == d).count();
                outs.push(answer(d, n));
                calls.push(d);
            }
            Action::End(end) => return (calls, end),
        }
    }
}

// Only the calls `clean` names end clean, each its first time (`Clean` always).
fn only(clean: &[Do]) -> impl Fn(Do, usize) -> bool + '_ {
    move |d, n| d == Do::Clean || (n == 0 && clean.contains(&d))
}

// A tip that cannot be checked out is not brought on.
#[test]
fn a_tip_that_cannot_be_checked_out_is_not_brought_on() {
    assert_eq!(walk(only(&[])), (vec![Do::Checkout], false));
}

// A tip that holds main stands where it is checked out.
#[test]
fn a_tip_that_holds_main_stands() {
    let (calls, end) = walk(only(&[Do::Checkout, Do::Holds]));
    assert_eq!((calls, end), (vec![Do::Checkout, Do::Holds], true));
}

// Main's copies of the tip's changes are taken by their steps before git's one merge is tried; where those steps stop, the merge
// is.
// Asserts MAIN_COPIES_TAKEN_BY_STEPS.every_taking_asks.
#[test]
fn main_s_copies_are_taken_by_their_steps_first() {
    let (calls, end) = walk(only(&[Do::Checkout, Do::Copies, Do::Rules]));
    assert_eq!(calls, [Do::Checkout, Do::Holds, Do::Copies, Do::Rules]);
    assert!(end);
    let (calls, end) = walk(only(&[Do::Checkout, Do::Copies, Do::Merge]));
    let merged = [Do::Checkout, Do::Holds, Do::Copies, Do::Rules, Do::Merge];
    assert_eq!((calls, end), (merged.to_vec(), true));
}

// No copies: git's merge is tried, then the archive's rule on what stopped it, then, the tree put back, the taking's rules. Where
// none ends clean the tree is put back once more and the tip is not brought on.
#[test]
fn git_s_merge_then_the_archive_s_rule_then_the_taking_s_rules() {
    let (calls, end) = walk(only(&[Do::Checkout, Do::Merge]));
    assert_eq!(calls, [Do::Checkout, Do::Holds, Do::Copies, Do::Merge]);
    assert!(end);
    let (calls, end) = walk(only(&[Do::Checkout, Do::Archive]));
    assert_eq!(calls.last(), Some(&Do::Archive));
    assert!(end);
    let (calls, end) = walk(only(&[Do::Checkout, Do::Rules]));
    let ruled = [Do::Merge, Do::Archive, Do::Clean, Do::Rules];
    assert_eq!((&calls[3..], end), (&ruled[..], true));
    let (calls, end) = walk(only(&[Do::Checkout]));
    let put_back = [Do::Merge, Do::Archive, Do::Clean, Do::Rules, Do::Clean];
    assert_eq!((&calls[3..], end), (&put_back[..], false));
}
