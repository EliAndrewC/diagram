// 451 T101: a landing the mark's task holds lands beside it where each of its tasks is started, its plan section CLEAR and its files
// its own; the push is told so; each reason it cannot is said.

use l7r_gate_core::ci::fixtures::put;

use super::super::tests::{fx, has, Fx, NOTE};
use super::{open_tasks, started_tasks, Group};
use l7r_records::features::touch::{edit_lines, last_changes};

const HELD: &str =
    "T2 two  <- the active task (make task-start), open: hand it in with make builder-done F=449 T=T2\n";

// A file committed on the delta at a time far ahead, so an edit line of 2099-01-01 is in it and one of 2099-12-01 after it.
fn committed(fx: &Fx, rel: &str) {
    put(&fx.root, rel, "x\n");
    for args in [&["add", "-A"][..], &["commit", "-qm", rel]] {
        let ok = std::process::Command::new("git")
            .args(args)
            .current_dir(&fx.root)
            .env("GIT_COMMITTER_DATE", "2099-06-01T00:00:00Z")
            .status()
            .unwrap()
            .success();
        assert!(ok);
    }
}

// A line of the feature's event log: `task` wrote `rel` at `t`, by an edit or (`bash`) a shell write.
fn wrote(fx: &Fx, task: &str, rel: &str, t: &str, bash: bool) {
    let path = format!("{}/{rel}", fx.root.display());
    let line = if bash {
        format!(
            r#"{{"t":"{t}","ev":"PostToolUse","tool":"Bash","cat":"other tool","writes":["{path}"],"task":"{task}"}}"#
        )
    } else {
        format!(
            r#"{{"t":"{t}","ev":"PostToolUse","tool":"Edit","cat":"edit","path":"{path}","task":"{task}"}}"#
        )
    };
    let log = fx.root.join(".git/l7r-events/449-x.jsonl");
    let old = std::fs::read_to_string(&log).unwrap_or_default();
    put(
        &fx.root,
        ".git/l7r-events/449-x.jsonl",
        &format!("{old}{line}\n"),
    );
}

fn started(fx: &Fx, tasks: &[&str]) {
    use std::fmt::Write as _;
    let mut rows = String::new();
    for t in tasks {
        writeln!(
            rows,
            "{{\"feature\": \"449-x\", \"task\": \"{t}\", \"utc\": \"2026-11-21T00:00:00Z\"}}"
        )
        .unwrap();
    }
    put(&fx.root, ".git/task-starts.jsonl", &rows);
}

fn land(fx: &Fx) -> Result<i32, String> {
    fx.land
        .land(&fx.root.join("specs/449-x"), &["T1".to_owned()], NOTE)
}

// The bug T101 fixes: T1, started, CLEAR and its files its own, was refused "held by" T2, the task started after it; now it lands, and
// the push is told the ruling (`L7R_LAND_READY`), since the push asks the mark's hold again.
#[test]
fn a_ready_task_lands_beside_the_mark_s_task_and_the_push_is_told() {
    // Asserts LANDING_TAKES_FINISHED_WORK.ready_beside.
    let fx = fx("ready-beside");
    *fx.answers.holding.borrow_mut() = HELD.to_owned();
    started(&fx, &["T1", "T2"]);
    committed(&fx, "src/t1.rs");
    wrote(&fx, "T1", "src/t1.rs", "2099-01-01T00:00:00Z", false);
    // T2's edit of T1's file after the delta's commit of it, and T2's edit of the sectioned plan.md: neither is in T1's delta
    wrote(&fx, "T2", "src/t1.rs", "2099-12-01T00:00:00Z", false);
    wrote(
        &fx,
        "T2",
        "specs/449-x/plan.md",
        "2099-01-01T00:00:00Z",
        false,
    );
    fx.answer(
        "sync-with-main.sh done",
        "sh",
        "printf 'READY=%s\\n' \"$L7R_LAND_READY\" >> \"$STUB_DIR/log\"\n",
    );
    assert_eq!(land(&fx), Ok(0), "{:?}", fx.said());
    let out = fx.said().0;
    has(&out, "land: T1 ready beside the active task");
    let log = fx.log();
    assert!(log.contains("READY=T1\n"), "{log}");
    let decided = format!("l7r-gate.sh plan decided {} 449-x T1", fx.root.display());
    assert!(log.contains(&decided), "{log}");
}

