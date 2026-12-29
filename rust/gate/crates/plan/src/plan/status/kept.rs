// THE RECORD READ AT THIS TREE'S TEXTS. The verdicts stand outside git in one record every tree writes (`features::review_record`), so the
// entry under a block's heading may be another tree's, on another text. For each block and task section of this plan the reader takes,
// where the entry there is on another text, the verdict on this one: from the entries kept beside it (`earlier`).
//
// A verdict carries the digest of the text it was given on, so a match is that text's own review, whoever's tree it was asked in. Nothing
// is written here.

use std::path::Path;

use karo_records::features::review_record::{earlier, path, KEYED};
use serde_json::Value;

use super::super::sections::{block_digest, blocks, digest, task_sections};
use super::text_of;

// `dir`'s record, its entries at the digests of its plan and its plan's archive; None where it has none, its text as it is where that is
// no JSON.
// PROCESS: PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree
pub(in super::super) fn reviewed(dir: &Path) -> Option<String> {
    let read = || {
        let own = karo_base::held::read(&path(dir));
        at_texts(own, || {
            let plan = super::super::once::text(&dir.join("plan.md"));
            [plan, super::super::once::plan_done(dir)]
        })
    };
    super::super::once::made("review text", dir, read)
        .as_ref()
        .clone()
}

// The same of a record's text, `own`. `texts`, the plan and its archive, are asked only where an entry has another to give way to.
pub(in super::super) fn at_texts(
    own: Option<String>,
    texts: impl FnOnce() -> [String; 2],
) -> Option<String> {
    let own = own?;
    let Ok(mut record) = serde_json::from_str::<Value>(&own) else {
        return Some(own);
    };
    if record.get("earlier").is_none() {
        return Some(own);
    }
    for text in texts() {
        for (key, body, _) in blocks(&text) {
            take(&mut record, KEYED[0], &key, || block_digest(&body));
        }
        for (task, section) in task_sections(&text) {
            take(&mut record, KEYED[1], &task, || digest(section.as_bytes()));
        }
    }
    Some(record.to_string())
}

// The entry on the text of digest `at` as `record[map][key]`, where the one there is on another text or there is none. The digest is made
// only where the record keeps an earlier entry of `key` to take: of some 2,000 blocks few have one.
fn take(record: &mut Value, (map, field): (&str, &str), key: &str, at: impl FnOnce() -> String) {
    if earlier(record, map, key).is_empty() {
        return;
    }
    let at = at();
    let on_it = |e: &&Value| text_of(e, field) == Some(at.as_str());
    let there = record.get(map).and_then(|m| m.get(key));
    if there.is_some_and(|e| on_it(&e)) {
        return;
    }
    if let Some(entry) = earlier(record, map, key).iter().find(on_it).cloned() {
        record[map][key] = entry;
    }
}

#[cfg(test)]
mod tests;
