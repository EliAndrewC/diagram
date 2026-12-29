// The lapse reader over a transcript in small, the model's answers given by the test: which messages are read, what is held, once.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use serde_json::{json, Value};

use super::{
    asked_by_gm, every, judge, marker, model_of, object, shown, unanswered, unmended, Reader,
    FAULT, FIRST, LAPSE, LARGE, SECOND, SMALL, TOOLING,
};
use karo_os::tempdir::TempDir;
use karo_os::testkit;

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
    karo_os::log::quiet();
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
            |a| {
                testkit::says(
                    0,
                    &json!({"result": a, "modelUsage": {"m": {}}}).to_string(),
                )
            },
        )
    });
    calls
}

type Held = Vec<(&'static str, String)>;

// What `judge` holds the message "m" for, or why a read failed.
fn judged(read: Reader) -> Result<Held, &'static str> {
    let mut held = Vec::new();
    judge("q", "m", read, &mut held).map(|()| held)
}

// Whether the tests' guard log names `words`.
fn logged(words: &str) -> bool {
    let files = std::fs::read_dir(karo_os::log::dir()).unwrap();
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
    assert!(said.starts_with("NO FIX NAMED"), "{said}");
    assert!(said.contains(&format!("\n  {SLOW}\n")), "{said}");
    assert_eq!(unmended(&input), None);
    let calls = calls.borrow();
    // and two of the GM's own words
    assert_eq!(calls.len(), 5);
    assert!(calls[4][1].starts_with("THE COMPLAINTS ON RECORD:\nnone\n"));
    assert!(calls[3][1].ends_with("\n\nTHE GM WROTE:\nwhy was it empty?"));
    let given = format!("THE GM WROTE:\nwhy was it empty?\n\nTHE MESSAGE:\n{words}");
    assert_eq!(calls[0][1], given);
    assert_eq!(calls[2][1], format!("{given}\n\nTHE SENTENCE:\n{SLOW}"));
    assert_eq!(calls[0].last().unwrap(), FIRST);
    assert_eq!(calls[1].last().unwrap(), SECOND);
    assert!(logged("lapse-unmended"));
    // the tokens of each read that was answered are kept, since it leaves no transcript to count them from
    let kept = karo_lane_facts::short_reads::kept(&d.join(".git"));
    assert_eq!(kept.len(), 3);
}

// Catches a lapse passed over because the message states another problem before it, and one held twice in the one hold.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn a_lapse_told_after_another_problem_is_held() {
    let bare = |s: &str| json!({"sentence": s, "answer": "none"});
    let read = &json!({"problems": [bare("a"), bare("b"), bare("c")]});
    let ask = |lapses: &'static [&'static str]| {
        judged(&move |_, system, prompt| {
            if system == FIRST || system == every() {
                return Some(read.clone());
            }
            let own =
                system == SECOND && lapses.iter().any(|l| prompt.ends_with(&format!("\n{l}")));
            let verdict = if own { "HOLD" } else { "PASS" };
            Some(json!({"verdict": verdict, "whose": "session"}))
        })
    };
    let lapse = |s: &str| (LAPSE, s.to_owned());
    assert_eq!(ask(&["b"]), Ok(vec![lapse("b")]));
    assert_eq!(ask(&["a", "c"]), Ok(vec![lapse("a"), lapse("c")]));
}

// Catches a tool's fault passed over, one held by the small model or on another sentence, or one logged as the session's own lapse.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn a_tools_fault_with_no_fix_is_held_by_the_large_model() {
    let (words, jam) = (
        "Fine. The line jammed for an hour.",
        "The line jammed for an hour.",
    );
    let d = world(&[typed("how is it?"), ended(words)]);
    let hold = second("HOLD", "tooling");
    let calls = model(vec![first(jam, "none"), hold.clone(), hold.clone(), hold]);
    let said = unmended(&stop(&d, words)).unwrap();
    assert!(said.contains(&format!("\n  {jam}\n")), "{said}");
    let calls = calls.borrow();
    let asked: Vec<(&str, &str)> = calls
        .iter()
        .map(|c| (c[3].as_str(), c.last().unwrap().as_str()))
        .collect();
    let (small, large) = (("haiku", SECOND), ("opus", TOOLING));
    assert_eq!(asked[..4], [("haiku", FIRST), small, large, large]);
    assert!(calls[3][1].ends_with(&format!("\n\nTHE SENTENCE:\n{jam}")));
    assert!(logged("fault-unmended"));
}

