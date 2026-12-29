// Which blocks of a plan a review still owes, and what a feature owes before a tick. A review of a plan keeps a verdict per block, and only
// a block added or changed since its CLEAR verdict is owed: with one verdict for the whole plan, an edit anywhere would send every earlier
// decision to be judged again.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{json, Map, Value};

use super::history::History;
use super::sections::{
    below_heading, block_digest, blocks, decides_nothing, digest, heading_text,
    lands_open_appended, leading_task, leading_tasks, quiet_out, repointed, stem, strip_archive,
    task_sections, typo_only, Splits, PART_B,
};

mod kept;
mod places;
mod scope;
mod stubs;
mod unbegun;
pub(super) use kept::{at_texts, reviewed};
use places::Places;
use scope::cited_scope;
pub(super) use scope::{push_scope, rewritten_scope, scope_of, Scope};
use unbegun::Unbegun;

// Whether `review` holds nothing past its feature's name, as a filing opened the checked-in record: judged as a missing one is.
pub(super) fn only_opened(review: &Value) -> bool {
    review
        .as_object()
        .is_some_and(|r| r.len() == 1 && r.contains_key("feature"))
}
pub(super) const REMOVED: &str = "(removed) ";
const HOW: &str = "dispatch `spec-fidelity` in its PLAN REVIEW mode with request.md, spec.md and plan.md, then record its JSON: make plan-verdict F=<feature> FILE=<json> AS=spec-fidelity";

pub(super) fn text_of<'v>(value: &'v Value, key: &str) -> Option<&'v str> {
    value.get(key).and_then(Value::as_str)
}

// The digest `entry` records, as text; None where it is missing or empty.
fn sha_of(entry: &Value) -> Option<String> {
    entry
        .get("sha256")
        .filter(|v| truthy(v))
        .map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_owned))
}

fn truthy(value: &Value) -> bool {
    !matches!(value, Value::Null | Value::Bool(false))
        && value != ""
        && value != 0
        && value.as_array().is_none_or(|a| !a.is_empty())
}

// The block's earlier text: as the record kept it, or from the plan's history at its recorded digest.
fn earlier_text(entry: &Value, key: &str, history: Option<&History>) -> Option<String> {
    if let Some(kept) = text_of(entry, "text").filter(|t| !t.is_empty()) {
        return Some(kept.to_owned());
    }
    history?.block(key, &sha_of(entry)?)
}

// Whether the task's section carries a CLEAR decision verdict that still matches it, a typo aside.
pub(super) fn task_current(
    review: &Value,
    plan: &str,
    task: &str,
    history: Option<&History>,
) -> bool {
    task_sections(plan).get(task).is_some_and(|section| {
        section_current(
            review,
            plan,
            task,
            section,
            history,
            &splits_of(plan, history),
        )
    })
}

// The splits of `plan` and the archive beside it, read where `history` says the plan stands.
pub(super) fn splits_of<'p>(plan: &'p str, history: Option<&'p History>) -> Splits<'p> {
    Splits::of(move || {
        let done = history
            .and_then(|h| h.path().parent().map(super::once::plan_done))
            .unwrap_or_default();
        format!("{plan}{done}")
    })
}

// [`task_current`] of `task`'s `section`, as [`task_sections`] cut it from `plan`, so that a caller judging many sections parses them once.
pub(super) fn section_current(
    review: &Value,
    plan: &str,
    task: &str,
    section: &str,
    history: Option<&History>,
    splits: &Splits<'_>,
) -> bool {
    let empty = json!({});
    let entry = review
        .get("tasks")
        .and_then(|t| t.get(task))
        .unwrap_or(&empty);
    if text_of(entry, "verdict") != Some("CLEAR") {
        return false;
    }
    let recorded = text_of(entry, "section_sha256").unwrap_or("");
    if recorded == digest(section.as_bytes()) {
        return true;
    }
    let kept = text_of(entry, "section_text")
        .filter(|t| !t.is_empty())
        .map(str::to_owned);
    let Some(earlier) = kept.or_else(|| history?.section(task, recorded)) else {
        return false;
    };
    // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.later_answers_void_nothing
    let earlier = strip_archive(&earlier);
    let section = super::questions::with_later(&earlier, &strip_archive(section));
    let earlier = stubs::less_gone_lines(&earlier, &section);
    let (was, now) = (quiet_out(&earlier, plan), quiet_out(&section, plan));
    typo_only(&was, &now) || typo_only(&repointed(&was, &now, task, splits), &now)
}

// `{key: {sha256, verdict}}` the record holds: its `blocks`, or, for an older record that keeps the whole plan's text and one verdict on
// it, that verdict on each block.
pub(super) fn reviewed_blocks(review: &Value) -> Map<String, Value> {
    if let Some(have) = review.get("blocks").and_then(Value::as_object) {
        return have.clone();
    }
    let Some(text) = text_of(review, "plan_text") else {
        return Map::new();
    };
    let verdict = review.get("verdict").cloned().unwrap_or(Value::Null);
    blocks(text)
        .into_iter()
        .map(|(k, body, _)| {
            (
                k,
                json!({"sha256": block_digest(&body), "verdict": verdict, "text": body}),
            )
        })
        .collect()
}

// The recorded entries under their headings' stems, each heading's stem taken once.
type Stems<'v> = BTreeMap<String, Vec<(&'v String, &'v Value)>>;

