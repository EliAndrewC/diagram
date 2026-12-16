// A plan review record's merge (feature 451 T256): git's merge driver for `specs/*/plan-review.json`, so two worktrees' tasks carried
// into one clone keep both sides' verdicts with no hand merge. Every carry-over in the parallel trials (2026-11-25) conflicted there.
// `.gitattributes` names the driver; `scripts/sync-with-main.sh` defines it in the clone's git config (a driver is local config).
//
// The merge is three-way against the base (451 T256-D2): the top level and the `blocks` and `tasks` maps key by key, each entry WHOLE,
// never field by field - one side's digest beside the other's verdict could read CLEAR on a text nobody cleared. Both sides changing one
// key: the later `reviewed` day wins, a tie the incoming side's; each entry carries its digest, so a wrong pick only owes a review again.
// BUT FIRST THE TEXT THERE (451 T495): where the merged plan.md is known - `make carry` merges it before the record - an entry whose
// digest that plan holds for its key wins over one whose digest it does not, since the text a reviewer judged is the text there.
// WHY: T310's carry (cec429b447) replaced the clone's CLEAR on T475's filled Approach with the pool tree's same-day verdict on its
// unfilled stub, the tie going to the incoming side, and the orphaned block then refused a landing's ticks (451 T487). git's own
// driver (`merge-record %O %A %B`) is given no merged plan - mid-merge the work tree holds ours' (probed 2026-11-27, git 2.53) - so
// there the day rule stands; the carry runs its pick with that driver failing, so the record reaches the in-process merge.
// THE CARRIED COMMIT'S OWN ENTRIES ALONE ARE ITS SIDE'S (461 T147): where the carry also knows the plan.md of the carried commit and
// of its parent, and the tasks it was handed in for ([`Carried`]), a `blocks` or `tasks` key that is not the commit's own takes the
// clone's side whole - its entry, or its having none (an entry the clone lacks is kept only where the merged plan holds its digest:
// a verdict on the text there). Its own ([`Own`]): its tasks' sections and headings, and every block and section whose text its plan
// changed against its parent's - a stub it filled, filed or removed, a decision it amended. WHY: a plan review in a pool tree writes
// an entry for every block it read, other tasks' unfilled stubs among them, and main meanwhile fills those stubs under new headings,
// lands them and archives them. On 2026-11-28 the stub entries of 461 T94 and T107 rode in on T126's hand-in (7d2dff5b3f onto
// 9e9c7051ff) and on T101's done commit carried by the lane (8ebe07a70c onto 5a9b463df7, batch 461-16): `### T94 (<why...>)`, which
// neither the base nor main held, was kept as the incoming side's addition, and `### T94 Approach (checklist part A)` went to the
// incoming side on the same-day tie, the merged plan holding neither digest (T94 archived) - and the first pass refused both as
// `(removed)` blocks, stopping the lane. plan.md itself merged right both times (`carry/sections.rs` dropped the stub main archived).
// `block_reviews` is an append-only log (T256-D3): ours, then theirs' rows the base and ours lack, each side's order kept (the
// review-round guard counts a task's trailing rows).
// A PROCEDURE TASK'S CLOSE-OUT ROW (485 T174, [`close_out`]): a `tasks` entry `"as": "procedure"` stands over the other side's entry
// for its task and is kept where the carried commit adds it, whatever the plan holds - it is a verdict on no text.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use l7r_shared::plan_text::leading_tasks;
use serde_json::{Map, Value};

use super::pretty;
use super::sections::{digests, heading_text};

// The maps merged key by key; any other value is merged whole.
const KEYED: [&str; 2] = ["blocks", "tasks"];

// An entry's day, or a close-out row's `recorded` time ([`closed_out`]).
fn reviewed(v: &Value) -> &str {
    v.get("reviewed")
        .or_else(|| v.get("recorded"))
        .and_then(Value::as_str)
        .unwrap_or("")
}

// Whether `v` is a procedure task's close-out row (`"as": "procedure"`, `procedure/close.rs`'s `recorded`).
fn closed_out(v: Option<&Value>) -> bool {
    v.is_some_and(|v| v.get("as").and_then(Value::as_str) == Some(super::procedure::AS))
}

// A `tasks` key where either side holds a close-out row (485 T174): a verdict on no text, so it carries no digest a plan could
// hold and no `reviewed` day, and the rules for a reviewed section lost it. Both sides holding an entry, the close-out stands over
// any other, and of two the later `recorded` ([`whole`]); one side lacking the key, [`whole`] - an addition kept, the removal of an
// unchanged entry (`make archive-split`'s cut, 462 T545) held. WHY: 485 T136's row, written by 3ea992d338, was dropped when the
// commit was replayed onto `staging` (a03f5598ca; no ref named T136 and its plan was unchanged, so the row was not the commit's
// own and the merged plan held no digest of it), and lost again after its first restore - every later 485 tick and batch held
// until a third hand restore (9567d9abed).
fn close_out(base: Option<&Value>, ours: Option<&Value>, theirs: Option<&Value>) -> Option<Value> {
    match (ours, theirs) {
        (Some(o), Some(t)) if closed_out(ours) != closed_out(theirs) => {
            Some(if closed_out(ours) { o } else { t }.clone())
        }
        _ => whole(base, ours, theirs, None),
    }
}

