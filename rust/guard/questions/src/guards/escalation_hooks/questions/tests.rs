// The GM's questions at his prompt and at the Stop: the whole list on his return, the day's otherwise, the ones he may have answered, and the
// final message that puts them to him.

use serde_json::json;
use std::path::{Path, PathBuf};

use super::{may_answer, note, stop, RETURN};
use l7r_base::iso::epoch;
use l7r_base::session::Session;
use l7r_base::tempdir::TempDir;
use l7r_hooks::protocol::{Answer, Event};
use l7r_records::gm_questions::{ask, close, keep, open, read, Level, New};

// 10 AM on the GM's clock.
const NOW: &str = "2026-12-20T15:00:00Z";
const HOUR: f64 = 3600.0;
const HIS: (bool, bool) = (true, false);

fn world(name: &str) -> (TempDir, PathBuf, PathBuf) {
    let d = TempDir::new(name);
    let root = d.path().canonicalize().unwrap();
    let common = root.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    (d, root, common)
}

// A question about `about`, asked and kept two days before NOW.
fn asked(common: &Path, question: &str, level: Level, about: &str) -> String {
    let new = New {
        question,
        source: "s",
        level,
        about,
        waits: "",
    };
    let then = "2026-12-18T15:00:00Z";
    let id = ask(common, &new, then).unwrap();
    keep(common, &id, "his", None, then).unwrap();
    id
}

fn end(root: &Path, said: &str, at: f64) -> String {
    let event = Event {
        name: "Stop".to_owned(),
        input: json!({"session_id": "t", "last_assistant_message": said}),
    };
    let got = stop(&event, &Session::from_input(&event.input), root, at);
    got.into_iter()
        .map(|a| match a {
            Answer::Refuse(t) => t,
            _ => String::new(),
        })
        .collect()
}

// Asserts GM_REVIEW_AFTER_LANDING.whole_list_on_return.
#[test]
fn his_return_is_handed_the_whole_list_and_the_day_s_first_answer_the_rest() {
    let (_d, root, common) = world("gmq-back");
    let t = epoch(NOW);
    assert_eq!(note(&root, "hello", HIS, t), None);
    asked(&common, "which wall is his?", Level::Normal, "walls");
    asked(&common, "told: the gate is wider", Level::Know, "");
    asked(&common, "stop the costly run?", Level::Urgent, "");
    // the day's first answer to him
    let first = note(&root, "do the next task", HIS, t + 60.0).unwrap();
    let ok = first.starts_with("QUESTIONS WAIT ON THE GM: put those still open to him");
    assert!(ok, "{first}");
    assert!(first.find("Q3 (urgent)").unwrap() < first.find("Q1 (normal)").unwrap());
    let all = "Q3: shall I stop the costly run?\nQ1: which wall is his to choose?\nQ2: told, the gate is wider now";
    assert_eq!(end(&root, all, t + 120.0), "");
    assert_eq!(read(&common)[0].times, 1);
    // later that day only the urgent one is due again
    let later = note(&root, "and the next", HIS, t + 180.0).unwrap();
    let ok = later.contains("Q3 (urgent)") && !later.contains("Q1");
    assert!(ok, "{later}");
    // his return, by his words or by hours away, brings the whole list, whatever was said that day
    for (prompt, at) in [("Hey, how\u{2019}s it going?", 0.1), ("next", 3.2)] {
        let back = note(&root, prompt, HIS, t + at * HOUR).unwrap();
        assert!(back.starts_with("THE GM IS BACK"), "{back}");
        let ok = ["Q1", "Q2", "Q3"].iter().all(|q| back.contains(q));
        assert!(ok, "{back}");
    }
    let refused = end(&root, "It went well.", t + 3.3 * HOUR);
    assert!(refused.contains("Q1 (normal): which wall") && refused.contains("Q2 (know)"));
}

// Asserts GM_REVIEW_AFTER_LANDING.whole_list_on_return.
#[test]
fn the_words_of_a_return_are_known_from_other_words() {
    for back in [
        "I'm back",
        "ok I am back now",
        "how is everything going",
        "what's up",
        "what did I miss?",
        "Where do things stand?",
        "how are things",
        "catch me up",
    ] {
        assert!(RETURN.is_match(back), "{back}");
    }
    for other in ["put it back", "what is the wall for", "go on with it"] {
        assert!(!RETURN.is_match(other), "{other}");
    }
}

// Asserts GM_REVIEW_AFTER_LANDING.said_until_answered.
#[test]
fn a_due_question_unsaid_is_refused_once_a_message_and_said_again_the_next_day() {
    let (_d, root, common) = world("gmq-stop");
    let t = epoch(NOW);
    // no list, and no message of his known: nothing is asked
    assert_eq!(end(&root, "done", t), "");
    asked(&common, "which wall is his?", Level::Normal, "");
    assert_eq!(end(&root, "done", t), "");
    let _ = note(&root, "go", HIS, t);
    let refused = end(&root, "All done.", t + 60.0);
    let ok = refused.starts_with("QUESTIONS WAIT ON THE GM and your final message");
    assert!(ok, "{refused}");
    assert_eq!(end(&root, "All done.", t + 61.0), "");
    // a bare id puts nothing to him
    assert!(end(&root, "Still open: Q1.", t + 62.0).contains("Q1 (normal)"));
    assert_eq!(end(&root, "Q1: which wall is his to choose?", t + 63.0), "");
    assert_eq!(end(&root, "More done.", t + 64.0), "");
    // the next day, in an answer to him and in no turn he did not open
    let next = t + 24.0 * HOUR;
    let _ = note(&root, "go", HIS, next);
    assert_eq!(
        note(&root, "<task-notification>", (false, false), next),
        None
    );
    assert!(end(&root, "More.", next + 1.0).contains("Q1"));
    assert_eq!(note(&root, "", (false, true), next), None);
    assert_eq!(end(&root, "Even more.", next + 2.0), "");
}

// Asserts GM_REVIEW_AFTER_LANDING.answer_closes.
#[test]
fn a_question_his_message_may_answer_is_closed_or_put_to_him_again() {
    let (_d, root, common) = world("gmq-answer");
    let t = epoch(NOW);
    let id = asked(&common, "which wall is his?", Level::Normal, "F449.T12");
    let said = note(&root, "On T12: the west one.", HIS, t).unwrap();
    let ok = said.contains("HIS MESSAGE MAY ANSWER Q1. Close each");
    assert!(ok, "{said}");
    // said that day already, so not due, and still asked about
    assert_eq!(end(&root, "Q1: which wall is his to choose?", t + 1.0), "");
    assert!(end(&root, "The west one it is.", t + 2.0)
        .starts_with("HIS MESSAGE MAY ANSWER Q1. Close each"));
    close(&common, &id, "answered", &[], NOW).unwrap();
    assert_eq!(end(&root, "Built.", t + 3.0), "");
    assert!(open(&root).is_empty());
    asked(&common, "how tall?", Level::Normal, "the granary doors");
    let q = open(&root).remove(0);
    assert!(may_answer(&q, "make the doors of the granary taller") && may_answer(&q, "q2: tall"));
    assert!(!may_answer(&q, "the doors") && !may_answer(&q, "T1"));
}
