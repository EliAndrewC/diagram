// `make guard-log` lists the firings an audit starts from.

use std::path::Path;

use serde_json::{json, Value};

use super::cli;

fn log(rows: &[Value]) -> l7r_os::tempdir::TempDir {
    let dir = crate::checks::scratch("guard-log");
    for (n, r) in rows.iter().enumerate() {
        std::fs::write(dir.join(format!("{n}.json")), r.to_string()).unwrap();
    }
    std::fs::write(dir.join("broken.json"), "x").unwrap();
    dir
}

fn rows() -> Vec<Value> {
    vec![
        json!({"utc": "2026-09-05T10:00:00.1", "guard": "old", "event": "blocked", "detail": "cat > /tmp/x"}),
        json!({"utc": "2026-09-07T10:00:00", "guard": "main-tree", "event": "blocked", "rule": "named-main", "session_name": "diagram-hooks", "cwd": "/diagram/.clones/diagram-hooks", "command": "git push"}),
        json!({"utc": "2026-09-07T11:00:00", "guard": "main-tree", "event": "rewrote", "rule": "moved-to-clone", "session_name": "x", "cwd": "/diagram", "tool": "Bash", "command": "ls\n# second line", "context": {"verdict": "rewrite"}}),
        json!({"utc": "2026-09-08T10:00:00", "guard": "batching", "event": "reminded", "session": "0123456789abcdef", "command": "y"}),
    ]
}

fn ask(dir: &Path, words: &[&str]) -> crate::Reply {
    let mut owned: Vec<String> = vec!["--dir".to_owned(), dir.display().to_string()];
    owned.extend(words.iter().map(|s| (*s).to_owned()));
    cli(&owned, Path::new("/nonexistent"))
}

fn last(r: &crate::Reply) -> String {
    r.stdout.trim().lines().last().unwrap().to_owned()
}

// Asserts GUARD_FIRINGS_LOGGED.census_rates.
#[test]
fn lists_every_firing_with_name_cwd_and_the_first_line() {
    let got = ask(&log(&rows()), &[]);
    let lines: Vec<&str> = got.stdout.lines().collect();
    assert_eq!(*lines.last().unwrap(), "4 firing(s)");
    assert!(lines[0].contains("unknown") && lines[0].contains("cat > /tmp/x"));
    assert!(
        lines[1].contains("diagram-hooks")
            && lines[1].contains("blocked/named-main")
            && lines[1].contains("/diagram/.clones/diagram-hooks")
    );
    assert!(lines[2].contains("rewrote/moved-to-clone") && !lines[2].contains("# second line"));
    assert!(lines[3].contains("01234567") && !lines[3].contains("0123456789abcdef"));
}

// Asserts GUARD_FIRINGS_LOGGED.census_rates.
#[test]
fn filters_by_guard_since_and_event() {
    let d = log(&rows());
    assert_eq!(last(&ask(&d, &["--guard", "batching"])), "1 firing(s)");
    assert_eq!(last(&ask(&d, &["--since", "2026-09-07"])), "3 firing(s)");
    assert_eq!(last(&ask(&d, &["--event", "rewrote"])), "1 firing(s)");
    assert_eq!(
        last(&ask(
            &d,
            &[
                "--guard",
                "main-tree",
                "--event",
                "blocked",
                "--since",
                "2026-09-07"
            ]
        )),
        "1 firing(s)"
    );
    assert_eq!(
        ask(&d, &["--guard", "nothing"]).stdout.trim(),
        "(no matching firings)"
    );
    assert_eq!(ask(&d, &["--event", "nope"]).code, 2);
    // a pass is listed apart, never among the escapes
    let row = |event: &str| json!({"utc": "2026-09-09", "guard": "coordinator", "event": event, "detail": "x"});
    let d = log(&[row("passed"), row("escaped"), row("passed")]);
    assert_eq!(last(&ask(&d, &["--event", "escaped"])), "1 firing(s)");
    assert_eq!(last(&ask(&d, &["--event", "passed"])), "2 firing(s)");
}

