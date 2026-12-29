// THE FILING CHECKLIST ASKED AT FILING, in place of a plan review. A measurement task, and one whose kind is `docs`, is filed with the
// first three answers of the plan gate's filing checklist (`karo_gate_plan::plan::checklist`): `FIGURES=`, `POPULATION=` and `BEFORE=`.
// They are written into its plan section, and the last, what is left, is its builder's to answer at the hand-in. A measurement that
// leaves its sample or its order out is what a review would block, and asking for them at filing costs no work redone. Any other filing
// may give them. A `docs` or measurement task that would land code is refused before this ([`super::compiler`]).
//
// A task given the Measurement question list (`TYPE=` names Measurement) is asked none of the three, which that list holds: where the
// checklist would stand, its section says so in one line, and a filing that gives them all the same is refused, so that no answer is
// written twice.
//
// Not asked: a note under another box (`FOLD_INTO=`); a close-out's fix round (`CLOSE_OUT=`), which the saved workflow files; a task
// whose procedure's opening check stands in the review's place; a SECTION= file that carries the checklist; the tier review's carry;
// and any filing past review-tier `builder`, where a builder writes no section.

use std::path::Path;

use karo_gate_plan::plan::checklist::{as_filed, by_list, carries};
use karo_queue::builder_queue::policy::measurement;
use karo_records::procedure::{find, of as procedure, Replaces};

use super::{one_line, strip};
use crate::tick::Env;
use crate::{reply, Reply};

// Whether a filing of `title` is asked the checklist.
fn owes(title: &str, root: &Path) -> bool {
    let docs = karo_gate_core::change_kind::of(title)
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

// The checklist written after the section of `title`, `{T}` for the id, "" where it carries none; or the refusal, nothing written.
// `section` is the SECTION= file, a directory where none is given; `need` is whether `make task-add` itself files, `listed` whether
// the task is given the Measurement list.
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.blocks_judged
pub(super) fn asked(
    (root, d): (&Path, &Path),
    title: &str,
    section: &Path,
    (env, need): (Env, bool),
    listed: bool,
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
        let builder = karo_lane_facts::knobs::review_tier_at(d).at_builder();
        if !(need && builder && owes(title, root)) {
            return Ok(String::new());
        }
        if listed {
            return Ok(by_list());
        }
    } else if listed {
        return refuse("its Measurement questions ask what FIGURES=, POPULATION= and BEFORE= do: leave the three out, and its builder answers the list (S1104)");
    }
    as_filed(&answers).or_else(|missing| {
        refuse(&format!("a measurement task, and a task landing no code, is filed with its filing checklist in place of the plan review (489 T89): give {missing}"))
    })
}