fn stems(have: &Map<String, Value>) -> Stems<'_> {
    let mut found = Stems::new();
    for (key, entry) in have.iter().filter(|(_, e)| e.is_object()) {
        found.entry(stem(key)).or_default().push((key, entry));
    }
    found
}

// The recorded entry this block, of a heading the record lacks, was moved from: a recorded heading of the same stem, with the same text
// below its heading line.
fn moved_from(
    recorded: &Stems<'_>,
    key: &str,
    body: &str,
    history: Option<&History>,
) -> Option<Value> {
    recorded.get(&stem(key))?.iter().find_map(|(k, e)| {
        let earlier = earlier_text(e, k, history)?;
        (below_heading(&earlier) == below_heading(body)).then(|| {
            let mut moved = (*e).clone();
            moved["moved"] = json!(true);
            moved
        })
    })
}

fn inside((lo, hi): (usize, usize), at: usize) -> bool {
    lo <= at && at < hi
}

// (the blocks owed a review, the blocks BLOCKED): every block, judged against the record's verdict at its digest, a typo-scale change
// aside, but those inside a section with its own current verdict (`ruled`), those of a section that owes no plan review
// ([`super::checklist::unreviewed`]) and those that decide nothing. A recorded block plan.md no longer has can be owed too, as
// `(removed) <key>` ([`removed_blocks`]).
pub(super) fn block_status(
    review: &Value,
    plan: &str,
    ruled: &BTreeSet<String>,
    history: Option<&History>,
    done: &str,
) -> (Vec<String>, Vec<String>) {
    let splits = Splits::of(|| format!("{plan}{done}"));
    let layout = Layout::of(review, plan, &task_sections(plan), done);
    let ruled = |t: &str| ruled.contains(t);
    block_status_of(plan, &layout, &ruled, history, done, &splits, &|_| true)
}

// [`block_status`] over the blocks `wanted` names alone (a removed one as `(removed) <key>`), the plan and its record read once into
// `layout` by its caller; `ruled` is asked of the tasks whose sections hold such a block, and of no other.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
fn block_status_of(
    plan: &str,
    layout: &Layout,
    ruled: &dyn Fn(&str) -> bool,
    history: Option<&History>,
    done: &str,
    splits: &Splits<'_>,
    wanted: &dyn Fn(&str) -> bool,
) -> (Vec<String>, Vec<String>) {
    let have = &layout.have;
    let (mut owed, mut blocked) = (Vec::new(), Vec::new());
    let empty = json!({});
    let recorded = std::cell::OnceCell::new();
    for (key, body, at) in layout.blocks.iter().filter(|(k, ..)| wanted(k)) {
        #[cfg(test)]
        BLOCKS.with(|n| n.set(n.get() + 1));
        let part_b = PART_B.is_match(key).unwrap_or(false);
        let holding = || layout.spans.iter().filter(|(.., s)| inside(*s, *at));
        if holding().any(|(t, ..)| ruled(t))
            || (!part_b
                && holding().any(|(.., (lo, hi))| super::checklist::unreviewed(&plan[*lo..*hi])))
            || (key == "preamble" && strip_archive(body).trim().is_empty())
            || decides_nothing(key, body, plan, done)
        {
            continue;
        }
        let moved = if have.contains_key(key) {
            stubs::copy_below(have, key, body, history)
        } else {
            moved_from(recorded.get_or_init(|| stems(have)), key, body, history)
        };
        let entry = moved.as_ref().or(have.get(key)).unwrap_or(&empty);
        if text_of(entry, "sha256") != Some(block_digest(body).as_str())
            && entry.get("moved").is_none()
        {
            let earlier = earlier_text(entry, key, history);
            let was = strip_archive(earlier.as_deref().unwrap_or(""));
            let current =
                strip_archive(&lands_open_appended(earlier.as_deref().unwrap_or(""), body));
            // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.later_answers_void_nothing
            let current = super::questions::with_later(&was, &current);
            let was = stubs::less_gone_lines(&was, &current);
            let title = heading_text(key);
            let own = leading_task(&title);
            let forgiven = earlier.is_some()
                && (typo_only(&was, &current)
                    || own.is_some_and(|t| {
                        typo_only(&repointed(&was, &current, t, splits), &current)
                    }));
            if !forgiven {
                owed.push(key.clone());
                continue;
            }
        }
        match text_of(entry, "verdict") {
            Some("BLOCKED") => blocked.push(key.clone()),
            Some("CLEAR") => {}
            _ => owed.push(key.clone()),
        }
    }
    owed.extend(removed_blocks(layout, history, done, wanted));
    (owed, blocked)
}

// The tasks whose own blocks are, every one, a block of the task's unfilled `make task-add` stub ([`super::template::stub_block`]):
// sections nobody has written. A bundle's heading is no task's stub, and one block written makes the whole section written.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
#[must_use]
pub fn unwritten(plan: &str) -> BTreeSet<String> {
    let mut own: BTreeMap<String, bool> = BTreeMap::new();
    for (key, body, _) in blocks(plan) {
        let title = heading_text(&key);
        if let [task] = leading_tasks(&title)[..] {
            let stub = super::template::stub_block(task, &body);
            *own.entry(task.to_owned()).or_insert(true) &= stub;
        }
    }
    own.into_iter()
        .filter(|(_, s)| *s)
        .map(|(t, _)| t)
        .collect()
}

