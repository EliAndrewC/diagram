// The rounds of a snapshot batch's run, on what its calls returned: no git and no `make`.

use karo_gate_reviews::reviews::tier_review::Class;

use super::*;
use crate::run::bare::{hand_ins, redden, sha, strings};

// The next call's or the end's name.
fn name(n: &Next) -> &'static str {
    match n {
        Action::Do(Do::Bring) => "bring",
        Action::Do(Do::Form) => "form",
        Action::Do(Do::Asked) => "asked",
        Action::Do(Do::Waits) => "waits",
        Action::Do(Do::HoldOut(_)) => "hold out",
        Action::Do(Do::RowsAgain) => "rows again",
        Action::Do(Do::Review) => "review",
        Action::Do(Do::Land(_)) => "land",
        Action::Do(Do::Refused(..)) => "refused",
        Action::Do(Do::Red(_)) => "red",
        Action::Do(Do::PushFailed(..)) => "push failed",
        Action::End(None) => "open",
        Action::End(Some(Fin::Said(None))) => "end",
        Action::End(Some(Fin::Said(Some(_)))) => "end said",
        Action::End(Some(Fin::Stuck(_))) => "end stuck",
        Action::End(Some(Fin::Unowned(_))) => "end unowned",
    }
}

// The run over the changes `of`, one a letter, nothing run yet.
fn rounds(of: &str) -> Rounds {
    Rounds::new(&hand_ins(of), 0, 0)
}

fn todo(r: &Rounds) -> Vec<String> {
    r.todo.iter().map(|h| h.commit.clone()).collect()
}

fn shas(of: &str) -> Vec<String> {
    of.chars().map(|c| sha(&c.to_string())).collect()
}

// A round taken as far as its attempt: main holds nothing, the candidate forms, and nothing is asked ejected or held.
fn to_attempt(r: &mut Rounds) {
    assert_eq!(name(&r.round()), "bring");
    assert_eq!(name(&r.took(Got::OnMain(BTreeSet::new()))), "form");
    assert_eq!(name(&r.took(Got::Formed(None))), "asked");
    assert_eq!(name(&r.took(Got::Asked(None))), "waits");
    let mut next = r.took(Got::Waits(None));
    if name(&next) == "rows again" {
        next = r.took(Got::RowsAgain(Again::Clear));
    }
    assert_eq!(name(&next), "review");
    assert_eq!(name(&r.took(Got::Review(Ask::Land(None)))), "land");
}

// What the call after an attempt that came to `a` is.
fn attempt(r: &mut Rounds, a: Attempt) -> Next {
    to_attempt(r);
    r.took(Got::Attempt(a))
}

fn hold(row: &str) -> Held {
    Held {
        rows: strings(&[row]),
        commands: strings(&["make land"]),
        changes: Vec::new(),
        attempt: "at".to_owned(),
    }
}

fn held(waiting: &[usize], row: &str) -> Attempt {
    let h = hold(row);
    Attempt::Held {
        waiting: waiting.to_vec(),
        rows: h.rows,
        commands: h.commands,
        attempt: h.attempt,
    }
}

fn red() -> Redden {
    redden(&[], &[])
}

fn gone(of: &str) -> Out {
    Out {
        gone: shas(of),
        ..Out::default()
    }
}

// The end over a run that never files a spent fix-up's findings.
fn end(r: &mut Rounds, n: Next) -> End {
    let Action::End(Some(fin)) = n else {
        panic!("{} is no end", name(&n))
    };
    r.end(fin, |_| Err("no findings to file".to_owned()))
        .unwrap()
}

// A green attempt lands every change of the batch in one run, and the batch ends with no line of its own.
#[test]
fn a_push_lands_every_change_and_ends_the_batch() {
    let mut r = rounds("ab");
    let n = attempt(&mut r, Attempt::Pushed);
    assert_eq!((name(&n), r.runs), ("end", 1));
    assert_eq!(r.landed, shas("ab"));
    assert_eq!(end(&mut r, n), End::Batch(None, None));
    // a batch with no change to do makes no call
    assert_eq!(name(&rounds("").round()), "end");
}

// The changes main took while the batch waited are landed with no gate, and the candidate is formed over the rest alone. One that
// cannot be formed ends the batch with its line.
#[test]
fn a_batch_one_of_whose_changes_reached_main_goes_on_with_the_rest() {
    let mut r = rounds("abc");
    assert_eq!(name(&r.took(Got::OnMain([sha("b")].into()))), "form");
    assert_eq!((todo(&r), r.landed.clone()), (shas("ac"), shas("b")));
    let n = r.took(Got::Formed(Some("unmerged".to_owned())));
    assert_eq!(name(&n), "end said");
    let said = End::Batch(Some("unmerged".to_owned()), None);
    assert_eq!(end(&mut r, n), said);
}

// Main holding every change ends the batch at once: no candidate is formed, so none is gated and nothing is ejected.
#[test]
fn a_batch_whose_every_change_reached_main_ends_at_once_with_no_candidate() {
    let mut r = rounds("ab");
    let n = r.took(Got::OnMain([sha("a"), sha("b")].into()));
    assert_eq!((name(&n), r.runs), ("end", 0));
    assert_eq!(r.landed, shas("ab"));
}