// The digests the merged plan holds, by the record's map: `blocks` by each block's (`sha256`), `tasks` by each section's
// (`section_sha256`).
#[derive(Default)]
struct Held {
    blocks: HashMap<String, String>,
    tasks: HashMap<String, String>,
}

impl Held {
    fn of(plan: &str) -> Self {
        let (blocks, tasks) = digests::of(plan);
        let keyed =
            |v: Vec<(String, String, String)>| v.into_iter().map(|(k, d, _)| (k, d)).collect();
        Self {
            blocks: keyed(blocks),
            tasks: keyed(tasks),
        }
    }

    // The field an entry of `map` keeps its digest in, and the digest the plan holds for `key`.
    fn at(&self, map: &str, key: &str) -> Option<(&'static str, &str)> {
        match map {
            "blocks" => self.blocks.get(key).map(|d| ("sha256", d.as_str())),
            "tasks" => self.tasks.get(key).map(|d| ("section_sha256", d.as_str())),
            _ => None,
        }
    }
}

// What a carry knows beside the record (461 T147): the merged plan.md, the carried commit's and its parent's, and the tasks the
// commit was handed in for (`T101`; none where no ref names them).
pub struct Carried<'a> {
    pub plan: &'a str,
    pub base: &'a str,
    pub theirs: &'a str,
    pub tasks: &'a [String],
}

// The record's keys that are the carried commit's OWN (461 T147), by the record's map.
#[derive(Default)]
struct Own {
    blocks: HashSet<String>,
    tasks: HashSet<String>,
}

impl Own {
    // The named tasks, each block their heading leads or their own section holds (never one whose heading only mentions them), and every block and task section whose text the
    // commit's plan changed, added or removed against its parent's.
    fn of(carried: &Carried) -> Self {
        let (base_blocks, base_tasks) = digests::of(carried.base);
        let (their_blocks, their_tasks) = digests::of(carried.theirs);
        let changed = |was: &[(String, String, String)], now: &[(String, String, String)]| {
            let digest = |side: &[(String, String, String)], key: &str| {
                side.iter().find(|e| e.0 == key).map(|e| e.1.clone())
            };
            was.iter()
                .chain(now)
                .filter(|e| digest(was, &e.0) != digest(now, &e.0))
                .map(|e| e.0.clone())
                .collect::<HashSet<String>>()
        };
        let named = |t: &str| carried.tasks.iter().any(|n| n == t);
        let mut blocks = changed(&base_blocks, &their_blocks);
        for (key, _, text) in base_blocks.iter().chain(&their_blocks) {
            let leads = leading_tasks(&heading_text(key)).into_iter().any(named);
            // a section that opens with the task's own heading: one whose heading only mentions it is another's (451 T180)
            let opens = |t: &str, section: &str| {
                let head = heading_text(section.lines().next().unwrap_or_default());
                leading_tasks(&head).contains(&t)
            };
            let inside = !text.trim().is_empty()
                && their_tasks.iter().any(|(t, _, section)| {
                    named(t) && opens(t, section) && section.contains(text.as_str())
                });
            if leads || inside {
                blocks.insert(key.clone());
            }
        }
        let mut tasks = changed(&base_tasks, &their_tasks);
        tasks.extend(carried.tasks.iter().cloned());
        Self { blocks, tasks }
    }

    fn has(&self, map: &str, key: &str) -> bool {
        match map {
            "blocks" => self.blocks.contains(key),
            _ => self.tasks.contains(key),
        }
    }
}

// A key that is not the carried commit's own (461 T147): the clone's entry or, where it has none, theirs only where the merged
// plan holds its digest.
fn theirs_aside(
    ours: Option<&Value>,
    theirs: Option<&Value>,
    held: Option<(&str, &str)>,
) -> Option<Value> {
    let holds =
        |v: &&Value| held.is_some_and(|(field, d)| v.get(field).and_then(Value::as_str) == Some(d));
    ours.or(theirs.filter(holds)).cloned()
}

// One value merged whole: where the two sides differ and the plan holds one's digest and not the other's, that one; else an
// unchanged side takes the other's; both changed, the later `reviewed` wins, a tie theirs.
fn whole(
    base: Option<&Value>,
    ours: Option<&Value>,
    theirs: Option<&Value>,
    held: Option<(&str, &str)>,
) -> Option<Value> {
    let holds =
        |v: &Value| held.is_some_and(|(field, d)| v.get(field).and_then(Value::as_str) == Some(d));
    match (ours, theirs) {
        (o, t) if o == t => o.cloned(),
        (Some(o), Some(t)) if holds(o) != holds(t) => Some(if holds(o) { o } else { t }.clone()),
        (o, t) if o == base => t.cloned(),
        (o, t) if t == base => o.cloned(),
        // one side removed it and the other changed it: the changed entry is a newer verdict
        (None, t) => t.cloned(),
        (o, None) => o.cloned(),
        (Some(o), Some(t)) => Some(if reviewed(o) > reviewed(t) { o } else { t }.clone()),
    }
}

