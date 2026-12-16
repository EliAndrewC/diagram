// 485 T04 (plan D5): a hand-in whose every task runs a procedure replacing the plan review puts its section's asks off, as a build
// half's are - its close-out is the session's dispatch after the hand-in; a hand-in with any other task owes them as its kind does.

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_task::tick::Section;
use l7r_shared::tempdir::TempDir;

use super::super::procedure::section_for;

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_hand_in_of_procedure_tasks_alone_puts_the_section_off() {
    let dir = TempDir::new("hand-in-procedure");
    let root = dir.path();
    put(root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    put(
        root,
        "specs/9001-x/tasks.md",
        "- [ ] T01 [procedure: conv] a\n- [ ] T02 b\n- [ ] T03 [procedure: conv] c\n",
    );
    let d = root.join("specs/9001-x");
    let of = |tasks: &[&str], kind: &str| {
        let tasks: Vec<String> = tasks.iter().map(|t| (*t).to_owned()).collect();
        section_for(kind, &d, &tasks)
    };
    assert_eq!(of(&["T01", "T03"], "fix"), Section::Closing);
    assert_eq!(of(&["T01", "T02"], "fix"), Section::HandIn);
    assert_eq!(of(&["T02"], "build-half"), Section::Closing);
    assert_eq!(of(&[], "fix"), Section::HandIn);
}

// RED FIRST (485 T77): a hand-in mixing a procedure task with a default one asks nothing of the procedure task's close-out - its
// close-out runs after the hand-in (PLAN_REVIEWED_BEFORE_TICK's why.md: "The builder's stop and the hand-in ask nothing of it") -
// while a tick of it, at `Section::Owed`, still holds it there
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_mixed_hand_in_asks_nothing_of_its_procedure_task_s_close_out() {
    let dir = TempDir::new("hand-in-procedure-mixed");
    let root = dir.path();
    put(root, "docs/process/procedures/conv.md", "# x\n\n## Opening check\n\nreplaces: plan review\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n");
    put(
        root,
        "specs/9001-x/tasks.md",
        "- [ ] T01 [procedure: conv] a\n- [ ] T02 b\n",
    );
    put(root, "specs/9001-x/plan.md", "# plan\n");
    let d = root.join("specs/9001-x");
    let tree = root.to_string_lossy().into_owned();
    let env = move |k: &str| (k == "L7R_GATE_TREE").then(|| tree.clone());
    let tasks = vec!["T01".to_owned(), "T02".to_owned()];
    let asked = |section: Section| {
        let one = ["T01".to_owned()];
        l7r_gate_task::tick::checks_of(root, &d, "n", (&one, &[]), false, &env, section)
            .unwrap()
            .remove(0)
            .refusal
    };
    let got = asked(section_for("fix", &d, &tasks));
    assert!(!got.contains("close-out is unrecorded"), "{got}");
    let tick = asked(Section::Owed);
    assert!(tick.contains("close-out is unrecorded"), "{tick}");
}
