// A red that the fix-up fixed is no change's. A snapshot batch is bisected by prefix. A prefix that lacks the code around one of
// the fix-up's hunks takes only the hunks that apply, or none, so a lint the fix-up fixed is red again there, and the bisection
// would blame a change whose code is sound. The units a fix-up fixed are those its repair entry asked it to fix (the first red's
// and every red appended to it) less those red again on the first run after its commit arrived. They are kept off a change in two
// readings:
//
// - A bisection's prefix red only in them is no red prefix.
// - A set red only in them, once the fix-up is spent, ejects nothing. The batch ends with what landed, and its fix-up goes onto
//   `staging` by the batch's end (`crate::fixup_carry::at_end`), so that develop's next snapshot holds it.
//
// Not where the fix-up was dropped (a `fixed` line, code not 0): its commit no longer rides, nor is it carried at the batch's end,
// so the red that asked for it stands and is read as if there were no fix-up.
//
// "Fixed" is read from the first run after the arrival, not from a run of each unit alone, which is the easier way. So a unit that
// run did not reach, as when the first pass refused before the gate, is taken as fixed on the word of the fix-up builder's own
// checks.

use serde_json::Value;

use super::super::Lane;
use super::{asked, entry_of};
use crate::log;

// The units batch `id`'s fix-up fixed (the module's doc): none where no fix-up arrived or it was dropped.
#[must_use]
pub fn units(l: &Lane, id: &str) -> Vec<String> {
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

// Whether the red `units` are all of the fix-up's `fixed` ones, and some.
#[must_use]
pub fn only(fixed: &[String], units: &[String]) -> bool {
    !units.is_empty() && units.iter().all(|u| fixed.contains(u))
}

// The batch's end line where batch `id` is red, its fix-up spent, only in units (`red`) that its fix-up fixed (the module's doc):
// nothing is ejected. None where the red holds any other unit.
#[must_use]
pub fn unblamed(l: &Lane, id: &str, d: &str, red: &[String], attempt: &str) -> Option<String> {
    only(&units(l, id), red).then(|| {
        format!(
            "lane: batch {id} (develop's snapshot {}) red only in what its fix-up fixed ({}) - no change is blamed and nothing ejected: the batch ends with what landed, and its fix-up is carried onto staging at its end where it can be, so develop's next snapshot holds it (468 T119): {attempt}",
            &d[..d.len().min(10)],
            red.join(", ")
        )
    })
}

#[cfg(test)]
mod tests;
