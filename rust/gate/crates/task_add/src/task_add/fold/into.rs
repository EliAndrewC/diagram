// PROCESS: SMALL_FILING_TOLD_TO_FOLD.note_adds_no_task
// PROCESS: SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open
// `FOLD_INTO=T<n>`: a small finding written as one note under open T<n>'s box in place of a box of its own, so it takes no id, no plan
// section and no queue entry. `make plan-section T=T<n>` prints it beside T<n>'s section, so T<n>'s builder builds it. The merge
// of two trees' tasks (`rust/gate/crates/land_carry/src/carry/settled.rs`) stops rather than lose it where the other side removed or
// ticked the box.
//
// It is filed as a box is: under the feature's filing lock, which the caller holds; its in-flight mark written before it goes in, with
// `under` naming T<n>, so that a hand-in which sets it aside puts it back under that box; `make quick`'s checks run over it; and its end
// a filing's own ([`super::super::ended`]).
//
// A TASK IN FLIGHT IS TOLD, NEVER REFUSED. Where another pool tree holds T<n>, or its hand-in waits to land ([`flying`]), its builder
// read its plan section before the note was there and may miss it. So the note carries the late mark (`folded::LATE`), and T<n>'s tick
// keeps the note open as a box of its own (`rust/gate/crates/task_tick/src/tick/late.rs`) rather than archive it unbuilt.
//
// WHERE T<n> IS A FILE OF ITS OWN the note goes to the opening of that file's text (`task_view::notes_of`), and no in-flight mark is kept:
// the tree's lock is held from before it is written until it is kept or gone, as for a task filed so ([`super::super::own_file`]).
//
// A STANDALONE TASK takes a note too, `FOLD_INTO=S<n>` with no `F=` ([`standalone`]).
//
// WHAT IT WROTE is named in [`Wrote`], as a filing's is, so that the lane commits a note filed in the coordinator's tree and puts it on
// `staging`; unnamed, it would stay uncommitted there.
//
// Before anything is written it is refused only where T<n> is no open box of the feature, or where `FOLD_INTO=` is no task id or comes
// with `SECTION=` or `RESEARCH=physical`, which a note has no place for.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_plan::plan::folded::{at, in_file, FOLDED, LATE};
use l7r_records::features::task_view;
use l7r_records::features::tasks::line_id;
use l7r_text::builder_pool;
use l7r_text::layout::common_dir;
use l7r_text::py_text::strip;

use super::super::checked::{checked, Put};
use super::super::wrote::{Moved, Wrote};
use super::super::{ended, in_flight, quick, record, released::Released, tree_of, Insert};
use crate::tick::Env;
use crate::{raised, read_strict, reply, write_file, Reply};

fn refused(why: &str) -> Reply {
    reply(
        String::new(),
        format!("task-add: refused, nothing written - {why} (477 T26)\n"),
        2,
    )
}

// Whether `FOLD_INTO=` names a standalone task.
pub(in crate::task_add) fn standalone(env: Env) -> bool {
    env("TASK_FOLD_INTO").is_some_and(|w| is_standalone(strip(&w)))
}

fn is_standalone(id: &str) -> bool {
    let number = id.strip_prefix('S').unwrap_or_default();
    !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())
}

// `FOLD_INTO=`'s task, none where it is not given; refused where it is no task id or comes with words a note has no place for.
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
    if !is_standalone(&into) && line_id(&format!("- [ ] {into}")) != Some(into.as_str()) {
        return Err(refused(&format!(
            "FOLD_INTO={into} is no task id: give the open task's, FOLD_INTO=T<n>, or FOLD_INTO=S<n> for a standalone one"
        )));
    }
    if !section.is_empty() || physical {
        return Err(refused(&format!("FOLD_INTO={into} writes a note under {into}'s box, which takes no SECTION= and no RESEARCH=physical: drop them, or file it as a task of its own")));
    }
    Ok(Some(into))
}

// One note to go under `into`'s box in the feature at `d`.
struct Note<'a> {
    root: &'a Path,
    d: &'a Path,
    into: &'a str,
    line: String,
}

impl Note<'_> {
    // The note put under the box in the file as it is now, the in-flight mark written first; `None` where `into` has no open box.
    fn put_in(&self) -> Result<Option<Insert>, String> {
        let _tree = in_flight::hold(self.root)?;
        // the file holding the box, tasks.md or a rolled-over part
        let path = l7r_records::features::archive::tasks_parts::holding(self.d, self.into);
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

    // The note taken out of the file as it is now, whatever else was written meanwhile.
    fn take_out(&self, put: &Insert) -> Result<(), String> {
        let _tree = in_flight::hold(self.root)?;
        let path = l7r_records::features::archive::tasks_parts::holding(self.d, self.into);
        let gone = format!("task-add: the note under {} is no longer in {} as it was written, so it cannot be taken out: something else edited it while make quick's checks ran; take it out by hand", self.into, path.display());
        let left = put.withdrawn(&read_strict(&path)?).ok_or(gone)?;
        write_file(&path, left.as_bytes())
    }

    // Quick's checks over the note, by the rule that `checked` in `rust/gate/crates/task_add/src/task_add/checked.rs` holds a box to.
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
        let without = quick::again(self.root, lines, &with);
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

// Who has `into` in flight, in the words a late note's mark carries: a pool tree other than `root` that holds it, else a hand-in of it
// still waiting to land; `None` where neither does.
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
    let handed = l7r_lane::task_refs::read(root)
        .ok()?
        .into_iter()
        .find(|r| r.name == own)?;
    let short: String = handed.commit.chars().take(10).collect();
    Some(format!("{into}'s hand-in {short} waited on its landing"))
}

