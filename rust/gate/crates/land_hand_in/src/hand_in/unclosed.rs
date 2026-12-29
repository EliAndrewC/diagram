// A feature whose last task a hand-in ticked and which could not close: its report, a carried measurement or a fix of the round arbiter's
// is owed, and no task of its own is left to say so. The hand-in writes one `owed` line to the lane's log, which `make lane-wait` and the
// prompt hook show the session, naming the feature and what it owes. Said in the tick's own output alone, it reached only the builder.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.unclosed_said

use std::path::Path;

use karo_gate_task_tick::tick;
use serde_json::json;

use super::super::closing_report::unclosed;

// A feature left open with no task: its directory's name, and what its close owes.
pub(super) type Unclosed = (String, Vec<String>);

// Each feature of `done`, the tasks just ticked in `tree`, that stands open with no task left, read before the tree is released. A close
// check that cannot be read is what the feature owes.
pub(super) fn found(tree: &Path, done: &[(String, String)]) -> Vec<Unclosed> {
    let root = tick::repo_root(tree);
    let mut features: Vec<&str> = done.iter().map(|(f, _)| f.as_str()).collect();
    features.dedup();
    features
        .into_iter()
        .filter_map(|f| tick::spec_dir(&root, f))
        .filter_map(|dir| {
            let owes = unclosed(&root, &dir)
                .unwrap_or_else(|why| vec![format!("its close check could not be read: {why}")]);
            (!owes.is_empty()).then(|| (karo_gate_core::spec_dir::name(&dir), owes))
        })
        .collect()
}

// The hand-in's notice for each of `left`, its owed line written to the lane's log of `common`; "" where there is none. A line that cannot
// be written is said, and the builder's report then names the feature.
pub(super) fn notice(common: Option<&Path>, sha: &str, left: &[Unclosed]) -> String {
    let mut out = String::new();
    for (name, owes) in left {
        let line = format!(
            "lane: {name} has no open task left and is not closed: {} - pay it in the coordinator's tree, then make open-features SETTLE=1 and make file-staged MSG=\"<subject>\" (S1537)",
            owes.join("; ")
        );
        let wrote = common
            .ok_or_else(|| "no git repository".to_owned())
            .and_then(|common| {
                karo_lane::lane_log::write::append(
                    common,
                    &karo_gate_core::record::repo::utc_now(),
                    "owed",
                    &json!({"handed_in": sha, "unclosed": name, "line": line}),
                )
            });
        let told = match wrote {
            Ok(()) => "the lane's owed line tells the session now".to_owned(),
            Err(why) => format!("the lane's owed line could not be written ({why}) - name it in your report's FOR THE SESSION"),
        };
        out += &format!("hand-in: NOTICE (the work is handed in): {name} has no open task left and is not closed: {}; {told}\n", owes.join("; "));
    }
    out
}

#[cfg(test)]
mod tests;
