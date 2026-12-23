// A prefix's gate decided on each call's outcome as given (491 T18, plan D1): no git, no `make`. The gate run in a repository - a
// span's revert applied, `make done`'s red read - is `red::tests::e2e`'s; a lock's holder waited out is `gate_lock`'s own.

use super::*;
use crate::run::gate_lock::GATE_REFUSED;

// One span of the change `e` and its revert `r`.
fn span(e: &str, r: &str) -> Span {
    (0, e.to_owned(), 1, r.to_owned())
}

fn ran(ran: Ran) -> Outcome {
    Outcome::Ran {
        ran,
        attempt: "/a/lane-1-1.log".to_owned(),
    }
}

// The decider walked over `inside`, `answer` giving each call's outcome (a run's by its count so far): the calls, and the end.
fn walk(inside: &[Span], answer: impl Fn(&Do, usize) -> Outcome) -> (Vec<Do>, bool) {
    let (mut outs, mut calls, mut runs) = (Vec::new(), Vec::new(), 0);
    loop {
        match next(inside, &outs) {
            Action::Do(a) => {
                outs.push(answer(&a, runs));
                runs += usize::from(matches!(a, Do::Run(_)));
                calls.push(a);
            }
            Action::End(end) => return (calls, end),
        }
    }
}

fn pick(r: &str) -> Do {
    Do::Pick(r.to_owned())
}

// A SPAN'S REVERT AT A PREFIX'S GATE FALLS BACK TO THE CHANGE'S AND ELSE READS RED (the real-git test before 491 T18): its revert commit
// picked; where it does not pick, the change reverted; neither, red with nothing run.
#[test]
fn a_span_s_revert_falls_back_to_the_change_s_and_else_reads_red() {
    let green = |a: &Do, _: usize| match a {
        Do::Run(_) => ran(Ran::Green(true)),
        _ => Outcome::Done(true),
    };
    let (calls, end) = walk(&[span("e", "r1")], green);
    assert_eq!(
        (calls, end),
        (vec![pick("r1"), Do::Run(vec!["r1".to_owned()])], true)
    );
    let no_pick = |a: &Do, n| match a {
        Do::Pick(_) => Outcome::Done(false),
        a => green(a, n),
    };
    let (calls, end) = walk(&[span("e", "r1")], no_pick);
    let reverted = [
        pick("r1"),
        Do::Revert("e".to_owned()),
        Do::Run(vec!["r1".to_owned()]),
    ];
    assert_eq!((calls, end), (reverted.to_vec(), true));
    let (calls, end) = walk(&[span("e", "r2"), span("f", "r3")], |_, _| {
        Outcome::Done(false)
    });
    assert_eq!(
        (calls, end),
        (vec![pick("r2"), Do::Revert("e".to_owned())], false)
    );
}

// 464 T88: a gate the tree's lock refused is answered (its holder waited out) and the prefix gated again from its spans; 477 T755's
// disk floor alike; a red run is red, and a stray answer to a run reads red.
#[test]
fn a_refused_run_is_answered_and_gated_again() {
    let refused = |a: &Do, runs: usize| match a {
        Do::Run(_) if runs == 0 => ran(Ran::Lock(GATE_REFUSED.to_owned())),
        Do::Run(_) => ran(Ran::Green(true)),
        _ => Outcome::Done(true),
    };
    let (calls, end) = walk(&[span("e", "r1")], refused);
    let stop = Do::Stop {
        ran: Ran::Lock(GATE_REFUSED.to_owned()),
        attempt: "/a/lane-1-1.log".to_owned(),
    };
    let run = Do::Run(vec!["r1".to_owned()]);
    let again = [pick("r1"), run.clone(), stop, pick("r1"), run];
    assert_eq!((calls, end), (again.to_vec(), true));
    let floor = |a: &Do, runs: usize| match a {
        Do::Run(_) if runs == 0 => ran(Ran::Floor("REFUSED: floor".to_owned())),
        _ => ran(Ran::Green(false)),
    };
    let (calls, end) = walk(&[], floor);
    assert_eq!((calls.len(), end), (3, false));
    let (calls, end) = walk(&[], |_, _| Outcome::Done(true));
    assert_eq!((calls, end), (vec![Do::Run(Vec::new())], false));
}

// What a run came to, read back as the bisection's judgment to answer it.
#[test]
fn a_run_is_read_back_as_its_judgment() {
    assert_eq!(judged(&Ran::Green(true)), Judged::Green(true));
    assert_eq!(judged(&Ran::Lock("l".to_owned())), Judged::Lock("l"));
    assert_eq!(judged(&Ran::Floor("f".to_owned())), Judged::Floor("f"));
}

// The actor's answer to a run that judged after all leaves the runner be and starts the prefix's clock again: a lane with no
// repository, nothing of git or `make` asked.
#[test]
fn an_answer_to_a_judged_run_starts_the_clock_again() {
    let b = crate::run::bare::bare("lane-gate-answer");
    let l = b.lane();
    let p = Prefix {
        id: crate::run::bare::ID,
        tree: &b.tree,
        todo: &[],
        prefix: "p",
        k: 1,
        n: 1,
        fixed: &[],
        red: &crate::run::bare::redden(&[], &[]),
    };
    let mut began = 0.0;
    let stop = Do::Stop {
        ran: Ran::Green(false),
        attempt: "at".to_owned(),
    };
    assert_eq!(act(&l, &p, &mut began, stop), Ok(Outcome::Done(true)));
    assert!((began - 1000.0).abs() < f64::EPSILON);
    assert!(b.lines().is_empty());
}

// A gate the tree's lock or the disk floor refused is read as refused, with its line, never as green or red.
#[test]
fn a_gate_refused_before_it_judged_keeps_its_line() {
    assert_eq!(as_ran(&Judged::Green(true)), Ran::Green(true));
    assert_eq!(as_ran(&Judged::Lock("held")), Ran::Lock("held".to_owned()));
    assert_eq!(as_ran(&Judged::Floor("low")), Ran::Floor("low".to_owned()));
}
