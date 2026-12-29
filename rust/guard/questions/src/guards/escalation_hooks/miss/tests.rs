// The record of the GM's corrections, the models' answers and `make task-add`'s given by the test.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use karo_hooks::protocol::Reply;
use karo_os::tempdir::TempDir;
use karo_os::testkit;
use serde_json::{json, Value};

use super::{cli, corrected, day, file, heard, rows, write_rows, AGAIN, DAY, KEPT_CHARS};
use crate::guards::escalation_hooks::owed::now;
use karo_base::state::field;
use karo_lane::owed_due::stamp;

const WRONG: &str = "Why was it filed as docs?";

// A clone with one list of two questions and one standalone task.
fn world() -> TempDir {
    karo_os::log::quiet();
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
    let before = rows(&file(d)).len();
    heard(d, gm, "Filed it.", &read).unwrap();
    rows(&file(d)).len() > before
}

// `make question-miss` with ID, LIST, Q, WHY, TASK and NONE, and JOIN in a seventh place.
fn answer<const N: usize>(d: &Path, given: [&str; N]) -> Reply {
    let at = d.to_string_lossy().into_owned();
    let mut args = vec!["question-miss".to_owned(), at];
    args.extend(given.map(str::to_owned));
    cli(&args).unwrap()
}

fn listed(d: &Path) -> String {
    let at = d.to_string_lossy().into_owned();
    cli(&["question-misses".to_owned(), at]).unwrap().stdout
}

// The ids of the rows still open.
fn open(d: &Path) -> Vec<usize> {
    let all = rows(&file(d));
    let open = (1..).zip(&all).filter(|(_, r)| r["state"] == "open");
    open.map(|(id, _)| id).collect()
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

// Catches a correction that opens no row, and an answer that leaves its row open or says not when it was given.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_correction_waits_in_the_record_until_it_is_answered() {
    let d = world();
    assert!(hear(&d, WRONG, "none"));
    assert_eq!(open(&d), [1]);
    let why = "it asks of the hook alone";
    let reply = answer(&d, ["1", "hooks.md", "2", why, "", ""]);
    assert_eq!(
        (reply.code, reply.stdout.as_str()),
        (0, "miss #1 is answered\n")
    );
    assert!(open(&d).is_empty());
    let all = rows(&file(&d));
    assert!(field(&all[0], "answered") >= field(&all[0], "utc"));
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
    assert!(open(&d).is_empty());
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
        assert_eq!(open(&d), [2]);
    }
    let _titles = filing(0, "S92 filed");
    assert_eq!((give("2").code, open(&d)), (0, vec![]));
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
    assert_eq!(open(&d), [1]);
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
    let read = |_: &str, _: &str, _: &str| Some(said(WRONG, "HOLD"));
    assert!(heard(&d, WRONG, "Filed it.", &read).is_err());
    let args = |name: &str| cli(&[name.to_owned(), "/".to_owned()]);
    assert_eq!(args("question-miss").unwrap().code, 2);
    assert!(args("state").is_none());
}

// Catches a row joined to one that answers nothing, and a fault that came back after its question was named, taken for the same miss.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn rows_of_one_cause_are_one_miss() {
    let d = world();
    let titles = filing(0, "S90 filed");
    for _ in 0..4 {
        assert!(hear(&d, WRONG, "none"));
    }
    let join = |id: &str, to: &str| answer(&d, [id, "", "", "", "", "", to]);
    let told = |id: &str, to: &str| join(id, to).stderr;
    assert!(told("2", "1").contains("is no row answered"));
    assert!(told("2", "9").contains("is no row answered"));
    let why = "it asks of the hook alone";
    assert_eq!(answer(&d, ["1", "hooks", "2", why, "", ""]).code, 0);
    assert_eq!(join("2", "1").code, 0);
    assert!(told("3", "2").contains("is no row answered"));
    let both = answer(&d, ["3", "hooks", "2", why, "", "", "1"]);
    assert!(both.stderr.contains("takes no other answer"));
    // said after #1 was answered
    let mut all = rows(&file(&d));
    all[2]["utc"] = json!(stamp(now() + 60));
    assert!(write_rows(&file(&d), &all));
    assert!(told("3", "1").contains("a second miss"));
    assert!(titles.borrow().is_empty());
    assert_eq!(answer(&d, ["3", "hooks", "2", why, "", ""]).code, 0);
    assert_eq!(titles.borrow().len(), 1);
    assert!(listed(&d).contains("\n  joined to=1\n"));
    assert_eq!(open(&d), [4]);
}

