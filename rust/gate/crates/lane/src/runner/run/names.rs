//! HOW A SET OF SEVERAL FEATURES' CHANGES IS NAMED (feature 461 T101; split out of `run.rs` at the 1,000-line bar): its features in
//! order, its tasks as a status line says them, and each task as the landing's `T=` is given it.
//!
//! A TASK IS ITS OWN FEATURE'S (464 T129): a repair spanning features is handed in under its first change's feature, the other's
//! task named `<feature>:<task>` (464 T111, `l7r_shared::lane_log::own`) - so the landing's features ([`landing`]), its status line
//! ([`named`]) and its `T=` ([`tokens`]) read each task under its own feature, never `462:464:T82` or 464's T82 in 462's tasks.md.
//! [`features`] stays the hand-ins' own: a repair entry is filed under the feature its change was handed in under (T111's rule).

use super::HandIn;

/// The features of `set`, each once, in the order their first change stands: the features the hand-ins were handed in under.
pub(super) fn features(set: &[&HandIn]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for h in set {
        if !out.contains(&h.feature) {
            out.push(h.feature.clone());
        }
    }
    out
}

/// The features `set`'s landing names (464 T129): [`features`], then each task's own feature where a hand-in names another's, each
/// once, in the order it first stands.
pub(super) fn landing(set: &[&HandIn]) -> Vec<String> {
    let mut out = features(set);
    for (f, _) in set.iter().flat_map(|h| h.owned()) {
        if !out.contains(&f) {
            out.push(f);
        }
    }
    out
}

/// Whether `set`'s landing names several features: its tasks are then named `<feature>:<task>` ([`tokens`]).
pub(super) fn mixed(set: &[&HandIn]) -> bool {
    landing(set).len() > 1
}

/// The tasks of `set` as a status line names them: each feature and its tasks, the features in order (`461 T01 T02, 462 T05`).
pub(super) fn named(set: &[&HandIn]) -> String {
    let owned: Vec<(String, String)> = set.iter().flat_map(|h| h.owned()).collect();
    let of = |f: &String| {
        let tasks: Vec<&str> = owned
            .iter()
            .filter(|(g, _)| g == f)
            .map(|(_, t)| t.as_str())
            .collect();
        format!("{f} {}", tasks.join(" "))
    };
    let each: Vec<String> = landing(set).iter().map(of).collect();
    each.join(", ")
}

/// A change's tasks as the landing's `T=` names them and its first-pass rows name them back (461 T101): bare in a set of one
/// feature, as before, and `<feature>:<task>` where the set holds several (`mixed`), so 461's T101 and 462's T101 are two tasks -
/// each under its own feature (464 T129).
pub(super) fn tokens(h: &HandIn, mixed: bool) -> Vec<String> {
    let token = |(f, t): (String, String)| if mixed { format!("{f}:{t}") } else { t };
    h.owned().into_iter().map(token).collect()
}
