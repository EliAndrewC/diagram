// 485 T02 (plan D1): `make task-add PROCEDURE=<name>` writes `[procedure: <name>]` after the line's leading tags, its kind tag
// among them, accepting a name with a procedure file or on US3's list with none, refusing one with neither.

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
        &[
            ("TASK_KIND", "docs/map"),
            ("TASK_PROCEDURE", "research"),
            ("TASK_LANDS_CODE", "a script the task writes"),
        ],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        tasks().contains("- [ ] T03 [kind: docs/map] [procedure: research] a research task\n"),
        "{}",
        tasks()
    );
}

// 485 T17: a conversion's line is held to its opening check's ident rule at filing (483 T59's brief was refused for `names 0
// idents in backticks`): a bare ident with its directory is wrapped in backticks, none, two or one with no directory refused.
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

// 485 T18: a conversion's filing writes its queue entry with the `files=` its opening check reads (483 T59's second brief was
// refused "its queue entries declare no files="): the ident's directory and every file citing it by `PROCESS:`, the procedure
// copied; from a tree that is not the clone, whose queue every reader reads, the entry is not written and its command said.
#[test]
fn a_conversion_s_filing_queues_it_with_its_files() {
    let (_dir, root) = quick_repo("task-add-conversion-queue");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    put(&root, "specs/9001-x/plan.md", "");
    put(
        &root,
        "docs/process/procedures/process-decision-conversion.md",
        "## Opening check\n\nreplaces: plan review\n\n- a\n\n## Working checklist\n\n- b\n  - Pitfall: c\n\n## Close-out\n\n- make procedure-close\n",
    );
    put(
        &root,
        "docs/process/NO_POLLING/what.md",
        "<!-- PROCESS: NO_POLLING -->\n",
    );
    put(
        &root,
        "rust/cites.rs",
        "// PROCESS: GATE_FIRST, NO_POLLING\n",
    );
    put(&root, "rust/other.rs", "// PROCESS: NO_POLLING_TOO\n");
    put(
        &root,
        "scripts/prose.md",
        "NO_POLLING, named but not cited\n",
    );
    landed(&root);
    let env = env_of(&[
        ("TASK_KIND", "docs/tooling"),
        ("TASK_PROCEDURE", "process-decision-conversion"),
    ]);
    let r = super::super::cli_kind_with(&words(&["9001"]), &root, "convert `NO_POLLING`", &env);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let queue = std::fs::read_to_string(root.join("specs/9001-x/queue.txt")).unwrap_or_default();
    assert!(
        queue.contains("\nT02 fix crates=- files=docs/process/NO_POLLING,rust/cites.rs procedure=process-decision-conversion\n"),
        "{queue}"
    );
    assert!(
        r.stdout.contains("task-add: T02 queued - queue-add: "),
        "{}",
        r.stdout
    );
    // a task that runs no conversion: no entry
    let r = super::super::cli_kind_with(
        &words(&["9001"]),
        &root,
        "x",
        &env_of(&[
            ("TASK_KIND", "docs/tooling"),
            ("TASK_LANDS_CODE", "a script the task writes"),
        ]),
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let queue = std::fs::read_to_string(root.join("specs/9001-x/queue.txt")).unwrap();
    assert!(!queue.contains("T03"), "{queue}");
    // from a pool tree: the box kept, the entry's command said for the clone
    let b1 = super::tree(&root, "b1");
    let r = super::super::cli_kind_with(&words(&["9001"]), &b1, "convert `NO_POLLING` again", &env);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("task-add: T04 not queued - queue-add: refused - run it in the clone"),
        "{}",
        r.stderr
    );
    assert!(
        r.stderr.contains(
            "make queue-add F=9001 T=T04 KIND=fix FILES=\"docs/process/NO_POLLING rust/cites.rs\""
        ),
        "{}",
        r.stderr
    );
}

// RED FIRST, 485 T132: a verdict-apply step is no task - the close-out cycle dispatches the `verdict-apply` agent on a format
// verdict, nothing filed or briefed - so a filing naming it, by PROCEDURE= or its own tag, is refused with nothing written.
#[test]
fn a_verdict_apply_filing_is_refused_as_no_task() {
    let (_dir, root) = quick_repo("task-add-procedure-apply");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    put(&root, "specs/9001-x/plan.md", "");
    put(
        &root,
        "docs/process/procedures/verdict-apply.md",
        "## Opening check\n\nreplaces: plan review\n\n- a\n\n## Working checklist\n\n- b\n\n## Close-out\n\n- make procedure-close\n",
    );
    landed(&root);
    let tasks = || std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    for (title, given) in [
        ("apply it", "verdict-apply"),
        ("[procedure: verdict-apply] apply it", ""),
    ] {
        let env: Vec<(&str, &str)> = [("TASK_KIND", "local/tooling"), ("TASK_PROCEDURE", given)]
            .into_iter()
            .filter(|(_, v)| !v.is_empty())
            .collect();
        let r = super::super::cli_kind_with(&words(&["9001"]), &root, title, &env_of(&env));
        assert_eq!(r.code, 2, "{}", r.stderr);
        assert!(r.stderr.contains("procedure verdict-apply is no task's: the close-out cycle dispatches the verdict-apply agent"), "{}", r.stderr);
        assert!(!tasks().contains("T02"), "{}", tasks());
    }
}

