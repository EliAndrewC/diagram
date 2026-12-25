// A task id on two task lines, asked where a commit reaches `staging` or `develop`. It is spec-lint's check (`task id T<n> is taken`),
// read by the shared [`l7r_records::features::tasks::taken`] over each feature's tasks (tasks.md and its archive, as one) at two
// commits. Only what the later one adds is named: a duplicate already standing at the earlier is not this commit's.
//
// It is asked where a branch moves because git's text merge lets a second line through as a clean change: a commit applied a second
// time, after its revert kept `specs/`, adds its task line again below the first copy. Unasked, the duplicate would be met by the
// landing gate, with a whole batch behind it. Asked by `make file-staged` before it moves `staging`, by a filing laid onto
// `develop` alone, and by the correctness tier before it moves `develop`.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_records::features::tasks::{all_text_at, id_key, line_id, taken};

use super::branches::short;
use super::unfinished::git;

// Each feature directory under `specs/` whose tasks (`tasks.md` and its parts in `tasks/`, `tasks-done.md`, `archive/`)
// `from`..`to` changes.
pub fn features(tree: &Path, from: &str, to: &str) -> Result<BTreeSet<String>, String> {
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
        // the feature the path is in, in either layout of `specs/`
        .filter_map(|p| {
            let (dir, rest) = l7r_gate_core::spec_dir::feature_of(p)?;
            let tasks =
                rest == "tasks.md" || rest == "tasks-done.md" || rest.starts_with("archive/")
                // a rolled-over tasks.md's part
                || rest.starts_with("tasks/");
            tasks.then(|| dir.to_owned())
        })
        .collect())
}

// The number of the feature whose directory is named `dir`, as a message says it: `498` of `498-x`.
#[must_use]
pub fn number(dir: &str) -> &str {
    dir.split_once('-').map_or(dir, |(n, _)| n)
}

// Each task id `to` holds on two task lines of a feature where `from` held it on fewer, said with its fix; none where `to` adds no
// such id.
//
// # Errors
//
// A diff git cannot make (a commit missing).
// PROCESS: SPEC_WORKING_FILES_WHOLE.new_double_id_stops_a_move
pub fn introduced(tree: &Path, from: &str, to: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for dir in features(tree, from, to)? {
        // keyed by id_key: of two forms of one id standing at `from` (T076 and T76), `taken` names whichever comes second, which a move of
        // its lines can change
        let before: BTreeSet<String> = taken(&all_text_at(tree, from, &dir))
            .iter()
            .map(|id| id_key(id))
            .collect();
        for id in taken(&all_text_at(tree, to, &dir)) {
            if !before.contains(&id_key(&id)) {
                out.push(format!(
                    "feature {}: task id {id} is on two task lines at {} (tasks.md and its archive read as one) where {} had it on one - keep one line with its indented lines and remove the other (a different task takes the next free id by make task-add)",
                    number(&dir),
                    short(to),
                    short(from)
                ));
            }
        }
    }
    Ok(out)
}

// The ids on a task line of `text`, keyed by [`id_key`].
fn ids(text: &str) -> BTreeSet<String> {
    text.lines().filter_map(line_id).map(id_key).collect()
}

// Each task id `develop` (at `from`) and `held` both hold on a task line that `to`, a commit laid on `from`, holds on none. A filing
// that takes a duplicate block out of `staging` would, laid onto `develop`, take away the one copy there. Asked of the features
// `from`..`to` changes; empty where it takes no such line.
//
// # Errors
//
// A diff git cannot make (a commit missing).
pub fn lost(tree: &Path, from: &str, held: &str, to: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for dir in features(tree, from, to)? {
        let kept = ids(&all_text_at(tree, held, &dir));
        let after = ids(&all_text_at(tree, to, &dir));
        for id in ids(&all_text_at(tree, from, &dir)) {
            if kept.contains(&id) && !after.contains(&id) {
                out.push(format!("{} {id}", number(&dir)));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
