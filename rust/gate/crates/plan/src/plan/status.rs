//! Which blocks of a plan a review still owes, and what a feature owes before a tick (feature 449 T066, from `plan_sections.py` and
//! `plan_gate.py`). A review of a plan keeps a verdict per block (feature 375 amendment 11, D60), and only a block added or changed
//! since its CLEAR verdict is owed: sixteen whole-plan reviews of 374 cost 13.7 million input tokens (observed 2026-10-13, method: the
//! review ledger), each re-judging every earlier decision because one edit outside a task's section staled the whole plan's verdict.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{json, Map, Value};

use super::history::History;
use super::sections::{
    below_heading, block_digest, blocks, decides_nothing, digest, heading_text,
    lands_open_appended, leading_task, leading_tasks, quiet_out, repointed, stem, strip_archive,
    task_sections, typo_only, wording_only, PART_B,
};

pub(super) const RECORD: &str = "plan-review.json";
pub(super) const REMOVED: &str = "(removed) ";
/// A ticked box of tasks.md or tasks-done.md and its id.
static TICKED: std::sync::LazyLock<fancy_regex::Regex> =
    std::sync::LazyLock::new(|| super::sections::re(r"(?m)^\s*- \[[xX]\] (T\d+[a-z]?)\b"));
const HOW: &str = "dispatch `spec-fidelity` in its PLAN REVIEW mode with request.md, spec.md and plan.md, then record its JSON: make plan-verdict F=<feature> FILE=<json> AS=spec-fidelity";

pub(super) fn text_of<'v>(value: &'v Value, key: &str) -> Option<&'v str> {
    value.get(key).and_then(Value::as_str)
}

/// A value as Python's `str()` prints it for a digest lookup: a string as itself, a missing one as `None`.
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

/// The block's earlier text: as the record kept it, or from the plan's history at its recorded digest.
fn earlier_text(entry: &Value, key: &str, history: Option<&History>) -> Option<String> {
    if let Some(kept) = text_of(entry, "text").filter(|t| !t.is_empty()) {
        return Some(kept.to_owned());
    }
    history?.block(key, &sha_of(entry)?)
}

/// Whether the task's section carries a CLEAR decision verdict that still matches it, a typo aside.
pub(super) fn task_current(
    review: &Value,
    plan: &str,
    task: &str,
    history: Option<&History>,
) -> bool {
    task_sections(plan)
        .get(task)
        .is_some_and(|section| section_current(review, plan, task, section, history))
}

/// [`task_current`] of `task`'s `section`, as [`task_sections`] cut it from `plan`: a caller judging many sections parses them once
/// (451 T466).
pub(super) fn section_current(
    review: &Value,
    plan: &str,
    task: &str,
    section: &str,
    history: Option<&History>,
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
    let section = strip_archive(section);
    let kept = text_of(entry, "section_text")
        .filter(|t| !t.is_empty())
        .map(str::to_owned);
    let Some(earlier) = kept.or_else(|| history?.section(task, recorded)) else {
        return false;
    };
    let (was, now) = (
        quiet_out(&strip_archive(&earlier), plan),
        quiet_out(&section, plan),
    );
    let done = history
        .and_then(|h| h.path().parent().map(super::once::plan_done))
        .unwrap_or_default();
    typo_only(&was, &now) || typo_only(&repointed(&was, &now, task, &format!("{plan}{done}")), &now)
}

/// `{key: {sha256, verdict}}` the record holds: its `blocks`, or, a record from before amendment 11, its one verdict on each block.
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

/// The recorded entry this block was moved from: a recorded heading of the same stem, with the same text below its heading line.
fn moved_from(
    have: &Map<String, Value>,
    key: &str,
    body: &str,
    history: Option<&History>,
) -> Option<Value> {
    have.iter()
        .filter(|(k, e)| *k != key && e.is_object() && stem(k) == stem(key))
        .find_map(|(k, e)| {
            let earlier = earlier_text(e, k, history)?;
            (below_heading(&earlier) == below_heading(body)).then(|| {
                let mut moved = e.clone();
                moved["moved"] = json!(true);
                moved
            })
        })
}

fn span_of(plan: &str, section: &str) -> Option<(usize, usize)> {
    plan.find(section).map(|at| (at, at + section.len()))
}

fn inside(spans: &[(usize, usize)], at: usize) -> bool {
    spans.iter().any(|(lo, hi)| *lo <= at && at < *hi)
}

