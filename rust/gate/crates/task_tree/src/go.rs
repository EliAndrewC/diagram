// The hold that a handout lifts. Apart from the hold's own module, so that a handout does not build on the run list.

use std::path::Path;

use karo_lane::pool_hold;

use crate::builder_tree::feature_key;

// Acts on the go given to `tasks` of `feature`: once they are taken into a builder's tree, they are lifted from the hold under
// `common`. Returns the line saying so, empty where none was held.
#[must_use]
pub fn go(common: &Path, tasks: &[String], feature: &str) -> String {
    let key = feature_key(feature);
    let names: Vec<String> = tasks.iter().map(|t| format!("{key} {t}")).collect();
    let held = pool_hold::read(common);
    let ours: Vec<String> = names
        .into_iter()
        // its own hold alone: a whole feature's stands though one task is taken
        .filter(|n| held.iter().any(|h| h.name == *n))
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

#[cfg(test)]
mod tests {
    // Catches a take that leaves its task under the hold, or one that says a lift where the task was never held.
    #[test]
    fn a_held_task_taken_is_lifted_and_said_and_an_unheld_one_says_nothing() {
        let dir = karo_os::tempdir::TempDir::new("go-lift");
        let common = dir.path();
        let tasks = ["T01".to_owned()];
        assert_eq!(super::go(common, &tasks, "9001-x"), "");
        let names = ["9001 T01".to_owned(), "9001 T02".to_owned()];
        karo_lane::pool_hold::set(common, &names, "the GM's word", "2026-12-20T22:00:00Z").unwrap();
        let said = super::go(common, &tasks, "9001-x");
        assert_eq!(
            said,
            "builder-tree: 9001 T01 lifted from make pool-hold's hold - taken, its go given\n"
        );
        let held = karo_lane::pool_hold::read(common);
        assert!(karo_lane::pool_hold::holding(&held, "9001 T01").is_none());
        assert!(karo_lane::pool_hold::holding(&held, "9001 T02").is_some());
        // a whole feature's hold stands though one of its tasks is taken
        let whole = ["9001".to_owned()];
        karo_lane::pool_hold::set(common, &whole, "its own reason", "2026-12-25T07:00:00Z")
            .unwrap();
        assert_eq!(super::go(common, &tasks, "9001-x"), "");
    }
}
