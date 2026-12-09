//! A TASK ID ON TWO TASK LINES, ASKED WHERE A COMMIT REACHES `staging` OR `develop` (464 T131): spec-lint's check 7 (`task id T<n> is
//! taken`), read by the shared [`l7r_shared::speckit::tasks::taken`] over each feature's tasks (tasks.md and its archive, as one)
//! at two commits, and only what the later one ADDS named - a duplicate already standing at the earlier is not this commit's.
//!
//! WHY: on 2026-11-30 464 T126's line stood twice in `develop`'s snapshot 8ec3d29d88 and nothing between the hand-in and main asked
//! the lint - at `hand-in-base` `staged` a hand-in asks no first pass (462 T592), and the correctness tier's checks are `rust-test`
//! and `hooks-test` - so the landing gate's push-checks met it and lane-38 ended in an integrate repair (r71) whose revert could not
//! be made. The second line came from 393e7566a1, repair r70's hand-in of T124 again: `bc9b5655b5`, ejected from `staging` by a
//! revert that keeps `specs/` (`eject_revert`), was applied once more whole onto a base that still held the T126 line it had filed;
//! git's text merge took the line, added again after T128, as a clean change. No merge of `tasks.md` was involved, so 461 T240's
//! merge driver (sync-with-main's pulls only) does not cover it. Asked here: `make file-staged`, before it moves `staging`, and the
//! correctness tier, before it moves `develop`.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_shared::speckit::tasks::{all_text_at, id_key, line_id, taken};

use super::branches::short;
use super::unfinished::git;

/// Each feature directory under `specs/` whose tasks (`tasks.md`, `tasks-done.md`, `archive/`) `from`..`to` changes.
fn features(tree: &Path, from: &str, to: &str) -> Result<BTreeSet<String>, String> {
    let (rc, out) = git(tree, &["diff", "--name-only", from, to, "--", "specs/"])?;
    if rc != 0 {
        return Err(format!(
            "git diff {} {} failed: {}",
            short(from),
            short(to),
            out.trim()
        ));
    }
    Ok(out
        .lines()
        .filter_map(|p| {
            let mut parts = p.splitn(3, '/');
            let (_, dir, rest) = (parts.next()?, parts.next()?, parts.next()?);
            let tasks =
                rest == "tasks.md" || rest == "tasks-done.md" || rest.starts_with("archive/")
                // a rolled-over tasks.md's part (477 T330)
                || rest.starts_with("tasks/");
            tasks.then(|| dir.to_owned())
        })
        .collect())
}

/// Each task id `to` holds on two task lines of a feature where `from` held it on fewer, said with its fix; none where `to` adds no
/// such id.
///
/// # Errors
///
/// A diff git cannot make (a commit missing).
pub fn introduced(tree: &Path, from: &str, to: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for dir in features(tree, from, to)? {
        // keyed by id_key (474 T23): a pair of two widths standing at `from` is named by whichever form comes second, which a move
        // of its lines can change
        let before: BTreeSet<String> = taken(&all_text_at(tree, from, &dir))
            .iter()
            .map(|id| id_key(id))
            .collect();
        for id in taken(&all_text_at(tree, to, &dir)) {
            if !before.contains(&id_key(&id)) {
                out.push(format!(
                    "specs/{dir}: task id {id} is on two task lines at {} (tasks.md and its archive read as one) where {} had it on one - keep one line with its indented lines and remove the other (a different task takes the next free id by make task-add)",
                    short(to),
                    short(from)
                ));
            }
        }
    }
    Ok(out)
}

/// The ids on a task line of `text`, keyed by [`id_key`].
fn ids(text: &str) -> BTreeSet<String> {
    text.lines().filter_map(line_id).map(id_key).collect()
}

/// Each task id `develop` (at `from`) and `held` both hold on a task line that `to`, a commit laid on `from`, holds on none (477 T226):
/// a filing that took a duplicate block out of `staging` was laid onto `develop` as the removal of its one copy, 477 T220 gone from
/// both at f0410bcaf7. Asked of the features `from`..`to` changes; none where it takes no such line.
///
/// # Errors
///
/// A diff git cannot make (a commit missing).
pub fn lost(tree: &Path, from: &str, held: &str, to: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for dir in features(tree, from, to)? {
        let kept = ids(&all_text_at(tree, held, &dir));
        let after = ids(&all_text_at(tree, to, &dir));
        for id in ids(&all_text_at(tree, from, &dir)) {
            if kept.contains(&id) && !after.contains(&id) {
                out.push(format!("specs/{dir} {id}"));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
