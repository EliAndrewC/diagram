// `make task-add REGRESSES=<commit or task>` writes the regression tag (`[regresses: <ref>]`) after the line's leading tags, the
// mark by which `make task-time` and `make feature-report` count a regression.

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_core::ci::fixtures::task_files;

use super::env_of;
use super::{landed, quick_repo, words};

#[test]
fn regresses_is_written_after_the_leading_tags_and_a_bad_form_is_refused() {
    let (_dir, root) = quick_repo("task-add-regresses");
    task_files(&root.join("specs/open/features/9001-x"), "- [x] T01 done\n");
    put(&root, "specs/open/features/9001-x/plan.md", "");
    landed(&root);
    let add = |w: &[&str], title: &str, env: &[(&str, &str)]| {
        super::super::cli_with(&words(w), &root, title, &env_of(env))
    };
    let tasks = || super::listed(&root);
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
    assert_eq!(tasks(), "# Tasks\n");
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
        tasks().contains(
            "- [ ] T02 [bugfix] [regresses: 468 T63] [rule: unsettled] the gate refuses\n"
        ),
        "{}",
        tasks()
    );
    // a commit, lowercased
    let r = add(&["9001"], "a slip", &[("TASK_REGRESSES", "C44D9A14DC")]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        tasks().contains("- [ ] T03 [regresses: c44d9a14dc] [rule: unsettled] a slip\n"),
        "{}",
        tasks()
    );
}
