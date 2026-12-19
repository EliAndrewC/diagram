// 468 T90: a `waits=GM` holds its entry only while an open GM question names it. Found 2026-12-03: 468 T87 sat held ~4 h
// (2026-12-02T22:18Z to 12-03T02:10Z) on a `waits=GM` the coordinator wrote for a lane condition, no question open.

use super::*;

const ASKED: &str =
    "{\"kind\": \"question\", \"status\": \"owed\", \"question\": \"may T3 go now? (T3)\"}\n";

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
fn a_gm_wait_names_its_question_by_id_or_by_none() {
    let q = parse("T3 fix files=a waits=GM:468#2,T1\nT4 fix files=b waits=GM\n").unwrap();
    assert_eq!(q[0].text(), "T3 fix crates=- files=a waits=T1,GM:468#2");
    assert!(q[0].gm && q[1].gm);
    assert_eq!(q[1].text(), "T4 fix crates=- files=b waits=GM");
    for bad in ["GM:468", "GM:#2", "GM:x#2", "GM:468#"] {
        let why = parse(&format!("T3 fix files=a waits={bad}\n")).unwrap_err();
        assert!(why.contains("is no field of an entry"), "{bad}: {why}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_gm_wait_with_no_open_question_holds_nothing_and_is_flagged() {
    let (_d, clone) = world("gm-none", "T3 fix files=a waits=GM\n", POOL);
    let b = board_of(&clone);
    assert_eq!(b.states[0], State::Ready);
    let flag = flagged(&b, 0, &BTreeSet::new(), "  ");
    let want = "  FLAG: T3 waits=GM but no open GM question names it. Ask one (make gm-question F=<feature> Q=<question> SOURCE=<source>,";
    assert!(flag.starts_with(want), "{flag}");
    // 468 T102: a lane condition is sent to its own word, never to `waits=session` only an edit ends
    assert!(
        flag.contains("a lane wait is waits=lane:lane-<n> or waits=lane:r<n>"),
        "{flag}"
    );
    // the Stop guard's block names it, flagged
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
    // an open question of its own feature that names the task holds it, named by its row
    put(
        &clone.join("specs/451-x/gm-review.jsonl"),
        &format!("{{\"kind\": \"question\", \"status\": \"cut\", \"question\": \"T3?\"}}\n{ASKED}"),
    );
    let b = board_of(&clone);
    assert_eq!(
        b.states[0],
        State::Waiting("the GM (question 451#1)".to_owned())
    );
    assert_eq!(flagged(&b, 0, &BTreeSet::new(), "  "), "");
    assert_eq!(idle(&clone, 3), Verdict::Quiet);
    // a question naming T30, not T3, holds nothing
    put(
        &clone.join("specs/451-x/gm-review.jsonl"),
        &ASKED.replace("T3", "T30"),
    );
    assert_eq!(board_of(&clone).states[0], State::Ready);
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_gm_wait_by_id_holds_while_that_row_is_an_open_question() {
    let (_d, clone) = world("gm-id", "T3 fix files=a waits=GM:468#1\n", POOL);
    let rows = "{\"kind\": \"question\", \"status\": \"kept\", \"question\": \"another?\"}\n";
    // no such row: released
    put(&clone.join("specs/468-y/gm-review.jsonl"), rows);
    assert_eq!(board_of(&clone).states[0], State::Ready);
    // row 1 (an unparsed line is no row, as make gm-review counts) is kept: held, whatever its text names
    put(
        &clone.join("specs/468-y/gm-review.jsonl"),
        &format!("not json\n{ASKED}{rows}"),
    );
    assert_eq!(
        board_of(&clone).states[0],
        State::Waiting("the GM (question 468#1)".to_owned())
    );
    // answered (no longer owed or kept): released
    put(
        &clone.join("specs/468-y/gm-review.jsonl"),
        &format!("{ASKED}{}", rows.replace("kept", "answered")),
    );
    assert_eq!(board_of(&clone).states[0], State::Ready);
    // 477 T507: reviewed by the GM (`make gm-reviewed`: a date, its status left kept): released
    let reviewed = rows.replace("\"kept\",", "\"kept\", \"reviewed\": \"2026-12-13\",");
    put(
        &clone.join("specs/468-y/gm-review.jsonl"),
        &format!("{ASKED}{reviewed}"),
    );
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

// 489 T27 (plan D10 (b), D7): a wait on a closed feature's question (`GM:<old>#<row>`, its directory gone) is held by the copy the
// move made of that row in a successor (`moved_from` naming the old feature and row), named by the copy's own row.
// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_gm_wait_on_a_moved_row_holds_by_its_copy_in_the_successor() {
    let (_d, clone) = world("gm-moved", "T3 fix files=a waits=GM:468#1\n", POOL);
    let copy = ASKED.replace(
        "}\n",
        ", \"moved_from\": {\"feature\": \"468-y\", \"tasks\": [\"468 T9\"], \"row\": 1}}\n",
    );
    put(
        &clone.join("specs/470-z/gm-review.jsonl"),
        &format!("{ASKED}{copy}"),
    );
    assert_eq!(
        board_of(&clone).states[0],
        State::Waiting("the GM (question 470#1)".to_owned())
    );
    // the copy answered: released
    put(
        &clone.join("specs/470-z/gm-review.jsonl"),
        &copy.replace("owed", "answered"),
    );
    assert_eq!(board_of(&clone).states[0], State::Ready);
}
