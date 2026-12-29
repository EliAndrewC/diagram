// Each form a reason takes, as `make builder-next` printed it on 2026-12-24, and what it waits for.

use super::{awaits, Awaits};

#[test]
fn a_reason_names_the_tasks_it_waits_for() {
    let of = |why: &str| awaits("498", why);
    let named = |t: &[&str]| t.iter().map(|x| (*x).to_owned()).collect::<Vec<String>>();
    let tasks = |t: &[&str]| Awaits::Tasks(named(t));
    let landing = |t: &[&str]| Awaits::Landing(named(t));
    assert_eq!(
        of("overlaps 491 T61's held tree at rust/gate/crates/plan, a path its line names"),
        tasks(&["491 T61"])
    );
    assert_eq!(
        of("overlaps 491 T61,T62's held tree at rust/gate"),
        tasks(&["491 T61"])
    );
    assert_eq!(of("it waits on T10, T23"), landing(&["498 T10", "498 T23"]));
    assert_eq!(of("it waits on 451:T3"), landing(&["451 T3"]));
    // a feature by its whole name, another feature's task in a repair's tree, and what says more of the task
    for (why, want) in [
        ("overlaps 497-x T05,T06's held tree at rust/gate", "497 T05"),
        ("overlaps 498 461:T82's held tree at rust/gate", "461 T82"),
        (
            "it waits on 497:T05 (ticked on staging, not yet promoted to develop)",
            "497 T05",
        ),
        // a task that is a file of its own, by its whole id or a standalone one's
        ("it waits on F444.T42", "444 T42"),
        ("it waits on S1716", "standalone S1716"),
        (
            "overlaps standalone S1572's held tree at rust/gate",
            "standalone S1572",
        ),
    ] {
        let line = why.starts_with("it waits");
        let want = if line {
            landing(&[want])
        } else {
            tasks(&[want])
        };
        assert_eq!(of(why), want, "{why}");
    }
}

#[test]
fn a_reason_that_is_its_own_explanation_is_told_from_one_somebody_must_lift() {
    for own in [
        "in flight (/diagram/.worktrees/b9)",
        "handed in, its hand-in waiting on the lane",
        "handed in: its hand-in de0f03fcbc is on staging",
        "it waits on the time its line gives, 2026-12-25T20:30:00Z",
        "held for the process reviewer in docs/process/reviewer-notes/n.md (the note's line holds it; edit it there to lift)",
        "a ruling holds it by name",
        "the project holds it: the stage fields is parked",
        "its run-list builder stopped before building (S1 has not landed): held off not before 2026-12-27T05:00:00Z",
    ] {
        assert_eq!(awaits("519", own), Awaits::Itself, "{own}");
    }
    for other in [
        "held for the GM's go, make pool-hold (two days after)",
        "it waits on the GM's answer",
        "it waits on main r697",
        "its run-list builder stopped before building (red): held off until r697 lands",
        super::super::run::UNSAID,
    ] {
        assert_eq!(awaits("519", other), Awaits::Other, "{other}");
    }
}

#[test]
fn a_task_held_off_until_another_lands_waits_on_it() {
    let why =
        "its run-list builder stopped before building (too early): held off until F505.T03 lands";
    assert_eq!(
        awaits("519", why),
        Awaits::Landing(vec!["505 T03".to_owned()])
    );
    let several = "its run-list builder stopped with it built (waits): held off until 505 T03, standalone S9 land";
    let both = vec!["505 T03".to_owned(), "standalone S9".to_owned()];
    assert_eq!(awaits("519", several), Awaits::Landing(both));
    let repair =
        "its run-list builder stopped with it built (waits): held off until 505 T03, r7 land";
    assert_eq!(awaits("519", repair), Awaits::Other);
}
