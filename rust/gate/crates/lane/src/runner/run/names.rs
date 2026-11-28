//! HOW A SET OF SEVERAL FEATURES' CHANGES IS NAMED (feature 461 T101; split out of `run.rs` at the 1,000-line bar): its features in
//! order, its tasks as a status line says them, and each task as the landing's `T=` is given it.

use super::HandIn;

/// The features of `set`, each once, in the order their first change stands.
pub(super) fn features(set: &[&HandIn]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for h in set {
        if !out.contains(&h.feature) {
            out.push(h.feature.clone());
        }
    }
    out
}

/// The tasks of `set` as a status line names them: each feature and its tasks, the features in order (`461 T01 T02, 462 T05`).
pub(super) fn named(set: &[&HandIn]) -> String {
    let of = |f: &String| {
        let tasks = set.iter().filter(|h| h.feature == *f);
        let tasks: Vec<String> = tasks.flat_map(|h| h.tasks.clone()).collect();
        format!("{f} {}", tasks.join(" "))
    };
    let each: Vec<String> = features(set).iter().map(of).collect();
    each.join(", ")
}

/// A change's tasks as the landing's `T=` names them and its first-pass rows name them back (461 T101): bare in a set of one
/// feature, as before, and `<feature>:<task>` where the set holds several (`mixed`), so 461's T101 and 462's T101 are two tasks.
pub(super) fn tokens(h: &HandIn, mixed: bool) -> Vec<String> {
    let token = |t: &String| {
        if mixed {
            format!("{}:{t}", h.feature)
        } else {
            t.clone()
        }
    };
    h.tasks.iter().map(token).collect()
}
