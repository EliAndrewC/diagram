// THE RECORD READ AT THIS TREE'S TEXTS. The verdicts stand outside git in one record every tree writes (`features::review_record`), so the
// entry under a block's heading may be another tree's, on another text. For each block and task section of this plan the reader takes,
// where the entry there is on another text, the verdict on this one: from the entries kept beside it (`earlier`), else from the checked-in
// `plan-review.json`. That file is written no more; a tree handed out before the verdicts left git may still bring one in it.
//
// A verdict carries the digest of the text it was given on, so a match is that text's own review, whoever's tree it was asked in. Nothing
// is written here.

use std::path::Path;

use l7r_records::features::review_record::{earlier, path, KEYED};
use serde_json::{json, Value};

use super::super::sections::{block_digest, blocks, digest, task_sections};
use super::{text_of, RECORD};

// `dir`'s record, its entries at the digests of its plan and its plan's archive; None where it has none, its text as it is where that is
// no JSON.
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree
pub(in super::super) fn reviewed(dir: &Path) -> Option<String> {
    let own = l7r_base::held::read(&path(dir));
    let tree = l7r_base::held::read(&dir.join(RECORD));
    at_texts(own, tree, || {
        let plan = super::super::once::text(&dir.join("plan.md"));
        [plan, super::super::once::plan_done(dir)]
    })
}

// The same of a record's text outside git, `own`, and a checked-in one, `tree`, the latter alone where there is no other. `texts`, the plan
// and its archive, are asked only where an entry has another to give way to.
pub(in super::super) fn at_texts(
    own: Option<String>,
    tree: Option<String>,
    texts: impl FnOnce() -> [String; 2],
) -> Option<String> {
    let Some(own) = own else {
        return tree;
    };
    let Ok(mut record) = serde_json::from_str::<Value>(&own) else {
        return Some(own);
    };
    let tree: Value = tree
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    if tree.is_null() && record.get("earlier").is_none() {
        return Some(own);
    }
    for text in texts() {
        for (key, body, _) in blocks(&text) {
            take(&mut record, &tree, KEYED[0], &key, &block_digest(&body));
        }
        for (task, section) in task_sections(&text) {
            take(
                &mut record,
                &tree,
                KEYED[1],
                &task,
                &digest(section.as_bytes()),
            );
        }
    }
    close_outs(&mut record, &tree);
    Some(record.to_string())
}

// The entry on the text of digest `at` as `record[map][key]`, where the one there is on another text or there is none.
fn take(record: &mut Value, tree: &Value, (map, field): (&str, &str), key: &str, at: &str) {
    let on_it = |e: &&Value| text_of(e, field) == Some(at);
    let of = |v: &Value| v.get(map).and_then(|m| m.get(key)).cloned();
    if of(record).as_ref().is_some_and(|e| on_it(&e)) {
        return;
    }
    let kept = earlier(record, map, key).iter().find(on_it).cloned();
    if let Some(entry) = kept.or_else(|| of(tree).filter(|e| on_it(&e))) {
        put(record, map, key, entry);
    }
}

fn put(record: &mut Value, map: &str, key: &str, entry: Value) {
    if !record.get(map).is_some_and(Value::is_object) {
        record[map] = json!({});
    }
    record[map][key] = entry;
}

// A procedure task's close-out row the checked-in record alone holds: it is a verdict on no text, so no digest finds it.
fn close_outs(record: &mut Value, tree: &Value) {
    let rows = tree.get("tasks").and_then(Value::as_object);
    for (task, row) in rows.into_iter().flatten() {
        let closes = text_of(row, "as") == Some(super::super::procedure::AS);
        if closes && record.get("tasks").and_then(|t| t.get(task)).is_none() {
            put(record, "tasks", task, row.clone());
        }
    }
}

#[cfg(test)]
mod tests;
