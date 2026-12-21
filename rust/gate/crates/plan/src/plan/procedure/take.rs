// `make procedure-take F=<feature> T=<task>` (`l7r-gate plan procedure-take <feature> <task>`, 485 T76): THE CLOSE-OUT'S TREE
// TAKES THE TASK IT CLOSES. The close-out (`.claude/workflows/close-out.js`, 485 T56, T133) runs in the coordinator's tree, which
// `make file-staged` never moves (477 T355) and which takes only `develop`'s tip by its sync; a hand-in lands on `staging`. So where the
// tree lacks a commit carrying the task that `staging` holds, `staging`'s tip is taken in by `scripts/take-tip.sh` (461 T30: a
// fast-forward, or a merge built without touching the tree's files, its uncommitted edits kept or the take refused naming each
// conflict, nothing moved). A commit carrying the task that `staging` does not hold (a parked handout's, a hand-in the lane has not
// laid there) is never taken: it is named, one line each, and the close-out reads it from its ref as `make procedure-close` does.
//
// WHY: on the cycle's first run (485 T57, citation trial 5, 2026-12-15 ~17:40Z) the coordinator's tree lacked T57's commit 020dc6bdcd
// (on `staging` and `task/485-T57` alone), so `make claims-bundle IDENT=` found 9 claims in place of 54 and the quiz wrote its
// `refs.json` from the stale tree; the cycle stopped at step 4 and the session merged `staging` in by hand.
//
// Exit 0 the tree holds every commit `staging` holds of the task (taken now or already); 1 no commit carries the task, or the take
// refused (its words); 2 a usage or a read that failed. An exit-0 line never says `nothing taken` or `not taken` (500 T20): the
// close-out's runner read the old `already holds ... - nothing taken` as a refusal and stopped 500 T04's close-out (trial 13,
// 2026-12-21T06:15Z) on a take that had succeeded; the script also tells it to judge by the exit code alone.
//
// A BUILDER'S POOL TREE IS REFUSED FIRST (500 T21), held or free, before anything is read or taken: the close-out's record step
// ticks the task by `make tick`, and its last files by `make file-staged`, both refused in a pool tree (the tick's `pool_tree`,
// 486 T03; the filing's linked-tree ground), so a close-out run there stopped at step 5 with `make procedure-close`'s row written and
// nothing ticked or filed - 500 T04's, trial 13, in light2, 2026-12-21T06:25Z. It names the paperwork tree, which files as the
// coordinator's does. A close-out resumed into the task's held tree (`held`) runs no take, so this never refuses it.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use l7r_base::builder_pool;

use super::close::scope;

// The branch a hand-in lands on (the knob `hand-in-base`'s `staged`).
const STAGING: &str = "refs/heads/staging";

// `git -C root <args>`: whether it succeeded, and its output.
fn git(root: &Path, args: &[&str]) -> (bool, String) {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_or((false, String::new()), |o| {
            (
                o.status.success(),
                String::from_utf8_lossy(&o.stdout).trim().to_owned(),
            )
        })
}

// Whether `commit` is an ancestor of `of` (or it) under `root`.
fn holds(root: &Path, of: &str, commit: &str) -> bool {
    git(root, &["merge-base", "--is-ancestor", commit, of]).0
}

// `scripts/take-tip.sh <tip>` run in `root`: its words, or its refusal's.
fn take_tip(root: &Path, tip: &str) -> Result<String, String> {
    let script = root.join("scripts/take-tip.sh");
    let out = Command::new(&script)
        .arg(tip)
        .current_dir(root)
        .output()
        .map_err(|e| format!("{} did not run: {e}", script.display()))?;
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .trim()
    .to_owned();
    if out.status.success() {
        Ok(said)
    } else {
        Err(said)
    }
}

// The refusal of a close-out in a builder's pool tree (`root` one of the registry's trees, held or free), none elsewhere.
fn pool_tree(root: &Path, name: &str) -> Option<String> {
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    let here = real(root)?;
    let common = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .1;
    builder_pool::read(Path::new(&common))
        .iter()
        .any(|t| real(&t.tree).as_ref() == Some(&here))
        .then(|| format!(
            "procedure-take: refused - nothing taken or recorded: {} is a builder's pool tree, where the close-out's make tick and make file-staged are refused (500 T21) - run {name}'s close-out in its own tree: make paperwork-tree FOR=close-out-{name}, its path as the workflow's tree\n",
            root.display()
        ))
}

// `l7r-gate plan procedure-take <feature> <task>`: (code, what to print).
pub(in super::super) fn run(root: &Path, words: &[String]) -> (i32, String) {
    let [feature, task] = words else {
        return (
            2,
            "usage: l7r-gate plan procedure-take <feature> <task>\n".to_owned(),
        );
    };
    let number = super::super::task::resolve(feature, root)
        .and_then(|d| d.file_name().map(|n| n.to_string_lossy().into_owned()))
        .and_then(|n| n.split('-').next().map(str::to_owned))
        .unwrap_or_else(|| feature.clone());
    let name = format!("{number}-{task}");
    if let Some(why) = pool_tree(root, &name) {
        return (1, why);
    }
    let commits = match scope::commits_of(root, &number, task) {
        Ok(c) => c,
        Err(e) => return (2, format!("procedure-take: {e}\n")),
    };
    if commits.is_empty() {
        return (1, format!("procedure-take: refused - no commit carries {name} (a hand-in ref refs/l7r/done/{name} or task/ branch, or a commit whose subject opens `{number} {task}`) - run the close-out after make builder-done\n"));
    }
    let staged = git(root, &["rev-parse", "--verify", "-q", STAGING]).1;
    let (on_staging, off): (Vec<&String>, Vec<&String>) = commits
        .iter()
        .partition(|c| !staged.is_empty() && holds(root, &staged, c));
    let lacked = on_staging
        .iter()
        .filter(|c| !holds(root, "HEAD", c))
        .count();
    let mut said = if lacked == 0 {
        format!(
            "procedure-take: taken already - the tree holds {name}'s {} commit(s) on staging\n",
            on_staging.len()
        )
    } else {
        match take_tip(root, &staged) {
            Ok(words) => format!(
                "procedure-take: staging's tip {} taken into the tree, {lacked} commit(s) of {name} with it ({words})\n",
                &staged[..staged.len().min(10)]
            ),
            Err(words) => {
                return (1, format!("procedure-take: refused - staging's tip {} was not taken, the tree lacking {lacked} commit(s) of {name}: {words}\n", &staged[..staged.len().min(10)]));
            }
        }
    };
    for c in off.iter().filter(|c| !holds(root, "HEAD", c)) {
        let _ = writeln!(
            said,
            "procedure-take: {} carries {name} off staging - left on its ref, which make procedure-close reads",
            &c[..c.len().min(10)]
        );
    }
    (0, said)
}

#[cfg(test)]
mod tests;
