// A change that is applied again files no task line the base already holds. After a pick is laid onto HEAD and before it is
// committed, each `specs/*/tasks.md` the picked commit changes loses every task box that the pick added and whose id HEAD already
// holds with the same words, ticked or open. The lines the pick added under such a box go with it, so the id stands once.
//
// Without this, a repair that applies an ejected change again would file its tasks twice. The eject's revert keeps `specs/`
// (`eject_revert.rs`), so the task lines still stand, and git's text merge of the pick adds a box again wherever the lines around it
// match. The merge driver for tasks.md runs only on the pulls of main, so no other merge rule sees the second box.
//
// A withdrawn box stays withdrawn. A box's words, and the same words with the ` Withdrawn <date>: <why>` that `make task-withdraw`
// appends, are one task, and the withdrawal wins on whichever side it stands: an open copy that the pick adds is dropped, and HEAD's
// open box gives way to a withdrawal that the pick adds. The task's unfilled plan stub goes too wherever its box ends ticked
// ([`unstubbed`]).
//
// A box whose id HEAD holds with other words is another task. It is kept for spec-lint's duplicate-id check to name, since dropping
// it would lose a task silently. A box that the change ticks is no second line, because the count of its id does not grow.
//
// HEAD's boxes are read from its tasks.md and its archive together, as the check for taken ids reads them. Read from tasks.md
// alone, a task that was ticked and archived since would look absent, and the pick would bring it back open.

use std::collections::HashMap;
use std::path::Path;

use l7r_gate_plan::plan::template::without_stub;
use l7r_records::features::tasks::{done_text, joined, DONE};
use l7r_records::features::{archive, task_view};

use super::super::unfinished::{git, index_paths, lines};
use super::keyed::NO_KEYED;
use super::ledger::NO_UNION;
use super::NO_DRIVER;

// A task box's id and its words: `- [ ] T126 words` or `- [x] T126 words` as `("T126", "words")`.
fn task(line: &str) -> Option<(&str, &str)> {
    let rest = ["- [ ] ", "- [x] ", "- [X] "]
        .iter()
        .find_map(|b| line.strip_prefix(b))?;
    let (id, words) = rest.split_once(' ').unwrap_or((rest, ""));
    let digits = id.strip_prefix(['T', 'S'])?;
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .then_some((id, words.trim_end()))
}

// Each id's boxes in `text`: their words.
fn boxes(text: &str) -> HashMap<&str, Vec<&str>> {
    let mut out: HashMap<&str, Vec<&str>> = HashMap::new();
    for (id, words) in text.lines().filter_map(task) {
        out.entry(id).or_default().push(words);
    }
    out
}

// The line numbers (1-based) of the new side a `git diff -U0` adds.
fn added(diff: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut at = 0;
    for line in diff.lines() {
        if let Some(head) = line.strip_prefix("@@ ") {
            // in `-a[,b] +c[,d] @@` the new side opens at c
            at = head
                .split(' ')
                .find_map(|w| w.strip_prefix('+'))
                .and_then(|w| w.split(',').next()?.parse().ok())
                .unwrap_or(0);
        } else if line.starts_with('+') && !line.starts_with("+++") {
            out.push(at);
            at += 1;
        }
    }
    out
}

