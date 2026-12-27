// A heading that only names a task makes it no owner of another task's own section. Once the named task is ticked and its own section
// archived, that mention is all plan.md holds under its id, and read as its "section" it would refuse a tick that cites the named task, or
// a push, on another task's open block.

use super::super::tick_gate;
use super::{current, feature_at, repo, run, write_json, PLAN_TASKS};
use l7r_gate_core::ci::fixtures::{plan_files, task_files};

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_scope.
#[test]
fn a_ticked_task_named_in_an_open_task_s_heading_owns_none_of_its_section() {
    let root = repo();
    std::fs::create_dir_all(root.join("docs/settings")).unwrap();
    // reviewed whole with T06's template heading; T04 ticked and its section archived
    let template = PLAN_TASKS.replace("## T06 the wells", "## T06 (<why: the finding>)");
    let dir = feature_at(&root, Some(&template), None, "375-x");
    let boxes = "# Tasks\n\n- [x] T04 the drain\n- [ ] T05 the bath\n- [ ] T06 the wells\n";
    task_files(&dir, boxes);
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", &template));
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    // T06's builder fills its heading, naming the ticked T04; nobody has reviewed it yet
    let named = "## T06 (filed by T04's review) the wells";
    let plan = PLAN_TASKS.replace("## T06 the wells", named);
    plan_files(&dir, &plan);
    let ask = |t: &str| tick_gate(&dir, &root, None, t);
    // T05's tick asks T05's own section, never T06's open one
    assert_eq!(ask("T05"), (true, String::new()));
    // T06's own tick still owes it
    let (ok, why) = ask("T06");
    assert!(!ok && why.contains(named), "{why}");
    // a heading naming T04 that is no task's own answers to T04's tick; T05's tick, whose section does not cite T04, is asked nothing of it
    let shared = plan.replace(
        "# plan\n\n",
        "# plan\n\n## The drains (T04)\n\n- one drain a tub\n\n",
    );
    plan_files(&dir, shared);
    assert_eq!(ask("T05"), (true, String::new()));
    let (ok, why) = ask("T04");
    assert!(!ok && why.contains("## The drains (T04)"), "{why}");
}
