// The list of the GM's questions: its events folded, the old rows brought over, what a question names, and when each is due.

use super::{
    ask, close, due, gm_wrote, holds, keep, open, read, say, sync, Level, New, Question, Status,
    Turn, BACK_S, FILE, URGENT_S,
};
use karo_os::iso::epoch;
use karo_os::tempdir::TempDir;
use std::path::PathBuf;

const T0: &str = "2026-12-20T15:00:00Z";

// A repository with a `.git`, and its common directory.
fn world(name: &str) -> (TempDir, PathBuf) {
    let d = TempDir::new(name);
    let common = d.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    (d, common.canonicalize().unwrap())
}

fn new(question: &str, level: Level) -> New<'_> {
    New {
        question,
        source: "a talk",
        level,
        about: "F449.T4",
        waits: "",
    }
}

// Asserts GM_REVIEW_AFTER_LANDING.one_list_outside_git.
#[test]
fn a_question_is_asked_judged_said_and_closed_once() {
    let (d, common) = world("gm-list");
    let a = ask(&common, &new("which wall?", Level::Normal), T0).unwrap();
    let b = ask(&common, &new("stop the run?", Level::Urgent), T0).unwrap();
    assert_eq!((a.as_str(), b.as_str()), ("Q1", "Q2"));
    let ids = |qs: &[Question]| qs.iter().map(|q| q.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&open(d.path())), ["Q2", "Q1"]);
    keep(&common, "Q1", "his taste", Some(Level::Know), T0).unwrap();
    // a second verdict changes nothing
    keep(&common, "Q1", "again", None, T0).unwrap();
    let named = [a.clone(), "Q9".to_owned()];
    say(&common, &named, "m1", "2026-12-20T16:00:00Z").unwrap();
    say(&common, &named, "m1", "2026-12-20T16:01:00Z").unwrap();
    say(&common, &named, "m2", "2026-12-20T17:00:00Z").unwrap();
    let q = read(&common).remove(0);
    assert_eq!((q.level, q.status), (Level::Know, Status::Kept));
    assert_eq!((q.said.as_str(), q.times), ("2026-12-20T17:00:00Z", 2));
    assert_eq!(q.escalation, "his taste");
    close(&common, "Q1", "answered", &[("words", "the west one")], T0).unwrap();
    close(&common, "Q1", "seen", &[], T0).unwrap();
    // a broken line and an event of no question hide nothing
    let text = std::fs::read_to_string(common.join(FILE)).unwrap();
    std::fs::write(
        common.join(FILE),
        text + "{broken\n{\"id\": \"Q7\", \"event\": \"said\"}\n",
    )
    .unwrap();
    let q = read(&common).remove(0);
    assert_eq!(q.closed["words"], "the west one");
    assert_eq!(ids(&open(d.path())), ["Q2"]);
    // a closed question's number is given to no other
    assert_eq!(ask(&common, &new("next?", Level::Know), T0).unwrap(), "Q3");
}

