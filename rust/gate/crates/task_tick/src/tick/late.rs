// PROCESS: SMALL_FILING_TOLD_TO_FOLD.late_note_kept_open
// A late note kept open at its task's tick. `make task-add FOLD_INTO=T<n>` marks a note late where T<n> had a builder at work when it was
// filed (`l7r_gate_plan::plan::folded::LATE`): that builder took its tree and read its plan section before the note was there, so its
// hand-in may not hold it. The archive moves T<n>'s whole block to tasks-done.md, and such a note would go with it unbuilt.
//
// So the tick of T<n>, a landing's and a hand tick alike, first takes each late note out of T<n>'s block and files it as an open box of its
// own, before the GM's box, its research `rendering` as `make task-add` gives it. A plain note stays with T<n>. The new box is
// `T<n><letter>` (a file of its own where T<n> is one, a box in the list where it is not), the first letter that no id of the feature's tasks, archive or plan uses, and not the next free number: `make task-add`
// reserves numbers across trees under its filing lock, which the tick does not hold, and it never hands out a lettered id.
//
// A plain note filed after T<n>'s hand-in and before its tick is marked late here, because by then the lane's carry has deleted the task's
// refs and `make task-add` finds no builder at work. It is known by T<n>'s last hand-in: a note that the commit does not hold was filed
// after it.
//
// A late note that the builder's own tree did hold, and that `make plan-section` therefore printed beside its section, loses its mark at
// the hand-in (the land crate's `hand_in/late.rs`), so it stays with T<n> as built.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use l7r_gate_plan::plan::folded;
use l7r_lane::lane_log::kept::pool_lines;
use l7r_records::features::tasks::{done_text, id_key};
use l7r_records::features::{task_file, task_view};
use l7r_text::names::POOL_LOG;

// Every task id any of the feature's texts at `dir` names - `tasks` (its tasks.md as the tick read it), its archive and its plan
// files - by its [`id_key`]: a quoted id taken too, so a new box never reuses a name the record already gives.
fn named(dir: &Path, tasks: &str) -> BTreeSet<String> {
    let mut text = tasks.to_owned();
    text += &done_text(dir).unwrap_or_default();
    // the whole plan, its rolled-over parts too, then its archive
    text += &l7r_records::features::archive::plan_parts::full(dir);
    text += &std::fs::read_to_string(dir.join("plan-done.md")).unwrap_or_default();
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| {
            let rest = w.strip_prefix(['T', 'S']).unwrap_or_default();
            let digits = rest.trim_end_matches(|c: char| c.is_ascii_lowercase());
            !digits.is_empty()
                && digits.bytes().all(|b| b.is_ascii_digit())
                && rest.len() - digits.len() <= 1
        })
        .map(id_key)
        .collect()
}

// The task's last hand-in: the commit of the pool log's last `done` line naming `task` of the feature at `dir` (its `detail` is `<feature>
// <tasks>`, the tasks joined by `,`), and its tasks.md as that commit holds it. None where no line names it or git cannot show the file.
fn handed(root: &Path, dir: &Path, task: &str) -> Option<(String, String)> {
    let name = dir.file_name()?.to_string_lossy().into_owned();
    let key = l7r_gate_task_base::place::feature_key(&name);
    let pool = pool_lines(&l7r_check_rounds::checks::common_dir(root), &["\"done\""]);
    let sha = pool
        .iter()
        .rev()
        .filter(|l| l["event"] == "done")
        .find_map(|l| {
            let (feature, tasks) = l["detail"].as_str()?.split_once(' ')?;
            let named = feature == key && tasks.split(',').any(|t| t == task);
            named
                .then(|| l["commit"].as_str().map(str::to_owned))
                .flatten()
        })?;
    // the commit's whole open tasks, its rolled-over parts and the task files among them, wherever the feature's directory stands in it
    let home = l7r_gate_task_base::feature_path_at(root, &sha, &name)?;
    let show = |rel: &str| {
        let shown = crate::git_out(root, &["show", &format!("{sha}:{home}/{rel}")]).ok()?;
        shown
            .status
            .success()
            .then(|| String::from_utf8_lossy(&shown.stdout).into_owned())
    };
    let text = task_view::open_tasks_at(&show, root, &sha, &home);
    Some((sha, text))
}

// `text` with each plain note under open `task`'s box that its last hand-in's commit ([`handed`]) did not hold marked late, since its
// builder never saw it. The text is left as it is where no hand-in is found, or its commit holds no open box of `task`.
fn after_hand_in(root: &Path, dir: &Path, text: &str, task: &str) -> String {
    let Some((sha, then)) = handed(root, dir, task).filter(|(_, t)| folded::at(t, task).is_some())
    else {
        return text.to_owned();
    };
    let short: String = sha.chars().take(10).collect();
    let who = format!("filed after {task}'s hand-in {short}");
    folded::marked(text, task, &folded::findings(&then, task), &who)
}

