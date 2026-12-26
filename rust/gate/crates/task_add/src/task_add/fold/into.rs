// PROCESS: SMALL_FILING_TOLD_TO_FOLD.note_adds_no_task
// PROCESS: SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open
// `FOLD_INTO=T<n>`: a small finding written as one note into open T<n>'s own file in place of a task of its own, so it takes no id, no
// plan section and no place in the run list. It goes at the opening of the file's text (`task_view::notes_of`). `make plan-section T=T<n>`
// prints it beside T<n>'s section, so T<n>'s builder builds it. The merge of two trees' tasks
// (`rust/gate/crates/land_carry/src/carry/settled.rs`) stops rather than lose it where the other side ended the task.
//
// It is filed as a task is: under the feature's filing lock, which the caller holds, and the tree's, from before it is written until it
// is kept or gone; `make quick`'s checks run over it; and in a released tree it is committed and filed onto `staging`.
//
// A TASK IN FLIGHT IS TOLD, NEVER REFUSED. Where another pool tree holds T<n>, or its hand-in waits to land ([`flying`]), its builder
// read its plan section before the note was there and may miss it. So the note carries the late mark (`folded::LATE`), and T<n>'s tick
// keeps the note open as a task of its own (`rust/gate/crates/task_tick/src/tick/late.rs`) rather than archive it unbuilt.
//
// A STANDALONE TASK takes a note too, `FOLD_INTO=S<n>` with no `F=` ([`standalone`]).
//
// WHAT IT WROTE is named in [`Wrote`], as a filing's is, so that the lane commits a note filed in the coordinator's tree and puts it on
// `staging`; unnamed, it would stay uncommitted there.
//
// Before anything is written it is refused only where T<n> has no open file, or where `FOLD_INTO=` is no task id or comes with
// `SECTION=` or `RESEARCH=physical`, which a note has no place for.

use std::path::{Path, PathBuf};

use l7r_gate_plan::plan::folded::{in_file, FOLDED, LATE};
use l7r_records::features::task_view;
use l7r_records::features::tasks::line_id;
use l7r_text::builder_pool;
use l7r_text::layout::common_dir;
use l7r_text::py_text::strip;

use super::super::checked::{checked, Put};
use super::super::wrote::{Moved, Wrote};
use super::super::{in_flight, released, tree_of};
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

// `FOLD_INTO=`'s task; refused where it is no task id or comes with words a note has no place for.
pub(in crate::task_add) fn asked(env: Env, section: &str, physical: bool) -> Result<String, Reply> {
    let into = env("TASK_FOLD_INTO")
        .map(|w| strip(&w).to_owned())
        .unwrap_or_default();
    if !is_standalone(&into) && line_id(&format!("- [ ] {into}")) != Some(into.as_str()) {
        return Err(refused(&format!(
            "FOLD_INTO={into} is no task id: give the open task's, FOLD_INTO=T<n>, or FOLD_INTO=S<n> for a standalone one"
        )));
    }
    if !section.is_empty() || physical {
        return Err(refused(&format!("FOLD_INTO={into} writes a note into {into}'s file, which takes no SECTION= and no RESEARCH=physical: drop them, or file it as a task of its own")));
    }
    Ok(into)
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
    format!("FOLD_INTO={into} is no open task of {name} (ticked, withdrawn or never filed): fold it into an open task, or file it as its own without FOLD_INTO=")
}

// What a filing says of a note under `into` that `late` had in flight, "" where none did.
fn told_late(into: &str, late: Option<&str>) -> String {
    late.map_or(String::new(), |who| format!("task-add: {into} is in flight ({who}): its builder read its plan section before this note, so its hand-in may miss it - the note is marked late, and {into}'s tick keeps it open as a task of its own (477 T37); told, not refused\n"))
}

// One note to go into the file of `into`, at `path`, in the feature at `d`.
struct Note<'a> {
    d: &'a Path,
    into: &'a str,
    line: String,
    path: PathBuf,
}

