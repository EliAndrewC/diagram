//! 485 T04 (plan D5): a hand-in whose every task runs a procedure replacing the plan review puts its section's asks off, as a build
//! half's are - its close-out is the session's dispatch after the hand-in; a hand-in with any other task owes them as its kind does.

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_task::tick::Section;
use l7r_shared::tempdir::TempDir;

use super::super::procedure::section_for;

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
    assert_eq!(of(&["T01", "T02"], "fix"), Section::Owed);
    assert_eq!(of(&["T02"], "build-half"), Section::Closing);
    assert_eq!(of(&[], "fix"), Section::Owed);
}
