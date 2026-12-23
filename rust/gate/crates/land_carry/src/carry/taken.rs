// A change APPLIED AGAIN files no task line the base already holds (464 T134): after the no-commit form's pick ([`super::apply`]),
// and before the commit form commits (464 T137, [`picked`]),
// a `specs/*/tasks.md` the applied commit changes loses each task box the pick ADDED (against HEAD) whose id HEAD already holds
// with the same words - the box ticked or open alike - with the lines under it the pick added beside it, so the id stands once.
//
// WHY: an eject's revert keeps `specs/` (`land/eject_revert.rs`), so a repair that re-applies the ejected change meets the task
// lines it filed already standing; git's text merge of the pick placed the box again where its hunk's context matched - repair
// r70's re-application of bc9b5655b5 (393e7566a1, a clean pick) filed 464 T126's box a second time after T128 while the first stood
// (develop's snapshot 8ec3d29d88, lines 26 and 30), caught only by the landing gate's spec-lint. 461 T240's merge driver runs on
// the pulls of main alone, so no merge rule saw it.
//
// A WITHDRAWN BOX STAYS WITHDRAWN (468 T70): a box's words and the same words with `make task-withdraw`'s ` Withdrawn <date>: <why>`
// appended are one task, and of the two the withdrawal stands - an open copy the pick added beside HEAD's withdrawal is dropped, and
// HEAD's open box beside a withdrawal the pick added gives way to it, with the lines under it; the task's unfilled plan stub goes too
// wherever its box ends ticked ([`unstubbed`]). WHY: 470 T35's tree stood at develop and built on 468 T66's diff, which filed T67;
// its hand-in onto staging, where T67 had been withdrawn, re-added the open box and its 29-line stub, put back by hand.
//
// A box under an id HEAD holds with OTHER words is another task, not this one again: kept, for spec-lint's duplicate-id check to
// name (464 T131) - dropping it would lose a task silently. A box the change ticked is no second line: the id's count does not grow.
//
// HEAD's boxes are its tasks.md and its archive (tasks-done.md, its parts) read as one, as spec-lint's taken-id check reads them
// (`land/taken_ids.rs`; 468 T12). WHY: repair r105's re-hand of 462 T637 re-applied 88a5e4aff0, whose task-add had filed T641, onto
// a base where a landing had ticked T641 and `make tick` had moved it to tasks-done.md; read from tasks.md alone T641 was not held,
// so 95972648e6 revived its box open and the correctness tier refused every snapshot ("task id T641 is on two task lines") until
// 462 T648 removed it.

use std::collections::HashMap;
use std::path::Path;

use l7r_gate_plan::plan::template::without_stub;
use l7r_records::features::tasks::{done_text, joined, DONE};
use l7r_records::features::{archive, task_view};

use super::super::unfinished::{git, index_paths, lines};
use super::ledger::NO_UNION;
use super::NO_DRIVER;

