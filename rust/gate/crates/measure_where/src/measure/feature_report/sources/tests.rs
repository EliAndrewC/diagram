// The report's git and run-log readers over the scratch feature, and the errors they give.

use std::collections::HashSet;

use serde_json::json;

use super::super::tests::{git, put, tree};
use super::*;

// Catches a log's rows counted as lines a session wrote, at any of the paths the logs have had, and a hand-written file taken for a log.
#[test]
fn a_log_is_no_hand_written_file_wherever_it_stood() {
    for log in [
        "dev/run-log/a.txt",
        "docs/records/review-ledger/2026-11.md",
        ".tooling/logs/review-ledger/2026-12.md",
        ".tooling/logs/guard-messages.tsv",
    ] {
        assert!(!by_hand(log), "{log}");
    }
    for file in [
        "docs/records/CLAUDE.md",
        ".tooling/logs-old/a.md",
        "rust/a.rs",
    ] {
        assert!(by_hand(file), "{file}");
    }
}

#[test]
fn the_commits_their_lines_and_their_gates_are_read() {
    let d = tree("measure-sources-git");
    let cs = commits(&d, "901", "", "").unwrap();
    assert_eq!(cs.len(), 2);
    assert_eq!(cs[0].1, "2026-11-01T15:00:15Z");
    assert_eq!(commits(&d, "901", "2026-11-01T09", "").unwrap().len(), 1);
    assert_eq!(commits(&d, "901", "", "2026-11-01T09").unwrap().len(), 1);
    let shas: Vec<&str> = cs.iter().map(|c| c.0.as_str()).collect();
    assert_eq!(diff_lines(&d, &shas).unwrap(), 3);
    let set: HashSet<&str> = shas.iter().copied().collect();
    assert_eq!(gate_sequence(&d, &set, "", "").unwrap().len(), 3);
    assert_eq!(
        gate_sequence(&d, &set, "2026-11-01T08:17", "2026-11-01T08:17:30").unwrap(),
        [("2026-11-01T08:17:00Z".to_owned(), "red".to_owned())]
    );
    let g = gates(&d, &set, "", "").unwrap();
    assert_eq!(g.items().len(), 3);
    assert_eq!(plan_blocks(&d, "901-s", &set).unwrap(), 1);
    // what the run log's reader skips, and what it gives an error on
    put(&d, ".git/karo-records/run-log/bad.json", "not json");
    std::fs::write(d.join(".git/karo-records/run-log/latin.json"), b"\xff").unwrap();
    std::fs::create_dir_all(d.join(".git/karo-records/run-log/dir.json")).unwrap();
    put(
        &d,
        ".git/karo-records/run-log/n.json",
        &json!({"target": "done", "commit": null, "utc": "2026-11-01T08:00:00Z", "result": null})
            .to_string(),
    );
    std::os::unix::fs::symlink(
        d.join(".git/karo-records/run-log/m"),
        d.join(".git/karo-records/run-log/linked"),
    )
    .unwrap();
    assert_eq!(gates(&d, &set, "", "").unwrap().items().len(), 3);
    put(&d, ".git/karo-records/run-log/list.json", "[1]");
    assert!(gates(&d, &set, "", "")
        .unwrap_err()
        .starts_with("AttributeError"));
    // a subject holding a line separator is read as two lines, the second without the three parts asked for
    git(
        &d,
        "2026-11-01T12:00:00Z",
        &[
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "Feature 901 a\u{2028}b",
        ],
    );
    assert!(commits(&d, "901", "", "")
        .unwrap_err()
        .starts_with("ValueError"));
    assert!(commits(&d, "x", "", "").is_err());
}

#[test]
fn the_standalone_tasks_commits_and_ticks_are_read() {
    let d = tree("measure-sources-standalone");
    let text = "---\nid: S2\ntitle: two\ntype: Lane\n---\n\nWhy.\n";
    let own = |f: &str| format!("specs/{f}/standalone-tasks/S2.md");
    put(&d, &own("open"), text);
    git(&d, "2026-11-01T12:00:00Z", &["add", "-A"]);
    git(&d, "2026-11-01T12:00:00Z", &["commit", "-qm", "S2 filed"]);
    std::fs::remove_file(d.join(own("open"))).unwrap();
    put(&d, &own("closed"), text);
    git(&d, "2026-11-01T13:00:00Z", &["add", "-A"]);
    git(&d, "2026-11-01T13:00:00Z", &["commit", "-qm", "S2: done"]);
    let ticks = task_ticks(&d, "standalone-tasks").unwrap();
    assert_eq!(ticks.len(), 1);
    assert_eq!(ticks[0].0, "S2");
    let named = commits(&d, "standalone", "", "").unwrap();
    let subjects: Vec<&str> = named.iter().map(|c| c.2.as_str()).collect();
    assert_eq!(subjects, ["S2: done"]);
}