// Returns `merged` without the boxes the pick filed again, with the ids dropped. A box is dropped where it stands at an `added`
// line, `base` holds its id with its words, and `merged` with `done` (the working tree's archive) holds the id more often than
// `base` does. The added lines under it go too. Where the pick added the withdrawal of a box that `base` holds open, that open box
// goes instead. `base` is HEAD's tasks.md and its archive as one text.
fn dropped(base: &str, merged: &str, done: &str, added: &[usize]) -> (String, Vec<String>) {
    let all = joined(merged, done);
    let (held, now) = (boxes(base), boxes(&all));
    let mut extra: HashMap<&str, usize> = now
        .iter()
        .filter_map(|(id, all)| {
            let was = held.get(id)?.len();
            (all.len() > was).then(|| (*id, all.len() - was))
        })
        .collect();
    let lines: Vec<&str> = merged.split_inclusive('\n').collect();
    let fresh = |n: usize| added.contains(&(n + 1));
    // where the pick added the withdrawal of a box the base holds open, it is the base's open box that goes
    let mut stale: Vec<(&str, &str)> = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        let Some((id, words)) = task(line).filter(|_| fresh(n) && !line.starts_with("- [ ] "))
        else {
            continue;
        };
        let open = held
            .get(id)
            .and_then(|was| was.iter().find(|o| withdrawn(words, o)));
        if let (Some(open), Some(left)) = (open, extra.get_mut(id).filter(|left| **left > 0)) {
            *left -= 1;
            stale.push((id, open));
        }
    }
    let (mut out, mut ids) = (String::new(), Vec::new());
    // Some(true): an added box is being dropped, and only added lines go with it. Some(false): the base's open box is, and every
    // line under it goes, since git may count the lines that both boxes have as either side's.
    let mut dropping: Option<bool> = None;
    for (n, line) in lines.iter().enumerate() {
        let under = line.starts_with([' ', '\t']) && !line.trim().is_empty();
        if !under || (dropping == Some(true) && !fresh(n)) {
            dropping = None;
        }
        if let Some((id, words)) = task(line) {
            let at = stale.iter().position(|s| *s == (id, words));
            if let Some(at) = at.filter(|_| line.starts_with("- [ ] ") && !fresh(n)) {
                stale.remove(at);
                dropping = Some(false);
                ids.push(id.to_owned());
                continue;
            }
            // the base holds the id with these words, or withdrawn from them
            let same = |was: &&str| *was == words || withdrawn(was, words);
            let left = extra.get_mut(id).filter(|left| **left > 0 && fresh(n));
            if let Some(left) = left.filter(|_| held[id].iter().any(&same)) {
                *left -= 1;
                dropping = Some(true);
                ids.push(id.to_owned());
                continue;
            }
        }
        if dropping.is_none() {
            out.push_str(line);
        }
    }
    (out, ids)
}

// Whether `words` are a box's `open` words withdrawn, with the ` Withdrawn <date>: <why>` of `make task-withdraw` appended.
fn withdrawn(words: &str, open: &str) -> bool {
    words
        .strip_prefix(open)
        .is_some_and(|rest| rest.starts_with(" Withdrawn "))
}

// Returns `merged`, the text the tasks.md driver makes on a pull of main ([`super::pull_tasks`]), without each open box that stands
// beside the same task withdrawn, and without the lines under it. A pull never runs [`again`], and [`super::keep_both`] keeps both
// boxes where one side holds the task open and the other holds it withdrawn. A pair that one side already held by itself is left for
// spec-lint to name.
pub(super) fn withdrawn_once(ours: &str, theirs: &str, merged: &str) -> String {
    let pair = |text: &str, id: &str, open: &str| {
        let boxes = boxes(text);
        let words = boxes.get(id).map_or(&[][..], Vec::as_slice);
        words.contains(&open) && words.iter().any(|w| withdrawn(w, open))
    };
    let held = boxes(merged);
    let (mut out, mut dropping) = (String::new(), false);
    for line in merged.split_inclusive('\n') {
        dropping &= line.starts_with([' ', '\t']) && !line.trim().is_empty();
        if let Some((id, open)) = task(line).filter(|_| line.starts_with("- [ ] ")) {
            let gone = held[id].iter().any(|w| withdrawn(w, open));
            dropping = gone && !pair(ours, id, open) && !pair(theirs, id, open);
        }
        if !dropping {
            out.push_str(line);
        }
    }
    out
}

// Drops the boxes that the pick of `sha` filed again (see the top of this file) from each `specs/*/tasks.md` it changes in the
// working tree of `root`, and stages the result. Returns one line for each file changed, with the ids dropped.
pub fn again(root: &Path, sha: &str) -> Result<Vec<String>, String> {
    // compared with its first parent, since `diff-tree` of a merge alone lists nothing
    let parent = format!("{sha}^");
    let changed = ["diff-tree", "--name-only", "-r", &parent, sha];
    let names = lines(&git(root, &changed)?.1);
    let mut said = Vec::new();
    // the path is tasks.md or a part that it was split into, each file's boxes held against all the tasks of the base
    for path in names.iter().filter(|p| super::tasks_md(p)) {
        let dir = &super::feature_dir(path);
        let base = held_at(root, "HEAD", dir);
        let text = std::fs::read_to_string(root.join(path)).unwrap_or_default();
        let done = done_text(&root.join(dir)).unwrap_or_default();
        let all = joined(&text, &done);
        let (held, now) = (boxes(&base), boxes(&all));
        let grew = now
            .iter()
            .any(|(id, all)| held.get(id).is_some_and(|was| all.len() > was.len()));
        if !grew {
            continue;
        }
        let diff = git(
            root,
            &[
                "diff",
                "-U0",
                "--no-color",
                "--no-ext-diff",
                "HEAD",
                "--",
                path,
            ],
        )?
        .1;
        let (kept, ids) = dropped(&base, &text, &done, &added(&diff));
        if ids.is_empty() {
            continue;
        }
        std::fs::write(root.join(path), &kept).map_err(super::super::io)?;
        git(root, &["add", "--", path])?;
        said.push(format!(
            "{path} (a task line the base holds, dropped: {})",
            ids.join(", ")
        ));
        said.extend(unstubbed(root, dir, &joined(&kept, &done), &ids)?);
    }
    Ok(said)
}

