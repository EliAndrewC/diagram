// A WAIT CLAUSE IS ONE THE TOOLS READ (494 T60): a title whose `(waits: ...)` clause `l7r_records::features::waits` cannot read is
// refused with the forms, nothing written. It was filed, read as no wait by the queue and the policy, and nobody was told.

use l7r_records::features::waits::{unread, FORMS};

use crate::{reply, Reply};

// `title` as given, or the refusal of its unread clause.
pub(super) fn read(title: String) -> Result<String, Reply> {
    match unread(&title) {
        Some(clause) => Err(reply(
            String::new(),
            format!("task-add: refused, nothing written - no tool reads `{clause}`, so the task would wait on nothing: give {FORMS}\n"),
            2,
        )),
        None => Ok(title),
    }
}