/// (the blocks owed a review, the blocks BLOCKED): every block outside a task section with its own current verdict, judged against the
/// record's verdict at its digest, a typo-scale change aside. A recorded block plan.md no longer has is owed too, as `(removed) <key>`,
/// unless `plan-done.md` holds it.
pub(super) fn block_status(
    review: &Value,
    plan: &str,
    ruled: &BTreeSet<String>,
    history: Option<&History>,
    done: &str,
) -> (Vec<String>, Vec<String>) {
    block_status_of(review, plan, &task_sections(plan), ruled, history, done)
}

/// [`block_status`] over `plan`'s `sections`, parsed once by its caller (451 T466).
pub(super) fn block_status_of(
    review: &Value,
    plan: &str,
    sections: &BTreeMap<String, String>,
    ruled: &BTreeSet<String>,
    history: Option<&History>,
    done: &str,
) -> (Vec<String>, Vec<String>) {
    let out_of: Vec<(usize, usize)> = sections
        .iter()
        .filter(|(t, _)| ruled.contains(*t))
        .filter_map(|(_, s)| span_of(plan, s))
        .collect();
    let words: Vec<(usize, usize)> = sections
        .values()
        .filter(|s| wording_only(s))
        .filter_map(|s| span_of(plan, s))
        .collect();
    let have = reviewed_blocks(review);
    let (mut owed, mut blocked) = (Vec::new(), Vec::new());
    let empty = json!({});
    let now_blocks = blocks(plan);
    for (key, body, at) in &now_blocks {
        let part_b = PART_B.is_match(key).unwrap_or(false);
        if inside(&out_of, *at)
            || (!part_b && inside(&words, *at))
            || (key == "preamble" && strip_archive(body).trim().is_empty())
            || decides_nothing(key, body, plan, done)
        {
            continue;
        }
        let moved = if have.contains_key(key) {
            None
        } else {
            moved_from(&have, key, body, history)
        };
        let entry = have.get(key).or(moved.as_ref()).unwrap_or(&empty);
        if text_of(entry, "sha256") != Some(block_digest(body).as_str())
            && entry.get("moved").is_none()
        {
            let earlier = earlier_text(entry, key, history);
            let was = strip_archive(earlier.as_deref().unwrap_or(""));
            let current =
                strip_archive(&lands_open_appended(earlier.as_deref().unwrap_or(""), body));
            let title = heading_text(key);
            let own = leading_task(&title);
            let forgiven = earlier.is_some()
                && (typo_only(&was, &current)
                    || own.is_some_and(|t| {
                        typo_only(
                            &repointed(&was, &current, t, &format!("{plan}{done}")),
                            &current,
                        )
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
    owed.extend(removed_blocks(&have, &now_blocks, history, done));
    (owed, blocked)
}

/// The tasks whose own blocks are, every one, a block of the task's unfilled `make task-add` stub ([`super::template::stub_block`]):
/// sections nobody has written (451 T462). A bundle's heading is no task's stub, and one block written makes the whole section written.
pub(super) fn unwritten(plan: &str) -> BTreeSet<String> {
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

/// `keys` without the blocks of an unwritten section ([`unwritten`]) but those of `kept`'s tasks. WHY (the round arbiter's process-fault
/// on `round:spec-fidelity|plan:451-time-retro-and-efficiency#T448@3`, 2026-11-27): T448's section, the template verbatim, was owed
/// in every `make plan-delta F=451` bundle, four reviewers ruled that it decided nothing, and those four rounds held every plan-delta
/// dispatch of the feature. A stub decides nothing until it is written; the tick of its own task still owes it (`kept`).
pub(super) fn written_only(keys: Vec<String>, plan: &str, kept: &BTreeSet<String>) -> Vec<String> {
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

/// Each recorded block plan.md no longer has and the archive does not hold, as `(removed) <key>`: an archived block is judged as a live
/// one is (feature 385 T65), and a re-dated heading is the same block (feature 444 T20, D4).
fn removed_blocks(
    have: &Map<String, Value>,
    now_blocks: &[(String, String, usize)],
    history: Option<&History>,
    done: &str,
) -> Vec<String> {
    let mut owed = Vec::new();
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
    let current: BTreeSet<&str> = now_blocks.iter().map(|(k, ..)| k.as_str()).collect();
    let live: BTreeSet<(String, String)> = now_blocks
        .iter()
        .chain(&done_blocks)
        .map(|(k, b, _)| (stem(k), below_heading(b)))
        .collect();
    for (key, entry) in have {
        let sha = text_of(entry, "sha256").unwrap_or("");
        if current.contains(key.as_str())
            || key == "preamble"
            || !entry.is_object()
            || (!sha.is_empty() && archived.contains(sha))
        {
            continue;
        }
        let earlier = earlier_text(entry, key, history);
        if let Some(text) = &earlier {
            if live.contains(&(stem(key), below_heading(text))) {
                continue;
            }
            if done_text
                .get(key.as_str())
                .is_some_and(|d| typo_only(&strip_archive(text), &strip_archive(d)))
            {
                continue;
            }
        }
        owed.push(format!("{REMOVED}{key}"));
    }
    owed
}

/// Every task whose section carries its own current verdict, each judged on its section of `sections`, `plan`'s parsed once. WHY
/// (451 T466): each task's judgment parsed every section again to find its own, about 1.8 s a whole-plan judgment over a 1 MB plan.md
/// of some 300 sections, measured 2026-11-27 (an Instant trace of `l7r-gate tick --land-check` over a scratch clone of diagram-backlog).
pub(super) fn ruled_tasks(
    review: &Value,
    plan: &str,
    sections: &BTreeMap<String, String>,
    history: Option<&History>,
) -> BTreeSet<String> {
    sections
        .iter()
        .filter(|(t, s)| section_current(review, plan, t, s, history))
        .map(|(t, _)| t.clone())
        .collect()
}

/// (rule, reason) when a feature owes a plan review, from the plan's bytes and the record's text.
pub(super) fn judge(
    plan: Option<&[u8]>,
    review_text: Option<&str>,
    history: Option<&History>,
    done: &str,
) -> Option<(&'static str, String)> {
    judge_in(plan, review_text, history, done, None)
}

/// What a judgment answers for: the tasks in its scope, and those of them closed by `make task-withdraw` ([`scope_of`]).
pub(super) struct Scope {
    tasks: BTreeSet<String>,
    withdrawn: BTreeSet<String>,
    /// the blocks outside every task's section it answers for: None every one (`make plan-delta`'s, a push with no base read), else
    /// these keys alone - a tick's, the blocks holding a feature-level decision its section cites (477 T311, [`cited_scope`]); a
    /// push's, those and the blocks it changes or removes (477 T317, [`push_scope`])
    outside: Option<BTreeSet<String>>,
    /// each task whose procedure replaces the plan review (485 T04, [`super::procedure::replacing`]) and its procedure's name: its own
    /// blocks owed by no judgment, its close-out record by each judgment whose scope holds it ([`finish`])
    pub(super) procedures: super::procedure::Replacing,
}

/// The tasks a tick of `asked` answers for (feature 451 T84): `asked` and every task ticked before it - a `[x]` box of `tasks`, the
/// feature's tasks.md and tasks-done.md joined. A box ticked by `make task-withdraw` (`Withdrawn YYYY-MM-DD:`, 451 T359) is among
/// them and named apart: nothing was decided in its section, so its removed stub - where a review had recorded it - holds no tick
/// and no push ([`in_scope`]), while a block that names it and has no other owner is answered for as any ticked task's is, and so
/// is a removed block of its own that was NOT the unfilled stub (a box written by hand in that form, its filled section deleted).
pub(super) fn scope_of(tasks: &str, asked: &[&str]) -> Scope {
    let ticked = |l: &str| TICKED.captures(l).ok().flatten().map(|c| c[1].to_owned());
    let boxes = tasks.lines().filter_map(|l| ticked(l).map(|t| (t, l)));
    let (mut all, mut withdrawn) = (BTreeSet::new(), BTreeSet::new());
    for (task, line) in boxes {
        // ...and a box ticked built inside another task's section (451 T307 part 2): its own section was never decided either
        if l7r_shared::speckit::withdrawn_box(line)
            || super::inside::built_inside_box(line).is_some()
        {
            withdrawn.insert(task.clone());
        }
        all.insert(task);
    }
    all.extend(asked.iter().map(|t| (*t).to_owned()));
    Scope {
        tasks: all,
        withdrawn,
        outside: None,
        procedures: super::procedure::Replacing::default(),
    }
}

/// The scope of a tick of `asked` (477 T311): `asked`'s own sections, and what they cite ([`super::show::cited`], `number` the
/// feature's) - a TICKED task's section (a decision already landed, which the tick relies on) and a block outside every task's section
/// that holds a cited feature-level decision (`D<n>`, as `make plan-section` finds one). An open task it names is a filing or a task
/// to land later: its own tick asks its section. The rest of the plan - the preamble and summary, the ticked tasks it does not cite,
/// another builder's section - is no tick's to ask; [`tick_held`] names it, unasked. WHY: under review-tier builder each builder's
/// review clears its own section alone, so in a busy feature every other block stays owed: check-2132 refused 477 T308's tick on
/// `preamble, ## Summary, ## Task sections` (2026-12-09T15:22:03Z, the lane's log) though T308's own section was CLEAR in round 1.
fn cited_scope(
    tasks: &str,
    asked: &[&str],
    text: &str,
    sections: &BTreeMap<String, String>,
    number: &str,
) -> Scope {
    let wide = scope_of(tasks, asked);
    let skip: Vec<String> = asked.iter().map(|t| (*t).to_owned()).collect();
    let named: Vec<String> = asked
        .iter()
        .filter_map(|t| sections.get(*t))
        .flat_map(|s| super::show::cited(s, number, &skip))
        .collect();
    let mut own: BTreeSet<String> = skip.into_iter().collect();
    own.extend(
        named
            .iter()
            .filter(|id| id.starts_with('T') && wide.tasks.contains(*id))
            .cloned(),
    );
    let decisions: Vec<&String> = named.iter().filter(|id| id.starts_with('D')).collect();
    let outside = blocks(text)
        .into_iter()
        .filter(|(_, body, _)| {
            decisions
                .iter()
                .any(|d| super::show::decision_in(body, d).is_some())
        })
        .map(|(k, ..)| k)
        .collect();
    Scope {
        tasks: own,
        withdrawn: wide.withdrawn,
        outside: Some(outside),
        procedures: super::procedure::Replacing::default(),
    }
}

/// The scope of a push (477 T317), `tasks` and `plan` at the reference, `was` the tasks and the plan at the range's base (None: no
/// base read, 451 T84's whole scope, [`scope_of`]): what the push LANDS - each task it ticks, its section and what it cites
/// ([`cited_scope`]) - and what it CHANGES that a ticked task or no task owns - a ticked task's section, a block outside every task's
/// section, either one it removes. A block the push leaves as it was is no push's to ask: the tick named it (477 T311) and `make
/// plan-delta` bundles it. An open task's section stays its own tick's (451 T84). WHY: as 477 T311's, under review-tier builder each
/// builder's review clears its own section alone, so 451 T84's scope held every push of a busy feature on blocks no landing task
/// touched (477's plan.md 33 KB).
pub(super) fn push_scope(
    tasks: &str,
    plan: &str,
    done: &str,
    was: Option<(&str, &str)>,
    number: &str,
) -> Scope {
    let Some((tasks_then, plan_then)) = was else {
        return scope_of(tasks, &[]);
    };
    let ticked = |t: &str| scope_of(t, &[]).tasks;
    let before = ticked(tasks_then);
    let landed: Vec<String> = ticked(tasks).difference(&before).cloned().collect();
    let landed: Vec<&str> = landed.iter().map(String::as_str).collect();
    let sections = task_sections(plan);
    // a landed section its tick archived (the promotion's tick) is read from plan-done.md for what it cites
    let mut read = task_sections(done);
    read.extend(sections.clone());
    let mut scope = cited_scope(tasks, &landed, plan, &read, number);
    let then = task_sections(plan_then);
    let wide = scope_of(tasks, &[]);
    scope.tasks.extend(
        sections
            .iter()
            .filter(|(t, s)| wide.tasks.contains(*t) && then.get(*t) != Some(*s))
            .map(|(t, _)| t.clone()),
    );
    let digests = |text: &str| -> BTreeMap<String, String> {
        blocks(text)
            .into_iter()
            .map(|(k, b, _)| (k, block_digest(&b)))
            .collect()
    };
    let (now, earlier) = (digests(plan), digests(plan_then));
    let changed = now
        .iter()
        .filter(|(k, d)| earlier.get(*k) != Some(*d))
        .map(|(k, _)| k.clone())
        .chain(earlier.keys().filter(|k| !now.contains_key(*k)).cloned());
    scope
        .outside
        .get_or_insert_with(BTreeSet::new)
        .extend(changed);
    scope
}

/// [`owed`] for a tick of `asked` alone (feature 451 T84): the blocks outside every task's section, and the sections of `asked` and of
/// the tasks ticked before it ([`scope_of`]).
pub(super) fn owed_for(spec_dir: &Path, asked: &[&str]) -> Option<(&'static str, String)> {
    held_for(spec_dir, asked).map(|(rule, reason, _)| (rule, reason))
}

/// [`owed_for`] with the blocks the judgment listed ([`judge_held`]), which an honored escape's record carries (feature 451 T262).
pub(super) fn held_for(spec_dir: &Path, asked: &[&str]) -> Option<Held> {
    held_in(spec_dir, asked, None)
}

/// The part of a tick's plan judgment that no task changes - the plan, its review record and plan-done.md read and judged
/// ([`Base`]) - kept for every tick asked through it (451 T464). WHY: the first pass of a landing (`tick::checks` in the task
/// crate) judged the whole plan again for each of its tasks, about 2.4 s a task over a 1 MB plan.md of 675 blocks: 92 s of the 06:43Z
/// batch's 35 tasks, measured 2026-11-27 (an Instant trace per call over a scratch clone of diagram-backlog). One is made for one
/// `checks` call, which writes nothing the judgment reads, and dropped with it; a tick that writes (the tick itself, its archive)
/// asks without one, so a judgment never outlives the files it read.
#[derive(Default)]
pub struct Shared(std::cell::OnceCell<Base>);

/// [`held_for`], the task-free judgment taken from `shared` where one is given and made there on its first ask.
pub(super) fn held_in(spec_dir: &Path, asked: &[&str], shared: Option<&Shared>) -> Option<Held> {
    tick_held(spec_dir, asked, shared, false).0
}

/// [`held_in`]'s answer, a tick's scope ([`cited_scope`]), and - `unasked` true and it holding nothing - the blocks the wider scope
/// of 451 T84 ([`scope_of`]: every ticked task's section, every block outside a task's section) still owes, which the tick names and
/// leaves to `make plan-delta` (477 T311).
pub(super) fn tick_held(
    spec_dir: &Path,
    asked: &[&str],
    shared: Option<&Shared>,
    unasked: bool,
) -> (Option<Held>, Vec<String>) {
    let plan_path = spec_dir.join("plan.md");
    let history = History::new(&plan_path, "HEAD");
    let judged = || read_base(spec_dir, &history, false);
    let owned;
    let base = if let Some(s) = shared {
        s.0.get_or_init(judged)
    } else {
        owned = judged();
        &owned
    };
    let tasks = l7r_shared::speckit::tasks::joined(
        // read whole, a rolled-over tasks.md's parts too (477 T330)
        &super::once::tasks(spec_dir),
        &l7r_shared::speckit::tasks::done_text(spec_dir).unwrap_or_default(),
    );
    // a plan or record missing is held whatever the scope ([`finish`])
    let Base::Judged { text, sections, .. } = base else {
        return (finish(base, Some(&history), None), Vec::new());
    };
    let name = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    let number = name.split('-').next().unwrap_or_default();
    let procedures =
        super::procedure::replacing(super::procedure::root_of(spec_dir), &tasks, number);
    let mut scope = cited_scope(&tasks, asked, text, sections, number);
    scope.procedures.clone_from(&procedures);
    let held = finish(base, Some(&history), Some(&scope));
    let rest = if unasked && held.is_none() {
        let mut wide = scope_of(&tasks, asked);
        wide.procedures = procedures;
        finish(base, Some(&history), Some(&wide)).map_or_else(Vec::new, |(.., keys)| keys)
    } else {
        Vec::new()
    };
    (held, rest)
}

/// What [`in_scope`] reads of a plan and its record whatever the scope (451 T464): the recorded blocks, each task section's place and
/// whether it is its task's own (its first heading opens with the id) or a heading that only names it, and each block's offset.
pub(super) struct Layout {
    have: Map<String, Value>,
    spans: Vec<(String, bool, (usize, usize))>,
    offsets: BTreeMap<String, usize>,
}

impl Layout {
    fn of(review: &Value, plan: &str, sections: &BTreeMap<String, String>) -> Self {
        let spans = sections
            .iter()
            .filter_map(|(t, s)| {
                let first = heading_text(s.lines().next().unwrap_or_default());
                let own = leading_tasks(&first).contains(&t.as_str());
                span_of(plan, s).map(|at| (t.clone(), own, at))
            })
            .collect();
        let offsets = blocks(plan).into_iter().map(|(k, _, at)| (k, at)).collect();
        Self {
            have: reviewed_blocks(review),
            spans,
            offsets,
        }
    }
}

/// The keys a judgment `scope` answers for (feature 451 T84, D60's blocks read per task): a block outside every task's section always;
/// a block of a task's section only where `scope` holds the task; a `(removed)` block of a task's own (its heading opens with the id,
/// a filled template's old heading among them) only where `scope` holds the task and its section carries no CLEAR task verdict, which
/// answers for every block it had - and never where the task was withdrawn and the block was a block of its unfilled stub (451 T359,
/// `template::stub_block`; its earlier text unread, it is owed). WHY: measured 2026-11-21 (feature 451's 16 landings of 2026-11-20/21, each replayed on its tick's
/// tree): 14 were refused on the whole feature, 6 of them on other open tasks' sections or a filled template's old heading alone - an
/// open task's section is reviewed when its own task is decided (feature 375 FR-003a), not before another task's tick. A heading that
/// only names a task makes it the owner of no block inside another task's own section (451 T180).
fn in_scope(
    keys: Vec<String>,
    review: &Value,
    layout: &Layout,
    held: &Scope,
    history: Option<&History>,
) -> Vec<String> {
    let scope = &held.tasks;
    let Layout {
        have,
        spans,
        offsets,
    } = layout;
    // was the removed block a block of the task's unfilled stub (`template::stub_block`, the test `make task-withdraw` removes a
    // section by)? Its earlier text unread - no kept text, no history at its digest - it is not known to be one, and is owed
    let stub_of = |gone: &str, t: &str| {
        let was = have.get(gone).and_then(|e| earlier_text(e, gone, history));
        was.is_some_and(|text| super::template::stub_block(t, &text))
    };
    let cleared = |t: &str| {
        review
            .get("tasks")
            .and_then(|all| all.get(t))
            .and_then(|e| text_of(e, "verdict"))
            == Some("CLEAR")
    };
    keys.into_iter()
        .filter(|key| {
            if let Some(gone) = key.strip_prefix(REMOVED) {
                let title = heading_text(gone);
                let own = leading_tasks(&title);
                // a withdrawn task's removed block that was its unfilled stub: nothing decided, nothing owed (451 T359). The box's
                // form alone exempts nothing (D15b): a filled block removed beside a hand-written `Withdrawn` box is a decision
                let owes = |t: &&str| {
                    let stub = held.withdrawn.contains(*t) && stub_of(gone, t);
                    scope.contains(*t) && !cleared(t) && !stub
                };
                // a removed block outside every task's section: a tick's scope never holds it (477 T311), what it cites being read
                // from the live plan; a push's where the push removes it (477 T317)
                let shared = held.outside.as_ref().is_none_or(|keys| keys.contains(gone));
                return (own.is_empty() && shared) || own.iter().any(owes);
            }
            // a block inside no task's section always; inside several (a bundle's, 451 T141) where `scope` holds any of them; inside a
            // task's own section, never for a task a heading there only names (451 T180: 449 T377's heading names T351, whose section
            // the tick archived, so T351's "section" was T377's heading and every later tick of the landing was refused on it)
            offsets.get(key).is_none_or(|at| {
                let owners: Vec<&(String, bool, (usize, usize))> = spans
                    .iter()
                    .filter(|(_, _, span)| inside(&[*span], *at))
                    .collect();
                let owned = owners.iter().any(|(_, own, _)| *own);
                let shared = held.outside.as_ref().is_none_or(|keys| keys.contains(key));
                (owners.is_empty() && shared)
                    || owners
                        .iter()
                        .any(|(t, own, _)| (*own || !owned) && scope.contains(t))
            })
        })
        .collect()
}

/// Whether block `key` is one of the own blocks of a task of `tasks` (485 T04): inside its own section (its heading opens with the
/// id), or a removed block whose heading opened with it.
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
            .any(|(t, own, span)| *own && inside(&[*span], *at) && tasks.contains_key(t))
    })
}

/// The blocks `make plan-delta` owes a review (FR-043): the whole plan's owed and BLOCKED keys, but an unwritten section's, read through
/// [`in_scope`] with every task in scope - so a `(removed)` block a task's CLEAR verdict answers for is owed there exactly as a tick
/// owes it. WHY (451 T487, 2026-11-27): the two readers asked different questions of one record - plan-delta owed `(removed) ### T475
/// (<why: ...>)`, T475's removed stub heading, which no tick held (T475's CLEAR task verdict answers for it), and a reviewer spent the
/// round bb51ce5d2c on it. ONE READER (477 T388): it reads the plan, its record and plan-done.md through the tick's own [`read_base`]
/// and [`owed_in`], a missing or unparsed record read as empty (a first review owes every block). WHY: 483 T17's tick was refused on
/// `### T17, ### T17 Approach` (2026-12-12) while plan-delta owed nothing, and a whole-plan record (`plan_sha256`, ten features'
/// records) owed plan-delta every block a tick held CLEAR - two readers of one record, each step of the judgment written twice.
pub(super) fn delta_keys(spec_dir: &Path, history: &History) -> Vec<String> {
    let base = read_base(spec_dir, history, true);
    let Base::Judged {
        sections,
        owed,
        blocked,
        ..
    } = &base
    else {
        return Vec::new();
    };
    let tasks = l7r_shared::speckit::tasks::joined(
        &super::once::tasks(spec_dir),
        &super::once::tasks_done(spec_dir),
    );
    let mut every = scope_of(&tasks, &[]);
    every.tasks.extend(sections.keys().cloned());
    for key in owed.iter().chain(blocked) {
        let title = heading_text(key.strip_prefix(REMOVED).unwrap_or(key));
        every
            .tasks
            .extend(leading_tasks(&title).into_iter().map(str::to_owned));
    }
    // a section still the `make task-add` template rides in no bundle (451 T462): no reviewer judges it, no round is counted for it;
    // nor does a task whose procedure replaces the plan review (485 T04, plan D5): its close-out record stands for it
    every.procedures = super::procedure::replacing_in(spec_dir);
    let (mut keys, blocked) = owed_in(&base, Some(history), Some(&every), &BTreeSet::new());
    for key in blocked {
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

/// [`base`] of `spec_dir`'s whole plan, review record and plan-done.md, each read through [`super::once`] (the tick's and
/// plan-delta's one read, 477 T388); `empty_record` reads a missing or unparsed record as `{}`, as `make plan-delta` bundles a first
/// review, where a tick is held for it.
fn read_base(spec_dir: &Path, history: &History, empty_record: bool) -> Base {
    let plan = super::once::plan_bytes(spec_dir);
    let mut review = super::once::read(&spec_dir.join(RECORD));
    let parsed = review
        .as_deref()
        .is_some_and(|r| serde_json::from_str::<Value>(r).is_ok());
    if empty_record && !parsed {
        review = Some("{}".to_owned());
    }
    let done = super::once::plan_done(spec_dir);
    base(plan.as_deref(), review.as_deref(), Some(history), &done)
}

/// [`judge`], the blocks read only as far as `scope` reaches ([`in_scope`]); None reads every block.
pub(super) fn judge_in(
    plan: Option<&[u8]>,
    review_text: Option<&str>,
    history: Option<&History>,
    done: &str,
    scope: Option<&Scope>,
) -> Option<(&'static str, String)> {
    judge_held(plan, review_text, history, done, scope).map(|(rule, reason, _)| (rule, reason))
}

/// (rule, reason, the blocks the judgment listed): every key owed a review under `plan-review-stale`, every BLOCKED key under
/// `plan-review-blocked`, none where the plan or its record is missing. The reason shows five keys cut to 60 characters; these are
/// all of them, whole, for the record of an honored escape (feature 451 T262).
pub(super) type Held = (&'static str, String, Vec<String>);

/// [`judge_in`] with the blocks it listed.
pub(super) fn judge_held(
    plan: Option<&[u8]>,
    review_text: Option<&str>,
    history: Option<&History>,
    done: &str,
    scope: Option<&Scope>,
) -> Option<Held> {
    finish(&base(plan, review_text, history, done), history, scope)
}

/// What a judgment reads before its scope: a plan or record missing (its answer whatever the scope), or the record, the plan's
/// text and the blocks owed and BLOCKED over the whole plan ([`ruled_tasks`], [`block_status`]), which no task changes.
pub(super) enum Base {
    Missing(Held),
    Judged {
        review: Value,
        text: String,
        /// the plan's task sections, parsed once for the judgment and its scoped asks (451 T466)
        sections: BTreeMap<String, String>,
        owed: Vec<String>,
        blocked: Vec<String>,
        /// made on the first scoped ask, kept for the rest
        layout: Box<std::cell::OnceCell<Layout>>,
    },
}

/// [`Base`] of a plan, its record and plan-done.md.
fn base(
    plan: Option<&[u8]>,
    review_text: Option<&str>,
    history: Option<&History>,
    done: &str,
) -> Base {
    #[cfg(test)]
    JUDGED.with(|n| n.set(n.get() + 1));
    let Some(plan) = plan else {
        return Base::Missing(("plan-missing", format!("no plan.md - the plan stage is owed before its review can be (spec D5); then {HOW}"), Vec::new()));
    };
    let Some(review_text) = review_text else {
        return Base::Missing((
            "plan-review-missing",
            format!("no {RECORD} - {HOW}"),
            Vec::new(),
        ));
    };
    let Ok(mut review) = serde_json::from_str::<Value>(review_text) else {
        return Base::Missing((
            "plan-review-missing",
            format!("{RECORD} is not JSON - {HOW}"),
            Vec::new(),
        ));
    };
    let text = String::from_utf8_lossy(plan).into_owned();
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
    let ruled = ruled_tasks(&review, &text, &sections, history);
    let (owed, blocked) = block_status_of(&review, &text, &sections, &ruled, history, done);
    Base::Judged {
        review,
        text,
        sections,
        owed,
        blocked,
        layout: Box::default(),
    }
}

/// A judgment's answer from its [`Base`], the blocks read only as far as `scope` reaches.
fn finish(base: &Base, history: Option<&History>, scope: Option<&Scope>) -> Option<Held> {
    let (review, text) = match base {
        Base::Missing(held) => return Some(held.clone()),
        Base::Judged { review, text, .. } => (review, text.as_str()),
    };
    // an unwritten section is owed by no judgment but its own task's (451 T462): judged per scope, so after the shared base (451 T464)
    let kept = scope.map_or_else(BTreeSet::new, |s| s.tasks.clone());
    let (owed_keys, blocked) = owed_in(base, history, scope, &kept);
    // A TASK WHOSE PROCEDURE REPLACES THE PLAN REVIEW (485 T04, plan D5) is judged on its close-out record alone ([`owed_in`] owes
    // none of its own blocks): a scoped task, unwithdrawn, with no close-out row is held for it
    if let Some(scope) = scope {
        let open: Vec<(&String, &String)> = scope
            .procedures
            .tasks
            .iter()
            .filter(|(t, _)| scope.tasks.contains(*t) && !scope.withdrawn.contains(*t))
            .filter(|(t, _)| !super::procedure::closed(review, t))
            .collect();
        if let Some((task, name)) = open.first() {
            let number = scope.procedures.number.as_str();
            let mut reason = super::procedure::owed_reason(number, task, name);
            if open.len() > 1 {
                let rest: Vec<&str> = open[1..].iter().map(|(t, _)| t.as_str()).collect();
                reason.push_str(&format!("; and so do {}", rest.join(", ")));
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
        return Some(("plan-review-blocked", format!("the plan review is BLOCKED ({named} ruled NOT LEGITIMATE) - withdraw or overrule the decision in plan.md, then {HOW}"), blocked));
    }
    None
}

/// The keys a judged [`Base`] owes and holds BLOCKED, read only as far as `scope` reaches ([`in_scope`]; None, every block), an
/// unwritten section's dropped but `kept`'s tasks' ([`written_only`]): the one reading of what is owed that a tick, a push and `make
/// plan-delta` share (477 T388). A [`Base::Missing`] owes no key: its answer is the base's own.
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
        owed,
        blocked,
        layout,
    } = base
    {
        keys = (
            written_only(owed.clone(), text, kept),
            written_only(blocked.clone(), text, kept),
        );
        if let Some(scope) = scope {
            let layout = layout.get_or_init(|| Layout::of(review, text, sections));
            keys.0 = in_scope(keys.0, review, layout, scope, history);
            keys.1 = in_scope(keys.1, review, layout, scope, history);
            // a task whose procedure replaces the plan review owes none of its own blocks (485 T04, plan D5): a CLEAR verdict on them
            // stands for nothing, its close-out record for the review
            if !scope.procedures.tasks.is_empty() {
                let theirs = |k: &String| !procedure_block(k, layout, &scope.procedures.tasks);
                keys.0.retain(theirs);
                keys.1.retain(theirs);
            }
        }
    }
    keys
}

/// What a judgment held on `owed` says: the blocks changed since their review, which `make plan-delta` bundles, and apart from them
/// the blocks of a section still the unfilled stub, which it never bundles (451 T462) - those are its own task's to write, or to
/// close built inside another task's section (451 T307). WHY (477 T388): 483 T17's tick (2026-12-12) was told its two stub blocks
/// "changed" and that plan-delta builds their review, while plan-delta owed nothing.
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

/// What this feature owes, read from its directory.
pub(super) fn owed(spec_dir: &Path) -> Option<(&'static str, String)> {
    let plan_path = spec_dir.join("plan.md");
    let plan = super::once::plan_bytes(spec_dir);
    let review = std::fs::read_to_string(spec_dir.join(RECORD)).ok();
    let done = l7r_shared::speckit::archive::plan_done(spec_dir);
    judge(
        plan.as_deref(),
        review.as_deref(),
        Some(&History::new(&plan_path, "HEAD")),
        &done,
    )
}

/// How many whole-plan judgments ([`Base`]) this thread has made, for the tests (451 T464).
#[cfg(test)]
pub(super) fn judged() -> usize {
    JUDGED.with(std::cell::Cell::get)
}

#[cfg(test)]
thread_local! {
    static JUDGED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Every block of the section carries a CLEAR verdict at its digest, or at a text it differs from by a typo only (405 T81, D57).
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
                        .is_some_and(|e| typo_only(&strip_archive(&e), &strip_archive(b))))
        })
}

#[cfg(test)]
mod tests;
