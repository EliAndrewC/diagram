// The feature report a closing tick asks for, written by the tools. A tick of a feature's last open boxes runs the closing check,
// which refuses while the feature has no `report.md`; that refusal would stop the hand-in until its builder wrote the report by
// hand. So where the tasks about to be ticked are the feature's last open boxes ([`last_boxes`]) and its spec directory holds no
// `report.md`, the report is written first, as `make feature-report F= WRITE=1` writes it ([`write`]):
// - by the hand-in whose tick closes the feature (`hand_in/own_tick.rs`), into the tree before its ticks, so that its one commit
//   holds the work, the ticks and the report together;
// - by `make builder-done ALREADY_BUILT=` before it ticks a feature's last boxes (`hand_in/already_built.rs`), whether or not a
//   report stands.
//
// A report that cannot be written is said, and refuses the hand-in, or for a moot repair the tick alone.

use std::path::Path;

use l7r_gate_task_add::task_withdraw::last_boxes;
use l7r_gate_task_tick::tick;

// What writes a feature's report into a tree: `(tree, feature)`, its refusal said ([`write`] in production, its `home` given; a test's stand-in).
pub type Writer<'a> = &'a dyn Fn(&Path, &str) -> Result<(), String>;

// `make feature-report F=<feature> WRITE=1` run in process over `tree`, its review passes priced from the transcripts under `home`.
//
// # Errors
// The report's refusal, as it said it.
pub fn write(tree: &Path, feature: &str, home: &str) -> Result<(), String> {
    use l7r_gate_measure_where::measure::feature_report;
    let args: Vec<String> = [feature, "--write", "--root", &tree.to_string_lossy()]
        .iter()
        .map(|a| (*a).to_owned())
        .collect();
    let env = l7r_gate_review_ledger::reviews::ledger_passes::Env::in_tree(tree, home);
    let r = feature_report::cli(&args, &env);
    (r.code == 0).then_some(()).ok_or(r.stderr)
}

// The report of `feature` written into `tree` by `write` where `tasks` are its last open boxes and its spec directory holds no
// `report.md`: true where it was written, false where none was owed.
//
// # Errors
// The writer's refusal.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.hand_in_writes_report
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
