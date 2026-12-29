// `make task-add KIND=<kind>/<domain>` writes the kind tag (`[kind: <kind>/<domain>]`) after the line's leading tags, the mark by
// which `make pre-review-figures` counts follow-ups by category.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::ci::fixtures::task_files;

use super::env_of;
use super::{landed, quick_repo, words};

#[test]
fn kind_is_written_after_the_leading_tags_and_a_bad_form_is_refused() {
    let (_dir, root) = quick_repo("task-add-kind");
    task_files(&root.join("specs/open/features/9001-x"), "- [x] T01 done\n");
    put(&root, "specs/open/features/9001-x/plan.md", "");
    landed(&root);
    let add = |w: &[&str], title: &str, env: &[(&str, &str)]| {
        super::super::cli_with(&words(w), &root, title, &env_of(env))
    };
    let tasks = || super::listed(&root);
    // a form naming no kind: refused, nothing written, the form named
    let r = add(
        &["9001"],
        "the gate refuses",
        &[("TASK_KIND", "huge/tooling")],
    );
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("KIND=`huge/tooling` names no kind and domain: give KIND=<kind>/<domain>"),
        "{}",
        r.stderr
    );
    assert!(tasks().is_empty(), "{}", tasks());
    // given beside a title carrying its own tag: refused, one asked for
    let r = add(
        &["9001"],
        "[kind: local/map] x",
        &[("TASK_KIND", "local/map")],
    );
    assert_eq!(r.code, 2);
    assert!(
        r.stderr
            .contains("KIND= given, and the title carries its own [kind: ...]: give one"),
        "{}",
        r.stderr
    );
    // one that its words quote is no tag of its own, whether it reads or not
    let quotes = "a look quotes [kind: huge/x] in its words";
    let told = |env: &[(&str, &str)]| super::super::kind::written(quotes, &env_of(env), true);
    assert!(told(&[]).unwrap_err().stderr.contains("a task carries the"));
    let note = told(&[("TASK_FOLD_INTO", "T01")]);
    assert_eq!(note.map_err(|r| r.stderr), Ok(quotes.to_owned()));
    let r = add(&["9001"], quotes, &[("TASK_KIND", "huge/map")]);
    assert!(r.stderr.contains("KIND=`huge/map`"), "{}", r.stderr);
    // written after [bugfix] and the regression tag
    let r = add(
        &["9001", "--bugfix"],
        "the gate refuses",
        &[
            ("TASK_KIND", "local fix/tooling"),
            ("TASK_REGRESSES", "T01"),
        ],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        tasks().contains(
            "- [ ] T02 [bugfix] [regresses: T01] [kind: local/tooling] [rule: none: a test's own task] the gate refuses\n"
        ),
        "{}",
        tasks()
    );
    // Asserts TASK_APPROACH_ANSWERED.checklist_by_domain.
    // the section it writes asks tooling work its own items of the approach checklist, map work every one
    let plan = super::sections(&root);
    assert!(plan.contains("\n9. **Done, measured.**") && !plan.contains("**The search smell.**"));
    let r = add(&["9001"], "the wells", &[("TASK_KIND", "local/map")]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let plan = super::sections(&root);
    assert_eq!(plan.matches("**The search smell.**").count(), 1);
}

#[test]
fn make_task_add_s_own_filing_asks_every_box_its_kind() {
    let (_dir, root) = quick_repo("task-add-kind-asked");
    task_files(&root.join("specs/open/features/9001-x"), "- [ ] T01 open\n");
    put(&root, "specs/open/features/9001-x/plan.md", "");
    landed(&root);
    let add = |title: &str, env: &[(&str, &str)]| {
        super::cli_no_priority(&words(&["9001"]), &root, title, &env_of(env))
    };
    let tasks = || super::listed(&root);
    // none given: refused, nothing written, the form named
    let r = add("a slip", &[]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("a task carries the kind of change it makes, which make pre-review-figures counts the follow-ups it shakes out by (477 T343, the GM 2026-12-10): give KIND=<kind>/<domain>"), "{}", r.stderr);
    // Asserts TASK_APPROACH_ANSWERED.no_domain_refused: both checklists are named
    for page in [
        "docs/process/tooling-checklist.md",
        "docs/process/approach-checklist.md",
    ] {
        assert!(r.stderr.contains(page), "{}", r.stderr);
    }
    assert!(!tasks().contains("a slip"), "{}", tasks());
    // a title's own tag, malformed: refused; well formed: filed as it is
    let r = add("[kind: soon/x] a slip", &[]);
    assert_eq!(r.code, 2);
    assert!(
        r.stderr
            .contains("the title's kind tag: `soon/x` names no kind"),
        "{}",
        r.stderr
    );
    // a speed filing is [perf], its benefit asked
    let r = add(
        "[kind: speed/map] a slow page",
        &[("TASK_BENEFIT", "2 min/day, GUESS"), ("TASK_BLOCKING", "0")],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        tasks().contains(
            "- [ ] T02 [perf] [kind: speed/map] [benefit: 2 min/day, GUESS] [questions: Aim, Lane, Speed-up] a slow page\n"
        ),
        "{}",
        tasks()
    );
    // a note under another task has no file of its own: no kind asked
    let r = add("a note", &[("TASK_FOLD_INTO", "T02")]);
    assert!(
        !r.stderr.contains("the kind of change it makes"),
        "{}",
        r.stderr
    );
    assert!(tasks().contains("a note"), "{}{}", r.stderr, tasks());
}
