// The record of the GM's corrections, the models' answers and `make task-add`'s given by the test.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use l7r_hooks::protocol::{Answer, Event, Reply};
use l7r_os::session::Session;
use l7r_os::tempdir::TempDir;
use l7r_os::testkit;
use serde_json::{json, Value};

use super::{asked, cli, corrected, file, heard, rows, stop, write_rows, AGAIN, KEPT_CHARS};

const WRONG: &str = "Why was it filed as docs?";

// A clone with one list of two questions and one standalone task.
fn world() -> TempDir {
    l7r_os::log::quiet();
    let d = TempDir::new("guard-miss");
    let put = |rel: &str, text: &str| {
        let path = d.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    put(".git/HEAD", "ref: refs/heads/main\n");
    let list = "# Hooks\n\n## 1. Is it needed?\n\n## 2. Is it right?\n";
    put("docs/process/question-lists/hooks.md", list);
    let task = "---\nid: S7\ntitle: reword it\ntype: Rule text\n---\n";
    put("specs/open/standalone-tasks/S7.md", task);
    d
}

fn said(words: &str, verdict: &str) -> Value {
    json!({"work": "the filing", "wrong": "its kind", "words": words, "verdict": verdict})
}

// Whether the GM's `gm` opened a row, every read of it holding and `again` its answer to whether it was said before.
fn hear(d: &Path, gm: &str, again: &str) -> bool {
    let read = |_: &str, system: &str, _: &str| {
        Some(if system == AGAIN {
            json!({ "again": again })
        } else {
            said(gm, "HOLD")
        })
    };
    heard(d, gm, "Filed it.", &read).unwrap()
}

// `make question-miss` with ID, LIST, Q, WHY, TASK and NONE.
fn answer(d: &Path, given: [&str; 6]) -> Reply {
    let at = d.to_string_lossy().into_owned();
    let mut args = vec!["question-miss".to_owned(), at];
    args.extend(given.map(str::to_owned));
    cli(&args).unwrap()
}

fn listed(d: &Path) -> String {
    let at = d.to_string_lossy().into_owned();
    cli(&["question-misses".to_owned(), at]).unwrap().stdout
}

// What the Stop is refused with, `after` a refused one or not.
fn held(d: &Path, after: bool) -> Option<String> {
    let input = json!({"session_id": "s1", "stop_hook_active": after});
    let session = Session::from_input(&input);
    let event = Event {
        name: "Stop".to_owned(),
        input,
    };
    match stop(&event, &session, d).pop() {
        Some(Answer::Refuse(text)) => Some(text),
        _ => None,
    }
}

// Has the `make` this thread stands in for answer `code` and `out`; the titles it was given.
fn filing(code: i32, out: &'static str) -> Rc<RefCell<Vec<String>>> {
    let titles = Rc::new(RefCell::new(Vec::new()));
    let seen = titles.clone();
    testkit::program("make", move |_, args| {
        assert_eq!(args[..2], ["task-add", "FORM=file"]);
        seen.borrow_mut().push((*args.last().unwrap()).to_owned());
        testkit::says(code, out)
    });
    titles
}

// Catches a hold on one read of two, on a read that names no work or no words, and a failed read taken for a pass.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_correction_needs_two_reads_that_name_it() {
    let ask = |answers: Vec<Value>| {
        let left = RefCell::new(answers.into_iter());
        corrected(WRONG, "", &|_, _, _| left.borrow_mut().next())
    };
    let hold = || said(WRONG, "HOLD");
    let found = Some((WRONG.to_owned(), "the filing".to_owned()));
    assert_eq!(ask(vec![hold(), hold()]), Ok(found));
    let mut idle = hold();
    idle["work"] = json!("none");
    for answers in [
        vec![said(WRONG, "PASS")],
        vec![hold(), said(WRONG, "PASS")],
        vec![said("none", "HOLD")],
        vec![idle],
        vec![json!({"verdict": "HOLD"})],
    ] {
        assert_eq!(ask(answers.clone()), Ok(None), "{answers:?}");
    }
    assert!(ask(vec![]).is_err() && ask(vec![hold()]).is_err());
}

