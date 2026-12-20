// The hold a handout lifts (497 T92: out of `pool_hold.rs`, so a handout does not build on the run list).

use std::path::Path;

use l7r_lane::pool_hold;

use crate::builder_tree::feature_key;

// THE GM'S GO ACTED ON: `tasks` of `feature` taken into a builder's tree are lifted from the hold under `common`; the line saying
// so, empty where none was held.
#[must_use]
pub fn go(common: &Path, tasks: &[String], feature: &str) -> String {
    let key = feature_key(feature);
    let names: Vec<String> = tasks.iter().map(|t| format!("{key} {t}")).collect();
    let held = pool_hold::read(common);
    let ours: Vec<String> = names
        .into_iter()
        .filter(|n| pool_hold::holding(&held, n).is_some())
        .collect();
    if ours.is_empty() {
        return String::new();
    }
    let lifted = pool_hold::clear(common, &ours);
    format!(
        "builder-tree: {} lifted from make pool-hold's hold - taken, its go given\n",
        lifted.join(", ")
    )
}