#[test]
fn the_spec_tasks_and_starts_are_read() {
    let d = tree("measure-sources-tasks");
    // an open task counts by its own file
    let own = |t: &str| format!("specs/open/features/901-s/tasks/F901.{t}.md");
    let text = |t: &str| format!("---\nid: F901.{t}\ntitle: a\ntype: Lane\n---\n");
    put(&d, &own("T02"), &text("T02"));
    let rounds = spec_rounds("- Round 1 (x): CHANGES REQUIRED - a\n- spec-fidelity-verify, amendment 3 round 2 (y): NOT FAITHFUL\n- other\n");
    assert_eq!(rounds.items().len(), 2);
    assert_eq!(
        tasks_done(&d.join("specs/open/features/901-s")).unwrap(),
        (1, 2)
    );
    assert_eq!(tasks_done(&d.join("specs/none")).unwrap(), (0, 0));
    std::fs::write(d.join("specs/open/features/901-s/tasks.md"), b"\xff").unwrap();
    assert!(tasks_done(&d.join("specs/open/features/901-s")).is_err());
    assert_eq!(task_ticks(&d, "901-s").unwrap().len(), 1);
    put(
        &d,
        "specs/open/features/901-s/tasks.md",
        "- [x] T01\n- [x] T02\n",
    );
    std::fs::remove_file(d.join(own("T02"))).unwrap();
    git(&d, "2026-11-01T12:00:00Z", &["commit", "-qam", "901 T02"]);
    assert_eq!(task_ticks(&d, "901-s").unwrap().len(), 2);
    // a task ticked and archived in one write is found in tasks-done.md, and the archive counts as tasks.md does
    put(
        &d,
        "specs/open/features/901-s/tasks.md",
        "- [x] T01\n- [x] T02\n",
    );
    put(&d, &own("T04"), &text("T04"));
    put(&d, "specs/open/features/901-s/tasks-done.md", "- [x] T03\n");
    git(&d, "2026-11-01T13:00:00Z", &["add", "-A"]);
    git(&d, "2026-11-01T13:00:00Z", &["commit", "-qm", "901 T03"]);
    let ticks = task_ticks(&d, "901-s").unwrap();
    assert_eq!(
        ticks.iter().map(|t| t.0.as_str()).collect::<Vec<_>>(),
        ["T01", "T02", "T03"]
    );
    assert_eq!(
        tasks_done(&d.join("specs/open/features/901-s")).unwrap(),
        (3, 4)
    );
    // once the archive is split its parts count too, and a tick that wrote a new part is found there
    let s = d.join("specs/open/features/901-s");
    karo_records::features::archive::fold(&s, true).unwrap();
    git(&d, "2026-11-01T14:00:00Z", &["add", "-A"]);
    git(&d, "2026-11-01T14:00:00Z", &["commit", "-qm", "901 split"]);
    assert_eq!(tasks_done(&s).unwrap(), (3, 4));
    put(
        &d,
        "specs/open/features/901-s/tasks.md",
        "- [x] T01\n- [x] T02\n",
    );
    std::fs::remove_file(d.join(own("T04"))).unwrap();
    put(&d, "specs/open/features/901-s/tasks-done.md", "- [x] T04\n");
    karo_records::features::archive::fold(&s, false).unwrap();
    git(&d, "2026-11-01T15:00:00Z", &["add", "-A"]);
    git(&d, "2026-11-01T15:00:00Z", &["commit", "-qm", "901 T04"]);
    assert_eq!(task_ticks(&d, "901-s").unwrap().len(), 4);
    assert_eq!(tasks_done(&s).unwrap(), (4, 4));
    // a task that is a file of its own ticks as its file moves
    let own = "---\nid: F901.T05\ntitle: five\ntype: Lane\n---\n";
    put(
        &d,
        "specs/open/features/901-s/tasks/closed/F901.T05.md",
        own,
    );
    git(&d, "2026-11-01T16:00:00Z", &["add", "-A"]);
    git(&d, "2026-11-01T16:00:00Z", &["commit", "-qm", "901 T05"]);
    let ticks = task_ticks(&d, "901-s").unwrap();
    assert_eq!(ticks.last().unwrap().0, "T05");
    let starts = task_starts(&d, "901-s").unwrap();
    assert_eq!(
        starts.iter().map(|s| s.0.as_str()).collect::<Vec<_>>(),
        ["T01", "T02", "T03"]
    );
    put(
        &d,
        ".git/task-starts.jsonl",
        &format!(
            "not json\r\n{}\r\n{}\n{}\n",
            json!({"feature": "901-s", "task": "T01", "utc": "2026-11-01T08:00:00Z"}),
            json!({"feature": "901-s", "task": "T01", "utc": "2026-11-01T09:00:00Z"}),
            json!({"feature": "other", "task": "T01"})
        ),
    );
    assert_eq!(task_starts(&d, "901-s").unwrap().len(), 1);
    // a start undone by `make task-unstart` is no start
    put(
        &d,
        ".git/task-starts.jsonl",
        &format!(
            "{}\n{}\n{}\n",
            json!({"feature": "901-s", "task": "T01", "utc": "2026-11-01T08:00:00Z"}),
            json!({"feature": "901-s", "task": "T02", "utc": "2026-11-01T09:00:00Z"}),
            json!({"unstart": {"feature": "901-s", "task": "T02"}, "tree": "/t", "utc": "u"})
        ),
    );
    let live = task_starts(&d, "901-s").unwrap();
    assert_eq!(
        live.iter().map(|s| s.0.as_str()).collect::<Vec<_>>(),
        ["T01"]
    );
    for bad in [
        "[1]",
        r#"{"feature": "901-s", "task": "T1"}"#,
        r#"{"feature": "901-s", "task": "T1", "utc": "x"}"#,
    ] {
        put(&d, ".git/task-starts.jsonl", bad);
        assert!(task_starts(&d, "901-s").is_err(), "{bad}");
    }
    let bare = crate::checks::scratch("measure-sources-bare");
    assert_eq!(task_starts(&bare, "901-s").unwrap(), Vec::new());
}

