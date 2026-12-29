// A batch's ref and what it holds while the batch awaits its fix-up. The batch step takes the fix-up's commit from it, and the
// wake says why a commit there is not taken, so both read it here.

use std::path::Path;

use serde_json::Value;

use crate::git::git;

// Where a batch is kept as it was carried, its id after it.
pub const REF: &str = "refs/karo/batch/";

// The short sha a line names.
fn short(sha: &str) -> String {
    sha.chars().take(10).collect()
}

// What the ref of batch `id` holds, in the words the wake says it: nothing yet, no ref, the one commit the lane takes, or a
// commit it does not take and why. `line` is the batch's `fixup` line and `common` the clone's git common directory.
pub fn holds(common: &Path, line: &Value, id: &str) -> String {
    let name = line["ref"]
        .as_str()
        .map_or_else(|| format!("{REF}{id}"), str::to_owned);
    let base = line["base"].as_str().unwrap_or_default();
    let tip = git(common, &["rev-parse", "--verify", "-q", &name]).unwrap_or_default();
    let tip = tip.trim();
    let alive = "is its builder briefed and alive?";
    if base.is_empty() || tip == base {
        return format!("none on {name} yet - {alive}");
    }
    if tip.is_empty() {
        return format!("no ref {name} - {alive}");
    }
    let parents = git(common, &["rev-list", "--parents", "-n", "1", tip]).unwrap_or_default();
    let parents: Vec<&str> = parents.split_whitespace().skip(1).collect();
    if parents.first() == Some(&base) {
        return format!("{name} holds {}, ONE commit on the batch as carried: taken at the runner's next step (make lane-start where none runs).", short(tip));
    }
    let on_base = git(common, &["merge-base", "--is-ancestor", base, tip]).is_some();
    let why = if parents.len() > 1 {
        "a merge whose first parent is not".to_owned()
    } else if on_base {
        let count =
            git(common, &["rev-list", "--count", &format!("{base}..{tip}")]).unwrap_or_default();
        format!("{} commits on", count.trim())
    } else {
        "a commit not built on".to_owned()
    };
    let (tip, base) = (short(tip), short(base));
    format!("{name} holds {tip}, not taken: {why} the batch as carried ({base}), where the lane takes ONE whose parent is that commit - make it one commit on {base} and move the ref there.")
}

#[cfg(test)]
mod tests;
