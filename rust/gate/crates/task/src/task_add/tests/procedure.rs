//! 485 T02 (plan D1): `make task-add PROCEDURE=<name>` writes `[procedure: <name>]` after the line's leading tags, its kind tag
//! among them, accepting a name with a procedure file or on US3's list with none, refusing one with neither.

use l7r_gate_core::ci::fixtures::put;

use super::{landed, quick_repo, words};
use crate::tests::env_of;

#[test]
fn procedure_is_written_beside_the_kind_and_a_name_with_neither_file_nor_list_is_refused() {
    let (_dir, root) = quick_repo("task-add-procedure");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    put(&root, "specs/9001-x/plan.md", "");
    put(
        &root,
        "docs/process/procedures/conversion.md",
        "## Opening check\n\nreplaces: nothing\n\n- a\n\n## Working checklist\n\n- b\n  - Pitfall: c\n\n## Close-out\n\n- d\n",
    );
    landed(&root);
    let add = |title: &str, env: &[(&str, &str)]| {
        super::super::cli_kind_with(&words(&["9001"]), &root, title, &env_of(env))
    };
    let tasks = || std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    // neither a file nor US3's list: refused, nothing written, both named
    let r = add(
        "the gate refuses",
        &[
            ("TASK_KIND", "local/tooling"),
            ("TASK_PROCEDURE", "convert"),
        ],
    );
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(
        r.stderr.contains("task-add: refused, nothing written - PROCEDURE=: `convert` has no procedure file (docs/process/procedures/convert.md) and is none of the kinds"),
        "{}",
        r.stderr
    );
    assert!(!tasks().contains("T02"), "{}", tasks());
    // given beside a title carrying its own tag: refused, one asked for
    let r = add(
        "[procedure: tooling] x",
        &[
            ("TASK_KIND", "local/tooling"),
            ("TASK_PROCEDURE", "tooling"),
        ],
    );
    assert_eq!(r.code, 2);
    assert!(
        r.stderr
            .contains("PROCEDURE= given, and the title carries its own [procedure: ...]: give one"),
        "{}",
        r.stderr
    );
    // a title's own tag naming neither: refused too
    let r = add("[procedure: convert] x", &[("TASK_KIND", "local/tooling")]);
    assert_eq!(r.code, 2);
    assert!(
        r.stderr
            .contains("the title's procedure tag: `convert` has no procedure file"),
        "{}",
        r.stderr
    );
    // a name with a file: written after the kind tag
    let r = add(
        "[bugfix] the gate refuses",
        &[
            ("TASK_KIND", "local/tooling"),
            ("TASK_PROCEDURE", "conversion"),
        ],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        tasks().contains(
            "- [ ] T02 [bugfix] [kind: local/tooling] [procedure: conversion] the gate refuses\n"
        ),
        "{}",
        tasks()
    );
    // US3's name with no file: written, its task running the default
    let r = add(
        "a research task",
        &[("TASK_KIND", "docs/map"), ("TASK_PROCEDURE", "research")],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        tasks().contains("- [ ] T03 [kind: docs/map] [procedure: research] a research task\n"),
        "{}",
        tasks()
    );
}

/// 485 T17: a conversion's line is held to its opening check's ident rule at filing (483 T59's brief was refused for `names 0
/// idents in backticks`): a bare ident with its directory is wrapped in backticks, none, two or one with no directory refused.
#[test]
fn a_conversion_names_its_one_ident_in_backticks_at_filing() {
    let (_dir, root) = quick_repo("task-add-conversion");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    put(&root, "specs/9001-x/plan.md", "");
    put(
        &root,
        "docs/process/procedures/process-decision-conversion.md",
        "## Opening check\n\nreplaces: plan review\n\n- a\n\n## Working checklist\n\n- b\n  - Pitfall: c\n\n## Close-out\n\n- make procedure-close\n",
    );
    put(&root, "docs/process/NO_POLLING/what.md", "x\n");
    put(&root, "docs/process/GATE_FIRST/what.md", "x\n");
    landed(&root);
    let add = |title: &str| {
        super::super::cli_kind_with(
            &words(&["9001"]),
            &root,
            title,
            &env_of(&[
                ("TASK_KIND", "docs/tooling"),
                ("TASK_PROCEDURE", "process-decision-conversion"),
            ]),
        )
    };
    let tasks = || std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    // a bare ident whose directory stands: wrapped, a code span's text left alone
    let r = add("convert NO_POLLING to the format, `make quick NO_POLLING` GM-clean");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        tasks().contains("[procedure: process-decision-conversion] convert `NO_POLLING` to the format, `make quick NO_POLLING` GM-clean\n"),
        "{}",
        tasks()
    );
    assert!(
        r.stderr.contains("task-add: `NO_POLLING` put in backticks"),
        "{}",
        r.stderr
    );
    // already in backticks: written as given
    let r = add("convert `GATE_FIRST`");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(tasks().contains("] convert `GATE_FIRST`\n"), "{}", tasks());
    // none, two bare, two in backticks, or one with no directory: refused, nothing written, what it needs said
    for (title, why) in [
        (
            "convert the polling rule",
            "names no ident of a docs/process/<IDENT>/ directory",
        ),
        (
            "convert NO_POLLING and GATE_FIRST",
            "names 2 idents of docs/process/ directories (GATE_FIRST, NO_POLLING)",
        ),
        (
            "convert `NO_POLLING` and `GATE_FIRST`",
            "names 2 idents in backticks (`GATE_FIRST`, `NO_POLLING`)",
        ),
        ("convert `NO_SUCH`", "docs/process/NO_SUCH/ is no directory"),
    ] {
        let r = add(title);
        assert_eq!(r.code, 2, "{title}: {}", r.stderr);
        assert!(r.stderr.contains("task-add: refused, nothing written - procedure process-decision-conversion's opening check: its line "), "{}", r.stderr);
        assert!(r.stderr.contains(why), "{title}: {}", r.stderr);
    }
    assert!(!tasks().contains("T04"), "{}", tasks());
}