// Catches words the model made up kept as the GM's, and a read given the start of a long message and not its end.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn the_words_kept_are_the_gm_s_own() {
    let gm = format!("{}{WRONG}", "x".repeat(4_000));
    let read = |_: &str, _: &str, prompt: &str| {
        assert!(prompt.starts_with("THE SESSION WROTE:\nFiled it.\n\nTHE GM WROTE:\nxxx"));
        assert!(prompt.ends_with(WRONG) && prompt.len() < 3_100);
        Some(said("He said ... it was docs", "HOLD"))
    };
    let (words, _) = corrected(&gm, "Filed it.", &read).unwrap().unwrap();
    assert_eq!(words, "x".repeat(KEPT_CHARS));
}

// Catches a miss that a Stop passes unanswered, one that holds a turn twice, and one that holds on once it is answered.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_miss_is_held_until_it_is_answered() {
    let d = world();
    assert_eq!(held(&d, false), None);
    assert!(hear(&d, WRONG, "none"));
    let text = held(&d, false).unwrap();
    assert!(text.contains(&format!("\n  #1 the filing: \"{WRONG}\"\n")));
    assert_eq!(held(&d, true), None);
    assert_eq!(held(&d, false), Some(text));
    let reply = answer(
        &d,
        ["1", "hooks.md", "2", "it asks of the hook alone", "", ""],
    );
    assert_eq!(
        (reply.code, reply.stdout.as_str()),
        (0, "miss #1 is answered\n")
    );
    assert_eq!(held(&d, false), None);
}

// Catches the same correction in other words asked about twice or counted as a second miss, and one a day old, or answered as no
// correction, taken for the one said again.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_correction_said_again_joins_its_row() {
    let d = world();
    let titles = filing(0, "filed S90\n");
    assert!(hear(&d, WRONG, "none"));
    assert!(!hear(&d, "It is no docs task!", "#1"));
    assert_eq!(
        answer(&d, ["1", "hooks", "2", "it asks of hooks", "", ""]).code,
        0
    );
    assert!(!hear(&d, "Docs? Really?", "1"));
    assert_eq!(asked(&d), None);
    assert!(titles.borrow().is_empty());
    assert!(
        listed(&d).contains("\n  named, said again 2 times list=hooks q=2 why=it asks of hooks\n")
    );
    // a number that names no row of the day is a new one
    assert!(hear(&d, "And the lane?", "9"));
    let mut all = rows(&file(&d));
    all[0]["utc"] = json!("2020-01-01T00:00:00Z");
    all[1]["state"] = json!("none");
    assert!(write_rows(&file(&d), &all));
    assert!(hear(&d, WRONG, "1") && hear(&d, WRONG, "2"));
}

// Catches a second miss of a question that sends it nowhere, one of another question counted with it, and a count that does not start again.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn the_second_miss_files_the_task_that_rewords_the_question() {
    let d = world();
    let titles = filing(0, "task-add: S90 filed\n");
    let miss = |id: &str, q: &str| {
        assert!(hear(&d, WRONG, "none"));
        answer(&d, [id, "hooks", q, "it asks of the hook alone", "", ""]).stdout
    };
    miss("1", "2");
    miss("2", "1");
    assert!(titles.borrow().is_empty());
    let out = miss("3", "2");
    let told = out.contains("question 2 of hooks has missed 2 times");
    assert!(told, "{out}");
    assert!(out.ends_with("reworded: S90\n"), "{out}");
    let title = titles.borrow()[0].clone();
    assert!(title.starts_with("TITLE=question 2 of docs/process/question-lists/hooks.md "));
    miss("4", "2");
    assert_eq!(titles.borrow().len(), 1);
    // a task that already rewords the question takes its misses, so none is filed at the next
    assert!(hear(&d, WRONG, "none"));
    assert_eq!(answer(&d, ["5", "hooks", "2", "", "S7", ""]).code, 0);
    miss("6", "2");
    assert_eq!(titles.borrow().len(), 1);
    let sent: Vec<Value> = rows(&file(&d)).iter().map(|r| r["sent"].clone()).collect();
    let (s90, s7) = (json!("S90"), json!("S7"));
    let null = Value::Null;
    assert_eq!(sent, [s90.clone(), null.clone(), s90, s7.clone(), s7, null]);
}