// Each reason a task cannot land beside the mark's is said with the hold: never started, its section not CLEAR, a delta file holding
// another open task's edit (by an edit or a shell write) - and the push is told nothing where the hold never fired.
#[test]
fn a_task_not_ready_stays_held_and_says_why() {
    // Asserts LANDING_TAKES_FINISHED_WORK.ready_beside.
    let fx = fx("ready-not");
    *fx.answers.holding.borrow_mut() = HELD.to_owned();
    started(&fx, &["T2"]);
    committed(&fx, "src/t2.rs");
    committed(&fx, "src/t2b.rs");
    wrote(&fx, "T2", "src/t2.rs", "2099-01-01T00:00:00Z", false);
    wrote(&fx, "T2", "src/t2b.rs", "2099-01-01T00:00:00Z", true);
    // a write outside the clone names none of its files
    let log = fx.root.join(".git/l7r-events/449-x.jsonl");
    let old = std::fs::read_to_string(&log).unwrap();
    let foreign = r#"{"t":"2099-01-01T00:00:00Z","ev":"PostToolUse","cat":"edit","path":"/elsewhere/src/t2.rs","task":"T2"}"#;
    put(
        &fx.root,
        ".git/l7r-events/449-x.jsonl",
        &format!("{old}{foreign}\n"),
    );
    let decided = format!("l7r-gate.sh plan decided {} 449-x T1", fx.root.display());
    fx.answer(&decided, "rc", "1");
    fx.answer(
        &decided,
        "out",
        "449-x T1: its plan section carries no current CLEAR verdict\n",
    );
    assert_eq!(land(&fx), Ok(2));
    let err = fx.said().1;
    assert!(err.contains("held by T2 two"), "{err}");
    assert!(err.contains("T1 cannot land beside it (451 T101)"), "{err}");
    has(
        &err,
        "T1 was never started in this clone (make task-start F=449 T=T1)",
    );
    has(
        &err,
        "449-x T1: its plan section carries no current CLEAR verdict",
    );
    assert!(err.contains("src/t2.rs in the delta holds T2's edit of 2099-01-01T00:00:00Z, not theirs - land them together (make land F=449 T=\"T1 T2\")"), "{err}");
    has(&err, "src/t2b.rs in the delta holds T2's edit");
    // the held files on the event log, each with the task and time of the edit that holds it (468 T42)
    let held: Vec<serde_json::Value> = std::fs::read_to_string(&log)
        .unwrap()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .filter(|v: &serde_json::Value| v["src"] == "overlap")
        .collect();
    assert_eq!(held.len(), 1, "{held:?}");
    assert_eq!(
        (&held[0]["step"], &held[0]["task"], &held[0]["tasks"]),
        (
            &serde_json::json!("held"),
            &serde_json::json!("T1"),
            &serde_json::json!(["T1"])
        )
    );
    assert_eq!(
        held[0]["held"]["src/t2.rs"],
        serde_json::json!({"task": "T2", "at": "2099-01-01T00:00:00Z"})
    );
    assert_eq!(held[0]["held"]["src/t2b.rs"]["task"], "T2");
    // no hold, no ruling: the push is told nothing
    let quiet = super::super::tests::fx("ready-quiet");
    started(&quiet, &["T1"]);
    assert!(quiet
        .land
        .not_ready(&quiet.root.join("specs/449-x"), &["T1".to_owned()])
        .unwrap()
        .is_empty());
    quiet
        .land
        .export_ready(
            &[Group::one(
                &quiet.root.join("specs/449-x"),
                &["T1".to_owned()],
            )],
            0,
        )
        .unwrap();
    // unstarted since (`make task-unstart`, 451 T359): it is no started task, and cannot land beside one
    let log = quiet.root.join(".git/task-starts.jsonl");
    let undo = "{\"unstart\": {\"feature\": \"449-x\", \"task\": \"T1\"}, \"tree\": \"/t\", \"utc\": \"u\"}\n";
    let rows = std::fs::read_to_string(&log).unwrap();
    put(
        &quiet.root,
        ".git/task-starts.jsonl",
        &format!("{rows}{undo}"),
    );
    let why = quiet
        .land
        .not_ready(&quiet.root.join("specs/449-x"), &["T1".to_owned()])
        .unwrap();
    assert_eq!(
        why,
        ["T1 was never started in this clone (make task-start F=449 T=T1)"]
    );
    assert!(!quiet
        .land
        .exported
        .borrow()
        .iter()
        .any(|(k, _)| k == "L7R_LAND_READY"));
}

