// PROCESS: `POOL_TREES_KEPT_BUSY.unread_wait_refused`
// A WAIT CLAUSE IS ONE THE TOOLS READ. A title whose `(waits: ...)` clause `l7r_records::features::waits` cannot read is refused
// with the forms, nothing written: filed, it would be read as no wait by the queue and the policy, and nobody would be told.

use l7r_records::features::waits::{unread, until, FORMS};

use crate::{reply, Reply};

// A `(waits: <UTC time>)` clause is refused besides where its time has come, or where the task is performance work by
// `PERF=1` (`performance`), its line bare as yet of the `[perf]` tag that makes the clause unread (451 T102's D7e).
//
// `title` as given, or the refusal of its unread clause.
pub(super) fn read(title: String, performance: bool) -> Result<String, Reply> {
    let no = |why: String| {
        Err(reply(
            String::new(),
            format!("task-add: refused, nothing written - {why}: give {FORMS}\n"),
            2,
        ))
    };
    if let Some(clause) = unread(&title) {
        return no(format!(
            "no tool reads `{clause}`, so the task would wait on nothing"
        ));
    }
    let Some(at) = until(&title) else {
        return Ok(title);
    };
    if performance {
        return no("a PERF=1 task's line waits on no time (451 T102)".to_owned());
    }
    #[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
    if at as f64 <= l7r_base::iso::now() {
        let at = l7r_base::iso::utc(at);
        return no(format!(
            "its wait until {at} is past, so the task would wait on nothing"
        ));
    }
    Ok(title)
}
