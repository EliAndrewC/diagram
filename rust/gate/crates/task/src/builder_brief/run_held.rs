//! ONE TASK, ONE BUILDER, THE RUN LIST'S TOO (477 T484): the lane's runner briefs the run list's next task as an ORDINARY brief (no
//! `L7R_LANE_AGENT`, 477 T416), so its pool log line is marked no runner's and 468 T153's rule (`repair_of.rs`'s `one_builder`)
//! never sees it; a later hand brief of the same task was handed the tree the runner's brief held. On 2026-12-13 the runner's
//! builder of 477 T480 worked in b5 from 14:03Z and the session's hand brief at ~14:05Z printed `Tree (held for T480): b5`, so two
//! builders wrote two fixes into one tree. A hand brief is refused while the lane's log holds a run-list dispatch of one of its
//! tasks whose builder lives ([`l7r_shared::lane_wake::agent::lives`]: its pid under `/proc`, its marker in its environment) and
//! whose end no [`ENDED`] move logs; the dispatch's marker, pid, output file and tree named. A builder gone or ended holds nothing,
//! so the runner's own brief again (a restart, before its next dispatch line) passes. No escape: that builder's report, or its end
//! with none, wakes the session (the lane's `dispatch/run.rs`), and briefing beside it is the defect itself.

use std::path::Path;

use serde_json::Value;

/// The move the lane's runner logs for each run-list builder it started (the lane's `dispatch::run::DISPATCHED`, which names it).
pub const DISPATCHED: &str = "run-dispatch";
/// The move the lane's runner logs once a run-list builder ended, keyed by its output file (`dispatch::run::ENDED`).
pub const ENDED: &str = "run-ended";

/// The refusal of a hand brief of `tasks` of feature `key`, under the git common directory `common` and the `/proc` read `proc`,
/// where a run-list builder still working one of them is logged; none where none is.
pub(super) fn refusal(common: &Path, proc: &Path, key: &str, tasks: &[String]) -> Option<String> {
    let lines = l7r_shared::lane_log::lines_of(
        &l7r_shared::lane_wake::dir(common).join(l7r_shared::lane_wake::FILE),
    );
    let moved = |l: &Value, m: &str| l["event"] == "move" && l["move"] == m;
    let ended = |d: &Value| {
        lines
            .iter()
            .any(|e| moved(e, ENDED) && e["agent_log"] == d["agent_log"])
    };
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let d = lines.iter().rev().find(|d| {
        moved(d, DISPATCHED)
            && names(&text(&d["task"]), key, tasks)
            && !ended(d)
            && l7r_shared::lane_wake::agent::lives(
                proc,
                d["pid"].as_u64().unwrap_or(0),
                &text(&d["marker"]),
            )
    })?;
    Some(format!("builder-brief: refused - {} is the lane's runner's: its run-list builder {} (pid {}, output {}) works it in {} since {}, so a hand brief would start a second builder in its tree (477 T480, 2026-12-13). Its report, or its end with none, wakes the session\n", text(&d["task"]), text(&d["marker"]), d["pid"], text(&d["agent_log"]), text(&d["builder"]), text(&d["utc"])))
}

/// Whether the runner's name `name` of a piece of work (`477 T416`, `477 T01,T02`, `477 T455 (repair r492)`) names one of `tasks`
/// of feature `key`.
fn names(name: &str, key: &str, tasks: &[String]) -> bool {
    let mut words = name.split_whitespace();
    let (Some(feature), Some(ids)) = (words.next(), words.next()) else {
        return false;
    };
    feature == key && ids.split(',').any(|t| tasks.iter().any(|x| x == t))
}

#[cfg(test)]
mod tests {
    use super::names;

    #[test]
    fn a_runner_s_name_names_its_feature_s_tasks_alone() {
        let ts = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert!(names("477 T480", "477", &ts(&["T480"])));
        assert!(names("477 T01,T02", "477", &ts(&["T02", "T09"])));
        assert!(names("477 T455 (repair r492)", "477", &ts(&["T455"])));
        assert!(!names("477 T480", "468", &ts(&["T480"])));
        assert!(!names("477 T480", "477", &ts(&["T48"])));
        assert!(!names("477", "477", &ts(&["T480"])));
    }
}
