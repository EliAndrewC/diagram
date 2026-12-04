//! THE FEATURE REPORT A CLOSING TICK ASKS, WRITTEN BY THE LANE ITSELF (468 T148): a tick of a feature's last open boxes runs the
//! closing check, which refuses while the feature has no `report.md` ("tick: refused - this tick would close the feature, and: <spec>
//! has no report.md - `make feature-report F=<f> WRITE=1` writes it (FR-009)"). The lane's landing met it in its first pass, cut the
//! batch there and held the change for the session, which wrote the report by hand: 471 T26 on 2026-12-04 (lane-155), 474 T51 and 464
//! T178 the two days before, and the lane's tick of a hand-in main reached by another route met it on every poll of 2026-12-01 (465
//! T14). So where the tasks about to be ticked are the feature's last open boxes ([`last_boxes`]) and its spec directory holds no
//! `report.md`, the report is written first, as `make feature-report F= WRITE=1` writes it ([`write`]):
//! - `make land` ([`committed`], before its first pass, after the done commits are carried): written and committed on its own, the
//!   commit the session made by hand (`<spec>: its feature report, so <tasks>' tick can close the feature`), so the first pass, the
//!   gate and the push all read it;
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
    use l7r_gate_measure::measure::{events, feature_report};
    let args: Vec<String> = [feature, "--write", "--root", &tree.to_string_lossy()]
        .iter()
        .map(|a| (*a).to_owned())
        .collect();
    let env = l7r_gate_reviews::reviews::ledger_passes::Env::of_process();
    let r = feature_report::cli(&args, &env, Path::new(events::CLONES));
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

/// `make land`'s form of [`written`] for the spec directory `d` (its name `<feature>-<slug>`): the report written and committed on its
/// own in `tree`; the line to say - empty where none was owed.
#[must_use]
pub fn committed(tree: &Path, d: &Path, tasks: &[String], write: Writer) -> String {
    let name = d
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let feature = name.split('-').next().unwrap_or_default();
    let ticks = tasks.join(" ");
    match written(tree, feature, tasks, write) {
        Ok(false) => String::new(),
        Err(e) => format!("land: {name}'s feature report could not be written ({}) - the closing check says what it owes", e.trim()),
        Ok(true) => {
            let report = d.join("report.md");
            let message = format!("{name}: its feature report, so {ticks}' tick can close the feature (written by the landing, 468 T148)");
            match commit(tree, &report, &message) {
                Ok(()) => format!("land: {name}'s feature report written and committed - {ticks} close the feature"),
                Err(e) => {
                    let _ = std::fs::remove_file(&report);
                    format!("land: {name}'s feature report could not be committed ({e}) - removed; the closing check says what it owes")
                }
            }
        }
    }
}

/// `report` (and its parts, under the spec directory) added and committed in `tree` with `message`.
fn commit(tree: &Path, report: &Path, message: &str) -> Result<(), String> {
    let dir = report
        .parent()
        .unwrap_or(report)
        .to_string_lossy()
        .into_owned();
    for args in [vec!["add", "--", &dir], vec!["commit", "-q", "-m", message]] {
        let out = l7r_gate_core::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(tree)
                .args(&args),
        )
        .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
