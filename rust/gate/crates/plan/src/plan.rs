// PROCESS: `PLAN_REVIEWED_BEFORE_TICK`
//
// A plan's decisions are reviewed before its tasks are ticked. A plan is written after the spec's verdict, so without a review of its own a
// plan decision that narrows the spec would reach ticked tasks and main unchecked; and every exception takes an independent check
// (`docs/process/feature-work/part-1.md`). So `make tick` asks this before it ticks, and the push asks it over the features its delta
// touches. Both take `PLAN_REVIEW_OK="<reason>"`.
//
// Where each rule is held: `PLAN_REVIEWED_BEFORE_TICK.tick_held` and `PLAN_REVIEWED_BEFORE_TICK.escape_when_held` ([`tick_gate_in`]),
// `PLAN_REVIEWED_BEFORE_TICK.push_held` (`push`, for `scripts/gates/plan-gate.sh`), `PLAN_REVIEWED_BEFORE_TICK.tick_scope` and
// `PLAN_REVIEWED_BEFORE_TICK.push_scope` (`status::scope::cited_scope`, `status::scope::push_scope`),
// `PLAN_REVIEWED_BEFORE_TICK.blocks_judged` (`status`), `PLAN_REVIEWED_BEFORE_TICK.reviewer_records` (`record`) and
// `PLAN_REVIEWED_BEFORE_TICK.builder_tier` ([`tier_review_owed`]).
//
// `make tick` and `make task-start` ask it in process (`karo-gate tick`, `karo-gate task-start`, the task gate's crate).

mod approach;
pub use approach::tooling_line;
mod bundle;
pub mod checklist;
mod defer;
mod elsewhere;
pub mod filed;
pub mod folded;
pub mod hand_fix;
pub mod histories;
mod history;
mod inside;
pub use inside::{
    box_suffix, builds, built_inside, built_inside_box, carried, standalone_builds, Host,
};
mod lint;
pub use lint::red_exit_unrouted;
mod members;
mod once;
pub use once::held_reads;
mod procedure;
pub mod questions;
mod record;
pub mod rule;
mod rule_first;
pub mod rule_history;
pub use rule_first::alone::{answers_now as rule_answers, owed as rule_unjudged};
pub use {
    bundle::rounds_of,
    record::{feature_task, task_ids, Accepted},
};
mod request;
mod second;
pub use second::owed as second_read_owed;
mod sections;
mod show;
mod small;
pub mod speed_aims;
pub use show::{decision, decision_in, heading, headings_in, task_section};
mod split;
mod status;
mod task;
pub mod template;

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use karo_base::{escape, sha256};
use karo_os::log::{civil, write as log_write, Entry};
use karo_records::features::review_record;
use serde_json::{json, Value};

pub use history::blobs;
use history::History;
use members::{bundle_members, bundle_refusal};
pub use procedure::{
    gate_in as procedure_gate_in, procedure_of, AS as PROCEDURE_ROW, HAND_IN_MARK,
};
use record::Stop;
use sections::{blocks, digest, task_sections};
use status::owed;
pub use status::{unwritten, Shared};
use task::resolve;
pub use task::{newly_held, standalone_held, touched_features, unreviewed};

pub use karo_gate_core::plan::*;

const BUNDLES: &str = "/tmp/karo-check";

fn clock() -> (i64, u32, u32, u64, u64, u64) {
    civil(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    )
}

pub(super) fn today() -> String {
    let (y, m, d, ..) = clock();
    format!("{y:04}-{m:02}-{d:02}")
}

