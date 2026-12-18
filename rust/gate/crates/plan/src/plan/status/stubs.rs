// The changes to a plan after its CLEAR that a tool can judge, each a `make task-add` stub's leaving (489 T90): the block removed was
// the template, whose words decide nothing, and its task's own written section stands.
//
// WHY: of the 32 plan reviews a builder asked again after a CLEAR (2026-12-12 to 12-18, every one CLEAR), 5 were asked for nothing but
// a stub's removal - 477 T443's and 485 T122's second Approach heading, 477 T547's (twice) and 489 T03's first heading - 0.4 M tokens
// (`docs/records/measurements/2026-12-18/489-t90-reviews-after-clear/results.md`, which says what the other 27 changed).

use serde_json::{Map, Value};

use super::super::history::History;
use super::super::sections::{block_digest, heading_text, leading_tasks, REPEAT};
use super::super::template::stub_block;
use super::{earlier_text, text_of};

// A plan's block as [`super::blocks`] cuts it: heading, text, offset.
type Block = (String, String, usize);

// The one task a block's heading opens with, where its recorded text, judged CLEAR, was a block of that task's unfilled stub. A
// bundle's heading is no task's stub; a text neither kept nor in the history is not known to be one.
fn stub_owner(key: &str, entry: &Value, history: Option<&History>) -> Option<String> {
    let title = heading_text(key);
    let [task] = leading_tasks(&title)[..] else {
        return None;
    };
    let cleared = text_of(entry, "verdict") == Some("CLEAR");
    (cleared && stub_block(task, &earlier_text(entry, key, history)?)).then(|| task.to_owned())
}

// Whether the recorded block `key`, gone from the plan, was its task's unfilled stub while a block somebody wrote under the task's own
// heading stands in `kept` (the plan's blocks and plan-done.md's). With none standing the removal took the task's whole section, which
// is owed as any removal is.
pub(super) fn removed_beside_its_section(
    key: &str,
    entry: &Value,
    kept: &[&Block],
    history: Option<&History>,
) -> bool {
    stub_owner(key, entry, history).is_some_and(|task| {
        kept.iter().any(|(k, body, _)| {
            leading_tasks(&heading_text(k)).contains(&task.as_str()) && !stub_block(&task, body)
        })
    })
}

// The recorded CLEAR entry of block `key`'s text where a stub above it was removed: the plan keys a heading's second copy `<heading>#2`,
// so the written copy takes the stub's key once the stub is gone, its text unchanged. A first copy that was no stub is a decision
// replaced, and owed.
pub(super) fn copy_below(
    have: &Map<String, Value>,
    key: &str,
    body: &str,
    history: Option<&History>,
) -> Option<Value> {
    let sha = block_digest(body);
    let (_, entry) = have.iter().find(|(k, e)| {
        *k != key
            && REPEAT.replace(k, "") == key
            && text_of(e, "sha256") == Some(sha.as_str())
            && text_of(e, "verdict") == Some("CLEAR")
    })?;
    stub_owner(key, have.get(key)?, history)?;
    Some(entry.clone())
}

#[cfg(test)]
mod tests;
