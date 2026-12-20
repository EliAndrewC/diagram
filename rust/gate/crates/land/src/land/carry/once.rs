// A TASK'S BLOCK THE UNION LAID TWICE, LAID ONCE (477 T231): a block both sides of a conflicted `specs/*/tasks.md` hold and their
// base lacks - a filing laid onto `develop`, which a tick made there carries, met by `staging`'s own copy - is laid twice by git's
// `merge-file` itself: a side that archived the box before it reads as REPLACING that box's line by the filed one, the
// `      research:` line under both shared, and git takes that beside the other side's addition as a clean change, outside any
// conflict hunk [`super::keep_both`] reads (measured 2026-12-08: 8 of 10 such shapes doubled). After the union, a task id on two
// task lines that neither side holds twice is this merge's doubling:
//
// - its two blocks the same (the box's line and the lines under it): the first kept where it stands, the later dropped;
// - different (one side ticked or edited its copy): STOPS - a choice between the sides, as two edits of one box are.
//
// An id a side already holds twice is not this merge's, and stands (spec-lint's check 7 and `taken_ids::introduced` name it).

use std::collections::BTreeMap;

use l7r_records::features::tasks::{id_key, line_id};

// How many task lines of `text` carry each id, keyed by [`id_key`].
fn counts(text: &str) -> BTreeMap<String, usize> {
    let mut out = BTreeMap::new();
    for id in text.lines().filter_map(line_id) {
        *out.entry(id_key(id)).or_insert(0) += 1;
    }
    out
}

// `merged`'s lines as units: each task line with the indented lines under it, every other line alone.
pub(in crate::land) fn units(merged: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut open = false;
    for line in merged.split_inclusive('\n') {
        let under = line.starts_with([' ', '\t']) && !line.trim().is_empty();
        match out.last_mut() {
            Some(last) if open && under => last.push_str(line),
            _ => {
                open = line_id(line).is_some();
                out.push(line.to_owned());
            }
        }
    }
    out
}

// `merged` with each task block it holds twice, and neither of `sides` does, laid once - or why not (the module's doc).
pub(in crate::land) fn laid(merged: &str, sides: [&str; 2]) -> Result<String, String> {
    let held = sides.map(counts);
    let mut first: BTreeMap<String, String> = BTreeMap::new();
    let mut out = String::new();
    for unit in units(merged) {
        let Some(id) = line_id(&unit).map(id_key) else {
            out += &unit;
            continue;
        };
        let a_side_s_own = held.iter().any(|h| h.get(&id).copied().unwrap_or(0) > 1);
        match first.get(&id) {
            Some(kept) if !a_side_s_own && *kept == unit => {}
            Some(_) if !a_side_s_own => {
                return Err(format!(
                "the merge laid task {id}'s block twice, its two copies different - keep one: {}",
                unit.lines().next().unwrap_or_default()
            ))
            }
            _ => {
                first.entry(id).or_insert_with(|| unit.clone());
                out += &unit;
            }
        }
    }
    Ok(out)
}
