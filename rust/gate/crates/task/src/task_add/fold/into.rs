//! `FOLD_INTO=T<n>` (477 T26; the GM 2026-12-06: fold small fixes that share a crate or file group into one task, up to a brief's
//! three jobs): a small finding written as one note under open T<n>'s box - `l7r_gate_plan::plan::folded`'s line, after the box's
//! own lines - in place of a box of its own: no id taken, no plan section, no `queue.txt` entry. `make plan-section T=T<n>` prints it
//! beside T<n>'s section, so T<n>'s builder builds it; the carry stops rather than drop it with a box the other side removed.
//!
//! A filing's road, a note's text: under the feature's filing lock (the caller's), its in-flight mark written before the note goes in
//! (468 T36, `under` naming T<n>, so a hand-in that sets it aside puts it back under that box), `make quick`'s checks over it as over a
//! box (withdrawn and refused where they newly fail, escape `QUICK_OK`), and its end through the filing's own ([`super::super::ended`]):
//! a released pool tree's note committed and filed onto `staging` (464 T147).
//!
//! A TASK IN FLIGHT IS TOLD, NEVER REFUSED (477 T37): where another pool tree holds T<n>, or its hand-in waits on its landing
//! ([`flying`]), the note carries the late mark (`folded::LATE`, naming who held it) and the filing says so - that builder read its
//! plan section before the note was there, so its hand-in may miss it, and T<n>'s tick keeps the note open as a box of its own
//! (`tick/late.rs`) rather than archive it unbuilt.
//!
//! REFUSED, NOTHING WRITTEN, ONLY where T<n> is no open box of the feature (the task line), or where the words cannot be a note: a
//! `FOLD_INTO`= that is no task id, or one given beside `SECTION=` or `RESEARCH=physical`, which a note has no place for.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_plan::plan::folded::{at, FOLDED, LATE};
use l7r_shared::builder_pool;
use l7r_shared::builder_queue::task_refs;
use l7r_shared::layout::common_dir;
use l7r_shared::py_text::strip;
use l7r_shared::speckit::tasks::line_id;

use super::super::{ended, in_flight, quick, record, released::Released, Insert};
use crate::tick::Env;
use crate::{raised, read_strict, reply, write_file, Reply};

fn refused(why: &str) -> Reply {
    reply(
        String::new(),
        format!("task-add: refused, nothing written - {why} (477 T26)\n"),
        2,
    )
}

/// `FOLD_INTO=`'s task, none where it is not given; refused where it is no task id or comes with words a note has no place for.
pub(in crate::task_add) fn asked(
    env: Env,
    section: &str,
    physical: bool,
) -> Result<Option<String>, Reply> {
    let into = env("TASK_FOLD_INTO")
        .map(|w| strip(&w).to_owned())
        .unwrap_or_default();
    if into.is_empty() {
        return Ok(None);
    }
    if line_id(&format!("- [ ] {into}")) != Some(into.as_str()) {
        return Err(refused(&format!(
            "FOLD_INTO={into} is no task id: give the open task's, FOLD_INTO=T<n>"
        )));
    }
    if !section.is_empty() || physical {
        return Err(refused(&format!("FOLD_INTO={into} writes a note under {into}'s box, which takes no SECTION= and no RESEARCH=physical: drop them, or file it as a task of its own")));
    }
    Ok(Some(into))
}

/// One note under `into`'s box in the tasks.md at `path`: where it went, none where `into` has no open box.
struct Note<'a> {
    root: &'a Path,
    d: &'a Path,
    into: &'a str,
    line: String,
}

