// The landings reader: a task lands where its box is ticked on `origin/main`, whatever the commit's subject - read from the task
// files' diff, each road a box takes (ticked in place, moved ticked to an archive part, withdrawn, amended, reverted, moved to
// another feature) told apart; and a trigger counted from its `since` day, or from its ident's last measurement's base.

use std::fmt::Write as _;
use std::path::Path;

use super::super::landed::{args, landed};
use super::super::{judge, DIR};
use super::{ident, with, GOOD};
use crate::checks::tests::{based, commit, git, held as repo, put};

// One commit of a hand-written log: its day, then each file's diff, `(path, its -/+ lines)`.
fn block(day: &str, files: &[(&str, &[&str])]) -> String {
    let mut out = format!("@@commit {day}\n");
    for (path, lines) in files {
        let _ = write!(
            out,
            "diff --git a/{path} b/{path}\n--- a/{path}\n+++ b/{path}\n@@ -1 +1 @@\n"
        );
        for line in *lines {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

const TASKS: &str = "specs/open/features/480-x/tasks.md";
const DONE: &str = "specs/open/features/480-x/archive/tasks-done/001-T01-T09.md";

// Catches a landing missed or miscounted by the road its box took: a tick in place and a tick moved to an archive part each land,
// once however often; a done line moved alone, a withdrawal, an amendment, a tick its revert took back and a move to another
// feature land nothing; a tick before `since` is left out.
// Asserts DECISION_REMEASURED_AT_TRIGGER.landing_is_a_ticked_box.
#[test]
fn a_task_lands_where_its_box_is_ticked_whatever_the_road() {
    // oldest first; git prints newest first
    let commits = [
        block(
            "2026-12-01",
            &[(
                "specs/open/features/481-z/tasks.md",
                &["-- [ ] T01 a", "+- [x] T01 a"],
            )],
        ),
        block("2026-12-10", &[(TASKS, &["-- [ ] T01 a", "+- [x] T01 a"])]),
        block(
            "2026-12-10",
            &[(TASKS, &["-- [ ] T02 b"]), (DONE, &["+- [x] T02 b"])],
        ),
        block("2026-12-10", &[(DONE, &["+- [x] T03 c"])]),
        block(
            "2026-12-10",
            &[(
                TASKS,
                &["-- [ ] T04 d", "+- [x] T04 d Withdrawn: built by T01"],
            )],
        ),
        block(
            "2026-12-10",
            &[(TASKS, &["-- [ ] T05 e", "+- [ ] T05 e, amended"])],
        ),
        block("2026-12-10", &[(TASKS, &["-- [ ] T06 f", "+- [x] T06 f"])]),
        block("2026-12-11", &[(TASKS, &["-- [x] T06 f", "+- [ ] T06 f"])]),
        block("2026-12-10", &[(TASKS, &["-- [ ] T07 g", "+- [x] T07 g"])]),
        block("2026-12-11", &[(TASKS, &["-- [x] T07 g", "+- [ ] T07 g"])]),
        block("2026-12-12", &[(TASKS, &["-- [ ] T07 g", "+- [x] T07 g"])]),
        block(
            "2026-12-12",
            &[
                (
                    "specs/open/features/485-y/tasks.md",
                    &["-- [ ] T08 h", "+- [x] T08 h Withdrawn: moved to 480 T09"],
                ),
                (TASKS, &["+- [ ] T09 h"]),
            ],
        ),
    ];
    let log: String = commits.iter().rev().map(String::as_str).collect();
    assert_eq!(landed(&log, Some("2026-12-05")), 3);
    assert_eq!(landed(&log, None), 4);
    assert_eq!(landed("", None), 0);
}

// Catches a log read from a day git misreads: a year past 2100 is left to the per-commit filter, and a day is read from its start.
#[test]
fn the_log_starts_at_a_day_git_reads() {
    let since = |a: Vec<String>| {
        a.into_iter()
            .filter(|x| x.starts_with("--since"))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        since(args("origin/main", Some("2026-12-07"))),
        ["--since=2026-12-07T00:00:00"]
    );
    assert!(since(args("origin/main", Some("2999-01-01"))).is_empty());
    assert!(since(args("a..origin/main", None)).is_empty());
}

// Opens `ids` in `feature`'s tasks.md, or ticks them where `ticked`, and commits.
fn boxes(root: &Path, feature: &str, ids: &[&str], ticked: bool) {
    let mark = if ticked { "x" } else { " " };
    let path = format!("specs/open/features/{feature}/tasks.md");
    let old = std::fs::read_to_string(root.join(&path)).unwrap_or_default();
    let mut text = old.clone();
    for id in ids {
        let open = format!("- [ ] {id} the work\n");
        if ticked {
            text = text.replace(&open, &format!("- [{mark}] {id} the work\n"));
        } else {
            text.push_str(&open);
        }
    }
    assert_ne!(text, old);
    put(root, &path, &text);
    commit(root);
}

// Catches a landings trigger never owed because its tasks were ticked under another commit subject: the boxes ticked under any
// subject count, the trigger owed at its count and not before; a count of 0 and a day to come owe nothing.
// Asserts DECISION_REMEASURED_AT_TRIGGER.landing_is_a_ticked_box.
// Asserts DECISION_REMEASURED_AT_TRIGGER.owed_not_refused.
#[test]
fn landings_are_counted_from_main_s_ticked_boxes() {
    let root = repo("pi-landed");
    let rule = |name: &str, count: u32, since: &str| {
        let trigger =
            format!("[{{\"kind\": \"landings\", \"count\": {count}, \"since\": \"{since}\"}}]");
        ident(&root, name, &with("triggers", &trigger));
    };
    rule("SOME_RULE", 3, "2000-01-01");
    rule("LATER_RULE", 1, "2999-01-01");
    // refused for its count, so never owed: a count of 0 would be due on every run
    rule("ZERO_RULE", 0, "2000-01-01");
    commit(&root);
    boxes(&root, "479-x", &["T05", "T06"], false);
    boxes(&root, "480-x", &["T01"], false);
    boxes(&root, "479-x", &["T05", "T06"], true);
    based(&root);
    let before = judge(&root, "2026-12-07", None);
    assert!(before.owed.is_empty(), "{:?}", before.owed);
    boxes(&root, "480-x", &["T01"], true);
    based(&root);
    let after = judge(&root, "2026-12-07", None);
    assert_eq!(after.owed, vec!["SOME_RULE: 3 task(s) landed on origin/main since 2000-01-01, its trigger 3 - measure it again".to_owned()]);
    // a run judging one change, its base named, reads no landings
    let asked = || judge(&root, "2026-12-07", None).owed;
    let one = karo_gate_core::delta_base::with("HEAD", asked);
    assert!(one.is_empty(), "{one:?}");
}

// `root`'s HEAD, abbreviated as a measurements.jsonl line's `base` is.
fn head(root: &Path) -> String {
    let short = ["rev-parse", "--short=10", "HEAD"];
    git(root, &short).trim().to_owned()
}

// Catches a re-measure that leaves its trigger owed: a landings trigger counts from its ident's last measurement's base
// commit whatever the day; with no base this clone holds, from its `since` day, and the owed line says so.
// Asserts DECISION_REMEASURED_AT_TRIGGER.counted_from_last_measurement.
#[test]
fn a_landings_trigger_counts_from_its_last_measurement_s_base() {
    let root = repo("pi-landed-base");
    let trigger = "[{\"kind\": \"landings\", \"count\": 2, \"since\": \"2000-01-01\"}]";
    for name in ["SOME_RULE", "UNKNOWN_BASE", "NO_BASE", "ODD_BASE"] {
        ident(&root, name, &with("triggers", trigger));
    }
    commit(&root);
    boxes(&root, "479-x", &["T01", "T02"], false);
    boxes(&root, "480-x", &["T01", "T02"], false);
    boxes(&root, "479-x", &["T01", "T02"], true);
    let base = head(&root);
    let line = |b: &str| format!("{{\"date\": \"2026-12-07\", \"command\": \"make x\"{b}}}\n");
    let measured =
        |name: &str, text: &str| put(&root, &format!("{DIR}/{name}/measurements.jsonl"), text);
    measured(
        "SOME_RULE",
        &format!(
            "{}{}",
            line(",\"base\": \"0000000000\""),
            line(&format!(",\"base\": \"{base}\""))
        ),
    );
    measured("UNKNOWN_BASE", &line(",\"base\": \"0000000000\""));
    measured("NO_BASE", &format!("{}\n", line("")));
    measured("ODD_BASE", &line(",\"base\": \"--all\""));
    commit(&root);
    boxes(&root, "480-x", &["T01"], true);
    based(&root);
    let since = |name: &str| {
        format!("{name}: 3 task(s) landed on origin/main since 2000-01-01 (its last measurement names no base held here), its trigger 2 - measure it again")
    };
    let one = judge(&root, "2026-12-07", None);
    // SOME_RULE measured after the first ticks: 1 landed since its base, under its 2
    assert_eq!(
        one.owed,
        vec![since("NO_BASE"), since("ODD_BASE"), since("UNKNOWN_BASE")]
    );
    boxes(&root, "480-x", &["T02"], true);
    based(&root);
    let two = judge(&root, "2026-12-07", None);
    assert!(two.owed.contains(&format!("SOME_RULE: 2 task(s) landed on origin/main since {base}, its last measurement's base, its trigger 2 - measure it again")), "{:?}", two.owed);
}

// Catches a measurement recorded with no base where a landings trigger counts from it (2026-12-25): the trigger stayed owed and nothing
// said why. The last line alone counts; a base this clone lacks, a decision with no landings trigger, one with no measurement and a
// retired one are no fault.
// Asserts DECISION_REMEASURED_AT_TRIGGER.base_named_where_counted.
#[test]
fn a_last_measurement_naming_no_base_is_refused_under_a_landings_trigger() {
    let root = repo("pi-unbased");
    let landings = with(
        "triggers",
        "[{\"kind\": \"landings\", \"count\": 2, \"since\": \"2000-01-01\"}]",
    );
    let none = "{\"date\": \"2026-12-07\", \"command\": \"make x\"}\n";
    let odd = none.replace('}', ", \"base\": \"--all\"}");
    let empty = none.replace('}', ", \"base\": \"\"}");
    let unheld = none.replace('}', ", \"base\": \"0000000000\"}");
    let measured =
        |name: &str, text: &str| put(&root, &format!("{DIR}/{name}/measurements.jsonl"), text);
    for (name, text) in [
        ("NO_BASE", format!("{unheld}{none}\n")),
        ("ODD_BASE", odd),
        ("EMPTY_BASE", empty),
        ("NO_JSON", "not json\n".to_owned()),
        ("UNHELD_BASE", format!("{none}{unheld}")),
        ("RETIRED_RULE", none.to_owned()),
    ] {
        ident(&root, name, &landings);
        measured(name, &text);
    }
    ident(&root, "NEVER_MEASURED", &landings);
    ident(&root, "SOME_RULE", GOOD);
    measured("SOME_RULE", none);
    let mut retired: serde_json::Value = serde_json::from_str(&landings).unwrap();
    retired["retired"] =
        serde_json::json!({"date": "2026-12-01", "replaced_by": "SOME_RULE", "why": "merged"});
    ident(&root, "RETIRED_RULE", &retired.to_string());
    commit(&root);
    let found: Vec<String> = judge(&root, "2026-12-07", None)
        .problems
        .into_iter()
        .filter(|p| p.contains("names no base"))
        .collect();
    let refused = |name: &str| {
        format!("{DIR}/{name}/measurements.jsonl's last line names no base, so {name}'s landings trigger stays owed - add \"base\": \"<the commit of develop it was measured at, in hex>\" to it")
    };
    assert_eq!(
        found,
        ["EMPTY_BASE", "NO_BASE", "NO_JSON", "ODD_BASE"].map(refused)
    );
}

// A task that is a file of its own lands where its file moves to `closed/`, read from git itself in both layouts, and a standalone task
// where its file moves to the closed folder; an edit, a filing and a withdrawal land nothing.
// Asserts DECISION_REMEASURED_AT_TRIGGER.landing_is_a_ticked_box.
#[test]
fn a_task_s_own_file_lands_as_it_moves_to_closed() {
    let d = repo("landed-files");
    let text = |id: &str, more: &str| format!("---\nid: F480.{id}\ntitle: a\n{more}---\n\nWhy.\n");
    let homes = ["specs/open/features/480-x", "specs/open/features/481-y"];
    for home in homes {
        for id in ["T01", "T02", "T03"] {
            put(&d, &format!("{home}/tasks/F480.{id}.md"), &text(id, ""));
        }
    }
    let alone = |state: &str, id: &str| format!("specs/{state}/standalone-tasks/{id}.md");
    let own = |id: &str, more: &str| text(id, more).replace("F480.", "");
    for id in ["S1", "S2", "S3"] {
        put(&d, &alone("open", id), &own(id, ""));
    }
    commit(&d);
    let count = || {
        landed(
            &git(
                &d,
                &args("HEAD", None)
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>(),
            ),
            None,
        )
    };
    assert_eq!(count(), 0);
    for home in homes {
        put(
            &d,
            &format!("{home}/tasks/F480.T03.md"),
            &text("T03", "bugfix: yes\n"),
        );
        for (id, more) in [
            ("T01", "verify: DONE. x\n"),
            ("T02", "withdrawn: 2026-12-24: moot\n"),
        ] {
            std::fs::remove_file(d.join(home).join(format!("tasks/F480.{id}.md"))).unwrap();
            put(
                &d,
                &format!("{home}/tasks/closed/F480.{id}.md"),
                &text(id, more),
            );
        }
    }
    commit(&d);
    assert_eq!(count(), 2);
    for (id, more) in [
        ("S1", "verify: DONE. x\n"),
        ("S2", "withdrawn: 2026-12-24: moot\n"),
    ] {
        std::fs::remove_file(d.join(alone("open", id))).unwrap();
        put(&d, &alone("closed", id), &own(id, more));
    }
    commit(&d);
    assert_eq!(count(), 3);
}
