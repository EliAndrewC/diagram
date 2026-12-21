// A LATE NOTE KEPT OPEN AT ITS TASK'S TICK (477 T37; the tier review of lane-255, finding f319). `make task-add FOLD_INTO=T<n>`
// marks a note late where T<n> had a builder in flight when it was filed (`l7r_gate_plan::plan::folded::LATE`): that builder took its
// tree and read its plan section before the note was there, so its hand-in may not hold it. `make tick` keeps every line under a
// box and the archive then moves the block to tasks-done.md, so before 477 T37 such a note was archived with T<n>, unbuilt - and the
// likeliest use was the unsafe one, since 477 T25's hint names open tasks touching the same files, often in flight.
//
// So the tick of T<n> - a landing's and a hand tick alike, each archiving the block - takes each late note out of T<n>'s block first
// and files it as an open box of its own, `T<n><letter>` (the first letter no id of the feature's tasks, archive or plan names),
// its research `rendering` as `make task-add`'s, before the GM's box; a plain note rides with T<n> as before. A DECISION of 477 T37:
// a letter of T<n>'s own number, not the next free number, which `make task-add` reserves across trees under its filing lock - the
// tick holds no such lock, and a lettered id no other tree's filing ever takes (`make task-add` hands out numbers only).
//
// THE TWO WINDOWS 477 T37 LEFT (477 T42). A note filed after T<n>'s hand-in was made but before its tick - the carry has deleted
// its refs, so `make task-add`'s in-flight reading finds no one - is marked late here, at the tick: a plain note under T<n> that
// its last hand-in's commit (the pool log's last `done` line naming T<n>) does not hold was filed after it, unseen. And a late
// note the builder's own tree held, which `make plan-section` printed beside its section, loses its mark at the hand-in (the land
// crate's `hand_in/late.rs`), so it rides with T<n> as built.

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
    // the whole plan, its rolled-over parts too (477 T238), then its archive
    text += &l7r_records::features::archive::plan_parts::full(dir);
    text += &std::fs::read_to_string(dir.join("plan-done.md")).unwrap_or_default();
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| {
            let rest = w.strip_prefix('T').unwrap_or_default();
            let digits = rest.trim_end_matches(|c: char| c.is_ascii_lowercase());
            !digits.is_empty()
                && digits.bytes().all(|b| b.is_ascii_digit())
                && rest.len() - digits.len() <= 1
        })
        .map(id_key)
        .collect()
}

// THE TASK'S LAST HAND-IN (477 T42): the commit of the pool log's last `done` line naming `task` of the feature at `dir` (its
// `detail` `<feature> <tasks>`, the tasks joined by `,`), and its tasks.md as that commit holds it; none where no line names it or
// git cannot show the file.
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
    // the commit's whole open tasks, its rolled-over parts read in their place (477 T330), wherever the feature stands there (498 T04)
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

// `text` with each plain note under open `task`'s box that its last hand-in's commit ([`handed`]) did not hold marked late (477
// T42): it was filed after that commit was made, so its builder never saw it - the window where the carry has deleted the task's
// refs and its landing has not yet ticked it, which `make task-add`'s in-flight reading cannot see. Left as it is where no hand-in
// is found, or its commit holds no open box of `task`.
fn after_hand_in(root: &Path, dir: &Path, text: &str, task: &str) -> String {
    let Some((sha, then)) = handed(root, dir, task).filter(|(_, t)| folded::at(t, task).is_some())
    else {
        return text.to_owned();
    };
    let short: String = sha.chars().take(10).collect();
    let who = format!("filed after {task}'s hand-in {short}");
    folded::marked(text, task, &folded::findings(&then, task), &who)
}

// `text` (the tasks.md of the feature at `dir`) with each late note under open `task`'s box taken out and filed as an open box of
// its own (the module's doc); what the tick says of each, one line a note. A note no letter is left for stays under `task`, said.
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
