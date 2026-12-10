//! 477 T238: a plan rolled over into `plan/` parts is read whole by the tick, and a built-inside task's stub taken from its part.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::put;

use super::super::tick;
use super::words;
use crate::tests::{ask, repo, root_of};

/// 477 T238: a plan rolled over into `plan/` parts - the host's section and the absorbed task's stub in a part - is read whole by the
/// tick, and the stub is taken from the part holding it.
#[test]
fn a_rolled_over_plan_s_stub_is_taken_from_its_part() {
    let dir = repo("built-inside-parts");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    let host = "## T01 the task\n\n### T01 Approach (checklist part A)\n\n1. **one** answered\n\nBuilt here: T05 - the half it absorbed\n\n";
    let stub = l7r_gate_plan::plan::template::stubs("T05")[1].clone();
    let mut plan = format!("# plan\n\n## Task sections\n\n{host}{stub}\n");
    for n in 20..=31 {
        let _ = write!(plan, "## T{n} the task\n\n- {}\n\n", "a word ".repeat(285));
    }
    put(&root, "specs/9001-x/plan.md", &plan);
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T01 host\n- [ ] T05 absorbed\n",
    );
    let sec = l7r_shared::plan_text::task_sections(&plan)
        .remove("T01")
        .unwrap();
    let digest = l7r_shared::sha256::hex(sec.as_bytes());
    let review = format!(
        "{{\"tasks\": {{\"T01\": {{\"verdict\": \"CLEAR\", \"section_sha256\": \"{digest}\"}}}}}}"
    );
    put(&root, "specs/9001-x/plan-review.json", &review);
    let parts = l7r_shared::speckit::archive::plan_parts::write(&d).unwrap();
    assert!(!std::fs::read_to_string(d.join("plan.md"))
        .unwrap()
        .contains("Built here"));
    let mut b = ask(&root, &d, "T05", "landed in batch");
    b.landing = words(&["T05", "T01"]);
    let ticked = tick(&b, false, true);
    assert_eq!(ticked.code, 0, "{}", ticked.stderr);
    let said = format!("its unfilled plan stub removed from 9001-x/{}", parts[0]);
    assert!(ticked.stdout.contains(&said), "{}", ticked.stdout);
    let part = std::fs::read_to_string(d.join(&parts[0])).unwrap();
    assert!(!part.contains("### T05") && part.contains("Built here: T05"));
}
