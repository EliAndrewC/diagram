//! 461 T220: `make task-add` asks a performance task for its expected benefit (the GM 2026-11-30: "you are appropriately
//! prioritizing these efficiency / performance tasks according to how important they are, i.e. how much benefit they are expected to
//! grant?") - `BENEFIT="<n> min/day|turns/day, <source>"` written on its line, refused without it, `BENEFIT_OK="<reason>"` the escape
//! for an unknown, written `[benefit: unknown, GUESS]`.

use l7r_gate_core::ci::fixtures::put;

use super::{landed, quick_repo, words};
use crate::tests::env_of;

/// The line `make task-add` wrote for `id` in `root`'s feature 9001, after its id.
fn title_of(root: &std::path::Path, id: &str) -> String {
    let tasks = std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    let head = format!("- [ ] {id} ");
    let line = tasks.lines().find(|l| l.starts_with(&head)).unwrap();
    line[head.len()..].to_owned()
}

#[test]
fn a_performance_task_is_refused_without_its_benefit_and_filed_with_it() {
    let (_dir, root) = quick_repo("task-add-benefit");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    put(&root, "specs/9001-x/plan.md", "");
    landed(&root);
    let add = |w: &[&str], title: &str, env: &[(&str, &str)]| {
        super::super::cli_with(&words(w), &root, title, &env_of(env))
    };
    // a [perf] title and PERF=1, each with no BENEFIT=: refused, nothing written, the form named
    for (w, title) in [
        (&["9001"][..], "[perf] a faster loop"),
        (&["9001", "--performance"][..], "a faster gate"),
    ] {
        let r = add(w, title, &[]);
        assert_eq!(r.code, 2, "{}", r.stderr);
        assert!(
            r.stderr.contains("BENEFIT=\"<n> min/day, <source>\""),
            "{}",
            r.stderr
        );
        assert!(r.stderr.contains("BENEFIT_OK=\"<reason>\""), "{}", r.stderr);
    }
    assert_eq!(
        std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap(),
        "- [x] T01 done\n"
    );
    // a malformed estimate is refused naming what is wrong
    let r = add(
        &["9001"],
        "[perf] a faster loop",
        &[("TASK_BENEFIT", "lots, GUESS")],
    );
    assert_eq!(r.code, 2);
    assert!(
        r.stderr.contains("no unit after the number"),
        "{}",
        r.stderr
    );
    // given beside a title carrying its own field: refused, one estimate asked for (464 T155)
    let r = add(
        &["9001"],
        "[perf] [benefit: 2 min/day, GUESS] a faster loop",
        &[("TASK_BENEFIT", "30 min/day, GUESS")],
    );
    assert_eq!(r.code, 2);
    assert!(r
        .stderr
        .contains("BENEFIT= given, and the title carries its own"));
    // given, it is written after the line's leading tags
    let r = add(
        &["9001"],
        "[perf] a faster loop",
        &[("TASK_BENEFIT", "30 min/day, docs/records/measurements/x.md")],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        title_of(&root, "T02"),
        "[perf] [benefit: 30 min/day, docs/records/measurements/x.md] a faster loop"
    );
    let r = add(
        &["9001", "--performance"],
        "a faster gate",
        &[("TASK_BENEFIT", "4 turns/day, GUESS")],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        title_of(&root, "T03"),
        "[benefit: 4 turns/day, GUESS] a faster gate"
    );
    // an unknown: BENEFIT_OK with a reason files it marked unknown, GUESS; with no reason it is refused
    let r = add(&["9001"], "[perf] a measurement", &[("BENEFIT_OK", "x")]);
    assert_eq!(r.code, 2, "{}", r.stderr);
    let r = add(
        &["9001"],
        "[perf] a measurement",
        &[("BENEFIT_OK", "where time goes is unmeasured")],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        title_of(&root, "T04"),
        "[perf] [benefit: unknown, GUESS] a measurement"
    );
    // a title carrying its own field needs no BENEFIT=; a plain task needs none
    let r = add(&["9001"], "[perf] [benefit: 2 min/day, GUESS] a cut", &[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(add(&["9001"], "a plain task", &[]).code, 0);
}

/// 461 T227 (lane-31's review f52): a `[perf]` title carrying its own field is read by `value`, so a malformed one is refused with
/// its error, never filed to read as unestimated; `unknown, GUESS` is the one inside `value` refuses that stands.
#[test]
fn a_performance_title_s_own_field_is_read_and_a_malformed_one_refused() {
    let (_dir, root) = quick_repo("task-add-benefit-own");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    put(&root, "specs/9001-x/plan.md", "");
    landed(&root);
    let add =
        |w: &[&str], title: &str| super::super::cli_with(&words(w), &root, title, &env_of(&[]));
    for (w, title, why) in [
        (
            &["9001"][..],
            "[perf] [benefit: 30 min, GUESS] a cut",
            "its unit is neither",
        ),
        (
            &["9001"][..],
            "[perf] [benefit: 30 min/day] a cut",
            "no `, <source>` after the figure",
        ),
        (
            &["9001", "--performance"][..],
            "[benefit: lots, GUESS] a cut",
            "no unit after the number",
        ),
        (
            &["9001"][..],
            "[perf] [benefit: 30 min/day, GUESS a cut",
            "no closing `]`",
        ),
    ] {
        let r = add(w, title);
        assert_eq!(r.code, 2, "{title}: {}", r.stderr);
        assert!(r.stderr.contains(why), "{title}: {}", r.stderr);
    }
    assert_eq!(
        std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap(),
        "- [x] T01 done\n"
    );
    let r = add(&["9001"], "[perf] [benefit: unknown, GUESS] a measurement");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        title_of(&root, "T02"),
        "[perf] [benefit: unknown, GUESS] a measurement"
    );
}
