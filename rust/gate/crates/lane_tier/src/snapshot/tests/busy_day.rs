// An ended day of the coordinating session's past its line, filed by the runner (`snapshot/busy_day.rs`), on real `git`, the filing
// program a stand-in.

use l7r_lane_facts::busy_day;
use l7r_os::testkit::says;

use super::again::{batch, filer};
use super::*;

fn past(w: &World, day: &str) {
    std::fs::create_dir_all(w.common.join("l7r-lane")).unwrap();
    busy_day::keep(&w.common, day, "was woken 20.0 times an hour", "a table\n").unwrap();
}

// Would catch a day never filed, one filed twice, one filed beside the open task, and a filing with no day waiting.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.busy_day_filed.
#[test]
fn a_day_past_its_line_is_filed_once_and_none_beside_the_open_task() {
    let w = World::real("busy-day");
    let filer = filer(&w);
    batch(&w, 100.0, "rust/c/a.rs", "");
    assert_eq!(filer.count(), 0);
    past(&w, "2026-12-24");
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!(filer.count(), 1);
    let title = filer.told(0, "TASK_TITLE").unwrap();
    assert!(title.starts_with("on 2026-12-24 the coordinating session was woken 20.0 times"));
    let section = w.common.join("l7r-lane/busy-day.md");
    let text = std::fs::read_to_string(section).unwrap();
    assert!(text.contains("\nwatch: coordinator-day\n") && text.contains("\na table\n"));
    // the task stands open: the next such day is dropped, not kept for later
    past(&w, "2026-12-25");
    batch(&w, 300.0, "rust/c/c.rs", "");
    assert_eq!((filer.count(), busy_day::waiting(&w.common)), (1, None));
    assert!(of(&w, "owed").is_empty());
}

// Would catch a filing that fails in silence, one said at every batch, and a day lost with it.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.busy_day_filed.
#[test]
fn a_day_that_cannot_be_filed_is_said_once_and_tried_again() {
    let w = World::real("busy-day-refused");
    let filer = filer(&w);
    past(&w, "2026-12-24");
    let mut no = says(2, "");
    no.err = "task-add: refused\n".to_owned();
    *filer.refuses.borrow_mut() = Some(no);
    batch(&w, 100.0, "rust/c/a.rs", "");
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!(filer.count(), 1);
    batch(&w, 4000.0, "rust/c/c.rs", "");
    assert_eq!((filer.count(), of(&w, "owed").len()), (2, 1));
    let line = of(&w, "owed")[0]["line"].to_string();
    assert!(line.contains("past its line (2026-12-24) is due") && line.contains("make task-add"));
    assert!(busy_day::waiting(&w.common).is_some());
}