// Drops from `dir`'s plan.md, and from the parts it was split into, the unfilled stub of each of `ids` whose box is ticked in
// `boxes` (the tasks and their archive), and stages the files. Returns one line for each file changed. A withdrawal removes its
// task's stub and a tick never leaves one unfilled, so a stub beside a closed box is the other side's older copy. A section that was
// filled in holds decisions, so it is left for the plan review to name. A part left empty is tidied by the tick's archive.
fn unstubbed(root: &Path, dir: &str, boxes: &str, ids: &[String]) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    // a stub is dropped from whichever file holds it, plan.md or one of the parts it lists
    for file in archive::plan_parts::files(&root.join(dir)) {
        let Ok(mut plan) = std::fs::read_to_string(&file) else {
            continue;
        };
        let mut gone = Vec::new();
        for id in ids {
            if !closed(boxes, id) || gone.contains(id) {
                continue;
            }
            if let Ok(Some(left)) = without_stub(&plan, id) {
                plan = left;
                gone.push(id.clone());
            }
        }
        if gone.is_empty() {
            continue;
        }
        let rel = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .display()
            .to_string();
        std::fs::write(&file, plan).map_err(super::super::io)?;
        git(root, &["add", "--", &rel])?;
        said.push(format!(
            "{rel} (a closed task's stub, dropped: {})",
            gone.join(", ")
        ));
    }
    Ok(said)
}

// `dir`'s tasks.md and its archive at `rev` in `root`, read as one text. A file that `rev` lacks reads as empty.
#[must_use]
pub fn held_at(root: &Path, rev: &str, dir: &str) -> String {
    let read = |rel: &str| {
        git(root, &["show", &format!("{rev}:{dir}{rel}")])
            .ok()
            .filter(|(rc, _)| *rc == 0)
            .map(|(_, out)| out)
    };
    // the open tasks with the parts a split tasks.md lists, and the tasks that are files of their own, open and finished
    let home = dir.trim_end_matches('/');
    let home = home.strip_prefix("specs/").unwrap_or(home);
    let files = task_view::of_revision(root, rev, &[home]).concat();
    let lists = joined(
        &archive::tasks_parts::full_with(&read),
        &archive::text(&read, DONE),
    );
    let own = task_view::lines(&files, true) + &task_view::lines(&files, false);
    joined(&lists, &own)
}

// Whether `boxes` holds `id`'s box ticked, as done or as withdrawn.
fn closed(boxes: &str, id: &str) -> bool {
    ["- [x] ", "- [X] "]
        .iter()
        .any(|b| boxes.lines().any(|l| l.starts_with(&format!("{b}{id} "))))
}

// Drops from `merged`, the plan.md a pull of main makes ([`super::pull_stubs`]), the unfilled stub of each task that one side holds
// closed in its tasks and has no section for in its plan.md. Such a stub stands only because the other side's older copy kept it: a
// withdrawal removes its task's stub, a tick never leaves one unfilled, and a pull merges plan.md as text. Returns the text and the
// ids dropped. `sides` is each side's plan.md with its tasks and their archive.
//
// A section that a side filled in is left for the plan review, and a stub that a side holds beside its own closed box is left as
// that side's own. The hand-in asks the same of its base alone (`brought_back` in the hand-in crate's `hand_in/plan/stubs.rs`).
#[must_use]
pub fn stale_stubs(merged: &str, sides: &[(&str, &str)]) -> (String, Vec<String>) {
    let headed: Vec<&str> = merged
        .lines()
        .filter(|l| l.starts_with("##"))
        .flat_map(|l| l.split(|c: char| !c.is_ascii_alphanumeric()))
        .filter(|w| {
            w.strip_prefix(['T', 'S'])
                .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        })
        .collect();
    let (mut out, mut ids) = (merged.to_owned(), Vec::new());
    // a stub already dropped is no longer in `out`, so the other side's pass does not count it again
    for &(plan, tasks) in sides {
        for id in headed.iter().filter(|id| closed(tasks, id)) {
            if let (Ok(None), Ok(Some(left))) = (without_stub(plan, id), without_stub(&out, id)) {
                out = left;
                ids.push((*id).to_owned());
            }
        }
    }
    (out, ids)
}

