// WHY NOBODY WORKS ON A HELD TREE'S TASK, for a tree the line would call empty: `S2839 in b7 (its builder stopped unfinished)`. The
// tree's name alone tells a reader neither the task that stands nor what is wrong.

use std::path::Path;

use karo_os::iso::parse;
use karo_queue::handout::idle::turned_back::left_to_session;
use karo_text::builder_pool::Tree;
use karo_text::names::STANDALONE;
use serde_json::Value;

use super::active::name;
use crate::watchdog::orphan;

// The held tree `t` under `common` as the line names it, by the pool's log's `briefs` and its builder's recorded `end`. A repair is named
// by its id, since a fix-up's tree is held for every task of its batch.
// PROCESS: STATUS_SEGMENT_KEPT.empty_says_why
pub(super) fn said(common: &Path, briefs: &[Value], t: &Tree, end: Option<f64>) -> String {
    let tree = t.tree.display().to_string();
    let since = parse(&t.since);
    let at = |l: &Value| l["utc"].as_str().and_then(parse);
    // the hold's last brief, with its time
    let brief = briefs
        .iter()
        .rev()
        .filter(|l| l["tree"] == tree.as_str())
        .find_map(|l| at(l).filter(|a| Some(*a) >= since).map(|a| (l, a)));
    let holder = t.holder();
    let task = brief.and_then(|(l, _)| l["repair"].as_str()).map_or_else(
        || {
            let own = holder.strip_prefix(STANDALONE).unwrap_or(&holder);
            own.trim().to_owned()
        },
        |r| format!("repair {r}"),
    );
    let why = brief.map_or("none was started", |(_, briefed)| {
        // an earlier builder's report tells nothing of the last one
        let report = orphan::report(common, t).filter(|(written, _)| *written >= briefed);
        match report {
            Some((_, text)) if left_to_session(common, &text, briefed) => "its hand-in was refused",
            Some(_) => "its builder stopped unfinished",
            None if end.is_some() => "its builder ended with no report",
            None => "its builder died",
        }
    });
    format!("{task} in {} ({why})", name(t))
}
