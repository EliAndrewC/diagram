//! 471 T18: `make task-add REGRESSES=<commit or task>` writes the regression tag (`[regresses: <ref>]`) after the line's leading
//! tags, the mark `make task-time` and `make feature-report` count a regression by (the GM 2026-12-02: "like all metrics it can be
//! misleading and gamed in unhealthy ways if we're not careful").

use l7r_gate_core::ci::fixtures::put;

use super::{landed, quick_repo, words};
use crate::tests::env_of;

#[test]
fn regresses_is_written_after_the_leading_tags_and_a_bad_form_is_refused() {
    let (_dir, root) = quick_repo("task-add-regresses");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    put(&root, "specs/9001-x/plan.md", "");
    landed(&root);
    let add = |w: &[&str], title: &str, env: &[(&str, &str)]| {
        super::super::cli_with(&words(w), &root, title, &env_of(env))
    };
    let tasks = || std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    // a form that names no commit and no task: refused, nothing written, the form named
    let r = add(
        &["9001", "--bugfix"],
        "the gate refuses",
        &[("TASK_REGRESSES", "yesterday's landing")],
    );
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("REGRESSES=<commit sha> or REGRESSES=\"<feature> T<n>\""),
        "{}",
        r.stderr
    );
    assert_eq!(tasks(), "- [x] T01 done\n");
    // given beside a title carrying its own tag: refused, one asked for
    let r = add(
        &["9001"],
        "[regresses: T01] x",
        &[("TASK_REGRESSES", "T01")],
    );
    assert_eq!(r.code, 2);
    assert!(
        r.stderr
            .contains("REGRESSES= given, and the title carries its own"),
        "{}",
        r.stderr
    );
    // a task of another feature, written after [bugfix]
    let r = add(
        &["9001", "--bugfix"],
        "the gate refuses",
        &[("TASK_REGRESSES", "468:t63")],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        tasks().contains("- [ ] T02 [bugfix] [regresses: 468 T63] the gate refuses\n"),
        "{}",
        tasks()
    );
    // a commit, lowercased
    let r = add(&["9001"], "a slip", &[("TASK_REGRESSES", "C44D9A14DC")]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        tasks().contains("- [ ] T03 [regresses: c44d9a14dc] a slip\n"),
        "{}",
        tasks()
    );
}
