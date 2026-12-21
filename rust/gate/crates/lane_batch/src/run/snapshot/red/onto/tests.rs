// A tip brought onto `origin/main`, decided on each call's outcome as given (491 T18, plan D1): no git. The ways run in a repository
// are `red::tests::e2e`'s.

use super::*;

// The decider walked, `answer` giving each call's outcome: the calls made, and whether the tip was brought on.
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

// A tip that cannot be checked out is not brought on (the pool line's test before 491 T18: `onto_main(tree, "nosuchcommit")`).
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

// 489 T84 (lane-587): main's copies of the tip's changes taken by their steps before git's one merge is tried; copies whose steps stop
// go on to the merge.
#[test]
fn main_s_copies_are_taken_by_their_steps_first() {
    let (calls, end) = walk(only(&[Do::Checkout, Do::Copies, Do::Rules]));
    assert_eq!(calls, [Do::Checkout, Do::Holds, Do::Copies, Do::Rules]);
    assert!(end);
    let (calls, end) = walk(only(&[Do::Checkout, Do::Copies, Do::Merge]));
    let merged = [Do::Checkout, Do::Holds, Do::Copies, Do::Rules, Do::Merge];
    assert_eq!((calls, end), (merged.to_vec(), true));
}

// No copies: git's merge; stopped, the archive's rule (464 T133); stopped again, the tree put back and the taking's rules (495 T29);
// none clean, the tree put back once more and the tip not brought on.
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