// `keys` without the blocks of an unwritten section ([`unwritten`]) but those of `kept`'s tasks. A stub decides nothing until it is
// written, so a reviewer handed one spends a round on nothing; the tick of its own task still owes it (`kept`).
pub(super) fn written_only(keys: Vec<String>, plan: &str, kept: &BTreeSet<String>) -> Vec<String> {
    // nothing to leave out: the plan is not read for it
    let other =
        |k: &String| matches!(leading_tasks(&heading_text(k))[..], [t] if !kept.contains(t));
    if !keys.iter().any(other) {
        return keys;
    }
    let blank = unwritten(plan);
    if blank.is_empty() {
        return keys;
    }
    keys.into_iter()
        .filter(|key| {
            let title = heading_text(key);
            !matches!(&leading_tasks(&title)[..], [t] if blank.contains(*t) && !kept.contains(*t))
        })
        .collect()
}

// Each recorded block plan.md no longer has and the archive does not hold, as `(removed) <key>`: an archived block is judged as a live one
// is, and a block whose heading alone was re-dated is the same block. The unfilled stub of a task closed withdrawn or built inside
// another's is owed here and excused by the scope, [`in_scope`]. A stub removed beside its task's written section is owed by nobody
// ([`stubs`]).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
fn removed_blocks(
    layout: &Layout,
    history: Option<&History>,
    done: &str,
    wanted: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    let now_blocks = &layout.blocks;
    let gone: Vec<(&String, &Value)> = layout
        .have
        .iter()
        .filter(|(k, e)| *k != "preamble" && e.is_object() && !layout.offsets.contains_key(*k))
        .filter(|(k, _)| wanted(&format!("{REMOVED}{k}")))
        .collect();
    let mut owed = Vec::new();
    // none to look for: the archive is not read for it
    if gone.is_empty() {
        return owed;
    }
    let done_blocks = if done.is_empty() {
        Vec::new()
    } else {
        blocks(done)
    };
    let archived: BTreeSet<String> = done_blocks
        .iter()
        .map(|(_, b, _)| block_digest(b))
        .collect();
    let done_text: BTreeMap<&str, &str> = done_blocks
        .iter()
        .map(|(k, b, _)| (k.as_str(), b.as_str()))
        .collect();
    let live: BTreeSet<(String, String)> = now_blocks
        .iter()
        .chain(&done_blocks)
        .map(|(k, b, _)| (stem(k), below_heading(b)))
        .collect();
    let kept: Vec<&(String, String, usize)> = now_blocks.iter().chain(&done_blocks).collect();
    for (key, entry) in gone {
        let sha = text_of(entry, "sha256").unwrap_or("");
        if !sha.is_empty() && archived.contains(sha) {
            continue;
        }
        let earlier = earlier_text(entry, key, history);
        if let Some(text) = &earlier {
            if live.contains(&(stem(key), below_heading(text))) {
                continue;
            }
            if done_text
                .get(key.as_str())
                .is_some_and(|d| kept_across(&strip_archive(text), &strip_archive(d)))
            {
                continue;
            }
        }
        if !stubs::removed_beside_its_section(key, entry, &kept, history) {
            owed.push(format!("{REMOVED}{key}"));
        }
    }
    owed
}

// (rule, reason) when a feature owes a plan review, from the plan's bytes and the record's text.
pub(super) fn judge(
    plan: Option<&[u8]>,
    review_text: Option<&str>,
    history: Option<&History>,
    done: &str,
) -> Option<(&'static str, String)> {
    judge_in(plan, review_text, history, done, None)
}

// [`owed`] for a tick of `asked` alone: the sections of `asked` and what they cite ([`cited_scope`]).
pub(super) fn owed_for(spec_dir: &Path, asked: &[&str]) -> Option<(&'static str, String)> {
    held_for(spec_dir, asked).map(|(rule, reason, _)| (rule, reason))
}

// [`owed_for`] with the blocks the judgment listed ([`judge_held`]), which an honored escape's record carries.
pub(super) fn held_for(spec_dir: &Path, asked: &[&str]) -> Option<Held> {
    tick_held(spec_dir, asked, None)
}

// The part of a tick's plan judgment that no task changes - the plan, its review record and plan-done.md read and parsed ([`Base`]) - kept
// for every tick asked through it. WHY: a landing's first pass (`tick::checks` in the `task_tick` crate) asks once for each of its tasks,
// and reading a 1 MB plan.md whole each time is seconds. One is made for one `checks` call, which writes nothing the judgment reads, and
// dropped with it; a tick that writes (the tick itself, its archive) asks without one, so a judgment never outlives the files it read.
#[derive(Default)]
pub struct Shared(std::cell::OnceCell<Base>);

