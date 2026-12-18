// THE FILING CHECKLIST ASKED AT FILING (489 T89; the GM 2026-12-18: "the checklist at filing replacing the plan review"): a
// measurement task, and one whose kind is `docs`, is filed with the first three answers of the plan gate's filing checklist
// (`l7r_gate_plan::plan::checklist`) - `FIGURES=`, `POPULATION=` and `BEFORE=` (`TASK_FIGURES` and so on) - written into its plan
// section, the last, what is left, its builder's at the hand-in. Any other filing may give them. A `docs` or measurement task that
// will land code says so in `LANDS_CODE="<what code>"` (recorded) and is reviewed as before. WHY: both measurements whose plan review
// was BLOCKED had left the sample or the order out of the line they were filed with (489 T82), where asking costs no work redone.
//
// Asked nothing: a note under another box (`FOLD_INTO=`), a close-out's fix round (`CLOSE_OUT=`, filed by the saved workflow), a
// procedure whose opening check stands in the review's place, a SECTION= file that carries the checklist, the tier review's carry, and
// any filing past review-tier `builder`, where a builder writes no section.

use std::path::Path;

use l7r_gate_plan::plan::checklist::{as_filed, carries};
use l7r_shared::builder_queue::policy::measurement;
use l7r_shared::escape::enough;
use l7r_shared::procedure::{find, of as procedure, Replaces};

use super::{one_line, record, strip};
use crate::tick::Env;
use crate::{reply, Reply};

// Is `title` one whose filing is asked the checklist: a measurement's, or of kind `docs`, and run by no procedure that stands in the
// plan review's place?
fn owes(title: &str, root: &Path) -> bool {
    let docs = l7r_gate_core::change_kind::of(title)
        .and_then(Result::ok)
        .is_some_and(|tag| tag.kind.word == "docs");
    let replaced = || {
        procedure(title)
            .and_then(Result::ok)
            .and_then(|name| find(root, &name).ok().flatten())
            .is_some_and(|p| p.replaces == Replaces::PlanReview)
    };
    (docs || measurement(title)) && !replaced()
}

// The checklist filing `title` writes after its section, `{T}` for the id, "" where it carries none; or the refusal, nothing written.
// `at` is the tree and the feature's directory, `section` the SECTION= file, a directory where none is given, `need` whether `make task-add` itself files.
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.blocks_judged
pub(super) fn asked(
    (root, d): (&Path, &Path),
    title: &str,
    section: &Path,
    env: Env,
    need: bool,
) -> Result<String, Reply> {
    let refuse = |why: &str| {
        let said = format!("task-add: refused, nothing written - {why}\n");
        Err(reply(String::new(), said, 2))
    };
    let read = |name: &str| strip(&one_line(&env(name).unwrap_or_default())).to_owned();
    let answers = ["TASK_FIGURES", "TASK_POPULATION", "TASK_BEFORE"].map(read);
    let elsewhere = ["TASK_FOLD_INTO", "TASK_CLOSE_OUT"]
        .iter()
        .any(|name| !read(name).is_empty());
    if elsewhere || carries(&std::fs::read_to_string(section).unwrap_or_default()) {
        return Ok(String::new());
    }
    if answers.iter().all(String::is_empty) {
        let builder = l7r_shared::tiers::review_tier_at(d).at_builder();
        if !(need && builder && owes(title, root)) {
            return Ok(String::new());
        }
        let code = read("TASK_LANDS_CODE");
        if enough(&code) {
            record("escaped", &code, "LANDS_CODE");
            return Ok(String::new());
        }
        if !code.is_empty() {
            return refuse("LANDS_CODE needs a REASON, not just a value - two words and eight characters: what code the task lands");
        }
    }
    as_filed(&answers).or_else(|missing| {
        refuse(&format!("a measurement task, and a task landing no code, is filed with its filing checklist in place of the plan review (489 T89): give {missing}; one that lands code: LANDS_CODE=\"<what code>\" (recorded), and it is reviewed"))
    })
}
