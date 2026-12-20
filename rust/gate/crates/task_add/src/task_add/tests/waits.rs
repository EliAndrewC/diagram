// 494 T60: a `(waits:` clause no tool can read is refused at its filing. Until then it was filed and read as no wait: 490 T92's
// builder started with T91 open, 2026-12-19.

use l7r_gate_core::ci::fixtures::put;

use super::{landed, quick_repo, words};
use crate::tests::env_of;

#[test]
fn a_waits_clause_no_tool_can_read_is_refused_with_the_forms_and_a_list_is_filed() {
    let (_dir, root) = quick_repo("task-add-waits");
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T01 one\n- [ ] T02 two\n",
    );
    put(&root, "specs/9001-x/plan.md", "");
    landed(&root);
    let add = |title: &str| {
        let env = [("TASK_KIND", "local/tooling")];
        super::super::cli_with(&words(&["9001"]), &root, title, &env_of(&env))
    };
    let tasks = || std::fs::read_to_string(root.join("specs/9001-x/tasks.md")).unwrap();
    let r = add("(waits: T01 and then T02) the third");
    assert_eq!(r.code, 2, "{}{}", r.stdout, r.stderr);
    for said in [
        "task-add: refused, nothing written - ",
        "`(waits: T01 and then T02)`",
        "(waits: T1, T3-T5 land)",
    ] {
        assert!(r.stderr.contains(said), "{said}: {}", r.stderr);
    }
    assert!(!tasks().contains("the third"), "{}", tasks());
    let r = add("(waits: T01, T02 land) the third");
    assert_eq!(r.code, 0, "{}", r.stderr);
    let filed = "- [ ] T03 [kind: local/tooling] (waits: T01, T02 land) the third\n";
    assert!(tasks().contains(filed), "{}", tasks());
}
