// A REPAIR'S BLOCK FITTED TO THE CAP: what of it grows with the lane's entry - its reading or its reds, which hold reasons and paths as
// filed, and its list of tasks - and what is printed in its place where it grows long. The block's fixed lines are the caller's.

use karo_queue::builder_queue::repairs::Repair;

use super::repair_lines::grown;

// The characters a brief's block stays under: `agent-prefix-hooks` refuses a prompt repeating this many of an earlier dispatch of its
// type (its `SHARED`, in a crate this one does not depend on), as a repair briefed again does.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.block_short
pub(super) const CAP: usize = 2_000;

// The least of a part that is left where it is cut. GUESS, a knob: room for the log's path and the first clause after it.
// PROCESS: GUESS
const LEAST: usize = 120;

// The most tasks the hand-in's `T=` lists. GUESS, a knob: past it the list, which the marker holds, costs more than copying it does.
// PROCESS: GUESS
const LISTED: usize = 3;

// The task words of a block's lines after its marker, which alone lists every task of a repair's.
pub(super) struct Tasks {
    // Whom the tree is held for.
    pub held: String,
    // The `T=` of `make builder-done`.
    pub hand_in: String,
}

// The words for the tasks `task` of a brief, `fixing` the repair it serves: a repair of several tasks names them by its entry.
pub(super) fn tasks(task: &str, fixing: Option<&Repair>) -> Tasks {
    let count = task.split(',').count();
    let own = || task.to_owned();
    let Some(r) = fixing.filter(|_| count > 1) else {
        return Tasks {
            held: own(),
            hand_in: own(),
        };
    };
    Tasks {
        held: r.id.clone(),
        hand_in: if count > LISTED {
            "<the first line's tasks>".to_owned()
        } else {
            own()
        },
    }
}

// The block `out` of the repair `r`, each part that grows with its entry ([`grown`]) cut in turn at a word, until the block is under
// [`CAP`], and followed by the command that prints the entry whole. A part too short for a cut to save anything stays.
pub(super) fn fitted(out: String, r: &Repair) -> String {
    let whole = format!(
        " ... (cut; whole: `grep '\"{}\"' <git common dir>/karo-lane/repairs.jsonl`)",
        r.id
    );
    grown(r).iter().fold(out, |out, part| {
        // the command is said once, at the first part cut
        let mark = if out.contains(&whole) {
            " ... (cut)"
        } else {
            &whole
        };
        let pointer = mark.chars().count();
        let over = (out.chars().count() + 1).saturating_sub(CAP);
        let long = part.chars().count();
        let keep = long.saturating_sub(over + pointer).max(LEAST);
        if over == 0 || keep + pointer >= long {
            return out;
        }
        let kept: String = part.chars().take(keep).collect();
        let kept = kept.rsplit_once(' ').map_or(&*kept, |(k, _)| k);
        out.replacen(part, &format!("{kept}{mark}"), 1)
    })
}

// The repair's block `out` briefed at `now`. Where its list of tasks alone takes it past [`CAP`], a line of its own follows the first:
// the prefix guard compares whole lines, so the list, which the guards and the lane's runner read from the first line, is then no part
// of what a second briefing repeats of this one.
pub(super) fn stamped(out: String, now: &str) -> String {
    if out.chars().count() < CAP {
        return out;
    }
    out.replacen('\n', &format!("\nBriefed at {now}.\n"), 1)
}