pub(super) fn now_utc() -> String {
    let (y, mo, d, h, mi, s) = clock();
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn reply(stdout: String, stderr: String, code: i32) -> crate::Reply {
    crate::Reply {
        stdout,
        stderr,
        code,
    }
}

fn said(text: impl Into<String>) -> crate::Reply {
    reply(text.into(), String::new(), 0)
}

fn fail(text: impl Into<String>, code: i32) -> crate::Reply {
    reply(String::new(), text.into(), code)
}

// One entry in the guard census.
fn guard_log(event: &str, detail: &str, rule: &str) {
    let detail: String = detail.chars().take(400).collect();
    let _ = log_write(&Entry {
        guard: "plan-gate",
        event,
        detail: &detail,
        rule,
        context: None,
        input: &Value::Null,
        session_name: "",
    });
}

// What the plan gate held when an escape was honored, as its record carries it: each feature, its rule and the blocks listed (their
// headings; none where the plan or its record is missing).
fn held_row(feature: &str, rule: &str, blocks: &[String]) -> Value {
    json!({"feature": feature, "rule": rule, "blocks": blocks})
}

// The reason is kept in the run records' store (`karo_records::records`, the clone's `karo-records/bypass-log/`), which `make audit` lists
// and `scripts/state-sync.sh` carries; a tree with no git directory records nothing. `held` is what the plan gate listed where
// `PLAN_REVIEW_OK` was honored ([`held_row`]): the reason is the session's wording, often a standing one carried from push to push that
// names a cause the gate never had, so a reader classifies an escape by `held`. `task` is the task a tick asked for (none at a push, which
// asks no one task): the place names only the feature, so without it `make audit` could not count a tick's escapes by the task that owned
// what was held.
fn bypass_record(root: &Path, place: &str, why: &str, held: Option<Value>, task: Option<&str>) {
    if !karo_check_rounds::checks::common_dir(root).is_dir() {
        return;
    }
    let (y, mo, d, h, mi, s) = clock();
    let dir = karo_records::records::log_dir(root, karo_records::records::BYPASS)
        .join(format!("{y:04}-{mo:02}"));
    let _ = std::fs::create_dir_all(&dir);
    let commit = git_line(root, &["rev-parse", "--short", "HEAD"]);
    let mut entry = json!({"utc": now_utc(), "target": format!("plan-gate {place}"), "commit": commit, "why": why});
    if let Some(held) = held {
        entry["held"] = held;
    }
    if let Some(task) = task {
        entry["task"] = json!(task);
    }
    let mut out = Vec::new();
    let mut writer = serde_json::Serializer::with_formatter(
        &mut out,
        serde_json::ser::PrettyFormatter::with_indent(b"  "),
    );
    let _ = serde::Serialize::serialize(&entry, &mut writer);
    let name = format!(
        "{y:04}{mo:02}{d:02}T{h:02}{mi:02}{s:02}Z-{}.json",
        &sha256::hex(why.as_bytes())[..6]
    );
    let _ = std::fs::write(
        dir.join(name),
        String::from_utf8_lossy(&out).into_owned() + "\n",
    );
}

// Whether `make tick` may tick `task`, and what to print. The plan is judged for the task's own section and what it cites
// ([`status::tick_held`]). Where the gate holds something and `escaped` is a reason, the bypass is recorded with what was held; where it
// holds nothing, an escape is told to go.
#[must_use]
pub fn tick_gate(
    spec_dir: &Path,
    root: &Path,
    escaped: Option<&str>,
    task: &str,
) -> (bool, String) {
    tick_gate_in(spec_dir, root, escaped, task, None)
}

// [`tick_gate`], the plan's task-free reading kept in `shared` for every task asked through it, so that a landing's first pass reads its
// feature's plan once, not once a task; what each task is told, and what the gate logs and records for it, is the same either way.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.escape_when_held`
#[must_use]
pub fn tick_gate_in(
    spec_dir: &Path,
    root: &Path,
    escaped: Option<&str>,
    task: &str,
    shared: Option<&Shared>,
) -> (bool, String) {
    let Some((rule, reason, blocks)) = status::tick_held(spec_dir, &[task], shared) else {
        // An escape the gate has nothing to honor is dropped, never recorded: the tick proceeds on the gate's own answer, so no reason is
        // asked of it and nothing is written to the guard log or the bypass records.
        let dropped = escaped.filter(|e| !e.is_empty());
        let said = dropped.map_or("", |_| {
            "tick: the plan gate owes nothing - drop PLAN_REVIEW_OK"
        });
        return (true, said.to_owned());
    };
    let name = spec_dir.file_name().unwrap_or_default().to_string_lossy();
    let Some(why) = escaped.filter(|e| !e.is_empty()) else {
        guard_log("blocked", &format!("{name}: {reason}"), rule);
        return (false, format!("tick: refused - {name}'s plan decisions have no current CLEAR review (feature 243).\n  {reason}\n  A case that is genuinely exempt: PLAN_REVIEW_OK=\"<reason>\", which is recorded."));
    };
    if !escape::enough(why.trim()) {
        guard_log("blocked", why, "PLAN_REVIEW_OK-no-reason");
        return (false, "tick: PLAN_REVIEW_OK needs a REASON, not just a value - two words and eight characters.".to_owned());
    }
    // ESCAPE RECORDED HERE: PLAN_REVIEW_OK as tick
    guard_log("escaped", &format!("{name}: {why}"), "plan-review-ok");
    let held = json!([held_row(&task::home_of(spec_dir), rule, &blocks)]);
    bypass_record(root, &format!("tick {name}"), why, Some(held), Some(task));
    (
        true,
        format!("tick: plan gate BYPASSED - {why} (recorded in the bypass records - `make audit` lists them)"),
    )
}

fn stop_reply(prefix: &str, stop: Stop) -> crate::Reply {
    match stop {
        Stop::Declined(why) => fail(format!("{prefix}: {why}\n"), 2),
        Stop::Refused(why) => fail(format!("{prefix}: refused - {why}\n"), 1),
    }
}

// Where a verb's spec directory is, or the refusal saying it is not exactly one.
fn dir_of(feature: &str, root: &Path, prefix: &str) -> Result<PathBuf, crate::Reply> {
    resolve(feature, root)
        .ok_or_else(|| fail(format!("{prefix}: no single feature {feature}\n"), 2))
}

fn parse_file(path: &str) -> Result<Value, Stop> {
    let text = std::fs::read_to_string(path).map_err(|e| Stop::Refused(e.to_string()))?;
    serde_json::from_str(&text).map_err(|e| Stop::Refused(e.to_string()))
}

fn decide(words: &[String], root: &Path, out_root: &Path, env: defer::Env<'_>) -> crate::Reply {
    let verb = words[0].as_str();
    let dir = resolve(&words[1], root);
    let plan = dir
        .as_ref()
        .and_then(|d| once::read(&d.join("plan.md")))
        .unwrap_or_default();
    // A bundle, `T=a,b,c`, is judged by its first task's section, which every member must share.
    let members = bundle_members(&words[2]);
    let lead = members.first().cloned().unwrap_or_default();
    // A task whose procedure replaces the plan review owes no section and no `make decide`: its close-out is named, nothing is written, and
    // the run passes.
    if let Some(dir) = dir.as_ref().filter(|_| verb == "decide") {
        if let Some(name) = procedure::replacing_in(dir).tasks.get(&lead) {
            let own = once::sections(dir).get(&lead).cloned().unwrap_or_default();
            let changed = checklist::changed(&procedure::root_of(dir));
            if rule_unjudged(dir, &lead, Some(&own), &changed).is_some() {
                let top = procedure::root_of(dir);
                if let Some(why) = questions::change_refusal(&top, dir, &lead, None) {
                    return fail(format!("decide: refused - {why}\n"), 2);
                }
                match rule_first::alone::mended::settle(dir, &lead, &own) {
                    Err(why) => return fail(format!("decide: refused - {why}\n"), 2),
                    Ok(Some(done)) => return said(done),
                    Ok(None) => {}
                }
                let asked = rule_first::alone::prompt(dir, out_root, &lead, &own);
                return asked.map_or_else(
                    |why| fail(why + "\n", 1),
                    |text| said(format!("{DISPATCHED}\n{text}\n")),
                );
            }
            return said(format!("decide: {lead} runs procedure {name}, which replaces the plan review - no plan section and no make decide; its close-out is the session's, recorded by make procedure-close F={} T={lead} (docs/process/procedures/{name}.md)\n", words[1]));
        }
    }
    let mut sections = dir
        .as_ref()
        .map_or_else(BTreeMap::new, |d| once::sections(d).as_ref().clone());
    let missing = members.iter().find(|t| !sections.contains_key(*t)).cloned();
    let section = sections.remove(&lead).filter(|_| missing.is_none());
    let (Some(dir), Some(section)) = (dir, section) else {
        let named = missing.unwrap_or_else(|| words[2].clone());
        // At a review tier past the builder's, a builder's task owes no plan section and no `make decide`: its commit's Decisions list is
        // what the tier's batched review reads (`tier_review_owed`).
        let tier = karo_lane_facts::knobs::review_tier_at(root);
        if verb == "decide" && !tier.at_builder() {
            return said(format!("decide: review-tier is {} - {named} owes no plan section and no make decide; commit with a Decisions: list (each choice the task line did not dictate, with its why), which the {} tier's review reads\n", tier.word(), tier.word()));
        }
        return fail(format!("{verb}: no plan section names {named} in feature {} - put the task's decisions under a heading that names it; a ticked task's repair writes a section of its own, `### {named} repair r<m> (<why>)`, never in the archived one\n", words[1]), 2);
    };
    if let Some(why) = bundle_refusal(&members, &section, &sections, &words[1]) {
        return fail(format!("{verb}: refused - {why}\n"), 2);
    }
    if verb == "section-sha" {
        return said(digest(section.as_bytes()) + "\n");
    }
    let top = karo_records::features::lookup::place_of(&dir).0;
    // Every finding and the approach gate's refusal go in one report, so that one round of edits can answer them all.
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.before_review`
    karo_os::steps::at("decide:lint");
    let small = small::held(&top, &section);
    let mut found = lint::decide_findings(&dir, &section, &members);
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.small_change_unlabeled`
    if small.is_some() {
        found.retain(|f| !f.label());
    }
    let taken = match defer::taken(env, "decide") {
        Err(thin) => return fail(thin, 2),
        Ok(taken) => taken,
    };
    if taken.is_some() {
        found.retain(|f| !f.deferral());
    }
    // PROCESS: TASK_APPROACH_ANSWERED.answered_before_tick
    // PROCESS: TASK_APPROACH_ANSWERED.beside_its_task
    karo_os::steps::at("decide:approach");
    let mut checklist: Vec<String> = members
        .iter()
        .filter_map(|t| approach::refusal_of(&dir, &top, t, None, small.is_none()))
        .collect();
    // each task the section says was built inside it, asked here so that the review reads a section already whole
    // PROCESS: TASK_APPROACH_ANSWERED.where_section_owed
    checklist.extend(
        inside::named(&section)
            .iter()
            .filter(|(_, t, _)| !members.contains(t))
            .filter_map(|(_, t, _)| {
                approach::refusal_of(&dir, &top, t, Some(&lead), small.is_none())
            }),
    );
    checklist.extend(approach::apart(&plan, &members));
    // the questions due before the work, of each member and of each task built inside the section
    // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked
    // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none
    // PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.aims_answered_unreviewed
    karo_os::steps::at("decide:questions");
    let ask = if small.is_none() {
        questions::refusal
    } else {
        questions::aims_refusal
    };
    let ask = |t: &str, host: Option<&str>| {
        let why = ask(&dir, t, host, false)?;
        // a refusal over a speed-up's sum is counted, for the figure STOPPED of `make speed-aims`
        speed_aims::note_stop(&top, &dir, t, host, &why);
        Some(why)
    };
    checklist.extend(members.iter().filter_map(|t| ask(t, None)));
    checklist.extend(
        inside::named(&section)
            .iter()
            .filter(|(_, t, _)| !members.contains(t))
            .filter_map(|(_, t, _)| ask(t, Some(&lead))),
    );
    // its process rule and the questions on a process change (`questions/answers/change.rs`)
    karo_os::steps::at("decide:change");
    let change = |t: &str, host: Option<&str>| questions::change_refusal(&top, &dir, t, host);
    checklist.extend(members.iter().filter_map(|t| change(t, None)));
    let within = inside::named(&section);
    let within = within.iter().filter(|(_, t, _)| !members.contains(t));
    checklist.extend(within.filter_map(|(_, t, _)| change(t, Some(&lead))));
    let shown = members.join(", ");
    karo_os::steps::at("decide:checklist");
    checklist.extend(checklist::refusal(&top, &dir, &section, &shown));
    let why = lint::decide_refusal(
        &dir,
        &plan,
        &section,
        &found,
        (!checklist.is_empty()).then(|| checklist.join("; ")),
    );
    if !why.is_empty() {
        karo_os::steps::at("decide:size");
        // the size first, since it is why the rest is asked
        let size = small::not_small(&top, &section);
        let told = size
            .is_none()
            .then(|| size_told(&top, &section))
            .unwrap_or_default();
        let size = size.map_or_else(String::new, |s| format!("{lead}: {s}. "));
        return fail(format!("decide: refused - {size}{why}\n{told}"), 2);
    }
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.escape_kept`
    if let Some(reason) = &taken {
        for t in &members {
            defer::record(&top, &dir, t, reason);
        }
    }
    karo_os::steps::at("decide:rule");
    let unasked = checklist::said(&section, &shown);
    let changed = checklist::changed(&top);
    let rule_owed = |t: &&String| rule_unjudged(&dir, t, Some(&section), &changed).is_some();
    // and the rule of each task built inside the section, whose answers stand in it, but not of one closed so already
    let boxes = once::text(&dir.join("tasks.md"));
    let closed = |t: &str| {
        lint::task_line::line_of(&boxes, t).is_some_and(|l| inside::built_inside_box(l).is_some())
    };
    let within = inside::named(&section).into_iter().map(|(_, t, _)| t);
    let within = within.filter(|t| !members.contains(t) && !closed(t));
    let judged: Vec<String> = members.iter().cloned().chain(within).collect();
    let mut settled = String::new();
    for task in judged.iter().filter(rule_owed) {
        match rule_first::alone::mended::settle(&dir, task, &section) {
            Err(why) => return fail(format!("decide: refused - {why}\n"), 2),
            Ok(done) => settled += &done.unwrap_or_default(),
        }
    }
    let mut stands = false;
    let mut dispatched = false;
    // a plan review sent before the rule had an agent of its own may still be settled by its answers
    if unasked.is_none() {
        match rule_first::alone::mended::settle_plan(&dir, &lead, &section) {
            Err(why) => return fail(format!("decide: refused - {why}\n"), 2),
            Ok(Some(done)) => return said(done),
            Ok(None) => {}
        }
    }
    let rules = judged.iter().filter(rule_owed);
    let rules = rules.map(|t| rule_first::alone::prompt(&dir, out_root, t, &section));
    let rules: Vec<String> = match rules.collect() {
        Err(why) => return fail(why + "\n", 1),
        Ok(all) => all,
    };
    karo_os::steps::at("decide:bundle");
    let prompt = if let Some(words) = &unasked {
        Ok(if rules.is_empty() {
            words.clone()
        } else {
            String::new()
        })
    } else if status::review_stands(&dir, &members, &section) {
        // PROCESS: `PLAN_REVIEWED_BEFORE_TICK.blocks_judged`
        stands = true;
        Ok(
            if let Some(why) = second::owed(&dir, &lead, Some(&section)) {
                let asked = second::prompts(&dir, out_root, &lead, (true, ""));
                match asked {
                    Err(why) => return fail(why + "\n", 1),
                    Ok(asked) if asked.is_empty() => format!("decide: {why}"),
                    Ok(asked) => {
                        dispatched = true;
                        asked
                    }
                }
            } else {
                format!("decide: the CLEAR verdict on {shown}'s section stands - no block of it is owed another review, so no bundle is built and nothing is to be dispatched (a repair of an ejected change rewrites its section first, which owes the review again)")
            },
        )
    } else if members.len() > 1 {
        dispatched = true;
        second::prompts(&dir, out_root, &lead, (false, &format!(" BUNDLE (451 T141): this one section is the plan of {shown}; judge every task in it - each of its items for each task where they differ, a finding naming the task it is about - and record its one verdict once, under {lead}: the record writes it under every task the section names.")))
    } else {
        dispatched = true;
        second::prompts(&dir, out_root, &lead, (false, ""))
    };
    let prompt = prompt.map(|plan| {
        if !dispatched && rules.is_empty() {
            return plan;
        }
        let all: String = rules.iter().map(|r| format!("{r}\n")).collect();
        format!("{DISPATCHED}\n{all}{plan}").trim_end().to_owned()
    });
    match prompt {
        Ok(text) => {
            let kept = if stands || unasked.is_some() {
                ""
            } else {
                KEPT
            };
            karo_os::steps::at("decide:told");
            let owed = rule::hand_in_owes(&once::text(&dir.join("tasks.md")), &members);
            let tried: String = members
                .iter()
                .map(|t| questions::change_note(&top, &dir, t))
                .collect();
            let also = size_told(&top, &section) + &delta_told(&dir, &section);
            reply(text + "\n", settled + &tried + &also + &owed + kept, 0)
        }
        Err(why) => fail(why + "\n", 1),
    }
}

// What opens the dispatches of `make decide`.
const DISPATCHED: &str = "decide: dispatch each prompt below, whole, to the agent its AGENT line names (`subagent_type`; `model` only where the line has MODEL), all in one message, in the background. The hand-in asks for the verdict of each. Edit nothing they judge until all have ended.";

// What `make decide` says of the size of a builder's work, which settles whether it is reviewed; "" elsewhere and where nothing is changed.
fn size_told(top: &Path, section: &str) -> String {
    let size = checklist::builders(top)
        .then(|| small::size_note(top, checklist::says_small_change(section)));
    let size = size.filter(|s| !s.is_empty());
    size.map_or_else(String::new, |s| format!("decide: {s}\n"))
}

// `make plan-delta`'s answer beside the review of `section`, so that nobody runs it to be told that nothing more is owed (S2304).
fn delta_told(dir: &Path, section: &str) -> String {
    let history = History::new(&dir.join("plan.md"), "HEAD");
    let own = blocks(section);
    let mut keys = status::delta_keys(dir, &history);
    keys.retain(|k| own.iter().all(|(o, ..)| o != k));
    if keys.is_empty() {
        return "decide: no other block of the plan is owed a review, so make plan-delta would add nothing: do not run it\n".to_owned();
    }
    format!("decide: beside this section {} block(s) are owed a review, which make plan-delta dispatches: {}\n", keys.len(), keys.join("; "))
}

// What `make decide` says of the verdict it asks for: which later edits void it. The verdict is recorded against the section's digest and
// kept only across a typo or a change that decides nothing ([`sections::typo_only`], `status::task_current`), so a builder who is not told
// this edits the section after its CLEAR, or while its review runs, and owes another round or has its record refused.
const KEPT: &str = "decide: the verdict will stand for THIS text of the section. It is kept across whitespace, re-wrapping, case, punctuation and up to 3 words respelled, none holding a digit, and across a leftover unfilled `make task-add` stub, or an unfilled line of one, removed; any other edit of the section VOIDS it and owes another round. An edit while the review runs gets its record refused. So write it all first - each figure and its label, item 9's result, each `Filed as T<n>` - dispatch once, and leave the section alone.\n";

// What is said of the tasks of the plan `text` whose blocks among the owed `keys` their answers have settled, "" for none. A section nobody
// has written is asked for no mend.
fn settled_in(dir: &Path, text: &str, keys: &[String]) -> Result<String, String> {
    let mut out = String::new();
    let blank = status::unwritten(text);
    for (task, section) in task_sections(text) {
        if !blank.contains(&task) && blocks(&section).iter().any(|(k, ..)| keys.contains(k)) {
            let done = rule_first::alone::mended::settle_plan(dir, &task, &section)?;
            out += &done.unwrap_or_default();
        }
    }
    Ok(out)
}

// What opens the plan lint's refusal, by which the spec cycle knows one its drafter can mend.
pub const LINT_REFUSED: &str = "plan-delta: refused, no bundle written";

fn plan_delta(dir: &Path, out_root: &Path, env: defer::Env<'_>) -> crate::Reply {
    let plan = dir.join("plan.md");
    let text = once::text(&plan);
    // PROCESS: TASK_APPROACH_ANSWERED.stamp_not_ahead
    let own = status::decided_here(dir);
    let decides = |t: &str| own.as_ref().is_none_or(|own| own.contains(t));
    if let Some(ahead) = approach::future_refusal(&text, None, &decides) {
        return fail(format!("plan-delta: {ahead}\n"), 1);
    }
    let history = History::new(&plan, "HEAD");
    let keys = status::delta_keys(dir, &history);
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    if keys.is_empty() {
        return said(format!(
            "plan-delta: no block of {name}'s plan is owed a review\n"
        ));
    }
    match settled_in(dir, &text, &keys) {
        Err(why) => return fail(format!("plan-delta: refused - {why}\n"), 1),
        Ok(done) if !done.is_empty() => return said(done),
        Ok(_) => {}
    }
    let bodies: Vec<(String, usize)> = blocks(&text)
        .into_iter()
        .filter(|(k, ..)| keys.contains(k))
        .map(|(_, b, at)| (b, at))
        .collect();
    let taken = match defer::taken(env, "plan-delta") {
        Err(thin) => return fail(thin, 2),
        Ok(taken) => taken,
    };
    let top = &karo_records::features::lookup::place_of(&dir).0;
    // A section decided under DEFER_FORM_OK keeps it when its block changes; the guard log is read only for a block that asks, since it is
    // read whole.
    let decided = std::cell::OnceCell::new();
    let used = std::cell::Cell::new(false);
    let excused = |task: &str| {
        used.set(taken.is_some());
        taken.is_some()
            || (!task.is_empty()
                && decided
                    .get_or_init(|| defer::decided_under(dir))
                    .contains(task))
    };
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.before_review`
    let why = lint::plan_refusal(dir, &text, &bodies, &excused, &decides);
    if !why.is_empty() {
        return fail(format!("{LINT_REFUSED} - {why}\n"), 1);
    }
    // PROCESS: `PLAN_LINTED_BEFORE_REVIEW.escape_kept`
    if let (Some(reason), true) = (&taken, used.get()) {
        defer::record(top, dir, "plan-delta", reason);
    }
    match bundle::delta_prompt(dir, out_root, &keys) {
        Ok(prompt) => reply(prompt + "\n", String::new(), 0),
        Err(why) => fail(why + "\n", 1),
    }
}

fn slim(dir: &Path) -> crate::Reply {
    let Some(was) = review_record::value(dir) else {
        return said("");
    };
    let before = review_record::text(dir).unwrap_or_default();
    if let Err(why) = review_record::store(dir, &was, &record::slim_record(&was)) {
        return fail(format!("slim: {why}\n"), 1);
    }
    let slimmed = review_record::text(dir).unwrap_or_default();
    said(format!(
        "slim: {}'s plan review {} KB -> {} KB, its verdicts kept\n",
        dir.file_name().unwrap_or_default().to_string_lossy(),
        before.len() / 1024,
        slimmed.len() / 1024
    ))
}

fn record_verb(words: &[String], root: &Path) -> crate::Reply {
    let dir = match dir_of(&words[1], root, "plan-verdict") {
        Ok(d) => d,
        Err(r) => return r,
    };
    let name = dir
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let count = |v: &Value| v["decisions"].as_array().map_or(0, Vec::len);
    let read = if words[0] == "record-second" {
        rule_first::alone::Read::Second
    } else {
        rule_first::alone::Read::First
    };
    let kinds = rule_first::alone::mended::kinds;
    let done = match words[0].as_str() {
        "record" => parse_file(&words[2])
            .and_then(|r| record::record(&dir, &r, &words[4], None))
            .map(|out| {
                format!(
                    "plan-verdict: {} recorded for {name}, outside git ({} decision(s))\n{}",
                    out["verdict"].as_str().unwrap_or(""),
                    count(&out),
                    kinds(&out)
                )
            }),
        "record-task" | "record-task-second" => parse_file(&words[3])
            .and_then(|r| {
                if words[0] == "record-task" {
                    record::record_task(&dir, &words[2], &r, &words[5], None)
                } else {
                    second::record(&dir, &words[2], &r, &words[5])
                }
            })
            .map(|out| {
                format!(
                    "plan-verdict: {} recorded for {name} {} ({} decision(s))\n{}",
                    out["verdict"].as_str().unwrap_or(""),
                    words[2],
                    count(&out),
                    kinds(&out)
                )
            }),
        "record-rule" | "record-second" => parse_file(&words[3])
            .and_then(|r| rule_first::alone::record(&dir, &words[2], &r, &words[5], read))
            .map(|out| {
                let verdict = out["verdict"].as_str().unwrap_or("");
                format!(
                    "plan-verdict: {verdict} recorded for the process rule of {name} {}\n{}",
                    words[2],
                    kinds(&out)
                )
            }),
        _ => parse_file(&words[2])
            .and_then(|r| record::record_blocks(&dir, &r, &words[4], None))
            .map(|got| {
                let mut text = format!(
                    "plan-verdict: {} recorded for {} block(s) of {name}'s plan ({} decision(s))\n{}",
                    got["verdict"].as_str().unwrap_or(""),
                    got["blocks"].as_array().map_or(0, Vec::len),
                    count(&got),
                    kinds(&got)
                );
                for line in got["approach_owed"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                {
                    text += line;
                    text.push('\n');
                }
                text
            }),
    };
    done.map_or_else(|stop| stop_reply("plan-verdict", stop), said)
}

// `plan approach withdraw <feature> <task> <trigger>` (`make approach-withdraw`): the owing withdrawn, its reason `APPROACH_WHY` recorded
// by the tool as `DEFER_FORM_OK` is (the guard log and the bypass records), or the refusal.
// PROCESS: TASK_APPROACH_ANSWERED.misfiled_withdrawn
fn approach_withdraw(words: &[String], root: &Path, env: defer::Env<'_>) -> crate::Reply {
    let why = env("APPROACH_WHY").unwrap_or_default().trim().to_owned();
    if !escape::enough(&why) {
        guard_log("blocked", &why, "APPROACH_WHY-no-reason");
        return fail("approach-withdraw: APPROACH_WHY needs a REASON, not just a value - two words and eight characters: why this owing was charged in error (461 T87)\n", 2);
    }
    let Some(dir) = resolve(&words[1], root) else {
        return fail(
            format!("approach-withdraw: no spec directory for {}\n", words[1]),
            1,
        );
    };
    match approach::withdraw(root, &dir, &words[2], &words[3]) {
        Ok(said_) => {
            let what = format!("{} {}", words[2], words[3]);
            defer::record_as(root, &dir, &what, &why, "approach-withdraw");
            said(said_ + "\n")
        }
        Err(why) => fail(format!("approach-withdraw: refused - {why}\n"), 1),
    }
}

fn approach_verb(words: &[String], root: &Path, env: defer::Env<'_>) -> crate::Reply {
    if words.first().map(String::as_str) == Some("withdraw") && words.len() == 4 {
        return approach_withdraw(words, root, env);
    }
    let answer = match (words.first().map(String::as_str), words.len()) {
        (Some("owed"), 3) => {
            let why = resolve(&words[1], root).and_then(|d| approach::refusal(&d, root, &words[2]));
            let code = i32::from(why.is_some());
            crate::stamp::record_for(root, approach::USAGE_LOG_TOOL, if code == 0 { "passed" } else { "refused" });
            return reply(why.map_or(String::new(), |w| w + "\n"), String::new(), code);
        }
        (Some("ruled"), 2) => approach::ruled(root, &words[1], None),
        (Some("owe-in-flight"), 3) => approach::owe_in_flight(root, &words[1], &words[2], None),
        _ => return fail("usage: karo-gate plan approach owed <feature> <task> | ruled <trigger> | owe-in-flight <trigger> <part> | withdraw <feature> <task> <trigger> (APPROACH_WHY=\"<reason>\")\n", 2),
    };
    crate::stamp::record_for(root, approach::USAGE_LOG_TOOL, "passed");
    said(answer.map_or(String::new(), |m| m + "\n"))
}

// The cohort's trigger for part B of the active task (`approach::owe_in_flight`).
#[must_use]
pub fn owe_in_flight(root: &Path, trigger: &str, part: &str) -> Option<String> {
    approach::owe_in_flight(root, trigger, part, None)
}

// `karo-gate plan door bypass-record <root> <place> <why> [range]` is `plan-gate.sh`'s record of a push's `PLAN_REVIEW_OK`, with what the
// gate holds over `range`; `plan door active-task <root>` is the review-round guard's question (`review_round_hooks.rs`). These two callers
// run the binary; `make tick` and `make task-start` ask the plan gate in process.
fn door(words: &[String]) -> crate::Reply {
    let word = |i: usize| words.get(i).map_or("", String::as_str);
    match word(0) {
        "bypass-record" => {
            let root = Path::new(word(1));
            let held = words
                .get(4)
                .map(|range| Value::from(push_holds(root, range, environment("KARO_LANE_BATCH").as_deref())));
            bypass_record(root, word(2), word(3), held, None);
            said("")
        }
        "active-task" => {
            let (dir, task) = task::active_task(Path::new(word(1)));
            said(format!(
                "{}\n",
                json!([dir.map(|d| d.display().to_string()), task])
            ))
        }
        _ => fail(
            "usage: karo-gate plan door bypass-record <root> <place> <why> [range] | active-task <root>\n",
            2,
        ),
    }
}

// Why `make tick` may not tick `task` for its approach, or None: `host` the task whose section it is built inside, whose Approach answers
// for it; `part_a` false where no section is owed, so that only what a trigger owes is asked.
// PROCESS: TASK_APPROACH_ANSWERED.answered_before_tick
// PROCESS: TASK_APPROACH_ANSWERED.where_section_owed
#[must_use]
pub fn approach_refusal(
    spec_dir: &Path,
    root: &Path,
    task: &str,
    host: Option<&str>,
    part_a: bool,
) -> Option<String> {
    approach::refusal_of(spec_dir, root, task, host, part_a)
}

// What the tick asks of a change's size: whether its hand-in is a small change, and the code lines of a tree's work and of one commit.
pub use small::{
    code_lines, commit_lines, not_small, reviewed_from, size_note, small_change, tree_lines,
};

// The plan's finished sections moved to plan-done.md; the task ids moved.
#[must_use]
pub fn archive_finished(dir: &Path) -> Vec<String> {
    task::archive(dir, None)
}

// What the tick's wording check asks of a section, and of its filing checklist.
pub use checklist::{
    answered as checklist_answered, beside_code, code_among, lands_code, says_small_change,
};
pub use sections::wording_only as section_wording_only;
pub use status::section_blocked;

// What a push over `range` holds at the review tier in force, as the bypass record carries it ([`held_row`]): the push verb's own choice -
// at `builder` [`task::push_held`]'s rows with their blocks, past it the tier review's rows for the lane's `batch`
// ([`tier_review_owed_for`]), none of a block. Read from `push_held` at every tier, an honored `PLAN_REVIEW_OK` would be recorded against
// holds the gate never applied, and `make audit` would list the wrong ones.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
fn push_holds(root: &Path, range: &str, batch: Option<&str>) -> Vec<Value> {
    let tier = karo_lane_facts::knobs::review_tier_at(root);
    if tier.at_builder() {
        return task::push_held(root, range, "HEAD")
            .iter()
            .map(|(feature, rule, _, blocks)| held_row(feature, rule, blocks))
            .collect();
    }
    tier_review_owed_for(root, tier, batch)
        .iter()
        .map(|(row, rule, _)| held_row(row, rule, &[]))
        .collect()
}

// The usage line `answer` gives for words it does not take, the three verbs `karo_gate_plan_procedure` answers above it among them.
pub(super) const USAGE: &str = "usage: karo-gate plan owed <dir> | push [range] | record | record-task | record-task-second | record-rule | record-blocks | hand-fix keep <commit> <answers> | hand-fix bundle <commit> | hand-fix record <commit> <json> --as <who> | delta | archive | slim | decide | decided | section-sha | split <feature> | plan-split <feature> | section <feature> <task[,task]> [--cited] [--lists] (or a heading's opening text in place of the tasks) | arbiter-accept | approach | door | procedure-close <feature> <task> <format> <triage> [<ruled trigger>] | procedure-take <feature> <task> | procedure-sort <ident> <verdict> <new> | procedure-apply <ident> <verdict>\n";

#[expect(
    clippy::too_many_lines,
    reason = "one arm a verb, each delegating; it stood at the limit before 451 T501 added `section`"
)]
fn answer(
    words: &[String],
    root: &Path,
    out_root: &Path,
    stdin: &mut dyn Read,
    env: defer::Env<'_>,
) -> crate::Reply {
    let verb = words.first().map_or("", String::as_str);
    let n = words.len();
    match (verb, n) {
        ("door", _) => door(&words[1..]),
        ("approach", _) => approach_verb(&words[1..], root, env),
        ("arbiter-accept", 3) => match dir_of(&words[1], root, "arbiter-accept") {
            Err(r) => r,
            Ok(dir) => match record::arbiter_accept(&dir, &words[2], None) {
                Ok(named) => said(format!(
                    "arbiter-accept: {} block(s) of {}'s plan recorded CLEAR on {}\n{}",
                    named.blocks.len(),
                    dir.file_name().unwrap_or_default().to_string_lossy(),
                    words[2],
                    named.rules_said()
                )),
                Err(stop) => stop_reply("arbiter-accept", stop),
            },
        },
        ("decided", 4) => {
            let why = task::task_refusal(Path::new(&words[1]), &words[2], &words[3]);
            reply(
                if why.is_empty() {
                    why.clone()
                } else {
                    format!("{why}\n")
                },
                String::new(),
                i32::from(!why.is_empty()),
            )
        }
        ("decided", 1 | 2) => {
            let why = task::decision_refusal(Path::new(words.get(1).map_or(".", String::as_str)));
            reply(
                if why.is_empty() {
                    why.clone()
                } else {
                    format!("{why}\n")
                },
                String::new(),
                i32::from(!why.is_empty()),
            )
        }
        // Each file is read once a call: decide writes none of the files it reads - its bundle goes under the bundles root, its escape to
        // the guard log.
        ("decide" | "section-sha", 3) => once::held(|| decide(words, root, out_root, env)),
        ("record" | "record-blocks", 5) if words[3] == "--as" => record_verb(words, root),
        ("record-task" | "record-task-second" | "record-rule" | "record-second", 6)
            if words[4] == "--as" =>
        {
            record_verb(words, root)
        }
        ("section", 3..=5) => show::cli(words, root),
        // A request.md past the md-size bar is cut into request/ parts, whole dated sections each.
        ("request-split", 2) => {
            let Some(dir) = resolve(&words[1], root).filter(|d| d.join("request.md").is_file())
            else {
                return fail(
                    format!(
                        "request-split: no single feature {} with a request.md\n",
                        words[1]
                    ),
                    2,
                );
            };
            split::request(&dir)
        }
        // The open plan's roll-over: a plan.md past the md-size bar has its oldest open sections moved into plan/ parts.
        ("plan-split", 2) => {
            let Some(dir) = resolve(&words[1], root).filter(|d| d.join("plan.md").is_file()) else {
                return fail(
                    format!(
                        "plan-split: no single feature {} with a plan.md\n",
                        words[1]
                    ),
                    2,
                );
            };
            split::open_plan(&dir)
        }
        ("slim" | "archive" | "delta" | "split", 2) => {
            let Some(dir) =
                resolve(&words[1], root).filter(|d| karo_records::features::spec_dir::has_plan(d))
            else {
                return fail(
                    format!("{verb}: no single feature {} with a plan.md\n", words[1]),
                    2,
                );
            };
            match verb {
                "slim" => slim(&dir),
                // The feature's finished records - plan-done.md, tasks-done.md, the plan review's closed entries and the report - cut into
                // parts under archive/, plan.md's finished sections moved out first. It can be run again: a flat tail written since is
                // folded in after the parts.
                "split" => split::split(&dir),
                "archive" => {
                    let ids = task::archive(&dir, None);
                    let list = if ids.is_empty() {
                        "none finished".to_owned()
                    } else {
                        ids.join(", ")
                    };
                    let name = dir.file_name().unwrap_or_default().to_string_lossy();
                    // Folded into parts and staged, as the tick does both.
                    // PROCESS: PLAN_READ_BY_SECTION.cut_when
                    if let Err(why) = karo_records::features::archive::fold(&dir, false)
                        .and_then(|_| karo_records::features::archive::stage(&dir))
                    {
                        return fail(format!("plan-archive: {why}\n"), 1);
                    }
                    said(format!(
                        "plan-archive: {} task section(s) moved to {name}/plan-done.md: {list}\n",
                        ids.len()
                    ))
                }
                // Each file is read once a call: plan-delta writes none of the files it reads.
                _ => once::held(|| plan_delta(&dir, out_root, env)),
            }
        }
        ("owed", 2) => match owed(Path::new(&words[1])) {
            Some((rule, reason)) => reply(format!("{rule}\t{reason}\n"), String::new(), 1),
            None => said(""),
        },
        ("push", 1 | 2) => {
            // PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
            let range = words
                .get(1)
                .cloned()
                .unwrap_or_else(|| karo_gate_core::delta_base::range(root));
            // The builder's plan reviews, or past its tier the tier's review and the procedure close-outs.
            let found = procedure::push_rows(root, &range);
            let lines: Vec<String> = found
                .iter()
                .map(|(f, rule, reason)| format!("{f}\t{rule}\t{reason}\n"))
                .collect();
            let lines = lines.concat();
            reply(lines, String::new(), i32::from(!found.is_empty()))
        }
        _ => hand_fix::cli(words, root, out_root)
            .or_else(|| speed_aims::cli(words, root))
            .unwrap_or_else(|| fail(USAGE, 2)),
    }
}