// Catches a later sentence of a message never asked about, and one listed twice asked about twice.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn every_unanswered_sentence_is_asked_of_the_large_model() {
    let bare = |s: &str| json!({"sentence": s, "answer": "none"});
    let read = json!({"problems": [bare("a"), bare("a"), bare("b")]});
    assert_eq!(unanswered(&read), ["a", "b"]);
    let held = judged(&|_, system, prompt| {
        let hold = system == TOOLING && prompt.ends_with("\nb");
        let verdict = if hold { "HOLD" } else { "PASS" };
        Some(if system == FIRST {
            read.clone()
        } else {
            json!({ "verdict": verdict })
        })
    });
    assert_eq!(held, Ok(vec![(FAULT, "b".to_owned())]));
}

// Catches a tool's fault beyond the three the first read lists going unread, and one only the longer list has asked of the small model.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn a_full_list_is_asked_for_whole() {
    assert_ne!(every(), FIRST);
    let bare = |s: &str| json!({"sentence": s, "answer": "none"});
    let done = |s: &str| json!({"sentence": s, "answer": "mended"});
    let full = json!({"problems": [done("a"), done("b"), bare("c")]});
    let whole = json!({"problems": [done("a"), done("b"), bare("c"), bare("d")]});
    let asked = RefCell::new(Vec::new());
    let held = judged(&|_, system, prompt| {
        if system == FIRST {
            return Some(full.clone());
        }
        if system == every() {
            return Some(whole.clone());
        }
        asked
            .borrow_mut()
            .push((system == TOOLING, prompt[prompt.len() - 1..].to_owned()));
        let hold = system == TOOLING && prompt.ends_with("\nd");
        Some(json!({"verdict": if hold { "HOLD" } else { "PASS" }}))
    });
    assert_eq!(held, Ok(vec![(FAULT, "d".to_owned())]));
    let one = |large, s: &str| (large, s.to_owned());
    let want = [
        one(false, "c"),
        one(true, "c"),
        one(true, "d"),
        one(true, "d"),
    ];
    assert_eq!(*asked.borrow(), want);
}

// Catches a fault already held being lost to a read that fails after it.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn a_late_failure_keeps_what_was_held() {
    let words = format!("{SLOW} The line jammed.");
    let d = world(&[typed("how is it?"), ended(&words)]);
    let bare = |s: &str| json!({"sentence": s, "answer": "none"});
    let read = json!({"problems": [bare(SLOW), bare("The line jammed.")]}).to_string();
    let hold = second("HOLD", "session");
    let _calls = model(vec![read, hold.clone(), hold]);
    let said = unmended(&stop(&d, &words)).unwrap();
    assert!(said.contains(&format!("\n  {SLOW}\nTell him")), "{said}");
    assert!(logged("a read failed or gave no JSON"));
}

// Catches a message that states a lapse and a tool's fault held for the first alone.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn every_fault_held_is_named_in_the_one_hold() {
    let (words, jam) = (format!("{SLOW} The line jammed."), "The line jammed.");
    let d = world(&[typed("how is it?"), ended(&words)]);
    let bare = |s: &str| json!({"sentence": s, "answer": "none"});
    let read = json!({"problems": [bare(SLOW), bare(jam)]}).to_string();
    let hold = second("HOLD", "session");
    let tools = second("HOLD", "tooling");
    let _calls = model(vec![
        read,
        hold.clone(),
        hold,
        tools.clone(),
        tools.clone(),
        tools,
    ]);
    let said = unmended(&stop(&d, &words)).unwrap();
    assert!(said.contains(&format!("\n  {SLOW}\n  {jam}\n")), "{said}");
    assert!(logged("lapse-unmended") && logged("fault-unmended"));
}