// The old rows come over once, a hold's id kept: an open one in, a reviewed one not, a moved copy under its first id; one reviewed since is closed.
// Asserts GM_REVIEW_AFTER_LANDING.one_list_outside_git.
#[test]
fn the_open_old_rows_come_over_under_their_ids() {
    let (d, common) = world("gm-old");
    let rows = d.path().join("specs/open/features/449-x/gm-review.jsonl");
    std::fs::create_dir_all(rows.parent().unwrap()).unwrap();
    std::fs::write(rows.with_file_name("spec.md"), "# x\n").unwrap();
    let kept = r#"{"kind": "question", "status": "kept", "question": "homesteads, T4?", "utc": "2026-12-01T00:00:00Z", "kept": "2026-12-02T00:00:00Z"}"#;
    let owed = r#"{"kind": "question", "status": "owed", "question": "roads?", "utc": "2026-12-03T00:00:00Z"}"#;
    let rest = r#"{"kind": "accepted", "finding": "x"}
{"kind": "question", "status": "cut", "question": "old"}
{"kind": "question", "status": "kept", "question": "copy", "moved_from": {"feature": "448-w", "row": 2}}"#;
    std::fs::write(&rows, format!("{kept}\n{rest}\n{owed}\n")).unwrap();
    let got = open(d.path());
    let short: Vec<_> = got.iter().map(|q| (q.id.as_str(), q.status)).collect();
    assert_eq!(
        short,
        [
            ("448#2", Status::Kept),
            ("449#0", Status::Kept),
            ("449#4", Status::Owed)
        ]
    );
    assert_eq!(
        (got[0].level, got[0].about.as_str()),
        (Level::Normal, "449")
    );
    assert!(got[1].asks("449", "T4") && !got[1].asks("450", "T4"));
    sync(d.path()).unwrap();
    assert_eq!(read(&common).len(), 3);
    let done = kept.replace('}', r#", "reviewed": "2026-12-05", "gm_words": "yes"}"#);
    std::fs::write(&rows, format!("{done}\n{rest}\n{owed}\n")).unwrap();
    sync(d.path()).unwrap();
    assert_eq!(read(&common)[1].closed["words"], "yes");
    // the row shown open again, as an older tree shows it, opens nothing
    std::fs::write(&rows, format!("{kept}\n{rest}\n{owed}\n")).unwrap();
    sync(d.path()).unwrap();
    assert_eq!(open(d.path()).len(), 2);
}

// Outside a repository there is no list, and one that cannot be written says why.
// Asserts GM_REVIEW_AFTER_LANDING.one_list_outside_git.
#[test]
fn a_list_that_cannot_be_written_says_why() {
    let bare = TempDir::new("gm-bare");
    assert!(sync(bare.path()).is_err() == open(bare.path()).is_empty());
    let (_d, common) = world("gm-dir");
    std::fs::create_dir(common.join(FILE)).unwrap();
    let why = ask(&common, &new("which?", Level::Normal), T0).unwrap_err();
    assert!(why.contains(FILE), "{why}");
    let gone = common.join("nowhere");
    assert!(ask(&gone, &new("which?", Level::Normal), T0).is_err());
}

// Asserts GM_REVIEW_AFTER_LANDING.said_until_answered.
#[test]
fn a_question_names_its_task_and_is_put_by_a_whole_line() {
    assert!(holds("see Q1, now", "q1") && !holds("Q12 and FQ1", "Q1") && !holds("x", ""));
    let (d, common) = world("gm-names");
    let q = |about: &'static str, question: &'static str, waits: &'static str| {
        ask(
            &common,
            &New {
                question,
                source: "s",
                level: Level::Urgent,
                about,
                waits,
            },
            T0,
        )
        .unwrap();
        read(&common).pop().unwrap()
    };
    let whole = q("the lane", "go on with 477 T5?", "F478.T6, S12");
    for (key, id) in [("477", "T5"), ("478", "T6"), ("standalone", "S12")] {
        assert!(whole.asks(key, id), "{key} {id}");
    }
    assert!(!whole.asks("479", "T5"));
    // moved since it was asked, the task is held by it still
    let moves = crate::features::moved::parse("477 T5\tS99\td\nS12\t480 T1\td\n").unwrap();
    assert!(whole.asks_ever(&moves, "standalone", "S99") && whole.asks_ever(&moves, "480", "T1"));
    assert!(!whole.asks_ever(&moves, "480", "T2"));
    assert!(q("477-lane", "T9 too?", "").asks("477", "T9"));
    assert_eq!(
        whole.line(),
        "Q1 (urgent; waits on it: F478.T6, S12): go on with 477 T5?\n    owed escalation-check: dispatch it, then make gm-escalated ID=Q1 VERDICT=<KEEP or CUT> REASON=\"<why>\""
    );
    keep(&common, "Q2", "his", None, T0).unwrap();
    assert_eq!(read(&common)[1].line(), "Q2 (urgent): T9 too?");
    assert!(whole.put_in("text\nQ1: shall 477 T5 go on as it is?\n"));
    assert!(!whole.put_in("Still open: Q1.\nmany other words stand on this line"));
    assert_eq!(Level::of("soon"), None);
    assert_eq!(gm_wrote(&common), None);
    std::fs::write(
        common.join("escalation-state.json"),
        format!("{{\"gm_prompt_at\": \"{T0}\"}}"),
    )
    .unwrap();
    assert_eq!(gm_wrote(&common), Some(epoch(T0)));
    drop(d);
}

// Whether a question is due: `asked`, `kept` and `said` in hours from the GM's message at T0 (10 AM his time), the end `now` hours after it.
fn at(level: Level, kept: f64, said: Option<f64>, now: f64, (his, back): (bool, bool)) -> bool {
    let since = epoch(T0);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a time after 1970"
    )]
    let when = |h: f64| karo_os::iso::utc((since + h * 3600.0) as u64);
    let (_d, common) = world("gm-due");
    ask(&common, &new("which?", level), &when(kept)).unwrap();
    keep(&common, "Q1", "his", None, &when(kept)).unwrap();
    if let Some(h) = said {
        say(&common, &["Q1".to_owned()], "m", &when(h)).unwrap();
    }
    let turn = Turn {
        his,
        back,
        since,
        now: since + now * 3600.0,
        back_s: BACK_S,
        urgent_s: URGENT_S,
    };
    due(&read(&common)[0], &turn)
}

// Asserts GM_REVIEW_AFTER_LANDING.said_until_answered and GM_REVIEW_AFTER_LANDING.whole_list_on_return.
#[test]
fn a_question_is_due_by_its_level_the_day_and_his_return() {
    use Level::{Know, Normal, Urgent};
    let (his, back, not) = ((true, false), (true, true), (false, false));
    for level in [Normal, Know] {
        // kept since his message and never said: at any end
        assert!(at(level, 0.1, None, 0.2, not));
        // an older one never said, or last said on an earlier day: in an answer to him alone
        assert!(at(level, -1.0, None, 0.2, his) && !at(level, -1.0, None, 0.2, not));
        assert!(at(level, -30.0, Some(-11.0), 0.2, his));
        // said earlier that day: due on his return alone
        assert!(!at(level, -30.0, Some(-4.0), 0.2, his));
        assert!(at(level, -30.0, Some(-4.0), 0.2, back));
        assert!(!at(level, -30.0, Some(0.1), 0.2, back));
    }
    // an urgent one: in each answer to him, and an hour unsaid while he is about, whoever opened the turn
    assert!(at(Urgent, -5.0, Some(-0.1), 0.2, his));
    assert!(!at(Urgent, -5.0, Some(-0.1), 0.2, not));
    assert!(at(Urgent, -5.0, Some(0.1), 1.2, not));
    assert!(!at(Urgent, -5.0, Some(0.1), 3.5, not));
    assert!(!at(Urgent, -5.0, Some(0.1), 0.2, his));
}