// [`held_for`], what no task changes taken from `shared` where one is given and made there on its first ask. The blocks of a tick's scope
// ([`cited_scope`]) are judged and no other: what the rest of the plan owes is `make plan-delta`'s to say. WHY: every open standalone
// task's section stands in one plan, and judging some 700 of them to answer for one was most of a tick's time (S2101).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_scope`
pub(super) fn tick_held(spec_dir: &Path, asked: &[&str], shared: Option<&Shared>) -> Option<Held> {
    let plan_path = spec_dir.join("plan.md");
    let history = History::new(&plan_path, "HEAD");
    let judged = || read_base(spec_dir, false);
    let owned;
    let base = if let Some(s) = shared {
        s.0.get_or_init(judged)
    } else {
        owned = judged();
        &owned
    };
    let tasks = karo_records::features::tasks::joined(
        // tasks.md's lines and the tasks that are files
        &super::once::tasks(spec_dir),
        &super::once::tasks_done(spec_dir),
    );
    // a plan or record missing is held whatever the scope ([`finish`])
    let Base::Judged { text, sections, .. } = base else {
        return finish(base, Some(&history), None);
    };
    let name = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    let number = name.split('-').next().unwrap_or_default();
    let mut scope = cited_scope(&tasks, asked, text, sections, number);
    scope.procedures =
        super::procedure::replacing(&super::procedure::root_of(spec_dir), &tasks, number);
    finish(base, Some(&history), Some(&scope))
}

// What [`in_scope`] reads of a plan and its record whatever the scope: the recorded blocks, each task section's place and whether it is its
// task's own (its first heading opens with the id) or a heading that only names it, the plan's blocks, each one's offset, and the tasks
// plan-done.md holds a heading of.
pub(super) struct Layout {
    have: Map<String, Value>,
    spans: Vec<(String, bool, (usize, usize))>,
    blocks: Vec<(String, String, usize)>,
    offsets: BTreeMap<String, usize>,
    archived: BTreeSet<String>,
}

impl Layout {
    fn of(review: &Value, plan: &str, sections: &BTreeMap<String, String>, done: &str) -> Self {
        let places = Places::of(plan);
        let spans = sections
            .iter()
            .filter_map(|(t, s)| {
                let first = heading_text(s.lines().next().unwrap_or_default());
                let own = leading_tasks(&first).contains(&t.as_str());
                places.span_of(s).map(|at| (t.clone(), own, at))
            })
            .collect();
        let blocks = blocks(plan);
        let offsets = blocks.iter().map(|(k, _, at)| (k.clone(), *at)).collect();
        Self {
            have: reviewed_blocks(review),
            spans,
            blocks,
            offsets,
            archived: archived_tasks(done),
        }
    }
}

// Whether a judgment of the scope `held` answers for block `key`, `stub_of` saying whether a removed block was one of its task's unfilled
// stub:
// - a block outside every task's section, where `held.outside` names it or is None;
// - a block of a task's section, only where the scope holds the task: an open task's section is reviewed when its own task is decided, not
// before another task's tick; nor where the archive holds the task and the scope does not decide it, its section having left with its own tick;
// - a `(removed)` block of a task's own (its heading opens with the id), only where the scope holds the task and its section carries no
// CLEAR task verdict, which answers for every block it had - and never where the task was withdrawn and the block was a block of its
// unfilled stub (its earlier text unread, it is owed); nor where the archive holds the task and the scope does not decide it
// (`held.deciding`). WHY: a section rewritten after its CLEAR and then archived matches no reviewed digest, so it reads as removed; that is
// for the tick and the push that land its task, and a sibling's reviewer asked it can judge nothing and may BLOCK.
// A heading that only names a task makes it the owner of no block inside another task's own section.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_scope`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_scope`
fn in_scope(
    key: &str,
    review: &Value,
    layout: &Layout,
    held: &Scope,
    stub_of: &dyn Fn(&str, &str) -> bool,
) -> bool {
    let scope = &held.tasks;
    let Layout {
        spans,
        offsets,
        archived,
        ..
    } = layout;
    let cleared = |t: &str| {
        review
            .get("tasks")
            .and_then(|all| all.get(t))
            .and_then(|e| text_of(e, "verdict"))
            == Some("CLEAR")
    };
    // a task archived at its own tick has answered for its blocks there, one left behind in plan.md too: none is a sibling's to answer for
    let settled =
        |t: &str| archived.contains(t) && held.deciding.as_ref().is_some_and(|d| !d.contains(t));
    if let Some(gone) = key.strip_prefix(REMOVED) {
        let title = heading_text(gone);
        let own = leading_tasks(&title);
        // a withdrawn task's removed block that was its unfilled stub: nothing decided, nothing owed. The box's form alone exempts
        // nothing: a filled block removed beside a hand-written `Withdrawn` box is a decision
        let owes = |t: &&str| {
            let stub = held.withdrawn.contains(*t) && stub_of(gone, t);
            scope.contains(*t) && !cleared(t) && !stub && !settled(t)
        };
        // a removed block outside every task's section: a tick's scope never holds it, what the tick cites being read from the live
        // plan; a push's does where the push removes it
        let shared = held.outside.as_ref().is_none_or(|keys| keys.contains(gone));
        return (own.is_empty() && shared) || own.iter().any(owes);
    }
    // a block inside no task's section where the scope answers for it; inside several (a bundle's) where `scope` holds any of them;
    // inside a task's own section, never for a task a heading there only names: once that task's own section is archived, the
    // heading that names it is all plan.md holds under its id, and every later tick answering for it would be refused on a section
    // that is not its own
    offsets.get(key).is_none_or(|at| {
        let owners: Vec<&(String, bool, (usize, usize))> = spans
            .iter()
            .filter(|(_, _, span)| inside(*span, *at))
            .collect();
        let owned = owners.iter().any(|(_, own, _)| *own);
        let shared = held.outside.as_ref().is_none_or(|keys| keys.contains(key));
        (owners.is_empty() && shared)
            || owners
                .iter()
                .any(|(t, own, _)| (*own || !owned) && scope.contains(t) && !settled(t))
    })
}

