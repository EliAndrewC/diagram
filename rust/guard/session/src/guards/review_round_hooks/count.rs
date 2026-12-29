// The plan round count behind `review-round-hooks`' cap on a plan review's rounds: how many MODE 4 rounds a task's plan blocks
// have had, read from the block reviews of the plan review's record (`features::review_record`).

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Value};

use super::{hit, re};
use karo_base::state::field;
use karo_records::features::review_record::{ALONE, ARBITER, RULE_ROUNDS, SETTLER, TEXT};

// A block key's task list: that of a heading (`### T05, T06 Approach`), or of a removed block's heading behind its marker
// (`(removed) ### T24 (...)`).
static LISTED: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(?:\(removed\) )?#{2,4}\s+((?:[ST]\d+[a-z]?,\s*)*[ST]\d+[a-z]?)\b"));
// The fields of a row that a count reads: of a block review, then of a verdict on a process rule.
const READ: [&str; 9] = [
    "blocks",
    "verdict",
    "declared",
    "task",
    "by",
    "answers_sha256",
    "blocked",
    ALONE,
    TEXT,
];

// A plan review's record as the round count reads it: the rows of `block_reviews` and of [`RULE_ROUNDS`], each with its fields of [`READ`]
// alone. The file grows to megabytes, most of it decisions and tasks that no count needs, so every other key and field is skipped and never made a value.
// The whole file is still read and checked as JSON. A file of another shape than its writer's is parsed whole, so that every
// count stays what the whole parse would give.
pub(super) fn block_reviews(path: &Path) -> Option<Value> {
    #[cfg(test)]
    READS.with(|n| n.set(n.get() + 1));
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<SlimDoc>(&text)
        .map(|s| json!({ "block_reviews": s.reviews, RULE_ROUNDS: s.rules }))
        .or_else(|_| serde_json::from_str::<Value>(&text))
        .ok()
}

#[cfg(test)]
thread_local! {
    // The reads of the plan review record on this thread, which a test counts.
    pub(crate) static READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// The rows of [`block_reviews`], as the file has them.
#[derive(Default)]
struct SlimDoc {
    reviews: Vec<Value>,
    rules: Vec<Value>,
}

// One row's fields of [`READ`], its others skipped.
struct SlimReview(Value);

// Which of the two a map is read as.
struct Slim<T>(std::marker::PhantomData<T>);

impl<'de> serde::de::Visitor<'de> for Slim<SlimDoc> {
    type Value = SlimDoc;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a plan review file")
    }
    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut m: A) -> Result<SlimDoc, A::Error> {
        let mut out = SlimDoc::default();
        while let Some(k) = m.next_key::<String>()? {
            let rows = match k.as_str() {
                "block_reviews" => &mut out.reviews,
                RULE_ROUNDS => &mut out.rules,
                _ => {
                    m.next_value::<serde::de::IgnoredAny>()?;
                    continue;
                }
            };
            let kept: Vec<SlimReview> = m.next_value()?;
            *rows = kept.into_iter().map(|r| r.0).collect();
        }
        Ok(out)
    }
}

