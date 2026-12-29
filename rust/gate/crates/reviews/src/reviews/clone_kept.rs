// A tool's own commit on a tree's detached HEAD, kept by ref until `staging` holds it. `make arbiter-ruled`, `make tick`, `make
// task-add`, `make tier-review DO=fixed` and `make ledger-owed COMMIT=` each commit on the coordinator's tree, and its filing then
// brings the commit onto `staging`. Where that filing is refused, or comes later, the commit stands on no branch, and a hand `git
// checkout --detach refs/heads/staging` in the tree would leave it on nothing. On 2026-12-24 two rulings went that way (526 T37).
//
// So the tool that commits keeps the commit here at once. Every filing from the coordinator's tree or a paperwork tree files what is
// still kept, each commit alone, and drops the ref of what `staging` holds (`land_filing`'s `file_staged/kept_commits.rs`). A ref that
// stands is therefore a commit not filed.

use std::path::Path;
use std::process::Command;

// Where the kept commits stand, each under its full id. Shared by every tree, so a commit outlives the tree it was made in.
pub const PREFIX: &str = "refs/karo/unfiled/";

// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.left_commit_kept
// Where the git hook `scripts/git-hooks/post-checkout` keeps a commit that a checkout took the coordinator's tree or a paperwork tree
// off while `staging` lacked it. A hand may have left it on purpose, so a filing names it and does not file it.
pub const LEFT: &str = "refs/karo/left/";

// `git -C tree args`: its trimmed stdout where it succeeded.
fn git(tree: &Path, args: &[&str]) -> Option<String> {
    let ran = karo_os::spawn::output(Command::new("git").arg("-C").arg(tree).args(args)).ok()?;
    let out = String::from_utf8_lossy(&ran.stdout).trim().to_owned();
    ran.status.success().then_some(out)
}

// The full id of the commit `rev` names in `tree`.
fn full(tree: &Path, rev: &str) -> Option<String> {
    git(
        tree,
        &["rev-parse", "-q", "--verify", &format!("{rev}^{{commit}}")],
    )
}

// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.tool_commit_kept
// The commit `rev` of `tree` kept: its ref, or none where the repository has no `staging` to file it onto or git could not write it.
pub fn keep(tree: &Path, rev: &str) -> Option<String> {
    full(tree, "refs/heads/staging")?;
    let sha = full(tree, rev)?;
    let name = format!("{PREFIX}{sha}");
    git(tree, &["update-ref", &name, &sha]).map(|_| name)
}

// Whether the ref `name` stands, its commit not yet filed.
#[must_use]
pub fn stands(tree: &Path, name: &str) -> bool {
    full(tree, name).is_some()
}

// The ids of the tools' commits kept, oldest first.
#[must_use]
pub fn every(tree: &Path) -> Vec<String> {
    under(tree, PREFIX)
}

// The ids of the commits kept under `prefix`, [`PREFIX`] or [`LEFT`], oldest first.
#[must_use]
pub fn under(tree: &Path, prefix: &str) -> Vec<String> {
    let out = git(tree, &["for-each-ref", "--format=%(objectname)", prefix]).unwrap_or_default();
    let mut all: Vec<String> = out.lines().map(str::to_owned).collect();
    // each row is laid on the text the one before it left
    all.sort_by_cached_key(|sha| {
        let at = git(tree, &["log", "-1", "--format=%ct", sha]);
        at.and_then(|t| t.parse::<u64>().ok())
    });
    all
}

// The tool's commit `sha` kept no longer.
pub fn let_go(tree: &Path, sha: &str) {
    drop_ref(tree, PREFIX, sha);
}

// The commit `sha` kept under `prefix` no longer.
pub fn drop_ref(tree: &Path, prefix: &str, sha: &str) {
    let _ = git(tree, &["update-ref", "-d", &format!("{prefix}{sha}")]);
}

#[cfg(test)]
mod tests;
