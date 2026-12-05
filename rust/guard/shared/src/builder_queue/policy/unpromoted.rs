//! A TASK WHOSE LINE ITS TREE'S START LACKS (468 T186): at `start-base` `develop` a handout's tree starts at `develop`'s tip, but the
//! ranking reads a task's line where it is filed (`staging` at `hand-in-base` `staged`, 464 T154) - so on 2026-12-05 12:40Z `make
//! builder-next` offered 468 T184 and 463 T163, filed onto `staging` by `make file-staged`, and 13:2xZ 463 T164, written by 463
//! T033's hand-in 0adcdaa3ff, and the first two were briefed into trees at `develop` 830279cbed lacking their lines, then released
//! and briefed again by hand. Such work is passed over ([`held_back`]) with its wait named ([`wait`]) until the correctness tier
//! promotes `staging` onto `develop`, unless its tree starts at `staging`'s tip (468 T49, [`super::super::staging_start`]), which
//! holds its line. A lane repair is never held: its entry is the lane's own, briefed with where to read its line.
// GUARD_EDIT_OK: feature 468 T186 - a new operation: work whose line develop lacks, at start-base develop, passed over with its wait

use std::path::Path;

use super::super::facts::git_ok;
use super::super::staging_start::{staging_start, subject_tasks, task_line, DEVELOP, STAGING};
use super::passed::Passed;
use super::{Ground, Source, Work};

/// Each piece of `out` (not a lane repair) one of whose tasks' lines `develop` lacks, at `start-base` `develop` with `develop`
/// standing, dropped and said in `passed` with its wait - unless its tree starts at `staging`'s tip ([`staging_start`]).
pub(super) fn held_back(out: &mut Vec<Work>, g: &Ground, passed: &mut Vec<Passed>) {
    let common = super::super::common_of(g.clone);
    if !matches!(
        crate::tiers::start_base(&common),
        Ok(crate::tiers::Start::Develop)
    ) {
        return;
    }
    // no develop: the handout refuses on its own (`builder_tree/base.rs`), so nothing is held back here for it
    if git_ok(
        g.clone,
        &[
            "rev-parse",
            "-q",
            "--verify",
            &format!("{DEVELOP}^{{commit}}"),
        ],
    )
    .is_none()
    {
        return;
    }
    let mut keys: Vec<&str> = out
        .iter()
        .filter(|w| !matches!(w.source, Source::Repair(_)))
        .map(|w| w.key.as_str())
        .collect();
    keys.sort_unstable();
    keys.dedup();
    let mut develop = crate::speckit::tasks::TextsAt::new(g.clone, DEVELOP);
    develop.prefetch(&keys);
    let mut kept = Vec::with_capacity(out.len());
    for w in out.drain(..) {
        let lacking = if matches!(w.source, Source::Repair(_)) {
            None
        } else {
            let on = develop.get(&w.key);
            w.tasks.iter().find(|t| task_line(on, t).is_none()).cloned()
        };
        match lacking {
            Some(t) if staging_start(g.clone, &w.key, &w.tasks).is_none() => passed.push(Passed {
                name: w.name(),
                why: wait(g.clone, &w.key, &t),
            }),
            _ => kept.push(w),
        }
    }
    *out = kept;
}

/// The wait of task `task` of feature `key`, whose line `develop` lacks: on `staging`, filed or written by a hand-in (the commit of
/// `develop..staging` that added the line, by its subject's form), else not yet on `staging` either.
#[must_use]
pub fn wait(clone: &Path, key: &str, task: &str) -> String {
    const TAIL: &str = "it waits for the correctness tier to promote staging (468 T186)";
    let on_staging = crate::speckit::tasks::all_text_at(clone, STAGING, key);
    if task_line(&on_staging, task).is_none() {
        return "its line is not yet on develop, where its tree would start, nor on staging - it waits for its filing or hand-in to reach staging, then for the correctness tier to promote staging (468 T186)".to_owned();
    }
    let dir = super::dir_of(clone, key)
        .and_then(|d| d.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_default();
    let range = format!("{DEVELOP}..{STAGING}");
    let added = format!("^- \\[.\\] {task} ");
    let path = format!("specs/{dir}/tasks.md");
    let log = git_ok(
        clone,
        &[
            "log",
            "--format=%H%x09%s",
            "-G",
            &added,
            &range,
            "--",
            &path,
        ],
    )
    .unwrap_or_default();
    // the oldest commit of the range touching the line: the one that added it
    let by = log
        .lines()
        .last()
        .and_then(|l| l.split_once('\t'))
        .map(|(sha, subject)| {
            let short = sha.get(..10).unwrap_or(sha);
            match subject_tasks(subject).first() {
                Some((f, t)) => format!(" - written by {f} {t}'s hand-in {short}"),
                None => format!(" - filed by {short} ({subject})"),
            }
        });
    format!(
        "its line is on staging, not yet on develop, where its tree would start{}; {TAIL}",
        by.unwrap_or_default()
    )
}
