//! A HELD TREE WITH NO LIVE BUILDER (477 T487): a pool tree a task or repair holds past [`ORPHAN_S`] whose builder is gone - no
//! process stands in it ([`cwd_in`]: a headless builder the runner starts runs IN its tree, and every command a builder runs `cd`s
//! there) and no agent the session's transcript reads as running names it in its brief ([`named`]: a builder the session briefs
//! carries `TREE=<its tree>`) - is a finding of the watchdog's, said ONCE for that hold (its tree and `since`, read back from the
//! watchdog's own wake lines, [`said`]). WHY: on 2026-12-13 repair r497's builder (477 T440, tree b4) ended by about 14:15Z with
//! nothing handed in and no report; its tree stayed held, the watchdog's busy rule read the hold as work under way, and the
//! correctness tier's snapshot, cut short behind that repair, froze promotion with 19 commits queued for 45 minutes and more, nothing
//! working it. The re-dispatch of the runner's own repairs is 477 T482's; this wakes the session, naming the tree.

use std::path::Path;

use l7r_shared::builder_pool::Tree;

/// GUESS knob (`LANE_WATCHDOG_ORPHAN_S`, 477 T487): how long a tree must have been held before a hold with no live builder is
/// said. Ten minutes: past the seconds between `make builder-brief` taking a tree and its builder's launch, short against r497's
/// 45 minutes and more of frozen promotion. A GUESS, unmeasured.
/// PROCESS: GUESS
pub const ORPHAN_S: f64 = 600.0;
/// The knob's variable.
pub const ORPHAN_KNOB: &str = "LANE_WATCHDOG_ORPHAN_S";
/// The finding's kind, in the watchdog's log.
pub const KIND: &str = "orphan";

/// The held builder trees of `trees` held `ceiling` seconds or more at `now` whose builder `lives` says is gone and whose hold
/// (tree, `since`) is not in `said` already; a `since` that does not parse is passed over.
#[must_use]
pub fn orphaned(
    trees: &[Tree],
    now: f64,
    ceiling: f64,
    lives: &dyn Fn(&Path) -> bool,
    said: &[(String, String)],
) -> Vec<Tree> {
    trees
        .iter()
        .filter(|t| !t.free())
        .filter(|t| l7r_shared::iso::parse(&t.since).is_some_and(|s| now - s >= ceiling))
        .filter(|t| {
            let key = (t.tree.display().to_string(), t.since.clone());
            !said.contains(&key)
        })
        .filter(|t| !lives(&t.tree))
        .cloned()
        .collect()
}

/// Whether a process under `proc` (`/proc`) stands in `tree`: its `cwd` the tree or under it.
#[must_use]
pub fn cwd_in(proc: &Path, tree: &Path) -> bool {
    std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| std::fs::read_link(e.path().join("cwd")).ok())
        .any(|cwd| cwd.starts_with(tree))
}

/// Whether one of `briefs` names `tree`: its path, not followed by a character a longer tree's name would go on with (`b1`, not
/// `b10`).
#[must_use]
pub fn named(briefs: &[String], tree: &Path) -> bool {
    let path = tree.display().to_string();
    briefs.iter().any(|b| {
        b.match_indices(&path).any(|(i, _)| {
            b[i + path.len()..]
                .chars()
                .next()
                .is_none_or(|c| !(c.is_alphanumeric() || c == '-' || c == '_'))
        })
    })
}

/// The holds already said: each (tree, since) of an [`KIND`] finding in the watchdog's wake lines `lines`.
#[must_use]
pub fn said(lines: &[serde_json::Value]) -> Vec<(String, String)> {
    lines
        .iter()
        .filter(|l| l["event"] == "wake")
        .flat_map(|l| l["found"].as_array().cloned().unwrap_or_default())
        .filter(|f| f["kind"] == KIND)
        .flat_map(|f| {
            f["evidence"]["trees"]
                .as_array()
                .cloned()
                .unwrap_or_default()
        })
        .filter_map(|t| {
            Some((
                t["tree"].as_str()?.to_owned(),
                t["since"].as_str()?.to_owned(),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests;