// The commit form's clean pick: `sha` is picked onto `root`'s HEAD uncommitted, the boxes it filed again are dropped ([`again`]), and
// the result is committed with the message and author of `sha`, no hook run. A plain `git cherry-pick` commits a clean pick at once,
// before the boxes could be dropped. Nothing is committed where nothing is left staged, every change being in HEAD already. Returns
// a line for each file it corrected.
//
// Returns None where the pick did not apply cleanly, with the tree put back as it was. The carry's committed pick then meets the
// conflict again and leaves it standing for `--continue`, which a `-n` pick cannot offer since it writes no `CHERRY_PICK_HEAD`.
// Picking twice is the simpler way, and it costs a second pick only on a conflict.
pub fn picked(root: &Path, sha: &str) -> Result<Option<Vec<String>>, String> {
    // a test stands in here for a `-n` pick that fails where the committed pick then applies
    #[cfg(test)]
    if NOT_PICKED.get() {
        return Ok(None);
    }
    let config = ["-c", NO_DRIVER, "-c", NO_KEYED, "-c", NO_UNION];
    let pick = [&config[..], &["cherry-pick", "-n", sha]].concat();
    if git(root, &pick)?.0 != 0 {
        if !index_paths(root)?.0.is_empty() {
            git(root, &["reset", "-q", "--merge"])?;
        }
        return Ok(None);
    }
    let mut kept = again(root, sha)?;
    // an open box that lost its lines is given them back before the commit, as it is beside a conflict
    kept.extend(super::clean_boxes(root, sha, &[])?);
    if git(root, &["diff", "--cached", "--quiet"])?.0 != 0 {
        let (rc, out) = git(root, &["commit", "-q", "--no-verify", "-C", sha])?;
        if rc != 0 {
            return Err(format!(
                "the commit of {sha}'s pick failed: {}",
                lines(&out).join(" | ")
            ));
        }
    }
    Ok(Some(kept))
}

// The lane's pick of a chain's commit onto main: `sha` is picked onto `root`'s HEAD uncommitted, the boxes it filed again are
// dropped ([`again`]), and a copy is committed whatever is left, with the message and author of `sha`, by which the lane reads the
// copy as its change. git's clean merge would otherwise append a box again that main holds at another place, and spec-lint would
// refuse the batch for an id on two lines.
//
// A merge is picked as what it changes against its first parent, and its copy is one commit. A file it adds to a directory that a
// held-out change's renames took away follows that directory ([`follow`]). Returns a line for each file corrected or moved, or None
// where the pick did not apply; its stop is then left for the caller to abort.
//
// # Errors
//
// git that cannot be run, a file that cannot be written, or a copy whose commit git refuses.
pub fn pick_copy(root: &Path, sha: &str) -> Result<Option<Vec<String>>, String> {
    let sha = &*super::relaid::onto(root, sha, "HEAD")?;
    // git takes `-m 1` of a commit with one parent as that parent
    if git(root, &["cherry-pick", "-n", "-m", "1", sha])?.0 != 0 {
        return Ok(None);
    }
    // before the boxes are read, each added file is moved to where its directory went
    let moved = follow::follow(root, sha)?;
    let mut kept = again(root, sha)?;
    kept.extend(moved);
    let (rc, out) = git(
        root,
        &["commit", "-q", "--no-verify", "--allow-empty", "-C", sha],
    )?;
    if rc != 0 {
        return Err(format!(
            "the copy of {sha}'s pick failed: {}",
            lines(&out).join(" | ")
        ));
    }
    Ok(Some(kept))
}

#[cfg(test)]
thread_local! {
    // Set by a test, it makes [`picked`] answer None at once, as for a `-n` pick that did not apply.
    pub(super) static NOT_PICKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub mod filed;
mod follow;

#[cfg(test)]
mod tests;
