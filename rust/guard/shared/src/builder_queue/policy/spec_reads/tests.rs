//! The ranking's spec reads (472 T13). `GUARD_EDIT_OK`: 477 T329 the plan read whole, its rolled-over parts too.

use crate::speckit::archive::plan_parts::{END, MARK};

/// 477 T329: a plan rolled over into `plan/` parts is read whole, so a checklist heading in a part is the plan's.
#[test]
fn a_rolled_over_plan_is_read_with_its_parts() {
    let plan = format!("# plan\n\n{MARK}\n- `plan/01-t5.md`\n{END}\n\n### T9 (why)\n");
    let read = |n: &str| match n {
        "tasks.md" => "- [ ] T5 perf\n".to_owned(),
        "plan.md" => plan.clone(),
        "plan/01-t5.md" => "<!-- Part 1 -->\n\n### T5 Performance checklist\n".to_owned(),
        _ => String::new(),
    };
    let (open, text) = super::boxes_by(&read);
    assert_eq!(open, [("T5".to_owned(), "perf".to_owned())]);
    assert_eq!(
        text,
        "# plan\n\n### T5 Performance checklist\n### T9 (why)\n"
    );
}
