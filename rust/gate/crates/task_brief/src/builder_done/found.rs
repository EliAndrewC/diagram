// The hand-in's door in: `make builder-done`'s arguments checked and the pool tree its tasks hold found.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;

use karo_gate_core::Reply;
use karo_text::builder_pool::{self, Tree};

use super::{Done, Doors, Found, USAGE};
use crate::builder_tree::{self, feature_key, refused, task_list, Pool};

// What `make builder-done` was given beside its tasks and feature.
#[derive(Clone, Copy)]
pub struct Words<'a> {
    // `MSG`: the commit's subject, and its body after a blank line.
    pub msg: &'a str,
    // `GUARD`: the guard-edit reason, empty where none was given.
    pub guard: &'a str,
    // The model the co-author trailer names ([`super::session_model`]), read by the caller; empty for the plain `Claude`.
    pub model: &'a str,
}

impl<'a> Words<'a> {
    // `msg` and `guard` with no model.
    #[must_use]
    pub fn plain(msg: &'a str, guard: &'a str) -> Self {
        Self {
            msg,
            guard,
            model: "",
        }
    }
}

// `make builder-done`'s arguments checked and the pool tree its tasks hold found ([`Found`]); the refusal where either fails.
//
// # Errors
// The command's refusal, nothing done: no tasks, feature or subject, a body with no blank line before it, a guard reason too short, no
// repository, no tree held by exactly these tasks (or, for a repair, by these and others), a task handed in from that tree already,
// that tree gone from disk, a tree its batch's next fix-up moved on from, or done refs that could not be read.
pub fn found(args: &[String], cwd: &Path, words: Words) -> Result<Found, Reply> {
    found_by(args, cwd, words, Doors::live())
}

// What `make builder-done` was asked, its words read ([`asked`]).
struct Asked {
    tasks: Vec<String>,
    feature: String,
    subject: String,
    body: String,
    guard: String,
}

// [`found`], what it asks of git and the pool's trees through `doors`.
pub(super) fn found_by(
    args: &[String],
    cwd: &Path,
    words: Words,
    doors: Doors,
) -> Result<Found, Reply> {
    let a = asked(args, words)?;
    let p = (doors.pool)(cwd).map_err(|no| refused(format!("builder-done: {no}\n")))?;
    let held = hold(&p, &a, &doors)?;
    let rest = left(&p, &a, &held, &doors)?;
    let dones = dones_or_refused((doors.dones)(&p.clone))?;
    Ok(Found {
        tree: held.tree,
        // the asked tasks in the hold's order: the first names a hand-in's own files
        tasks: held
            .tasks
            .iter()
            .filter(|t| a.tasks.contains(t))
            .cloned()
            .collect(),
        rest,
        feature: a.feature,
        subject: a.subject,
        also: super::also::of(&a.body, &held.tasks),
        held: held.tasks,
        body: a.body,
        guard: a.guard,
        dones,
        trailer: super::trailer::of(words.model),
        p,
        spans: RefCell::default(),
        doors,
    })
}

// The command's words read: the tasks, the feature, MSG's subject and body, the guard reason; the refusal where one is wrong.
fn asked(args: &[String], Words { msg, guard, .. }: Words) -> Result<Asked, Reply> {
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let tasks = task_list(arg(0));
    let feature = feature_key(arg(1));
    if tasks.is_empty() {
        return Err(refused(USAGE.to_owned()));
    }
    if feature.is_empty() {
        return Err(refused(format!(
            "builder-done: refused - F=<feature> (or SPECIFY_FEATURE) names the feature whose tasks hold the tree\n{USAGE}"
        )));
    }
    // MSG's first line is the subject; a body after a blank line is kept, the Decisions list that a review tier past the builder's asks
    // for
    let (subject, body) = match msg.trim().split_once('\n') {
        Some((subject, rest)) => (subject.trim(), Some(rest)),
        None => (msg.trim(), None),
    };
    let body = match body.map(|b| b.strip_prefix('\n').or_else(|| b.strip_prefix("\r\n"))) {
        None => "",
        Some(Some(body)) => body.trim(),
        Some(None) => "\n",
    };
    if subject.is_empty() || body == "\n" {
        return Err(refused(format!(
            "builder-done: refused - MSG is the commit's subject, one line, then (a body, the Decisions list) a blank line and the body\n{USAGE}"
        )));
    }
    let guard = guard.trim();
    if !guard.is_empty() && !karo_base::escape::enough(guard) {
        return Err(refused("builder-done: refused - GUARD needs a reason of two words or more: it is the commit's GUARD_EDIT_OK: line\n".to_owned()));
    }
    Ok(Asked {
        tasks,
        feature,
        subject: subject.to_owned(),
        body: body.to_owned(),
        guard: guard.to_owned(),
    })
}

