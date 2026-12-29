// A prefix's gate decided on each call's outcome as given: no git, no `make`. The gate run in a repository, a span's revert applied
// and `make done`'s red read, is `red::tests::e2e`'s; a lock's holder waited out is `gate_lock`'s own.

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

// At a prefix's gate a span's revert commit is picked; where it does not pick, the change is reverted; where neither can be done,
// the prefix is red with nothing run.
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

// A gate that the tree's lock or the disk floor refused is answered (for the lock, its holder waited out) and the prefix gated
// again from its spans; a red run is red, and a stray answer to a run reads red.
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
    assert_eq!(judged(&Ran::Drive("d".to_owned())), Judged::Drive("d"));
    assert_eq!(as_ran(&Judged::Drive("d")), Ran::Drive("d".to_owned()));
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
        afresh: false,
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

// The base's targets are the batch's red crates and suites afresh, `make done` after them only where a unit is left unanswered; any
// other prefix's is `make done` alone.
#[test]
fn the_base_is_asked_for_the_batch_s_red_afresh_and_a_prefix_for_its_gate() {
    use crate::run::bare::{bare, gap, phase, redden, reds};
    let b = bare("lane-gate-base");
    std::fs::create_dir_all(b.tree.join("lib/two")).unwrap();
    let events = [phase("test", "lib/two")];
    let of = |k: usize, text: &str| targets(k == 0, &b.tree, &redden(&reds(&events, text), &[]));
    let two = "rust-test CRATE=lib/two KARO_RUST_FRESH=1";
    let suites = "hooks-test HOOKS_OWN=HEAD HOOKS_NAMED=a-hooks.sh";
    assert_eq!(of(0, "HOOK TESTS FAILED: a-hooks.sh\n"), [two, suites]);
    assert_eq!(of(0, &gap("a.txt")), [two, DONE]);
    assert_eq!(of(1, ""), [DONE]);
    assert_eq!(targets(true, &b.tree, &redden(&[], &[])), [DONE]);
}

// Every target runs though one before it is red, and the first red's exit is kept; `make done` runs only after greens.
#[test]
fn each_fresh_run_is_made_and_the_gate_only_after_greens() {
    // each target ends by its name: `red` 2, `worse` 3, any other 0
    let ran = |all: &[&str]| {
        let mut ran = Vec::new();
        let code = made(&crate::run::bare::strings(all), |target| {
            ran.push(target.to_owned());
            Ok(match target {
                "red" => 2,
                "worse" => 3,
                _ => 0,
            })
        });
        (code, ran.join(" "))
    };
    let all = ["red", "worse", "green", DONE];
    assert_eq!(ran(&all), (Ok(2), "red worse green".to_owned()));
    assert_eq!(ran(&["green", DONE]), (Ok(0), "green done".to_owned()));
    // a target whose output has no file to go to ends the run
    let none = made(&[DONE.to_owned()], |_| Err("no file".to_owned()));
    assert_eq!(none, Err("no file".to_owned()));
}

// The base alone asked for a red of a feature whose first work is in the batch, so that main holds no spec directory of it: its run is
// made and filed under the name the candidate holds. A feature that neither holds is an error.
#[test]
fn a_base_with_no_directory_of_the_feature_is_asked_under_the_candidate_s_name() {
    use crate::run::described::world;
    let w = world("lane-gate-new-feature", &[], |_, cmd| {
        let mut env = cmd.get_envs();
        let named = env.find(|(k, _)| *k == "SPECIFY_FEATURE").unwrap().1;
        (0, named.unwrap().to_string_lossy().into_owned())
    });
    let h = w.change(
        "T01",
        &[(
            "specs/open/features/470-n/tasks/F470.T01.md",
            "---\nid: F470.T01\ntitle: one\ntype: Lane\n---\n",
        )],
    );
    git(&w.tree, &["checkout", "-q", "--detach", "origin/main"]);
    assert!(!w.tree.join("specs/open/features/470-n").exists());
    let red = crate::run::bare::redden(&[], &[]);
    let asked = |feature: &str| {
        let h = HandIn {
            feature: feature.to_owned(),
            ..h.clone()
        };
        let (at, none) = ((0, 1), (&[][..], &red));
        gate(&w.lane(), "lane-1", &w.tree, &[&h], &[], "main", at, none)
    };
    assert_eq!(asked("470"), Ok(true));
    let attempt = w.each("run", "attempt").pop().unwrap();
    let said = std::fs::read_to_string(attempt.as_str().unwrap()).unwrap();
    assert_eq!(said, "470-n");
    assert!(asked("471").is_err());
}
