// The arms of the decisions that the first cases left unreached, each by what it would let through (491 T79).

use super::super::{corpus, prune, record, second_review, Message, Row};
use super::{put, run};
use l7r_base::tempdir::TempDir;

// Asserts GUARD_MESSAGE_TERSE.review_owed.
// Catches a shorter rendering put over a longer one, a blank line of the record read as a row, a verdict of too many words taken, and
// another guard's old wording shown as the text a message replaced.
#[test]
fn a_shorter_rendering_a_blank_row_and_a_long_verdict_change_nothing() {
    let _none = l7r_base::testkit::git::elsewhere();
    let d = TempDir::new("messages-arms");
    let (c, rec) = (d.join("c"), d.join("guard-messages.tsv"));
    let (cs, rs) = (
        c.to_string_lossy().into_owned(),
        rec.to_string_lossy().into_owned(),
    );
    let said = |g: &'static str, t: &str| (g, "refuse", t.to_owned());
    put(
        &c,
        "a.jsonl",
        &[
            said("g-hooks", "BLOCKED: /tmp/tmp.Ab3/a-long-name.log is old"),
            said("g-hooks", "BLOCKED: /tmp/x is old"),
        ],
    );
    let got = corpus(&c);
    assert_eq!(got.len(), 1);
    assert!(got.values().all(|m| m.text.contains("a-long-name.log")));

    put(
        &c,
        "a.jsonl",
        &[said("g-hooks", "g's old"), said("h-hooks", "h's old")],
    );
    assert_eq!(run(&["baseline", &cs, &rs, "before"]).code, 0);
    let text = std::fs::read_to_string(&rec).unwrap();
    std::fs::write(&rec, format!("{text}\n\n")).unwrap();
    assert_eq!(record(&rec).len(), 2);

    put(&c, "a.jsonl", &[said("g-hooks", "g's new")]);
    let bundle = d.join("b.md");
    let owed = run(&["owed", &cs, &rs, &bundle.to_string_lossy()]);
    assert!(owed.stdout.contains("message-check:"), "{}", owed.stdout);
    let text = std::fs::read_to_string(&bundle).unwrap();
    assert!(
        text.contains("- g's old") && !text.contains("h's old"),
        "{text}"
    );
    let long = run(&["verdict", &cs, &rs, "k", "PASS", "me", "why", "more"]);
    assert_eq!(long.code, 64);
}

// Asserts GUARD_MESSAGE_TERSE.review_owed.
// Catches a second review taken for a failure still rendered or another guard's.
#[test]
fn a_second_review_names_a_failure_of_its_own_guard_no_longer_rendered() {
    let row = |guard: &str| Row {
        verdict: "FAIL".to_owned(),
        chars: 3,
        guard: guard.to_owned(),
        kind: "refuse".to_owned(),
        by: "agent-1".to_owned(),
        over: String::new(),
        head: "old".to_owned(),
    };
    let message = || Message {
        guard: "g-hooks".to_owned(),
        kind: "refuse".to_owned(),
        chars: 3,
        text: "new".to_owned(),
    };
    let asked = |guard: &str, rendered: &str| {
        let found = [(rendered.to_owned(), message())].into();
        let rows = [("k1".to_owned(), row(guard))].into();
        second_review(&found, &rows, &message(), "k1")
    };
    assert_eq!(asked("g-hooks", "k2").as_deref(), Some("agent-1"));
    assert_eq!(asked("h-hooks", "k2"), None);
    assert_eq!(asked("g-hooks", "k1"), None);
}

// Asserts GUARD_MESSAGE_TERSE.review_owed.
// Catches a prune held by a review that a guard outside its scope owes.
#[test]
fn a_prune_is_not_held_by_a_guard_outside_its_scope() {
    let d = TempDir::new("messages-prune-scope");
    let path = d.join("guard-messages.tsv");
    let owing = Message {
        guard: "h-hooks".to_owned(),
        kind: "refuse".to_owned(),
        chars: 3,
        text: "new".to_owned(),
    };
    let found = [("k2".to_owned(), owing)].into();
    let pruned = |guard: &str| {
        let guards = [guard.to_owned()].into();
        prune(&found, &[].into(), [].into(), &path, &guards).code
    };
    assert_eq!((pruned("g-hooks"), pruned("h-hooks")), (0, 1));
}