impl Note<'_> {
    // The file with its notes as `edit` leaves them.
    fn edited(&self, edit: impl FnOnce(&str) -> String) -> Result<(), String> {
        let whole = read_strict(&self.path)?;
        let text = in_file(&whole, self.into, edit)
            .map_err(|why| format!("{}: {why}", self.path.display()))?;
        write_file(&self.path, text.as_bytes())
    }

    // The note written and taken to its end, under the tree's lock.
    fn filed(
        &self,
        (root, feature): (&Path, &str),
        title: &str,
        (lines, quick_ok): (&[String], &str),
        late: Option<&str>,
        (env, wrote): (Env, &mut Wrote),
    ) -> Result<Reply, Reply> {
        let raise = |why: String| raised("task-add", String::new(), "", &why);
        let into = self.into;
        let _tree = in_flight::hold(root).map_err(raise)?;
        let free = tree_of(root, feature, title)?;
        let before = std::fs::read_to_string(&self.path).ok();
        self.put_back().map_err(raise)?;
        let rel = self.path.strip_prefix(root).unwrap_or(&self.path);
        let out = format!(
            "task-add: folded into {into} - a note in its file {}, no task of its own (477 T26)\n{}",
            rel.display(),
            told_late(into, late)
        );
        let said = checked(root, self, lines, (out, String::new()), quick_ok).map_err(raise)?;
        if said.code != 0 {
            return Ok(said);
        }
        wrote.moved.push(Moved {
            path: self.path.clone(),
            before,
            after: std::fs::read_to_string(&self.path).ok(),
        });
        let Some(r) = free else {
            return Ok(said);
        };
        let name = self.d.file_name().unwrap_or_default().to_string_lossy();
        let named = if is_standalone(into) {
            format!("{into}'s folded note")
        } else {
            format!("{} {into}'s folded note", l7r_text::names::key_of(&name))
        };
        let paths = [rel.to_string_lossy().into_owned()];
        Ok(released::commit(root, &r, (&named, &paths), said, env))
    }
}

impl Put for Note<'_> {
    fn tid(&self) -> &str {
        "the note"
    }

    fn logged(&self) -> String {
        let name = self.d.file_name().unwrap_or_default();
        format!("{} {} note", name.to_string_lossy(), self.into)
    }

    fn take_out(&self) -> Result<(), String> {
        self.edited(|notes| notes.replacen(&self.line, "", 1))
    }

    fn put_back(&self) -> Result<(), String> {
        self.edited(|notes| format!("{notes}{}", self.line))
    }

    // It took no id.
    fn release(&self) {}

    fn withdrawn(&self) -> &'static str {
        "taken out of its task's file"
    }

    fn again(&self) -> String {
        let name = self.d.file_name().unwrap_or_default();
        let key = l7r_text::names::key_of(&name.to_string_lossy());
        format!("F={key} FOLD_INTO={}", self.into)
    }
}

// The finding `title` folded under open `into`. `at` is the tree, the feature's directory and the feature as named.
pub(in crate::task_add) fn file(
    (root, d, feature): (&Path, &Path, &str),
    into: &str,
    title: &str,
    quick: (&[String], &str),
    (env, wrote): (Env, &mut Wrote),
) -> Reply {
    let Some((path, true)) = task_view::file_of(d, into) else {
        let name = d.file_name().unwrap_or_default().to_string_lossy();
        return refused(&not_open(into, &name));
    };
    let late = flying(root, d, into);
    let mark = late
        .as_ref()
        .map_or(String::new(), |who| format!("{LATE}{who}]"));
    let note = Note {
        d,
        into,
        line: format!("{FOLDED}{title}{mark}\n"),
        path,
    };
    note.filed((root, feature), title, quick, late.as_deref(), (env, wrote))
        .unwrap_or_else(|said| said)
}