// A feature moved to the other layout keeps the BLOCKED reviews it was given at its old path, and adds those given at its new one.
#[test]
fn a_moved_features_blocked_reviews_are_read_at_both_paths() {
    let d = tree("measure-sources-moved");
    let when = "2026-11-02T08:00:00Z";
    std::fs::create_dir_all(d.join("specs/closed/features")).unwrap();
    git(
        &d,
        when,
        &[
            "mv",
            "specs/open/features/901-s",
            "specs/closed/features/901-s",
        ],
    );
    put(
        &d,
        "specs/closed/features/901-s/plan-review.json",
        "{\"verdict\": \"BLOCKED\"}",
    );
    git(&d, when, &["add", "-A"]);
    git(&d, when, &["commit", "-q", "-m", "901 T02: moved"]);
    let shas = git(&d, when, &["log", "--format=%H"]);
    let set: HashSet<&str> = shas.split_whitespace().collect();
    assert_eq!(plan_blocks(&d, "901-s", &set).unwrap(), 2);
}

// Catches the report counting the checked-in file's versions of a feature whose reviews are recorded outside git, or a CLEAR round as BLOCKED.
#[test]
fn blocked_reviews_are_counted_from_the_record_outside_git() {
    let d = tree("measure-sources-outside");
    let set = HashSet::new();
    assert_eq!(plan_blocks(&d, "901-s", &set).unwrap(), 0);
    let rows = json!({"block_reviews": [{"verdict": "BLOCKED"}, {"verdict": "CLEAR"}, {"verdict": "BLOCKED"}]});
    put(&d, ".git/karo-plan-reviews/901-s.json", &rows.to_string());
    assert_eq!(plan_blocks(&d, "901-s", &set).unwrap(), 2);
    // and the rounds of closed tasks cut out of the record into its archived parts
    let part = "specs/open/features/901-s/archive/plan-review/001-T1-T2.json";
    put(&d, part, &rows.to_string());
    assert_eq!(plan_blocks(&d, "901-s", &set).unwrap(), 4);
}
