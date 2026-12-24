// The lapse reader over a transcript in small, the model's answers given by the test: which messages are read, what is held, once.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use serde_json::{json, Value};

use super::{asked_by_gm, judged, marker, object, shown, unmended, FIRST, SECOND};
use l7r_base::tempdir::TempDir;
use l7r_base::testkit;

const SLOW: &str = "That was too slow on my part.";

fn typed(words: &str) -> Value {
    json!({"type": "user", "origin": {"kind": "human"}, "message": {"content": words}})
}

fn ended(words: &str) -> Value {
    json!({"type": "assistant", "message": {"stop_reason": "end_turn", "content": [{"type": "text", "text": words}]}})
}

fn notice() -> Value {
    json!({"type": "user", "origin": {"kind": "task-notification"}, "message": {"content": "<task-notification>"}})
}

// A clone holding the transcript `records`.
fn world(records: &[Value]) -> TempDir {
    l7r_base::log::quiet();
    let d = TempDir::new("guard-lapse");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let lines: Vec<String> = records.iter().map(Value::to_string).collect();
    std::fs::write(d.join("tr.jsonl"), lines.join("\n") + "\n").unwrap();
    d
}

fn stop(d: &Path, said: &str) -> Value {
    json!({"session_id": "s1", "cwd": d, "transcript_path": d.join("tr.jsonl"), "last_assistant_message": said})
}

fn first(sentence: &str, answer: &str) -> String {
    json!({"problems": [{"sentence": "a", "answer": "a fix"}, {"sentence": sentence, "answer": answer}]}).to_string()
}

fn second(verdict: &str, whose: &str) -> String {
    json!({"fault": "slow", "whose": whose, "dealt": "none", "verdict": verdict}).to_string()
}

// Has the `claude` this thread stands in for give `answers` in turn; the arguments of each call.
fn model(answers: Vec<String>) -> Rc<RefCell<Vec<Vec<String>>>> {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let (seen, left) = (calls.clone(), RefCell::new(answers.into_iter()));
    testkit::program("claude", move |_, args| {
        seen.borrow_mut()
            .push(args.iter().map(|a| (*a).to_owned()).collect());
        left.borrow_mut().next().map_or_else(
            || testkit::says(1, ""),
            |a| testkit::says(0, &json!({ "result": a }).to_string()),
        )
    });
    calls
}

// Whether the tests' guard log names `words`.
fn logged(words: &str) -> bool {
    let files = std::fs::read_dir(l7r_base::log::dir()).unwrap();
    files
        .filter_map(|f| std::fs::read_to_string(f.unwrap().path()).ok())
        .any(|t| t.contains(words))
}

// Catches a hold that does not name the sentence, one said twice for a message, and a read not given the GM's words.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn an_admitted_lapse_with_no_fix_is_held_once() {
    let words = format!("It waited. {SLOW}");
    let d = world(&[typed("why was it empty?"), ended(&words)]);
    let hold = second("HOLD", "session");
    let calls = model(vec![first(SLOW, "None."), hold.clone(), hold]);
    let input = stop(&d, &format!("{words}\n\nOWED_OK: a rerun runs"));
    let said = unmended(&input).unwrap();
    assert!(said.starts_with("LAPSE, NO FIX NAMED"), "{said}");
    assert!(said.contains(&format!("\n  {SLOW}\n")), "{said}");
    assert_eq!(unmended(&input), None);
    let calls = calls.borrow();
    assert_eq!(calls.len(), 3);
    let given = format!("THE GM WROTE:\nwhy was it empty?\n\nTHE MESSAGE:\n{words}");
    assert_eq!(calls[0][1], given);
    assert_eq!(calls[2][1], format!("{given}\n\nTHE SENTENCE:\n{SLOW}"));
    assert_eq!(calls[0].last().unwrap(), FIRST);
    assert_eq!(calls[1].last().unwrap(), SECOND);
    assert!(logged("lapse-unmended"));
}

// Catches a hold where the readings do not all agree, on a tool's fault, or on a problem that is answered.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn a_hold_needs_every_reading_to_agree() {
    let hold = || second("HOLD", "session");
    let none = || first(SLOW, "none");
    let ask = |answers: Vec<String>| {
        let left = RefCell::new(answers.into_iter());
        judged("q", "m", &|_, _| object(&left.borrow_mut().next()?))
    };
    assert_eq!(ask(vec![none(), hold(), hold()]), Ok(Some(SLOW.to_owned())));
    let passed = [
        vec![none(), hold(), second("PASS", "session")],
        vec![none(), second("HOLD", "tooling")],
        vec![first(SLOW, "filed as T9")],
        vec![first(" ", "none")],
        vec!["```json\n{\"problems\":[]}\n```".to_owned()],
        vec!["{}".to_owned()],
    ];
    for answers in passed {
        assert_eq!(ask(answers.clone()), Ok(None), "{answers:?}");
    }
    assert!(ask(vec![none(), "no json".to_owned()]).is_err());
    assert!(ask(vec![]).is_err());
}

// Catches a turn no message of the GM stands in being read, a notice's among them.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn only_a_message_that_answers_the_gm_is_read() {
    let calls = model(Vec::new());
    let notices = world(&[typed("q"), ended("an answer"), notice(), ended(SLOW)]);
    assert_eq!(unmended(&stop(&notices, SLOW)), None);
    let d = world(&[typed("q")]);
    assert_eq!(unmended(&stop(&d, "OWED_OK: it runs")), None);
    let mut nameless = stop(&d, SLOW);
    nameless["session_id"] = json!("");
    assert_eq!(unmended(&nameless), None);
    let mut nowhere = stop(&d, SLOW);
    nowhere["cwd"] = json!("/");
    assert_eq!(unmended(&nowhere), None);
    assert!(calls.borrow().is_empty());
}

// Catches a failed read taken for a hold, or one that leaves no trace.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn a_failed_read_holds_nothing_and_is_logged() {
    let d = world(&[typed("q")]);
    let _calls = model(Vec::new());
    assert_eq!(unmended(&stop(&d, SLOW)), None);
    assert!(logged("a read failed or gave no JSON"));
}

// A message queued while the session worked is the GM's too, and one written again after a refused Stop is not read again.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn the_turn_is_read_back_to_the_message_before() {
    let blocks = json!([{"type": "text", "text": "and b9?"}, {"type": "image"}]);
    let queued = |kind: &str, prompt: &Value| json!({"type": "attachment", "attachment": {"type": "queued_command", "prompt": prompt, "origin": {"kind": kind}}});
    let d = world(&[
        typed("old"),
        ended("an answer"),
        notice(),
        typed("how is it?"),
        queued("human", &blocks),
        queued("task-notification", &json!("done")),
        ended("fine"),
    ]);
    let tr = d.join("tr.jsonl").to_string_lossy().into_owned();
    let words = asked_by_gm(&tr, "fine");
    assert_eq!(words.as_deref(), Some("how is it?\nand b9?"));
    assert_eq!(asked_by_gm(&tr, "written again"), None);
}

// Catches a line written for another check being judged as words to the GM.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn a_marker_line_is_left_out() {
    assert!(marker("OWED_OK: why") && marker("- `UNFILED_OK`: why"));
    assert!(!marker("The OWED_OK line") && !marker("") && !marker("OK, done"));
    assert_eq!(shown("Done.\n\nOWED_OK: why\n"), "Done.");
}