impl Note<'_> {
    /// The note put under the box in the file as it is now, the tree's lock held and the in-flight mark written first.
    fn put_in(&self) -> Result<Option<Insert>, String> {
        let _tree = in_flight::hold(self.root)?;
        // the file holding the box: tasks.md or a rolled-over part (477 T330)
        let path = l7r_shared::speckit::archive::tasks_parts::holding(self.d, self.into);
        let tasks = read_strict(&path)?;
        let Some(at) = at(&tasks, self.into) else {
            return Ok(None);
        };
        let joined = at == 0 || tasks[..at].ends_with('\n');
        let text = format!("{}{}", if joined { "" } else { "\n" }, self.line);
        let put = Insert { at, text };
        in_flight::mark(self.root, self.d, self.into, &put.text, "", self.into)?;
        write_file(&path, put.applied(&tasks).as_bytes())?;
        Ok(Some(put))
    }

    /// The note taken out of the file as it is now, whatever else was written meanwhile.
    fn take_out(&self, put: &Insert) -> Result<(), String> {
        let _tree = in_flight::hold(self.root)?;
        let path = l7r_shared::speckit::archive::tasks_parts::holding(self.d, self.into);
        let gone = format!("task-add: the note under {} is no longer in {} as it was written, so it cannot be taken out: something else edited it while make quick's checks ran; take it out by hand", self.into, path.display());
        let left = put.withdrawn(&read_strict(&path)?).ok_or(gone)?;
        write_file(&path, left.as_bytes())
    }

    /// Quick's checks over the note, as `checked` runs them over a box: kept when green or red as before; else withdrawn and
    /// refused, unless `QUICK_OK` gives a reason.
    fn checked(
        &self,
        put: &Insert,
        lines: &[String],
        quick_ok: &str,
        mut out: String,
    ) -> Result<Reply, String> {
        let with = quick::run(self.root, lines);
        if with.is_empty() {
            let _ = writeln!(
                out,
                "task-add: make quick's checks over it: clean ({} run)",
                lines.len()
            );
            return Ok(reply(out, String::new(), 0));
        }
        self.take_out(put)?;
        let without = quick::run(self.root, lines);
        let added = quick::introduced(&with, &without);
        let listed: String = added.iter().map(quick::Failure::shown).collect();
        let into = self.into;
        if added.is_empty() || !quick_ok.is_empty() {
            self.put_in()?.ok_or(format!("task-add: {into}'s box is gone from tasks.md while make quick's checks ran, so its note is not put back: fold it into an open task, or file it as its own"))?;
        }
        let name = self.d.file_name().unwrap_or_default().to_string_lossy();
        if added.is_empty() {
            let already: String = with.iter().map(quick::Failure::shown).collect();
            let err = format!("task-add: make quick is already red, and not by the note under {into} - the same failures without it, so it is kept:\n{already}");
            return Ok(reply(out, err, 0));
        }
        if !quick_ok.is_empty() {
            record(
                "escaped",
                &format!("{name} {into} note: {quick_ok}"),
                "quick-ok",
            );
            let err = format!("task-add: QUICK_OK taken (recorded) - the note under {into} kept although make quick's checks fail on it:\n{listed}");
            return Ok(reply(out, err, 0));
        }
        record(
            "blocked",
            &format!("{name} {into} note: {}", listed.trim()),
            "quick-red",
        );
        Ok(reply(String::new(), format!("task-add: refused - the note under {into} withdrawn: make quick's checks fail on it and not without it (feature 451 FR-011):\n{listed}Fix the title and fold it again, or keep it anyway with QUICK_OK=\"<reason>\" (recorded)\n"), 2))
    }
}

/// WHO HAS `into` IN FLIGHT (477 T37): a pool tree other than `root` that holds it, else a hand-in of it (its done ref or task
/// branch) still waiting on its landing - the words a late note's mark carries; none where neither. Its builder took its tree, and read
/// its plan section, before this note was there, so its hand-in may not hold it.
fn flying(root: &Path, d: &Path, into: &str) -> Option<String> {
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let key = crate::builder_tree::feature_key(&name);
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let here = canon(root);
    let tasks = [into.to_owned()];
    let held = common_dir(root).and_then(|common| {
        builder_pool::read(&common).into_iter().find(|t| {
            !t.free() && canon(&t.tree) != here && crate::builder_tree::holds(t, &tasks, &key)
        })
    });
    if let Some(t) = held {
        let tree = t.tree.file_name().unwrap_or_default().to_string_lossy();
        return Some(format!("{tree} held {into}"));
    }
    let own = format!("{key}-{into}");
    let handed = task_refs::read(root)
        .ok()?
        .into_iter()
        .find(|r| r.name == own)?;
    let short: String = handed.commit.chars().take(10).collect();
    Some(format!("{into}'s hand-in {short} waited on its landing"))
}

/// The finding `title` folded under open `into`'s box of the feature at `d` (`at`: the tree, that directory and the feature as
/// named), the filing lock held by the caller; `released` the tree's state at the start, as a filing's.
pub(in crate::task_add) fn file(
    at: (&Path, &Path, &str),
    into: &str,
    title: &str,
    (lines, quick_ok): (&[String], &str),
    released: Option<&Released>,
    env: Env,
) -> Reply {
    let (root, d, _) = at;
    let late = flying(root, d, into);
    let mark = late
        .as_ref()
        .map_or(String::new(), |who| format!("{LATE}{who}]"));
    let note = Note {
        root,
        d,
        into,
        line: format!("{FOLDED}{title}{mark}\n"),
    };
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let put = match note.put_in() {
        Ok(Some(put)) => put,
        Ok(None) => return refused(&format!("FOLD_INTO={into} is no open box of {name}'s tasks.md (ticked, withdrawn or never filed): fold it into an open task, or file it as its own without FOLD_INTO=")),
        Err(why) => return raised("task-add", String::new(), "", &why),
    };
    let held = l7r_shared::speckit::archive::tasks_parts::holding(d, into);
    let rel = held.strip_prefix(root).unwrap_or(&held);
    let mut out = format!(
        "task-add: folded into {into} - a note under its box in {}, no box of its own (477 T26)\n",
        rel.display()
    );
    if let Some(who) = &late {
        let _ = writeln!(out, "task-add: {into} is in flight ({who}): its builder read its plan section before this note, so its hand-in may miss it - the note is marked late, and {into}'s tick keeps it open as a box of its own (477 T37); told, not refused");
    }
    let said = note
        .checked(&put, lines, quick_ok, out)
        .unwrap_or_else(|why| raised("task-add", String::new(), "", &why));
    let what = format!("{into}'s folded note");
    ended(
        at,
        released,
        &what,
        || in_flight::unmark(root, d, into),
        said,
        env,
    )
}