// Whether block `key` is one of the own blocks of a task of `tasks`: inside its own section (its heading opens with the id), or a removed
// block whose heading opened with it.
fn procedure_block(key: &str, layout: &Layout, tasks: &BTreeMap<String, String>) -> bool {
    if let Some(gone) = key.strip_prefix(REMOVED) {
        return leading_tasks(&heading_text(gone))
            .iter()
            .any(|t| tasks.contains_key(*t));
    }
    layout.offsets.get(key).is_some_and(|at| {
        layout
            .spans
            .iter()
            .any(|(t, own, span)| *own && inside(*span, *at) && tasks.contains_key(t))
    })
}

// The blocks `make plan-delta` owes a review: the whole plan's owed and BLOCKED keys, but an unwritten section's, read through [`in_scope`]
// with every task in scope - or, in a builder's tree held for tasks of this feature ([`decided_here`]), those tasks and the ticked ones: an
// open task's section is asked by its own builder. WHY: every standalone task's section stands in one home, so a builder was refused for
// faults in sections it may not edit.
//
// ONE READER: it reads the plan, its record and plan-done.md through the tick's own [`read_base`] and [`owed_in`], a missing or unparsed
// record read as empty (a first review owes every block). Two readers of one record would come to disagree: a tick refused on a block
// plan-delta never bundles, or a reviewer sent a block no tick asks for.
//
// ANOTHER TREE'S BLOCK IS NO REMOVAL OF THIS ONE'S: the record is every tree's, so it holds shared blocks (`## D7 ...`) this tree never had. A
// shared block is said removed only where the plan at HEAD holds it.
pub(super) fn delta_keys(spec_dir: &Path, history: &History) -> Vec<String> {
    let base = read_base(spec_dir, true);
    let Base::Judged {
        review, sections, ..
    } = &base
    else {
        return Vec::new();
    };
    let tasks = karo_records::features::tasks::joined(
        &super::once::tasks(spec_dir),
        &super::once::tasks_done(spec_dir),
    );
    let mut every = scope_of(&tasks, &[]);
    if let Some(own) = decided_here(spec_dir) {
        every.tasks.extend(own);
    } else {
        every.tasks.extend(sections.keys().cloned());
        for key in reviewed_blocks(review).keys() {
            let title = heading_text(key);
            every
                .tasks
                .extend(leading_tasks(&title).into_iter().map(str::to_owned));
        }
    }
    // a section still the `make task-add` template rides in no bundle: no reviewer judges it, no round is counted for it; nor does a task
    // whose procedure replaces the plan review: its close-out record stands for it
    every.procedures = super::procedure::replacing_in(spec_dir);
    every.deciding = held_of(spec_dir);
    let (mut keys, blocked) = owed_in(&base, Some(history), Some(&every), &BTreeSet::new());
    for key in blocked {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    let mut had = None;
    keys.retain(|key| {
        key.strip_prefix(REMOVED).is_none_or(|gone| {
            !leading_tasks(&heading_text(gone)).is_empty()
                || had
                    .get_or_insert_with(|| super::task::headings_at_head(spec_dir))
                    .as_ref()
                    .is_none_or(|had| had.contains(gone))
        })
    });
    keys
}

// Whether `make decide` has no review to ask for `section`, the one section of `members`: it is what `make plan-delta` owes nothing of,
// every block of its own under a CLEAR verdict that stands and none taken out that a review ruled on. The rest of the plan is not read.
// WHY: S2304's section, its answers due after the work filled in, was sent to a third review that nobody owed (2026-12-28).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
pub(super) fn review_stands(spec_dir: &Path, members: &[String], section: &str) -> bool {
    let base = read_base(spec_dir, true);
    let Base::Judged {
        review,
        text,
        sections,
        done,
        splits,
        ..
    } = &base
    else {
        return false;
    };
    let history = History::new(&spec_dir.join("plan.md"), "HEAD");
    let history = Some(&history);
    let layout = Layout::of(review, text, sections, done);
    let asked: Vec<&str> = members.iter().map(String::as_str).collect();
    let scope = scope_of("", &asked);
    let own: BTreeSet<String> = blocks(section).into_iter().map(|(k, ..)| k).collect();
    let wanted = |k: &str| match k.strip_prefix(REMOVED) {
        Some(gone) => {
            !leading_tasks(&heading_text(gone)).is_empty()
                && in_scope(k, review, &layout, &scope, &|_, _| false)
        }
        None => k != "preamble" && own.contains(k),
    };
    let ruled = |t: &str| section_current(review, text, t, &sections[t], history, splits);
    let (owed, blocked) = block_status_of(text, &layout, &ruled, history, done, splits, &wanted);
    owed.is_empty() && blocked.is_empty()
}

// [`scope::held_here`] of the feature whose directory is `spec_dir`.
fn held_of(spec_dir: &Path) -> Option<BTreeSet<String>> {
    let name = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    let number = name.split('-').next().unwrap_or_default();
    scope::held_here(&super::procedure::root_of(spec_dir), number)
}

// The tasks of `spec_dir`'s feature that the builder's tree it stands in decides, whose sections alone of the open tasks' `make plan-delta`
// judges there. None - every task's - in any other tree, one held for a repair, and one that holds no task of this feature.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
pub(super) fn decided_here(spec_dir: &Path) -> Option<BTreeSet<String>> {
    held_of(spec_dir).filter(|own| !own.is_empty())
}

// [`base`] of `spec_dir`'s whole plan, review record and plan-done.md, each read through [`super::once`]: the tick's and plan-delta's one
// read. `delta`, plan-delta's read, takes a missing or unparsed record as `{}`, as `make plan-delta` bundles a first review where a tick is
// held for it.
fn read_base(spec_dir: &Path, delta: bool) -> Base {
    let plan = super::once::plan_bytes(spec_dir);
    let mut review = reviewed(spec_dir);
    let parsed = |review: &Option<String>| {
        review
            .as_deref()
            .is_some_and(|r| serde_json::from_str::<Value>(r).is_ok())
    };
    // the standalone tasks have no plan stage, so a record not begun owes each task its own review and never a whole plan's
    let unbegun = review.is_none() && karo_records::features::lookup::is_home_dir(spec_dir);
    if (delta || unbegun) && !parsed(&review) {
        review = Some("{}".to_owned());
    }
    let done = super::once::plan_done(spec_dir);
    base(plan.as_deref(), review.as_deref(), &done)
}

// [`judge`], the blocks read only as far as `scope` reaches ([`in_scope`]); None reads every block.
pub(super) fn judge_in(
    plan: Option<&[u8]>,
    review_text: Option<&str>,
    history: Option<&History>,
    done: &str,
    scope: Option<&Scope>,
) -> Option<(&'static str, String)> {
    judge_held(plan, review_text, history, done, scope).map(|(rule, reason, _)| (rule, reason))
}

// (rule, reason, the blocks the judgment listed): every key owed a review under `plan-review-stale`, every BLOCKED key under
// `plan-review-blocked`, each task short of its close-out under `procedure-close-owed`, none where the plan or its record is missing. A
// stale reason shows five keys cut to 60 characters and a BLOCKED one names none; these are all of them, whole, for the record of an
// honored escape.
pub(super) type Held = (&'static str, String, Vec<String>);

// [`judge_in`] with the blocks it listed.
pub(super) fn judge_held(
    plan: Option<&[u8]>,
    review_text: Option<&str>,
    history: Option<&History>,
    done: &str,
    scope: Option<&Scope>,
) -> Option<Held> {
    finish(&base(plan, review_text, done), history, scope)
}

// What a judgment reads before its scope: a plan or record missing (its answer whatever the scope), or the record, the plan's
// text and its archive's, which no task changes. No block is judged here: [`owed_in`] judges those its scope reaches.
pub(super) enum Base {
    Missing(Held),
    Judged {
        review: Value,
        text: String,
        // the plan's task sections, parsed once for the judgment and its scoped asks
        sections: BTreeMap<String, String>,
        // plan-done.md
        done: String,
        splits: Splits<'static>,
        // made on the first scoped ask, kept for the rest
        layout: Box<std::cell::OnceCell<Layout>>,
        // set where no review is recorded yet
        unbegun: Option<Unbegun>,
    },
}

// [`Base`] of a plan, its record and plan-done.md.
fn base(plan: Option<&[u8]>, review_text: Option<&str>, done: &str) -> Base {
    #[cfg(test)]
    JUDGED.with(|n| n.set(n.get() + 1));
    let Some(plan) = plan else {
        return Base::Missing(("plan-missing", format!("no plan.md - the plan stage is owed before its review can be (spec D5); then {HOW}"), Vec::new()));
    };
    let text = String::from_utf8_lossy(plan).into_owned();
    let Ok(mut review) = serde_json::from_str::<Value>(review_text.unwrap_or("{}")) else {
        return Base::Missing((
            "plan-review-missing",
            format!("the plan review's record is not JSON - {HOW}"),
            Vec::new(),
        ));
    };
    let unbegun = Unbegun::of(review_text.map(|_| &review), &text, done);
    if !review.get("blocks").is_some_and(Value::is_object)
        && text_of(&review, "plan_text").is_none()
        && text_of(&review, "plan_sha256") == Some(digest(plan).as_str())
    {
        let verdict = review.get("verdict").cloned().unwrap_or(Value::Null);
        let whole: Map<String, Value> = blocks(&text)
            .into_iter()
            .map(|(k, b, _)| (k, json!({"sha256": block_digest(&b), "verdict": verdict})))
            .collect();
        review["blocks"] = Value::Object(whole);
    }
    let sections = task_sections(&text);
    let whole = (text.clone(), done.to_owned());
    let splits = Splits::of(move || format!("{}{}", whole.0, whole.1));
    Base::Judged {
        review,
        text,
        sections,
        done: done.to_owned(),
        splits,
        layout: Box::default(),
        unbegun,
    }
}

// The tasks whose own headings `done`, the archive's text, holds.
fn archived_tasks(done: &str) -> BTreeSet<String> {
    let mut tasks = BTreeSet::new();
    for (key, ..) in blocks(done) {
        tasks.extend(
            leading_tasks(&heading_text(&key))
                .into_iter()
                .map(str::to_owned),
        );
    }
    tasks
}

// A judgment's answer from its [`Base`], the blocks read only as far as `scope` reaches. A plan with no review recorded is held, but where
// every task the scope decides owes none and nothing else in the scope is owed: `make plan-delta` builds no bundle there, so a hold would
// have only its escape to end it.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
fn finish(base: &Base, history: Option<&History>, scope: Option<&Scope>) -> Option<Held> {
    let held = judged_on(base, history, scope);
    match base {
        Base::Judged {
            unbegun: Some(first),
            ..
        } if held.is_some() || !scope.is_some_and(|s| first.asks_none(s)) => Some(first.held()),
        _ => held,
    }
}

// [`finish`]'s answer from the blocks and the record alone.
fn judged_on(base: &Base, history: Option<&History>, scope: Option<&Scope>) -> Option<Held> {
    let (review, text) = match base {
        Base::Missing(held) => return Some(held.clone()),
        Base::Judged { review, text, .. } => (review, text.as_str()),
    };
    // an unwritten section is owed by no judgment but its own task's, so it is judged here, by the scope, and not in the shared base
    let kept = scope.map_or_else(BTreeSet::new, |s| s.tasks.clone());
    let (owed_keys, blocked) = owed_in(base, history, scope, &kept);
    // A TASK WHOSE PROCEDURE REPLACES THE PLAN REVIEW is judged on its close-out record alone ([`owed_in`] owes none of its own blocks): a
    // scoped task, unwithdrawn, with no close-out row is held for it
    if let Some(scope) = scope {
        let open: Vec<(&String, &String)> = scope
            .procedures
            .tasks
            .iter()
            .filter(|(t, _)| scope.tasks.contains(*t) && !scope.withdrawn.contains(*t))
            .filter(|(t, _)| !super::procedure::closed(review, t))
            .collect();
        if let Some((task, name)) = open.first() {
            let mut reason = super::procedure::owed_reason(&scope.procedures, task, name);
            if open.len() > 1 {
                let rest: Vec<&str> = open[1..].iter().map(|(t, _)| t.as_str()).collect();
                reason.push_str("; and so do ");
                reason.push_str(&rest.join(", "));
            }
            let keys = open.iter().map(|(t, _)| (*t).clone()).collect();
            return Some(("procedure-close-owed", reason, keys));
        }
    }
    if !owed_keys.is_empty() {
        return Some((
            "plan-review-stale",
            stale_reason(&owed_keys, text),
            owed_keys,
        ));
    }
    let whole_not_clear = !matches!(review.get("verdict"), None | Some(Value::Null))
        && text_of(review, "verdict") != Some("CLEAR")
        && !review.get("blocks").is_some_and(Value::is_object);
    if !blocked.is_empty() || whole_not_clear {
        let rows = review
            .get("decisions")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let narrowing: Vec<String> = rows
            .iter()
            .filter(|d| text_of(d, "ruling") == Some("NOT LEGITIMATE"))
            .map(|d| text_of(d, "id").unwrap_or("?").to_owned())
            .collect();
        let named = if narrowing.is_empty() {
            "no ruling named".to_owned()
        } else {
            narrowing.join(", ")
        };
        return Some(("plan-review-blocked", format!("the plan review is BLOCKED ({named} ruled NOT LEGITIMATE) - withdraw or overrule the decision in its section, then {HOW}"), blocked));
    }
    None
}

// The keys a judged [`Base`] owes and holds BLOCKED, read only as far as `scope` reaches ([`in_scope`]; None, every block), an unwritten
// section's dropped but `kept`'s tasks' ([`written_only`]): the one reading of what is owed that a tick, a push and `make plan-delta`
// share. A [`Base::Missing`] owes no key: its answer is the base's own.
fn owed_in(
    base: &Base,
    history: Option<&History>,
    scope: Option<&Scope>,
    kept: &BTreeSet<String>,
) -> (Vec<String>, Vec<String>) {
    let mut keys = (Vec::new(), Vec::new());
    if let Base::Judged {
        review,
        text,
        sections,
        done,
        splits,
        layout,
        ..
    } = base
    {
        let layout = layout.get_or_init(|| Layout::of(review, text, sections, done));
        let judged = std::cell::RefCell::new(BTreeMap::new());
        // the task's section carries its own current verdict
        let ruled = |t: &str| {
            let current = || section_current(review, text, t, &sections[t], history, splits);
            *judged
                .borrow_mut()
                .entry(t.to_owned())
                .or_insert_with(current)
        };
        // the scope is asked before a block is judged: whether a removed one was a stub, which may read git, waits for the few it reaches
        let wanted = |k: &str| scope.is_none_or(|s| in_scope(k, review, layout, s, &|_, _| false));
        keys = block_status_of(text, layout, &ruled, history, done, splits, &wanted);
        if let Some(scope) = scope {
            // was the removed block a block of the task's unfilled stub (`template::stub_block`, the test `make task-withdraw` removes a
            // section by)? Its earlier text unread - no kept text, no history at its digest - it is not known to be one, and is owed
            let stub_of = |gone: &str, t: &str| {
                let was = layout.have.get(gone);
                let was = was.and_then(|e| earlier_text(e, gone, history));
                was.is_some_and(|text| super::template::stub_block(t, &text))
            };
            let reached = |k: &String| in_scope(k, review, layout, scope, &stub_of);
            keys.0.retain(reached);
            keys.1.retain(reached);
            // a task whose procedure replaces the plan review owes none of its own blocks, whatever verdict they carry: its close-out
            // record stands for the review
            if !scope.procedures.tasks.is_empty() {
                let theirs = |k: &String| !procedure_block(k, layout, &scope.procedures.tasks);
                keys.0.retain(theirs);
                keys.1.retain(theirs);
            }
        }
        keys = (
            written_only(keys.0, text, kept),
            written_only(keys.1, text, kept),
        );
    }
    keys
}

// What a judgment held on `owed` says: the blocks changed since their review, which `make plan-delta` bundles, and apart from them the
// blocks of a section still the unfilled stub, which it never bundles - those are its own task's to write, or to close built inside another
// task's section. Named together, a stub would be called "changed" and its builder sent to a plan-delta that owes nothing.
fn stale_reason(owed: &[String], text: &str) -> String {
    let blank = unwritten(text);
    let stub_of = |k: &String| match leading_tasks(&heading_text(k))[..] {
        [t] if blank.contains(t) => Some(t.to_owned()),
        _ => None,
    };
    let (stubs, changed): (Vec<&String>, Vec<&String>) =
        owed.iter().partition(|k| stub_of(k).is_some());
    let listed = |keys: &[&String]| {
        let shown: Vec<String> = keys
            .iter()
            .take(5)
            .map(|k| k.chars().take(60).collect())
            .collect();
        let more = keys
            .len()
            .checked_sub(5)
            .filter(|n| *n > 0)
            .map_or_else(String::new, |n| format!(" and {n} more"));
        format!("{}{more}", shown.join(", "))
    };
    let mut said = Vec::new();
    if !changed.is_empty() {
        said.push(format!("{} block(s) of plan.md changed since their review by more than a typo (feature 375 FR-043): {} - `make plan-delta F=<n>` builds the review of those blocks alone", changed.len(), listed(&changed)));
    }
    if !stubs.is_empty() {
        let tasks: BTreeSet<String> = stubs.iter().filter_map(|k| stub_of(k)).collect();
        let names: Vec<String> = tasks.iter().map(|t| format!("{t}'s")).collect();
        let (is, stub) = if tasks.len() == 1 {
            ("section is", "stub")
        } else {
            ("sections are", "stubs")
        };
        said.push(format!("{} {is} the unfilled `make task-add` {stub} ({}), which `make plan-delta` never bundles (451 T462): write it, then `make plan-delta F=<n>`; or, built inside another task's section, write `Built here: <task> - <what>` there", names.join(" and "), listed(&stubs)));
    }
    said.join("; and ")
}

// What this feature owes, read from its directory.
pub(super) fn owed(spec_dir: &Path) -> Option<(&'static str, String)> {
    let plan_path = spec_dir.join("plan.md");
    let plan = super::once::plan_bytes(spec_dir);
    let review = reviewed(spec_dir);
    let done = karo_records::features::archive::plan_done(spec_dir);
    judge(
        plan.as_deref(),
        review.as_deref(),
        Some(&History::new(&plan_path, "HEAD")),
        &done,
    )
}

// How many whole plans ([`Base`]) read to be judged by this thread, for the tests.
#[cfg(test)]
pub(super) fn judged() -> usize {
    JUDGED.with(std::cell::Cell::get)
}

// How many blocks of a plan this thread has judged, for the tests.
#[cfg(test)]
pub(super) fn blocks_judged() -> usize {
    BLOCKS.with(std::cell::Cell::get)
}

#[cfg(test)]
thread_local! {
    static JUDGED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    // PROCESS: NONE
    static BLOCKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// Whether the verdict on `was` stands for `now`: they differ by typos alone, unfilled template lines taken out aside.
pub(super) fn kept_across(was: &str, now: &str) -> bool {
    typo_only(&stubs::less_gone_lines(was, now), now)
}

// Every block of the section carries a CLEAR verdict at its digest, or at a text it differs from by a typo only.
pub(super) fn section_clear(review: &Value, section: &str, history: Option<&History>) -> bool {
    let have = reviewed_blocks(review);
    let empty = json!({});
    blocks(section)
        .iter()
        .filter(|(k, ..)| k != "preamble")
        .all(|(k, b, _)| {
            let entry = have.get(k).unwrap_or(&empty);
            text_of(entry, "verdict") == Some("CLEAR")
                && (text_of(entry, "sha256") == Some(block_digest(b).as_str())
                    || earlier_text(entry, k, history)
                        .is_some_and(|e| kept_across(&strip_archive(&e), &strip_archive(b))))
        })
}

// Whether the last verdict on any block of `section`, of the feature's directory `dir`, ruled it BLOCKED, whatever its text says now.
#[must_use]
pub fn section_blocked(dir: &Path, section: &str) -> bool {
    let review = super::once::record(dir);
    let have = reviewed_blocks(&review);
    blocks(section)
        .iter()
        .filter_map(|(k, ..)| have.get(k))
        .any(|entry| text_of(entry, "verdict") == Some("BLOCKED"))
}

#[cfg(test)]
mod tests;
