// WHAT A FILING WROTE, HELD TO `make quick` (451 T19, D16; moved out of `task_add.rs` whole by 498 T06, past the file bar): kept where
// quick is no redder for it, else taken out and refused. A box with its section and a task's own file are each a [`Put`].

use std::fmt::Write as _;
use std::path::Path;

use super::{quick, record, release, Filing, Placed};
use crate::{reply, Reply};

// What a filing put into the tree, as [`checked`] takes it out and puts it back: a box with its section, or a task's own file.
pub(super) trait Put {
    // The id it took, and its feature or its task as the guard log names it.
    fn tid(&self) -> &str;
    fn logged(&self) -> String;
    fn take_out(&self) -> Result<(), String>;
    fn put_back(&self) -> Result<(), String>;
    // Its id given back, once it is withdrawn.
    fn release(&self);
    // What was taken out, as the refusal says it, and the words that name it on the command that files it again.
    fn withdrawn(&self) -> &'static str;
    fn again(&self) -> String;
}

impl Put for (&Filing<'_>, &Placed) {
    fn tid(&self) -> &str {
        &self.0.tid
    }

    fn logged(&self) -> String {
        let name = self.0.d.file_name().unwrap_or_default().to_string_lossy();
        format!("{name} {}", self.0.tid)
    }

    fn take_out(&self) -> Result<(), String> {
        self.0.take_out(self.1)
    }

    fn put_back(&self) -> Result<(), String> {
        self.0.put_in().map(drop)
    }

    fn release(&self) {
        release(self.0.d, &self.0.tid);
    }

    fn withdrawn(&self) -> &'static str {
        "its box and section taken out of tasks.md and plan.md"
    }

    fn again(&self) -> String {
        let name = self.0.d.file_name().unwrap_or_default().to_string_lossy();
        format!("F={}", name.split('-').next().unwrap_or_default())
    }
}

// Quick's checks over what a filing wrote (D16): kept when green or red as before it; else withdrawn - its own text taken out
// ([`Filing::take_out`]) - and refused, unless `QUICK_OK` gives a reason. On a red it is taken out for the run of the red checks without it
// and, kept, put in again.
pub(super) fn checked(
    root: &Path,
    put: &dyn Put,
    lines: &[String],
    (mut out, mut err): (String, String),
    quick_ok: &str,
) -> Result<Reply, String> {
    let tid = put.tid();
    let with = quick::run(root, lines);
    if with.is_empty() {
        let _ = writeln!(
            out,
            "task-add: make quick's checks over it: clean ({} run)",
            lines.len()
        );
        return Ok(reply(out, err, 0));
    }
    put.take_out()?;
    let without = quick::again(root, lines, &with);
    let added = quick::introduced(&with, &without);
    let logged = put.logged();
    let listed: String = added.iter().map(quick::Failure::shown).collect();
    if added.is_empty() || !quick_ok.is_empty() {
        put.put_back()?;
    }
    if added.is_empty() {
        let already: String = with.iter().map(quick::Failure::shown).collect();
        let _ = write!(err, "task-add: make quick is already red, and not by {tid} - the same failures without it, so it is kept:\n{already}task-add: {tid} FILED and kept - the failures above are make quick's own, not this filing's (468 T36: a tail of this output read them as a refusal)\n");
        return Ok(reply(out, err, 0));
    }
    if !quick_ok.is_empty() {
        record("escaped", &format!("{logged}: {quick_ok}"), "quick-ok");
        let _ = write!(err, "task-add: QUICK_OK taken (recorded) - {tid} kept although make quick's checks fail on it:\n{listed}");
        return Ok(reply(out, err, 0));
    }
    record(
        "blocked",
        &format!("{logged}: {}", listed.trim()),
        "quick-red",
    );
    put.release();
    let (what, again) = (put.withdrawn(), put.again());
    Ok(reply(String::new(), format!("{err}task-add: refused - {tid} withdrawn, {what}: make quick's checks fail on what it wrote and not without it (feature 451 FR-011):\n{listed}Fix the title or the section and file it again: make task-add {again} TITLE=\"...\" - or file it anyway: make task-add {again} TITLE=\"...\" QUICK_OK=\"<reason>\" (recorded)\n"), 2))
}