// A hold takes out the changes it names and those built on them, and the rest lands in the same batch, whose end says the hold once.
#[test]
fn a_hold_takes_out_its_change_and_those_built_on_it_and_the_rest_lands() {
    let mut r = rounds("abcd");
    let n = attempt(&mut r, held(&[1], "held by T09"));
    assert!(matches!(&n, Action::Do(Do::HoldOut(c)) if *c == shas("b")));
    assert_eq!(name(&r.took(Got::HeldOut(shas("c")))), "bring");
    assert_eq!(todo(&r), shas("ad"));
    let n = attempt(&mut r, Attempt::Pushed);
    assert_eq!((r.landed.clone(), r.runs), (shas("ad"), 2));
    let End::Batch(None, Some(h)) = end(&mut r, n) else {
        panic!("the hold is said beside what landed")
    };
    let out: Vec<String> = h.changes.into_iter().map(|h| h.commit).collect();
    assert_eq!(
        (out, h.rows, h.attempt),
        (shas("bc"), strings(&["held by T09"]), "at".to_owned())
    );
}

// A second hold in the same batch, met before its gate, holds its change out beside the first's. Where the two hold every change,
// the hold ends the batch.
#[test]
fn a_second_hold_folds_into_the_first_and_one_on_every_change_ends_the_batch() {
    let mut r = rounds("ab");
    attempt(&mut r, held(&[0], "one"));
    r.took(Got::HeldOut(Vec::new()));
    r.took(Got::OnMain(BTreeSet::new()));
    r.took(Got::Formed(None));
    r.took(Got::Asked(None));
    let n = r.took(Got::Waits(Some((vec![0], hold("two")))));
    assert!(matches!(&n, Action::Do(Do::HoldOut(c)) if *c == shas("b")));
    let n = r.took(Got::HeldOut(Vec::new()));
    let End::Hold(h) = end(&mut r, n) else {
        panic!("the hold ends the batch")
    };
    let out: Vec<String> = h.changes.into_iter().map(|h| h.commit).collect();
    assert_eq!((out, h.rows), (shas("ab"), strings(&["two"])));
}

// A lone red change ejected leaves nothing to do: the batch ends with nothing landed, no attempt more.
#[test]
fn a_lone_red_change_ejected_ends_the_batch_with_nothing_landed() {
    let mut r = rounds("a");
    assert_eq!(name(&attempt(&mut r, Attempt::Red(red()))), "red");
    let n = r.took(Got::Red(Red::Out(gone("a"))));
    assert_eq!((name(&n), r.runs), ("end", 1));
    assert!(r.landed.is_empty());
    assert_eq!(end(&mut r, n), End::Batch(None, None));
}

// A bisection's green prefix is landed and its red change leaves, and the rest runs on. Where its reading gives a line, that ends
// the batch.
#[test]
fn a_bisection_s_landed_prefix_and_ejected_change_leave_and_the_rest_runs() {
    let mut r = rounds("abc");
    attempt(&mut r, Attempt::Red(red()));
    let out = |end: Option<&str>| Out {
        landed: shas("a"),
        end: end.map(str::to_owned),
        ..gone("b")
    };
    assert_eq!(name(&r.took(Got::Red(Red::Out(out(None))))), "bring");
    assert_eq!((todo(&r), r.landed.clone()), (shas("c"), shas("a")));
    let n = r.took(Got::Red(Red::Out(out(Some("main is red")))));
    assert_eq!(name(&n), "end said");
}

// A red green on its re-run, a ledger row refused before the push and a gate waited out each run the same changes again.
#[test]
fn an_attempt_that_is_no_red_runs_the_same_changes_again() {
    let mut r = rounds("ab");
    attempt(&mut r, Attempt::Red(red()));
    assert_eq!(name(&r.took(Got::Red(Red::Again))), "bring");
    for again in [Attempt::Again, Attempt::Waited] {
        assert_eq!(name(&attempt(&mut r, again)), "bring");
    }
    assert_eq!(todo(&r), shas("ab"));
    assert_eq!(name(&attempt(&mut r, Attempt::Pushed)), "end");
    assert_eq!((r.landed.clone(), r.runs), (shas("ab"), 4));
}

// A red that waits for its fix-up, and a review still owed, leave the batch open. A red review is read as a red of the gate. A red
// that ends the batch ends it with its line.
#[test]
fn a_red_or_a_review_leaves_the_batch_open_or_ends_it_with_its_line() {
    let mut r = rounds("a");
    attempt(&mut r, Attempt::Red(red()));
    assert_eq!(name(&r.took(Got::Red(Red::Wait))), "open");
    let n = r.took(Got::Red(Red::Said("answered".to_owned())));
    assert_eq!(name(&n), "end said");
    assert_eq!(name(&r.took(Got::Review(Ask::Owed))), "open");
    let ask = Ask::Red(Box::new(Attempt::Red(red())));
    assert_eq!((name(&r.took(Got::Review(ask))), r.runs), ("red", 2));
}

