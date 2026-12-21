// A COMMIT FILED BY CONTENT (499 T82): `staging` holds a commit's change where, for each path it changes, `staging`'s file is the
// commit's own (one blob), or every line the commit added stands in `staging`'s file and every line it took out (and did not put
// back elsewhere in its own text) stands there no more; a path it removed, `staging` has none of. A mode change alone is held. WHY:
// git's patch id reads a hunk's context lines, and `make file-staged` replays the coordinator's commits onto a `staging` that took
// other boxes beside them, so the copy's context differs: on 2026-12-21 from ~04:50Z to ~05:05Z the Stop named 8c1e60ee5c,
// 54113f13c3 and f3f4996f0c three times while `staging` held each as another commit (54113f13c3's T80 box as 541de74e12, its patch id
// 98bc3602 for de22db93).
// GUARD_EDIT_OK: feature 499 T82 - adding an operation, a commit counted filed by the content staging holds

use std::path::Path;

use l7r_check_rounds::checks::git_stdout;

const STAGING: &str = "refs/heads/staging";

// The lines `sha` added and took out of `path`, read from its zero-context diff (`git show -U0`), each hunk's lines alone.
fn changed(tree: &Path, sha: &str, path: &str) -> (Vec<String>, Vec<String>) {
    let shown = git_stdout(
        tree,
        &["show", "--format=", "-U0", "--no-renames", sha, "--", path],
    );
    let (mut added, mut taken) = (Vec::new(), Vec::new());
    let mut in_hunk = false;
    for line in shown.lines() {
        if line.starts_with("diff --git ") {
            in_hunk = false;
        } else if line.starts_with("@@") {
            in_hunk = true;
        } else if in_hunk {
            if let Some(l) = line.strip_prefix('+') {
                added.push(l.to_owned());
            } else if let Some(l) = line.strip_prefix('-') {
                taken.push(l.to_owned());
            }
        }
    }
    (added, taken)
}

// The blob at `rev:path`, "" where it has none.
fn blob(tree: &Path, rev: &str, path: &str) -> String {
    git_stdout(
        tree,
        &["rev-parse", "-q", "--verify", &format!("{rev}:{path}")],
    )
}

// Whether `staging` holds `path`'s change by `sha` (the module's doc).
fn path_held(tree: &Path, sha: &str, path: &str) -> bool {
    let (mine, theirs) = (blob(tree, sha, path), blob(tree, STAGING, path));
    if mine == theirs {
        return true;
    }
    if mine.is_empty() || theirs.is_empty() {
        return false;
    }
    let (added, taken) = changed(tree, sha, path);
    let text = git_stdout(tree, &["cat-file", "-p", &theirs]);
    let at_staging: Vec<&str> = text.lines().collect();
    let own = git_stdout(tree, &["cat-file", "-p", &mine]);
    let own: Vec<&str> = own.lines().collect();
    added.iter().all(|l| at_staging.contains(&l.as_str()))
        && taken
            .iter()
            .all(|l| own.contains(&l.as_str()) || !at_staging.contains(&l.as_str()))
}

// Whether `staging` holds every change of the commit `sha` of `tree` (the module's doc).
pub(super) fn held(tree: &Path, sha: &str) -> bool {
    let paths = git_stdout(
        tree,
        &[
            "diff-tree",
            "--no-commit-id",
            "--no-renames",
            "--name-only",
            "-r",
            "--root",
            sha,
        ],
    );
    paths
        .lines()
        .filter(|p| !p.is_empty())
        .all(|p| path_held(tree, sha, p))
}