// A task started while the gate ran moves the mark: the push asks the ruling again where the first pass made none.
#[test]
fn the_push_asks_the_ruling_again_where_the_mark_moved_while_the_gate_ran() {
    // Asserts LANDING_TAKES_FINISHED_WORK.ready_beside.
    let fx = fx("ready-moved");
    started(&fx, &["T1"]);
    let d = fx.root.join("specs/449-x");
    let tasks = ["T1".to_owned()];
    *fx.answers.holding.borrow_mut() = HELD.to_owned();
    fx.land.export_ready(&[Group::one(&d, &tasks)], 0).unwrap();
    assert!(fx
        .land
        .exported
        .borrow()
        .iter()
        .any(|(k, v)| k == "L7R_LAND_READY" && v == "T1"));
    // ...and a task not ready is not named
    let not = super::super::tests::fx("ready-moved-not");
    *not.answers.holding.borrow_mut() = HELD.to_owned();
    not.land
        .export_ready(&[Group::one(&not.root.join("specs/449-x"), &tasks)], 0)
        .unwrap();
    assert!(!not
        .land
        .exported
        .borrow()
        .iter()
        .any(|(k, _)| k == "L7R_LAND_READY"));
}

// The readings: the starts of one feature, the open task lines, each file's newest commit, and the event lines a ruling reads -
// a fallback line, one with no task, an unreadable time, another feature's log and a line that is no JSON passed over.
#[test]
fn the_readings_take_what_the_ruling_needs_and_pass_over_the_rest() {
    let dir = l7r_gate_core::ci::fixtures::scratch("ready-readings");
    put(&dir, "starts.jsonl", "{\"feature\": \"449-x\", \"task\": \"T1\"}\nnot json\n{\"feature\": \"450-y\", \"task\": \"T2\"}\n{\"feature\": \"449-x\"}\n");
    assert_eq!(
        started_tasks(&dir.join("starts.jsonl"), "449-x")
            .into_iter()
            .collect::<Vec<_>>(),
        ["T1"]
    );
    assert!(started_tasks(&dir.join("none.jsonl"), "449-x").is_empty());
    // a task started twice in a tree and unstarted once (`make task-unstart`, 451 T359) has no mark, and is not started here either;
    // another tree's start of it, and a start made after the undo, stand
    let start = |t: &str, tree: &str| {
        format!("{{\"feature\": \"449-x\", \"task\": \"{t}\", \"tree\": \"{tree}\"}}\n")
    };
    let undo = "{\"unstart\": {\"feature\": \"449-x\", \"task\": \"T1\"}, \"tree\": \"/a\", \"utc\": \"u\"}\n";
    let twice = [start("T1", "/a"), start("T1", "/a"), start("T4", "/a")].concat();
    put(&dir, "undone.jsonl", &format!("{twice}{undo}"));
    let live = |rel: &str| started_tasks(&dir.join(rel), "449-x");
    assert_eq!(live("undone.jsonl").into_iter().collect::<Vec<_>>(), ["T4"]);
    put(
        &dir,
        "other.jsonl",
        &format!("{twice}{}{undo}{}", start("T1", "/b"), start("T5", "/a")),
    );
    assert_eq!(
        live("other.jsonl").into_iter().collect::<Vec<_>>(),
        ["T1", "T4", "T5"]
    );
    let open =
        open_tasks("- [ ] T1 one\n- [x] T2 two\n  - [ ] T3 under\n- [ ] GM review\n- [ ] \n");
    assert_eq!(open.into_iter().collect::<Vec<_>>(), ["T1", "T3"]);
    let changes = last_changes("@20\na.rs\nb.rs\n\n@10\na.rs\n@bad\nc.rs\n");
    assert_eq!(
        (changes["a.rs"], changes["b.rs"], changes["c.rs"]),
        (20, 20, 0)
    );
    let lines = [
        r#"{"t":"2099-01-01T00:00:00Z","ev":"PostToolUse","cat":"edit","path":"/c/a.rs","task":"T1"}"#,
        r#"{"t":"2099-01-01T00:00:00Z","ev":"PostToolUse","cat":"edit","path":"/c/b.rs","task":"T1","fallback":true}"#,
        r#"{"t":"2099-01-01T00:00:00Z","ev":"PostToolUse","cat":"edit","path":"/c/c.rs"}"#,
        r#"{"t":"soon","ev":"PostToolUse","cat":"edit","path":"/c/d.rs","task":"T1"}"#,
        r#"{"t":"2099","ev":"PostToolUse","cat":"edit" not json"#,
        r#"{"t":"2099-01-01T00:00:00Z","ev":"PreToolUse","cat":"edit","path":"/c/e.rs","task":"T1"}"#,
        r#"{"t":"2099-01-01T00:00:00Z","ev":"PostToolUse","cat":"other tool","writes":["/c/f.rs",3],"task":"T2"}"#,
    ];
    put(&dir, "events/449-x.jsonl", &(lines.join("\n") + "\n"));
    put(
        &dir,
        "events/449-x-2.jsonl",
        &(lines[0].replace("a.rs", "g.rs") + "\n"),
    );
    put(
        &dir,
        "events/450-y.jsonl",
        &(lines[0].replace("a.rs", "h.rs") + "\n"),
    );
    put(
        &dir,
        "events/449-x.txt",
        &(lines[0].replace("a.rs", "i.rs") + "\n"),
    );
    let got: Vec<(String, String)> = edit_lines(&dir.join("events"), "449-x")
        .into_iter()
        .map(|(task, _, path)| (task, path))
        .collect();
    let want = [("T1", "/c/g.rs"), ("T1", "/c/a.rs"), ("T2", "/c/f.rs")];
    let want: Vec<(String, String)> = want
        .iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect();
    assert_eq!(got, want);
    assert!(edit_lines(&dir.join("no-events"), "449-x").is_empty());
}

