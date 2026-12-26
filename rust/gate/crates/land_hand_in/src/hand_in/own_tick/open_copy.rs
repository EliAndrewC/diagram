// The open copy of a task that its hand-in ticks, taken out of the tree the commit is made of. A lost swap's carry lays a commit already
// holding its tick onto the tip that stands, where the box may stand open again with nothing in conflict, so that the task stands on two
// task lines. The tick passes over a box that stands ticked, so without this the promotion's check (`taken_ids::introduced`) refuses the
// tip and holds `develop` for every builder.
//
// A copy goes with the lines under it. It is left, and the hand-in refused, where taking it out could lose work: a copy with other words, since two tasks may have taken the id,
// and a finding folded under it that the ticked copy does not hold.

use std::path::Path;

use l7r_gate_plan::plan::folded::FOLDED;
use l7r_records::features::tasks::{all_text, id_key, line_id, OPEN};

use super::super::super::carry::once::units;

// A box line's words after its mark and its id, which `T7` and `T07` write two ways.
fn words(block: &str) -> &str {
    let line = block.lines().next().unwrap_or_default().trim_end();
    let after = line_id(line).map_or(0, |id| "- [x] ".len() + id.len());
    line.get(after..).unwrap_or_default()
}

// Why the open copy `open` is not taken out beside the ticked `done`, none where it is.
fn kept(open: &str, done: &str) -> Option<String> {
    // a withdrawal is the box's own words and what `make task-withdraw` appends
    let more = words(done).strip_prefix(words(open));
    if !more.is_some_and(|m| m.is_empty() || m.starts_with(" Withdrawn ")) {
        return Some("its words are not the ticked copy's - where they are one task, take the open copy out; where two took one id, file the open one anew (make task-add)".to_owned());
    }
    let note = open
        .lines()
        .find(|l| l.starts_with(FOLDED) && !done.lines().any(|d| d == *l))?;
    Some(format!("a finding folded under it is not in the ticked copy, and would be lost - file it as a task of its own, then take the open copy out: {}", note.trim()))
}

// PROCESS: TASK_TICK_BRANCH.tick_in_hand_in
// Takes each open copy of `task` out of the feature directory `d`'s tasks.md where the task stands ticked too; the line to
// say, "" where there is none.
//
// # Errors
// A copy that is left (the file's opening comment), named with its file and why, or a file that cannot be read or written.
pub(super) fn taken_out(d: &Path, task: &str) -> Result<String, String> {
    let key = id_key(task);
    let own = |unit: &str| line_id(unit).is_some_and(|id| id_key(id) == key);
    let open = |unit: &str| own(unit) && unit.starts_with("- [ ] ");
    let every = units(&all_text(d)?);
    let Some(done) = every.iter().find(|u| own(u) && !open(u)) else {
        return Ok(String::new());
    };
    let text = std::fs::read_to_string(d.join(OPEN)).unwrap_or_default();
    let (copies, rest): (Vec<String>, Vec<String>) =
        units(&text).into_iter().partition(|u| open(u));
    if copies.is_empty() {
        return Ok(String::new());
    }
    if let Some(why) = copies.iter().find_map(|c| kept(c, done)) {
        return Err(format!(
            "{task} stands ticked, and open in {OPEN} too, and the open copy was left: {why}"
        ));
    }
    std::fs::write(d.join(OPEN), rest.concat()).map_err(|e| format!("{OPEN}: {e}"))?;
    Ok(format!(
        "hand-in: {task} stood ticked, and open in {OPEN} too - the open copy was taken out\n"
    ))
}

#[cfg(test)]
mod tests;
