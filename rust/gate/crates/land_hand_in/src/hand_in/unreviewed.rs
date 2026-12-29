// Tells a builder that its hand-in changes a feature whose plan was never reviewed: a notice beside the hand-in's line, never a
// refusal. The builder may only have reworded a line of that feature, and would otherwise learn of it when the plan gate refuses the
// lane's whole batch. The gate's own answer is asked ([`karo_gate_plan::plan::unreviewed`]), so the notice says whether the batch would
// be held for it.

use std::fmt::Write as _;
use std::path::Path;

// A line for each such feature the commit `sha` on `base` brings, "" where it brings none.
pub(super) fn notice(tree: &Path, base: &str, sha: &str) -> String {
    let range = format!("{base}..{sha}");
    let mut out = String::new();
    for (feature, held) in karo_gate_plan::plan::unreviewed(tree, &range, sha) {
        // the feature's name is read from its path, whose layout is one of two
        let number =
            karo_gate_core::spec_dir::feature_of(&feature).map_or(feature.as_str(), |(f, _)| f);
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
