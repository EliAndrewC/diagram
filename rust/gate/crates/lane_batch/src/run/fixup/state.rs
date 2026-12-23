// A batch's fix-up read from its log and its ref: whether it was asked, arrived, was dropped or is still waited for, and what a
// carry of its commit came to. These are pure functions over the lane's lines and the ref's reading [`At`], so that each is tested
// on lines held in memory. The caller's `at` asks `git` for the ref, and only where no `fixed` line records the commit.

use serde_json::Value;

use super::{Fix, CARRY_REFUSED, KIND};

// What the batch's ref holds: its tip and that commit's first parent, each "" where there is none.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct At {
    pub tip: String,
    pub parent: String,
}

// The last `fixup` line of batch `id` among `lines`.
#[must_use]
pub fn asked<'a>(lines: &'a [Value], id: &str) -> Option<&'a Value> {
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
#[must_use]
pub fn dropped(lines: &[Value], id: &str) -> bool {
    lines
        .iter()
        .any(|l| l["event"] == "fixed" && l["batch"] == id && l["code"] != 0)
}

// The fix-up's commit, where it arrived: the ref's tip, its parent the `fixup` line `line`'s `base` (the module's doc of [`super`]).
#[must_use]
pub fn taken(line: &Value, at: At) -> Option<String> {
    (at.parent == line["base"].as_str()? && !at.tip.is_empty()).then_some(at.tip)
}

// Batch `id`'s fix-up commit asked by `line`: the last `fixed` line's where one records it, else the one the ref `at` holds, where
// it arrived. The log comes first because a snapshot batch's ref moves off the commit once a revert or a cut forms its candidate
// again.
pub fn commit(
    lines: &[Value],
    id: &str,
    line: &Value,
    at: &dyn Fn(&Value) -> Option<At>,
) -> Option<String> {
    logged(lines, id).or_else(|| taken(line, at(line)?))
}

// Batch `id`'s fix-up as its lines and its ref have it: asked or not, and its commit where it arrived and no run dropped it.
pub fn fix(lines: &[Value], id: &str, at: &dyn Fn(&Value) -> Option<At>) -> Fix {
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
pub enum Carry {
    Carried,
    // stopped on the lane's own tree, no conflict: the runner stops and the commit is kept
    Stopped,
    // stopped otherwise: the commit dropped for the rest of the batch
    Dropped,
}

// The reading of a carry that ended `code` with `output`, the tree's unmerged paths `conflict`.
#[must_use]
pub fn carried(code: i32, output: &str, conflict: &str) -> Carry {
    let refused = code == -1 || output.contains(CARRY_REFUSED);
    match code {
        0 => Carry::Carried,
        _ if refused && conflict.trim().is_empty() => Carry::Stopped,
        _ => Carry::Dropped,
    }
}

#[cfg(test)]
mod tests;
