// The marks' store, their form, their evidence and what the two commands print.

use std::path::Path;

use serde_json::{json, Value};

use super::super::tests::{dir, put, sh};
use super::*;

const NOW: &str = "2027-01-01T00:00:00Z";

// A repository's tree with three notes, one decision, one list and one tool.
fn world(name: &str) -> karo_os::tempdir::Held<std::path::PathBuf> {
    let d = dir(name);
    let row = |n: usize| {
        format!("{{\"id\": \"RN-00{n}\", \"source\": \"docs/process/reviewer-notes.md\", \"anchor\": \"a\"}}\n")
    };
    put(
        &d,
        "docs/process/coverage.jsonl",
        &(1..=3).map(row).collect::<String>(),
    );
    put(
        &d,
        "docs/process/SOME_RULE/CLAUDE.md",
        "The decision\n\n- `the_rule`: it holds.\n",
    );
    put(
        &d,
        "docs/process/SOME_RULE/history.md",
        "Mentions RN-002 alone.\n",
    );
    put(
        &d,
        "docs/process/question-lists/checks.md",
        "## 5. Does it?\n\n- **From**: RN-003.\n",
    );
    put(&d, "rust/tool.rs", "// a tool\n");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    d
}

fn words(line: &str) -> Vec<String> {
    line.split('|')
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

// `note-mark` with its options, `|` between two words.
fn mark(d: &Path, line: &str) -> crate::Reply {
    set::cli(&words(line), d)
}

fn marks(d: &Path, line: &str) -> crate::Reply {
    show::cli(&words(line), d)
}

fn store(d: &Path) -> Store {
    Store::read(&d.join(".git"))
}

// A batch file's line.
fn line(note: &str, minute: usize, rest: &str) -> String {
    format!("{{\"note\": \"{note}\", \"by\": \"T01\", \"utc\": \"2026-12-25T20:{minute:02}:00Z\", {rest}}}\n")
}
const FULL: &str = "\"state\": \"full\", \"evidence\": [\"SOME_RULE.the_rule\"]";
const PARTLY: &str = "\"state\": \"partly\", \"evidence\": [\"checks.md#5\"], \"left\": \"half\"";

// Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
#[test]
fn a_mark_is_added_and_the_last_one_counts() {
    let d = world("marks-set");
    let got = mark(
        &d,
        "--note|RN-001|--state|full|--evidence|SOME_RULE.the_rule, rust/tool.rs|--by|530 T09",
    );
    assert_eq!(got.code, 0, "{got:?}");
    assert!(got.stdout.starts_with("RN-001: full (by 530 T09, "),);
    let first = store(&d).marks[0].clone();
    assert_eq!(
        first["evidence"],
        json!(["SOME_RULE.the_rule", "rust/tool.rs"])
    );
    // a note addressed whole is taken back only with a reason
    let bare = "--note|RN-001|--state|partly|--evidence|checks.md#5|--left|half|--by|t";
    let got = mark(&d, bare);
    assert!(
        got.code == 1
            && got
                .stderr
                .contains("it was full and would be partly with no why"),
    );
    assert_eq!(store(&d).marks.len(), 1);
    assert_eq!(mark(&d, &format!("{bare}|--why|read again")).code, 0);
    let now = store(&d);
    assert_eq!(
        (text(now.last("RN-001").unwrap(), "state"), &now.marks[0]),
        ("partly", &first)
    );
    assert!(now.last("RN-002").is_none());
}

// Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
#[test]
fn an_undo_writes_the_mark_before_again_and_keeps_the_undone_line() {
    let d = world("marks-undo");
    mark(&d, "--note|RN-001|--state|no-ask|--why|a record|--by|a");
    let alone = mark(&d, "--undo|RN-001|--why|wrong|--by|b");
    assert!(alone
        .stderr
        .contains("RN-001 has 1 mark(s): there is none before"),);
    mark(&d, "--note|RN-001|--state|waits|--on|reviewer|--by|a");
    let bare = mark(&d, "--undo|RN-001|--by|b");
    assert!(bare.stderr.contains("UNDO= needs WHY="), "{bare:?}");
    let got = mark(&d, "--undo|RN-001|--why|it waits on nothing|--by|b");
    assert_eq!(got.code, 0, "{got:?}");
    let all = store(&d);
    let states: Vec<&str> = all.marks.iter().map(|m| text(m, "state")).collect();
    assert_eq!(states, ["no-ask", "waits", "no-ask"]);
    let last = all.last("RN-001").unwrap();
    // its own why is kept beside the undo's
    assert_eq!(
        (text(last, "why"), text(last, "undone"), text(last, "by")),
        ("a record", "it waits on nothing", "b")
    );
}

// Two writers at once: each line lands whole. Catches a store rewritten from what one of them had read.
// Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
#[test]
fn two_writers_at_once_both_land() {
    let d = world("marks-two");
    std::thread::scope(|s| {
        for by in ["a", "b"] {
            let d = &d;
            s.spawn(move || {
                for n in 1..=3 {
                    let got = mark(
                        d,
                        &format!("--note|RN-00{n}|--state|waits|--on|S12|--by|{by}"),
                    );
                    assert_eq!(got.code, 0, "{got:?}");
                }
            });
        }
    });
    let all = store(&d);
    assert_eq!((all.marks.len(), all.unread), (6, 0));
}

// Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
#[test]
fn a_line_cut_short_is_passed_over_and_the_next_stands_on_its_own() {
    let d = world("marks-torn");
    put(
        &d,
        ".git/karo-note-marks/marks.jsonl",
        "[1]\n{\"note\": \"RN-0",
    );
    assert_eq!(
        mark(&d, "--note|RN-001|--state|waits|--on|reviewer|--by|a").code,
        0
    );
    let all = store(&d);
    assert_eq!((all.marks.len(), all.unread), (1, 2));
    assert!(marks(&d, "")
        .stdout
        .contains("2 line(s) of the store could not be read"));
    // a letter of two bytes cut after its first
    let at = path(&d.join(".git"));
    let cut = [&std::fs::read(&at).unwrap()[..], b"{\"note\": \"\xc3"].concat();
    std::fs::write(&at, cut).unwrap();
    let all = store(&d);
    assert_eq!((all.marks.len(), all.unread), (1, 3));
}

// Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
#[test]
fn a_store_that_cannot_be_written_or_locked_says_so() {
    let d = world("marks-shut");
    let waits = "--note|RN-001|--state|waits|--on|reviewer|--by|a";
    std::fs::create_dir_all(d.join(".git/karo-note-marks/marks.jsonl")).unwrap();
    assert!(mark(&d, waits)
        .stderr
        .contains("marks.jsonl cannot be written"));
    let e = world("marks-shut-dir");
    put(&e, ".git/karo-note-marks", "a file");
    assert!(mark(&e, waits)
        .stderr
        .contains("marks.jsonl cannot be written"));
}

// The batch files: oldest first over all of them, a second taking of one adding nothing.
// Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
#[test]
fn files_are_taken_oldest_first_and_twice_adds_nothing() {
    let d = world("marks-take");
    put(
        &d,
        "late.jsonl",
        &(line("RN-001", 30, FULL) + "\n" + &line("RN-002", 5, PARTLY)),
    );
    put(&d, "early.jsonl", &line("RN-001", 10, PARTLY));
    let take = format!("--take|{0}/late.jsonl {0}/early.jsonl", d.display());
    let got = mark(&d, &take);
    assert_eq!(got.code, 0, "{got:?}");
    assert!(got
        .stdout
        .contains("late.jsonl: 2 mark(s) taken in, 0 passed over"),);
    let utc: Vec<String> = store(&d)
        .marks
        .iter()
        .map(|m| text(m, "utc")[14..16].to_owned())
        .collect();
    assert_eq!(utc, ["05", "10", "30"]);
    let again = mark(&d, &take);
    assert_eq!(again.code, 0);
    assert!(again
        .stdout
        .contains("late.jsonl: 0 mark(s) taken in, 2 passed over"),);
    assert_eq!(store(&d).marks.len(), 3);
}

// Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
#[test]
fn a_file_with_one_bad_line_is_refused_whole_and_the_others_go_in() {
    let d = world("marks-bad");
    put(
        &d,
        "bad.jsonl",
        &(line("RN-001", 1, FULL) + "no json\n" + &line("RN-009", 2, FULL)),
    );
    put(&d, "good.jsonl", &line("RN-002", 3, FULL));
    // a note taken back with no reason, after another file's mark of it
    put(
        &d,
        "lost.jsonl",
        &(line("RN-003", 3, FULL) + &line("RN-002", 4, PARTLY)),
    );
    let at = |f: &str| format!("{}/{f}", d.display());
    let got = mark(
        &d,
        &format!(
            "--take|{},{},{},{}",
            at("bad.jsonl"),
            at("good.jsonl"),
            at("lost.jsonl"),
            at("none.jsonl")
        ),
    );
    assert_eq!(got.code, 1);
    for want in [
        "bad.jsonl:2: not one JSON object",
        "bad.jsonl:3: `RN-009` is no note",
        "lost.jsonl:2: RN-002: it was full and would be partly with no why",
        "none.jsonl: it cannot be read",
    ] {
        assert!(got.stderr.contains(want), "{want}\n{}", got.stderr);
    }
    assert!(got.stdout.contains("good.jsonl: 1 mark(s)") && !got.stdout.contains("bad.jsonl"));
    let kept: Vec<String> = store(&d)
        .marks
        .iter()
        .map(|m| text(m, "note").to_owned())
        .collect();
    assert_eq!(kept, ["RN-002"]);
}

fn wrong(mark: &Value) -> String {
    let notes = ["RN-001".to_owned(), "RN-002".to_owned()].into();
    let find = |w: &str| {
        if w == "gone.md" {
            Err("gone.md: no such file".to_owned())
        } else {
            Ok(())
        }
    };
    form::problems(
        mark,
        &form::Against {
            notes: &notes,
            now: NOW,
            find: &find,
        },
    )
    .join("; ")
}

fn of(state: &str, more: &Value) -> Value {
    let mut m = json!({"note": "RN-001", "state": state, "by": "t", "utc": "2026-12-25T20:36:12Z"});
    for (k, v) in more.as_object().unwrap() {
        m[k] = v.clone();
    }
    m
}

// Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
#[test]
fn each_state_asks_what_it_needs_and_passes_with_it() {
    let good = [
        of("full", &json!({"evidence": ["a"]})),
        of(
            "unmeasured",
            &json!({"evidence": ["a"], "figure": "none known"}),
        ),
        of(
            "partly",
            &json!({"evidence": ["a"], "left": "l", "as": "text", "touches": ["f"]}),
        ),
        of("not-begun", &json!({"as": "tool", "touches": ["f"]})),
        of("not-begun", &json!({"why": "w"})),
        of("overtaken", &json!({"by_note": "RN-002", "quote": "q"})),
        of("overtaken", &json!({"by_note": "a.md", "quote": "q"})),
        of("no-ask", &json!({"why": "w", "carried_by": "RN-002"})),
        of("no-ask", &json!({"why": "w", "evidence": []})),
    ];
    for m in &good {
        assert_eq!(wrong(m), "", "{m}");
    }
    for on in [
        "reviewer",
        "GM: which?",
        "F529 FR-007",
        "F528.T12",
        "F528.T12a",
        "S123",
        "S123a",
    ] {
        assert_eq!(wrong(&of("waits", &json!({"on": on}))), "", "{on}");
    }
    for on in ["later", "GM: ", "F529", "F529 T07", "F.T1", "S", "S1xy"] {
        let got = wrong(&of("waits", &json!({"on": on})));
        assert!(got.contains("names nothing to wait on"), "{on}: {got}");
    }
}

// Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
#[test]
fn what_is_missing_or_unknown_in_a_mark_is_named() {
    let e = json!({"evidence": ["a"]});
    let cases = [
        (of("full", &json!({})), "full needs evidence"),
        (of("unmeasured", &e), "unmeasured needs figure"),
        (of("partly", &e), "partly needs left"),
        (of("not-begun", &json!({})), "not-begun needs why"),
        (of("waits", &json!({})), "waits needs on"),
        (of("overtaken", &json!({})), "overtaken needs quote"),
        (of("no-ask", &json!({})), "no-ask needs why"),
        (of("done", &e), "state `done` is none of full, unmeasured"),
        (of("full", &json!({"evidence": []})), "full needs evidence"),
        (
            of("full", &json!({"evidence": "checks.md#5"})),
            "evidence is no list of words",
        ),
        (
            of("full", &json!({"evidence": ["gone.md"]})),
            "gone.md: no such file",
        ),
        (
            of("not-begun", &json!({"as": "tool"})),
            "as and touches go together",
        ),
        (
            of("not-begun", &json!({"as": "hook", "touches": ["f"]})),
            "as `hook` is none of",
        ),
        (
            of("overtaken", &json!({"by_note": "gone.md", "quote": "q"})),
            "by_note is no note, and no file",
        ),
        (
            of("no-ask", &json!({"why": "w", "carried_by": "RN-9"})),
            "carried_by `RN-9` is no note",
        ),
        (of("no-ask", &json!({"why": " "})), "why is no text"),
        (
            of("no-ask", &json!({"why": "w", "whys": "w"})),
            "whys is no field of a mark",
        ),
        (
            of("no-ask", &json!({"why": "w", "utc": "2026-12-25 20:36"})),
            "is no time such as",
        ),
        (
            of(
                "no-ask",
                &json!({"why": "w", "utc": "2027-01-01T00:00:01Z"}),
            ),
            "later than now",
        ),
    ];
    for (m, want) in &cases {
        let got = wrong(m);
        assert!(got.contains(want), "{want}\n{got}");
    }
    assert!(wrong(&json!({"note": "RN-001"})).contains("no by"));
}

// Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
#[test]
fn evidence_is_found_by_its_form_or_said_missing() {
    let d = world("marks-evidence");
    let find = |w: &str| evidence::find(&d, w);
    let decision = Ok(evidence::Evidence::Decision("SOME_RULE".to_owned()));
    assert_eq!(
        (find("SOME_RULE.the_rule"), find("SOME_RULE")),
        (decision.clone(), decision)
    );
    let list = Ok(evidence::Evidence::List("checks.md".to_owned()));
    for word in [
        "checks.md#5",
        "docs/process/question-lists/checks.md#5",
        "docs/process/question-lists/checks.md",
    ] {
        assert_eq!(find(word), list, "{word}");
    }
    assert_eq!(
        find("rust/tool.rs"),
        Ok(evidence::Evidence::File("rust/tool.rs".to_owned()))
    );
    for (word, want) in [
        ("NO_SUCH.rule", "no decision docs/process/NO_SUCH/"),
        ("SOME_RULE.other", "states no rule `other`"),
        ("checks.md#6", "has no question 6"),
        ("none.md#1", "no list docs/process/question-lists/none.md"),
    ] {
        assert!(find(word).unwrap_err().contains(want), "{word}");
    }
}

// Asserts REVIEWER_NOTE_NEVER_LOST.pointer_names_the_note.
#[test]
fn the_counts_add_up_and_each_missing_half_is_named() {
    let d = world("marks-show");
    let before = marks(&d, "");
    assert!(before
        .stdout
        .contains("not begun (not-begun): 3, 3 of them with no mark\n  RN-001 RN-002 RN-003\n"),);
    mark(
        &d,
        "--note|RN-001|--state|full|--evidence|SOME_RULE.the_rule rust/tool.rs|--by|t",
    );
    mark(
        &d,
        "--note|RN-002|--state|partly|--evidence|checks.md#5|--left|half|--by|t",
    );
    // a mention is no pointer; the words are, across a line's end, and with a rule named
    put(
        &d,
        "docs/process/SOME_RULE/history.md",
        "Mentions RN-001. Answers RN-001, or so.\n",
    );
    let got = marks(&d, "").stdout;
    assert!(
        got.starts_with("note-marks: 3 notes\n")
            && got.contains("addressed in full (full): 1\n  RN-001\n"),
    );
    assert!(got.contains("one half missing: 2\n"), "{got}");
    assert!(got.contains("RN-001 (full) is not named in docs/process/SOME_RULE/history.md\n"),);
    assert!(
        got.contains("RN-002 (partly) is not named in docs/process/question-lists/checks.md\n"),
    );
    put(
        &d,
        "docs/process/SOME_RULE/history.md",
        "Answers\n  RN-001 with `the_rule`. Answers RN-003 with `the_rule`.\n",
    );
    put(
        &d,
        "docs/process/question-lists/checks.md",
        "## 5. Does it?\n- **From**: Answers RN-002.\n",
    );
    let got = marks(&d, "").stdout;
    assert!(got.contains("one half missing: 1\n"), "{got}");
    assert!(got.contains(
        "SOME_RULE/history.md says it answers RN-003, whose mark (no mark) does not name it"
    ),);
    assert!(got.contains("rulings on the 1 addressed: CAPTURED 0, PARTIAL 0, MISSED 0, not judged since their mark 1"), "{got}");
    // a decision taken out from under a mark is said
    std::fs::remove_file(d.join("docs/process/SOME_RULE/CLAUDE.md")).unwrap();
    assert!(marks(&d, "")
        .stdout
        .contains("RN-001 (full) rests on what is gone: SOME_RULE.the_rule"));
}

// It would catch a note left waiting on finished work, which 13 did on 2026-12-27: a task or a feature closed is named with its file, one
// that is not there with why, and an open one, the reviewer and a question for the GM are not named; nor is a mark that no longer counts.
// Asserts REVIEWER_NOTE_NEVER_LOST.pointer_names_the_note.
#[test]
fn a_wait_on_closed_work_is_named_and_one_on_open_work_is_not() {
    let d = world("marks-waits");
    let open = "specs/open/features/8-open/tasks";
    for file in [
        "specs/open/standalone-tasks/S1.md".to_owned(),
        "specs/closed/standalone-tasks/S2.md".to_owned(),
        "specs/open/features/8-open/spec.md".to_owned(),
        format!("{open}/F8.T1.md"),
        format!("{open}/closed/F8.T2.md"),
        "specs/closed/features/9-done/spec.md".to_owned(),
    ] {
        put(&d, &file, "# a file\n");
    }
    let said = |on: &str| {
        let set = mark(&d, &format!("--note|RN-001|--state|waits|--on|{on}|--by|t"));
        assert_eq!(set.code, 0, "{set:?}");
        let got = marks(&d, "").stdout;
        let (_, after) = got.split_once("\nwaits on closed work").unwrap();
        after.split_once(": ").unwrap().1.to_owned()
    };
    for on in ["reviewer", "GM: is it kept?", "S1", "F8.T1", "F8 FR-001"] {
        assert_eq!(said(on), "0\n", "{on}");
    }
    let closed = [
        ("S2", "specs/closed/standalone-tasks/S2.md"),
        ("F8.T2", "specs/open/features/8-open/tasks/closed/F8.T2.md"),
        ("F9 FR-012", "specs/closed/features/9-done"),
    ];
    for (on, path) in closed {
        let want = format!("1\n  RN-001 waits on {on}, which is closed: {path}\n");
        assert_eq!(said(on), want);
    }
    for on in ["S3", "F8.T3", "F7 FR-001"] {
        let got = said(on);
        let want = format!("1\n  RN-001 waits on {on}, which is not found: no ");
        assert!(got.starts_with(&want), "{got}");
    }
    // marked again, it waits no more
    let again = "--note|RN-001|--state|partly|--evidence|checks.md#5|--left|half|--by|t";
    assert_eq!(mark(&d, again).code, 0);
    assert!(marks(&d, "").stdout.contains("by make note-mark: 0\n"));
}

// It would catch a pointer lost to the list once its entry is rolled over: a mark whose decision points back from a part of its
// history lacks no half, a part's pointer that no mark matches is named by the part's own path, and only the `.md` parts count.
// Asserts REVIEWER_NOTE_NEVER_LOST.pointer_names_the_note.
#[test]
fn a_pointer_in_a_part_of_a_history_counts_as_its_decisions() {
    let d = world("marks-parts");
    for note in ["RN-001", "RN-002"] {
        let full = format!("--note|{note}|--state|full|--evidence|SOME_RULE.the_rule|--by|t");
        assert_eq!(mark(&d, &full).code, 0);
    }
    let own = "docs/process/SOME_RULE/history";
    let points = |n: usize| format!("Answers\n  RN-00{n} with `the_rule`.\n");
    put(&d, &format!("{own}/01.md"), &points(1));
    put(&d, &format!("{own}/02.md"), &points(3));
    put(&d, &format!("{own}/02.md.orig"), &points(2));
    let got = marks(&d, "").stdout;
    assert!(got.contains("one half missing: 2\n"), "{got}");
    assert!(got.contains(&format!("RN-002 (full) is not named in {own}.md\n")));
    assert!(got.contains(&format!("{own}/02.md says it answers RN-003, whose mark")));
    // the newest entries, in history.md itself, are read beside the parts
    put(&d, &format!("{own}.md"), &points(2));
    let got = marks(&d, "").stdout;
    assert!(got.contains("one half missing: 1\n"), "{got}");
}

// Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
#[test]
fn a_ruling_counts_for_the_mark_it_judged_and_a_note_shows_its_history() {
    let d = world("marks-ruled");
    let ruling = |minute: usize, said: &str| {
        format!("{{\"kind\": \"ruling\", \"note\": \"RN-001\", \"ruling\": \"{said}\", \"by\": \"note-mark-check\", \"utc\": \"2026-12-25T21:00:00Z\", \"mark\": \"2026-12-25T20:{minute:02}:00Z\"}}\n")
    };
    let all = line("RN-001", 1, FULL) + &ruling(1, "MISSED") + &line("RN-001", 2, FULL);
    let put_store = |t: &str| put(&d, ".git/karo-note-marks/marks.jsonl", t);
    put_store(&all);
    assert!(marks(&d, "")
        .stdout
        .contains("MISSED 0, not judged since their mark 1"));
    put_store(&(all + &ruling(2, "PARTIAL")));
    assert!(marks(&d, "")
        .stdout
        .contains("PARTIAL 1 (RN-001), MISSED 0, not judged since their mark 0"));
    let one = marks(&d, "--note|RN-001").stdout;
    assert!(one.starts_with("note-marks: RN-001, 4 line(s)"), "{one}");
    assert!(one.contains("\n2026-12-25T20:01:00Z full by T01\n  evidence: SOME_RULE.the_rule\n"),);
    assert!(one.contains("Z MISSED by note-mark-check\n"), "{one}");
}

// Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
#[test]
fn a_command_out_of_form_is_refused() {
    let d = world("marks-usage");
    for line in [
        "",
        "--note",
        "--note|RN-001|--undo|RN-001",
        "--nope|x",
        "note|RN-001",
    ] {
        assert_eq!(mark(&d, line).code, 2, "{line}");
    }
    assert_eq!(marks(&d, "--state|full").code, 2);
    assert!(marks(&d, "--note|RN-777")
        .stderr
        .contains("RN-777 is no note"));
    let waits = "--note|RN-001|--state|waits|--on|reviewer";
    assert!(mark(&d, waits).stderr.contains("no task holds this tree"));
    // the task that holds the tree sets it where nobody is named
    let held = json!({"trees": [{"tree": *d, "feature": "530", "tasks": ["T09"], "since": "2026-12-27T00:00:00Z"}]});
    put(&d, ".git/builder-pool.json", &held.to_string());
    assert!(mark(&d, waits).stdout.contains("(by 530 T09, "));
    std::fs::remove_file(d.join("docs/process/coverage.jsonl")).unwrap();
    for got in [mark(&d, waits), marks(&d, "")] {
        assert!(got.stderr.contains("coverage.jsonl cannot be read"),);
    }
    let outside = dir("marks-outside");
    for got in [mark(&outside, waits), marks(&outside, "")] {
        assert!(got.stderr.contains("is in no git repository"), "{got:?}");
    }
}

// The tests kept on the real program, each saying why no value stands in for it.
mod e2e {
    use super::*;

    // on real `git`: a commit by its hash, and a file followed through the commits that moved it
    // Asserts REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store.
    #[test]
    fn a_commit_is_found_and_a_moved_file_followed() {
        let d = dir("marks-moved");
        put(&d, "a.md", "one\ntwo\nthree\n");
        put(&d, "out.md", "taken out, and nothing like it added\n");
        let commit = "git add -A && git -c user.email=a@b -c user.name=a commit -qm";
        sh(&d, &format!("git init -q . && {commit} one && git mv a.md b.md && {commit} two && mkdir c && git mv b.md c/d.md && git rm -q out.md && {commit} three"));
        let find = |w: &str| evidence::find(&d, w);
        assert_eq!(
            find("a.md"),
            Ok(evidence::Evidence::File("c/d.md".to_owned()))
        );
        for gone in ["out.md", "never.md"] {
            assert!(find(gone).unwrap_err().contains("no such file"), "{gone}");
        }
        let id = super::super::super::git(&d, &["rev-parse", "HEAD"]).unwrap();
        assert_eq!(
            find(&id[..10]),
            Ok(evidence::Evidence::Commit(id[..10].to_owned()))
        );
        assert!(find("0123456789")
            .unwrap_err()
            .contains("no commit of that hash"));
    }
}
