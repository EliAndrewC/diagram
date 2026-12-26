// The last task's tick ticks the GM's review box where his review is owed nothing and the close check passes.

use l7r_gate_core::ci::fixtures::task_files;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::tick;
use crate::ask::ask;
use crate::tests::{held_repo, root_of};

// The GM's review box, the one box the last task's tick leaves open, is ticked with it where no gm-review.jsonl row waits on the GM and the
// close check passes, as `make gm-reviewed` ticks it (`reviews::gm_review`), so that tasks.md agrees with the state rule. A row still
// unreviewed keeps it open, and so does a close check owed, which is said.
// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
// Asserts GM_REVIEW_AFTER_LANDING.box_follows_rows.
#[test]
fn the_last_tick_ticks_the_gm_box_where_no_row_waits_and_the_close_check_passes() {
    let dir = held_repo("gm-box");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let gm = "- [ ] GM review (make gm-reviewed F=9001) [lands-open]\n";
    let open = format!("- [x] T01 a\n- [ ] T02 b\n{gm}");
    let tasks = |d: &Path| std::fs::read_to_string(d.join("tasks.md")).unwrap();
    // each case from the same feature: its plan whole again and nothing archived (a tick moves T02's section and box)
    let plan = std::fs::read_to_string(d.join("plan.md")).unwrap();
    let reset = |text: &str| {
        std::fs::write(d.join("plan.md"), &plan).unwrap();
        let _ = std::fs::remove_file(d.join("plan-done.md"));
        let _ = std::fs::remove_file(d.join("tasks-done.md"));
        task_files(&d, text);
    };
    // the close check owed (no report.md): T02 ticks, the box stays open and the tick says what it owes
    reset(&open);
    let owed = tick(&ask(&root, &d, "T02", "n"), false, false);
    assert_eq!(owed.code, 0, "{}", owed.stderr);
    assert!(
        owed.stdout.contains("1 task(s) still open"),
        "{}",
        owed.stdout
    );
    assert!(
        owed.stdout.contains(
            "tick: the GM review box stays open - its close check owes: 9001-x has no report.md"
        ),
        "{}",
        owed.stdout
    );
    assert!(tasks(&d).contains(gm));
    // a row the GM has not reviewed: the box is his, left open, nothing said
    put(&d, "report.md", "# r\n");
    put(&d, "gm-review.jsonl", "{\"finding\": \"f\"}\n");
    reset(&open);
    let waits = tick(&ask(&root, &d, "T02", "n"), false, false);
    assert_eq!(waits.code, 0, "{}", waits.stderr);
    assert!(
        waits.stdout.contains("1 task(s) still open"),
        "{}",
        waits.stdout
    );
    assert!(!waits.stdout.contains("GM review box"), "{}", waits.stdout);
    assert!(tasks(&d).contains(gm));
    // every row reviewed and the close check passing: the box is ticked with the task, the feature closed
    put(
        &d,
        "gm-review.jsonl",
        "{\"finding\": \"f\", \"reviewed\": \"2026-12-06\"}\n",
    );
    reset(&open);
    let closed = tick(&ask(&root, &d, "T02", "n"), false, false);
    assert_eq!(closed.code, 0, "{}", closed.stderr);
    assert!(
        closed.stdout.contains("0 task(s) still open"),
        "{}",
        closed.stdout
    );
    assert!(
        closed.stdout.contains(
            "tick: the GM review box ticked too - no row of his to review, the close check passed"
        ),
        "{}",
        closed.stdout
    );
    assert!(tasks(&d).contains("- [x] GM review (make gm-reviewed F=9001) [lands-open]\n"));
    // the box twice, one in the older bare form: both are ticked
    reset(&format!("{open}- [ ] GM review\n"));
    let twice = tick(&ask(&root, &d, "T02", "n"), false, false);
    assert_eq!(twice.code, 0, "{}", twice.stderr);
    assert!(!tasks(&d).contains("- [ ]"), "{}", tasks(&d));
    // a tick that leaves another task open asks nothing of the box
    reset(&format!("- [ ] T01 a\n- [ ] T02 b\n{gm}"));
    let early = tick(&ask(&root, &d, "T02", "n"), false, false);
    assert_eq!(early.code, 0, "{}", early.stderr);
    assert!(tasks(&d).contains(gm));
    // a close check that cannot read its record raises, nothing written
    reset(&open);
    let before = tasks(&d);
    put(&d, "measurements.json", "5");
    assert_eq!(tick(&ask(&root, &d, "T02", "n"), false, false).code, 1);
    assert_eq!(tasks(&d), before);
}

// A tick that closes a research feature whose question no code cites yet closes it, and files the task that holds the question: by the
// GM's box, and by the last task's own tick.
// Asserts FEATURE_CLOSES_WITH_REPORT.follow_up_held.
#[test]
fn a_closing_tick_files_the_implementation_check_it_closes_without() {
    for (tag, gm) in [
        ("tick-follow-up", ""),
        (
            "tick-follow-up-gm",
            "- [ ] GM review (make gm-reviewed F=9001) [lands-open]\n",
        ),
    ] {
        let dir = held_repo(tag);
        let root = root_of(&dir);
        let d = root.join("specs/open/features/9001-x");
        put(&d, "spec.md", "# x\n\n**Affects**: research record\n");
        put(&d, "report.md", "# r\n");
        put(&root, "research/questions/0001-gap.html", "<h1>Gap</h1>\n");
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "9001: the gap"]);
        task_files(&d, &format!("- [x] T01 a\n- [ ] T02 b\n{gm}"));
        let done = tick(&ask(&root, &d, "T02", "n"), false, false);
        assert_eq!(done.code, 0, "{}{}", done.stdout, done.stderr);
        assert!(done.stdout.contains("tick: S1 filed: it holds the implementation check of 1 question(s) that 9001-x closes without"), "{}", done.stdout);
        assert!(
            done.stdout.contains("0 task(s) still open"),
            "{}",
            done.stdout
        );
        let task = std::fs::read_to_string(root.join("specs/open/standalone-tasks/S1.md"));
        assert!(task.unwrap().contains("- Holds: `F9001 question 0001` - "));
    }
}