// A task box's id and its words: `- [ ] T126 words` or `- [x] T126 words` as `("T126", "words")`.
fn task(line: &str) -> Option<(&str, &str)> {
    let rest = ["- [ ] ", "- [x] ", "- [X] "]
        .iter()
        .find_map(|b| line.strip_prefix(b))?;
    let (id, words) = rest.split_once(' ').unwrap_or((rest, ""));
    let digits = id.strip_prefix('T')?;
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
            // `-a[,b] +c[,d] @@`: the new side opens at c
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

// `merged` without each box at an `added` line whose id `base` holds with its words and that `merged` with `done` (the working
// tree's archive) holds more often than `base`, with the added lines under it; the ids dropped. `base` is HEAD's tasks.md and its
// archive as one.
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
    // a withdrawal the apply added of a box the base holds open (468 T70, the other way round): the base's open box goes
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
    // Some(true): an added box's added lines go with it; Some(false): the base's open box's lines, whichever side git gave them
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
            // the base holds the id with these words, or withdrawn from them (468 T70): `make task-withdraw` appends to the line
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

// Are `words` a box's `open` words withdrawn - `make task-withdraw`'s ` Withdrawn <date>: <why>` appended to them?
fn withdrawn(words: &str, open: &str) -> bool {
    words
        .strip_prefix(open)
        .is_some_and(|rest| rest.starts_with(" Withdrawn "))
}

// `merged` (the pulls' driver's, [`super::pull_tasks`]) without each open box it holds beside the same task withdrawn, and the lines
// under that box, where neither side alone held both - the pair is the merge's (468 T72). WHY: [`again`] keeps a withdrawal withdrawn
// on a carry and a hand-in (468 T70), but the pulls of main run no `again`: a side filing a task open and the other holding it filed
// and withdrawn were both kept by [`super::keep_both`]. A pair a side already held is that side's own, left for spec-lint to name.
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

// Each `specs/*/tasks.md` `sha` changes, in `root`'s working tree, without the boxes the apply filed again (the module's doc),
// staged; each file so changed with the ids dropped.
pub fn again(root: &Path, sha: &str) -> Result<Vec<String>, String> {
    // against its first parent: `diff-tree` of a merge alone lists nothing (497 T62)
    let parent = format!("{sha}^");
    let changed = ["diff-tree", "--name-only", "-r", &parent, sha];
    let names = lines(&git(root, &changed)?.1);
    let mut said = Vec::new();
    // tasks.md, or a rolled-over part of it (477 T330), each file's own boxes against the base's whole tasks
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

// `dir`'s plan.md and its rolled-over parts (477 T329) in `root`'s working tree without the unfilled stub of each of `ids` whose box
// in `boxes` (the tasks and their archive) is ticked, staged; each file so changed with the ids (468 T70). An emptied part is left
// for the tick's archive to tidy. WHY: a withdrawal removes its task's stub and a
// tick never leaves one unfilled, so a stub standing beside a closed box is the other side's older copy - 470 T35's hand-in re-added
// 468 T67's 29-line stub beside staging's withdrawal. A section filled in is a decision, left for the plan review to name.
fn unstubbed(root: &Path, dir: &str, boxes: &str, ids: &[String]) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    // plan.md and each rolled-over part it lists (477 T329), a stub dropped from the file holding it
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

// `dir`'s tasks.md and its archive at `rev` in `root`, read as one (spec-lint's taken-id reading, 468 T12); a file `rev` lacks is empty.
#[must_use]
pub fn held_at(root: &Path, rev: &str, dir: &str) -> String {
    let read = |rel: &str| {
        git(root, &["show", &format!("{rev}:{dir}{rel}")])
            .ok()
            .filter(|(rc, _)| *rc == 0)
            .map(|(_, out)| out)
    };
    // the open tasks read whole, a rolled-over tasks.md's parts too (477 T330)
    // and its tasks that are files of their own, open and finished (498 T07)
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

// Does `boxes` hold `id`'s box ticked - done, or withdrawn?
fn closed(boxes: &str, id: &str) -> bool {
    ["- [x] ", "- [X] "]
        .iter()
        .any(|b| boxes.lines().any(|l| l.starts_with(&format!("{b}{id} "))))
}

// A merged plan.md (a pull of main's, [`super::pull_stubs`]) without the unfilled stub of each task a side holds closed in its tasks
// (with their archive) and holds no section of in its plan.md - the stub stands only because the other side's older copy kept it
// (468 T74); the ids dropped. `sides` is each merged side's plan.md and tasks. WHY: a withdrawal removes its task's stub and a tick
// never leaves one unfilled, as [`unstubbed`] holds on a carry and a hand-in (468 T70); a pull merged plan.md as text, so a side
// that filed a task open kept its stub beside the other side's withdrawal of it. A section a side filled in, or a stub a side holds
// beside its own closed box, is left - the first for the plan review, the second that side's own. The hand-in asks it of its base
// alone (494 T68, `hand_in/plan/stubs.rs`'s `brought_back`).
#[must_use]
pub fn stale_stubs(merged: &str, sides: &[(&str, &str)]) -> (String, Vec<String>) {
    let headed: Vec<&str> = merged
        .lines()
        .filter(|l| l.starts_with("##"))
        .flat_map(|l| l.split(|c: char| !c.is_ascii_alphanumeric()))
        .filter(|w| {
            w.strip_prefix('T')
                .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        })
        .collect();
    let (mut out, mut ids) = (merged.to_owned(), Vec::new());
    // a stub dropped once is no section any more: the other side's pass finds nothing of it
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

// THE COMMIT FORM'S CLEAN PICK (464 T137): `sha` picked onto `root`'s HEAD uncommitted, the boxes it filed again dropped
// ([`again`]), then committed as the pick would have - its message and authorship kept (`commit -C`), no hook run - or nothing
// committed where nothing is left staged (every change already in HEAD); the files so changed. WHY: `git cherry-pick` commits a
// clean pick at once, so T134's drop ran in the no-commit form alone and `make carry` of the r70 re-apply filed T126 twice.
// None where the pick did not apply cleanly, the tree as it was: a conflict is undone (`reset --merge`, the abort's own) for the
// carry's committed pick to meet it again and leave it standing for `--continue`, as it always has - a `-n` pick writes no
// `CHERRY_PICK_HEAD` to continue. Label: the algorithmically easier route (one pick more, on a conflict alone).
pub fn picked(root: &Path, sha: &str) -> Result<Option<Vec<String>>, String> {
    // a test's stand-in for a `-n` pick that failed where the committed pick then applies (464 T155: the carry's `rc == 0` path)
    #[cfg(test)]
    if NOT_PICKED.get() {
        return Ok(None);
    }
    let pick = ["-c", NO_DRIVER, "-c", NO_UNION, "cherry-pick", "-n", sha];
    if git(root, &pick)?.0 != 0 {
        if !index_paths(root)?.0.is_empty() {
            git(root, &["reset", "-q", "--merge"])?;
        }
        return Ok(None);
    }
    let mut kept = again(root, sha)?;
    // a bare open box given its lines back before the commit, as beside a conflict (468 T05)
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

// A LANE'S PICK OF ITS CHAIN ONTO MAIN FILES NO BOX AGAIN (477 T183): `sha` picked onto `root`'s HEAD uncommitted, the boxes it
// laid again dropped ([`again`]), then committed as `git cherry-pick --allow-empty --keep-redundant-commits` would - its message and
// authorship kept (`commit -C`, which the lane's reading of a copy as its change asks), a copy made whatever is left. False where the
// pick did not apply, its stop left for the caller to abort; the boxes dropped. WHY: lane-324's hold-out picked r369's c980dd224c
// onto an `origin/main` that held its 484 T27 box after T23, and git's clean merge appended it again after T26 - spec-lint refused
// the batch three times ("task id T27 is taken") and it was ended by hand (`ask:lane-324-dup-box`). A merge is picked as what it
// changes against its first parent, its copy one commit (497 T62). A file it adds where a held-out change's renames took its directory
// away follows that directory ([`follow`], 499 T27: lane-628's copy of 6fe654eb50 laid a crate directory with no `Cargo.toml`).
//
// # Errors
//
// git that cannot be run, a file that cannot be written, or the copy's commit refused.
pub fn pick_copy(root: &Path, sha: &str) -> Result<Option<Vec<String>>, String> {
    // git takes `-m 1` of a commit with one parent as that parent
    if git(root, &["cherry-pick", "-n", "-m", "1", sha])?.0 != 0 {
        return Ok(None);
    }
    // a file added where a held-out change's renames took its directory away follows it (499 T27, [`follow`])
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
    // Set by a test: [`picked`] answers None at once, as a `-n` pick that did not apply.
    pub(super) static NOT_PICKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub mod filed;
mod follow;

#[cfg(test)]
mod tests;