// The first push that fails runs again and the second files its repair, whose line ends the batch. One an earlier runner saw fail
// counts.
#[test]
fn a_push_that_fails_twice_ends_the_batch_with_its_repair_s_line() {
    let failed = || Attempt::PushFailed {
        line: "rejected".to_owned(),
        attempt: "at".to_owned(),
    };
    let mut r = rounds("a");
    assert_eq!(name(&attempt(&mut r, failed())), "bring");
    let n = attempt(&mut r, failed());
    assert!(matches!(&n, Action::Do(Do::PushFailed(l, a)) if l == "rejected" && a == "at"));
    let n = r.took(Got::PushFiled("filed as r1".to_owned()));
    assert_eq!(name(&n), "end said");
    let mut resumed = Rounds::new(&hand_ins("a"), 1, 1);
    assert_eq!(name(&attempt(&mut resumed, failed())), "push failed");
}

// After a refusal its rows are asked again before the next attempt, until they name no change: each round's named changes leave,
// ejected or held out. An attempt that was not refused asks none.
#[test]
fn a_refusal_s_rows_are_asked_again_until_they_name_no_change() {
    let mut r = rounds("abcd");
    let named = vec![(0, strings(&["row"]))];
    let n = attempt(&mut r, Attempt::Refused(red(), named));
    assert_eq!(name(&n), "refused");
    assert_eq!(name(&r.took(Got::Refused(gone("a")))), "bring");
    assert_eq!(name(&r.took(Got::Waits(None))), "rows again");
    let n = r.took(Got::RowsAgain(Again::Ejected(gone("b"))));
    assert_eq!(name(&n), "bring");
    assert_eq!(name(&r.took(Got::Waits(None))), "rows again");
    let n = r.took(Got::RowsAgain(Again::Waits(vec![0], hold("row"))));
    assert!(matches!(&n, Action::Do(Do::HoldOut(c)) if *c == shas("c")));
    r.took(Got::HeldOut(Vec::new()));
    assert_eq!(name(&r.took(Got::Waits(None))), "rows again");
    assert_eq!(name(&r.took(Got::RowsAgain(Again::Clear))), "review");
    assert_eq!((todo(&r), r.runs), (shas("d"), 1));
    assert_eq!(name(&r.took(Got::Waits(None))), "review");
}

// A change asked ejected on a ruling leaves before the gate, no attempt spent on it, and the rest lands.
#[test]
fn a_change_asked_ejected_leaves_before_the_gate_and_the_rest_lands() {
    let mut r = rounds("ab");
    assert_eq!(name(&r.took(Got::Asked(Some(gone("b"))))), "bring");
    assert_eq!(r.runs, 0);
    let n = attempt(&mut r, Attempt::Pushed);
    assert_eq!((name(&n), r.landed.clone()), ("end", shas("a")));
}

// A row on files no change holds ends the batch: with its line, or quietly where an earlier end said it and nothing landed. What
// landed before it is still said.
#[test]
fn a_row_no_change_holds_ends_the_batch_with_its_line_or_quietly() {
    let ends = |line: Option<&str>, landed: &str| {
        let mut r = rounds("a");
        r.landed = shas(landed);
        let n = attempt(&mut r, Attempt::Unowned(line.map(str::to_owned)));
        assert_eq!(name(&n), "end unowned");
        end(&mut r, n)
    };
    let said = End::Batch(Some("a row".to_owned()), None);
    assert_eq!(ends(Some("a row"), ""), said);
    assert_eq!(ends(None, ""), End::Quiet);
    assert_eq!(ends(None, "b"), End::Batch(None, None));
}

// A spent fix-up's findings end the batch with the line their filing gives, whatever is held; a filing that fails is the end's error.
#[test]
fn a_spent_fix_up_s_findings_end_the_batch_with_the_line_of_their_repair() {
    let mut r = rounds("ab");
    attempt(&mut r, held(&[0], "row"));
    r.took(Got::HeldOut(Vec::new()));
    let found = vec![("f1".to_owned(), Class::Scope)];
    let n = r.took(Got::Review(Ask::Spent(found.clone())));
    assert_eq!(name(&n), "end stuck");
    let filed = |f: &Found| {
        assert_eq!(*f, found);
        Ok("filed as r2".to_owned())
    };
    let End::Batch(Some(line), Some(_)) = r.end(Fin::Stuck(found.clone()), filed).unwrap() else {
        panic!("its repair's line, and the hold said after")
    };
    assert_eq!(line, "filed as r2");
    let fails = |_: &Found| Err("no".to_owned());
    assert_eq!(r.end(Fin::Stuck(found), fails), Err("no".to_owned()));
}

// A hold-out with no hold waiting on it leaves the changes as they are.
#[test]
fn a_hold_out_nothing_waits_on_goes_on_with_every_change() {
    let mut r = rounds("ab");
    assert_eq!(name(&r.held_out(&shas("b"))), "bring");
    assert_eq!(todo(&r), shas("ab"));
}