impl<'de> serde::de::Visitor<'de> for Slim<SlimReview> {
    type Value = SlimReview;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a row of a review")
    }
    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut m: A) -> Result<SlimReview, A::Error> {
        let mut kept = serde_json::Map::new();
        while let Some(k) = m.next_key::<String>()? {
            if READ.contains(&k.as_str()) {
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
// The rounds `task`'s plan blocks have had: see [`rounds_in`].
#[cfg(test)]
pub(crate) fn plan_rounds(feature_dir: &Path, task: &str) -> u64 {
    rounds_in(
        block_reviews(&karo_records::features::review_record::path(feature_dir)).as_ref(),
        task,
        repair_of(feature_dir, task).as_deref(),
    )
}

// The heading of `task`'s newest repair section in the open plan of the feature directory `d`, its parts read too -
// `T295 repair r437`, the highest repair id under that task - or none. A repair of a ticked task writes its own section there,
// headed `### T<n> repair r<m> (<why>)` (`docs/instructions/builder/fix.md`), and is reviewed as its own subject.
pub(super) fn repair_of(d: &Path, task: &str) -> Option<String> {
    let heads = re(&format!(
        r"(?m)^#{{2,4}}\s+{} repair r(\d+)\b",
        fancy_regex::escape(task)
    ));
    let plan = karo_records::features::archive::plan_parts::full(d);
    heads
        .captures_iter(&plan)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1)?.as_str().parse::<u64>().ok())
        .max()
        .map(|n| format!("{task} repair r{n}"))
}

// A block review's block keys (its `blocks`' strings).
fn keys(r: &Value) -> Vec<&str> {
    r.get("blocks")
        .and_then(Value::as_array)
        .map(|b| b.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

// The rounds of `task`'s plan blocks in `doc`, the file that [`block_reviews`] read. It is the larger of two counts, each taken
// newest first and each stopping at a round of the task's unfilled stub:
//
// - Every review that names one of its blocks, back to their last CLEAR. A block review that names several tasks' sections (a
//   `make plan-delta` round, a plan-wide review) is a round of each, and its CLEAR ends the count of each.
// - The reviews of its own section - those whose every task-named block is the task's or its bundle's - back to the round
//   arbiter's accept, THROUGH a CLEAR, but for a CLEAR that no review gave ([`SETTLER`]). The cap is on the rounds of one subject, and a CLEAR is a round like any other: were it to
//   restart the count, a section rewritten after each CLEAR could be reviewed without end.
//
// A REPAIR (`repair` is its heading, [`repair_of`]) counts from its own start, the first review that names its heading. Counted
// with the settled rounds of its task's archived section, its first review would be held as past the cap.
pub(super) fn rounds_in(doc: Option<&Value>, task: &str, repair: Option<&str>) -> u64 {
    let rows = rows_of(doc, task, repair);
    u64::try_from(rows.own.len())
        .unwrap_or(0)
        .max(since_clear(&rows))
}

// The rounds of [`rounds_in`] since a CLEAR of the task's blocks: those that blocked in a row.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
pub(super) fn open_rounds(doc: Option<&Value>, task: &str, repair: Option<&str>) -> u64 {
    since_clear(&rows_of(doc, task, repair))
}

fn since_clear(rows: &Rows<'_>) -> u64 {
    let blocked = rows.named.iter();
    let blocked = blocked.take_while(|r| field(r, "verdict") != "CLEAR");
    u64::try_from(blocked.count()).unwrap_or(0)
}

// Whether the last of `task`'s own rounds judged a text that an earlier one had judged, another text between them: the section was
// changed and put back, a loop no further round ends. The digest is the row's [`TEXT`]; a row without one matches nothing.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
pub(super) fn text_back(doc: Option<&Value>, task: &str, repair: Option<&str>) -> bool {
    let own = rows_of(doc, task, repair).own;
    let mut texts = own.iter().map(|r| field(r, TEXT));
    let last = texts.next().unwrap_or_default();
    !last.is_empty() && texts.skip_while(|t| *t == last).any(|t| t == last)
}

// A task's rounds, newest first, back to one of its unfilled stub: every review that names one of its blocks, and those of its own
// section since the arbiter's accept.
#[derive(Default)]
struct Rows<'v> {
    named: Vec<&'v Value>,
    own: Vec<&'v Value>,
}

fn rows_of<'v>(doc: Option<&'v Value>, task: &str, repair: Option<&str>) -> Rows<'v> {
    let Some(doc) = doc else {
        return Rows::default();
    };
    // The task's own heading, or a bundle's heading that lists it: one review of the bundle is one round of each of its tasks.
    let head = re(&format!(
        r"^#{{2,4}}\s+(?:[ST]\d+[a-z]?,\s*)*{}\b",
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
    // A round of the task's unfilled stub (its first heading still `### <task> (<why: ...>)`, as `make task-add` writes it) is no
    // round of a section, so the count stops there as at a CLEAR. A stub rides in other tasks' reviews, and their BLOCKED rounds
    // are not its own.
    let stub = format!("### {task} {}", karo_os::plan_text::STUB_TITLE);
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
    let named: Vec<&Value> = reviews
        .iter()
        .rev()
        .filter(of_task)
        .take_while(|r| !unwritten(r))
        .collect();
    let own = named
        .iter()
        .take_while(|r| field(r, "declared") != ARBITER)
        .filter(|r| own(r) && field(r, "declared") != SETTLER)
        .copied()
        .collect();
    Rows { named, own }
}
