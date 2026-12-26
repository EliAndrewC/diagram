// The look at how rightly new tasks are typed, filed by the runner when it is due (`snapshot/look.rs`), on real `git`, the filing program
// a stand-in.

use l7r_os::testkit::says;
use serde_json::json;

use super::again::{batch, filer, on_staging};
use super::*;

const KEPT: &str = "docs/process/TASK_IS_ITS_OWN_FILE/measurements.jsonl";

// A look on record up to `base`, the next due after two filings.
fn looked(w: &World, base: &str) {
    let line = json!({"command": "make filing-labels", "base": base});
    on_staging(&w.root, KEPT, Some(&format!("{line}\n")));
    let settings = l7r_lane_facts::knobs::clone_of(&w.common).join("docs/settings");
    std::fs::create_dir_all(&settings).unwrap();
    let row = json!({"filing-look-every": {"takes": "count", "default": "1000", "sets": "x", "why": "x"}});
    std::fs::write(settings.join("knobs.json"), row.to_string()).unwrap();
    let set = json!({"filing-look-every": {"state": "2"}}).to_string();
    std::fs::write(settings.join("switches.json"), set).unwrap();
}

fn task(w: &World, id: &str) {
    let path = format!("specs/open/standalone-tasks/{id}.md");
    on_staging(&w.root, &path, Some(&format!("---\nid: {id}\n---\n")));
}

// Would catch a look filed before it is due, never, or a second beside the open one.
// Asserts TASK_IS_ITS_OWN_FILE.labels_looked_at.
#[test]
fn a_look_is_filed_once_when_enough_tasks_were_filed() {
    let w = World::real("look-due");
    let filer = filer(&w);
    // no look on record: nothing is due
    batch(&w, 100.0, "rust/c/a.rs", "");
    task(&w, "S91");
    batch(&w, 150.0, "rust/c/aa.rs", "");
    looked(&w, &w.tip(STAGING));
    task(&w, "S92");
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!(filer.count(), 0);
    task(&w, "S93");
    batch(&w, 300.0, "rust/c/c.rs", "");
    assert_eq!(filer.count(), 1);
    assert!(filer.told(0, "TASK_TITLE").unwrap().contains("the 2 tasks"));
    batch(&w, 400.0, "rust/c/d.rs", "");
    assert_eq!(filer.count(), 1);
    assert!(of(&w, "owed").is_empty());
}

// Would catch a filing that fails in silence, one said at every batch, and one never tried again.
// Asserts TASK_IS_ITS_OWN_FILE.labels_looked_at.
#[test]
fn a_look_that_cannot_be_filed_is_said_once_a_day_and_tried_again() {
    let w = World::real("look-refused");
    let filer = filer(&w);
    batch(&w, 50.0, "rust/c/z.rs", "");
    looked(&w, &w.tip(STAGING));
    task(&w, "S91");
    task(&w, "S92");
    let mut no = says(2, "");
    no.err = "task-add: refused\n".to_owned();
    *filer.refuses.borrow_mut() = Some(no);
    batch(&w, 100.0, "rust/c/a.rs", "");
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!((filer.count(), of(&w, "owed").len()), (1, 1));
    let line = of(&w, "owed")[0]["line"].to_string();
    assert!(line.contains("exit 2: task-add: refused") && line.contains("make task-add"));
    batch(&w, 100_000.0, "rust/c/c.rs", "");
    assert_eq!((filer.count(), of(&w, "owed").len()), (2, 2));
}
