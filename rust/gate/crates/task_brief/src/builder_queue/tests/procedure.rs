// `make queue-add` copies a task line's `[procedure: <name>]` onto the entry as `procedure=<name>`, refusing a `PROCEDURE=` that
// differs from the line, and a bundle whose lines name different procedures.

use l7r_gate_core::ci::fixtures::put;

use super::ask;
use crate::told::layout_world;

// `make queue-add T=<t> F=9001 KIND=fix FILES=docs/a.md [PROCEDURE=<p>]`'s arguments.
fn add(t: &str, procedure: &str) -> [String; 10] {
    [t, "9001", "fix", "", "", "", "docs/a.md", "", "", procedure].map(str::to_owned)
}

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
// Asserts PROCEDURE_BY_TASK_KIND.one_procedure_a_brief.
#[test]
fn the_line_s_procedure_is_copied_and_a_differing_procedure_is_refused() {
    let (_dir, root) = layout_world("queue-add-procedure");
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T01 [kind: docs/tooling] [procedure: conversion] convert X\n- [ ] T02 [kind: local/tooling] plain\n- [ ] T03 [procedure: research] look\n- [ ] T04 [procedure: Bad] odd\n",
    );
    let queue = || std::fs::read_to_string(root.join("specs/9001-x/queue.txt")).unwrap_or_default();
    let said = |t: &str, p: &str| {
        let a = add(t, p);
        ask(
            "queue-add",
            &a.iter().map(String::as_str).collect::<Vec<_>>(),
            &root,
        )
    };
    // a PROCEDURE= the line lacks, or one naming another: refused, nothing written
    let r = said("T02", "conversion");
    assert_eq!(r.code, 2, "{}", r.stdout);
    assert!(r.stderr.contains("queue-add: refused - PROCEDURE=conversion, and T02's line carries no [procedure: ...]: the line's tag is the task's (make task-add PROCEDURE=), so give none or its own"), "{}", r.stderr);
    let r = said("T01", "research");
    assert!(
        r.stderr
            .contains("PROCEDURE=research, and T01's line carries [procedure: conversion]"),
        "{}",
        r.stderr
    );
    // a bundle whose lines differ: refused
    let r = said("T01,T02", "");
    assert!(r.stderr.contains("queue-add: refused - the bundle's lines name different procedures (T01 conversion, T02 none): queue each alone"), "{}", r.stderr);
    // a line whose tag does not read: refused, the line named
    let r = said("T04", "");
    assert!(
        r.stderr
            .contains("queue-add: refused - T04's line: `Bad` is no procedure name"),
        "{}",
        r.stderr
    );
    assert!(!queue().contains("T0"), "{}", queue());
    // copied from the line, and the same name given passes
    let r = said("T01", "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout
            .ends_with("T01 fix crates=- files=docs/a.md procedure=conversion\n"),
        "{}",
        r.stdout
    );
    let r = said("T03", "research");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        queue().ends_with("T03 fix crates=- files=docs/a.md procedure=research\n"),
        "{}",
        queue()
    );
    // a line with none writes none, and the file reads back with each entry's procedure
    assert_eq!(said("T02", "").code, 0);
    let entries = l7r_queue::builder_queue::parse(&queue()).unwrap();
    let got: Vec<&str> = entries.iter().map(|e| e.procedure.as_str()).collect();
    assert_eq!(got, ["conversion", "research", ""]);
}
