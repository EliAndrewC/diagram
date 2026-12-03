//! A RED THE FIX-UP FIXED IS NO CHANGE'S (468 T119): the units a snapshot batch's fix-up FIXED - those its repair entry asked it to
//! fix (the first red's and every red appended to it) less those red again on the first run after its commit arrived - and the
//! readings that keep such a red off a change. A bisection's prefix red only in them is no red prefix (the fix-up's hunk for it did
//! not apply there: the prefix lacks code the hunk's context holds), and a set red only in them, once the fix-up is spent, ejects
//! nothing: the batch ends with what landed and its fix-up goes onto `staging` by the batch's end (`crate::end::carry::at_end`), so
//! develop's next snapshot holds it. WHY: batch lane-125 (2026-12-03) ran its halves without its fix-up r177 (48c4a2da2d), met the
//! lint r177 had fixed in six crates again, and the bisection blamed it on 468 T93 (1160ebd1a2), whose code was fine - ejected as
//! r179, 1 of 28 landed after 13 runs and 41.6 minutes.
//!
//! NOT where the fix-up was DROPPED (a `fixed` line, code not 0: its own red, 461 T156, or a cut that could not commit even its hunks
//! that apply, 464 T21): its commit no longer rides, nor is carried at the batch's end, and the red that
//! asked it is read by the rules before it, as those tasks decided. Label: "fixed" read from the first run after the arrival, not from
//! a run of each unit alone - a unit that run did not reach (a first pass that refused before the gate, as lane-125's attempt 1) is
//! taken as fixed on the fix-up builder's own checks: the easier route, the record silent.

use serde_json::Value;

use super::super::Lane;
use super::{asked, entry_of};
use crate::log;

/// The units batch `id`'s fix-up fixed (the module's doc): none where no fix-up arrived or it was dropped.
pub(in crate::runner::run) fn units(l: &Lane, id: &str) -> Vec<String> {
    let lines = log::batches(&log::read(l.common))
        .into_iter()
        .rev()
        .find(|b| b.id == id)
        .map_or(Vec::new(), |b| b.lines);
    let strings = |v: &Value| -> Vec<String> {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    };
    let fixed = |x: &Value| x["event"] == "fixed";
    let (Some(line), Some(at)) = (
        asked(&lines, id),
        lines.iter().position(|x| fixed(x) && x["code"] == 0),
    ) else {
        return Vec::new();
    };
    if lines.iter().any(|x| fixed(x) && x["code"] != 0) {
        return Vec::new();
    }
    let again = lines[at..]
        .iter()
        .find(|x| x["event"] == "run")
        .map_or(Vec::new(), |x| strings(&x["red"]));
    let r = line["repair"].as_str().unwrap_or_default();
    strings(&entry_of(l, r)["units"])
        .into_iter()
        .filter(|u| !again.contains(u))
        .collect()
}

/// Whether the red `units` are all of the fix-up's `fixed` ones, and some.
pub(in crate::runner::run) fn only(fixed: &[String], units: &[String]) -> bool {
    !units.is_empty() && units.iter().all(|u| fixed.contains(u))
}

/// THE SET'S RED THE FIX-UP FIXED (the module's doc): batch `id` red, its fix-up spent, only in units (`red`) its fix-up fixed - the batch's
/// end line, nothing ejected; none where the red holds any other unit.
pub(in crate::runner::run) fn unblamed(
    l: &Lane,
    id: &str,
    d: &str,
    red: &[String],
    attempt: &str,
) -> Option<String> {
    only(&units(l, id), red).then(|| {
        format!(
            "lane: batch {id} (develop's snapshot {}) red only in what its fix-up fixed ({}) - no change is blamed and nothing ejected: the batch ends with what landed, and its fix-up is carried onto staging at its end where it can be, so develop's next snapshot holds it (468 T119): {attempt}",
            &d[..d.len().min(10)],
            red.join(", ")
        )
    })
}