// Ours, but a base row theirs dropped, then each of theirs' rows that neither the base nor ours holds. WHY the drop (462 T545):
// `make archive-split` moves a closed task's rounds out of the record, so a side still holding the base's row unchanged is not a
// newer round - kept, it came back from a pre-split tree carried as ours; a map entry already merges so (`whole`).
fn rows(base: Option<&Value>, ours: Option<&Value>, theirs: Option<&Value>) -> Value {
    let list = |v: Option<&Value>| v.and_then(Value::as_array).cloned().unwrap_or_default();
    let (base, theirs_rows) = (list(base), list(theirs));
    let mut out: Vec<Value> = list(ours)
        .into_iter()
        .filter(|r| !base.contains(r) || theirs_rows.contains(r))
        .collect();
    for row in theirs_rows {
        if !base.contains(&row) && !out.contains(&row) {
            out.push(row);
        }
    }
    Value::Array(out)
}

fn keyed(
    base: Option<&Value>,
    ours: Option<&Value>,
    theirs: Option<&Value>,
    map: Option<&str>,
    held: &Held,
    own: Option<&Own>,
) -> Option<Value> {
    let (Some(o), Some(t)) = (
        ours.and_then(Value::as_object),
        theirs.and_then(Value::as_object),
    ) else {
        return whole(base, ours, theirs, None);
    };
    let empty = Map::new();
    let b = base.and_then(Value::as_object).unwrap_or(&empty);
    let mut out = Map::new();
    for key in o.keys().chain(t.keys().filter(|k| !o.contains_key(*k))) {
        let (bv, ov, tv) = (b.get(key), o.get(key), t.get(key));
        let merged = match (map, key.as_str()) {
            (None, "block_reviews") => Some(rows(bv, ov, tv)),
            (None, name) if KEYED.contains(&name) => keyed(bv, ov, tv, Some(name), held, own),
            (None, _) => whole(bv, ov, tv, None),
            (Some("tasks"), _) if closed_out(ov) || closed_out(tv) => close_out(bv, ov, tv),
            (Some(within), name) if own.is_some_and(|own| !own.has(within, name)) => {
                theirs_aside(ov, tv, held.at(within, name))
            }
            (Some(within), name) => whole(bv, ov, tv, held.at(within, name)),
        };
        if let Some(v) = merged {
            out.insert(key.clone(), v);
        }
    }
    Some(Value::Object(out))
}

// The three records merged, beside the merged plan where it is known - `plan`, or `carried`'s, which also tells the carried
// commit's own keys from the rest (461 T147); the error names the side that is not JSON.
pub(super) fn merge_beside(
    base: &str,
    ours: &str,
    theirs: &str,
    plan: Option<&str>,
    carried: Option<&Carried>,
) -> Result<Value, &'static str> {
    let parse = |text: &str, side| {
        if text.trim().is_empty() {
            return Ok(Value::Object(Map::new()));
        }
        serde_json::from_str::<Value>(text).map_err(|_| side)
    };
    let (b, o, t) = (
        parse(base, "the base")?,
        parse(ours, "ours")?,
        parse(theirs, "theirs")?,
    );
    let held = carried
        .map(|c| c.plan)
        .or(plan)
        .map(Held::of)
        .unwrap_or_default();
    let own = carried.map(Own::of);
    Ok(keyed(Some(&b), Some(&o), Some(&t), None, &held, own.as_ref()).unwrap_or_default())
}

// `l7r-gate plan merge-record %O %A %B`: the merge written to `%A`, git's contract; exit 1 leaves `%A` as it was, unmerged; `plan`
// is none there. Asked in process by `make carry` (the `land` crate's `carry.rs`, 451 T292) with the merged plan.md's text (451 T495).
#[must_use]
pub fn merge_files(base: &Path, ours: &Path, theirs: &Path, plan: Option<&str>) -> crate::Reply {
    merge_carried(base, ours, theirs, plan, None)
}

// [`merge_files`] as a carry asks it where it knows the carried commit's plan and its parent's (461 T147): `carried`'s merged plan
// stands for `plan`.
#[must_use]
pub fn merge_carried(
    base: &Path,
    ours: &Path,
    theirs: &Path,
    plan: Option<&str>,
    carried: Option<&Carried>,
) -> crate::Reply {
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    match merge_beside(&read(base), &read(ours), &read(theirs), plan, carried) {
        Ok(v) => match std::fs::write(ours, pretty(&v)) {
            Ok(()) => super::said(String::new()),
            Err(e) => super::fail(format!("plan merge-record: cannot write {}: {e}\n", ours.display()), 1),
        },
        Err(side) => super::fail(
            format!("plan merge-record: {side} of plan-review.json is not JSON, so it is left to a hand merge: keep both sides' entries under `blocks` and `tasks` and both sides' `block_reviews` rows, then `git add` it (451 T256)\n"),
            1,
        ),
    }
}

#[cfg(test)]
mod tests;
