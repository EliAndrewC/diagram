// A late note kept open at its task's tick. `make task-add FOLD_INTO=T<n>` marks a note late where T<n> had a builder at work when it was
// filed (`l7r_gate_plan::plan::folded::LATE`): that builder took its tree and read its plan section before the note was there, so its
// hand-in may not hold it. The archive moves T<n>'s whole block to tasks-done.md, and such a note would go with it unbuilt.
//
// So the tick of T<n>, a landing's and a hand tick alike, first takes each late note out of T<n>'s block and files it as an open box of its
// own, before the GM's box, its research `rendering` as `make task-add` gives it. A plain note stays with T<n>. The new box is
// `T<n><letter>`, the first letter that no id of the feature's tasks, archive or plan uses, and not the next free number: `make task-add`
// reserves numbers across trees under its filing lock, which the tick does not hold, and it never hands out a lettered id.
//
// A plain note filed after T<n>'s hand-in and before its tick is marked late here, because by then the lane's carry has deleted the task's
// refs and `make task-add` finds no builder at work. It is known by T<n>'s last hand-in: a note that the commit does not hold was filed
// after it.
//
// A late note that the builder's own tree did hold, and that `make plan-section` therefore printed beside its section, loses its mark at
// the hand-in (the land crate's `hand_in/late.rs`), so it stays with T<n> as built.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_base::names::POOL_LOG;
use l7r_gate_plan::plan::folded;
use l7r_lane::lane_log::lines_of;
use l7r_records::features::tasks::{done_text, id_key};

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
    let pool = lines_of(&l7r_check_rounds::checks::common_dir(root).join(POOL_LOG));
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
    // the commit's whole open tasks, its rolled-over parts read in their place, wherever the feature's directory stands in that commit
    let home = l7r_gate_task_base::feature_path_at(root, &sha, &name)?;
    let show = |rel: &str| {
        let shown = crate::git_out(root, &["show", &format!("{sha}:{home}/{rel}")]).ok()?;
        shown
            .status
            .success()
            .then(|| String::from_utf8_lossy(&shown.stdout).into_owned())
    };
    show("tasks.md")?;
    let text = l7r_records::features::archive::tasks_parts::full_with(&show);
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

// `text` (the tasks.md of the feature at `dir`) with each late note under open `task`'s box taken out and filed as an open box of its own,
// and what the tick says of each, one line a note. A note that no letter is left for stays under `task`, and that is said.
pub fn split(root: &Path, dir: &Path, text: &str, task: &str) -> (String, Vec<String>) {
    let marked = after_hand_in(root, dir, text, task);
    let text = marked.as_str();
    let notes = folded::late(text, task);
    if notes.is_empty() {
        return (text.to_owned(), Vec::new());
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
    for (id, note) in &boxes {
        let title = format!(
            "{} (folded into {task} late, {}: kept open at its tick, 477 T37)",
            note.finding, note.who
        );
        out = l7r_gate_task_base::insert::add_box(&out, id, &title, false).applied(&out);
    }
    (out, said)
}

#[cfg(test)]
mod tests;