// RED FIRST, 477 T604: `make task-add WAITS=` writes a conversion's queue entry waiting on the tasks named - 485 T136-T140, filed
// while T130-T135 were open, were queued READY and stood an hour so; a filing that queues nothing says WAITS= went unused.
#[test]
fn a_conversion_s_filing_queues_it_with_its_waits() {
    let (_dir, root) = quick_repo("task-add-conversion-waits");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    put(&root, "specs/9001-x/plan.md", "");
    put(
        &root,
        "docs/process/procedures/process-decision-conversion.md",
        "## Opening check\n\nreplaces: plan review\n\n- a\n\n## Working checklist\n\n- b\n  - Pitfall: c\n\n## Close-out\n\n- make procedure-close\n",
    );
    put(&root, "docs/process/NO_POLLING/what.md", "x\n");
    landed(&root);
    let env = env_of(&[
        ("TASK_KIND", "docs/tooling"),
        ("TASK_PROCEDURE", "process-decision-conversion"),
        ("TASK_WAITS", "T01"),
    ]);
    let r = super::super::cli_kind_with(&words(&["9001"]), &root, "convert `NO_POLLING`", &env);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let queue = std::fs::read_to_string(root.join("specs/9001-x/queue.txt")).unwrap_or_default();
    assert!(
        queue.contains("\nT02 fix crates=- files=docs/process/NO_POLLING procedure=process-decision-conversion waits=T01\n"),
        "{queue}"
    );
    // a filing that queues nothing: WAITS= said unused, the box kept
    let r = super::super::cli_kind_with(
        &words(&["9001"]),
        &root,
        "x",
        &env_of(&[
            ("TASK_KIND", "docs/tooling"),
            ("TASK_WAITS", "T01"),
            ("TASK_LANDS_CODE", "a script the task writes"),
        ]),
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stderr.contains("task-add: WAITS=T01 unused - T03 is no conversion, the one filing task-add queues: make queue-add F=9001 T=T03 KIND=<kind> WAITS=\"T01\" queues it waiting"),
        "{}",
        r.stderr
    );
}

// RED FIRST, 485 T169: a conversion's queue entry lists the test files of each code file citing the ident (`tested_behaviors_stated`,
// 485 T131, reads them for the card's rules) - 485 T140 added builder_confine_hooks/tests.rs and spec_commit_hooks/tests.rs to its
// `files=` by hand, since the close-out's scope refuses a comment-only change of a file neither declared nor citing. A guard's
// file brings its suite; a file citing nothing brings none.
#[test]
fn a_conversion_s_queue_entry_lists_its_citing_files_tests() {
    let (_dir, root) = quick_repo("task-add-conversion-tests");
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    put(&root, "specs/9001-x/plan.md", "");
    put(
        &root,
        "docs/process/procedures/process-decision-conversion.md",
        "## Opening check\n\nreplaces: plan review\n\n- a\n\n## Working checklist\n\n- b\n  - Pitfall: c\n\n## Close-out\n\n- make procedure-close\n",
    );
    put(&root, "docs/process/NO_POLLING/what.md", "x\n");
    put(&root, "rust/a/cites.rs", "// PROCESS: NO_POLLING\n");
    put(&root, "rust/a/cites/tests.rs", "#[test]\nfn t() {}\n");
    put(&root, "rust/a/cites/tests/more.rs", "#[test]\nfn u() {}\n");
    put(&root, "rust/a/tests/cites.rs", "#[test]\nfn v() {}\n");
    put(
        &root,
        "rust/guard/src/guards/no_poll_hooks.rs",
        "// PROCESS: NO_POLLING\n",
    );
    put(&root, "tests/hooks/test-no-poll-hooks.sh", "x\n");
    put(&root, "rust/b/quiet.rs", "// nothing cited\n");
    put(&root, "rust/b/quiet/tests.rs", "#[test]\nfn w() {}\n");
    landed(&root);
    let env = env_of(&[
        ("TASK_KIND", "docs/tooling"),
        ("TASK_PROCEDURE", "process-decision-conversion"),
    ]);
    let r = super::super::cli_kind_with(&words(&["9001"]), &root, "convert `NO_POLLING`", &env);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let queue = std::fs::read_to_string(root.join("specs/9001-x/queue.txt")).unwrap_or_default();
    assert!(
        queue.contains("\nT02 fix crates=- files=docs/process/NO_POLLING,rust/a/cites.rs,rust/guard/src/guards/no_poll_hooks.rs,rust/a/cites/tests.rs,rust/a/cites/tests/more.rs,rust/a/tests/cites.rs,tests/hooks/test-no-poll-hooks.sh procedure=process-decision-conversion\n"),
        "{queue}"
    );
}
