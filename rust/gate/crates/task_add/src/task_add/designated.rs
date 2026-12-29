// A FILING UNDER THE DESIGNATED WORK (`make designate`, `karo_lane::pool_hold::designated`): what puts the task in is written down as it is
// filed, and whether it is in is said. A filing the policy ranks `[blocking]` is a new showstopper; a bug of the status line
// is in by itself too; one from the tree of a lane repair or a batch's fix-up is come of a repair; any other is in where a
// task it came of is in, or its own feature is. What it came of are the tasks its tree holds, and those that `OF="530 T09"` names: a follow-up's parent, or the member it is needed for.

use std::path::Path;

use karo_lane::class_tags::status_line;
use karo_lane::pool_hold::designated::{filed, read, OF_REPAIR, SHOWSTOPPER, STATUS_LINE};
use karo_queue::builder_queue::policy::{designated, ranks_blocking};
use karo_queue::handout::idle::outside::of_repair;

use super::{reply, Env, Reply};

// The variable of `make task-add OF=`.
const OF: &str = "TASK_OF";

// The tasks `OF=` names.
//
// # Errors
// The refusal where a word of it names no task.
pub(super) fn of(env: Env) -> Result<Vec<String>, Reply> {
    let text = env(OF).unwrap_or_default();
    let names =
        designated::names(&text).and_then(|names| match names.iter().find(|n| !n.contains(' ')) {
            Some(n) => Err(format!("{n} is a whole feature")),
            None => Ok(names),
        });
    names.map_err(|why| {
        let said = format!("task-add: refused, nothing written - OF=\"{text}\": {why}; it names the task this one came of or is needed for, OF=\"530 T09\"\n");
        reply(String::new(), said, 2)
    })
}

// The task `name`, its box line's words `title`, filed from the tree at `root` as come of `parents`, or just tagged: marked in the record
// under `common`, and whether it is in, said. What it came of is kept whatever stands; no more is done where no work is designated.
//
// # Errors
// The record's path and the error, where it cannot be written.
pub(crate) fn marked(
    common: &Path,
    root: &Path,
    (name, title): (&str, &str),
    parents: &[String],
) -> Result<String, String> {
    // PROCESS: WORK_PRICED_BEFORE_START.spend_beside_share
    karo_lane::pool_hold::came_of::record(common, name, parents)?;
    if read(common).is_none() {
        return Ok(String::new());
    }
    let why = if ranks_blocking(title) {
        Some(SHOWSTOPPER)
    } else if status_line::bug(title) {
        Some(STATUS_LINE)
    } else {
        of_repair(common, root).then_some(OF_REPAIR)
    };
    filed(common, name, parents, why)?;
    let inside = || designated::standing(root).is_some_and(|s| s.takes(name, parents));
    Ok(match why {
        Some(why) => format!("designate: {name} is in the designated work, {why}\n"),
        None if inside() => format!("designate: {name} is in the designated work\n"),
        None => format!("designate: {name} is outside the designated work and waits until it ends - needed for a task in it, file it with OF=\"<feature> <task>\", or take it in: make designate ADD=\"{name}\" (once it is on staging)\n"),
    })
}

#[cfg(test)]
mod tests;
