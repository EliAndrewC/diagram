// Asks at the hand-in what closing owes, of every feature directory the tree's change touches that reads closed: a task may turn
// another feature's status line to a closing word, and writing that line runs no command that would ask.
//
// It is asked at `staged` alone. There no first pass is asked, so only the promotion of develop to main would refuse the feature, with
// everything else on develop held behind it. At the other bases the first pass asks the push's own table, its closing row included.
// The judgment is the push's (`cohort`'s [`closing_owed`]), as `make file-staged` asks it.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.every_route_asks

use std::path::PathBuf;

use l7r_gate_cohort::close_check::closing_owed;
use l7r_gate_plan::plan::touched_features;

use super::Asked;

// The refusal of each closed feature that owes, with the push's reasons. A check that cannot answer refuses too, and never clears.
pub fn refusals(asked: &Asked) -> Vec<String> {
    let dirs: Vec<PathBuf> = touched_features(asked.tree, asked.base)
        .into_iter()
        .map(|d| asked.tree.join(d))
        .filter(|d| d.is_dir())
        .collect();
    let check = l7r_gate_claims::claims::impl_check::missing_each;
    match closing_owed(asked.tree, &dirs, check) {
        Ok(owed) => owed
            .into_iter()
            .map(|(d, reasons)| {
                format!(
                    "{} reads closed and owes what closing owes: {} - pay it, then run make builder-done again",
                    super::super::name_of(&d),
                    reasons.join("; ")
                )
            })
            .collect(),
        Err(why) => vec![format!(
            "what closing owes could not be asked: {why} - mend it, then run make builder-done again"
        )],
    }
}
