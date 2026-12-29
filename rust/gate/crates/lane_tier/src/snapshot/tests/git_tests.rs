// A crate with too many tests on the real git, which promotion's run said and did not hold (`snapshot/git_tests.rs`), filed as one task, the
// filing program a stand-in.

use karo_lane_facts::watch_filing::waiting;
use karo_os::testkit::says;

use super::again::{batch, filer, on_staging};
use super::*;

const TASK: &str = "specs/open/standalone-tasks/S1.md";

// What promotion's run says of `rust/c` with `n` tests past the number of its module.
fn said(n: usize) -> String {
    format!("rust-checks: GIT TESTS {{\"crate\":\"rust/c\",\"modules\":[[\"m::tests\",{n},5],[\"n::tests\",7,5]]}}\n")
}

// Would catch a crate filed by nobody, a second task or a note a batch for one whose task is open, and a mended one filed again from a
// batch cut before its mend.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn a_crate_past_its_number_is_one_task_and_its_batch_is_promoted() {
    let w = World::new("git-tests");
    let filer = filer(&w);
    batch(&w, 100.0, "rust/c/a.rs", &said(6));
    assert!(holds(&w, DEVELOP, "rust/c/a.rs"));
    assert_eq!(filer.count(), 0);
    batch(&w, 200.0, "rust/c/b.rs", &said(8));
    assert_eq!((filer.count(), waiting(&w.common)), (1, Vec::new()));
    let title = filer.told(0, "TASK_TITLE").unwrap();
    assert!(title.starts_with("rust/c holds no more tests"), "{title}");
    let task = git(&w.root, &["show", &format!("{STAGING}:{TASK}")]);
    assert!(task.contains("\nwatch: git-tests rust/c\n"), "{task}");
    let note =
        "in check-1, whole: 6 tests of `m::tests` where 5 may, 7 tests of `n::tests` where 5 may";
    assert!(task.contains(note), "{task}");
    // said again while its task is open, and once more by a batch that held the task, closed since
    batch(&w, 300.0, "rust/c/c.rs", &said(8));
    batch(&w, 400.0, "rust/c/d.rs", &said(8));
    on_staging(&w.root, TASK, None);
    batch(&w, 500.0, "rust/c/e.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (1, Vec::new()));
}

// Would catch a crate forgotten because its filing failed once: no later batch says a crate whose code has not moved.
// Asserts TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few.
#[test]
fn a_crate_that_could_not_be_filed_waits_and_is_filed_later() {
    let w = World::new("git-tests-refused");
    let filer = filer(&w);
    *filer.refuses.borrow_mut() = Some(says(2, ""));
    batch(&w, 100.0, "rust/c/a.rs", &said(6));
    batch(&w, 200.0, "rust/c/b.rs", "");
    assert_eq!((filer.count(), waiting(&w.common).len()), (1, 1));
    *filer.refuses.borrow_mut() = None;
    batch(&w, 5_000.0, "rust/c/c.rs", "");
    batch(&w, 9_000.0, "rust/c/d.rs", "");
    assert_eq!((filer.count(), waiting(&w.common)), (2, Vec::new()));
}