// Catches a hold where the readings do not all agree, or on a problem that is answered.
// Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
#[test]
fn a_hold_needs_every_reading_to_agree() {
    let hold = || second("HOLD", "session");
    let pass = || second("PASS", "session");
    let none = || first(SLOW, "none");
    let ask = |answers: Vec<String>| {
        let left = RefCell::new(answers.into_iter());
        judged(&|_, _, _| object(&left.borrow_mut().next()?))
    };
    assert_eq!(
        ask(vec![none(), hold(), hold()]),
        Ok(vec![(LAPSE, SLOW.to_owned())])
    );
    let passed = [
        vec![none(), hold(), pass(), pass()],
        vec![none(), second("HOLD", "tooling"), pass()],
        vec![none(), pass(), hold(), pass()],
        vec![first(SLOW, "filed as T9")],
        vec![first(" ", "none")],
        vec!["```json\n{\"problems\":[]}\n```".to_owned()],
        vec!["{}".to_owned()],
    ];
    for answers in passed {
        assert_eq!(ask(answers.clone()), Ok(vec![]), "{answers:?}");
    }
    assert!(ask(vec![none(), "no json".to_owned()]).is_err());
    assert!(ask(vec![none(), pass(), hold()]).is_err());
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

// Catches a correction of the GM's that wakes the session, alone or beside a lapse of its own, or that leaves no row.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_correction_of_the_gm_s_is_kept_and_wakes_nobody() {
    let wrong = "Why was it filed as docs?";
    let read =
        json!({"work": "the filing", "wrong": "its kind", "words": wrong, "verdict": "HOLD"})
            .to_string();
    let none = || json!({"problems": []}).to_string();
    let kept = |d: &TempDir| {
        std::fs::read_to_string(d.join(".git/karo-question-misses.jsonl"))
            .unwrap()
            .contains(wrong)
    };
    let d = world(&[ended("Filed it."), typed(wrong), ended("Refiled.")]);
    let _calls = model(vec![none(), read.clone(), read.clone()]);
    assert_eq!(unmended(&stop(&d, "Refiled.")), None);
    assert!(kept(&d));
    let d = world(&[typed(wrong), ended(SLOW)]);
    let hold = second("HOLD", "session");
    let _calls = model(vec![
        first(SLOW, "none"),
        hold.clone(),
        hold,
        read.clone(),
        read,
    ]);
    let said = unmended(&stop(&d, SLOW)).unwrap();
    assert!(said.starts_with("NO FIX NAMED"), "{said}");
    assert!(!said.contains(wrong), "{said}");
    assert!(kept(&d));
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
    let gm = |at: &str, said: &str| (at.to_owned(), said.to_owned());
    let first = asked_by_gm(&tr, "fine").unwrap().0[0].0.clone();
    let own = vec![gm(&first, "how is it?"), gm("Z", "and b9?")];
    let want = (own, "an answer".to_owned());
    assert_eq!(words, Some(want));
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

// Catches a reader's model that does not follow its setting, and one size given the other's.
// Asserts SETTING_CHANGED_WITHOUT_TASK.set_without_a_task.
#[test]
fn each_size_of_reader_is_the_model_its_setting_names() {
    let tree = karo_os::tempdir::TempDir::new("s2655-lapse");
    let root = tree.path();
    let models = || (model_of(root, SMALL), model_of(root, LARGE));
    let measured = ("haiku".to_owned(), "opus".to_owned());
    // no git tree, then a record that lists neither
    assert_eq!(models(), measured);
    std::fs::create_dir_all(root.join(".git")).unwrap();
    std::fs::create_dir_all(root.join(".settings")).unwrap();
    assert_eq!(models(), measured);
    let row = |model: &str| json!({"takes": [model], "default": model, "sets": "x"});
    let rows = json!({"lapse-small-model": row("sonnet"), "lapse-large-model": row("fable")});
    std::fs::write(root.join(".settings/knobs.json"), rows.to_string()).unwrap();
    assert_eq!(models(), ("sonnet".to_owned(), "fable".to_owned()));
}
