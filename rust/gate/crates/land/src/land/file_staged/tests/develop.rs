//! 468 T192, RED FIRST (lane-195's tier review, f251): at `start-base` `develop` a task filed by `make file-staged` waited for the
//! correctness tier to promote `staging` (468 T186's pass-over), and a red `staging` made that wait unbounded - the wait the GM ruled
//! out (`specs/464-develop-to-main-tier/request.md` line 113). A spec-only filing goes onto `develop` at once, `staging` holding it, so
//! its task is offered while `staging` stands ahead of `develop` and red; a filing carrying code still waits for the promotion.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::builder_queue::staging_start::{task_line, DEVELOP};
use l7r_shared::speckit::tasks::all_text_at;

use super::super::super::branches::STAGING;
use super::super::file;
use super::{with_task, World, TASKS_MD};

const AT_DEVELOP: &str =
    "{\"hand-in-base\": {\"state\": \"staged\"}, \"start-base\": {\"state\": \"develop\"}}\n";

/// A clone at `start-base` `develop`, `develop` at `staging`'s tip, then a hand-in of code on `staging` the tier has not promoted -
/// `staging` ahead of `develop`, as it stands while its snapshot is red.
fn ahead(tag: &str) -> (World, String) {
    let w = World::new(tag, AT_DEVELOP);
    git(&w.root, &["update-ref", DEVELOP, STAGING]);
    let d = w.rev(DEVELOP);
    w.hand_in(&[("rust/red.rs", "fn red() { panic!() }\n")]);
    (w, d)
}

fn holds(w: &World, a: &str, b: &str) -> bool {
    l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&w.root)
            .args(["merge-base", "--is-ancestor", a, b]),
    )
    .unwrap()
    .status
    .success()
}

#[test]
fn a_spec_only_filing_is_on_develop_at_once_while_staging_stands_ahead_and_red() {
    let (w, d) = ahead("file-staged-develop");
    put(&w.root, TASKS_MD, &with_task("T10"));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    // offered at once: develop, where the task's tree starts, holds its line (468 T186's pass-over reads it there)
    let out = said.stdout;
    let on = task_line(&all_text_at(&w.root, DEVELOP, "451"), "T10");
    assert!(on.is_some(), "{out}");
    assert!(out.contains("put onto develop at once"), "{out}");
    // develop took the filing alone, on its old tip: not the hand-in's code
    assert_eq!(w.rev(&format!("{DEVELOP}^")), d);
    assert!(git(
        &w.root,
        &["ls-tree", "--name-only", DEVELOP, "--", "rust/red.rs"]
    )
    .is_empty());
    // staging holds develop, the hand-in, the line and the clone's commit; the clone untouched at it (477 T355)
    assert!(holds(&w, DEVELOP, STAGING));
    assert!(task_line(&all_text_at(&w.root, STAGING, "451"), "T10").is_some());
    assert!(!w.root.join("rust/red.rs").exists());
    assert!(holds(&w, "HEAD", STAGING));
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s"]),
        "451: T10 filed"
    );
    // a second filing goes the same way, onto develop's new tip
    put(
        &w.root,
        TASKS_MD,
        &with_task("T10").replace("T10 filed\n", "T10 filed\n- [ ] T11 filed\n"),
    );
    let said = file(&w.root, "451: T11 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let (out, on) = (
        said.stdout,
        task_line(&all_text_at(&w.root, DEVELOP, "451"), "T11"),
    );
    assert!(on.is_some(), "{out}");
    assert!(holds(&w, DEVELOP, STAGING));
}

#[test]
fn a_filing_carrying_code_waits_for_the_promotion_and_off_start_base_develop_nothing_moves() {
    let (w, d) = ahead("file-staged-develop-code");
    put(&w.root, TASKS_MD, &with_task("T10"));
    put(&w.root, "rust/lib.rs", "fn a() { 1; }\n");
    let said = file(
        &w.root,
        "451: T10 filed with code",
        &["rust/lib.rs".to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(w.rev(DEVELOP), d);
    let out = said.stdout;
    let waits = out.contains("not put onto develop at once: it carries rust/lib.rs, not spec-only");
    assert!(waits, "{out}");
    // at start-base origin the tree starts at the clone's HEAD: a filing leaves develop as it stands, and says nothing of it
    let (w, d) = ahead("file-staged-develop-origin");
    put(
        &w.root,
        "docs/settings/switches.json",
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    git(&w.root, &["commit", "-qam", "start-base origin"]);
    put(&w.root, TASKS_MD, &with_task("T10"));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(w.rev(DEVELOP), d);
    assert!(!said.stdout.contains("develop at once"), "{}", said.stdout);
}
