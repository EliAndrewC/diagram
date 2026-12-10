//! The plan round count (`review-round-hooks`' tripwire, CLAUDE.md's "a check's third round on one subject"): how many MODE 4 rounds a
//! task's plan blocks have had, read from `plan-review.json`'s block reviews; split from `review_round_hooks.rs` for file scale (467 T15).

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use super::{hit, re};
use crate::shared::state::field;

/// A block key's task list: a heading's (`### T05, T06 Approach`), or a removed block's under its marker (`(removed) ### T24 (...)`).
static LISTED: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:\(removed\) )?#{2,4}\s+((?:T\d+[a-z]?,\s*)*T\d+[a-z]?)\b"));
/// The arbiter's accept (`plan::record::arbiter_accept`), the row it writes declared so.
const ARBITER: &str = "round-arbiter";

/// `plan-review.json` as the round count reads it, `{"block_reviews": [{blocks, verdict}, ...]}`: every other key and field skipped, never
/// made a value (451 T493: the 4.7 MB file parsed whole was 40 ms of a plan review's dispatch, `block_reviews`' decisions and `tasks` most
/// of it). The whole file is still read and checked as JSON; a file of another shape than the writer's is parsed whole, so every count
/// stays the whole parse's.
pub(super) fn block_reviews(path: &Path) -> Option<Value> {
    #[cfg(test)]
    READS.with(|n| n.set(n.get() + 1));
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<SlimDoc>(&text)
        .map(|s| json!({ "block_reviews": s.0 }))
        .or_else(|_| serde_json::from_str::<Value>(&text))
        .ok()
}

#[cfg(test)]
thread_local! {
    /// The reads of `plan-review.json` on this thread, which a test counts (451 T497).
    pub(crate) static READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The block reviews of [`block_reviews`], each `{blocks, verdict, declared}` as the file has them.
struct SlimDoc(Vec<Value>);

/// One block review's `blocks`, `verdict` and `declared`, its other fields skipped.
struct SlimReview(Value);

/// Which of the two a map is read as.
struct Slim<T>(std::marker::PhantomData<T>);

impl<'de> serde::de::Visitor<'de> for Slim<SlimDoc> {
    type Value = SlimDoc;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a plan review file")
    }
    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut m: A) -> Result<SlimDoc, A::Error> {
        let mut reviews = Vec::new();
        while let Some(k) = m.next_key::<String>()? {
            if k == "block_reviews" {
                let kept: Vec<SlimReview> = m.next_value()?;
                reviews = kept.into_iter().map(|r| r.0).collect();
            } else {
                m.next_value::<serde::de::IgnoredAny>()?;
            }
        }
        Ok(SlimDoc(reviews))
    }
}

impl<'de> serde::de::Visitor<'de> for Slim<SlimReview> {
    type Value = SlimReview;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a block review")
    }
    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut m: A) -> Result<SlimReview, A::Error> {
        let mut kept = serde_json::Map::new();
        while let Some(k) = m.next_key::<String>()? {
            if k == "blocks" || k == "verdict" || k == "declared" {
                kept.insert(k, m.next_value()?);
            } else {
                m.next_value::<serde::de::IgnoredAny>()?;
            }
        }
        Ok(SlimReview(Value::Object(kept)))
    }
}

impl<'de> serde::Deserialize<'de> for SlimDoc {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_map(Slim::<Self>(std::marker::PhantomData))
    }
}

impl<'de> serde::Deserialize<'de> for SlimReview {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_map(Slim::<Self>(std::marker::PhantomData))
    }
}
/// The rounds `task`'s plan blocks have had: see [`rounds_in`].
#[cfg(test)]
pub(crate) fn plan_rounds(feature_dir: &Path, task: &str) -> u64 {
    rounds_in(
        block_reviews(&feature_dir.join("plan-review.json")).as_ref(),
        task,
        repair_of(feature_dir, task).as_deref(),
    )
}