// 468 T02, the incident's shape (449 T244's landing, 2026-11-22): the delta's commit of a file carried only the landing task's hunks,
// another started task's hunks of the same file left uncommitted in the clone - refused by path and time alone. An edit line that
// names the full lines it added and cut (`adds`, `cuts`) holds the file only where the delta's diff adds or cuts one of them; a line
// naming none (an older line, a Write, a shell write) holds it as before.
#[test]
fn a_file_whose_committed_hunks_are_the_landing_tasks_own_lands_beside_anothers_uncommitted_edit() {
    // Asserts LANDING_TAKES_FINISHED_WORK.ready_beside.
    let digest = |s: &str| l7r_base::sha1::hex(s.as_bytes())[..12].to_owned();
    let fx = fx("ready-own-hunks");
    *fx.answers.holding.borrow_mut() = HELD.to_owned();
    started(&fx, &["T1", "T2"]);
    // T1's help line committed on the delta in place of the old one; T2's ruff line made before the commit, left in the clone uncommitted
    put(&fx.root, "Makefile", "base\nold help\n");
    for args in [&["add", "-A"][..], &["commit", "-qm", "base"]] {
        assert!(std::process::Command::new("git")
            .args(args)
            .current_dir(&fx.root)
            .env("GIT_COMMITTER_DATE", "2098-06-01T00:00:00Z")
            .status()
            .unwrap()
            .success());
    }
    // the base landed: the delta's read fetches origin, so a moved remote ref alone would be put back
    let ok = std::process::Command::new("git")
        .args(["push", "-q", "origin", "HEAD:main"])
        .current_dir(&fx.root)
        .status()
        .unwrap()
        .success();
    assert!(ok);
    put(&fx.root, "Makefile", "base\nhelp: T1's line\n");
    for args in [&["add", "-A"][..], &["commit", "-qm", "T1 help"]] {
        assert!(std::process::Command::new("git")
            .args(args)
            .current_dir(&fx.root)
            .env("GIT_COMMITTER_DATE", "2099-06-01T00:00:00Z")
            .status()
            .unwrap()
            .success());
    }
    put(&fx.root, "Makefile", "ruff: T2's line\nhelp: T1's line\n");
    let path = format!("{}/Makefile", fx.root.display());
    let edit = |task: &str, adds: &[&str], cuts: &[&str]| {
        let list = |l: &[&str]| {
            l.iter()
                .map(|s| format!("\"{}\"", digest(s)))
                .collect::<Vec<_>>()
                .join(",")
        };
        format!(
            r#"{{"t":"2099-01-01T00:00:00Z","ev":"PostToolUse","tool":"Edit","cat":"edit","path":"{path}","task":"{task}","adds":[{}],"cuts":[{}]}}"#,
            list(adds),
            list(cuts)
        )
    };
    let log = |lines: &[String]| {
        put(
            &fx.root,
            ".git/l7r-events/449-x.jsonl",
            &(lines.join("\n") + "\n"),
        );
    };
    let d = fx.root.join("specs/449-x");
    let ask = || fx.land.not_ready(&d, &["T1".to_owned()]).unwrap();
    log(&[
        edit("T1", &["help: T1's line"], &[]),
        edit("T2", &["ruff: T2's line"], &["base"]),
    ]);
    let why = ask();
    assert!(!why.join("\n").contains("Makefile"), "{why:?}");
    // T2's added line committed on the delta: it holds the file
    log(&[edit("T2", &["help: T1's line"], &[])]);
    assert!(ask()
        .iter()
        .any(|w| w.contains("Makefile in the delta holds T2's edit")));
    // T2's cut line cut on the delta: it holds the file
    log(&[edit("T2", &["nowhere"], &["old help"])]);
    assert!(ask()
        .iter()
        .any(|w| w.contains("Makefile in the delta holds T2's edit")));
    // a line naming no lines (older, a Write, a shell write): held as before
    log(&[format!(
        r#"{{"t":"2099-01-01T00:00:00Z","ev":"PostToolUse","tool":"Edit","cat":"edit","path":"{path}","task":"T2"}}"#
    )]);
    assert!(ask()
        .iter()
        .any(|w| w.contains("Makefile in the delta holds T2's edit")));
}