fn not_open(into: &str, name: &str) -> String {
    if is_standalone(into) {
        return format!("FOLD_INTO={into} is no open standalone task (closed, or never filed): fold it into an open one with no F=, or file it as its own without FOLD_INTO=");
    }
    format!("FOLD_INTO={into} is no open box of {name}'s tasks.md (ticked, withdrawn or never filed): fold it into an open task, or file it as its own without FOLD_INTO=")
}

// What a filing says of a note under `into` that `late` had in flight, "" where none did.
fn told_late(into: &str, late: Option<&str>) -> String {
    late.map_or(String::new(), |who| format!("task-add: {into} is in flight ({who}): its builder read its plan section before this note, so its hand-in may miss it - the note is marked late, and {into}'s tick keeps it open as a box of its own (477 T37); told, not refused\n"))
}

// A note in the text of its task's own file, at `path`.
struct FileNote<'a> {
    note: Note<'a>,
    path: PathBuf,
}

impl FileNote<'_> {
    // The file with its notes as `edit` leaves them.
    fn edited(&self, edit: impl FnOnce(&str) -> String) -> Result<(), String> {
        let whole = read_strict(&self.path)?;
        let text = in_file(&whole, self.note.into, edit)
            .map_err(|why| format!("{}: {why}", self.path.display()))?;
        write_file(&self.path, text.as_bytes())
    }

    // The note written and taken to its end, under the tree's lock.
    fn filed(
        &self,
        (root, d, feature): (&Path, &Path, &str),
        title: &str,
        (lines, quick_ok): (&[String], &str),
        late: Option<&str>,
        (env, wrote): (Env, &mut Wrote),
    ) -> Result<Reply, Reply> {
        let raise = |why: String| raised("task-add", String::new(), "", &why);
        let into = self.note.into;
        let _tree = in_flight::hold(root).map_err(raise)?;
        let released = tree_of(root, feature, title)?;
        let before = std::fs::read_to_string(&self.path).ok();
        self.put_back().map_err(raise)?;
        let rel = self.path.strip_prefix(root).unwrap_or(&self.path);
        let out = format!(
            "task-add: folded into {into} - a note in its file {}, no task of its own (477 T26)\n{}",
            rel.display(),
            told_late(into, late)
        );
        let said = checked(root, self, lines, (out, String::new()), quick_ok).map_err(raise)?;
        if said.code == 0 {
            wrote.moved.push(Moved {
                path: self.path.clone(),
                before,
                after: std::fs::read_to_string(&self.path).ok(),
            });
        }
        Ok(match released {
            Some(r) if said.code == 0 => {
                let what = format!("{into}'s folded note");
                super::super::released::file(root, (d, &r), &what, said, env)
            }
            _ => said,
        })
    }
}

impl Put for FileNote<'_> {
    fn tid(&self) -> &str {
        "the note"
    }

    fn logged(&self) -> String {
        let name = self.note.d.file_name().unwrap_or_default();
        format!("{} {} note", name.to_string_lossy(), self.note.into)
    }

    fn take_out(&self) -> Result<(), String> {
        self.edited(|notes| notes.replacen(&self.note.line, "", 1))
    }

    fn put_back(&self) -> Result<(), String> {
        self.edited(|notes| format!("{notes}{}", self.note.line))
    }

    // It took no id.
    fn release(&self) {}

    fn withdrawn(&self) -> &'static str {
        "taken out of its task's file"
    }

    fn again(&self) -> String {
        let name = self.note.d.file_name().unwrap_or_default();
        let key = l7r_text::names::key_of(&name.to_string_lossy());
        format!("F={key} FOLD_INTO={}", self.note.into)
    }
}

// The finding `title` folded under open `into`'s box. `at` is the tree, the feature's directory and the feature as named; `released` is
// the tree's state at the start, as a filing's.
pub(in crate::task_add) fn file(
    at: (&Path, &Path, &str),
    into: &str,
    title: &str,
    (lines, quick_ok): (&[String], &str),
    released: Option<&Released>,
    (env, wrote): (Env, &mut Wrote),
) -> Reply {
    let (root, d, _) = at;
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let own = task_view::file_of(d, into);
    // a standalone task has no box: with no file it is not there
    let none = own.is_none() && is_standalone(into);
    if none || own.as_ref().is_some_and(|(_, open)| !open) {
        return refused(&not_open(into, &name));
    }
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
    if let Some((path, _)) = own {
        let note = FileNote { note, path };
        return note
            .filed(at, title, (lines, quick_ok), late.as_deref(), (env, wrote))
            .unwrap_or_else(|said| said);
    }
    let put = match note.put_in() {
        Ok(Some(put)) => put,
        Ok(None) => return refused(&not_open(into, &name)),
        Err(why) => return raised("task-add", String::new(), "", &why),
    };
    let held = l7r_records::features::archive::tasks_parts::holding(d, into);
    let rel = held.strip_prefix(root).unwrap_or(&held);
    let mut out = format!(
        "task-add: folded into {into} - a note under its box in {}, no box of its own (477 T26)\n",
        rel.display()
    );
    out += &told_late(into, late.as_deref());
    let said = note
        .checked(&put, lines, quick_ok, out)
        .unwrap_or_else(|why| raised("task-add", String::new(), "", &why));
    if said.code == 0 {
        wrote.inserted.push((held.clone(), put.text.clone()));
    }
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