// The pool tree the asked tasks hold, standing on disk; the refusal where they hold none, or not as asked.
fn hold(p: &Pool, a: &Asked, doors: &Doors) -> Result<Tree, Reply> {
    let (tasks, feature) = (&a.tasks, &a.feature);
    let trees = builder_pool::read(&p.common);
    // the refusal of a fix-up's command run in a tree its batch's next fix-up moved on from
    if let Some(no) = (doors.moved_on)(&p.top, &trees, (tasks, feature)) {
        return Err(no);
    }
    let Some(held) = trees
        .iter()
        .find(|t| builder_tree::holds(t, tasks, feature))
    else {
        return Err(refused(format!(
            "builder-done: refused - {feature} {} holds no pool tree (make builder-trees lists them){}\n",
            tasks.join(","),
            super::repair_held::said(p, &trees, tasks)
        )));
    };
    let all = |a: &[String]| a.iter().cloned().collect::<BTreeSet<String>>();
    // a repair's builder may hand in a subset of its hold, the tree kept for the rest (`Found::rest`)
    let repair = || {
        super::briefs(p, &held.tree, &held.holder())
            .iter()
            .any(|e| e["repair"].is_string())
    };
    let subset = all(tasks).is_subset(&all(&held.tasks)) && repair();
    if all(&held.tasks) != all(tasks) && !subset {
        return Err(refused(format!(
            "builder-done: refused - {} is held by {}: make builder-done T={} F={feature} MSG=...\n",
            held.tree.display(),
            held.holder(),
            held.tasks.join(",")
        )));
    }
    if !held.tree.is_dir() {
        return Err(refused(format!(
            "builder-done: refused - {} is gone from disk: make builder-tree-release T={} F={feature}, then make builder-tree-drop\n",
            held.tree.display(),
            held.tasks.join(",")
        )));
    }
    Ok(held.clone())
}

// The hold's tasks neither this hand-in nor an earlier one from the tree answers; the refusal where an asked one was handed in
// from it already.
fn left(p: &Pool, a: &Asked, held: &Tree, doors: &Doors) -> Result<Vec<String>, Reply> {
    // none counts as handed in already where a fix-up's merge into `staging` is owed there: its `done` line is written, and the same
    // command finishes the merge
    let handed = if (doors.owed)(&held.tree) {
        Vec::new()
    } else {
        super::pool_log::handed(p, &held.tree)
    };
    let mut rest = held.tasks.clone();
    rest.retain(|t| !handed.contains(t));
    let mut again = a.tasks.clone();
    again.retain(|t| handed.contains(t));
    if !again.is_empty() {
        return Err(refused(format!(
            "builder-done: refused - {} {} was handed in from {} already: hand in the rest, make builder-done T={} F={} MSG=...\n",
            a.feature,
            again.join(","),
            held.tree.display(),
            rest.join(","),
            a.feature
        )));
    }
    rest.retain(|t| !a.tasks.contains(t));
    Ok(rest)
}

// The done refs' read for [`found`]. A failed one is the hand-in's refusal, never read as no done commit.
pub(super) fn dones_or_refused(read: Result<Vec<Done>, String>) -> Result<Vec<Done>, Reply> {
    read.map_err(|why| refused(format!("builder-done: refused - {why}\n")))
}
