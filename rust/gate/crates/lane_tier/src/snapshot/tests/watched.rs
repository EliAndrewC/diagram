// What the coordinator's watchdog found and left to be filed, filed by the runner (`snapshot/watched.rs`), the filing
// program a stand-in.

use karo_lane_facts::watch_filing::{waiting, Filing};
use karo_os::testkit::says;

use super::again::{batch, filer, on_staging};
use super::*;

const TASKS: &str = "specs/open/standalone-tasks";

// The slow hook `hook`, found with the figures `note` and left to be filed.
fn slow(w: &World, hook: &str, note: &str) -> Filing {
    let one = Filing {
        key: format!("slow-hook Stop {hook}"),
        mark: format!("slow-hook {hook}"),
        hook: hook.to_owned(),
        title: format!("{hook} ends in under 3 s"),
        note: note.to_owned(),
        asks: "Find it.".to_owned(),
        benefit: "1.0 min/day, counted".to_owned(),
        ..Filing::default()
    };
    std::fs::create_dir_all(w.common.join("karo-lane")).unwrap();
    one.keep(&w.common).unwrap();
    one
}

// Would catch a finding filed by nobody, a second task for a hook that has one, and one taken off with no task made.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn each_is_filed_after_a_batch_and_its_next_figures_go_into_its_task() {
    let w = World::new("watched");
    let filer = filer(&w);
    batch(&w, 100.0, "rust/c/a.rs", "");
    assert_eq!(filer.count(), 0);
    slow(&w, "a-hooks", "3 of 9");
    let build = Filing {
        key: "needless".to_owned(),
        mark: "needless-tool-build".to_owned(),
        title: "a tool built".to_owned(),
        ..Filing::default()
    };
    build.keep(&w.common).unwrap();
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (2, Vec::new()));
    let told = |n: usize, key: &str| filer.told(n, key);
    assert_eq!(told(0, "TASK_TITLE").unwrap(), "a tool built");
    assert_eq!(told(1, "TASK_TITLE").unwrap(), "a-hooks ends in under 3 s");
    assert_eq!(told(1, "TASK_FOLD_INTO"), None);
    // the stand-in put them on `staging` as S1 and S2; the same hook, found again
    slow(&w, "a-hooks", "8 of 20");
    build.keep(&w.common).unwrap();
    batch(&w, 300.0, "rust/c/c.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (4, Vec::new()));
    assert_eq!(told(2, "TASK_FOLD_INTO").unwrap(), "S1");
    assert_eq!(told(3, "TASK_FOLD_INTO").unwrap(), "S2");
    assert_eq!(told(3, "TASK_TITLE").unwrap(), "8 of 20");
    assert!(of(&w, "owed").is_empty());
}

// The task a session filed by hand (S1818, 2026-12-26) holds the hook, and has no header of the watchdog's. Would catch a second task beside
// it, and a note put into a task that names another hook, names it in its text alone or is no speed task.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_task_filed_by_hand_that_names_the_hook_takes_its_figures() {
    let w = World::new("watched-by-hand");
    let filer = filer(&w);
    let task = |id: &str, kind: &str, title: &str, text: &str| {
        let head = format!("---\nid: {id}\ntitle: {title}\nkind: {kind}/tooling\n---\n\n{text}\n");
        on_staging(&w.root, &format!("{TASKS}/{id}.md"), Some(&head));
    };
    // the first batch makes the tree that `task` works in
    batch(&w, 50.0, "rust/c/z.rs", "");
    task("S31", "speed", "data-hooks ends sooner", "Not a-hooks.");
    task("S32", "local", "a-hooks says why", "kind: speed/tooling");
    slow(&w, "a-hooks", "3 of 9");
    batch(&w, 100.0, "rust/c/a.rs", "");
    assert_eq!(filer.told(0, "TASK_FOLD_INTO"), None);
    task(
        "S33",
        "speed",
        "the promise check (b-hooks/promise) ends",
        "",
    );
    slow(&w, "b-hooks/promise", "10 of 49");
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!(filer.told(1, "TASK_FOLD_INTO").unwrap(), "S33");
    assert_eq!(filer.count(), 2);
}

// Would catch a filing that fails in silence, one said at every try, one tried again after every batch (promotion's step waits for each: 83 to
// 173 s a batch on 2026-12-26), one lost, and one that stops the filing after it or the batch.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_filing_that_is_refused_is_said_once_and_the_others_are_made() {
    let w = World::new("watched-refused");
    let filer = filer(&w);
    let mut no = says(2, "");
    no.err = "task-add: refused\n".to_owned();
    *filer.refuses.borrow_mut() = Some(no);
    let first = slow(&w, "a-hooks", "3 of 9");
    batch(&w, 100.0, "rust/c/a.rs", "");
    let second = slow(&w, "b-hooks", "4 of 9");
    batch(&w, 200.0, "rust/c/b.rs", "");
    // the second batch, within the hour, asks for the second alone
    assert_eq!((filer.count(), of(&w, "owed").len()), (2, 2));
    let line = of(&w, "owed")[0]["line"].to_string();
    let good = line.contains("a-hooks ends in under 3 s is due") && line.contains("make task-add");
    assert!(good, "{line}");
    assert_eq!(waiting(&w.common), [first, second]);
    // an hour on both are tried and fail again, unsaid, and that try too holds them an hour
    batch(&w, 4000.0, "rust/c/c.rs", "");
    batch(&w, 4100.0, "rust/c/d.rs", "");
    let tried = (filer.count(), of(&w, "owed").len(), of(&w, "unfiled").len());
    assert_eq!(tried, (4, 2, 2));
    *filer.refuses.borrow_mut() = None;
    batch(&w, 8000.0, "rust/c/e.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (6, Vec::new()));
}

// The look S2211's finding was refused at 16:36, filed by hand as S2542 and closed with S2538, and filed again as S2685 (2026-12-28). Would
// catch that second task, and a later finding of the same mark settled by a task closed before it was found.
// Asserts COORDINATOR_KEPT_AWAKE.filing_wakes_nobody.
#[test]
fn a_task_filed_by_hand_and_closed_since_settles_its_finding() {
    let w = World::new("watched-closed");
    let filer = filer(&w);
    *filer.refuses.borrow_mut() = Some(says(2, ""));
    let one = slow(&w, "a-hooks", "3 of 9");
    batch(&w, 100.0, "rust/c/a.rs", "");
    *filer.refuses.borrow_mut() = None;
    let open = format!("{TASKS}/S31.md");
    on_staging(&w.root, &open, Some(&one.text()));
    on_staging(&w.root, &open, None);
    on_staging(
        &w.root,
        "specs/closed/standalone-tasks/S31.md",
        Some(&one.text()),
    );
    batch(&w, 4000.0, "rust/c/b.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (1, Vec::new()));
    let settled = of(&w, "watch-settled");
    assert_eq!(
        (settled.len(), settled[0]["task"].as_str()),
        (1, Some("S31"))
    );
    // kept anew, and first kept after S31 was filed
    one.keep(&w.common).unwrap();
    let file = one.section(&w.common).with_extension("json");
    let mut held = one.json();
    held["kept"] = u64::MAX.into();
    std::fs::write(&file, held.to_string()).unwrap();
    batch(&w, 5000.0, "rust/c/c.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (2, Vec::new()));
    assert_eq!(filer.told(1, "TASK_FOLD_INTO"), None);
}
