// Each setting of the coordinator's tree's record whose value differs from the record on `staging`, as `make tiers` says it. A setting
// that stands here alone is dropped by the next checkout of `staging` in that tree, so it is said while it can still be filed.
//
// The value where the tree's line left `staging`'s (their merge base) tells the two cases apart: `staging` still at it, the setting was
// made here; this tree still at it, it was made on `staging`. Where both moved it is said as made here, since that is the one at risk.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use l7r_lane_facts::knobs;
use l7r_text::builder_pool::Base;
use l7r_text::layout::Layout;
use l7r_text::settings_dir;
use serde_json::{Map, Value};

use crate::git::git;

const RECORD: &str = "docs/settings/switches.json";
const STAGING: &str = "refs/heads/staging";

// The record's entries in `text`; none where it is no JSON object.
fn entries(text: &str) -> Option<Map<String, Value>> {
    let all: Value = serde_json::from_str(text).ok()?;
    all.as_object().cloned()
}

// The value of `name` in a record, `its default` where it holds no entry.
fn state(all: &Map<String, Value>, name: &str) -> String {
    let state = all.get(name).and_then(|e| e["state"].as_str());
    state.unwrap_or("its default").to_owned()
}

// The line of each setting that differs, "" where none does, where `hand-in-base` is not `staged`, or where a record does not read.
pub(super) fn said(common: &Path) -> String {
    if knobs::hand_in_base(common) != Ok(Base::Staged) {
        return String::new();
    }
    differing(&Layout::from_common(common).switch_home()).unwrap_or_default()
}

fn differing(tree: &Path) -> Option<String> {
    let record = settings_dir::tracked(tree, RECORD);
    let at = |rev: &str| {
        let shown = |p: &str| git(tree, &["show", &format!("{rev}:{p}")]);
        entries(&settings_dir::either(RECORD, shown)?)
    };
    let here = entries(&std::fs::read_to_string(tree.join(RECORD)).ok()?)?;
    let there = at(STAGING)?;
    let base = git(tree, &["merge-base", "HEAD", STAGING])
        .and_then(|b| at(b.trim()))
        .unwrap_or_default();
    // a record changed since HEAD is committed by its filing; a committed one is filed as it stands
    let file = if git(tree, &["diff", "--quiet", "HEAD", "--", &record]).is_some() {
        "make file-staged COMMITTED=1".to_owned()
    } else {
        format!("make file-staged MSG=\"<why>\" FILES=\"{record}\"")
    };
    let mut out = String::new();
    let names: BTreeSet<&String> = here.keys().chain(there.keys()).collect();
    for name in names {
        let (ours, theirs) = (state(&here, name), state(&there, name));
        if ours == theirs {
            continue;
        }
        let at = tree.display();
        let what = if ours == state(&base, name) {
            format!("set on staging since this tree left it; to take it, in {at}: git checkout --detach {STAGING}")
        } else {
            format!("the next checkout of staging here drops it; to file it, in {at}: {file}")
        };
        let _ = writeln!(
            out,
            "tiers: {name} is {ours} here and {theirs} on staging - {what}"
        );
    }
    Some(out)
}

#[cfg(test)]
mod tests;
