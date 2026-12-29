// A builders' step that `make builder-steps` found uncovered and did not hold (`snapshot/ruled.rs`), filed as one task a step.

use karo_lane_facts::watch_filing::waiting;

use super::again::{batch, filer, on_staging};
use super::*;

const TASK: &str = "specs/open/standalone-tasks/S1.md";

// What promotion's check says of `step`, a record for each of `what`.
fn said(step: &str, what: &[&str]) -> String {
    let line = |w: &&str| {
        let record = serde_json::json!({"step": step, "what": w});
        format!("check-builder-steps: TO FILE {record}\n")
    };
    what.iter().map(line).collect()
}

// Would catch `develop` held by a list's unread row, as 90 changes were on 2026-12-28 (check-4461), a finding said and filed by nobody, a second
// finding of one step lost, a second task for a step whose task is open, and one filed again from a batch cut before its mend.
// Asserts RED_CHARGED_TO_ITS_CAUSE.no_test_red_filed.
#[test]
fn a_step_its_list_does_not_cover_is_one_task_and_its_batch_is_promoted() {
    let w = World::new("ruled");
    let filer = filer(&w);
    let page = said(
        "read: a.md",
        &["\"a.md\" is 1400 bytes", "\"a.md\" tells of make b"],
    );
    batch(&w, 100.0, "rust/c/a.rs", &page);
    assert!(holds(&w, DEVELOP, "rust/c/a.rs"));
    let both = page.clone() + &said("brief", &["\"brief\" has no row"]);
    batch(&w, 200.0, "rust/c/b.rs", &both);
    assert_eq!((filer.count(), waiting(&w.common)), (1, Vec::new()));
    let title = filer.told(0, "TASK_TITLE").unwrap();
    assert!(title.contains("\"read: a.md\" is cut back"), "{title}");
    // Asserts TASK_IS_ITS_OWN_FILE.tokens_asked.
    let types = filer.told(0, "TASK_TYPE").unwrap();
    assert_eq!(types, "Lane, Token-efficiency");
    let task = git(&w.root, &["show", &format!("{STAGING}:{TASK}")]);
    assert!(
        task.contains("\nwatch: builders-step read: a.md\n"),
        "{task}"
    );
    let note = "in check-1: \"a.md\" is 1400 bytes; \"a.md\" tells of make b";
    assert!(task.contains(note), "{task}");
    // the other step, and the first said again by a batch that held its task, closed since
    batch(&w, 300.0, "rust/c/c.rs", &page);
    assert_eq!(filer.count(), 2);
    on_staging(&w.root, TASK, None);
    batch(&w, 400.0, "rust/c/d.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (2, Vec::new()));
}

// Would catch a finding lost where the runner was stopped after the promotion and before the filing, or filed twice after it, and a batch of
// more than one hand-in promoted with a part of its files.
// Asserts RED_CHARGED_TO_ITS_CAUSE.no_test_red_filed.
#[test]
fn a_finding_is_filed_once_though_the_runner_stopped_and_every_change_is_promoted() {
    let w = World::new("ruled-stopped");
    let filer = filer(&w);
    let files = ["rust/c/a.rs", "rust/d/b.rs", "notes/c.txt"];
    for f in files.into_iter().skip(1) {
        w.hand_in(f);
    }
    batch(
        &w,
        100.0,
        files[0],
        &said("brief", &["\"brief\" has no row"]),
    );
    let here = files.iter().filter(|f| holds(&w, DEVELOP, f)).count();
    assert_eq!((here, w.tip(DEVELOP)), (3, w.tip(STAGING)));
    // stopped here: a new runner cuts the next batch, whose own run ends before it files, and then another
    *filer.refuses.borrow_mut() = Some(karo_os::testkit::says(2, ""));
    batch(&w, 200.0, "rust/c/d.rs", "");
    assert_eq!((filer.count(), waiting(&w.common).len()), (1, 1));
    *filer.refuses.borrow_mut() = None;
    batch(&w, 5_000.0, "rust/c/e.rs", "");
    batch(&w, 9_000.0, "rust/c/f.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (2, Vec::new()));
}
