// The report a hand tick writes. Where the task ticked is its feature's last, the report is written before the tick, whose closing check asks
// for it (`karo_gate_task_add::closing_report`), and taken away again where the tick is refused.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.hand_in_writes_report

use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_task_add::closing_report;
use karo_gate_task_add::task_add::lookups::Letting;
use karo_gate_task_tick::tick::{self, leaving::Lookups};
use karo_records::features::task_view::open_tasks;
use karo_records::features::tasks::{id_key, line_id};

use super::said;

// Whether `task`'s box is open in the feature at `dir`.
fn open(dir: &Path, task: &str) -> bool {
    open_tasks(dir)
        .lines()
        .filter(|l| l.starts_with("- [ ] "))
        .any(|l| line_id(l).is_some_and(|id| id_key(id) == id_key(task)))
}

// `ticks` run, the tick of `task` of `feature` in `root`, with the feature's report written first where it closes the feature: its other open
// tasks, if any, are the lookups `letting` lets go with it.
//
// # Errors
// Whether the lookups go could not be asked, or a report not wanted could not be taken away.
pub(super) fn beside(
    root: &Path,
    (feature, task): (&str, &str),
    letting: &Letting,
    ticks: &dyn Fn() -> Reply,
) -> Result<Reply, String> {
    let Some(dir) = tick::spec_dir(root, feature).filter(|d| open(d, task)) else {
        return Ok(ticks());
    };
    let mut last = vec![task.to_owned()];
    last.extend(letting.leaving(&dir, task)?.going);
    let parts = dir.join("report");
    let had_parts = parts.is_dir();
    let home = (letting.env)("HOME").unwrap_or_default();
    let write = |t: &Path, f: &str| closing_report::write(t, f, &home);
    let wrote = match closing_report::written(root, feature, &last, &write) {
        Ok(wrote) => wrote,
        Err(why) => {
            return Ok(said(
                String::new(),
                format!("tick: refused - nothing ticked: {task} is {feature}'s last open task, and its report could not be written - make feature-report F={feature} WRITE=1 says why:\n{}\n", why.trim_end()),
                2,
            ))
        }
    };
    let done = ticks();
    if wrote && done.code != 0 && open(&dir, task) {
        let gone = std::fs::remove_file(dir.join("report.md"));
        gone.map_err(|e| format!("{}: {e}", dir.join("report.md").display()))?;
        if !had_parts && parts.is_dir() {
            std::fs::remove_dir_all(&parts).map_err(|e| format!("{}: {e}", parts.display()))?;
        }
    }
    Ok(done)
}
