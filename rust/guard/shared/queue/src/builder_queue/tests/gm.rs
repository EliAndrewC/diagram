// A `waits=GM` holds its entry only while an open GM question names it: written for a condition nobody asked the GM about, it would hold
// the task with nothing to end it.

use super::*;

use l7r_records::gm_questions::{ask, close, Level, New};

// Asks `question` about feature 451, its id returned.
fn asked(clone: &Path, question: &str) -> String {
    let new = New {
        question,
        source: "s",
        level: Level::Normal,
        about: "F451",
        waits: "",
    };
    ask(&clone.join(".git"), &new, "2026-12-01T00:00:00Z").unwrap()
}

fn answered(clone: &Path, id: &str) {
    close(
        &clone.join(".git"),
        id,
        "answered",
        &[],
        "2026-12-02T00:00:00Z",
    )
    .unwrap();
}

fn board_of(clone: &Path) -> Board {
    let trees = l7r_base::builder_pool::read(&clone.join(".git"));
    board(
        clone,
        &clone.join(".git"),
        &clone.join("specs/451-x"),
        &trees,
    )
    .unwrap()
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_gm_wait_with_no_open_question_holds_nothing_and_is_flagged() {
    let (_d, clone) = world("gm-none", "T3 fix files=a waits=GM\n", POOL);
    let b = board_of(&clone);
    assert_eq!(b.states[0], State::Ready);
    let flag = flagged(&b, 0, &BTreeSet::new(), "  ");
    let want = "  FLAG: T3 waits=GM but no open GM question names it. Ask one (make gm-question ABOUT=<task> Q=<question> SOURCE=<source> LEVEL=,";
    assert!(flag.starts_with(want), "{flag}");
    // a lane condition is sent to its own word, never to `waits=session`, which only an edit ends
    assert!(
        flag.contains("a lane wait is ON=lane:lane-<n> or ON=lane:r<n>"),
        "{flag}"
    );
    // the idle verdict names it, flagged
    let Verdict::Idle(i) = idle(&clone, 3) else {
        panic!("idle")
    };
    assert_eq!(
        (i.tasks.as_str(), i.flag.contains("no open GM question")),
        ("451 T3", true)
    );
    // the command stays above it: a GM flag alone refuses no brief
    let f = &i.flag;
    assert!(
        f.starts_with("  make builder-brief T=T3 F=451 KIND=fix"),
        "{f}"
    );
    // a question naming T30, not T3, holds nothing; an open one of its own feature that names the task holds it, by its id
    asked(&clone, "may T30 go?");
    assert_eq!(board_of(&clone).states[0], State::Ready);
    let id = asked(&clone, "may T3 go now? (T3)");
    let b = board_of(&clone);
    assert_eq!(
        b.states[0],
        State::Waiting(format!("the GM (question {id})"))
    );
    assert_eq!(flagged(&b, 0, &BTreeSet::new(), "  "), "");
    assert_eq!(idle(&clone, 3), Verdict::Quiet);
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_gm_wait_by_id_holds_while_that_question_is_open() {
    let (_d, clone) = world("gm-id", "T3 fix files=a waits=GM:Q2\n", POOL);
    // no such question: released
    asked(&clone, "another?");
    assert_eq!(board_of(&clone).states[0], State::Ready);
    // held, whatever its text names, until it is answered
    let id = asked(&clone, "a third?");
    let waits = State::Waiting("the GM (question Q2)".to_owned());
    assert_eq!(board_of(&clone).states[0], waits);
    answered(&clone, &id);
    assert_eq!(board_of(&clone).states[0], State::Ready);
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn an_entry_with_no_gm_wait_is_asked_nothing() {
    let q = parse("T3 fix files=a waits=T1\n").unwrap();
    assert_eq!(
        crate::builder_queue::gm::asked(Path::new("/nonexistent"), "451", &q[0]),
        None
    );
}

// A wait on a question asked before the list stood (`GM:<feature>#<row>`), its feature closed and gone, is held by the copy that the move
// made of its row in a successor.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_gm_wait_on_a_moved_row_holds_by_its_copy_in_the_successor() {
    let (_d, clone) = world("gm-moved", "T3 fix files=a waits=GM:468#1\n", POOL);
    put(
        &clone.join("specs/470-z/gm-review.jsonl"),
        "{\"kind\": \"question\", \"status\": \"kept\", \"question\": \"may it go?\", \"moved_from\": {\"feature\": \"468-y\", \"row\": 1}}\n",
    );
    let waits = State::Waiting("the GM (question 468#1)".to_owned());
    assert_eq!(board_of(&clone).states[0], waits);
    answered(&clone, "468#1");
    assert_eq!(board_of(&clone).states[0], State::Ready);
}