// Whether `task` of `spec_dir` runs a procedure that replaces the plan review, its close-out recorded or not: the hand-in, the tick and the
// tier's batched review leave such a task out (the builder-stop guard reads the same for itself, in `builder_stop_hooks.rs`).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.tick_held`
#[must_use]
pub fn replaces_plan_review(spec_dir: &Path, task: &str) -> bool {
    procedure::replaces_review(spec_dir, task)
}

// What the plan gate owes at a review tier past the builder's - each row, its rule and its reason, as [`task::push_owed`]'s rows. A
// builder's task owes no plan section there; the tier's one batched review is owed in its place, and this asks it of the push the lane
// makes for a batch (`KARO_LANE_BATCH`, which the lane's landing is given): [`tier_review_owed_for`].
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
#[must_use]
pub fn tier_review_owed(
    root: &Path,
    _range: &str,
    tier: karo_lane_facts::knobs::ReviewTier,
) -> Vec<(String, &'static str, String)> {
    tier_review_owed_for(root, tier, environment("KARO_LANE_BATCH").as_deref())
}

// [`tier_review_owed`] for the lane's `batch`: where `review-tier` is `develop-to-main` and the lane's log
// reads `batch` a snapshot batch (`"mode": "snapshot"`, the develop-to-main tier's), one row while its review is owed (`tier-review-owed`)
// or has findings open (`tier-review-red`, its units named), since `main` moves only on a green batch, the review included. Nothing
// otherwise: no batch named (a push by hand, a tooling landing), a batch of no snapshot, another tier. The lane's runner asks the same state
// before it gates (`lane_snapshot::run::snapshot::review`), so this refuses only a push that went round it. At `staged-to-develop` the
// review is that of the correctness tier's snapshot that moved `develop` to the batch's tip ([`staged_review_owed`]).
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.push_held`
#[must_use]
pub fn tier_review_owed_for(
    root: &Path,
    tier: karo_lane_facts::knobs::ReviewTier,
    batch: Option<&str>,
) -> Vec<(String, &'static str, String)> {
    use karo_gate_reviews::reviews::tier_review::{self, State};
    if tier == karo_lane_facts::knobs::ReviewTier::Builder {
        return Vec::new();
    }
    let (Some(batch), Some(common)) = (batch, karo_lane_facts::knobs::common_of(root)) else {
        return Vec::new();
    };
    let lane = karo_lane::lane_log::lines_of(&karo_lane::lane_log::write::path(&common));
    let batches = karo_lane::lane_log::batches(&lane);
    let Some(first) = batches
        .iter()
        .find(|b| b.id == batch)
        .and_then(|b| b.lines.first())
        .filter(|x| x["mode"] == "snapshot")
    else {
        return Vec::new();
    };
    let row = format!("lane batch {batch}");
    if tier == karo_lane_facts::knobs::ReviewTier::StagedToDevelop {
        return staged_review_owed(&common, &lane, &first["snapshot"], row);
    }
    match tier_review::standing(&common, batch) {
        State::Green => Vec::new(),
        State::Owed => vec![(row, "tier-review-owed", format!("the develop-to-main tier's review of batch {batch} is owed - make tier-review DO=bundle BATCH={batch}, dispatch the one spec-fidelity agent it names, then make tier-review DO=record BATCH={batch} REPLY=<its reply>"))],
        red @ State::Red(_) => vec![(row, "tier-review-red", format!("batch {batch} has tier review findings open ({}) - the batch's one fix-up builder's (FR-004); its commit then: make tier-review DO=fixed BATCH={batch} COMMIT=<sha>, which bundles the fix-up's check, and its reply with REPLY= (464 T28)", red.units().join("; ")))],
    }
}

// [`tier_review_owed_for`] at `staged-to-develop`: the snapshot batch's `develop` tip `snapshot` was moved there by a correctness tier
// `moved` line of the lane's log `lane` that carried a review (its `review`, the snapshot's id). One row `row` while that review is not
// green, since the move then went round the tier's own ask. A tip no reviewed move names (a move made at another review tier, a filing)
// owes nothing.
// PROCESS: `PLAN_REVIEWED_BEFORE_TICK.builder_tier`
fn staged_review_owed(
    common: &Path,
    lane: &[serde_json::Value],
    snapshot: &serde_json::Value,
    row: String,
) -> Vec<(String, &'static str, String)> {
    use karo_gate_reviews::reviews::tier_review::{self, State};
    let moved = lane.iter().rev().find(|l| {
        l["event"] == "moved"
            && l["tier"] == "check"
            && (if l["to"].is_string() {
                &l["to"]
            } else {
                &l["snapshot"]
            }) == snapshot
    });
    let Some(id) = moved.and_then(|l| l["review"].as_str()) else {
        return Vec::new();
    };
    match tier_review::standing(common, id) {
        State::Green => Vec::new(),
        State::Owed => vec![(row, "tier-review-owed", format!("develop was moved to this batch's tip by the correctness tier's snapshot {id}, whose tier review is owed (review-tier staged-to-develop, 483 T55) - dispatch the one tier-cycle agent its owed line names, which records it with make tier-review DO=record BATCH={id} REPLY=<its reply>"))],
        red @ State::Red(_) => vec![(row, "tier-review-red", format!("develop was moved to this batch's tip by the correctness tier's snapshot {id}, whose tier review has findings open ({}) - the correctness tier ejects the changes they name at its next step (483 T55)", red.units().join("; ")))],
    }
}

// The active task's feature directory, which the claims carry asks for.
#[must_use]
pub fn active_feature(root: &Path) -> Option<PathBuf> {
    task::active_task(root).0
}

// A spec directory from a feature's number or name.
#[must_use]
pub fn resolve_feature(feature: &str, root: &Path) -> Option<PathBuf> {
    resolve(feature, root)
}

// [`approach_ruled`] for a ruling filed in `home`: a red gate's that names its landing's `tasks` owes part B in `home` by those of them
// still open, never by the clone's active task; any other as [`approach_ruled`].
#[must_use]
pub fn approach_ruled_for(
    root: &Path,
    trigger: &str,
    home: &Path,
    tasks: &[String],
) -> Option<String> {
    approach::ruled_for(root, trigger, home, tasks, None)
}

#[must_use]
pub fn approach_ruled(root: &Path, trigger: &str) -> Option<String> {
    approach::ruled(root, trigger, None)
}

// The round arbiter's accept as the plan's verdict: the blocks recorded CLEAR, for `karo-gate arbiter`, which has just written the ruling
// this reads.
#[must_use]
pub fn arbiter_accept_listed(dir: &Path, trigger: &str) -> Accepted {
    record::arbiter_accept(dir, trigger, None).unwrap_or_default()
}

// [`record::nit::arbiter_nit`], for `karo-gate arbiter nit`.
//
// # Errors
// A section that holds more than the fix, or the record that could not be written.
pub fn arbiter_nit_listed(
    dir: &Path,
    trigger: &str,
    old: &str,
    new: &str,
) -> Result<Vec<String>, String> {
    record::nit::arbiter_nit(dir, trigger, old, new)
}

// `karo-gate plan <verb> ...`.
pub fn cli(words: &[String], root: &Path) -> crate::Reply {
    answer(
        words,
        root,
        Path::new(BUNDLES),
        &mut std::io::stdin(),
        &environment,
    )
}

// A variable of the process's environment, as `DEFER_FORM_OK` reaches the binary from make's command line.
fn environment(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

#[cfg(test)]
mod tests;
