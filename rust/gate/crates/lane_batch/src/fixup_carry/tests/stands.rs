// 468 T265: a fix-up carry onto `staging` lays no second copy of a hunk `staging` already holds at that place. Lane-224's r273
// (e9df6482fe) appended a test to `repairs/tests/runner.rs` after its last `}`; `staging` had taken the same test from main, laid
// before that `}` with another test and a `drop(lock);`, so git's merge saw two insertions one line apart and laid both - 7ed9cb4470
// held the test twice (E0428), ejecting check-1352 and costing repair r275. Which hunks are held is `stands::unheld`'s, tested beside
// it; the narrowing's git is `stands`' kept test. Here (491 T17) the carry's decider on the narrowing's outcome: the narrowed delta
// merged, and the paths left out named in the commit.

use super::super::onto::{next, Call, Carry, Outcome, Step};

const FILE: &str = "rust/runner.rs";

// A carry of the fix-up `fix`, its message `m\n`.
fn carry() -> Carry<'static> {
    Carry {
        delta: "fix",
        hunks: false,
        message: "m\n".to_owned(),
    }
}

// Lane-224's shape: the delta narrowed against `staging`'s tip is what is merged onto it - never the fix-up's whole delta, whose test
// `staging` holds at that place.
#[test]
fn a_hunk_staging_holds_at_that_place_is_carried_once() {
    let c = carry();
    let tip = vec![Outcome::Tip(Ok(Some("t".to_owned())))];
    assert_eq!(
        next(&c, &tip),
        Step::Do(Call::Narrow {
            tip: "t".to_owned()
        })
    );
    let mut done = tip;
    done.push(Outcome::Narrowed("narrowed".to_owned(), Vec::new()));
    let merge = Call::Merge {
        tip: "t".to_owned(),
        delta: "narrowed".to_owned(),
    };
    assert_eq!(next(&c, &done), Step::Do(merge));
    done.push(Outcome::Merged(Some(0), "tree\n".to_owned()));
    let commit = Call::Commit {
        tree: "tree".to_owned(),
        tip: "t".to_owned(),
        message: "m\n".to_owned(),
    };
    assert_eq!(next(&c, &done), Step::Do(commit));
}

// 468 T270: a whole test `staging` laid far from where the fix-up puts it is left out by the narrowing; the carry's commit names its
// file.
#[test]
fn a_whole_item_staging_holds_far_from_that_place_is_carried_once() {
    let c = carry();
    let done = [
        Outcome::Tip(Ok(Some("t".to_owned()))),
        Outcome::Narrowed(
            "narrowed".to_owned(),
            vec![FILE.to_owned(), "other.rs".to_owned()],
        ),
        Outcome::Merged(Some(0), "tree\n".to_owned()),
    ];
    let message = format!("m\nLeft out, staging already holding them at their place or as whole items (468 T265, T270): hunks of {FILE}, other.rs.\n");
    let commit = Call::Commit {
        tree: "tree".to_owned(),
        tip: "t".to_owned(),
        message,
    };
    assert_eq!(next(&c, &done), Step::Do(commit));
}