/// The heading of `task`'s newest repair section in feature directory `d`'s open plan, its parts read too - `T295 repair r437`, the
/// highest repair id under that task - or none (477 T342). A repair of a ticked task writes its own section there, headed
/// `### T<n> repair r<m> (<why>)` (`scripts/container/builder/fix.md`), and is reviewed as its own subject.
pub(super) fn repair_of(d: &Path, task: &str) -> Option<String> {
    let heads = re(&format!(
        r"(?m)^#{{2,4}}\s+{} repair r(\d+)\b",
        fancy_regex::escape(task)
    ));
    let plan = l7r_shared::speckit::archive::plan_parts::full(d);
    heads
        .captures_iter(&plan)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1)?.as_str().parse::<u64>().ok())
        .max()
        .map(|n| format!("{task} repair r{n}"))
}

/// A block review's block keys (its `blocks`' strings).
fn keys(r: &Value) -> Vec<&str> {
    r.get("blocks")
        .and_then(Value::as_array)
        .map(|b| b.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// The rounds of `task`'s plan blocks in `doc`, the file [`block_reviews`] read (once a dispatch naming several tasks, 451 T497): the
/// larger of two counts, newest first, each stopping at a round of the task's unfilled stub.
///
/// - Every review naming one of its blocks, back to their last CLEAR: a block review naming several tasks' sections (a `make
///   plan-delta` round, a plan-wide review) is a round of each, and its CLEAR ends the count of each.
/// - Its own section's reviews - every task-named block in them is the task's (or its bundle's) - back to the round arbiter's
///   accept, THROUGH a CLEAR (467 T15): T87's section went five rounds on 2026-11-21, CLEAR, BLOCKED, CLEAR, CLEAR, CLEAR, rewritten
///   between them, and none was held because each CLEAR restarted the count; 25 of 451's 509 task sections went a third such round
///   unflagged (its plan-review.json before 462 took its open tasks, replayed row by row). A CLEAR is a round like any other: the
///   tripwire is the third round on one subject, whatever its blocks' digests.
///
/// A REPAIR (477 T342; `repair` its heading, [`repair_of`]) counts from its own start: only the reviews from the first naming its
/// heading, none before that. WHY: repair r437's first round of `### T295 repair r437` was held as round 3 for T295's two settled
/// rounds of its archived section (2026-12-10), and the round arbiter's accept stood in for a review no reviewer gave.
pub(super) fn rounds_in(doc: Option<&Value>, task: &str, repair: Option<&str>) -> u64 {
    let Some(doc) = doc else {
        return 0;
    };
    // the task's own heading, or a bundle's heading listing it (451 T141): one review of the bundle is one round of each of its tasks
    let head = re(&format!(
        r"^#{{2,4}}\s+(?:T\d+[a-z]?,\s*)*{}\b",
        fancy_regex::escape(task)
    ));
    let reviews = doc
        .get("block_reviews")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let reviews = match repair {
        Some(rep) => {
            let opens = re(&format!(r"^#{{2,4}}\s+{}\b", fancy_regex::escape(rep)));
            let first = reviews
                .iter()
                .position(|r| keys(r).iter().any(|s| hit(&opens, s)));
            first.map_or(&[][..], |i| &reviews[i..])
        }
        None => reviews,
    };
    let of_task = |r: &&Value| keys(r).iter().any(|s| hit(&head, s));
    // a round of the task's unfilled stub (its first heading `### <task> (<why: ...>)`, `make task-add`'s) is no round of a section:
    // the count stops there as at a CLEAR (451 T462: T448's stub rode in other tasks' bundles and its BLOCKED rounds tripped its cap)
    let stub = format!("### {task} {}", l7r_shared::plan_text::STUB_TITLE);
    let unwritten = |r: &Value| keys(r).iter().any(|s| *s == stub);
    let own = |r: &Value| {
        keys(r).iter().all(|s| {
            LISTED
                .captures(s)
                .ok()
                .flatten()
                .is_none_or(|c| c[1].split(',').any(|t| t.trim() == task))
        })
    };
    let named: Vec<&Value> = reviews.iter().rev().filter(of_task).collect();
    let since_clear = named
        .iter()
        .take_while(|r| field(r, "verdict") != "CLEAR" && !unwritten(r))
        .count();
    let own_rounds = named
        .iter()
        .take_while(|r| field(r, "declared") != ARBITER && !unwritten(r))
        .filter(|r| own(r))
        .count();
    u64::try_from(since_clear.max(own_rounds)).unwrap_or(0)
}
