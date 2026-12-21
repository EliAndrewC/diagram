// The candidate formed again at a cut, decided on each call's outcome as given (491 T18, plan D1): no git. The candidate formed in a
// repository - `pick_copy` laying no box twice, a revert alone with its record put back - is `red::tests::e2e`'s.

use super::*;
use crate::run::bare::sha;

// A `revert` line of the change `e`'s letter, made by the commits of `by`'s letters, held at the cut or not.
fn line(e: &str, by: &str, held: bool) -> Retake {
    Retake {
        change: sha(e),
        commits: by.chars().map(|c| sha(&c.to_string())).collect(),
        held,
    }
}

fn desc(lines: Vec<Retake>, held: bool) -> Desc {
    Desc {
        id: "lane-2".to_owned(),
        d: sha("d"),
        lines,
        held,
    }
}

// The decider walked over `d`, every call ending clean but those `red` names, HEAD read as `h` repeated: the calls, and the end.
fn walk(d: &Desc, red: &[Do]) -> (Vec<Do>, Result<(), String>) {
    let (mut outs, mut calls) = (Vec::new(), Vec::new());
    loop {
        match next(d, &outs) {
            Action::Do(a) => {
                outs.push(match &a {
                    Do::Head => Outcome::Head(sha("h")),
                    a => Outcome::Done(!red.contains(a)),
                });
                calls.push(a);
            }
            Action::End(end) => return (calls, end),
        }
    }
}

fn copy(c: &str) -> Do {
    Do::Copy(sha(c))
}

// 464 T10: a cut that cannot be checked out is the batch's error, nothing else asked.
#[test]
fn a_cut_that_cannot_be_checked_out_is_an_error() {
    let (calls, end) = walk(&desc(vec![line("e", "r", true)], false), &[Do::Cut]);
    assert_eq!(calls, [Do::Cut]);
    assert!(end.unwrap_err().contains("could not be checked out"));
}

// Nothing to take again or hold out: the ref deleted; a line whose change the cut lacks is passed by.
#[test]
fn nothing_to_take_again_deletes_the_ref() {
    let (calls, end) = walk(&desc(vec![line("e", "r", false)], false), &[]);
    assert_eq!((calls, end), (vec![Do::Cut, Do::Delete], Ok(())));
}

// A line's commits picked in turn; the ref moved and the held changes held out again.
#[test]
fn a_line_s_commits_are_picked_and_the_ref_moved() {
    let (calls, end) = walk(&desc(vec![line("e", "rs", true)], false), &[]);
    let all = [
        Do::Cut,
        Do::Head,
        copy("r"),
        copy("s"),
        Do::Move,
        Do::HoldAgain,
    ];
    assert_eq!((calls, end), (all.to_vec(), Ok(())));
    // nothing taken again but the hold-outs': the ref moved all the same, and they held out again
    let (calls, _) = walk(&desc(Vec::new(), true), &[]);
    assert_eq!(calls, [Do::Cut, Do::Move, Do::HoldAgain]);
}

// THE CUT'S CANDIDATE TAKES AN EJECTION AGAIN BY REVERTING IT ALONE (the real-git test before 491 T18): a pick that stops puts the
// tree back where the line found it, the rest not picked, and reverts the change alone; a line with nothing to pick does too.
#[test]
fn a_pick_that_stops_reverts_the_change_alone() {
    let (calls, end) = walk(&desc(vec![line("e", "rs", true)], false), &[copy("r")]);
    let back = Do::Back(sha("h"));
    let all = [
        Do::Cut,
        Do::Head,
        copy("r"),
        back.clone(),
        Do::Revert(sha("e")),
        Do::Move,
        Do::HoldAgain,
    ];
    assert_eq!((calls, end), (all.to_vec(), Ok(())));
    let (calls, _) = walk(&desc(vec![line("e", "", true)], false), &[]);
    assert_eq!(calls[..4], [Do::Cut, Do::Head, back, Do::Revert(sha("e"))]);
}

// Neither the pick nor the change's revert applies - the ejected code would return: the tree cleaned and the batch's error; a ref
// that cannot be moved is its error too.
#[test]
fn a_revert_that_cannot_be_made_and_a_ref_that_cannot_be_moved_are_errors() {
    let red = [copy("r"), Do::Revert(sha("e"))];
    let (calls, end) = walk(&desc(vec![line("e", "r", true)], false), &red);
    assert_eq!(calls.last(), Some(&Do::Clean));
    assert!(end
        .unwrap_err()
        .contains("cannot be made again at its cut dddddddddd"));
    let (calls, end) = walk(&desc(vec![line("e", "r", true)], false), &[Do::Move]);
    assert_eq!(calls.last(), Some(&Do::Move));
    assert!(end
        .unwrap_err()
        .contains("refs/l7r/batch/lane-2 could not be moved"));
    // a stray answer to the HEAD's reading reads as none
    let mut outs = vec![Outcome::Done(true), Outcome::Done(true)];
    let d = desc(vec![line("e", "", true)], false);
    assert_eq!(next(&d, &outs), Action::Do(Do::Back(String::new())));
    outs.push(Outcome::Done(true));
    assert_eq!(next(&d, &outs), Action::Do(Do::Revert(sha("e"))));
}