// 489 T27 (plan D10): a task in flight across a move keeps its claims - its edits, logged under its old feature's slug and old id
// (`300-old` T9, the map moving it to 449 T2), hold a delta file as the moved task's own.
#[test]
fn an_edit_logged_under_a_moved_task_s_old_slug_holds_its_file() {
    // Asserts LANDING_TAKES_FINISHED_WORK.ready_beside.
    let fx = fx("ready-moved");
    *fx.answers.holding.borrow_mut() = HELD.to_owned();
    started(&fx, &["T1", "T2"]);
    committed(&fx, "src/t2.rs");
    put(
        &fx.root,
        l7r_records::features::moved::MAP,
        "300 T9\t449 T2\t2026-12-17\n",
    );
    let path = format!("{}/src/t2.rs", fx.root.display());
    let line = format!(
        r#"{{"t":"2099-01-01T00:00:00Z","ev":"PostToolUse","tool":"Edit","cat":"edit","path":"{path}","task":"T9"}}"#
    );
    put(
        &fx.root,
        ".git/l7r-events/300-old.jsonl",
        &format!("{line}\n"),
    );
    assert_eq!(land(&fx), Ok(2));
    let err = fx.said().1;
    let want = "src/t2.rs in the delta holds T2's edit of 2099-01-01T00:00:00Z";
    assert!(err.contains(want), "{err}");
}