// What [`split`] did: the open tasks' text, what the tick says of each note, one line a note, and, where the task is a file of its own,
// what is to be written once nothing can refuse the tick: that file without the notes taken out of it, and each note's own file.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Split {
    pub text: String,
    pub said: Vec<String>,
    pub files: Vec<(PathBuf, String)>,
}

impl Split {
    // The files written, and staged as the archive's new ones are.
    //
    // # Errors
    // A file that cannot be written, or git that cannot stage it.
    pub fn write(&self, dir: &Path) -> Result<(), String> {
        for (path, text) in &self.files {
            crate::write_file(path, text.as_bytes())?;
            let rel = path.strip_prefix(dir).unwrap_or(path).to_string_lossy();
            l7r_records::features::archive::stage_paths(dir, &[&rel])?;
        }
        Ok(())
    }
}

// `text` (the open tasks of the feature at `dir`) with each late note under open `task`'s box taken out and filed as an open box of its
// own, or as a file where `task` is one. A note that no letter is left for stays under `task`, and that is said.
//
// # Errors
// The task's own file unreadable, or its header with it.
pub fn split(root: &Path, dir: &Path, text: &str, task: &str) -> Result<Split, String> {
    let marked = after_hand_in(root, dir, text, task);
    let text = marked.as_str();
    let notes = folded::late(text, task);
    if notes.is_empty() {
        return Ok(Split {
            text: text.to_owned(),
            ..Split::default()
        });
    }
    let mut taken = named(dir, text);
    let number = task.trim_end_matches(|c: char| c.is_ascii_lowercase());
    let mut said = Vec::new();
    let mut boxes = Vec::new();
    for note in &notes {
        let Some(id) = ('a'..='z')
            .map(|l| format!("{number}{l}"))
            .find(|id| !taken.contains(&id_key(id)))
        else {
            said.push(format!("tick: a late note under {task} stays under it, archived with it - no letter of {number} is free for a box of its own: {} (477 T37)", note.finding));
            continue;
        };
        taken.insert(id_key(&id));
        said.push(format!("tick: kept open {id} - a note folded into {task} after its builder took it ({}), so its hand-in may not hold it: {} (477 T37)", note.who, note.finding));
        boxes.push((id, note));
    }
    let mut out = text.to_owned();
    for (_, note) in boxes.iter().rev() {
        out.replace_range(note.at..note.at + note.line.len(), "");
    }
    let own = task_view::file_of(dir, task).filter(|(_, open)| *open);
    let mut files = Vec::new();
    let mut work = String::new();
    if let Some((path, _)) = &own {
        let left: String = folded::notes(&out, task)
            .into_iter()
            .flat_map(|note| [folded::FOLDED, note, "\n"])
            .collect();
        let whole = crate::read_strict(path)?;
        let (fields, _) = task_file::split(&whole).map_err(|why| why.join("; "))?;
        let types = fields.iter().find(|(key, _)| *key == task_file::TYPE);
        work = types.map_or(work, |(_, types)| (*types).to_owned());
        let whole = task_view::with_notes(&whole, &left).map_err(|why| why.join("; "))?;
        files.push((path.clone(), whole));
    }
    for (id, note) in &boxes {
        let title = format!(
            "{} (folded into {task} late, {}: kept open at its tick, 477 T37)",
            note.finding, note.who
        );
        match &own {
            // its line at the end, where the lines of the task files stand, to be counted open; its file is what is kept
            Some((path, _)) => {
                let (file, text) = own_file(path, id, (&title, &work));
                out += &format!("- [ ] {id} {title}\n");
                files.push((file, text));
            }
            None => {
                out = l7r_gate_task_base::insert::add_box(&out, id, &title, false).applied(&out);
            }
        }
    }
    Ok(Split {
        text: out,
        said,
        files,
    })
}

// The file of the new task `id`, `title` its title and `work` its host's type, beside its host's at `host`: where it goes and what it holds.
fn own_file(host: &Path, id: &str, (title, work): (&str, &str)) -> (PathBuf, String) {
    let name = host.file_name().unwrap_or_default().to_string_lossy();
    // `F498.T06.md` gives `F498.T06a`, and a standalone task's file is named by its id alone
    let id = name
        .split_once('.')
        .filter(|(feature, _)| feature.starts_with('F'))
        .map_or(id.to_owned(), |(feature, _)| format!("{feature}.{id}"));
    let fields = [
        ("id", id.as_str()),
        ("title", title),
        (task_file::TYPE, work),
        ("research", "rendering"),
    ];
    let text = task_file::written(&fields, "");
    (host.with_file_name(format!("{id}.md")), text)
}

#[cfg(test)]
mod tests;
