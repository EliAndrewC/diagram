//! THE FEATURE REPORT A CLOSING TICK ASKS, WRITTEN BY THE TOOLS (468 T148, 486 T15): a tick of a feature's last open boxes runs the
//! closing check, which refuses while the feature has no `report.md` ("tick: refused - this tick would close the feature, and: <spec>
//! has no report.md - `make feature-report F=<f> WRITE=1` writes it (FR-009)"). The lane's landing met it in its first pass, cut the
//! batch there and held the change for the session, which wrote the report by hand: 471 T26 on 2026-12-04 (lane-155), 474 T51 and 464
//! T178 the two days before, and the lane's tick of a hand-in main reached by another route met it on every poll of 2026-12-01 (465
//! T14). So where the tasks about to be ticked are the feature's last open boxes ([`last_boxes`]) and its spec directory holds no
//! `report.md`, the report is written first, as `make feature-report F= WRITE=1` writes it ([`write`]):
//! - the hand-in whose tick closes the feature (486 T15, plan D2; `hand_in/own_tick.rs`): written into the tree before its ticks,
//!   so its one commit holds the work, the ticks and the report together. `make land`'s own writer (`committed`, which wrote and
//!   committed it on its own before the first pass) went with it: a landing ticks nothing (486 T07);
//! - the lane's tick commit (`direct::tick_held`'s, [`written`]): written into the tree, which that commit's add of the spec directory
//!   takes with the ticks.
//!
//! `make builder-done ALREADY_BUILT=` writes it too before ticking a feature's last boxes (468 T143, `hand_in/already_built.rs`).
//! A report that cannot be written is said, and nothing else is done: the closing check then refuses as before, naming the command.

use std::path::Path;

use l7r_gate_task::task_withdraw::last_boxes;
use l7r_gate_task::tick;

/// What writes a feature's report into a tree: `(tree, feature)`, its refusal said ([`write`] in production, a test's stand-in).
pub type Writer<'a> = &'a dyn Fn(&Path, &str) -> Result<(), String>;

/// `make feature-report F=<feature> WRITE=1` run in process over `tree` (the tick that closes a feature asks its report.md).
///
/// # Errors
/// The report's refusal, as it said it.
pub fn write(tree: &Path, feature: &str) -> Result<(), String> {
    use l7r_gate_measure::measure::feature_report;
    let args: Vec<String> = [feature, "--write", "--root", &tree.to_string_lossy()]
        .iter()
        .map(|a| (*a).to_owned())
        .collect();
    let env = l7r_gate_reviews::reviews::ledger_passes::Env::of_process();
    let r = feature_report::cli(&args, &env);
    (r.code == 0).then_some(()).ok_or(r.stderr)
}

/// The report of `feature` written into `tree` by `write` where `tasks` are its last open boxes and its spec directory holds no
/// `report.md`: true where it was written, false where none was owed.
///
/// # Errors
/// The writer's refusal.
pub fn written(
    tree: &Path,
    feature: &str,
    tasks: &[String],
    write: Writer,
) -> Result<bool, String> {
    let owed = !tasks.is_empty()
        && last_boxes(tree, feature, tasks)
        && tick::spec_dir(&tick::repo_root(tree), feature)
            .is_some_and(|d| !d.join("report.md").is_file());
    if owed {
        write(tree, feature)?;
    }
    Ok(owed)
}

#[cfg(test)]
mod tests;
