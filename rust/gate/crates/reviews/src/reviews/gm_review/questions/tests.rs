// The commands on the GM's questions: each, and each of its refusals, on a list of the test's own.

use karo_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use karo_os::tempdir::Held;
use karo_records::gm_questions::{self as list, Level, Question, Status};
use serde_json::json;

use super::super::super::tests::{commit, dir, put, real_repo};
use super::super::tests::{jl, run, run_with};
use super::question;

// A scratch tree with a git directory for the list.
fn world(name: &str) -> Held<PathBuf> {
    let d = dir(name);
    std::fs::create_dir_all(d.join(".git")).unwrap();
    d
}

fn listed(d: &Path) -> Vec<Question> {
    list::read(&karo_text::layout::common_dir(d).unwrap())
}

fn refused(d: &Path, words: &[&str], why: &str) {
    let got = run(d, words);
    let want = format!("gm-review: refused - {why}");
    let ok = got.code == 1 && got.stderr.starts_with(&want);
    assert!(ok, "{words:?}\n{}", got.stderr);
}

fn done(d: &Path, words: &[&str]) -> String {
    let got = run(d, words);
    assert_eq!(got.code, 0, "{words:?}\n{}", got.stderr);
    got.stdout
}

const ASKED: [&str; 6] = [
    "question",
    "Which wall does the shrine take?",
    "S7",
    "normal",
    "S7",
    "S8",
];

// Asserts GM_REVIEW_AFTER_LANDING.question_judged.
// Asserts GM_REVIEW_AFTER_LANDING.level_given.
// Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
#[test]
fn a_question_is_asked_at_a_level_and_judged_once() {
    let d = world("gm-asked");
    let few = "a question for the GM is a sentence he can answer - four words or more";
    refused(
        &d,
        &["question", "three words only", "s", "normal", "", ""],
        few,
    );
    refused(
        &d,
        &["question", "a b c d", "s", "", "", ""],
        "LEVEL is urgent",
    );
    let said = done(&d, &ASKED);
    let ok = said.starts_with("gm-question: Q1 - dispatch escalation-check on it");
    assert!(ok, "{said}");
    let spelled = format!("a b c \u{2013} \"behavio{}\"", "ur");
    let said = done(&d, &["question", &spelled, "s", "urgent", "", ""]);
    let ok = said.starts_with("gm-question: Q2 - say it to him in this turn's final message");
    assert!(ok, "{said}");
    let q = listed(&d);
    assert_eq!(
        (q[0].about.as_str(), q[0].waits.as_str(), q[0].status),
        ("S7", "S8", Status::Owed)
    );
    assert_eq!(q[1].question, "a b c - \"behavior\"");
    refused(
        &d,
        &["escalated", "Q9", "KEEP", "a b", ""],
        "Q9 is no question of the list",
    );
    refused(
        &d,
        &["escalated", "Q1", "KEEP", "one", ""],
        "REASON is escalation-check's, two words or more",
    );
    refused(
        &d,
        &["escalated", "Q1", "MAYBE", "a b", ""],
        "VERDICT is KEEP or CUT",
    );
    refused(
        &d,
        &["escalated", "Q1", "KEEP", "a b", "soon"],
        "LEVEL is urgent",
    );
    // escalation-check's level stands in place of the filer's; none given leaves it
    assert!(
        done(&d, &["escalated", "Q1", "KEEP", "his to make", "know"]).contains("Q1 KEPT, know")
    );
    assert!(done(&d, &["escalated", "Q2", "KEEP", "his to make", ""]).contains("Q2 KEPT, urgent"));
    assert_eq!(listed(&d)[0].level, Level::Know);
    refused(
        &d,
        &["escalated", "Q1", "CUT", "a b", ""],
        "Q1 is kept already",
    );
    done(&d, &ASKED);
    assert!(done(&d, &["escalated", "Q3", "CUT", "decide it, go on", ""]).contains("Q3 CUT"));
    refused(
        &d,
        &["overtaken", "Q3", "a b"],
        "Q3 is closed already (cut)",
    );
}