// Catches a filing that failed taken for one made, which would drop the question's two misses.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_filing_that_fails_leaves_the_miss_open() {
    let d = world();
    let give = |id: &str| answer(&d, [id, "hooks", "2", "it asks of the hook alone", "", ""]);
    assert!(hear(&d, WRONG, "none"));
    give("1");
    assert!(hear(&d, WRONG, "none"));
    for (code, out) in [(2, "S91 refused"), (0, "no id")] {
        let _titles = filing(code, out);
        let reply = give("2");
        assert_eq!(reply.code, 2);
        assert!(reply.stderr.contains("so #2 stays open") && reply.stderr.contains(out));
        assert!(held(&d, false).is_some());
        assert_eq!(held(&d, true), None);
    }
    let _titles = filing(0, "S92 filed");
    assert_eq!((give("2").code, held(&d, false)), (0, None));
}

// Catches an answer that names no question, no task or no reason let through, and two answers given at once.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn an_answer_names_what_is_there() {
    let d = world();
    assert!(listed(&d).starts_with("no miss is recorded"));
    assert!(hear(&d, WRONG, "none"));
    let why = "it asks of the hook alone";
    for (given, words) in [
        (["2", "hooks", "2", why, "", ""], "no open miss ID=2"),
        (["0", "hooks", "2", why, "", ""], "no open miss ID=0"),
        (["1", "hooks", "3", why, "", ""], "is no question of"),
        (["1", "../hooks", "2", why, "", ""], "is no question of"),
        (["1", "", "2", why, "", ""], "is no question of"),
        (["1", "hooks", "2", "no", "", ""], "give one of"),
        (["1", "", "", "", "", ""], "give one of"),
        (["1", "", "", "", "", "wrong"], "give one of"),
        (["1", "", "", "", "S7", "a plain question"], "give one of"),
        (["1", "", "", "", "S8", ""], "is no task of this tree"),
        (["1", "", "", "", "F9.T01", ""], "is no task of this tree"),
        (["1", "", "", "", "soon", ""], "is no task of this tree"),
        (["1", "hooks", "3", "", "S7", ""], "is no question of"),
    ] {
        let reply = answer(&d, given);
        assert_eq!(reply.code, 2, "{given:?}");
        assert!(reply.stderr.contains(words), "{given:?} {}", reply.stderr);
    }
    assert!(asked(&d).is_some());
    assert_eq!(answer(&d, ["1", "", "", "", "S7", ""]).code, 0);
    assert!(hear(&d, "And the lane?", "none"));
    assert_eq!(
        answer(&d, ["2", "", "", "", "", "a plain question"]).code,
        0
    );
    let out = listed(&d);
    assert!(out.contains("\n  task task=S7\n"), "{out}");
    assert!(out.contains("\n  none why=a plain question\n"), "{out}");
    let told = out.ends_with("\n1 of 2 corrected nothing (NONE=)\n");
    assert!(told, "{out}");
}

// Catches an answer said to be kept that could not be written, a correction told of with no row, and a place that is no tree.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_record_that_cannot_be_written_is_said() {
    let d = world();
    assert!(hear(&d, WRONG, "none"));
    // the record is written beside itself and put in its place, which a folder there stops
    std::fs::create_dir(file(&d).with_extension("jsonl.tmp")).unwrap();
    let reply = answer(&d, ["1", "", "", "", "S7", ""]);
    assert!(reply.stderr.contains("could not be written; #1 stays open"));
    assert!(!hear(&d, WRONG, "none"));
    let args = |name: &str| cli(&[name.to_owned(), "/".to_owned()]);
    assert_eq!(args("question-miss").unwrap().code, 2);
    assert!(args("state").is_none());
}