// Catches a rule counted with another's firings, a session's spaced name read as a column, and a share of none that is no number.
// Asserts GUARD_FIRINGS_LOGGED.census_rates.
#[test]
fn a_rule_is_counted_alone_and_for_each_hundred_of_another() {
    let row = |rule: &str| json!({"utc": "2026-09-09T10:00:00", "session_name": "a b", "guard": "last-run", "event": "reminded", "rule": rule, "command": "z y/x"});
    let d = log(&[
        row("read"),
        row("answered"),
        row("answered"),
        row("answered"),
    ]);
    let count =
        |words: &[&str]| ask(&d, &[&["--guard", "last-run", "--count"], words].concat()).stdout;
    assert_eq!(count(&["answered"]), "3 firing(s) of answered\n");
    let share = "1 firing(s) of read, 33.3 for each 100 of the 3 of answered\n";
    assert_eq!(count(&["read", "--of", "answered"]), share);
    let none = "1 firing(s) of read, 100.0 for each 100 of the 0 of gone\n";
    assert_eq!(count(&["read", "--of", "gone"]), none);
    assert_eq!(count(&["gone"]), "0 firing(s) of gone\n");
}

// Asserts GUARD_FIRINGS_LOGGED.census_rates.
#[test]
fn full_form_prints_the_whole_command_and_the_context() {
    let out = ask(&log(&rows()), &["--full"]).stdout;
    assert!(
        out.contains("# second line")
            && out.contains("\"verdict\":\"rewrite\"")
            && out.contains("cwd: /diagram")
            && out.contains("tool: -")
    );
    let none = cli(&[], Path::new("/nonexistent"));
    assert_eq!(none.stdout, "(no matching firings)\n");
}

#[test]
fn a_blank_session_is_unknown_and_a_number_reads_as_text() {
    let d = log(&[
        json!({"utc": 1, "guard": "g", "event": "blocked", "session": "nosession", "command": "c"}),
    ]);
    let out = ask(&d, &[]).stdout;
    assert!(out.contains("unknown"));
}

// Every event file overwritten with what no JSON reader takes, so a listing that still shows the rows read them from the index.
fn spoil(d: &Path) {
    for e in std::fs::read_dir(d).unwrap().flatten() {
        if e.path().extension().is_some_and(|x| x == "json") {
            std::fs::write(e.path(), "x").unwrap();
        }
    }
}

#[test]
fn a_second_listing_reads_the_index_not_the_event_files() {
    let d = log(&rows());
    let first = ask(&d, &[]).stdout;
    spoil(&d);
    assert_eq!(ask(&d, &[]).stdout, first);
    assert_eq!(
        last(&ask(&d, &["--guard", "main-tree", "--event", "rewrote"])),
        "1 firing(s)"
    );
    // an entry gone unreadable since it was indexed keeps its short line in the full form
    assert_eq!(ask(&d, &["--full"]).stdout, first);
}

#[test]
fn the_index_takes_new_entries_and_drops_removed_ones() {
    let d = log(&rows());
    assert_eq!(last(&ask(&d, &[])), "4 firing(s)");
    std::fs::remove_file(d.join("0.json")).unwrap();
    let late =
        json!({"utc": "2026-09-09T10:00:00", "guard": "late", "event": "blocked", "command": "z"});
    std::fs::write(d.join("9.json"), late.to_string()).unwrap();
    let got = ask(&d, &[]);
    assert_eq!(last(&got), "4 firing(s)");
    assert!(got.stdout.contains("late") && !got.stdout.contains("cat > /tmp/x"));
}

#[test]
fn a_cut_or_garbled_index_line_is_read_past() {
    let d = log(&rows());
    let _ = ask(&d, &[]);
    let index = std::fs::read_dir(&d)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .unwrap();
    let mut text = std::fs::read_to_string(&index).unwrap();
    text.push_str("{\"n\":\"3.json\",\"u\":");
    std::fs::write(&index, text).unwrap();
    std::fs::write(
        d.join("8.json"),
        json!({"utc": "2026-09-10", "guard": "after", "event": "blocked"}).to_string(),
    )
    .unwrap();
    assert_eq!(last(&ask(&d, &[])), "5 firing(s)");
    spoil(&d);
    let got = ask(&d, &[]);
    assert_eq!(last(&got), "5 firing(s)");
    assert!(got.stdout.contains("after"));
}