// Asserts GM_REVIEW_AFTER_LANDING.answer_closes.
#[test]
fn an_answer_closes_its_question_only_where_his_words_now_stand() {
    let d = real_repo("gm-answered");
    put(&d, ".gitignore", "scratch/\n");
    put(&d, "scratch/a.md", "the west wall\n");
    put(
        &d,
        "docs/a.md",
        "He said: \"The west\nwall, I think, and leave the gate as it is.\"\n",
    );
    put(
        &d,
        "specs/open/standalone-tasks/S7.md",
        "---\nid: S7\n---\nthe west wall\n",
    );
    task_files(
        &d.join("specs/open/features/449-x"),
        "- [ ] T4 a wall: the west wall\n",
    );
    commit(&d, "a world");
    done(&d, &ASKED);
    let words = "the west wall [...] leave the gate";
    refused(
        &d,
        &["answered", "Q1", "west", "docs/a.md"],
        "WORDS are the GM's own, two words or more",
    );
    for place in [
        "docs/none.md",
        "S99",
        "scratch/a.md",
        "/etc/passwd",
        ".git/HEAD",
    ] {
        refused(
            &d,
            &["answered", "Q1", "the west wall", place],
            &format!("WHERE={place} names no task and no file"),
        );
    }
    refused(
        &d,
        &["answered", "Q1", "the east wall", "docs/a.md"],
        "docs/a.md does not hold those words of his",
    );
    refused(
        &d,
        &["answered", "Q1", words, "S7"],
        "specs/open/standalone-tasks/S7.md does not hold those words",
    );
    let said = done(&d, &["answered", "Q1", words, "docs/a.md"]);
    assert_eq!(said, "gm-answered: Q1 closed, his words in docs/a.md\n");
    let q = listed(&d).remove(0);
    assert_eq!(
        (q.closed["where"].as_str(), q.closed["words"].as_str()),
        (Some("docs/a.md"), Some(words))
    );
    // a standalone task's own file, and a feature's task's
    done(&d, &ASKED);
    assert!(done(&d, &["answered", "Q2", "the west wall", "S7"]).contains("standalone-tasks/S7.md"));
    done(&d, &ASKED);
    assert!(done(&d, &["answered", "Q3", "the west wall", "F449.T4"])
        .contains("open/features/449-x/tasks/F449.T4.md"));
}

// Asserts GM_REVIEW_AFTER_LANDING.seen_by_his_word.
#[test]
fn his_word_that_he_has_seen_them_closes_only_those_he_need_only_see() {
    let d = world("gm-seen");
    done(&d, &ASKED);
    for _ in 0..3 {
        done(&d, &["question", "It was decided so.", "s", "know", "", ""]);
    }
    refused(
        &d,
        &["seen", "Q2", "yes"],
        "WORDS are the GM's own, two words or more",
    );
    // one that waits on an answer closes none of those named with it
    refused(
        &d,
        &["seen", "Q2, Q1", "seen them"],
        "Q1 is normal and waits on an answer",
    );
    assert_eq!(listed(&d)[1].status, Status::Owed);
    assert_eq!(
        done(&d, &["seen", "Q2", "seen them"]),
        "gm-seen: Q2 closed\n"
    );
    // `all` is every such one that was said to him
    assert_eq!(
        done(&d, &["seen", "all", "seen them"]),
        "gm-seen: none closed\n"
    );
    let common = karo_text::layout::common_dir(&d).unwrap();
    list::say(
        &common,
        &["Q1".to_owned(), "Q4".to_owned()],
        "m",
        "2026-12-25T12:00:00Z",
    )
    .unwrap();
    assert_eq!(
        done(&d, &["seen", "all", "seen them"]),
        "gm-seen: Q4 closed\n"
    );
    refused(
        &d,
        &["overtaken", "Q3", "gone"],
        "REASON says what settled it, two words or more",
    );
    assert_eq!(
        done(&d, &["overtaken", "Q3", "the wall fell"]),
        "gm-overtaken: Q3 closed: the wall fell\n"
    );
}

// The round arbiter's own way in, about the feature it ruled on; and a tree in no repository has no list.
// Asserts GM_REVIEW_AFTER_LANDING.one_list_outside_git.
#[test]
fn the_arbiter_asks_in_process_and_a_tree_with_no_git_has_no_list() {
    let d = world("gm-in-process");
    let home = d.join("specs/open/features/510-q");
    std::fs::create_dir_all(&home).unwrap();
    let id = question(
        &home,
        "is this right sir",
        "ask:x",
        Some("2026-01-01T00:00:00Z"),
    )
    .unwrap();
    question(&home, "is this right sir", "ask:y", None).unwrap();
    let q = listed(&d).remove(0);
    assert_eq!(
        (id.as_str(), q.about.as_str(), q.level),
        ("Q1", "510", Level::Normal)
    );
    assert_eq!(q.asked, "2026-01-01T00:00:00Z");
    let bare = dir("gm-no-git");
    let got = run(&bare, &ASKED);
    assert_eq!(
        (got.code, got.stderr.as_str()),
        (1, "gm-review: no git common directory\n")
    );
}

// An old question row is the list's: the GM's review of the feature's rows leaves it as it stands, and its row is not marked by number.
// Asserts GM_REVIEW_AFTER_LANDING.rows_by_tool.
#[test]
fn an_old_question_row_is_left_to_the_list() {
    let d = world("gm-old-row");
    let rows = "specs/open/features/520-q/gm-review.jsonl";
    let old = json!({"kind": "question", "status": "kept", "question": "Which wall is it?"});
    put(&d, rows, &jl(&[old.clone(), json!({"kind": "accepted"})]));
    refused(
        &d,
        &["reviewed-row", "520", "0"],
        "ROW=0 is a question of the one list",
    );
    let got = run_with(
        &d,
        &["reviewed", "520"],
        "",
        100,
        super::super::tests::nothing,
    );
    assert_eq!(got.code, 0, "{}", got.stderr);
    let text = std::fs::read_to_string(d.join(rows)).unwrap();
    let kept: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    assert_eq!(kept, old);
    assert_eq!(listed(&d)[0].id, "520#0");
}