// `make question-day` with SINCE and FAILED, and the page it names.
fn closed(d: &Path, since: &str, failed: &str) -> String {
    let at = d.to_string_lossy().into_owned();
    let args = ["question-day".to_owned(), at, since.into(), failed.into()];
    let reply = cli(&args).unwrap();
    assert_eq!(reply.code, 0, "{}", reply.stderr);
    std::fs::read_to_string(reply.stdout.trim()).unwrap()
}

// `d`'s row `id`, said `secs` seconds ago.
fn aged(d: &Path, id: usize, secs: u64) {
    let mut all = rows(&file(d));
    all[id - 1]["utc"] = json!(stamp(now() - secs));
    assert!(write_rows(&file(d), &all));
}

// Catches a day's page that leaves out an answer, a row joined to another or one still open, or shows what was answered before; and a page
// the session is told of twice, or never.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn the_day_leaves_one_page_said_once() {
    let d = world();
    for gm in [
        "Why docs?",
        "Why two?",
        "Is it done?",
        "And the lane?",
        "Old.",
    ] {
        assert!(hear(&d, gm, "none"));
    }
    let why = "it asks of the hook alone";
    answer(&d, ["5", "hooks", "1", why, "", ""]);
    let mut all = rows(&file(&d));
    all[4]["answered"] = json!("2020-01-01T00:00:00Z");
    assert!(write_rows(&file(&d), &all));
    answer(&d, ["1", "hooks", "2", why, "", ""]);
    answer(&d, ["2", "", "", "", "", "", "1"]);
    answer(&d, ["3", "", "", "", "", "a plain question"]);
    let common = d.join(".git");
    assert_eq!(day::page_said(&common), None);
    let page = closed(&d, "2026-01-01T00:00:00Z", "");
    let work = |id: u8, gm: &str| format!("#{id} the filing: \"{gm}\"");
    let (one, two, three, four) = (
        work(1, "Why docs?"),
        work(2, "Why two?"),
        work(3, "Is it done?"),
        work(4, "And the lane?"),
    );
    let named =
        format!("its task\n\n- {one}\n  - list=hooks q=2 why={why}\n  - the same cause: {two}\n\n");
    assert!(page.contains(&named), "{page}");
    let none = format!("is that so?\n\n- {three}\n  - why=a plain question\n\n");
    assert!(page.contains(&none), "{page}");
    let left = format!("## Still open\n\n- {four}\n");
    assert!(page.ends_with(&left), "{page}");
    assert!(!page.contains("Old.") && !page.contains("did not finish"));
    let line = day::page_said(&common).unwrap();
    assert!(line.contains("karo-question-misses/") && line.contains(".md\n"));
    assert_eq!(day::page_said(&common), None);
}

// Catches a row left unanswered for good, one filed before its two days, and a task for each where one holds them all.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_row_left_two_days_files_one_task() {
    let d = world();
    let titles = filing(0, "S90 filed");
    for id in 1..=3 {
        assert!(hear(&d, WRONG, "none"));
        aged(&d, id, if id == 2 { 2 * DAY - 60 } else { 2 * DAY + 60 });
    }
    let page = closed(&d, "2026-01-01T00:00:00Z", "it ran past its bound");
    assert_eq!(open(&d), [2]);
    assert_eq!(titles.borrow().len(), 1);
    assert!(titles.borrow()[0].starts_with("TITLE=the GM's corrections #1, #3, by"));
    assert!(page.contains("\nThe helper did not finish: it ran past its bound. "));
    assert!(page.contains("\n#1, #3 stood unanswered for 2 days: S90 is filed"));
    assert!(page.contains("  - task=S90\n"), "{page}");
}

// Catches rows taken for filed where the lane declined, and a close that says nothing of a time, a record or a page it could not use.
// Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
#[test]
fn a_filing_that_fails_leaves_the_rows_open() {
    let d = world();
    let _titles = filing(2, "refused: the lane is held");
    assert!(hear(&d, WRONG, "none"));
    aged(&d, 1, 3 * DAY);
    let page = closed(&d, "2026-01-01T00:00:00Z", "");
    assert_eq!(open(&d), [1]);
    assert!(page.contains("could not be filed, so they stay open: refused: the lane is held"));
    let close = |since: &str| day::close(&d, since, "").stderr;
    assert!(close("soon").contains("is no time"));
    std::fs::create_dir(file(&d).with_extension("jsonl.tmp")).unwrap();
    assert!(close("2026-01-01T00:00:00Z").contains("the record could not be written"));
    std::fs::remove_dir(file(&d).with_extension("jsonl.tmp")).unwrap();
    std::fs::remove_dir_all(d.join(".git/karo-question-misses")).unwrap();
    std::fs::write(d.join(".git/karo-question-misses"), "").unwrap();
    assert!(close("2026-01-01T00:00:00Z").contains(".md could not be written"));
}
