// A BATCH'S FIX-UP READ FROM ITS LOG AND ITS REF (feature 491 T06; plan D1, the reader's half of [`super`]): what the lane's lines
// say of it - asked, arrived, dropped, still waited for - and what a carry of its commit came to, as pure functions over the lines
// and the ref's reading [`At`], so each is tested on lines held in memory. The readings of the ref are asked of `git` by the caller's
// `at`, and only where no `fixed` line records the commit (464 T21).

use serde_json::Value;

use super::{Fix, CARRY_REFUSED, KIND};

// What the batch's ref holds: its tip and that commit's first parent, each "" where there is none.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct At {
    pub tip: String,
    pub parent: String,
}

// The last `fixup` line of batch `id` among `lines`.
pub(in crate::run) fn asked<'a>(lines: &'a [Value], id: &str) -> Option<&'a Value> {
    let own = |l: &&Value| l["event"] == KIND && l["batch"] == id;
    lines.iter().rev().find(own)
}

// The commit the last `fixed` line of batch `id` records.
fn logged(lines: &[Value], id: &str) -> Option<String> {
    let own = |x: &&Value| x["event"] == "fixed" && x["batch"] == id;
    let last = lines.iter().rev().find(own);
    last.and_then(|x| x["commit"].as_str()).map(str::to_owned)
}

// Whether a run of batch `id` dropped its fix-up: a `fixed` line, code not 0.
pub(in crate::run) fn dropped(lines: &[Value], id: &str) -> bool {
    lines
        .iter()
        .any(|l| l["event"] == "fixed" && l["batch"] == id && l["code"] != 0)
}

// The fix-up's commit, where it arrived: the ref's tip, its parent the `fixup` line `line`'s `base` (the module's doc of [`super`]).
pub(in crate::run) fn taken(line: &Value, at: At) -> Option<String> {
    (at.parent == line["base"].as_str()? && !at.tip.is_empty()).then_some(at.tip)
}

// Batch `id`'s fix-up commit asked by `line`: the last `fixed` line's where one records it (464 T21: a snapshot batch's ref moves
// once a revert or a cut re-forms its candidate, so a later run of the batch reads the commit from here), else the one the ref `at`
// holds, where it arrived.
pub(in crate::run) fn commit(
    lines: &[Value],
    id: &str,
    line: &Value,
    at: &dyn Fn(&Value) -> Option<At>,
) -> Option<String> {
    logged(lines, id).or_else(|| taken(line, at(line)?))
}

// Batch `id`'s fix-up as its lines and its ref have it: asked or not, and its commit where it arrived and no run dropped it.
pub(in crate::run) fn fix(lines: &[Value], id: &str, at: &dyn Fn(&Value) -> Option<At>) -> Fix {
    let line = asked(lines, id);
    Fix {
        spent: line.is_some(),
        waiting: false,
        commit: line
            .filter(|_| !dropped(lines, id))
            .and_then(|x| commit(lines, id, x, at)),
    }
}

// What a carry of the fix-up's commit came to.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::run) enum Carry {
    Carried,
    // stopped on the lane's own tree, no conflict: the runner's stop, the commit kept (461 T156)
    Stopped,
    // stopped otherwise: the commit dropped for the rest of the batch
    Dropped,
}

// The reading of a carry that ended `code` with `output`, the tree's unmerged paths `conflict`.
pub(in crate::run) fn carried(code: i32, output: &str, conflict: &str) -> Carry {
    let refused = code == -1 || output.contains(CARRY_REFUSED);
    match code {
        0 => Carry::Carried,
        _ if refused && conflict.trim().is_empty() => Carry::Stopped,
        _ => Carry::Dropped,
    }
}

#[cfg(test)]
mod tests;
