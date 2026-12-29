// THE CHECKLIST HEADINGS OF A FEATURE'S PLAN, by which an open task with no `[perf]` tag is performance work (`perf::performance`): read
// from its whole plan, whose section of an open task is the text of that task's own file, where the feature has no `plan.md` too.
// PROCESS: TASK_IS_ITS_OWN_FILE.line_not_read

use std::path::Path;

use karo_records::features::archive::plan_parts;

// The checklist headings of the plan of the feature directory `d`: its `plan.md`, the parts a long one is split into, and its open tasks'
// own files.
//
// # Errors
// A `plan.md` that stands and cannot be read.
pub(super) fn headings(d: &Path) -> Result<String, String> {
    let plan = d.join(plan_parts::PLAN);
    if plan.is_file() {
        super::read(&plan)?;
    }
    Ok(crate::builder_queue::perf::headings(&plan_parts::full(d)))
}

#[cfg(test)]
mod tests;
