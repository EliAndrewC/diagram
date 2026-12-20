// A FEATURE WITH NO PLAN REVIEW THE HAND-IN BRINGS INTO THE BATCH IS TOLD (497 T71 (3)): a NOTICE beside the hand-in's line, never a
// refusal. WHY: 494 T60's hand-in reworded a line of 476, whose plan was never reviewed, and nobody learned it until the plan gate
// refused the lane's whole batch (lane-624, 2026-12-20T08:21Z). The gate's own answer is asked ([`l7r_gate_plan::plan::unreviewed`]),
// so the notice says whether the batch would be held for it.

use std::fmt::Write as _;
use std::path::Path;

// A line for each such feature the commit `sha` on `base` brings, "" where it brings none.
pub(super) fn notice(tree: &Path, base: &str, sha: &str) -> String {
    let range = format!("{base}..{sha}");
    let mut out = String::new();
    for (feature, held) in l7r_gate_plan::plan::unreviewed(tree, &range, sha) {
        // the feature's name read from its path, either layout (498 T03)
        let number =
            l7r_gate_core::spec_dir::feature_of(&feature).map_or(feature.as_str(), |(f, _)| f);
        let number = number.split('-').next().unwrap_or_default();
        let what = match held {
            Some(why) => format!("the plan gate will refuse the batch carrying it ({why}); its review's bundle: make plan-delta F={number}"),
            None => "the plan gate asks none for this change, which ticks no task of it and changes no section of its plan".to_owned(),
        };
        let _ = writeln!(out, "hand-in: NOTICE (a flag, not a refusal - the work is handed in): {feature} has no plan review and this work changes it; {what}");
    }
    out
}

#[cfg(test)]
mod tests;
