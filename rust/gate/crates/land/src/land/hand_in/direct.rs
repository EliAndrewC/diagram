//! A [blocking] TOOLING HAND-IN LANDS ON MAIN AT ONCE (feature 468 T46; the GM 2026-12-02, port-talk's forty-seventh entry: "Why did
//! you not fix it directly through the bypass overide the frist time you realized what was happening?"): a hand-in that moved
//! `staging` ([`super::staged::onto`]), one of whose tasks is tagged `[blocking]` (`l7r_shared::builder_queue::policy::blocking`, as
//! the tasks stand in its commit) and whose files are ALL under `tests/` or `scripts/`, is landed on main by land-tooling's route at
//! its hand-in - `scripts/land-tooling.sh <files>` run in the coordinator's tree with `LAND_TOOLING_COMMIT=<the commit>`, so the
//! commit's own change lands on the latest main, every check that route runs (the guard suites in its worktree, the owed ledger rows,
//! the push's own) asked as for any tooling landing - not through the correctness tier.
//!
//! WHY: 469 T11's one test file (2026-12-01) fixed the hang that held the tier, and waited 2.5 h in the queue behind that same
//! tier; 468 T44's blocking-first order (`lane/src/snapshot/first.rs`) still runs the tier first. A BOOTSTRAP DEADLOCK - a fix whose
//! only way to land runs through the gate it repairs - closed by tooling, not by the session remembering the bypass.
//!
//! The commit STAYS on `staging` either way: landed, the tier meets main's copy of the same change when it takes main; refused (a
//! check red, a patch main cannot take, the push refused), the hand-in still ends handed in, the reply naming why it stays in the
//! queue. A decision, the narrow reading of the task line: only `tests/` and `scripts/` (not land-tooling's wider list - the Makefile
//! asks its page of the clone, the ledger and agent files describe work), so a hand-in that also filed a task (`specs/`) goes
//! through the tier.

use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_gate_task::builder_done::Found;
use l7r_shared::builder_queue::policy;

use super::must;

/// The route's script, in the coordinator's tree.
pub(super) const ROUTE: &str = "scripts/land-tooling.sh";

/// The variable that names the one commit the route lands (`scripts/land-tooling.sh`).
pub(super) const COMMIT: &str = "LAND_TOOLING_COMMIT";

/// Whether every path is tooling this route lands: under `tests/` or `scripts/`, and at least one.
fn tooling(paths: &[String]) -> bool {
    !paths.is_empty()
        && paths
            .iter()
            .all(|p| p.starts_with("tests/") || p.starts_with("scripts/"))
}

/// The title of task `id` in a feature's tasks text: what follows `- [ ] <id> ` on its line, "" where none is.
fn title<'a>(text: &'a str, id: &str) -> &'a str {
    text.lines()
        .find(|l| l7r_shared::speckit::tasks::line_id(l) == Some(id))
        .and_then(|l| l.get(6..))
        .and_then(|rest| rest.split_once(' '))
        .map_or("", |(_, after)| after)
}

/// Whether any task of the hand-in is tagged `[blocking]`, its title as `sha` holds it.
fn blocking(tree: &Path, sha: &str, f: &Found) -> bool {
    let text = l7r_shared::speckit::tasks::all_text_at(tree, sha, f.feature());
    f.tasks().iter().any(|t| policy::blocking(title(&text, t)))
}

/// What the route said: `Ok` its last line where it landed, `Err` why it did not.
pub(super) type Said = Result<String, String>;

/// The route run: the coordinator's tree, the files, the commit.
pub(super) type Route<'a> = &'a dyn Fn(&Path, &[String], &str) -> Said;

/// The production route: `bash <coordinator>/scripts/land-tooling.sh <files>` in the coordinator's tree, `LAND_TOOLING_COMMIT` the
/// commit; its last line where it exits 0, else its last six lines.
pub(super) fn route(coordinator: &Path, files: &[String], sha: &str) -> Said {
    let run = l7r_gate_core::spawn::output(
        Command::new("bash")
            .arg(coordinator.join(ROUTE))
            .args(files)
            .current_dir(coordinator)
            .env(COMMIT, sha),
    )
    .map_err(|e| {
        format!(
            "{ROUTE} could not be started in {}: {e}",
            coordinator.display()
        )
    })?;
    let mut said = String::from_utf8_lossy(&run.stdout).into_owned();
    said.push_str(&String::from_utf8_lossy(&run.stderr));
    let lines: Vec<&str> = said.lines().filter(|l| !l.trim().is_empty()).collect();
    if run.status.success() {
        return Ok(lines.last().copied().unwrap_or_default().to_owned());
    }
    let from = lines.len().saturating_sub(6);
    Err(lines[from..].join("\n    "))
}

// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in
/// The hand-in's commit `sha`, `staging` moved to it, landed on main by the route where it is [blocking] tooling: the line the
/// reply adds, `None` where the route is not asked. The paths its own tick alone wrote (`tick_only`: the box, its note and archive
/// move, 486 T05) are not the work's: left out of what is judged tooling and of what the route lands, the tick reaching main with
/// the commit itself.
pub(super) fn landed(
    f: &Found,
    tree: &Path,
    (sha, tick_only): (&str, &[String]),
    run: Route,
) -> Result<Option<String>, String> {
    let files: Vec<String> = super::lines(&must(
        tree,
        &["diff", "--name-only", &format!("{sha}^"), sha],
    )?)
    .into_iter()
    .filter(|p| !tick_only.contains(p))
    .collect();
    if !tooling(&files) || !blocking(tree, sha, f) {
        return Ok(None);
    }
    let coordinator: PathBuf = l7r_shared::layout::Layout::from_common(f.common()).coordinator();
    let short = sha.get(..10).unwrap_or(sha);
    Ok(Some(match run(&coordinator, &files, sha) {
        Ok(last) => format!("hand-in: [blocking] and tooling only - landed on main at once by land-tooling's route ({short}; {last})\n"),
        Err(why) => format!("hand-in: [blocking] and tooling only, but land-tooling's route did not land it - it stays in the queue for the correctness tier. Why:\n    {why}\n  to land it by hand once mended: cd {} && {COMMIT}={short} {ROUTE} {}\n", coordinator.display(), files.join(" ")),
    }))
}

/// [`landed`] by the production route - or, in a test, by the route its seam holds.
pub(super) fn at_hand_in(
    f: &Found,
    tree: &Path,
    sha: &str,
    tick_only: &[String],
) -> Result<Option<String>, String> {
    #[cfg(test)]
    if let Some(seam) = SEAM.with(|s| s.borrow().clone()) {
        return landed(f, tree, (sha, tick_only), &*seam);
    }
    landed(f, tree, (sha, tick_only), &route)
}

/// A route a hand-in runs: the tree, the script's arguments and the sha, to what the route said.
#[cfg(test)]
pub(super) type Seamed = std::rc::Rc<dyn Fn(&Path, &[String], &str) -> Said>;

// The test seam: the route a hand-in runs, in place of the script.
#[cfg(test)]
thread_local! {
    pub(super) static SEAM: std::cell::RefCell<Option<Seamed>> = const { std::cell::RefCell::new(None) };
}
